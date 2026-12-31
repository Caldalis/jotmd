use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    App, BorderStyle, Bounds, Corners, CursorStyle, DispatchPhase, Div, Edges, Element, ElementId,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, LayoutId, MouseButton,
    MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, Pixels, Position, ScrollHandle,
    Style, Task, Window, div, point, prelude::*, px, quad, size, transparent_black,
};

/// Visual track width pinned to the right edge (matches Typora's 10px overlay gutter).
pub const TRACK_WIDTH_PX: f32 = 10.0;
/// Extra hover-detection margin to the left of the track (matches Typora's `pS = 4`).
const HOVER_MARGIN_PX: f32 = 4.0;
/// Total right-edge proximity strip width (10px track + 4px margin = 14px).
const PROXIMITY_WIDTH_PX: f32 = TRACK_WIDTH_PX + HOVER_MARGIN_PX;
/// Vertical inset at top and bottom of the scrollbar track.
const TRACK_INSET_Y_PX: f32 = 4.0;

/// Thin resting/scrolling thumb width (`--wb-scrollbar-size: 4px`).
const THUMB_THIN_PX: f32 = 4.0;
/// Expanded hovered/dragging thumb width (`--wb-scrollbar-size: 8px`).
const THUMB_WIDE_PX: f32 = 8.0;

/// Minimum vertical thumb length for primary surfaces (editor, settings).
pub const MIN_THUMB_EDITOR_PX: f32 = 42.0;
/// Minimum vertical thumb length for compact sidebars, lists, and popovers.
pub const MIN_THUMB_COMPACT_PX: f32 = 28.0;

/// Idle delay before fading out after scrolling stops (matches Typora's `Yee = 800ms`).
const HIDE_DELAY: Duration = Duration::from_millis(800);
/// Transition duration between Hidden / Thin / Wide (matches Typora's `Xee = 150ms`).
const ANIM_DURATION_SECS: f32 = 0.15;

/// Typora thumb opacity multipliers (applied on top of animated level opacity).
const ALPHA_NORMAL: f32 = 0.30;
const ALPHA_HOVER: f32 = 0.40;
const ALPHA_ACTIVE: f32 = 0.50;

/// Pure geometry output for one frame of a vertical overlay scrollbar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThumbMetrics {
    pub track_top: f32,
    pub track_height: f32,
    pub thumb_top: f32,
    pub thumb_height: f32,
    pub max_scroll_y: f32,
}

/// Computes vertical overlay thumb bounds from viewport bounds and scroll handle offsets.
/// Returns `None` when the content fits inside the viewport (not scrollable).
pub fn compute_thumb_metrics(
    viewport_top: f32,
    viewport_height: f32,
    offset_y: f32,
    max_scroll_y: f32,
    min_thumb_px: f32,
) -> Option<ThumbMetrics> {
    if max_scroll_y <= 0.5 || viewport_height <= TRACK_INSET_Y_PX * 2.0 + 4.0 {
        return None;
    }

    let track_top = viewport_top + TRACK_INSET_Y_PX;
    let track_height = (viewport_height - TRACK_INSET_Y_PX * 2.0).max(1.0);
    let content_height = viewport_height + max_scroll_y;
    let min_thumb = min_thumb_px
        .min(track_height * 0.5)
        .max(16.0_f32.min(track_height));
    let thumb_height = ((viewport_height / content_height) * track_height).clamp(min_thumb, track_height);
    let scrollable_track = (track_height - thumb_height).max(0.0);
    let progress = (-offset_y / max_scroll_y).clamp(0.0, 1.0);
    let thumb_top = track_top + progress * scrollable_track;

    Some(ThumbMetrics {
        track_top,
        track_height,
        thumb_top,
        thumb_height,
        max_scroll_y,
    })
}

