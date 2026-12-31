use std::path::Path;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, ClipboardItem, Context, FontWeight, Pixels, Point, Window,
    WindowControlArea, div, ease_out_quint, prelude::*, px, rgb, rgba,
};

use crate::i18n::{tr, tr_theme_desc};
use crate::themes::builtin_themes;
use crate::ui::icons::{icon, sp};
use crate::ui::scrollbar::{wrap_flex_scrollable, wrap_sized_scrollable};
use crate::ui::workbench::{
    ContextMenuKind, ContextMenuState, JotWorkbench, PaletteMode, SettingsSection,
};

impl JotWorkbench {
    pub fn render_settings_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let section = self.settings_modal.unwrap_or(SettingsSection::General);
        let is_mac = cfg!(target_os = "macos");

        // Reference-inspired subtle tonal elevation:
        // In light mode: soft off-white canvas + crisp white cards;
        // In dark mode: deep canvas + subtly raised charcoal cards.
        let canvas_bg = if p.is_dark { p.bg } else { p.sidebar_bg };
        let card_bg = if p.is_dark { p.surface } else { p.bg };
        let sidebar_bg = p.sidebar_bg;

        let nav_items: &[(SettingsSection, &'static str, &'static str)] = &[
            (SettingsSection::General, "icons/sliders.svg", tr(lang, "settings.nav.general")),
            (
                SettingsSection::Appearance,
                "icons/palette.svg",
                tr(lang, "settings.nav.appearance"),
            ),
            (SettingsSection::Editor, "icons/edit.svg", tr(lang, "settings.nav.editor")),
            (SettingsSection::Files, "icons/folder.svg", tr(lang, "settings.nav.files")),
            (
                SettingsSection::Shortcuts,
                "icons/keyboard.svg",
                tr(lang, "settings.nav.shortcuts"),
            ),
        ];