/// Maps a desired thumb top coordinate back to a GPUI scroll offset Y (`<= 0.0`).
#[inline]
pub fn offset_y_for_thumb_top(metrics: &ThumbMetrics, desired_thumb_top: f32) -> f32 {
    let scrollable_track = (metrics.track_height - metrics.thumb_height).max(0.0);
    if scrollable_track <= 0.0 || metrics.max_scroll_y <= 0.0 {
        return 0.0;
    }
    let clamped = desired_thumb_top.clamp(metrics.track_top, metrics.track_top + scrollable_track);
    let progress = ((clamped - metrics.track_top) / scrollable_track).clamp(0.0, 1.0);
    -(progress * metrics.max_scroll_y)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScrollbarLevel {
    Hidden,
    Thin,
    Wide,
}

impl ScrollbarLevel {
    #[inline]
    fn target_width(self) -> f32 {
        match self {
            Self::Hidden | Self::Thin => THUMB_THIN_PX,
            Self::Wide => THUMB_WIDE_PX,
        }
    }

    #[inline]
    fn target_opacity(self) -> f32 {
        match self {
            Self::Hidden => 0.0,
            Self::Thin | Self::Wide => 1.0,
        }
    }
}

/// Compact per-mounted-scrollbar state stored inside GPUI's element state table.
/// Automatically reclaimed by GPUI as soon as the owning panel/modal/tab unmounts.
struct ScrollbarState {
    last_offset_y: f32,
    initialized: bool,

    scrolling: bool,
    last_scroll_at: Instant,
    track_hovered: bool,
    thumb_hovered: bool,
    dragging: bool,
    drag_grab_offset_y: f32,

    level: ScrollbarLevel,
    width_px: f32,
    opacity: f32,

    anim_from_width: f32,
    anim_from_opacity: f32,
    anim_to_width: f32,
    anim_to_opacity: f32,
    anim_start: Option<Instant>,

    hide_task: Option<Task<()>>,

    // Latest frame geometry snapshot used by mouse listeners
    metrics: Option<ThumbMetrics>,
}

impl ScrollbarState {
    fn new() -> Self {
        Self {
            last_offset_y: 0.0,
            initialized: false,
            scrolling: false,
            last_scroll_at: Instant::now(),
            track_hovered: false,
            thumb_hovered: false,
            dragging: false,
            drag_grab_offset_y: 0.0,
            level: ScrollbarLevel::Hidden,
            width_px: THUMB_THIN_PX,
            opacity: 0.0,
            anim_from_width: THUMB_THIN_PX,
            anim_from_opacity: 0.0,
            anim_to_width: THUMB_THIN_PX,
            anim_to_opacity: 0.0,
            anim_start: None,
            hide_task: None,
            metrics: None,
        }
    }

    #[inline]
    fn desired_level(&self) -> ScrollbarLevel {
        if self.dragging || self.track_hovered {
            ScrollbarLevel::Wide
        } else if self.scrolling {
            ScrollbarLevel::Thin
        } else {
            ScrollbarLevel::Hidden
        }
    }

    /// Synchronizes target level and starts a 150ms cubic ease-out transition when changed.
    /// Returns `true` if visual state changed and a repaint is needed.
    fn sync_level(&mut self, now: Instant, reduce_motion: bool) -> bool {
        let next = self.desired_level();
        if next == self.level {
            return false;
        }
        // Snapshot the current interpolated values so mid-flight reversals never jump.
        let _ = self.advance_animation(now);
        self.level = next;
        let to_w = next.target_width();
        let to_o = next.target_opacity();
        if reduce_motion {
            self.width_px = to_w;
            self.opacity = to_o;
            self.anim_from_width = to_w;
            self.anim_from_opacity = to_o;
            self.anim_to_width = to_w;
            self.anim_to_opacity = to_o;
            self.anim_start = None;
        } else {
            self.anim_from_width = self.width_px;
            self.anim_from_opacity = self.opacity;
            self.anim_to_width = to_w;
            self.anim_to_opacity = to_o;
            self.anim_start = Some(now);
        }
        true
    }

    /// Advances the active transition; returns `true` while still animating.
    fn advance_animation(&mut self, now: Instant) -> bool {
        let Some(started) = self.anim_start else {
            return false;
        };
        let elapsed = now.saturating_duration_since(started).as_secs_f32();
        let t = (elapsed / ANIM_DURATION_SECS).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        self.width_px = self.anim_from_width + (self.anim_to_width - self.anim_from_width) * eased;
        self.opacity =
            self.anim_from_opacity + (self.anim_to_opacity - self.anim_from_opacity) * eased;

        if t >= 1.0 {
            self.width_px = self.anim_to_width;
            self.opacity = self.anim_to_opacity;
            self.anim_start = None;
            false
        } else {
            true
        }
    }

    fn reset_non_scrollable(&mut self) {
        self.scrolling = false;
        self.track_hovered = false;
        self.thumb_hovered = false;
        self.dragging = false;
        self.level = ScrollbarLevel::Hidden;
        self.width_px = THUMB_THIN_PX;
        self.opacity = 0.0;
        self.anim_start = None;
        self.hide_task = None;
        self.metrics = None;
        self.last_offset_y = 0.0;
    }
}

/// Zero-overhead GPU-painted vertical overlay scrollbar inspired by Typora.
///
/// - **Zero layout footprint**: painted as a single rounded GPU quad over the right edge.
/// - **Zero extra entities**: animation & drag state lives in GPUI's element state slot
///   and is automatically freed when unmounted.
/// - **Zero idle CPU**: uses a single coalesced 800ms timer task and requests animation
///   frames strictly during active 150ms ease-out transitions.
pub struct OverlayScrollbar {
    id: ElementId,
    scroll_handle: ScrollHandle,
    is_dark: bool,
    min_thumb_px: f32,
}

impl OverlayScrollbar {
    /// Standard overlay scrollbar for primary document/settings surfaces (min thumb 42px).
    pub fn new(id: impl Into<ElementId>, scroll_handle: ScrollHandle, is_dark: bool) -> Self {
        Self {
            id: id.into(),
            scroll_handle,
            is_dark,
            min_thumb_px: MIN_THUMB_EDITOR_PX,
        }
    }

    /// Compact overlay scrollbar for sidebars, lists, and popovers (min thumb 28px).
    pub fn compact(id: impl Into<ElementId>, scroll_handle: ScrollHandle, is_dark: bool) -> Self {
        Self {
            id: id.into(),
            scroll_handle,
            is_dark,
            min_thumb_px: MIN_THUMB_COMPACT_PX,
        }
    }
}

/// Wraps a `flex_1().min_h_0()` scrollable viewport with an overlay vertical scrollbar.
pub fn wrap_flex_scrollable(
    scrollbar_id: impl Into<ElementId>,
    scroll_handle: &ScrollHandle,
    is_dark: bool,
    compact: bool,
    scroll_view: impl IntoElement,
) -> Div {
    let bar = if compact {
        OverlayScrollbar::compact(scrollbar_id, scroll_handle.clone(), is_dark)
    } else {
        OverlayScrollbar::new(scrollbar_id, scroll_handle.clone(), is_dark)
    };
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_hidden()
        .child(scroll_view)
        .child(bar)
}

/// Wraps a shrink-to-fit / `max_h(...)` scrollable viewport (e.g. command palette or popover)
/// with an overlay vertical scrollbar.
pub fn wrap_sized_scrollable(
    scrollbar_id: impl Into<ElementId>,
    scroll_handle: &ScrollHandle,
    is_dark: bool,
    scroll_view: impl IntoElement,
) -> Div {
    div()
        .relative()
        .w_full()
        .overflow_hidden()
        .child(scroll_view)
        .child(OverlayScrollbar::compact(
            scrollbar_id,
            scroll_handle.clone(),
            is_dark,
        ))
}

pub struct ScrollbarPrepaint {
    metrics: Option<ThumbMetrics>,
    hitboxes: Option<(Hitbox, Hitbox)>,
}

impl Element for OverlayScrollbar {
    type RequestLayoutState = ();
    type PrepaintState = ScrollbarPrepaint;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style {
            position: Position::Absolute,
            ..Default::default()
        };
        style.inset.top = px(0.0).into();
        style.inset.bottom = px(0.0).into();
        style.inset.right = px(0.0).into();
        style.size.width = px(PROXIMITY_WIDTH_PX).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        let max_scroll_y = f32::from(self.scroll_handle.max_offset().y).max(0.0);
        let offset_y = f32::from(self.scroll_handle.offset().y);
        let metrics = compute_thumb_metrics(
            f32::from(bounds.origin.y),
            f32::from(bounds.size.height),
            offset_y,
            max_scroll_y,
            self.min_thumb_px,
        );

        let hitboxes = metrics.map(|_| {
            // Back hitbox (14px): detects proximity hover without blocking clicks in the outer 4px.
            let proximity_hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
            // Front hitbox (10px): captures scrollbar clicks/drags while passing scroll wheel through.
            let track_bounds = Bounds::new(
                point(bounds.right() - px(TRACK_WIDTH_PX), bounds.origin.y),
                size(px(TRACK_WIDTH_PX), bounds.size.height),
            );
            let track_hitbox =
                window.insert_hitbox(track_bounds, HitboxBehavior::BlockMouseExceptScroll);
            (proximity_hitbox, track_hitbox)
        });

        ScrollbarPrepaint { metrics, hitboxes }
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(global_id) = id else {
            return;
        };

        let state = window.with_element_state::<Rc<RefCell<ScrollbarState>>, _>(
            global_id,
            |prev, _| {
                let rc = prev.unwrap_or_else(|| Rc::new(RefCell::new(ScrollbarState::new())));
                (rc.clone(), rc)
            },
        );

        let (Some(metrics), Some((proximity_hitbox, track_hitbox))) =
            (prepaint.metrics, prepaint.hitboxes.clone())
        else {
            state.borrow_mut().reset_non_scrollable();
            return;
        };

        window.set_cursor_style(CursorStyle::Arrow, &track_hitbox);

        let now = Instant::now();
        let reduce_motion = cx.reduce_motion();
        let cur_offset_y = f32::from(self.scroll_handle.offset().y);

        let (width_px, opacity, alpha_base, animating, spawn_hide_timer) = {
            let mut st = state.borrow_mut();
            st.metrics = Some(metrics);

            // Reconcile hover when an occluding modal/menu opens on top of this scrollbar
            // or when wheel scrolling moves the thumb under a stationary cursor.
            if !st.dragging {
                let over_track = track_hitbox.is_hovered(window);
                let over_zone = over_track || proximity_hitbox.is_hovered(window);
                if (st.track_hovered || st.thumb_hovered) && !over_zone {
                    st.track_hovered = false;
                    st.thumb_hovered = false;
                    st.sync_level(now, reduce_motion);
                } else if over_track {
                    let mouse_y = f32::from(window.mouse_position().y);
                    st.thumb_hovered = mouse_y >= metrics.thumb_top
                        && mouse_y <= metrics.thumb_top + metrics.thumb_height;
                }
            }

            if !st.initialized {
                st.last_offset_y = cur_offset_y;
                st.initialized = true;
            } else if (cur_offset_y - st.last_offset_y).abs() > 0.25 {
                st.last_offset_y = cur_offset_y;
                if !st.dragging {
                    st.scrolling = true;
                    st.last_scroll_at = now;
                    st.sync_level(now, reduce_motion);
                }
            }

            let animating = st.advance_animation(now);
            let alpha_base = if st.dragging {
                ALPHA_ACTIVE
            } else if st.thumb_hovered {
                ALPHA_HOVER
            } else {
                ALPHA_NORMAL
            };
            let spawn_hide_timer = st.scrolling && st.hide_task.is_none();

            (st.width_px, st.opacity, alpha_base, animating, spawn_hide_timer)
        };

        let view_id = window.current_view();

        if spawn_hide_timer {
            let weak = Rc::downgrade(&state);
            let task = window.spawn(cx, async move |cx| {
                loop {
                    let remaining = {
                        let Some(rc) = weak.upgrade() else {
                            return;
                        };
                        let st = rc.borrow();
                        if !st.scrolling {
                            drop(st);
                            rc.borrow_mut().hide_task = None;
                            return;
                        }
                        HIDE_DELAY.saturating_sub(st.last_scroll_at.elapsed())
                    };
                    if remaining.is_zero() {
                        break;
                    }
                    cx.background_executor().timer(remaining).await;
                }

                let _ = cx.update(|_window, cx| {
                    if let Some(rc) = weak.upgrade() {
                        let mut st = rc.borrow_mut();
                        st.hide_task = None;
                        if st.scrolling && st.last_scroll_at.elapsed() >= HIDE_DELAY {
                            st.scrolling = false;
                            if st.sync_level(Instant::now(), cx.reduce_motion()) {
                                cx.notify(view_id);
                            }
                        }
                    }
                });
            });
            state.borrow_mut().hide_task = Some(task);
        }

        if animating {
            window.request_animation_frame();
        }

        // Single GPU rounded pill quad (skipped completely when invisible).
        let final_alpha = alpha_base * opacity;
        if final_alpha > 0.004 {
            let lightness = if self.is_dark { 230.0 / 255.0 } else { 0.0 };
            let thumb_color = Hsla {
                h: 0.0,
                s: 0.0,
                l: lightness,
                a: final_alpha,
            };
            let thumb_left = f32::from(bounds.right()) - (TRACK_WIDTH_PX + width_px) * 0.5;
            let thumb_bounds = Bounds::new(
                point(px(thumb_left), px(metrics.thumb_top)),
                size(px(width_px), px(metrics.thumb_height)),
            );
            let radius = px(width_px * 0.5);
            window.paint_quad(quad(
                thumb_bounds,
                Corners::all(radius),
                thumb_color,
                Edges::default(),
                transparent_black(),
                BorderStyle::default(),
            ));
        }

        // MouseDown: grab thumb or jump-to-click on track and enter drag scrubbing.
        {
            let state = state.clone();
            let scroll_handle = self.scroll_handle.clone();
            let track_hitbox = track_hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble
                    || event.button != MouseButton::Left
                    || !track_hitbox.is_hovered(window)
                {
                    return;
                }
                let mut st = state.borrow_mut();
                let Some(m) = st.metrics else {
                    return;
                };
                let click_y = f32::from(event.position.y);
                if click_y >= m.thumb_top && click_y <= m.thumb_top + m.thumb_height {
                    st.dragging = true;
                    st.drag_grab_offset_y = click_y - m.thumb_top;
                } else {
                    let target_thumb_top = click_y - m.thumb_height * 0.5;
                    let next_offset_y = offset_y_for_thumb_top(&m, target_thumb_top);
                    let cur = scroll_handle.offset();
                    scroll_handle.set_offset(point(cur.x, px(next_offset_y)));
                    st.last_offset_y = next_offset_y;
                    st.dragging = true;
                    st.drag_grab_offset_y = m.thumb_height * 0.5;
                }
                st.track_hovered = true;
                st.thumb_hovered = true;
                st.sync_level(Instant::now(), cx.reduce_motion());
                cx.notify(view_id);
                cx.stop_propagation();
            });
        }

        // MouseMove: 120Hz zero-lag thumb drag (Capture) + proximity/thumb hover (Bubble).
        {
            let state = state.clone();
            let scroll_handle = self.scroll_handle.clone();
            let track_hitbox = track_hitbox.clone();
            let proximity_hitbox = proximity_hitbox.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| match phase {
                DispatchPhase::Capture => {
                    let mut st = state.borrow_mut();
                    if !st.dragging {
                        return;
                    }
                    // Guard against button release outside the window.
                    if event.pressed_button != Some(MouseButton::Left) {
                        st.dragging = false;
                        st.track_hovered = false;
                        st.thumb_hovered = false;
                        st.scrolling = true;
                        st.last_scroll_at = Instant::now();
                        st.sync_level(Instant::now(), cx.reduce_motion());
                        cx.notify(view_id);
                        return;
                    }
                    if let Some(m) = st.metrics {
                        let mouse_y = f32::from(event.position.y);
                        let target_thumb_top = mouse_y - st.drag_grab_offset_y;
                        let next_offset_y = offset_y_for_thumb_top(&m, target_thumb_top);
                        let cur = scroll_handle.offset();
                        if (next_offset_y - f32::from(cur.y)).abs() > 0.01 {
                            scroll_handle.set_offset(point(cur.x, px(next_offset_y)));
                            st.last_offset_y = next_offset_y;
                            cx.notify(view_id);
                        }
                    }
                    cx.stop_propagation();
                }
                DispatchPhase::Bubble => {
                    let mut st = state.borrow_mut();
                    if st.dragging || event.pressed_button.is_some() {
                        return;
                    }
                    let over_track = track_hitbox.is_hovered(window);
                    let over_zone = over_track || proximity_hitbox.is_hovered(window);
                    let mouse_y = f32::from(event.position.y);
                    let over_thumb = over_track
                        && st.metrics.is_some_and(|m| {
                            mouse_y >= m.thumb_top && mouse_y <= m.thumb_top + m.thumb_height
                        });

                    if over_zone != st.track_hovered || over_thumb != st.thumb_hovered {
                        st.track_hovered = over_zone;
                        st.thumb_hovered = over_thumb;
                        st.sync_level(Instant::now(), cx.reduce_motion());
                        cx.notify(view_id);
                    }
                }
            });
        }

        // MouseUp: release active drag smoothly.
        {
            let state = state.clone();
            let track_hitbox = track_hitbox.clone();
            let proximity_hitbox = proximity_hitbox.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                let mut st = state.borrow_mut();
                if !st.dragging {
                    return;
                }
                st.dragging = false;
                let over_track = track_hitbox.is_hovered(window);
                let over_zone = over_track || proximity_hitbox.is_hovered(window);
                let mouse_y = f32::from(event.position.y);
                let over_thumb = over_track
                    && st.metrics.is_some_and(|m| {
                        mouse_y >= m.thumb_top && mouse_y <= m.thumb_top + m.thumb_height
                    });
                st.track_hovered = over_zone;
                st.thumb_hovered = over_thumb;
                let now = Instant::now();
                if !over_zone {
                    // Gracefully shrink Wide -> Thin and fade out after 800ms (matches Typora).
                    st.scrolling = true;
                    st.last_scroll_at = now;
                }
                st.sync_level(now, cx.reduce_motion());
                cx.notify(view_id);
                cx.stop_propagation();
            });
        }

        // MouseExit: clear hover cleanly when cursor leaves the window.
        {
            let state = state.clone();
            window.on_mouse_event(move |_event: &MouseExitEvent, phase, _window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let mut st = state.borrow_mut();
                if !st.dragging && (st.track_hovered || st.thumb_hovered) {
                    st.track_hovered = false;
                    st.thumb_hovered = false;
                    st.sync_level(Instant::now(), cx.reduce_motion());
                    cx.notify(view_id);
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_scrollable_returns_none() {
        assert_eq!(compute_thumb_metrics(0.0, 600.0, 0.0, 0.0, 42.0), None);
        assert_eq!(compute_thumb_metrics(0.0, 600.0, 0.0, 0.4, 42.0), None);
        assert_eq!(compute_thumb_metrics(0.0, 8.0, 0.0, 500.0, 42.0), None);
    }

    #[test]
    fn thumb_metrics_and_drag_roundtrip() {
        // 500px viewport, 1500px max scroll -> 2000px total content (25% visible).
        let m = compute_thumb_metrics(100.0, 500.0, -750.0, 1500.0, 42.0).expect("scrollable");
        assert!((m.track_top - 104.0).abs() < 1e-4);
        assert!((m.track_height - 492.0).abs() < 1e-4);
        assert!((m.thumb_height - 123.0).abs() < 1e-4);

        // At 50% scroll, thumb top sits halfway along scrollable track.
        let expected_mid = m.track_top + 0.5 * (m.track_height - m.thumb_height);
        assert!((m.thumb_top - expected_mid).abs() < 1e-4);

        // Inverse mapping recovers exact scroll offset.
        let recovered = offset_y_for_thumb_top(&m, m.thumb_top);
        assert!((recovered - (-750.0)).abs() < 1e-3);

        // Clamping at top and bottom bounds.
        assert!((offset_y_for_thumb_top(&m, -999.0) - 0.0).abs() < 1e-4);
        assert!((offset_y_for_thumb_top(&m, 9999.0) - (-1500.0)).abs() < 1e-4);
    }

    #[test]
    fn thumb_enforces_typora_minimum_height() {
        // Huge document: 500px viewport, 100_000px max scroll -> clamped to 42px minimum.
        let m = compute_thumb_metrics(0.0, 500.0, 0.0, 100_000.0, MIN_THUMB_EDITOR_PX)
            .expect("scrollable");
        assert!((m.thumb_height - MIN_THUMB_EDITOR_PX).abs() < 1e-4);

        let compact = compute_thumb_metrics(0.0, 300.0, 0.0, 50_000.0, MIN_THUMB_COMPACT_PX)
            .expect("scrollable");
        assert!((compact.thumb_height - MIN_THUMB_COMPACT_PX).abs() < 1e-4);
    }

    #[test]
    fn state_machine_levels_and_animation() {
        let mut st = ScrollbarState::new();
        let t0 = Instant::now();
        assert_eq!(st.desired_level(), ScrollbarLevel::Hidden);
        assert_eq!(st.opacity, 0.0);
        assert_eq!(st.width_px, THUMB_THIN_PX);

        // Scroll wakes to Thin (4px, opacity -> 1.0)
        st.scrolling = true;
        assert!(st.sync_level(t0, false));
        assert_eq!(st.level, ScrollbarLevel::Thin);
        assert!(st.advance_animation(t0 + Duration::from_millis(75)));
        assert!(st.opacity > 0.5 && st.opacity < 1.0);
        assert!((st.width_px - THUMB_THIN_PX).abs() < 1e-4);
        assert!(!st.advance_animation(t0 + Duration::from_millis(160)));
        assert!((st.opacity - 1.0).abs() < 1e-4);

        // Hover expands to Wide (8px, opacity stays 1.0)
        let t1 = t0 + Duration::from_millis(200);
        st.track_hovered = true;
        assert!(st.sync_level(t1, false));
        assert_eq!(st.level, ScrollbarLevel::Wide);
        assert!(st.advance_animation(t1 + Duration::from_millis(75)));
        assert!(st.width_px > THUMB_THIN_PX && st.width_px < THUMB_WIDE_PX);
        assert!(!st.advance_animation(t1 + Duration::from_millis(160)));
        assert!((st.width_px - THUMB_WIDE_PX).abs() < 1e-4);

        // Reduce motion snaps immediately with zero animation frames
        let t2 = t1 + Duration::from_millis(300);
        st.track_hovered = false;
        st.scrolling = false;
        assert!(st.sync_level(t2, true));
        assert_eq!(st.level, ScrollbarLevel::Hidden);
        assert_eq!(st.opacity, 0.0);
        assert_eq!(st.width_px, THUMB_THIN_PX);
        assert!(!st.advance_animation(t2));
    }

    #[test]
    fn mid_flight_reversal_does_not_jump() {
        let mut st = ScrollbarState::new();
        let t0 = Instant::now();
        st.track_hovered = true;
        st.sync_level(t0, false);

        // Advance halfway from Hidden (4px, 0.0) -> Wide (8px, 1.0)
        let t_mid = t0 + Duration::from_millis(75);
        assert!(st.advance_animation(t_mid));
        let mid_w = st.width_px;
        let mid_o = st.opacity;
        assert!(mid_w > THUMB_THIN_PX && mid_w < THUMB_WIDE_PX);
        assert!(mid_o > 0.0 && mid_o < 1.0);

        // Reverse immediately back to Hidden: starting point must equal exact current value
        st.track_hovered = false;
        assert!(st.sync_level(t_mid, false));
        assert!((st.anim_from_width - mid_w).abs() < 1e-4);
        assert!((st.anim_from_opacity - mid_o).abs() < 1e-4);
    }

    #[test]
    fn tiny_viewport_clamps_thumb_safely() {
        // 40px viewport -> 32px track; min_thumb 42px must clamp to track_height * 0.5 = 16px
        let m = compute_thumb_metrics(10.0, 40.0, -500.0, 1000.0, MIN_THUMB_EDITOR_PX)
            .expect("scrollable");
        assert!(m.thumb_height <= m.track_height);
        assert!((m.thumb_height - 16.0).abs() < 1e-4);
        assert!((m.thumb_top - (m.track_top + 8.0)).abs() < 1e-4);
    }
}