        // Left navigation sidebar (fixed, never scrolls with content)
        let mut nav_list = div().flex().flex_col().gap(sp(2.0));
        for (i, &(sec, icon_path, label)) in nav_items.iter().enumerate() {
            let active = section == sec;
            nav_list = nav_list.child(
                div()
                    .id(("set-nav", i))
                    .relative()
                    .h(sp(34.0))
                    .px(sp(12.0))
                    .rounded(sp(6.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(sp(10.0))
                    .text_size(sp(13.0))
                    .bg(if active {
                        if p.is_dark {
                            p.surface_hover
                        } else {
                            p.border.opacity(0.45)
                        }
                    } else {
                        gpui::transparent_black()
                    })
                    .text_color(if active { p.heading } else { p.text })
                    .when(active, |d| d.font_weight(FontWeight::SEMIBOLD))
                    .hover(|s| {
                        if active {
                            s
                        } else {
                            s.bg(p.surface_hover.opacity(0.75))
                        }
                    })
                    .cursor_pointer()
                    .when(active, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left_0()
                                .top(sp(8.0))
                                .bottom(sp(8.0))
                                .w(sp(3.0))
                                .rounded(sp(2.0))
                                .bg(p.accent),
                        )
                    })
                    .child(icon(icon_path, 15.0, if active { p.accent } else { p.muted }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(label),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings_modal = Some(sec);
                        this.scroll_handles
                            .settings
                            .set_offset(gpui::point(px(0.0), px(0.0)));
                        cx.notify();
                    })),
            );
        }

        let nav = div()
            .w(sp(238.0))
            .flex_shrink_0()
            .h_full()
            .bg(sidebar_bg)
            .border_r_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .overflow_hidden()
            // Top safe drag strip so macOS traffic lights sit cleanly above Back button
            .child(
                div()
                    .h(px(if is_mac { 38.0 } else { 12.0 }))
                    .w_full()
                    .flex_shrink_0()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .px(sp(12.0))
                    .pb(sp(14.0))
                    .flex()
                    .flex_col()
                    .gap(sp(12.0))
                    // Pinned "Back to Editor" button (mirrors reference .wb-settings-back)
                    .child(
                        div()
                            .id("set-back-btn")
                            .h(sp(32.0))
                            .px(sp(10.0))
                            .rounded(sp(6.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(sp(7.0))
                            .text_size(sp(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.muted)
                            .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                            .cursor_pointer()
                            .child(icon("icons/arrow-left.svg", 14.0, p.muted))
                            .child(tr(lang, "settings.back"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.settings_modal = None;
                                this.copied_config_path = false;
                                this.focus_active_editor(window, cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .px(sp(10.0))
                            .text_size(sp(11.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.muted)
                            .child(tr(lang, "settings.title")),
                    )
                    .child(nav_list)
                    // Pinned bottom actions: Reset to Defaults + TOML config path
                    .child(
                        div()
                            .mt_auto()
                            .pt(sp(10.0))
                            .border_t_1()
                            .border_color(p.border.opacity(0.7))
                            .flex()
                            .flex_col()
                            .gap(sp(8.0))
                            .child(
                                div()
                                    .id("set-nav-reset-btn")
                                    .w_full()
                                    .h(sp(30.0))
                                    .px(sp(9.0))
                                    .rounded(sp(6.0))
                                    .bg(card_bg)
                                    .border_1()
                                    .border_color(p.border.opacity(0.9))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_center()
                                    .gap(sp(6.0))
                                    .text_size(sp(12.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.muted)
                                    .hover(|s| {
                                        s.border_color(rgb(if p.is_dark { 0xf87171 } else { 0xdc2626 }).opacity(0.55))
                                            .text_color(rgb(if p.is_dark { 0xf87171 } else { 0xdc2626 }))
                                            .bg(p.surface_hover)
                                    })
                                    .cursor_pointer()
                                    .child(icon("icons/rotate-ccw.svg", 12.5, p.muted))
                                    .child(tr(lang, "settings.resetDefaults"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.confirm_reset_settings = true;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(sp(5.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .px(sp(2.0))
                                            .child(
                                                div()
                                                    .text_size(sp(11.0))
                                                    .text_color(p.muted)
                                                    .child(tr(lang, "settings.configNote")),
                                            )
                                            .when(self.copied_config_path, |d| {
                                                d.child(
                                                    div()
                                                        .text_size(sp(10.5))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(p.accent)
                                                        .child(tr(lang, "settings.copied")),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .id("set-copy-toml")
                                            .w_full()
                                            .px(sp(8.0))
                                            .py(sp(6.0))
                                            .rounded(sp(6.0))
                                            .bg(card_bg)
                                            .border_1()
                                            .border_color(p.border.opacity(0.85))
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .gap(sp(6.0))
                                            .hover(|s| s.border_color(p.accent.opacity(0.55)))
                                            .cursor_pointer()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .text_size(sp(10.5))
                                                    .line_height(sp(14.5))
                                                    .text_color(p.muted)
                                                    .child("~/.config/jotmd/\nsettings.toml"),
                                            )
                                            .child(icon("icons/copy.svg", 13.0, p.muted))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    "~/.config/jotmd/settings.toml".to_string(),
                                                ));
                                                this.copied_config_path = true;
                                                this.show_toast(
                                                    tr(this.lang, "toast.copiedPath"),
                                                    cx,
                                                );
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    ),
            );

        let section_title = match section {
            SettingsSection::General => tr(lang, "settings.nav.general"),
            SettingsSection::Appearance => tr(lang, "settings.nav.appearance"),
            SettingsSection::Editor => tr(lang, "settings.nav.editor"),
            SettingsSection::Files => tr(lang, "settings.nav.files"),
            SettingsSection::Shortcuts => tr(lang, "settings.nav.shortcuts"),
        };

        let body = match section {
            SettingsSection::General => self.render_settings_general(card_bg, cx),
            SettingsSection::Appearance => self.render_settings_appearance(card_bg, cx),
            SettingsSection::Editor => self.render_settings_editor(card_bg, cx),
            SettingsSection::Files => self.render_settings_files(card_bg, cx),
            SettingsSection::Shortcuts => self.render_settings_shortcuts(card_bg),
        };

        // Full-panel integrated Settings surface with `.occlude()` so NO scroll or pointer event
        // ever leaks through to the editor behind it!
        div()
            .id("settings-panel-root")
            .occlude()
            .absolute()
            .inset_0()
            .bg(canvas_bg)
            .flex()
            .flex_row()
            .overflow_hidden()
            .child(nav)
            .child(
                // Right main column: FIXED non-scrolling header + independently scrolling body!
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .bg(canvas_bg)
                    // Pinned sticky header (NEVER scrolls away)
                    .child(
                        div()
                            .w_full()
                            .flex_shrink_0()
                            .px(sp(36.0))
                            .pt(sp(if is_mac { 22.0 } else { 18.0 }))
                            .pb(sp(14.0))
                            .border_b_1()
                            .border_color(p.border.opacity(0.7))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .window_control_area(WindowControlArea::Drag)
                                    .text_size(sp(21.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.heading)
                                    .child(section_title),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(sp(8.0))
                                    .child(
                                        div()
                                            .px(sp(6.0))
                                            .py(sp(2.0))
                                            .rounded(sp(4.0))
                                            .bg(card_bg)
                                            .border_1()
                                            .border_color(p.border.opacity(0.8))
                                            .text_size(sp(10.5))
                                            .text_color(p.muted)
                                            .child("Esc"),
                                    )
                                    .child(
                                        div()
                                            .id("set-close-x")
                                            .w(sp(28.0))
                                            .h(sp(28.0))
                                            .rounded(sp(6.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .hover(|s| s.bg(p.surface_hover))
                                            .cursor_pointer()
                                            .child(icon("icons/x.svg", 15.0, p.muted))
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.settings_modal = None;
                                                this.copied_config_path = false;
                                                this.focus_active_editor(window, cx);
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    // Independent scrollable body (cannot scroll the header or background editor!)
                    .child(wrap_flex_scrollable(
                        "settings-content-scrollbar",
                        &self.scroll_handles.settings,
                        p.is_dark,
                        false,
                        div()
                            .id("settings-content-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll_handles.settings)
                            .child(
                                div()
                                    .w_full()
                                    .px(sp(36.0))
                                    .py(sp(22.0))
                                    .child(
                                        div()
                                            .w_full()
                                            .max_w(sp(740.0))
                                            .pb(sp(36.0))
                                            .flex()
                                            .flex_col()
                                            .gap(sp(20.0))
                                            .child(body),
                                    ),
                            ),
                    )),
            )
            .with_animation(
                "settings-panel-enter",
                Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
                |el, delta| el.opacity(0.45 + 0.55 * delta),
            )
    }

    pub fn render_reset_confirm_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let danger = rgb(if p.is_dark { 0xf87171 } else { 0xdc2626 });

        div()
            .id("reset-confirm-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .bg(rgba(0x00000066))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| {
                this.confirm_reset_settings = false;
                cx.notify();
            }))
            .child(
                div()
                    .id("reset-confirm-card")
                    .occlude()
                    .w(sp(420.0))
                    .p(sp(22.0))
                    .rounded(sp(12.0))
                    .bg(p.bg)
                    .border_1()
                    .border_color(p.border)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(sp(16.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap(sp(12.0))
                            .child(
                                div()
                                    .w(sp(36.0))
                                    .h(sp(36.0))
                                    .rounded(sp(9.0))
                                    .bg(danger.opacity(if p.is_dark { 0.16 } else { 0.10 }))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .flex_shrink_0()
                                    .child(icon("icons/alert-triangle.svg", 18.0, danger.into())),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(sp(15.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.heading)
                                            .child(tr(lang, "settings.resetConfirmTitle")),
                                    )
                                    .child(
                                        div()
                                            .mt(sp(6.0))
                                            .text_size(sp(12.5))
                                            .line_height(sp(18.5))
                                            .text_color(p.muted)
                                            .child(tr(lang, "settings.resetConfirmDesc")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_end()
                            .gap(sp(8.0))
                            .pt(sp(4.0))
                            .child(
                                div()
                                    .id("reset-cancel-btn")
                                    .h(sp(32.0))
                                    .px(sp(14.0))
                                    .rounded(sp(7.0))
                                    .bg(p.surface)
                                    .border_1()
                                    .border_color(p.border)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(sp(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .hover(|s| s.bg(p.surface_hover))
                                    .cursor_pointer()
                                    .child(tr(lang, "settings.resetConfirmCancel"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.confirm_reset_settings = false;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .id("reset-ok-btn")
                                    .h(sp(32.0))
                                    .px(sp(14.0))
                                    .rounded(sp(7.0))
                                    .bg(danger)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(sp(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(gpui::white())
                                    .hover(|s| s.opacity(0.9))
                                    .cursor_pointer()
                                    .child(tr(lang, "settings.resetConfirmOk"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.reset_to_defaults(cx);
                                    })),
                            ),
                    )
                    .with_animation(
                        "reset-confirm-enter",
                        Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
                        |el, delta| el.opacity(delta).mt(sp((1.0 - delta) * 10.0)),
                    ),
            )
    }

    fn settings_group(&self, title: &str, card_bg: gpui::Hsla, rows: Vec<gpui::Div>) -> gpui::Div {
        let p = self.theme.palette;
        let len = rows.len();
        let mut card = div()
            .w_full()
            .rounded(sp(9.0))
            .bg(card_bg)
            .border_1()
            .border_color(p.border)
            .overflow_hidden()
            .flex()
            .flex_col();

        for (idx, row) in rows.into_iter().enumerate() {
            let is_last = idx + 1 == len;
            card = card.child(
                row.when(!is_last, |d| {
                    d.border_b_1().border_color(p.border.opacity(0.65))
                }),
            );
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(sp(7.0))
            .child(
                div()
                    .px(sp(2.0))
                    .text_size(sp(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.muted)
                    .child(title.to_string()),
            )
            .child(card)
    }

    fn setting_row(&self, label: &str, desc: Option<&str>, control: gpui::Div) -> gpui::Div {
        let p = self.theme.palette;
        div()
            .w_full()
            .min_h(sp(50.0))
            .px(sp(16.0))
            .py(sp(11.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(sp(18.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(sp(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.heading)
                            .child(label.to_string()),
                    )
                    .when_some(desc, |d, txt| {
                        d.child(
                            div()
                                .mt(sp(2.0))
                                .text_size(sp(12.0))
                                .line_height(sp(17.0))
                                .text_color(p.muted)
                                .child(txt.to_string()),
                        )
                    }),
            )
            .child(div().flex_shrink_0().child(control))
    }

    fn toggle_pill(
        &self,
        id: &'static str,
        checked: bool,
        on_toggle: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let p = self.theme.palette;
        div().child(
            div()
                .id(id)
                .w(sp(38.0))
                .h(sp(22.0))
                .p(sp(2.0))
                .rounded_full()
                .bg(if checked {
                    p.accent
                } else if p.is_dark {
                    p.surface_hover
                } else {
                    p.border
                })
                .border_1()
                .border_color(if checked {
                    p.accent
                } else {
                    p.border
                })
                .flex()
                .flex_row()
                .items_center()
                .when(checked, |d| d.justify_end())
                .cursor_pointer()
                .child(div().w(sp(16.0)).h(sp(16.0)).rounded_full().bg(gpui::white()))
                .on_click(cx.listener(move |this, _, _, cx| on_toggle(this, cx))),
        )
    }

    fn segmented_choice(
        &self,
        id_prefix: &'static str,
        options: &[(&'static str, &'static str)],
        active_val: &str,
        on_select: impl Fn(&mut Self, &'static str, &mut Context<Self>) + 'static + Clone,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let p = self.theme.palette;
        let active_bg = if p.is_dark { p.surface_hover } else { p.bg };
        let mut bar = div()
            .flex()
            .flex_row()
            .gap(sp(2.0))
            .p(sp(2.0))
            .rounded(sp(7.0))
            .bg(if p.is_dark { p.sidebar_bg } else { p.surface })
            .border_1()
            .border_color(p.border);

        for (i, &(val, label)) in options.iter().enumerate() {
            let active = val == active_val;
            let cb = on_select.clone();
            bar = bar.child(
                div()
                    .id((id_prefix, i))
                    .px(sp(10.0))
                    .py(sp(4.0))
                    .rounded(sp(5.0))
                    .text_size(sp(12.0))
                    .bg(if active {
                        active_bg
                    } else {
                        gpui::transparent_black()
                    })
                    .when(active, |d| {
                        d.border_1()
                            .border_color(p.border.opacity(0.8))
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .text_color(if active { p.heading } else { p.muted })
                    .hover(|s| {
                        if active {
                            s
                        } else {
                            s.text_color(p.text)
                        }
                    })
                    .cursor_pointer()
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| cb(this, val, cx))),
            );
        }
        bar
    }

    fn stepper_control(
        &self,
        id_prefix: &'static str,
        value_label: String,
        on_dec: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        on_inc: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let p = self.theme.palette;
        div()
            .flex()
            .flex_row()
            .items_center()
            .rounded(sp(7.0))
            .bg(if p.is_dark { p.sidebar_bg } else { p.surface })
            .border_1()
            .border_color(p.border)
            .overflow_hidden()
            .child(
                div()
                    .id((id_prefix, 0usize))
                    .w(sp(28.0))
                    .h(sp(26.0))
                    .border_r_1()
                    .border_color(p.border.opacity(0.75))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(sp(13.0))
                    .text_color(p.muted)
                    .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                    .cursor_pointer()
                    .child("−")
                    .on_click(cx.listener(move |this, _, _, cx| on_dec(this, cx))),
            )
            .child(
                div()
                    .min_w(sp(56.0))
                    .px(sp(6.0))
                    .text_center()
                    .text_size(sp(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.heading)
                    .child(value_label),
            )
            .child(
                div()
                    .id((id_prefix, 1usize))
                    .w(sp(28.0))
                    .h(sp(26.0))
                    .border_l_1()
                    .border_color(p.border.opacity(0.75))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(sp(13.0))
                    .text_color(p.muted)
                    .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                    .cursor_pointer()
                    .child("+")
                    .on_click(cx.listener(move |this, _, _, cx| on_inc(this, cx))),
            )
    }

    fn render_settings_general(&self, card_bg: gpui::Hsla, cx: &mut Context<Self>) -> gpui::Div {
        let lang = self.lang;
        let p = self.theme.palette;
        let lang_opts = [
            ("auto", tr(lang, "settings.language.auto")),
            ("zh-CN", tr(lang, "settings.language.zh")),
            ("en", tr(lang, "settings.language.en")),
        ];
        let mode_opts = [
            ("auto", tr(lang, "settings.colorMode.auto")),
            ("light", tr(lang, "settings.colorMode.light")),
            ("dark", tr(lang, "settings.colorMode.dark")),
        ];

        div()
            .flex()
            .flex_col()
            .gap(sp(20.0))
            .child(self.settings_group(
                tr(lang, "settings.group.general"),
                card_bg,
                vec![
                    self.setting_row(
                        tr(lang, "settings.language"),
                        Some(tr(lang, "settings.languageDesc")),
                        self.segmented_choice(
                            "set-lang",
                            &lang_opts,
                            &self.settings.general.language,
                            |this, v, cx| this.set_language(v, cx),
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.colorMode"),
                        Some(tr(lang, "settings.colorModeDesc")),
                        self.segmented_choice(
                            "set-mode-gen",
                            &mode_opts,
                            &self.settings.appearance.mode,
                            |this, v, cx| this.set_appearance_mode(v, cx),
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.autoSave"),
                        Some(tr(lang, "settings.autoSaveDesc")),
                        self.toggle_pill(
                            "set-autosave-gen",
                            self.settings.files.auto_save,
                            |this, cx| {
                                this.settings.files.auto_save = !this.settings.files.auto_save;
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.resetDefaults"),
                        Some(tr(lang, "settings.resetDefaultsDesc")),
                        div().child(
                            div()
                                .id("set-gen-reset-btn")
                                .h(sp(30.0))
                                .px(sp(12.0))
                                .rounded(sp(7.0))
                                .bg(if p.is_dark { p.sidebar_bg } else { p.surface })
                                .border_1()
                                .border_color(rgb(if p.is_dark { 0xf87171 } else { 0xdc2626 }).opacity(0.45))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(sp(6.0))
                                .text_size(sp(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(if p.is_dark { 0xf87171 } else { 0xdc2626 }))
                                .hover(|s| {
                                    s.bg(rgb(if p.is_dark { 0xf87171 } else { 0xdc2626 }).opacity(0.12))
                                })
                                .cursor_pointer()
                                .child(icon(
                                    "icons/rotate-ccw.svg",
                                    13.0,
                                    rgb(if p.is_dark { 0xf87171 } else { 0xdc2626 }).into(),
                                ))
                                .child(tr(lang, "settings.resetDefaultsBtn"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.confirm_reset_settings = true;
                                    cx.notify();
                                })),
                        ),
                    ),
                ],
            ))
            .child(
                div()
                    .p(sp(16.0))
                    .rounded(sp(9.0))
                    .bg(card_bg)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(sp(12.0))
                    .child(
                        div()
                            .w(sp(30.0))
                            .h(sp(30.0))
                            .rounded(sp(7.0))
                            .bg(p.accent.opacity(0.14))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .child(icon("icons/sparkles.svg", 15.0, p.accent)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(sp(13.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.heading)
                                    .child(tr(lang, "settings.aboutRuntime")),
                            )
                            .child(
                                div()
                                    .mt(sp(4.0))
                                    .text_size(sp(12.0))
                                    .line_height(sp(18.0))
                                    .text_color(p.muted)
                                    .child(tr(lang, "settings.aboutRuntimeDesc")),
                            ),
                    ),
            )
    }

    fn render_settings_appearance(&self, card_bg: gpui::Hsla, cx: &mut Context<Self>) -> gpui::Div {
        let p = self.theme.palette;
        let lang = self.lang;
        let mode_opts = [
            ("auto", tr(lang, "settings.colorMode.auto")),
            ("light", tr(lang, "settings.colorMode.light")),
            ("dark", tr(lang, "settings.colorMode.dark")),
        ];

        let mut theme_grid = div().flex().flex_row().flex_wrap().gap(sp(10.0));
        for (i, t) in builtin_themes().into_iter().enumerate() {
            let active = self.theme.id == t.id;
            let prefer_dark = self.settings.appearance.mode == "dark"
                || (self.settings.appearance.mode == "auto" && self.system_dark);
            let swatch = match t.scheme {
                crate::themes::ThemeScheme::DarkOnly => t.dark,
                crate::themes::ThemeScheme::LightOnly => t.light,
                crate::themes::ThemeScheme::Auto => {
                    if prefer_dark {
                        t.dark
                    } else {
                        t.light
                    }
                }
            };
            let scheme_badge = match t.scheme {
                crate::themes::ThemeScheme::DarkOnly => Some(tr(lang, "theme.scheme.darkOnly")),
                crate::themes::ThemeScheme::LightOnly => Some(tr(lang, "theme.scheme.lightOnly")),
                crate::themes::ThemeScheme::Auto => None,
            };
            let tid = t.id;
            theme_grid = theme_grid.child(
                div()
                    .id(("theme-card", i))
                    .w(sp(240.0))
                    .p(sp(10.0))
                    .rounded(sp(9.0))
                    .bg(card_bg)
                    .border_1()
                    .border_color(if active { p.accent } else { p.border })
                    .hover(|s| if active { s } else { s.border_color(p.muted.opacity(0.6)) })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_theme_id(tid, cx);
                    }))
                    // Realistic miniature window preview (sidebar + paper + heading + accent)
                    .child(
                        div()
                            .h(sp(62.0))
                            .mb(sp(8.0))
                            .rounded(sp(6.0))
                            .bg(swatch.bg)
                            .border_1()
                            .border_color(swatch.border)
                            .overflow_hidden()
                            .flex()
                            .flex_row()
                            .child(
                                div()
                                    .w(sp(34.0))
                                    .h_full()
                                    .bg(swatch.sidebar_bg)
                                    .border_r_1()
                                    .border_color(swatch.border)
                                    .p(sp(6.0))
                                    .flex()
                                    .flex_col()
                                    .gap(sp(4.0))
                                    .child(
                                        div()
                                            .w(sp(16.0))
                                            .h(sp(3.0))
                                            .rounded(sp(2.0))
                                            .bg(swatch.accent.opacity(0.75)),
                                    )
                                    .child(
                                        div()
                                            .w(sp(20.0))
                                            .h(sp(3.0))
                                            .rounded(sp(2.0))
                                            .bg(swatch.muted.opacity(0.45)),
                                    )
                                    .child(
                                        div()
                                            .w(sp(14.0))
                                            .h(sp(3.0))
                                            .rounded(sp(2.0))
                                            .bg(swatch.muted.opacity(0.3)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .p(sp(8.0))
                                    .flex()
                                    .flex_col()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(sp(12.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(swatch.heading)
                                            .child("Heading"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(sp(4.0))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .gap(sp(4.0))
                                                    .child(
                                                        div()
                                                            .w(sp(30.0))
                                                            .h(sp(4.0))
                                                            .rounded(sp(2.0))
                                                            .bg(swatch.accent),
                                                    )
                                                    .child(
                                                        div()
                                                            .w(sp(58.0))
                                                            .h(sp(4.0))
                                                            .rounded(sp(2.0))
                                                            .bg(swatch.text.opacity(0.5)),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .w(sp(74.0))
                                                    .h(sp(3.5))
                                                    .rounded(sp(2.0))
                                                    .bg(swatch.text.opacity(0.28)),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(sp(6.0))
                                    .child(
                                        div()
                                            .text_size(sp(13.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(if active { p.accent } else { p.heading })
                                            .child(t.name),
                                    )
                                    .when_some(scheme_badge, |d, badge| {
                                        d.child(
                                            div()
                                                .px(sp(5.0))
                                                .py(sp(1.0))
                                                .rounded(sp(4.0))
                                                .bg(if p.is_dark {
                                                    p.sidebar_bg
                                                } else {
                                                    p.surface
                                                })
                                                .border_1()
                                                .border_color(p.border.opacity(0.85))
                                                .text_size(sp(10.0))
                                                .text_color(p.muted)
                                                .child(badge),
                                        )
                                    }),
                            )
                            .when(active, |d| {
                                d.child(
                                    div()
                                        .w(sp(18.0))
                                        .h(sp(18.0))
                                        .rounded_full()
                                        .bg(p.accent)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(icon("icons/check.svg", 11.0, gpui::white().into())),
                                )
                            }),
                    )
                    .child(
                        div()
                            .mt(sp(3.0))
                            .text_size(sp(11.0))
                            .line_height(sp(15.0))
                            .text_color(p.muted)
                            .child(tr_theme_desc(lang, t.id)),
                    ),
            );
        }

        let zoom_pct = (self.zoom_level() * 100.0).round() as u32;
        let zoomed = zoom_pct != 100;
        let width_mode_opts = [
            ("auto", tr(lang, "settings.contentWidth.auto")),
            ("fixed", tr(lang, "settings.contentWidth.fixed")),
        ];
        let active_width_mode = if self.settings.appearance.auto_fit_width {
            "auto"
        } else {
            "fixed"
        };

        let mut typography_rows = vec![
            self.setting_row(
                tr(lang, "settings.fontSize"),
                None,
                self.stepper_control(
                    "set-fs",
                    format!("{}px", self.settings.appearance.font_size),
                    |this, cx| {
                        this.settings.appearance.font_size =
                            this.settings.appearance.font_size.saturating_sub(1).max(12);
                        this.persist_and_sync_settings(cx);
                    },
                    |this, cx| {
                        this.settings.appearance.font_size =
                            (this.settings.appearance.font_size + 1).min(24);
                        this.persist_and_sync_settings(cx);
                    },
                    cx,
                ),
            ),
            self.setting_row(
                tr(lang, "settings.lineHeight"),
                None,
                self.stepper_control(
                    "set-lh",
                    format!("{:.2}", self.settings.appearance.line_height),
                    |this, cx| {
                        this.settings.appearance.line_height =
                            (this.settings.appearance.line_height - 0.05).max(1.3);
                        this.persist_and_sync_settings(cx);
                    },
                    |this, cx| {
                        this.settings.appearance.line_height =
                            (this.settings.appearance.line_height + 0.05).min(2.2);
                        this.persist_and_sync_settings(cx);
                    },
                    cx,
                ),
            ),
            self.setting_row(
                tr(lang, "settings.contentWidth"),
                Some(tr(lang, "settings.contentWidthDesc")),
                self.segmented_choice(
                    "set-cw-mode",
                    &width_mode_opts,
                    active_width_mode,
                    |this, v, cx| {
                        this.settings.appearance.auto_fit_width = v == "auto";
                        this.persist_and_sync_settings(cx);
                    },
                    cx,
                ),
            ),
        ];

        if !self.settings.appearance.auto_fit_width {
            typography_rows.push(self.setting_row(
                tr(lang, "settings.maxContentWidth"),
                Some(tr(lang, "settings.maxContentWidthDesc")),
                self.stepper_control(
                    "set-cw",
                    format!("{}px", self.settings.appearance.content_width),
                    |this, cx| {
                        this.settings.appearance.content_width = this
                            .settings
                            .appearance
                            .content_width
                            .saturating_sub(40)
                            .max(560);
                        this.persist_and_sync_settings(cx);
                    },
                    |this, cx| {
                        this.settings.appearance.content_width =
                            (this.settings.appearance.content_width + 40).min(1600);
                        this.persist_and_sync_settings(cx);
                    },
                    cx,
                ),
            ));
        }

        div()
            .flex()
            .flex_col()
            .gap(sp(20.0))
            .child(self.settings_group(
                tr(lang, "settings.group.appearance"),
                card_bg,
                vec![
                    self.setting_row(
                        tr(lang, "settings.colorMode"),
                        Some(tr(lang, "settings.colorModeDesc")),
                        self.segmented_choice(
                            "set-mode-app",
                            &mode_opts,
                            &self.settings.appearance.mode,
                            |this, v, cx| this.set_appearance_mode(v, cx),
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.interfaceZoom"),
                        Some(tr(lang, "settings.interfaceZoomDesc")),
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(sp(8.0))
                            .when(zoomed, |d| {
                                d.child(
                                    div()
                                        .id("set-zoom-reset-btn")
                                        .h(sp(28.0))
                                        .px(sp(9.0))
                                        .rounded(sp(6.0))
                                        .bg(p.accent.opacity(0.12))
                                        .border_1()
                                        .border_color(p.accent.opacity(0.35))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(sp(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(p.accent)
                                        .hover(|s| s.bg(p.accent.opacity(0.2)))
                                        .cursor_pointer()
                                        .child(tr(lang, "settings.zoomReset"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.zoom_reset(cx);
                                        })),
                                )
                            })
                            .child(self.stepper_control(
                                "set-zoom",
                                format!("{}%", zoom_pct),
                                |this, cx| this.zoom_out(cx),
                                |this, cx| this.zoom_in(cx),
                                cx,
                            )),
                    ),
                ],
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(sp(8.0))
                    .child(
                        div()
                            .px(sp(2.0))
                            .text_size(sp(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.muted)
                            .child(tr(lang, "settings.builtinThemes")),
                    )
                    .child(theme_grid),
            )
            .child(self.settings_group(
                tr(lang, "settings.group.typography"),
                card_bg,
                typography_rows,
            ))
            .child(self.settings_group(
                tr(lang, "settings.group.workspace"),
                card_bg,
                vec![
                    self.setting_row(
                        tr(lang, "settings.showToolbar"),
                        Some(tr(lang, "settings.showToolbarDesc")),
                        self.toggle_pill(
                            "set-toolbar",
                            self.settings.appearance.show_toolbar,
                            |this, cx| {
                                this.settings.appearance.show_toolbar =
                                    !this.settings.appearance.show_toolbar;
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.showStatusBar"),
                        None,
                        self.toggle_pill(
                            "set-sb",
                            self.settings.appearance.status_bar,
                            |this, cx| {
                                this.settings.appearance.status_bar =
                                    !this.settings.appearance.status_bar;
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.autoHideStatusBar"),
                        Some(tr(lang, "settings.autoHideStatusBarDesc")),
                        self.toggle_pill(
                            "set-sb-hide",
                            self.settings.appearance.status_bar_auto_hide,
                            |this, cx| {
                                this.settings.appearance.status_bar_auto_hide =
                                    !this.settings.appearance.status_bar_auto_hide;
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                ],
            ))
    }

    fn render_settings_editor(&self, card_bg: gpui::Hsla, cx: &mut Context<Self>) -> gpui::Div {
        let lang = self.lang;
        let eol_opts = [("lf", "Unix (LF)"), ("crlf", "Windows (CRLF)")];

        div()
            .flex()
            .flex_col()
            .gap(sp(20.0))
            .child(self.settings_group(
                tr(lang, "settings.group.typing"),
                card_bg,
                vec![
                    self.setting_row(
                        tr(lang, "settings.autoPairMd"),
                        Some(tr(lang, "settings.autoPairMdDesc")),
                        self.toggle_pill(
                            "set-pair-md",
                            self.settings.editor.auto_pair_markdown,
                            |this, cx| {
                                this.settings.editor.auto_pair_markdown =
                                    !this.settings.editor.auto_pair_markdown;
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.autoPairBrackets"),
                        Some(tr(lang, "settings.autoPairBracketsDesc")),
                        self.toggle_pill(
                            "set-pair-br",
                            self.settings.editor.auto_pair_brackets,
                            |this, cx| {
                                this.settings.editor.auto_pair_brackets =
                                    !this.settings.editor.auto_pair_brackets;
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.autoNumbering"),
                        Some(tr(lang, "settings.autoNumberingDesc")),
                        self.toggle_pill(
                            "set-autonum",
                            self.settings.editor.auto_numbering,
                            |this, cx| {
                                this.settings.editor.auto_numbering =
                                    !this.settings.editor.auto_numbering;
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                ],
            ))
            .child(self.settings_group(
                tr(lang, "settings.group.formatting"),
                card_bg,
                vec![
                    self.setting_row(
                        tr(lang, "settings.fenceLineNumbers"),
                        None,
                        self.toggle_pill(
                            "set-fence-ln",
                            self.settings.editor.show_line_numbers_for_fence,
                            |this, cx| {
                                this.settings.editor.show_line_numbers_for_fence =
                                    !this.settings.editor.show_line_numbers_for_fence;
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.defaultLineEnding"),
                        None,
                        self.segmented_choice(
                            "set-eol",
                            &eol_opts,
                            &self.settings.editor.line_ending,
                            |this, v, cx| {
                                this.settings.editor.line_ending = v.to_string();
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                    self.setting_row(
                        tr(lang, "settings.insertFinalNewline"),
                        None,
                        self.toggle_pill(
                            "set-eof-nl",
                            self.settings.editor.insert_final_newline,
                            |this, cx| {
                                this.settings.editor.insert_final_newline =
                                    !this.settings.editor.insert_final_newline;
                                this.persist_and_sync_settings(cx);
                            },
                            cx,
                        ),
                    ),
                ],
            ))
    }

    fn render_settings_files(&self, card_bg: gpui::Hsla, cx: &mut Context<Self>) -> gpui::Div {
        let lang = self.lang;
        div().flex().flex_col().gap(sp(20.0)).child(self.settings_group(
            tr(lang, "settings.group.storage"),
            card_bg,
            vec![
                self.setting_row(
                    tr(lang, "settings.autoSave"),
                    Some(tr(lang, "settings.autoSaveDesc")),
                    self.toggle_pill(
                        "set-autosave-f",
                        self.settings.files.auto_save,
                        |this, cx| {
                            this.settings.files.auto_save = !this.settings.files.auto_save;
                            this.persist_and_sync_settings(cx);
                        },
                        cx,
                    ),
                ),
                self.setting_row(
                    tr(lang, "settings.showHiddenFiles"),
                    Some(tr(lang, "settings.showHiddenFilesDesc")),
                    self.toggle_pill(
                        "set-hidden-f",
                        self.settings.files.show_hidden_files,
                        |this, cx| {
                            this.settings.files.show_hidden_files =
                                !this.settings.files.show_hidden_files;
                            this.persist_and_sync_settings(cx);
                            this.refresh_file_tree(cx);
                        },
                        cx,
                    ),
                ),
                self.setting_row(
                    tr(lang, "settings.imageAssetsFolder"),
                    Some(tr(lang, "settings.imageAssetsFolderDesc")),
                    div().w(sp(164.0)).child(self.assets_folder_input.clone()),
                ),
            ],
        ))
    }

    fn render_settings_shortcuts(&self, card_bg: gpui::Hsla) -> gpui::Div {
        let p = self.theme.palette;
        let lang = self.lang;
        let rows_data = [
            ("Cmd/Ctrl + /", tr(lang, "menu.sourceMode")),
            ("F8", tr(lang, "menu.focusMode")),
            ("F9", tr(lang, "menu.typewriterMode")),
            ("Cmd/Ctrl + Shift + Enter", tr(lang, "menu.zenMode")),
            ("Cmd/Ctrl + Shift + P", tr(lang, "menu.commandPalette")),
            ("Cmd/Ctrl + Shift + O", tr(lang, "menu.quickOpen")),
            ("Cmd/Ctrl + Shift + F", tr(lang, "menu.globalSearch")),
            ("Cmd/Ctrl + F / Alt + F", tr(lang, "menu.find")),
            ("Cmd/Ctrl + Shift + L", tr(lang, "menu.sidebar")),
            ("Cmd/Ctrl + Shift + 1", tr(lang, "menu.detail")),
            ("Cmd/Ctrl + Alt + \\", tr(lang, "menu.splitView")),
            ("Cmd/Ctrl + = / -", tr(lang, "menu.zoomIn")),
            ("Cmd/Ctrl + Shift + 0", tr(lang, "menu.zoomReset")),
            ("Cmd/Ctrl + 1 .. 6 / 0", tr(lang, "menu.h1")),
            ("Cmd/Ctrl + B / I / U", tr(lang, "menu.strong")),
            ("Cmd/Ctrl + Shift + `", tr(lang, "menu.inlineCode")),
            ("Cmd/Ctrl + K", tr(lang, "menu.hyperlink")),
            ("Cmd/Ctrl + Alt + T / C / B", tr(lang, "menu.table")),
            ("Alt + Up / Down", "Move Line Up / Down"),
            ("Cmd/Ctrl + S / Shift + S", tr(lang, "menu.save")),
        ];

        let rows: Vec<gpui::Div> = rows_data
            .into_iter()
            .map(|(keys, desc)| {
                div()
                    .w_full()
                    .px(sp(16.0))
                    .py(sp(10.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(div().text_size(sp(13.0)).text_color(p.text).child(desc))
                    .child(
                        div()
                            .px(sp(7.0))
                            .py(sp(2.5))
                            .rounded(sp(5.0))
                            .bg(p.sidebar_bg)
                            .border_1()
                            .border_color(p.border)
                            .text_size(sp(11.0))
                            .text_color(p.muted)
                            .child(keys),
                    )
            })
            .collect();

        self.settings_group(tr(lang, "settings.group.shortcuts"), card_bg, rows)
    }

    pub fn render_export_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;

        let item = |id: &'static str, icon_path: &'static str, title: &'static str, desc: &'static str| {
            div()
                .id(id)
                .w_full()
                .p(sp(12.0))
                .rounded(sp(8.0))
                .bg(p.surface)
                .border_1()
                .border_color(p.border)
                .hover(|s| s.border_color(p.accent.opacity(0.65)).bg(p.surface_hover))
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_start()
                .gap(sp(11.0))
                .child(
                    div()
                        .w(sp(30.0))
                        .h(sp(30.0))
                        .rounded(sp(6.0))
                        .bg(p.bg)
                        .border_1()
                        .border_color(p.border.opacity(0.8))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .child(icon(icon_path, 15.0, p.accent)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(sp(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.heading)
                                .child(title),
                        )
                        .child(
                            div()
                                .mt(sp(2.0))
                                .text_size(sp(12.0))
                                .text_color(p.muted)
                                .child(desc),
                        ),
                )
        };

        div()
            .id("export-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .bg(rgba(0x00000058))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| {
                this.export_modal = false;
                cx.notify();
            }))
            .child(
                div()
                    .id("export-card")
                    .occlude()
                    .w(sp(470.0))
                    .p(sp(20.0))
                    .rounded(sp(12.0))
                    .bg(p.bg)
                    .border_1()
                    .border_color(p.border)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(sp(9.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .mb(sp(4.0))
                            .child(
                                div()
                                    .text_size(sp(16.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.heading)
                                    .child(tr(lang, "export.title")),
                            )
                            .child(
                                div()
                                    .id("exp-close")
                                    .w(sp(26.0))
                                    .h(sp(26.0))
                                    .rounded(sp(6.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|s| s.bg(p.surface_hover))
                                    .cursor_pointer()
                                    .child(icon("icons/x.svg", 14.0, p.muted))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.export_modal = false;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        item(
                            "exp-styled",
                            "icons/file-code.svg",
                            tr(lang, "export.styledHtml"),
                            tr(lang, "export.styledHtmlDesc"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.export_modal = false;
                            this.prompt_export_html(true, window, cx);
                        })),
                    )
                    .child(
                        item(
                            "exp-plain",
                            "icons/file-text.svg",
                            tr(lang, "export.plainHtml"),
                            tr(lang, "export.plainHtmlDesc"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.export_modal = false;
                            this.prompt_export_html(false, window, cx);
                        })),
                    )
                    .child(
                        item(
                            "exp-pdf",
                            "icons/printer.svg",
                            tr(lang, "export.printPdf"),
                            tr(lang, "export.printPdfDesc"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.export_modal = false;
                            this.open_print_preview_in_browser(cx);
                        })),
                    )
                    .child(
                        item(
                            "exp-copy",
                            "icons/copy.svg",
                            tr(lang, "export.copyHtml"),
                            tr(lang, "export.copyHtmlDesc"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.export_modal = false;
                            this.copy_active_html(cx);
                        })),
                    )
                    .with_animation(
                        "export-card-enter",
                        Animation::new(Duration::from_millis(145)).with_easing(ease_out_quint()),
                        |el, delta| el.opacity(delta).mt(sp((1.0 - delta) * 10.0)),
                    ),
            )
    }

    pub fn render_palette_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let mode = self.palette_mode.unwrap_or(PaletteMode::Commands);
        let query = self.palette_input.read(cx).text().trim().to_lowercase();

        let mut list = div()
            .w_full()
            .p(sp(6.0))
            .flex()
            .flex_col()
            .gap(sp(2.0));

        match mode {
            PaletteMode::Commands => {
                let cmds = self.filtered_commands(&query);
                if cmds.is_empty() {
                    list = list.child(
                        div()
                            .py(sp(22.0))
                            .text_center()
                            .text_size(sp(12.5))
                            .text_color(p.muted)
                            .child(tr(lang, "palette.noCommands")),
                    );
                } else {
                    for (idx, cmd) in cmds.into_iter().enumerate() {
                        let selected = idx == self.palette_selected;
                        let cmd_id = cmd.id;
                        list = list.child(
                            div()
                                .id(("pal-cmd", idx))
                                .px(sp(10.0))
                                .py(sp(7.5))
                                .rounded(sp(7.0))
                                .bg(if selected {
                                    p.accent.opacity(0.14)
                                } else {
                                    gpui::transparent_black()
                                })
                                .hover(|s| s.bg(p.surface_hover))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(sp(10.0))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.palette_mode = None;
                                    this.execute_command_id(cmd_id, window, cx);
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(sp(8.0))
                                        .child(
                                            div()
                                                .px(sp(6.0))
                                                .py(sp(1.5))
                                                .rounded(sp(4.0))
                                                .bg(p.surface)
                                                .text_size(sp(10.5))
                                                .text_color(p.muted)
                                                .child(cmd.category),
                                        )
                                        .child(
                                            div()
                                                .text_size(sp(13.0))
                                                .text_color(if selected { p.heading } else { p.text })
                                                .child(cmd.label),
                                        ),
                                )
                                .when(!cmd.shortcut.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .px(sp(6.0))
                                            .py(sp(1.5))
                                            .rounded(sp(4.0))
                                            .bg(p.surface)
                                            .border_1()
                                            .border_color(p.border)
                                            .text_size(sp(10.5))
                                            .text_color(p.muted)
                                            .child(cmd.shortcut),
                                    )
                                }),
                        );
                    }
                }
            }
            PaletteMode::QuickOpen => {
                let files = self.filtered_quick_open_files(&query);
                if files.is_empty() {
                    list = list.child(
                        div()
                            .py(sp(22.0))
                            .text_center()
                            .text_size(sp(12.5))
                            .text_color(p.muted)
                            .child(tr(lang, "palette.noFiles")),
                    );
                } else {
                    for (idx, file) in files.into_iter().take(40).enumerate() {
                        let selected = idx == self.palette_selected;
                        let path = file.path.clone();
                        list = list.child(
                            div()
                                .id(("pal-file", idx))
                                .px(sp(10.0))
                                .py(sp(7.0))
                                .rounded(sp(7.0))
                                .bg(if selected {
                                    p.accent.opacity(0.14)
                                } else {
                                    gpui::transparent_black()
                                })
                                .hover(|s| s.bg(p.surface_hover))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(sp(10.0))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.palette_mode = None;
                                    this.open_file_path(&path, window, cx);
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(sp(7.0))
                                        .child(icon("icons/file-text.svg", 14.0, p.muted))
                                        .child(
                                            div()
                                                .text_size(sp(13.0))
                                                .text_color(if selected { p.heading } else { p.text })
                                                .child(file.name),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(sp(11.0))
                                        .text_color(p.muted)
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .child(file.relative_path),
                                ),
                        );
                    }
                }
            }
        }

        div()
            .id("palette-overlay")
            .occlude()
            .absolute()
            .inset_0()
            .pt(sp(76.0))
            .bg(rgba(0x00000048))
            .flex()
            .items_start()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| {
                this.palette_mode = None;
                cx.notify();
            }))
            .child(
                div()
                    .id("palette-card")
                    .occlude()
                    .w(sp(580.0))
                    .rounded(sp(12.0))
                    .bg(p.bg)
                    .border_1()
                    .border_color(p.border)
                    .shadow_lg()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .px(sp(12.0))
                            .py(sp(10.0))
                            .border_b_1()
                            .border_color(p.border)
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(sp(8.0))
                            .child(icon(
                                if mode == PaletteMode::Commands {
                                    "icons/command.svg"
                                } else {
                                    "icons/search.svg"
                                },
                                15.0,
                                p.muted,
                            ))
                            .child(div().flex_1().min_w_0().child(self.palette_input.clone())),
                    )
                    .child(wrap_sized_scrollable(
                        "palette-list-scrollbar",
                        &self.scroll_handles.palette,
                        p.is_dark,
                        div()
                            .id("palette-list-scroll")
                            .w_full()
                            .max_h(sp(360.0))
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll_handles.palette)
                            .child(list),
                    ))
                    .with_animation(
                        "palette-card-enter",
                        Animation::new(Duration::from_millis(135)).with_easing(ease_out_quint()),
                        |el, delta| el.opacity(delta).mt(sp((1.0 - delta) * -8.0)),
                    ),
            )
    }

    pub fn render_slash_menu(
        &self,
        origin: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let items: &[(&'static str, &'static str)] = &[
            ("h1", tr(lang, "menu.h1")),
            ("h2", tr(lang, "menu.h2")),
            ("h3", tr(lang, "menu.h3")),
            ("table", tr(lang, "menu.table")),
            ("fence", tr(lang, "menu.codeFence")),
            ("math", tr(lang, "menu.mathBlock")),
            ("mermaid", tr(lang, "menu.mermaid")),
            ("task", tr(lang, "menu.task")),
            ("quote", tr(lang, "menu.quote")),
            ("note", tr(lang, "menu.alertNote")),
            ("toc", tr(lang, "menu.toc")),
            ("hr", tr(lang, "menu.hr")),
            ("fm", tr(lang, "menu.frontMatter")),
        ];

        let mut menu_items = div().w_full().p(sp(5.0)).flex().flex_col();

        for (i, &(action_id, label)) in items.iter().enumerate() {
            menu_items = menu_items.child(
                div()
                    .id(("slash-it", i))
                    .px(sp(10.0))
                    .py(sp(6.0))
                    .rounded(sp(6.0))
                    .text_size(sp(12.5))
                    .text_color(p.text)
                    .hover(|s| s.bg(p.surface_hover))
                    .cursor_pointer()
                    .child(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_slash_command(action_id, window, cx);
                    })),
            );
        }

        div()
            .id("slash-menu")
            .occlude()
            .absolute()
            .left(origin.x.clamp(px(16.0), px(720.0)))
            .top(origin.y.clamp(px(48.0), px(420.0)))
            .w(sp(230.0))
            .rounded(sp(9.0))
            .bg(p.bg)
            .border_1()
            .border_color(p.border)
            .shadow_lg()
            .overflow_hidden()
            .child(wrap_sized_scrollable(
                "slash-menu-scrollbar",
                &self.scroll_handles.slash_menu,
                p.is_dark,
                div()
                    .id("slash-menu-scroll")
                    .w_full()
                    .max_h(sp(300.0))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll_handles.slash_menu)
                    .child(menu_items),
            ))
    }

    pub fn render_context_menu(
        &self,
        state: ContextMenuState,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;

        let mut card = div()
            .id("ctx-menu-card")
            .occlude()
            .absolute()
            .left(state.position.x.clamp(px(8.0), px(960.0)))
            .top(state.position.y.clamp(px(40.0), px(520.0)))
            .w(sp(220.0))
            .p(sp(5.0))
            .rounded(sp(9.0))
            .bg(p.bg)
            .border_1()
            .border_color(p.border)
            .shadow_lg()
            .flex()
            .flex_col()
            .on_click(|_, _, cx| cx.stop_propagation());

        let mitem = |id: &'static str, label: &'static str, danger: bool| {
            div()
                .id(id)
                .px(sp(10.0))
                .py(sp(6.0))
                .rounded(sp(6.0))
                .text_size(sp(12.5))
                .text_color(if danger {
                    gpui::rgb(0xdc2626).into()
                } else {
                    p.text
                })
                .hover(move |s| {
                    if danger {
                        s.bg(rgba(0xdc262624))
                    } else {
                        s.bg(p.surface_hover)
                    }
                })
                .cursor_pointer()
                .child(label)
        };
        let sep = || div().h(sp(1.0)).mx(sp(6.0)).my(sp(4.0)).bg(p.border.opacity(0.75));

        match state.kind {
            ContextMenuKind::Editor => {
                card = card
                    .child(mitem("cm-bold", tr(lang, "menu.strong"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| {
                                ed.cmd_inline_wrap("**", "**", "bold", cx)
                            });
                            cx.notify();
                        }),
                    ))
                    .child(mitem("cm-em", tr(lang, "menu.emphasis"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| {
                                ed.cmd_inline_wrap("*", "*", "italic", cx)
                            });
                            cx.notify();
                        }),
                    ))
                    .child(mitem("cm-code", tr(lang, "menu.inlineCode"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| {
                                ed.cmd_inline_wrap("`", "`", "code", cx)
                            });
                            cx.notify();
                        }),
                    ))
                    .child(mitem("cm-link", tr(lang, "menu.hyperlink"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| ed.cmd_hyperlink(cx));
                            cx.notify();
                        }),
                    ))
                    .child(sep())
                    .child(mitem("cm-tbl", tr(lang, "menu.table"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| ed.cmd_insert_table(cx));
                            cx.notify();
                        }),
                    ))
                    .child(mitem("cm-fence", tr(lang, "menu.codeFence"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| ed.cmd_insert_code_fence(cx));
                            cx.notify();
                        }),
                    ))
                    .child(mitem("cm-math", tr(lang, "menu.mathBlock"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| ed.cmd_insert_math_block(cx));
                            cx.notify();
                        }),
                    ))
                    .child(mitem("cm-mmd", tr(lang, "menu.mermaid"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| ed.cmd_insert_mermaid(cx));
                            cx.notify();
                        }),
                    ))
                    .child(sep())
                    .child(mitem("cm-cjk", tr(lang, "menu.cjkSpacing"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| ed.cmd_cjk_spacing(cx));
                            cx.notify();
                        }),
                    ))
                    .child(mitem("cm-html", tr(lang, "export.copyHtml"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.copy_active_html(cx);
                            cx.notify();
                        }),
                    ))
                    .child(mitem("cm-src", tr(lang, "menu.sourceMode"), false).on_click(
                        cx.listener(|t, _, _, cx| {
                            t.context_menu = None;
                            t.toggle_source_mode(cx);
                        }),
                    ));
            }
            ContextMenuKind::FileTree { path, is_dir } => {
                let p_open = path.clone();
                let p_new = if is_dir {
                    path.clone()
                } else {
                    Path::new(&path)
                        .parent()
                        .map(|d| d.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.clone())
                };
                let p_dup = path.clone();
                let p_copy = path.clone();
                let p_rev = path.clone();
                let p_trash = path;

                if !is_dir {
                    card = card.child(
                        mitem("ft-cm-open", tr(lang, "menu.openFile"), false).on_click(
                            cx.listener(move |t, _, window, cx| {
                                t.context_menu = None;
                                t.open_file_path(&p_open, window, cx);
                            }),
                        ),
                    );
                }
                card = card
                    .child(mitem("ft-cm-new", tr(lang, "sidebar.newFile"), false).on_click(
                        cx.listener(move |t, _, window, cx| {
                            t.context_menu = None;
                            t.create_new_file_in_dir(&p_new, window, cx);
                        }),
                    ))
                    .when(!is_dir, |d| {
                        d.child(
                            mitem("ft-cm-dup", tr(lang, "ctx.duplicate"), false).on_click(
                                cx.listener(move |t, _, window, cx| {
                                    t.context_menu = None;
                                    t.duplicate_tree_file(&p_dup, window, cx);
                                }),
                            ),
                        )
                    })
                    .child(mitem("ft-cm-copy", tr(lang, "ctx.copyPath"), false).on_click(
                        cx.listener(move |t, _, _, cx| {
                            t.context_menu = None;
                            cx.write_to_clipboard(ClipboardItem::new_string(p_copy.clone()));
                            t.show_toast(tr(t.lang, "toast.copiedPath"), cx);
                            cx.notify();
                        }),
                    ))
                    .child(
                        mitem("ft-cm-reveal", tr(lang, "detail.revealInFinder"), false).on_click(
                            cx.listener(move |t, _, _, cx| {
                                t.context_menu = None;
                                cx.reveal_path(Path::new(&p_rev));
                                cx.notify();
                            }),
                        ),
                    )
                    .child(sep())
                    .child(
                        mitem("ft-cm-trash", tr(lang, "ctx.moveToTrash"), true).on_click(
                            cx.listener(move |t, _, _, cx| {
                                t.context_menu = None;
                                t.trash_tree_path(&p_trash, cx);
                            }),
                        ),
                    );
            }
        }

        div()
            .id("ctx-menu-backdrop")
            .occlude()
            .absolute()
            .inset_0()
            .on_click(cx.listener(|this, _, _, cx| {
                this.context_menu = None;
                cx.notify();
            }))
            .child(card)
    }

    pub fn render_wordcount_popover(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let s = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.stats.clone())
            .unwrap_or_default();

        let row = |k: &'static str, v: String| {
            div()
                .py(sp(3.5))
                .flex()
                .flex_row()
                .justify_between()
                .text_size(sp(12.0))
                .child(div().text_color(p.muted).child(k))
                .child(div().font_weight(FontWeight::MEDIUM).text_color(p.heading).child(v))
        };

        let read_time = if s.reading_time_minutes == 0 {
            tr(lang, "status.lessThanMin").to_string()
        } else {
            format!("{} {}", s.reading_time_minutes, tr(lang, "status.minSuffix"))
        };

        div()
            .id("wordcount-popover")
            .occlude()
            .absolute()
            .bottom(sp(34.0))
            .right(sp(12.0))
            .w(sp(244.0))
            .p(sp(14.0))
            .rounded(sp(11.0))
            .bg(p.bg)
            .border_1()
            .border_color(p.border)
            .shadow_lg()
            .flex()
            .flex_col()
            .child(
                div()
                    .mb(sp(8.0))
                    .pb(sp(6.0))
                    .border_b_1()
                    .border_color(p.border.opacity(0.65))
                    .text_size(sp(12.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.heading)
                    .child(tr(lang, "status.docStats")),
            )
            .child(row(tr(lang, "status.wordsLabel"), s.words.to_string()))
            .child(row(tr(lang, "detail.characters"), s.chars_with_spaces.to_string()))
            .child(row(tr(lang, "status.charsNoSpace"), s.chars_without_spaces.to_string()))
            .child(row(tr(lang, "status.cjkLabel"), s.cjk_chars.to_string()))
            .child(row(tr(lang, "detail.paragraphs"), s.paragraphs.to_string()))
            .child(row(tr(lang, "detail.lines"), s.lines.to_string()))
            .child(row(tr(lang, "status.readingTime"), read_time))
    }
}
