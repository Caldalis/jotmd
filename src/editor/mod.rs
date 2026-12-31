use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, Font, FontStyle, FontWeight,
    GlobalElementId, Hsla, IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, Pixels, Point, ScrollHandle, SharedString, StrikethroughStyle, Style,
    TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, WrappedLine, actions, div, fill,
    img, point, prelude::*, px, relative, rgb, rgba, size,
};
use regex::RegexBuilder;
use unicode_segmentation::UnicodeSegmentation;

use crate::core::markdown_stats::{OutlineHeading, extract_outline};
use crate::core::settings::AppSettings;
use crate::markdown::ast::{
    AlertKind, DocBlock, ListKind, TableAlign, parse_blocks, parse_inline_segments,
};
use crate::markdown::commands::{
    add_cjk_latin_spacing, clamp_char_boundary, closing_pair_for, insert_block_snippet,
    line_bounds_at, line_col_at, move_line, offset_for_line, set_heading_level, smart_enter,
    toggle_inline_wrap, toggle_line_prefix, toggle_task_checkbox,
};
use crate::renderers::images::load_local_image;
use crate::renderers::math::render_latex;
use crate::renderers::mermaid::render_mermaid;
use crate::renderers::syntax::highlight_code_lines;
use crate::themes::{HeadingStyle, ResolvedTheme, color_to_css_hex};
use crate::ui::icons::icon;
use crate::ui::scrollbar::OverlayScrollbar;

actions!(
    editor,
    [
        EdBackspace,
        EdDelete,
        EdEnter,
        EdTab,
        EdShiftTab,
        EdLeft,
        EdRight,
        EdUp,
        EdDown,
        EdPageUp,
        EdPageDown,
        EdSelectLeft,
        EdSelectRight,
        EdSelectUp,
        EdSelectDown,
        EdWordLeft,
        EdWordRight,
        EdLineStart,
        EdLineEnd,
        EdDocStart,
        EdDocEnd,
        EdSelectAll,
        EdUndo,
        EdRedo,
        EdCopy,
        EdCut,
        EdPaste,
        EdMoveLineUp,
        EdMoveLineDown,
        EdBold,
        EdItalic,
        EdUnderline,
        EdStrike,
        EdHighlight,
        EdInlineCode,
        EdInlineMath,
        EdLink,
        EdHeading0,
        EdHeading1,
        EdHeading2,
        EdHeading3,
        EdHeading4,
        EdHeading5,
        EdHeading6,
        EdInsertTable,
        EdInsertCodeFence,
        EdInsertMathBlock,
        EdInsertMermaid,
        EdInsertQuote,
        EdInsertBullet,
        EdInsertOrdered,
        EdInsertTask,
        EdInsertAlertNote,
        EdInsertToc,
        EdInsertHr,
        EdInsertFrontMatter,
    ]
);

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum EditorEvent {
    ContentChanged,
    SelectionChanged { line: usize, col: usize, selected_chars: usize },
    SlashTrigger(Point<Pixels>),
    OpenLink(String),
    CopyToast,
}

pub struct PaintedLineEntry {
    pub bounds: Bounds<Pixels>,
    pub line_height: Pixels,
    pub wrapped_line: WrappedLine,
    pub doc_range: Range<usize>,
    /// If `Some`, maps each UTF-8 byte index in `wrapped_line.text` -> UTF-8 byte offset in doc.
    /// Length is `wrapped_line.text.len() + 1`.
    /// If `None`, direct 1:1 mapping `doc_range.start + display_idx`.
    pub display_to_doc: Option<Vec<usize>>,
    pub links: Vec<(Range<usize>, String)>,
}

fn map_doc_to_display(
    doc_range: &Range<usize>,
    display_to_doc: &Option<Vec<usize>>,
    doc_offset: usize,
) -> Option<usize> {
    if doc_offset < doc_range.start || doc_offset > doc_range.end {
        return None;
    }
    if let Some(map) = display_to_doc {
        let mut best = 0usize;
        for (di, &doc_pos) in map.iter().enumerate() {
            if doc_pos <= doc_offset {
                best = di;
            } else {
                break;
            }
        }
        Some(best)
    } else {
        Some(doc_offset.saturating_sub(doc_range.start))
    }
}

impl PaintedLineEntry {
    fn display_to_doc_offset(&self, display_idx: usize) -> usize {
        if let Some(map) = &self.display_to_doc {
            map.get(display_idx)
                .copied()
                .unwrap_or_else(|| map.last().copied().unwrap_or(self.doc_range.end))
        } else {
            (self.doc_range.start + display_idx).min(self.doc_range.end)
        }
    }

    fn doc_to_display_offset(&self, doc_offset: usize) -> Option<usize> {
        map_doc_to_display(&self.doc_range, &self.display_to_doc, doc_offset)
    }
}

#[derive(Default)]
pub struct EditorPaintCache {
    pub entries: Vec<PaintedLineEntry>,
    pub canvas_bounds: Option<Bounds<Pixels>>,
}

pub struct MarkdownEditor {
    focus_handle: FocusHandle,
    scroll_handle: ScrollHandle,
    content: String,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    preferred_x: Option<Pixels>,
    is_selecting: bool,
    undo_stack: Vec<(String, Range<usize>)>,
    redo_stack: Vec<(String, Range<usize>)>,
    pub doc_path: Option<String>,
    pub source_mode: bool,
    pub focus_mode: bool,
    pub typewriter_mode: bool,
    pub read_only: bool,
    pub theme: ResolvedTheme,
    pub settings: AppSettings,
    pub find_query: String,
    pub find_case_sensitive: bool,
    pub find_regex: bool,
    pub find_matches: Rc<Vec<Range<usize>>>,
    pub active_find_idx: Option<usize>,
    cached_blocks: Rc<Vec<DocBlock>>,
    cached_outline: Rc<Vec<OutlineHeading>>,
    paint_cache: Rc<RefCell<EditorPaintCache>>,
    scroll_anim: Option<(f32, f32, Instant, f32, f32)>,
    caret_visible: bool,
    caret_epoch: u64,
}

impl EventEmitter<EditorEvent> for MarkdownEditor {}

impl MarkdownEditor {
    pub fn new(
        initial_content: String,
        doc_path: Option<String>,
        theme: ResolvedTheme,
        settings: AppSettings,
        cx: &mut Context<Self>,
    ) -> Self {
        let blocks = parse_blocks(&initial_content);
        let outline = extract_outline(&initial_content);
        let initial_cursor = initial_cursor_after_frontmatter(&blocks);
        Self {
            focus_handle: cx.focus_handle(),
            scroll_handle: ScrollHandle::new(),
            content: initial_content,
            selected_range: initial_cursor..initial_cursor,
            selection_reversed: false,
            marked_range: None,
            preferred_x: None,
            is_selecting: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            doc_path,
            source_mode: false,
            focus_mode: false,
            typewriter_mode: false,
            read_only: false,
            theme,
            settings,
            find_query: String::new(),
            find_case_sensitive: false,
            find_regex: false,
            find_matches: Rc::new(Vec::new()),
            active_find_idx: None,
            cached_blocks: Rc::new(blocks),
            cached_outline: Rc::new(outline),
            paint_cache: Rc::new(RefCell::new(EditorPaintCache::default())),
            scroll_anim: None,
            caret_visible: true,
            caret_epoch: 0,
        }
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    pub fn cursor_line_col(&self) -> (usize, usize) {
        line_col_at(&self.content, self.cursor_offset())
    }

    pub fn selected_char_count(&self) -> usize {
        if self.selected_range.is_empty() {
            0
        } else {
            let s = clamp_char_boundary(&self.content, self.selected_range.start);
            let e = clamp_char_boundary(&self.content, self.selected_range.end);
            self.content[s..e].chars().count()
        }
    }

    pub fn set_content_external(
        &mut self,
        content: String,
        doc_path: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.content = content;
        self.doc_path = doc_path;
        self.rebuild_blocks();
        let start = initial_cursor_after_frontmatter(&self.cached_blocks);
        self.selected_range = start..start;
        self.selection_reversed = false;
        self.marked_range = None;
        self.preferred_x = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.recompute_find_matches();
        cx.notify();
    }

    pub fn restore_snapshot(&mut self, content: String, cx: &mut Context<Self>) {
        self.push_undo();
        self.content = content;
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        self.rebuild_blocks();
        self.recompute_find_matches();
        cx.emit(EditorEvent::ContentChanged);
        cx.notify();
    }

    pub fn apply_theme_and_settings(
        &mut self,
        theme: ResolvedTheme,
        settings: AppSettings,
        cx: &mut Context<Self>,
    ) {
        self.theme = theme;
        self.settings = settings;
        cx.notify();
    }

    pub fn jump_to_offset(&mut self, offset: usize, cx: &mut Context<Self>) {
        let pos = clamp_char_boundary(&self.content, offset);
        self.selected_range = pos..pos;
        self.selection_reversed = false;
        self.preferred_x = None;
        self.reset_caret_blink(cx);
        self.scroll_cursor_into_view(true, cx);
        self.emit_selection(cx);
        cx.notify();
    }

    fn start_smooth_scroll(&mut self, target_y: Pixels, duration_secs: f32, cx: &mut Context<Self>) {
        let max_scroll = f32::from(self.scroll_handle.max_offset().y).max(0.0);
        let clamped_target = f32::from(target_y).clamp(-max_scroll, 0.0);
        let cur_y = f32::from(self.scroll_handle.offset().y);
        if (clamped_target - cur_y).abs() < 18.0 {
            self.scroll_anim = None;
            let cur = self.scroll_handle.offset();
            self.scroll_handle.set_offset(point(cur.x, px(clamped_target)));
            return;
        }
        self.scroll_anim = Some((cur_y, clamped_target, Instant::now(), duration_secs, cur_y));
        cx.notify();
    }

    fn reset_caret_blink(&mut self, cx: &mut Context<Self>) {
        self.caret_visible = true;
        self.caret_epoch = self.caret_epoch.wrapping_add(1);
        let epoch = self.caret_epoch;
        cx.spawn(async move |weak, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(530))
                    .await;
                let keep_going = cx.update(|cx| {
                    weak.update(cx, |this, cx| {
                        if this.caret_epoch != epoch || !this.selected_range.is_empty() {
                            return false;
                        }
                        this.caret_visible = !this.caret_visible;
                        cx.notify();
                        true
                    })
                    .unwrap_or(false)
                });
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn scroll_cursor_into_view(&mut self, align_near_top: bool, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        let viewport = self.scroll_handle.bounds();
        if viewport.size.height <= px(10.0) {
            return;
        }
        let target_bounds = {
            let cache = self.paint_cache.borrow();
            cache
                .entries
                .iter()
                .find(|e| cursor >= e.doc_range.start && cursor <= e.doc_range.end)
                .map(|e| e.bounds)
        };
        let Some(tb) = target_bounds else {
            return;
        };
        let cur = self.scroll_handle.offset();
        if self.typewriter_mode {
            let desired_y = viewport.top() + viewport.size.height * 0.45;
            let delta = desired_y - tb.top();
            let next_y = (cur.y + delta).min(px(0.0));
            self.start_smooth_scroll(next_y, 0.14, cx);
        } else if align_near_top {
            let desired_y = viewport.top() + px(64.0);
            let delta = desired_y - tb.top();
            let next_y = (cur.y + delta).min(px(0.0));
            self.start_smooth_scroll(next_y, 0.18, cx);
        } else if tb.top() < viewport.top() + px(36.0) {
            let delta = (viewport.top() + px(48.0)) - tb.top();
            let next_y = (cur.y + delta).min(px(0.0));
            self.start_smooth_scroll(next_y, 0.12, cx);
        } else if tb.bottom() > viewport.bottom() - px(36.0) {
            let delta = (viewport.bottom() - px(48.0)) - tb.bottom();
            let next_y = (cur.y + delta).min(px(0.0));
            self.start_smooth_scroll(next_y, 0.12, cx);
        }
    }

    fn on_page_up(&mut self, _: &EdPageUp, _: &mut Window, cx: &mut Context<Self>) {
        let vp = self.scroll_handle.bounds();
        let step = (vp.size.height * 0.82).max(px(200.0));
        let base_y = self
            .scroll_anim
            .map(|(_, target, _, _, _)| px(target))
            .unwrap_or_else(|| self.scroll_handle.offset().y);
        let next_y = (base_y + step).min(px(0.0));
        self.start_smooth_scroll(next_y, 0.16, cx);
    }

    fn on_page_down(&mut self, _: &EdPageDown, _: &mut Window, cx: &mut Context<Self>) {
        let vp = self.scroll_handle.bounds();
        let step = (vp.size.height * 0.82).max(px(200.0));
        let base_y = self
            .scroll_anim
            .map(|(_, target, _, _, _)| px(target))
            .unwrap_or_else(|| self.scroll_handle.offset().y);
        let max_scroll = self.scroll_handle.max_offset().y;
        let next_y = (base_y - step).max(-max_scroll);
        self.start_smooth_scroll(next_y, 0.16, cx);
    }

    pub fn jump_to_line(&mut self, line: usize, cx: &mut Context<Self>) {
        let offset = offset_for_line(&self.content, line);
        self.jump_to_offset(offset, cx);
    }

    pub fn update_find(
        &mut self,
        query: String,
        case_sensitive: bool,
        use_regex: bool,
        cx: &mut Context<Self>,
    ) {
        self.find_query = query;
        self.find_case_sensitive = case_sensitive;
        self.find_regex = use_regex;
        self.recompute_find_matches();
        if !self.find_matches.is_empty() {
            self.active_find_idx = Some(0);
            let r = self.find_matches[0].clone();
            self.selected_range = r;
            self.selection_reversed = false;
        } else {
            self.active_find_idx = None;
        }
        cx.notify();
    }

    pub fn find_next(&mut self, backwards: bool, cx: &mut Context<Self>) {
        if self.find_matches.is_empty() {
            return;
        }
        let len = self.find_matches.len();
        let next = match self.active_find_idx {
            Some(i) if backwards => (i + len - 1) % len,
            Some(i) => (i + 1) % len,
            None => 0,
        };
        self.active_find_idx = Some(next);
        self.selected_range = self.find_matches[next].clone();
        self.selection_reversed = false;
        self.scroll_cursor_into_view(false, cx);
        self.emit_selection(cx);
        cx.notify();
    }

    pub fn replace_current(&mut self, replacement: &str, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        let Some(idx) = self.active_find_idx else {
            return;
        };
        let Some(range) = self.find_matches.get(idx).cloned() else {
            return;
        };
        self.push_undo();
        let mut next = String::with_capacity(self.content.len() + replacement.len());
        next.push_str(&self.content[..range.start]);
        next.push_str(replacement);
        next.push_str(&self.content[range.end..]);
        let end_pos = range.start + replacement.len();
        self.content = next;
        self.selected_range = end_pos..end_pos;
        self.rebuild_blocks();
        self.recompute_find_matches();
        if !self.find_matches.is_empty() {
            self.active_find_idx = Some(idx.min(self.find_matches.len() - 1));
        } else {
            self.active_find_idx = None;
        }
        cx.emit(EditorEvent::ContentChanged);
        cx.notify();
    }

    pub fn replace_all(&mut self, replacement: &str, cx: &mut Context<Self>) -> usize {
        if self.read_only || self.find_matches.is_empty() {
            return 0;
        }
        let count = self.find_matches.len();
        self.push_undo();
        let mut out = String::with_capacity(self.content.len());
        let mut last = 0usize;
        for r in self.find_matches.iter() {
            if r.start >= last && r.end <= self.content.len() {
                out.push_str(&self.content[last..r.start]);
                out.push_str(replacement);
                last = r.end;
            }
        }
        out.push_str(&self.content[last..]);
        self.content = out;
        self.selected_range = 0..0;
        self.rebuild_blocks();
        self.recompute_find_matches();
        self.active_find_idx = None;
        cx.emit(EditorEvent::ContentChanged);
        cx.notify();
        count
    }

    fn recompute_find_matches(&mut self) {
        let mut matches = Vec::new();
        if self.find_query.is_empty() {
            self.find_matches = Rc::new(matches);
            self.active_find_idx = None;
            return;
        }
        let pattern = if self.find_regex {
            self.find_query.clone()
        } else {
            regex::escape(&self.find_query)
        };
        if let Ok(re) = RegexBuilder::new(&pattern)
            .case_insensitive(!self.find_case_sensitive)
            .build()
        {
            for m in re.find_iter(&self.content) {
                if m.start() < m.end() {
                    matches.push(m.start()..m.end());
                    if matches.len() >= 2000 {
                        break;
                    }
                }
            }
        }
        self.find_matches = Rc::new(matches);
    }

    fn rebuild_blocks(&mut self) {
        self.cached_blocks = Rc::new(parse_blocks(&self.content));
        self.cached_outline = Rc::new(extract_outline(&self.content));
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= 64 {
            self.undo_stack.remove(0);
        }
        self.undo_stack
            .push((self.content.clone(), self.selected_range.clone()));
        self.redo_stack.clear();
    }

    fn apply_mutation(
        &mut self,
        next_content: String,
        next_selection: Range<usize>,
        cx: &mut Context<Self>,
    ) {
        if self.read_only {
            return;
        }
        self.push_undo();
        self.content = next_content;
        let s = clamp_char_boundary(&self.content, next_selection.start);
        let e = clamp_char_boundary(&self.content, next_selection.end);
        self.selected_range = s.min(e)..s.max(e);
        self.selection_reversed = false;
        self.marked_range = None;
        self.preferred_x = None;
        self.rebuild_blocks();
        self.recompute_find_matches();
        self.reset_caret_blink(cx);
        cx.emit(EditorEvent::ContentChanged);
        self.emit_selection(cx);
        cx.notify();
    }

    fn emit_selection(&self, cx: &mut Context<Self>) {
        let (line, col) = self.cursor_line_col();
        cx.emit(EditorEvent::SelectionChanged {
            line,
            col,
            selected_chars: self.selected_char_count(),
        });
    }

    // --- Public Markdown Formatting Commands ---

    pub fn cmd_heading(&mut self, level: u8, cx: &mut Context<Self>) {
        let (next, sel) = set_heading_level(&self.content, self.cursor_offset(), level);
        self.apply_mutation(next, sel, cx);
    }

    pub fn cmd_inline_wrap(
        &mut self,
        before: &str,
        after: &str,
        placeholder: &str,
        cx: &mut Context<Self>,
    ) {
        let (next, sel) =
            toggle_inline_wrap(&self.content, self.selected_range.clone(), before, after, placeholder);
        self.apply_mutation(next, sel, cx);
    }

    pub fn cmd_hyperlink(&mut self, cx: &mut Context<Self>) {
        let s = clamp_char_boundary(&self.content, self.selected_range.start);
        let e = clamp_char_boundary(&self.content, self.selected_range.end);
        let label = if s < e { &self.content[s..e] } else { "link text" };
        let snippet = format!("[{}](https://)", label);
        let mut out = String::with_capacity(self.content.len() + snippet.len());
        out.push_str(&self.content[..s]);
        out.push_str(&snippet);
        out.push_str(&self.content[e..]);
        let url_start = s + label.len() + 3;
        let url_end = url_start + "https://".len();
        self.apply_mutation(out, url_start..url_end, cx);
    }

    pub fn cmd_line_prefix(&mut self, prefix: &str, cx: &mut Context<Self>) {
        let (next, sel) = toggle_line_prefix(&self.content, self.cursor_offset(), prefix);
        self.apply_mutation(next, sel, cx);
    }

    pub fn cmd_insert_block(&mut self, snippet: &str, cursor_offset: usize, cx: &mut Context<Self>) {
        let (next, sel) =
            insert_block_snippet(&self.content, self.cursor_offset(), snippet, cursor_offset);
        self.apply_mutation(next, sel, cx);
    }

    pub fn cmd_insert_table(&mut self, cx: &mut Context<Self>) {
        let snippet = "| Column 1 | Column 2 | Column 3 |\n| :--- | :---: | ---: |\n| Cell 1 | Cell 2 | Cell 3 |\n| Cell 4 | Cell 5 | Cell 6 |";
        self.cmd_insert_block(snippet, 2, cx);
    }

    pub fn cmd_insert_code_fence(&mut self, cx: &mut Context<Self>) {
        let snippet = "```rust\n\n```";
        self.cmd_insert_block(snippet, 8, cx);
    }

    pub fn cmd_insert_math_block(&mut self, cx: &mut Context<Self>) {
        let snippet = "$$\nE = mc^2\n$$";
        self.cmd_insert_block(snippet, 3, cx);
    }

    pub fn cmd_insert_mermaid(&mut self, cx: &mut Context<Self>) {
        let snippet = "```mermaid\nflowchart LR\n    A[Start] --> B[End]\n```";
        self.cmd_insert_block(snippet, 11, cx);
    }

    pub fn cmd_insert_alert(&mut self, kind: &str, cx: &mut Context<Self>) {
        let snippet = format!("> [!{}]\n> ", kind);
        let len = snippet.len();
        self.cmd_insert_block(&snippet, len, cx);
    }

    pub fn cmd_insert_image(&mut self, alt: &str, path: &str, cx: &mut Context<Self>) {
        let snippet = format!("![{}]({})", alt, path);
        let len = snippet.len();
        self.cmd_insert_block(&snippet, len, cx);
    }

    pub fn cmd_cjk_spacing(&mut self, cx: &mut Context<Self>) {
        let next = add_cjk_latin_spacing(&self.content);
        if next != self.content {
            let pos = self.cursor_offset().min(next.len());
            self.apply_mutation(next, pos..pos, cx);
        }
    }

    pub fn cmd_undo(&mut self, cx: &mut Context<Self>) {
        if let Some((prev_text, prev_sel)) = self.undo_stack.pop() {
            self.redo_stack
                .push((self.content.clone(), self.selected_range.clone()));
            self.content = prev_text;
            self.selected_range = prev_sel;
            self.selection_reversed = false;
            self.marked_range = None;
            self.rebuild_blocks();
            self.recompute_find_matches();
            cx.emit(EditorEvent::ContentChanged);
            self.emit_selection(cx);
            cx.notify();
        }
    }

    pub fn cmd_redo(&mut self, cx: &mut Context<Self>) {
        if let Some((next_text, next_sel)) = self.redo_stack.pop() {
            self.undo_stack
                .push((self.content.clone(), self.selected_range.clone()));
            self.content = next_text;
            self.selected_range = next_sel;
            self.selection_reversed = false;
            self.marked_range = None;
            self.rebuild_blocks();
            self.recompute_find_matches();
            cx.emit(EditorEvent::ContentChanged);
            self.emit_selection(cx);
            cx.notify();
        }
    }

    /// Add a row or column to the table currently containing the cursor.
    pub fn table_add_row(&mut self, table_range: Range<usize>, col_count: usize, cx: &mut Context<Self>) {
        let row = format!("\n|{}", "   |".repeat(col_count.max(1)));
        let mut out = String::with_capacity(self.content.len() + row.len());
        out.push_str(&self.content[..table_range.end]);
        out.push_str(&row);
        out.push_str(&self.content[table_range.end..]);
        let pos = table_range.end + 3;
        self.apply_mutation(out, pos..pos, cx);
    }

    pub fn table_add_col(&mut self, table_range: Range<usize>, cx: &mut Context<Self>) {
        let block_text = &self.content[table_range.clone()];
        let mut new_lines = Vec::new();
        for (idx, line) in block_text.split('\n').enumerate() {
            let trimmed = line.trim_end();
            let base = trimmed.strip_suffix('|').unwrap_or(trimmed);
            if idx == 0 {
                new_lines.push(format!("{} | Column |", base));
            } else if idx == 1 {
                new_lines.push(format!("{} | :--- |", base));
            } else {
                new_lines.push(format!("{} |  |", base));
            }
        }
        let replacement = new_lines.join("\n");
        let mut out = String::with_capacity(self.content.len() + 32);
        out.push_str(&self.content[..table_range.start]);
        out.push_str(&replacement);
        out.push_str(&self.content[table_range.end..]);
        let pos = table_range.start;
        self.apply_mutation(out, pos..pos, cx);
    }

    // --- Cursor & Selection Movement ---

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let offset = clamp_char_boundary(&self.content, offset);
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        self.preferred_x = None;
        self.reset_caret_blink(cx);
        window.notify_text_selection_changed(&self.focus_handle);
        self.emit_selection(cx);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let offset = clamp_char_boundary(&self.content, offset);
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        self.emit_selection(cx);
        cx.notify();
    }

    fn previous_grapheme(&self, offset: usize) -> usize {
        let offset = clamp_char_boundary(&self.content, offset);
        self.content[..offset]
            .grapheme_indices(true)
            .next_back()
            .map(|(i, _)| i)
            .unwrap_or(0)
    }

    fn next_grapheme(&self, offset: usize) -> usize {
        let offset = clamp_char_boundary(&self.content, offset);
        self.content[offset..]
            .grapheme_indices(true)
            .nth(1)
            .map(|(i, _)| offset + i)
            .unwrap_or(self.content.len())
    }

    fn previous_word(&self, offset: usize) -> usize {
        let offset = clamp_char_boundary(&self.content, offset);
        let mut idx = offset;
        let bytes = self.content.as_bytes();
        while idx > 0 && bytes[idx - 1].is_ascii_whitespace() {
            idx -= 1;
        }
        while idx > 0 && !bytes[idx - 1].is_ascii_whitespace() {
            idx -= 1;
            while idx > 0 && !self.content.is_char_boundary(idx) {
                idx -= 1;
            }
        }
        idx
    }

    fn next_word(&self, offset: usize) -> usize {
        let offset = clamp_char_boundary(&self.content, offset);
        let len = self.content.len();
        let bytes = self.content.as_bytes();
        let mut idx = offset;
        while idx < len && !bytes[idx].is_ascii_whitespace() {
            idx += self.content[idx..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        }
        while idx < len && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        idx
    }

    fn move_vertical(&mut self, up: bool, select: bool, window: &Window, cx: &mut Context<Self>) {
        let cursor = self.cursor_offset();
        let (line_start, line_end) = line_bounds_at(&self.content, cursor);

        // Try visual wrapped-line motion via paint cache first
        let target_offset = {
            let cache = self.paint_cache.borrow();
            let mut found = None;
            for (ei, entry) in cache.entries.iter().enumerate() {
                if let Some(disp_idx) = entry.doc_to_display_offset(cursor)
                    && let Some(pos) = entry.wrapped_line.position_for_index(disp_idx, entry.line_height)
                {
                    let target_x = self.preferred_x.unwrap_or(pos.x);
                    let current_row = (pos.y / entry.line_height).round() as isize;
                    let total_rows = (entry.wrapped_line.wrap_boundaries().len() + 1) as isize;
                    let next_row = if up { current_row - 1 } else { current_row + 1 };

                    if next_row >= 0 && next_row < total_rows {
                        let pt = point(target_x, entry.line_height * (next_row as f32 + 0.5));
                        let new_disp = match entry.wrapped_line.closest_index_for_position(pt, entry.line_height) {
                            Ok(i) | Err(i) => i,
                        };
                        found = Some((entry.display_to_doc_offset(new_disp), target_x));
                    } else if up && ei > 0 {
                        let prev = &cache.entries[ei - 1];
                        let prev_rows = prev.wrapped_line.wrap_boundaries().len();
                        let pt = point(target_x, prev.line_height * (prev_rows as f32 + 0.5));
                        let new_disp = match prev.wrapped_line.closest_index_for_position(pt, prev.line_height) {
                            Ok(i) | Err(i) => i,
                        };
                        found = Some((prev.display_to_doc_offset(new_disp), target_x));
                    } else if !up && ei + 1 < cache.entries.len() {
                        let next = &cache.entries[ei + 1];
                        let pt = point(target_x, next.line_height * 0.5);
                        let new_disp = match next.wrapped_line.closest_index_for_position(pt, next.line_height) {
                            Ok(i) | Err(i) => i,
                        };
                        found = Some((next.display_to_doc_offset(new_disp), target_x));
                    }
                    break;
                }
            }
            found
        };

        if let Some((offset, pref_x)) = target_offset {
            if select {
                self.select_to(offset, window, cx);
            } else {
                self.selected_range = offset..offset;
                self.selection_reversed = false;
                window.notify_text_selection_changed(&self.focus_handle);
                self.emit_selection(cx);
                cx.notify();
            }
            self.preferred_x = Some(pref_x);
            self.reset_caret_blink(cx);
            self.scroll_cursor_into_view(false, cx);
            return;
        }

        // Logical line fallback
        let col_chars = self.content[line_start..cursor].chars().count();
        let next_pos = if up {
            if line_start == 0 {
                0
            } else {
                let prev_end = line_start - 1;
                let prev_start = self.content[..prev_end].rfind('\n').map(|i| i + 1).unwrap_or(0);
                prev_start
                    + self.content[prev_start..prev_end]
                        .char_indices()
                        .nth(col_chars)
                        .map(|(i, _)| i)
                        .unwrap_or(prev_end - prev_start)
            }
        } else if line_end >= self.content.len() {
            self.content.len()
        } else {
            let next_start = line_end + 1;
            let next_end = self.content[next_start..]
                .find('\n')
                .map(|i| next_start + i)
                .unwrap_or(self.content.len());
            next_start
                + self.content[next_start..next_end]
                    .char_indices()
                    .nth(col_chars)
                    .map(|(i, _)| i)
                    .unwrap_or(next_end - next_start)
        };
        if select {
            self.select_to(next_pos, window, cx);
        } else {
            self.move_to(next_pos, window, cx);
        }
    }

    fn hit_test_mouse(&self, position: Point<Pixels>) -> (usize, Option<String>) {
        let cache = self.paint_cache.borrow();
        if cache.entries.is_empty() {
            return (0, None);
        }

        // Find entry whose vertical bounds contain `position.y`, or closest vertically.
        let mut best_entry: Option<&PaintedLineEntry> = None;
        let mut best_dist = f32::MAX;
        for entry in &cache.entries {
            if position.y >= entry.bounds.top() && position.y <= entry.bounds.bottom() {
                best_entry = Some(entry);
                break;
            }
            let dist = if position.y < entry.bounds.top() {
                f32::from(entry.bounds.top() - position.y)
            } else {
                f32::from(position.y - entry.bounds.bottom())
            };
            if dist < best_dist {
                best_dist = dist;
                best_entry = Some(entry);
            }
        }

        let Some(entry) = best_entry else {
            return (self.content.len(), None);
        };

        let local_x = (position.x - entry.bounds.left()).max(px(0.0));
        let local_y = (position.y - entry.bounds.top())
            .max(px(0.0))
            .min((entry.bounds.bottom() - entry.bounds.top() - px(1.0)).max(px(0.0)));
        let disp_idx = match entry
            .wrapped_line
            .closest_index_for_position(point(local_x, local_y), entry.line_height)
        {
            Ok(i) | Err(i) => i,
        };

        let clicked_link = entry
            .links
            .iter()
            .find(|(r, _)| disp_idx >= r.start && disp_idx <= r.end)
            .map(|(_, url)| url.clone());

        (entry.display_to_doc_offset(disp_idx), clicked_link)
    }

    // --- UTF-16 helpers for IME ---

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8 = 0;
        let mut utf16 = 0;
        for ch in self.content.chars() {
            if utf16 >= offset {
                break;
            }
            utf16 += ch.len_utf16();
            utf8 += ch.len_utf8();
        }
        utf8
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let offset = clamp_char_boundary(&self.content, offset);
        let mut utf16 = 0;
        let mut utf8 = 0;
        for ch in self.content.chars() {
            if utf8 >= offset {
                break;
            }
            utf8 += ch.len_utf8();
            utf16 += ch.len_utf16();
        }
        utf16
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }

    // --- Action Handlers ---

    fn on_left(&mut self, _: &EdLeft, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_grapheme(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx);
        }
    }

    fn on_right(&mut self, _: &EdRight, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_grapheme(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx);
        }
    }

    fn on_up(&mut self, _: &EdUp, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(true, false, window, cx);
    }

    fn on_down(&mut self, _: &EdDown, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(false, false, window, cx);
    }

    fn on_select_left(&mut self, _: &EdSelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_grapheme(self.cursor_offset()), window, cx);
    }

    fn on_select_right(&mut self, _: &EdSelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_grapheme(self.cursor_offset()), window, cx);
    }

    fn on_select_up(&mut self, _: &EdSelectUp, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(true, true, window, cx);
    }

    fn on_select_down(&mut self, _: &EdSelectDown, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(false, true, window, cx);
    }

    fn on_word_left(&mut self, _: &EdWordLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.previous_word(self.cursor_offset()), window, cx);
    }

    fn on_word_right(&mut self, _: &EdWordRight, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.next_word(self.cursor_offset()), window, cx);
    }

    fn on_line_start(&mut self, _: &EdLineStart, window: &mut Window, cx: &mut Context<Self>) {
        let (s, _) = line_bounds_at(&self.content, self.cursor_offset());
        self.move_to(s, window, cx);
    }

    fn on_line_end(&mut self, _: &EdLineEnd, window: &mut Window, cx: &mut Context<Self>) {
        let (_, e) = line_bounds_at(&self.content, self.cursor_offset());
        self.move_to(e, window, cx);
    }

    fn on_doc_start(&mut self, _: &EdDocStart, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
    }

    fn on_doc_end(&mut self, _: &EdDocEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), window, cx);
    }

    fn on_select_all(&mut self, _: &EdSelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        self.emit_selection(cx);
        cx.notify();
    }

    fn on_backspace(&mut self, _: &EdBackspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        if self.selected_range.is_empty() {
            let prev = self.previous_grapheme(self.cursor_offset());
            if prev == self.cursor_offset() {
                return;
            }
            self.select_to(prev, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn on_delete(&mut self, _: &EdDelete, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        if self.selected_range.is_empty() {
            let next = self.next_grapheme(self.cursor_offset());
            if next == self.cursor_offset() {
                return;
            }
            self.select_to(next, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn on_enter(&mut self, _: &EdEnter, _: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        let (next, sel) = smart_enter(&self.content, self.selected_range.clone());
        self.apply_mutation(next, sel, cx);
    }

    fn on_tab(&mut self, _: &EdTab, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        let spaces = " ".repeat(self.settings.editor.indent_size.max(2) as usize);
        self.replace_text_in_range(None, &spaces, window, cx);
    }

    fn on_shift_tab(&mut self, _: &EdShiftTab, _: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        let (ls, le) = line_bounds_at(&self.content, self.cursor_offset());
        let line = &self.content[ls..le];
        let remove = if line.starts_with("  ") {
            2
        } else if line.starts_with('\t') || line.starts_with(' ') {
            1
        } else {
            0
        };
        if remove > 0 {
            let mut out = String::with_capacity(self.content.len() - remove);
            out.push_str(&self.content[..ls]);
            out.push_str(&self.content[ls + remove..]);
            let pos = self.cursor_offset().saturating_sub(remove);
            self.apply_mutation(out, pos..pos, cx);
        }
    }

    fn on_copy(&mut self, _: &EdCopy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn on_cut(&mut self, _: &EdCut, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx);
        }
    }

    fn on_paste(&mut self, _: &EdPaste, window: &mut Window, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        if let Some(item) = cx.read_from_clipboard() {
            // Check for pasted image in clipboard first
            for entry in item.entries() {
                if let gpui::ClipboardEntry::Image(img_data) = entry {
                    let ext = match img_data.format() {
                        gpui::ImageFormat::Jpeg => "jpg",
                        gpui::ImageFormat::Gif => "gif",
                        gpui::ImageFormat::Webp => "webp",
                        _ => "png",
                    };
                    if let Ok(rel_path) = crate::core::fs_ops::save_image_bytes(
                        self.doc_path.as_deref(),
                        &self.settings.files.image_assets_folder,
                        img_data.bytes(),
                        ext,
                    ) {
                        self.cmd_insert_image("image", &rel_path, cx);
                        return;
                    }
                }
            }
            if let Some(text) = item.text() {
                let normalized = text.replace("\r\n", "\n");
                self.replace_text_in_range(None, &normalized, window, cx);
            }
        }
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        let (offset, link) = self.hit_test_mouse(event.position);
        if (event.modifiers.platform || event.modifiers.control)
            && let Some(url) = link
        {
            cx.emit(EditorEvent::OpenLink(url));
            return;
        }

        if event.click_count == 2 {
            // Select word
            let s = self.previous_word(offset);
            let e = self.next_word(offset);
            self.selected_range = s..e;
            self.selection_reversed = false;
            self.emit_selection(cx);
            cx.notify();
            return;
        } else if event.click_count >= 3 {
            // Select whole line
            let (s, e) = line_bounds_at(&self.content, offset);
            self.selected_range = s..e;
            self.selection_reversed = false;
            self.emit_selection(cx);
            cx.notify();
            return;
        }

        self.is_selecting = true;
        if event.modifiers.shift {
            self.select_to(offset, window, cx);
        } else {
            self.move_to(offset, window, cx);
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            let (offset, _) = self.hit_test_mouse(event.position);
            self.select_to(offset, window, cx);
        }
    }

    // --- Active Caret Screen Position (for Slash Menu & IME) ---

    fn current_caret_bounds(&self) -> Option<Bounds<Pixels>> {
        let cursor = self.cursor_offset();
        let cache = self.paint_cache.borrow();
        for entry in &cache.entries {
            if let Some(disp) = entry.doc_to_display_offset(cursor)
                && let Some(pos) = entry.wrapped_line.position_for_index(disp, entry.line_height)
            {
                return Some(Bounds::new(
                    point(entry.bounds.left() + pos.x, entry.bounds.top() + pos.y),
                    size(px(2.0), entry.line_height),
                ));
            }
        }
        None
    }
}

impl EntityInputHandler for MarkdownEditor {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        self.emit_selection(cx);
        cx.notify();
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked_range.as_ref().map(|r| self.range_to_utf16(r))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.read_only {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        // Auto-pair brackets / Markdown syntax when typing a single delimiter
        let mut final_insert = new_text.to_string();
        let mut cursor_advance = new_text.len();
        if range_utf16.is_none()
            && self.marked_range.is_none()
            && let Some(closing) = closing_pair_for(
                new_text,
                self.settings.editor.auto_pair_markdown,
                self.settings.editor.auto_pair_brackets,
            )
        {
            if !range.is_empty() {
                // Wrap highlighted selection
                let inner = &self.content[range.clone()];
                final_insert = format!("{}{}{}", new_text, inner, closing);
                cursor_advance = new_text.len() + inner.len() + closing.len();
            } else {
                final_insert = format!("{}{}", new_text, closing);
                cursor_advance = new_text.len();
            }
        }

        // Check if `/` was typed on an empty line -> trigger Slash Menu!
        let trigger_slash = new_text == "/" && range.is_empty() && {
            let (ls, le) = line_bounds_at(&self.content, range.start);
            ls == le
        };

        self.push_undo();
        let mut next = String::with_capacity(self.content.len() + final_insert.len());
        next.push_str(&self.content[..range.start]);
        next.push_str(&final_insert);
        next.push_str(&self.content[range.end..]);
        self.content = next;
        let pos = range.start + cursor_advance;
        self.selected_range = pos..pos;
        self.selection_reversed = false;
        self.marked_range = None;
        self.preferred_x = None;
        self.rebuild_blocks();
        self.recompute_find_matches();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(EditorEvent::ContentChanged);
        self.emit_selection(cx);

        if trigger_slash {
            let pt = self
                .current_caret_bounds()
                .map(|b| point(b.left(), b.bottom() + px(4.0)))
                .unwrap_or_else(|| point(px(320.0), px(200.0)));
            cx.emit(EditorEvent::SlashTrigger(pt));
        }

        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.read_only {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        let mut next = String::with_capacity(self.content.len() + new_text.len());
        next.push_str(&self.content[..range.start]);
        next.push_str(new_text);
        next.push_str(&self.content[range.end..]);
        self.content = next;
        self.marked_range = if new_text.is_empty() {
            None
        } else {
            Some(range.start..range.start + new_text.len())
        };
        let insert_utf16 = self.offset_to_utf16(range.start);
        let len_utf16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|sel| {
                self.range_from_utf16(
                    &(insert_utf16 + sel.start.min(len_utf16)
                        ..insert_utf16 + sel.end.min(len_utf16)),
                )
            })
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());
        self.selection_reversed = false;
        self.rebuild_blocks();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(EditorEvent::ContentChanged);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        let cache = self.paint_cache.borrow();
        for entry in &cache.entries {
            if let Some(d_start) = entry.doc_to_display_offset(range.start)
                && let Some(p_start) = entry.wrapped_line.position_for_index(d_start, entry.line_height)
            {
                let d_end = entry.doc_to_display_offset(range.end).unwrap_or(d_start);
                let p_end = entry
                    .wrapped_line
                    .position_for_index(d_end, entry.line_height)
                    .unwrap_or(p_start);
                return Some(Bounds::from_corners(
                    point(entry.bounds.left() + p_start.x, entry.bounds.top() + p_start.y),
                    point(
                        entry.bounds.left() + p_end.x.max(p_start.x + px(2.0)),
                        entry.bounds.top() + p_end.y + entry.line_height,
                    ),
                ));
            }
        }
        None
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        pt: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let (doc_idx, _) = self.hit_test_mouse(pt);
        Some(self.offset_to_utf16(doc_idx))
    }
}

impl Focusable for MarkdownEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

// ============================================================================
// GPU-Rendered Rich Editable Text Line Element
// ============================================================================

struct RichLineSpec {
    display_text: SharedString,
    runs: Vec<TextRun>,
    font_size: Pixels,
    line_height: Pixels,
    doc_range: Range<usize>,
    display_to_doc: Option<Vec<usize>>,
    links: Vec<(Range<usize>, String)>,
    align: TextAlign,
    selection_range: Range<usize>,
    cursor_offset: usize,
    marked_range: Option<Range<usize>>,
    is_focused: bool,
    caret_visible: bool,
    caret_color: Hsla,
    selection_color: Hsla,
    find_matches: Rc<Vec<Range<usize>>>,
    active_find_range: Option<Range<usize>>,
    paint_cache: Rc<RefCell<EditorPaintCache>>,
}

struct RichLinePrepaint {
    wrapped: Option<WrappedLine>,
    quads: Vec<PaintQuad>,
    caret: Option<PaintQuad>,
}

struct RichLineElement {
    spec: RichLineSpec,
}

impl Element for RichLineElement {
    type RequestLayoutState = Rc<RefCell<Option<(Option<Pixels>, WrappedLine)>>>;
    type PrepaintState = RichLinePrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let text = self.spec.display_text.clone();
        let runs = self.spec.runs.clone();
        let font_size = self.spec.font_size;
        let line_height = self.spec.line_height;
        let shaped_cache: Self::RequestLayoutState = Rc::new(RefCell::new(None));
        let shaped_cache_for_measure = shaped_cache.clone();

        let mut style = Style::default();
        style.size.width = relative(1.0).into();

        let layout_id = window.request_measured_layout(style, move |known, available, window, _| {
            let wrap_width = known
                .width
                .or_else(|| match available.width {
                    gpui::AvailableSpace::Definite(w) => Some(w),
                    _ => None,
                })
                .map(|w| w.max(px(40.0)));

            if text.is_empty() {
                return size(wrap_width.unwrap_or(px(40.0)), line_height);
            }

            let shaped = window
                .text_system()
                .shape_text(text.clone(), font_size, &runs, wrap_width, None)
                .ok()
                .and_then(|mut v| v.pop());

            if let Some(wrapped) = shaped {
                let h = wrapped.size(line_height).height.max(line_height);
                let w = wrap_width.unwrap_or(wrapped.width());
                *shaped_cache_for_measure.borrow_mut() = Some((wrap_width, wrapped));
                size(w, h)
            } else {
                size(wrap_width.unwrap_or(px(40.0)), line_height)
            }
        });

        (layout_id, shaped_cache)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout_state: &mut Self::RequestLayoutState,
        window: &mut Window,
        _: &mut App,
    ) -> RichLinePrepaint {
        let wrap_width = Some((bounds.size.width).max(px(40.0)));
        let has_marked_overlap = self.spec.marked_range.as_ref().is_some_and(|marked| {
            marked.start < self.spec.doc_range.end
                && marked.end > self.spec.doc_range.start
                && self.spec.display_to_doc.is_none()
        });

        // Reuse the WrappedLine shaped during request_layout when width matches — eliminates
        // 50% of CoreText shaping overhead on every frame!
        let reused = if !self.spec.display_text.is_empty() && !has_marked_overlap {
            let mut slot = layout_state.borrow_mut();
            let width_ok = slot.as_ref().is_some_and(|(cached_w, _)| {
                match (cached_w, wrap_width) {
                    (Some(a), Some(b)) => (f32::from(*a) - f32::from(b)).abs() < 0.75,
                    _ => false,
                }
            });
            if width_ok {
                slot.take().map(|(_, wl)| wl)
            } else {
                None
            }
        } else {
            None
        };

        let wrapped = if let Some(wl) = reused {
            Some(wl)
        } else {
            let text = if self.spec.display_text.is_empty() {
                SharedString::from(" ")
            } else {
                self.spec.display_text.clone()
            };
            let mut runs = self.spec.runs.clone();
            if self.spec.display_text.is_empty() && runs.is_empty() {
                runs.push(TextRun {
                    len: 1,
                    font: window.text_style().font(),
                    color: gpui::transparent_black(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                });
            }

            // Apply IME marked underline if overlapping this line
            if let Some(marked) = &self.spec.marked_range
                && has_marked_overlap
            {
                let m_start = marked.start.saturating_sub(self.spec.doc_range.start);
                let m_end = marked
                    .end
                    .min(self.spec.doc_range.end)
                    .saturating_sub(self.spec.doc_range.start);
                if m_start < m_end {
                    runs = apply_underline_to_runs(&runs, m_start..m_end, self.spec.caret_color);
                }
            }

            window
                .text_system()
                .shape_text(text, self.spec.font_size, &runs, wrap_width, None)
                .ok()
                .and_then(|mut v| v.pop())
        };

        let mut quads = Vec::new();
        let mut caret = None;

        if let Some(wl) = wrapped.as_ref() {
            let lh = self.spec.line_height;

            // Paint find-in-document match highlights
            for m in self.spec.find_matches.iter() {
                if m.end > self.spec.doc_range.start && m.start < self.spec.doc_range.end {
                    let ds = map_doc_to_display(
                        &self.spec.doc_range,
                        &self.spec.display_to_doc,
                        m.start.max(self.spec.doc_range.start),
                    )
                    .unwrap_or(0);
                    let de = map_doc_to_display(
                        &self.spec.doc_range,
                        &self.spec.display_to_doc,
                        m.end.min(self.spec.doc_range.end),
                    )
                    .unwrap_or(ds);
                    let is_active = self.spec.active_find_range.as_ref() == Some(m);
                    let color = if is_active {
                        rgba(0xf9731699).into()
                    } else {
                        rgba(0xfacc1566).into()
                    };
                    push_range_quads(&mut quads, wl, bounds, lh, ds..de, color);
                }
            }

            // Paint selection highlight
            let sel = &self.spec.selection_range;
            if !sel.is_empty()
                && sel.end >= self.spec.doc_range.start
                && sel.start <= self.spec.doc_range.end
                && !(sel.end == self.spec.doc_range.start && sel.start < self.spec.doc_range.start)
                && !(sel.start == self.spec.doc_range.end && sel.end > self.spec.doc_range.end)
            {
                let ds = map_doc_to_display(
                    &self.spec.doc_range,
                    &self.spec.display_to_doc,
                    sel.start.max(self.spec.doc_range.start),
                )
                .unwrap_or(0);
                let de = map_doc_to_display(
                    &self.spec.doc_range,
                    &self.spec.display_to_doc,
                    sel.end.min(self.spec.doc_range.end),
                )
                .unwrap_or(ds);
                if self.spec.display_text.is_empty() {
                    quads.push(fill(
                        Bounds::new(bounds.origin, size(px(8.0), lh)),
                        self.spec.selection_color,
                    ));
                } else {
                    push_range_quads(&mut quads, wl, bounds, lh, ds..de, self.spec.selection_color);
                }
            }

            // Paint caret when focused & empty selection inside this line
            if self.spec.is_focused
                && self.spec.caret_visible
                && sel.is_empty()
                && self.spec.cursor_offset >= self.spec.doc_range.start
                && self.spec.cursor_offset <= self.spec.doc_range.end
            {
                let caret_pt = if self.spec.display_text.is_empty() {
                    point(bounds.left(), bounds.top())
                } else if let Some(disp) = map_doc_to_display(
                    &self.spec.doc_range,
                    &self.spec.display_to_doc,
                    self.spec.cursor_offset,
                ) && let Some(p) = wl.position_for_index(disp, lh)
                {
                    point(bounds.left() + p.x, bounds.top() + p.y)
                } else {
                    point(bounds.left(), bounds.top())
                };
                caret = Some(fill(
                    Bounds::new(
                        point(caret_pt.x, caret_pt.y + px(2.0)),
                        size(px(2.0), (lh - px(4.0)).max(px(12.0))),
                    ),
                    self.spec.caret_color,
                ));
            }
        }

        RichLinePrepaint {
            wrapped,
            quads,
            caret,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        prepaint: &mut RichLinePrepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        for q in prepaint.quads.drain(..) {
            window.paint_quad(q);
        }

        if let Some(wl) = prepaint.wrapped.take() {
            if !self.spec.display_text.is_empty() {
                let _ = wl.paint_background(
                    bounds.origin,
                    self.spec.line_height,
                    self.spec.align,
                    Some(bounds),
                    window,
                    cx,
                );
                let _ = wl.paint(
                    bounds.origin,
                    self.spec.line_height,
                    self.spec.align,
                    Some(bounds),
                    window,
                    cx,
                );
            }
            if let Some(c) = prepaint.caret.take() {
                window.paint_quad(c);
            }

            self.spec.paint_cache.borrow_mut().entries.push(PaintedLineEntry {
                bounds,
                line_height: self.spec.line_height,
                wrapped_line: wl,
                doc_range: self.spec.doc_range.clone(),
                display_to_doc: self.spec.display_to_doc.clone(),
                links: self.spec.links.clone(),
            });
        }
    }
}

fn initial_cursor_after_frontmatter(blocks: &[DocBlock]) -> usize {
    let skip = if matches!(blocks.first(), Some(DocBlock::FrontMatter { .. })) {
        1
    } else {
        0
    };
    let mut first_non_blank = None;
    for b in blocks.iter().skip(skip) {
        if matches!(b, DocBlock::BlankLine { .. }) {
            continue;
        }
        if first_non_blank.is_none() {
            first_non_blank = Some(b.range().start);
        }
        if matches!(b, DocBlock::Paragraph { .. }) {
            // Place at end of paragraph so no inline token at byte 0 auto-expands on open
            return b.range().end;
        }
    }
    first_non_blank.unwrap_or(0)
}

fn push_range_quads(
    out: &mut Vec<PaintQuad>,
    wl: &WrappedLine,
    bounds: Bounds<Pixels>,
    lh: Pixels,
    range: Range<usize>,
    color: Hsla,
) {
    if range.start >= range.end {
        return;
    }
    let Some(p_start) = wl.position_for_index(range.start, lh) else {
        return;
    };
    let Some(p_end) = wl.position_for_index(range.end, lh) else {
        return;
    };
    let start_row = (p_start.y / lh).round() as usize;
    let end_row = (p_end.y / lh).round() as usize;

    if start_row == end_row {
        out.push(fill(
            Bounds::from_corners(
                point(bounds.left() + p_start.x, bounds.top() + p_start.y),
                point(
                    bounds.left() + p_end.x.max(p_start.x + px(4.0)),
                    bounds.top() + p_start.y + lh,
                ),
            ),
            color,
        ));
    } else {
        // First partial row
        out.push(fill(
            Bounds::from_corners(
                point(bounds.left() + p_start.x, bounds.top() + p_start.y),
                point(bounds.right(), bounds.top() + p_start.y + lh),
            ),
            color,
        ));
        // Middle full rows
        for r in (start_row + 1)..end_row {
            let y = bounds.top() + lh * (r as f32);
            out.push(fill(
                Bounds::from_corners(point(bounds.left(), y), point(bounds.right(), y + lh)),
                color,
            ));
        }
        // Last partial row
        out.push(fill(
            Bounds::from_corners(
                point(bounds.left(), bounds.top() + p_end.y),
                point(bounds.left() + p_end.x.max(px(4.0)), bounds.top() + p_end.y + lh),
            ),
            color,
        ));
    }
}

fn apply_underline_to_runs(runs: &[TextRun], marked: Range<usize>, color: Hsla) -> Vec<TextRun> {
    let mut out = Vec::with_capacity(runs.len() + 2);
    let mut offset = 0usize;
    for run in runs {
        let r_start = offset;
        let r_end = offset + run.len;
        offset = r_end;

        if r_end <= marked.start || r_start >= marked.end {
            out.push(run.clone());
            continue;
        }
        if r_start < marked.start {
            out.push(TextRun {
                len: marked.start - r_start,
                ..run.clone()
            });
        }
        let u_start = r_start.max(marked.start);
        let u_end = r_end.min(marked.end);
        if u_start < u_end {
            out.push(TextRun {
                len: u_end - u_start,
                underline: Some(UnderlineStyle {
                    color: Some(color),
                    thickness: px(1.5),
                    wavy: false,
                }),
                ..run.clone()
            });
        }
        if r_end > marked.end {
            out.push(TextRun {
                len: r_end - marked.end,
                ..run.clone()
            });
        }
    }
    out
}

/// Invisible top-of-frame hook element that clears `EditorPaintCache` and registers `ElementInputHandler`.
struct EditorFrameHook {
    editor: Entity<MarkdownEditor>,
    paint_cache: Rc<RefCell<EditorPaintCache>>,
    rendered_viewport_w: f32,
}

impl Element for EditorFrameHook {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut s = Style::default();
        s.size.width = px(0.0).into();
        s.size.height = px(0.0).into();
        (window.request_layout(s, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
        self.paint_cache.borrow_mut().entries.clear();
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let fh = self.editor.read(cx).focus_handle.clone();
        window.handle_input(&fh, ElementInputHandler::new(bounds, self.editor.clone()), cx);
        self.paint_cache.borrow_mut().canvas_bounds = Some(bounds);

        let (source_mode, actual_w) = {
            let ed = self.editor.read(cx);
            (ed.source_mode, f32::from(ed.scroll_handle.bounds().size.width))
        };
        if !source_mode && actual_w > 10.0 && (actual_w - self.rendered_viewport_w).abs() > 2.0 {
            let editor_id = self.editor.entity_id();
            window.on_next_frame(move |_, cx| {
                cx.notify(editor_id);
            });
        }
    }
}

// ============================================================================
// Helper: Build Rich Text Runs from Inline Markdown
// ============================================================================

impl MarkdownEditor {
    fn body_font(&self, bold: bool, italic: bool) -> Font {
        let family = if self.settings.appearance.font_family.trim().is_empty() {
            self.theme.body_font.to_string()
        } else {
            self.settings.appearance.font_family.clone()
        };
        Font {
            family: family.into(),
            features: Default::default(),
            fallbacks: None,
            weight: if bold {
                FontWeight::BOLD
            } else {
                FontWeight::NORMAL
            },
            style: if italic {
                FontStyle::Italic
            } else {
                FontStyle::Normal
            },
        }
    }

    fn mono_font(&self) -> Font {
        let family = if self.settings.appearance.mono_font_family.trim().is_empty() {
            self.theme.mono_font.to_string()
        } else {
            self.settings.appearance.mono_font_family.clone()
        };
        Font {
            family: family.into(),
            features: Default::default(),
            fallbacks: None,
            weight: FontWeight::NORMAL,
            style: FontStyle::Normal,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn make_rich_line(
        &self,
        doc_range: Range<usize>,
        active: bool,
        base_color: Hsla,
        base_bold: bool,
        font_size_px: f32,
        line_height_mult: f32,
        align: TextAlign,
        is_focused: bool,
    ) -> RichLineElement {
        let raw = &self.content[doc_range.clone()];
        let segs = parse_inline_segments(raw);
        let p = &self.theme.palette;
        let sel = &self.selected_range;

        let mut display_text = String::with_capacity(raw.len());
        let mut runs = Vec::new();
        let mut map = Vec::with_capacity(raw.len() + 1);
        let mut any_hidden = false;
        let mut links = Vec::new();

        for seg in segs {
            // Per-span inline expansion: only reveal syntax markers for the specific inline span
            // that currently contains the cursor or intersects the selection.
            let span_doc_start = doc_range.start + seg.span_range.start;
            let span_doc_end = doc_range.start + seg.span_range.end;
            let span_active =
                active && is_focused && sel.start <= span_doc_end && sel.end >= span_doc_start;
            let show_marker = seg.visible_when_inactive || span_active;
            if !show_marker {
                any_hidden = true;
                continue;
            }
            let slice = &raw[seg.raw_range.clone()];
            if slice.is_empty() {
                continue;
            }
            let disp_start = display_text.len();
            display_text.push_str(slice);
            let disp_end = display_text.len();

            for b in 0..slice.len() {
                map.push(doc_range.start + seg.raw_range.start + b);
            }

            if let Some(url) = &seg.style.link_url {
                links.push((disp_start..disp_end, url.clone()));
            }

            let font = if seg.style.code || seg.style.is_syntax_marker {
                self.mono_font()
            } else {
                self.body_font(base_bold || seg.style.bold, seg.style.italic)
            };

            let color = if seg.style.is_syntax_marker {
                p.syntax_marker
            } else if seg.style.link_url.is_some() {
                p.link
            } else if seg.style.code {
                p.code_ink
            } else if seg.style.math {
                p.accent
            } else if seg.style.strikethrough {
                p.muted
            } else if seg.style.bold {
                p.heading
            } else {
                base_color
            };

            let background_color = if seg.style.highlight {
                Some(p.highlight_bg)
            } else if seg.style.code {
                Some(p.inline_code_bg)
            } else {
                None
            };

            let underline = if seg.style.underline || seg.style.link_url.is_some() {
                Some(UnderlineStyle {
                    color: Some(color),
                    thickness: px(1.0),
                    wavy: false,
                })
            } else {
                None
            };

            let strikethrough = if seg.style.strikethrough {
                Some(StrikethroughStyle {
                    color: Some(p.muted),
                    thickness: px(1.2),
                })
            } else {
                None
            };

            runs.push(TextRun {
                len: slice.len(),
                font,
                color,
                background_color,
                underline,
                strikethrough,
            });
        }

        let display_to_doc = if any_hidden {
            map.push(doc_range.end);
            Some(map)
        } else {
            None
        };

        let active_find_range = self
            .active_find_idx
            .and_then(|i| self.find_matches.get(i).cloned());

        RichLineElement {
            spec: RichLineSpec {
                display_text: display_text.into(),
                runs,
                font_size: px(font_size_px),
                line_height: px(font_size_px * line_height_mult),
                doc_range,
                display_to_doc,
                links,
                align,
                selection_range: self.selected_range.clone(),
                cursor_offset: self.cursor_offset(),
                marked_range: self.marked_range.clone(),
                is_focused,
                caret_visible: self.caret_visible,
                caret_color: p.caret,
                selection_color: p.selection_bg,
                find_matches: Rc::clone(&self.find_matches),
                active_find_range,
                paint_cache: self.paint_cache.clone(),
            },
        }
    }

    fn make_raw_mono_line(
        &self,
        doc_range: Range<usize>,
        runs: Vec<TextRun>,
        font_size_px: f32,
        line_height_mult: f32,
        is_focused: bool,
    ) -> RichLineElement {
        let raw = &self.content[doc_range.clone()];
        let p = &self.theme.palette;
        let final_runs = if runs.is_empty() && !raw.is_empty() {
            vec![TextRun {
                len: raw.len(),
                font: self.mono_font(),
                color: p.code_ink,
                background_color: None,
                underline: None,
                strikethrough: None,
            }]
        } else {
            runs
        };
        let active_find_range = self
            .active_find_idx
            .and_then(|i| self.find_matches.get(i).cloned());

        RichLineElement {
            spec: RichLineSpec {
                display_text: raw.to_string().into(),
                runs: final_runs,
                font_size: px(font_size_px),
                line_height: px(font_size_px * line_height_mult),
                doc_range,
                display_to_doc: None,
                links: Vec::new(),
                align: TextAlign::Left,
                selection_range: self.selected_range.clone(),
                cursor_offset: self.cursor_offset(),
                marked_range: self.marked_range.clone(),
                is_focused,
                caret_visible: self.caret_visible,
                caret_color: p.caret,
                selection_color: p.selection_bg,
                find_matches: Rc::clone(&self.find_matches),
                active_find_range,
                paint_cache: self.paint_cache.clone(),
            },
        }
    }

    fn render_raw_lines_in_range(
        &self,
        range: Range<usize>,
        font_size_px: f32,
        is_focused: bool,
    ) -> gpui::Div {
        let mut col = div().flex().flex_col().w_full();
        let mut pos = range.start;
        for line in self.content[range.clone()].split('\n') {
            let end = pos + line.len();
            col = col.child(self.make_raw_mono_line(
                pos..end,
                Vec::new(),
                font_size_px,
                1.55,
                is_focused,
            ));
            pos = end + 1;
        }
        col
    }

    #[allow(clippy::too_many_arguments)]
    fn make_heading_line(
        &self,
        doc_range: Range<usize>,
        content_range: Range<usize>,
        active: bool,
        base_color: Hsla,
        font_size_px: f32,
        align: TextAlign,
        is_focused: bool,
    ) -> RichLineElement {
        if !active {
            return self.make_rich_line(
                content_range,
                false,
                base_color,
                true,
                font_size_px,
                1.32,
                align,
                is_focused,
            );
        }
        let p = &self.theme.palette;
        let prefix_len = content_range.start.saturating_sub(doc_range.start);
        let raw_full = &self.content[doc_range.clone()];
        let body_raw = &self.content[content_range.clone()];
        let segs = parse_inline_segments(body_raw);
        let mut runs = Vec::new();
        let mut links = Vec::new();

        if prefix_len > 0 {
            runs.push(TextRun {
                len: prefix_len,
                font: self.body_font(false, false),
                color: p.syntax_marker,
                background_color: None,
                underline: None,
                strikethrough: None,
            });
        }

        for seg in segs {
            let slice = &body_raw[seg.raw_range.clone()];
            if slice.is_empty() {
                continue;
            }
            if let Some(url) = &seg.style.link_url {
                let s = prefix_len + seg.raw_range.start;
                let e = prefix_len + seg.raw_range.end;
                links.push((s..e, url.clone()));
            }
            let font = if seg.style.code || seg.style.is_syntax_marker {
                self.mono_font()
            } else {
                self.body_font(true, seg.style.italic)
            };
            let color = if seg.style.is_syntax_marker {
                p.syntax_marker
            } else if seg.style.link_url.is_some() {
                p.link
            } else if seg.style.code {
                p.code_ink
            } else {
                base_color
            };
            let background_color = if seg.style.highlight {
                Some(p.highlight_bg)
            } else if seg.style.code {
                Some(p.inline_code_bg)
            } else {
                None
            };
            runs.push(TextRun {
                len: slice.len(),
                font,
                color,
                background_color,
                underline: if seg.style.underline || seg.style.link_url.is_some() {
                    Some(UnderlineStyle {
                        color: Some(color),
                        thickness: px(1.0),
                        wavy: false,
                    })
                } else {
                    None
                },
                strikethrough: if seg.style.strikethrough {
                    Some(StrikethroughStyle {
                        color: Some(p.muted),
                        thickness: px(1.2),
                    })
                } else {
                    None
                },
            });
        }

        let active_find_range = self
            .active_find_idx
            .and_then(|i| self.find_matches.get(i).cloned());

        RichLineElement {
            spec: RichLineSpec {
                display_text: raw_full.to_string().into(),
                runs,
                font_size: px(font_size_px),
                line_height: px(font_size_px * 1.32),
                doc_range,
                display_to_doc: None,
                links,
                align,
                selection_range: self.selected_range.clone(),
                cursor_offset: self.cursor_offset(),
                marked_range: self.marked_range.clone(),
                is_focused,
                caret_visible: self.caret_visible,
                caret_color: p.caret,
                selection_color: p.selection_bg,
                find_matches: Rc::clone(&self.find_matches),
                active_find_range,
                paint_cache: self.paint_cache.clone(),
            },
        }
    }

    fn alert_accent(&self, kind: AlertKind) -> Hsla {
        let dark = self.theme.is_dark;
        match kind {
            AlertKind::Note => rgb(if dark { 0x6cb6ff } else { 0x0969da }).into(),
            AlertKind::Tip => rgb(if dark { 0x56d364 } else { 0x1a7f37 }).into(),
            AlertKind::Important => rgb(if dark { 0xbc8cff } else { 0x8250df }).into(),
            AlertKind::Warning => rgb(if dark { 0xd29922 } else { 0x9a6700 }).into(),
            AlertKind::Caution => rgb(if dark { 0xff7b72 } else { 0xcf222e }).into(),
        }
    }

    fn alert_icon(&self, kind: AlertKind) -> &'static str {
        match kind {
            AlertKind::Note => "icons/info.svg",
            AlertKind::Tip => "icons/lightbulb.svg",
            AlertKind::Important => "icons/sparkles.svg",
            AlertKind::Warning => "icons/alert-triangle.svg",
            AlertKind::Caution => "icons/alert-octagon.svg",
        }
    }

    fn render_source_mode(&mut self, is_focused: bool) -> gpui::Div {
        let p = &self.theme.palette;
        let zoom = self.settings.view.zoom_level.clamp(0.7, 1.5);
        let base_fs = ((self.settings.appearance.font_size as f32 - 2.0).max(12.5)) * zoom;
        let cursor = self.cursor_offset();
        let (active_line_num, _) = line_col_at(&self.content, cursor);
        let mono = self.mono_font();
        let highlighted = highlight_code_lines(&self.content, "md", self.theme.is_dark, &mono, p.text);

        let auto_fit = self.settings.appearance.auto_fit_width;
        let fixed_source_w = ((self.settings.appearance.content_width as f32 + 120.0).max(860.0)) * zoom;

        let mut container = div()
            .flex()
            .flex_col()
            .w_full()
            .when(!auto_fit, |d| d.max_w(px(fixed_source_w)).mx_auto())
            .px(px(28.0 * zoom))
            .pt(px(24.0 * zoom))
            .pb(px(260.0 * zoom));

        let mut pos = 0usize;
        for (idx, line) in self.content.split('\n').enumerate() {
            let end = pos + line.len();
            let line_num = idx + 1;
            let is_active = line_num == active_line_num;
            let runs = highlighted.get(idx).cloned().unwrap_or_default();

            let row = div()
                .flex()
                .flex_row()
                .items_start()
                .w_full()
                .rounded(px(3.0))
                .when(is_active, |d| d.bg(p.surface))
                .child(
                    div()
                        .w(px(44.0 * zoom))
                        .flex_shrink_0()
                        .pr(px(12.0 * zoom))
                        .text_right()
                        .text_size(px(11.5 * zoom))
                        .line_height(px(base_fs * 1.62))
                        .text_color(if is_active { p.text } else { p.muted.opacity(0.6) })
                        .child(format!("{}", line_num)),
                )
                .child(
                    div().flex_1().min_w_0().child(self.make_raw_mono_line(
                        pos..end,
                        runs,
                        base_fs,
                        1.62,
                        is_focused,
                    )),
                );

            container = container.child(row);
            pos = end + 1;
        }

        container
    }

    fn render_wysiwyg_mode(
        &mut self,
        is_focused: bool,
        viewport_w: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let p = self.theme.palette;
        let zoom = self.settings.view.zoom_level.clamp(0.7, 1.5);
        let base_fs = (self.settings.appearance.font_size as f32) * zoom;
        let base_lh = self.settings.appearance.line_height;
        let auto_fit = self.settings.appearance.auto_fit_width;
        let fixed_content_w = (self.settings.appearance.content_width as f32) * zoom;
        let effective_content_w = if auto_fit {
            if viewport_w > 10.0 {
                viewport_w
            } else {
                (f32::from(window.viewport_size().width) * 0.6).max(fixed_content_w)
            }
        } else if viewport_w > 10.0 {
            fixed_content_w.min(viewport_w)
        } else {
            fixed_content_w
        };
        let cursor = self.cursor_offset();
        let auto_num = self.settings.editor.auto_numbering;
        let show_fence_ln = self.settings.editor.show_line_numbers_for_fence;
        let blocks = Rc::clone(&self.cached_blocks);
        let outline = Rc::clone(&self.cached_outline);

        let mut column = div()
            .flex()
            .flex_col()
            .w_full()
            .when(!auto_fit, |d| d.max_w(px(fixed_content_w)).mx_auto())
            .px(px(48.0 * zoom))
            .pt(px(36.0 * zoom))
            .pb(px(300.0 * zoom));

        for (block_idx, block) in blocks.iter().enumerate() {
            let active = block.contains_cursor(cursor);
            let dim_for_focus = self.focus_mode && !active;

            let mut block_el = match block {
                DocBlock::BlankLine { range } => {
                    div()
                        .w_full()
                        .min_h(px(base_fs * 0.7))
                        .child(self.make_rich_line(
                            range.clone(),
                            active,
                            p.text,
                            false,
                            base_fs,
                            0.8,
                            TextAlign::Left,
                            is_focused,
                        ))
                }

                DocBlock::FrontMatter { range, fields } => {
                    if active {
                        div()
                            .w_full()
                            .my(px(6.0))
                            .p(px(12.0))
                            .rounded(px(8.0))
                            .bg(p.code_bg)
                            .border_1()
                            .border_color(p.accent.opacity(0.6))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.muted)
                                    .mb(px(6.0))
                                    .child("YAML FRONT MATTER"),
                            )
                            .child(self.render_raw_lines_in_range(
                                range.clone(),
                                (base_fs - 2.5).max(12.0),
                                is_focused,
                            ))
                    } else {
                        let start = range.start;
                        let mut card = div()
                            .id(("fm", block_idx))
                            .w_full()
                            .mb(px(18.0))
                            .px(px(14.0))
                            .py(px(10.0))
                            .rounded(px(8.0))
                            .bg(p.surface.opacity(0.65))
                            .border_1()
                            .border_color(p.border.opacity(0.75))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(cx.listener(move |this, _, window, cx| {
                                window.focus(&this.focus_handle, cx);
                                this.move_to(start, window, cx);
                            }))
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.muted.opacity(0.85))
                                    .mb(px(5.0))
                                    .child("YAML FRONT MATTER"),
                            );
                        for (k, v) in fields {
                            card = card.child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .py(px(1.0))
                                    .text_size(px(12.0))
                                    .child(div().text_color(p.accent).child(format!("{}:", k)))
                                    .child(div().text_color(p.muted).child(v.clone())),
                            );
                        }
                        div().w_full().child(card)
                    }
                }

                DocBlock::Heading {
                    range,
                    level,
                    content_range,
                    number_prefix,
                } => {
                    let scale = match level {
                        1 => 1.95,
                        2 => 1.48,
                        3 => 1.24,
                        4 => 1.08,
                        5 => 1.00,
                        _ => 0.92,
                    };
                    let fs = base_fs * scale;
                    let align = if self.theme.heading_style == HeadingStyle::Centered && *level <= 3 {
                        TextAlign::Center
                    } else {
                        TextAlign::Left
                    };
                    let ruled = self.theme.heading_style == HeadingStyle::Ruled && *level <= 2;
                    let heading_color = if *level == 6 { p.muted } else { p.heading };

                    let mut row = div()
                        .relative()
                        .w_full()
                        .mt(px(if *level == 1 { 20.0 } else { 16.0 }))
                        .mb(px(10.0))
                        .when(ruled, |d| {
                            d.pb(px(7.0))
                                .border_b_1()
                                .border_color(p.heading_rule.opacity(0.85))
                        })
                        .flex()
                        .flex_row()
                        .items_baseline();

                    if active {
                        row = row.child(
                            div()
                                .absolute()
                                .left(px(-30.0))
                                .top(px((fs * 0.25).max(3.0)))
                                .text_size(px(10.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.syntax_marker)
                                .child(format!("H{}", level)),
                        );
                    }

                    if auto_num && !active {
                        row = row.child(
                            div()
                                .mr(px(8.0))
                                .text_size(px(fs * 0.8))
                                .text_color(p.muted)
                                .child(number_prefix.clone()),
                        );
                    }

                    row.child(div().flex_1().min_w_0().child(self.make_heading_line(
                        range.clone(),
                        content_range.clone(),
                        active,
                        heading_color,
                        fs,
                        align,
                        is_focused,
                    )))
                }

                DocBlock::Alert {
                    range,
                    kind,
                    body_lines,
                } => {
                    let accent = self.alert_accent(*kind);
                    let icon_path = self.alert_icon(*kind);
                    let mut card = div()
                        .w_full()
                        .my(px(12.0))
                        .px(px(16.0))
                        .py(px(12.0))
                        .rounded_r(px(8.0))
                        .border_l_4()
                        .border_color(accent)
                        .bg(accent.opacity(if self.theme.is_dark { 0.085 } else { 0.055 }));

                    if active {
                        card = card.child(self.render_raw_lines_in_range(
                            range.clone(),
                            (base_fs - 1.0).max(13.0),
                            is_focused,
                        ));
                    } else {
                        card = card.child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.5))
                                .mb(px(5.0))
                                .child(icon(icon_path, 14.5, accent))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(accent)
                                        .child(kind.label()),
                                ),
                        );
                        for line_r in body_lines {
                            card = card.child(self.make_rich_line(
                                line_r.clone(),
                                false,
                                p.text,
                                false,
                                base_fs,
                                base_lh,
                                TextAlign::Left,
                                is_focused,
                            ));
                        }
                    }
                    card
                }

                DocBlock::Blockquote { range, lines } => {
                    let mut card = div()
                        .w_full()
                        .my(px(8.0))
                        .pl(px(16.0))
                        .py(px(3.0))
                        .border_l_4()
                        .border_color(p.quote_bar);
                    if active {
                        card = card.child(self.render_raw_lines_in_range(
                            range.clone(),
                            base_fs,
                            is_focused,
                        ));
                    } else {
                        for line_r in lines {
                            card = card.child(self.make_rich_line(
                                line_r.clone(),
                                false,
                                p.quote_text,
                                false,
                                base_fs,
                                base_lh,
                                TextAlign::Left,
                                is_focused,
                            ));
                        }
                    }
                    card
                }

                DocBlock::CodeFence {
                    range,
                    lang,
                    code_range,
                } => {
                    let code_str = self.content[code_range.clone()].to_string();
                    let copy_str = code_str.clone();
                    let mono = self.mono_font();
                    let code_fs = ((self.settings.appearance.font_size as f32 - 2.0).max(12.5)) * zoom;
                    let highlighted = highlight_code_lines(
                        &code_str,
                        lang,
                        self.theme.is_dark,
                        &mono,
                        p.code_ink,
                    );

                    let mut card = div()
                        .w_full()
                        .my(px(10.0))
                        .rounded(px(8.0))
                        .bg(p.code_bg)
                        .border_1()
                        .border_color(if active { p.accent.opacity(0.6) } else { p.code_border })
                        .overflow_hidden()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px(px(12.0))
                                .py(px(5.0))
                                .bg(p.surface)
                                .border_b_1()
                                .border_color(p.code_border)
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(p.muted)
                                        .child(if lang.is_empty() {
                                            "plain text".to_string()
                                        } else {
                                            lang.clone()
                                        }),
                                )
                                .child(
                                    div()
                                        .id(("copy-code", block_idx))
                                        .px(px(7.0))
                                        .py(px(2.5))
                                        .rounded(px(5.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(4.0))
                                        .text_size(px(11.0))
                                        .text_color(p.muted)
                                        .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                                        .cursor_pointer()
                                        .child(icon("icons/copy.svg", 12.0, p.muted))
                                        .child("Copy")
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation()
                                        })
                                        .on_click(cx.listener(move |_, _, _, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                copy_str.clone(),
                                            ));
                                            cx.emit(EditorEvent::CopyToast);
                                        })),
                                ),
                        );

                    let mut body = div().flex().flex_col().w_full().px(px(10.0)).py(px(10.0));
                    if active {
                        let mut pos = range.start;
                        for (idx, line) in self.content[range.clone()].split('\n').enumerate() {
                            let end = pos + line.len();
                            let runs = if line.is_empty() {
                                Vec::new()
                            } else if pos >= code_range.start && end <= code_range.end {
                                highlighted
                                    .get(idx.saturating_sub(1))
                                    .cloned()
                                    .unwrap_or_default()
                            } else {
                                vec![TextRun {
                                    len: line.len(),
                                    font: mono.clone(),
                                    color: p.syntax_marker,
                                    background_color: None,
                                    underline: None,
                                    strikethrough: None,
                                }]
                            };
                            body = body.child(self.make_raw_mono_line(
                                pos..end,
                                runs,
                                code_fs,
                                1.56,
                                is_focused,
                            ));
                            pos = end + 1;
                        }
                    } else {
                        let mut pos = code_range.start;
                        for (idx, line) in code_str.split('\n').enumerate() {
                            let end = pos + line.len();
                            let runs = highlighted.get(idx).cloned().unwrap_or_default();
                            let mut row = div().flex().flex_row().items_start().w_full();
                            if show_fence_ln {
                                row = row.child(
                                    div()
                                        .w(px(32.0 * zoom))
                                        .flex_shrink_0()
                                        .pr(px(10.0 * zoom))
                                        .text_right()
                                        .text_size(px(11.0 * zoom))
                                        .line_height(px(code_fs * 1.56))
                                        .text_color(p.muted.opacity(0.55))
                                        .child(format!("{}", idx + 1)),
                                );
                            }
                            row = row.child(div().flex_1().min_w_0().child(
                                self.make_raw_mono_line(pos..end, runs, code_fs, 1.56, is_focused),
                            ));
                            body = body.child(row);
                            pos = end + 1;
                        }
                    }

                    card = card.child(body);
                    card
                }

                DocBlock::MathBlock { range, latex_range } => {
                    let latex = &self.content[latex_range.clone()];
                    let ink_hex = color_to_css_hex(p.heading);
                    let unzoomed_fs = ((self.settings.appearance.font_size as f32) * 1.35).max(20.0);
                    let rendered = render_latex(latex, &ink_hex, unzoomed_fs, true);
                    let start = range.start;

                    let preview = match rendered {
                        Ok(g) => {
                            let w = (g.logical_width * zoom)
                                .min((effective_content_w - 116.0 * zoom).max(120.0));
                            let scale = if g.logical_width > 0.0 {
                                w / g.logical_width
                            } else {
                                zoom
                            };
                            div()
                                .w_full()
                                .flex()
                                .justify_center()
                                .py(px(12.0 * zoom))
                                .child(img(g.image).w(px(w)).h(px(g.logical_height * scale)))
                        }
                        Err(err) => div()
                            .w_full()
                            .py(px(8.0))
                            .px(px(12.0))
                            .text_size(px(12.0))
                            .text_color(rgb(0xdc2626))
                            .child(err),
                    };

                    if active {
                        div()
                            .w_full()
                            .my(px(10.0))
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(p.surface)
                            .border_1()
                            .border_color(p.accent.opacity(0.6))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .p(px(8.0))
                                    .rounded(px(6.0))
                                    .bg(p.code_bg)
                                    .border_1()
                                    .border_color(p.code_border)
                                    .child(self.render_raw_lines_in_range(
                                        range.clone(),
                                        (base_fs - 2.0).max(12.5),
                                        is_focused,
                                    )),
                            )
                            .child(preview)
                    } else {
                        div().w_full().child(
                            div()
                                .id(("math", block_idx))
                                .w_full()
                                .my(px(10.0))
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(gpui::transparent_black())
                                .hover(|s| s.border_color(p.border).bg(p.surface.opacity(0.6)))
                                .cursor_pointer()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    window.focus(&this.focus_handle, cx);
                                    this.move_to(start, window, cx);
                                }))
                                .child(preview),
                        )
                    }
                }

                DocBlock::MermaidBlock { range, code_range } => {
                    let src = &self.content[code_range.clone()];
                    let rendered = render_mermaid(
                        src,
                        self.theme.is_dark,
                        &color_to_css_hex(p.accent),
                        &color_to_css_hex(p.surface),
                        &color_to_css_hex(p.bg),
                        &color_to_css_hex(p.text),
                        &color_to_css_hex(p.border),
                        cx,
                    );
                    let start = range.start;

                    let diagram_box = match rendered {
                        Ok(g) => {
                            let max_w = (effective_content_w - 120.0 * zoom).max(200.0);
                            let desired_w = g.logical_width * zoom;
                            let scale = if desired_w > max_w {
                                max_w / g.logical_width
                            } else {
                                zoom
                            };
                            div()
                                .w_full()
                                .flex()
                                .justify_center()
                                .py(px(8.0 * zoom))
                                .child(
                                    img(g.image)
                                        .w(px(g.logical_width * scale))
                                        .h(px(g.logical_height * scale)),
                                )
                        }
                        Err(err) => div()
                            .w_full()
                            .p(px(10.0))
                            .text_size(px(12.0))
                            .text_color(rgb(0xdc2626))
                            .child(err),
                    };

                    if active {
                        div()
                            .w_full()
                            .my(px(10.0))
                            .p(px(10.0))
                            .rounded(px(10.0))
                            .bg(p.surface)
                            .border_1()
                            .border_color(p.accent.opacity(0.6))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .p(px(8.0))
                                    .rounded(px(6.0))
                                    .bg(p.code_bg)
                                    .border_1()
                                    .border_color(p.code_border)
                                    .child(self.render_raw_lines_in_range(
                                        range.clone(),
                                        (base_fs - 2.0).max(12.5),
                                        is_focused,
                                    )),
                            )
                            .child(diagram_box)
                    } else {
                        div().w_full().child(
                            div()
                                .id(("mmd", block_idx))
                                .w_full()
                                .my(px(10.0))
                                .p(px(12.0))
                                .rounded(px(10.0))
                                .bg(p.surface)
                                .border_1()
                                .border_color(p.border)
                                .cursor_pointer()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    window.focus(&this.focus_handle, cx);
                                    this.move_to(start, window, cx);
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .justify_end()
                                        .text_size(px(10.0))
                                        .text_color(p.muted)
                                        .child("mermaid"),
                                )
                                .child(diagram_box),
                        )
                    }
                }

                DocBlock::Table {
                    range,
                    alignments,
                    header,
                    rows,
                } => {
                    let col_count = alignments.len().max(1);
                    let tbl_range = range.clone();
                    let tbl_range2 = range.clone();

                    if active {
                        div()
                            .w_full()
                            .my(px(10.0))
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(p.surface)
                            .border_1()
                            .border_color(p.accent.opacity(0.6))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.muted)
                                            .mr(px(6.0))
                                            .child("TABLE"),
                                    )
                                    .child(
                                        div()
                                            .id(("tbl-add-row", block_idx))
                                            .px(px(8.0))
                                            .py(px(2.0))
                                            .rounded(px(5.0))
                                            .bg(p.bg)
                                            .border_1()
                                            .border_color(p.border)
                                            .text_size(px(11.0))
                                            .text_color(p.text)
                                            .hover(|s| s.bg(p.surface_hover))
                                            .cursor_pointer()
                                            .child("+ Row")
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation()
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.table_add_row(tbl_range.clone(), col_count, cx);
                                            })),
                                    )
                                    .child(
                                        div()
                                            .id(("tbl-add-col", block_idx))
                                            .px(px(8.0))
                                            .py(px(2.0))
                                            .rounded(px(5.0))
                                            .bg(p.bg)
                                            .border_1()
                                            .border_color(p.border)
                                            .text_size(px(11.0))
                                            .text_color(p.text)
                                            .hover(|s| s.bg(p.surface_hover))
                                            .cursor_pointer()
                                            .child("+ Col")
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation()
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.table_add_col(tbl_range2.clone(), cx);
                                            })),
                                    ),
                            )
                            .child(self.render_raw_lines_in_range(
                                range.clone(),
                                (base_fs - 2.0).max(12.5),
                                is_focused,
                            ))
                    } else {
                        let mut table_box = div()
                            .w_full()
                            .my(px(14.0))
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(p.border.opacity(0.8))
                            .overflow_hidden()
                            .flex()
                            .flex_col();

                        // Header row
                        let mut hdr_row = div()
                            .flex()
                            .flex_row()
                            .w_full()
                            .bg(p.th_bg)
                            .border_b_1()
                            .border_color(p.border.opacity(0.8));

                        for (ci, cell) in header.iter().enumerate() {
                            let align = match alignments.get(ci).copied().unwrap_or(TableAlign::Left) {
                                TableAlign::Left => TextAlign::Left,
                                TableAlign::Center => TextAlign::Center,
                                TableAlign::Right => TextAlign::Right,
                            };
                            let cell_start = cell.range.start;
                            hdr_row = hdr_row.child(
                                div()
                                    .id(("th", block_idx * 100 + ci))
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(13.0))
                                    .py(px(9.0))
                                    .when(ci > 0, |d| d.border_l_1().border_color(p.border.opacity(0.65)))
                                    .cursor_text()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        window.focus(&this.focus_handle, cx);
                                        this.move_to(cell_start, window, cx);
                                    }))
                                    .child(self.make_rich_line(
                                        cell.range.clone(),
                                        false,
                                        p.heading,
                                        true,
                                        (base_fs - 1.0).max(13.0),
                                        1.45,
                                        align,
                                        is_focused,
                                    )),
                            );
                        }
                        table_box = table_box.child(hdr_row);

                        // Body rows
                        for (ri, row) in rows.iter().enumerate() {
                            let mut tr = div()
                                .flex()
                                .flex_row()
                                .w_full()
                                .when(ri % 2 == 1, |d| d.bg(p.surface.opacity(0.45)))
                                .when(ri + 1 < rows.len(), |d| {
                                    d.border_b_1().border_color(p.border.opacity(0.65))
                                });

                            for (ci, cell) in row.iter().enumerate() {
                                let align = match alignments.get(ci).copied().unwrap_or(TableAlign::Left) {
                                    TableAlign::Left => TextAlign::Left,
                                    TableAlign::Center => TextAlign::Center,
                                    TableAlign::Right => TextAlign::Right,
                                };
                                let cell_start = cell.range.start;
                                tr = tr.child(
                                    div()
                                        .id(("td", block_idx * 10000 + ri * 100 + ci))
                                        .flex_1()
                                        .min_w_0()
                                        .px(px(13.0))
                                        .py(px(8.0))
                                        .when(ci > 0, |d| d.border_l_1().border_color(p.border.opacity(0.6)))
                                        .cursor_text()
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            window.focus(&this.focus_handle, cx);
                                            this.move_to(cell_start, window, cx);
                                        }))
                                        .child(self.make_rich_line(
                                            cell.range.clone(),
                                            false,
                                            p.text,
                                            false,
                                            (base_fs - 1.0).max(13.0),
                                            1.45,
                                            align,
                                            is_focused,
                                        )),
                                );
                            }
                            table_box = table_box.child(tr);
                        }

                        table_box
                    }
                }

                DocBlock::HorizontalRule { range } => {
                    if active {
                        div().w_full().my(px(10.0)).child(self.make_raw_mono_line(
                            range.clone(),
                            Vec::new(),
                            base_fs,
                            1.5,
                            is_focused,
                        ))
                    } else {
                        let start = range.start;
                        div().w_full().child(
                            div()
                                .id(("hr", block_idx))
                                .w_full()
                                .py(px(14.0))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    window.focus(&this.focus_handle, cx);
                                    this.move_to(start, window, cx);
                                }))
                                .child(div().w_full().h(px(1.5)).bg(p.border)),
                        )
                    }
                }

                DocBlock::Toc { range } => {
                    if active {
                        div().w_full().my(px(8.0)).child(self.make_raw_mono_line(
                            range.clone(),
                            Vec::new(),
                            base_fs,
                            1.5,
                            is_focused,
                        ))
                    } else {
                        let headings = &outline;
                        let mut card = div()
                            .w_full()
                            .my(px(12.0))
                            .px(px(16.0))
                            .py(px(12.0))
                            .rounded(px(8.0))
                            .bg(p.surface.opacity(0.65))
                            .border_1()
                            .border_color(p.border.opacity(0.75))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .mb(px(4.0))
                                    .child(icon("icons/outline.svg", 12.5, p.muted))
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.muted)
                                            .child("TABLE OF CONTENTS"),
                                    ),
                            );
                        for (hi, h) in headings.iter().enumerate() {
                            let target = h.offset;
                            card = card.child(
                                div()
                                    .id(("toc-item", block_idx * 1000 + hi))
                                    .pl(px(((h.level.saturating_sub(1)) as f32) * 14.0))
                                    .text_size(px(13.5))
                                    .text_color(p.link)
                                    .hover(|s| s.underline())
                                    .cursor_pointer()
                                    .child(h.text.clone())
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        window.focus(&this.focus_handle, cx);
                                        this.move_to(target, window, cx);
                                    })),
                            );
                        }
                        card
                    }
                }

                DocBlock::ImageBlock { range, alt, url } => {
                    let loaded = load_local_image(url, self.doc_path.as_deref(), cx);
                    let start = range.start;

                    if active {
                        div()
                            .w_full()
                            .my(px(8.0))
                            .p(px(8.0))
                            .rounded(px(6.0))
                            .bg(p.surface)
                            .border_1()
                            .border_color(p.accent.opacity(0.6))
                            .child(self.make_raw_mono_line(
                                range.clone(),
                                Vec::new(),
                                (base_fs - 1.5).max(12.5),
                                1.5,
                                is_focused,
                            ))
                    } else {
                        let content = match loaded {
                            Ok(g) => {
                                let max_w = (effective_content_w - 96.0 * zoom).max(200.0);
                                let scale = if g.logical_width > max_w {
                                    max_w / g.logical_width
                                } else {
                                    1.0
                                };
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(4.0))
                                    .child(
                                        img(g.image)
                                            .w(px(g.logical_width * scale))
                                            .h(px(g.logical_height * scale))
                                            .rounded(px(6.0)),
                                    )
                                    .when(!alt.is_empty(), |d| {
                                        d.child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(p.muted)
                                                .child(alt.clone()),
                                        )
                                    })
                            }
                            Err(_) => div()
                                .px(px(12.0))
                                .py(px(8.0))
                                .rounded(px(7.0))
                                .bg(p.surface)
                                .border_1()
                                .border_color(p.border)
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(7.0))
                                .text_size(px(12.5))
                                .text_color(p.muted)
                                .child(icon("icons/image.svg", 14.0, p.muted))
                                .child(format!(
                                    "{} ({})",
                                    if alt.is_empty() { "Image" } else { alt },
                                    url
                                )),
                        };
                        div().w_full().child(
                            div()
                                .id(("img-blk", block_idx))
                                .w_full()
                                .my(px(10.0))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    window.focus(&this.focus_handle, cx);
                                    this.move_to(start, window, cx);
                                }))
                                .child(content),
                        )
                    }
                }

                DocBlock::ListItem {
                    range,
                    kind,
                    indent,
                    content_range,
                } => {
                    let left_pad = (*indent as f32) * 22.0;
                    if active {
                        div()
                            .w_full()
                            .pl(px(left_pad))
                            .py(px(2.0))
                            .child(self.make_rich_line(
                                range.clone(),
                                true,
                                p.text,
                                false,
                                base_fs,
                                base_lh,
                                TextAlign::Left,
                                is_focused,
                            ))
                    } else {
                        let gutter = match *kind {
                            ListKind::Bullet => div()
                                .w(px(20.0))
                                .flex_shrink_0()
                                .pt(px(2.0))
                                .text_size(px(base_fs))
                                .text_color(p.accent)
                                .child("•"),
                            ListKind::Ordered(n) => div()
                                .min_w(px(22.0))
                                .pr(px(4.0))
                                .flex_shrink_0()
                                .text_size(px(base_fs * 0.92))
                                .line_height(px(base_fs * base_lh))
                                .text_color(p.muted)
                                .child(format!("{}.", n)),
                            ListKind::Task { checked, check_byte } => {
                                let box_el = div()
                                    .id(("task-cb", block_idx))
                                    .w(px(16.0))
                                    .h(px(16.0))
                                    .mt(px(4.0))
                                    .mr(px(8.0))
                                    .flex_shrink_0()
                                    .rounded(px(4.0))
                                    .border_1()
                                    .border_color(if checked { p.accent } else { p.muted })
                                    .bg(if checked { p.accent } else { p.bg })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(11.0))
                                    .text_color(gpui::white())
                                    .cursor_pointer()
                                    .child(if checked { "✓" } else { "" })
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(next) = toggle_task_checkbox(&this.content, check_byte) {
                                            let sel = this.selected_range.clone();
                                            this.apply_mutation(next, sel, cx);
                                        }
                                    }));
                                div().flex().items_start().child(box_el)
                            }
                        };

                        let text_color = match *kind {
                            ListKind::Task { checked: true, .. } => p.muted,
                            _ => p.text,
                        };

                        div()
                            .w_full()
                            .pl(px(left_pad))
                            .py(px(2.0))
                            .flex()
                            .flex_row()
                            .items_start()
                            .child(gutter)
                            .child(div().flex_1().min_w_0().child(self.make_rich_line(
                                content_range.clone(),
                                false,
                                text_color,
                                false,
                                base_fs,
                                base_lh,
                                TextAlign::Left,
                                is_focused,
                            )))
                    }
                }

                DocBlock::Paragraph { range } => {
                    let indent_first = self.settings.editor.indent_first_line;
                    div()
                        .w_full()
                        .mb(px(base_fs * 0.45))
                        .when(indent_first, |d| d.pl(px(base_fs * 2.0)))
                        .child(self.make_rich_line(
                            range.clone(),
                            active,
                            p.text,
                            false,
                            base_fs,
                            base_lh,
                            TextAlign::Left,
                            is_focused,
                        ))
                }
            };

            if dim_for_focus {
                block_el = block_el.opacity(0.28);
            }

            column = column.child(block_el);
        }

        column
    }
}

impl Render for MarkdownEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::renderers::drain_evicted_images(window);

        // Advance smooth cubic ease-out scroll animation synchronized to display refresh
        if let Some((start_y, target_y, started, duration, last_applied_y)) = self.scroll_anim {
            let cur = self.scroll_handle.offset();
            if (f32::from(cur.y) - last_applied_y).abs() > 0.5 {
                // Immediately yield when an external interaction (e.g. scrollbar drag) takes over
                self.scroll_anim = None;
            } else {
                let t = (started.elapsed().as_secs_f32() / duration.max(0.01)).clamp(0.0, 1.0);
                let eased = 1.0 - (1.0 - t).powi(3);
                let y = start_y + (target_y - start_y) * eased;
                self.scroll_handle.set_offset(point(cur.x, px(y)));
                if t >= 1.0 {
                    self.scroll_anim = None;
                } else {
                    self.scroll_anim = Some((start_y, target_y, started, duration, y));
                    window.request_animation_frame();
                }
            }
        }

        let is_focused = self.focus_handle.is_focused(window);
        let bg = self.theme.palette.bg;
        let viewport_w = f32::from(self.scroll_handle.bounds().size.width);

        let body = if self.source_mode {
            self.render_source_mode(is_focused)
        } else {
            self.render_wysiwyg_mode(is_focused, viewport_w, window, cx)
        };

        let scroll_viewport = div()
            .id("markdown-editor-root")
            .key_context("MarkdownEditor")
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(bg)
            .overflow_y_scroll()
            .track_scroll(&self.scroll_handle)
            .on_scroll(cx.listener(|this, _, _, _| {
                // Immediately yield programmatic scroll animation when user scrolls manually
                this.scroll_anim = None;
            }))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::on_backspace))
            .on_action(cx.listener(Self::on_delete))
            .on_action(cx.listener(Self::on_enter))
            .on_action(cx.listener(Self::on_tab))
            .on_action(cx.listener(Self::on_shift_tab))
            .on_action(cx.listener(Self::on_left))
            .on_action(cx.listener(Self::on_right))
            .on_action(cx.listener(Self::on_up))
            .on_action(cx.listener(Self::on_down))
            .on_action(cx.listener(Self::on_page_up))
            .on_action(cx.listener(Self::on_page_down))
            .on_action(cx.listener(Self::on_select_left))
            .on_action(cx.listener(Self::on_select_right))
            .on_action(cx.listener(Self::on_select_up))
            .on_action(cx.listener(Self::on_select_down))
            .on_action(cx.listener(Self::on_word_left))
            .on_action(cx.listener(Self::on_word_right))
            .on_action(cx.listener(Self::on_line_start))
            .on_action(cx.listener(Self::on_line_end))
            .on_action(cx.listener(Self::on_doc_start))
            .on_action(cx.listener(Self::on_doc_end))
            .on_action(cx.listener(Self::on_select_all))
            .on_action(cx.listener(|this, _: &EdUndo, _, cx| this.cmd_undo(cx)))
            .on_action(cx.listener(|this, _: &EdRedo, _, cx| this.cmd_redo(cx)))
            .on_action(cx.listener(Self::on_copy))
            .on_action(cx.listener(Self::on_cut))
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(|this, _: &EdMoveLineUp, _, cx| {
                let (next, sel) = move_line(&this.content, this.cursor_offset(), true);
                this.apply_mutation(next, sel, cx);
            }))
            .on_action(cx.listener(|this, _: &EdMoveLineDown, _, cx| {
                let (next, sel) = move_line(&this.content, this.cursor_offset(), false);
                this.apply_mutation(next, sel, cx);
            }))
            .on_action(cx.listener(|this, _: &EdBold, _, cx| this.cmd_inline_wrap("**", "**", "bold", cx)))
            .on_action(cx.listener(|this, _: &EdItalic, _, cx| this.cmd_inline_wrap("*", "*", "italic", cx)))
            .on_action(cx.listener(|this, _: &EdUnderline, _, cx| this.cmd_inline_wrap("<u>", "</u>", "underline", cx)))
            .on_action(cx.listener(|this, _: &EdStrike, _, cx| this.cmd_inline_wrap("~~", "~~", "strikethrough", cx)))
            .on_action(cx.listener(|this, _: &EdHighlight, _, cx| this.cmd_inline_wrap("==", "==", "highlight", cx)))
            .on_action(cx.listener(|this, _: &EdInlineCode, _, cx| this.cmd_inline_wrap("`", "`", "code", cx)))
            .on_action(cx.listener(|this, _: &EdInlineMath, _, cx| this.cmd_inline_wrap("$", "$", "E = mc^2", cx)))
            .on_action(cx.listener(|this, _: &EdLink, _, cx| this.cmd_hyperlink(cx)))
            .on_action(cx.listener(|this, _: &EdHeading0, _, cx| this.cmd_heading(0, cx)))
            .on_action(cx.listener(|this, _: &EdHeading1, _, cx| this.cmd_heading(1, cx)))
            .on_action(cx.listener(|this, _: &EdHeading2, _, cx| this.cmd_heading(2, cx)))
            .on_action(cx.listener(|this, _: &EdHeading3, _, cx| this.cmd_heading(3, cx)))
            .on_action(cx.listener(|this, _: &EdHeading4, _, cx| this.cmd_heading(4, cx)))
            .on_action(cx.listener(|this, _: &EdHeading5, _, cx| this.cmd_heading(5, cx)))
            .on_action(cx.listener(|this, _: &EdHeading6, _, cx| this.cmd_heading(6, cx)))
            .on_action(cx.listener(|this, _: &EdInsertTable, _, cx| this.cmd_insert_table(cx)))
            .on_action(cx.listener(|this, _: &EdInsertCodeFence, _, cx| this.cmd_insert_code_fence(cx)))
            .on_action(cx.listener(|this, _: &EdInsertMathBlock, _, cx| this.cmd_insert_math_block(cx)))
            .on_action(cx.listener(|this, _: &EdInsertMermaid, _, cx| this.cmd_insert_mermaid(cx)))
            .on_action(cx.listener(|this, _: &EdInsertQuote, _, cx| this.cmd_line_prefix("> ", cx)))
            .on_action(cx.listener(|this, _: &EdInsertBullet, _, cx| this.cmd_line_prefix("- ", cx)))
            .on_action(cx.listener(|this, _: &EdInsertOrdered, _, cx| this.cmd_line_prefix("1. ", cx)))
            .on_action(cx.listener(|this, _: &EdInsertTask, _, cx| this.cmd_line_prefix("- [ ] ", cx)))
            .on_action(cx.listener(|this, _: &EdInsertAlertNote, _, cx| this.cmd_insert_alert("NOTE", cx)))
            .on_action(cx.listener(|this, _: &EdInsertToc, _, cx| this.cmd_insert_block("[TOC]", 5, cx)))
            .on_action(cx.listener(|this, _: &EdInsertHr, _, cx| this.cmd_insert_block("---", 3, cx)))
            .on_action(cx.listener(|this, _: &EdInsertFrontMatter, _, cx| {
                this.cmd_insert_block("---\ntitle: Untitled\n---", 11, cx);
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(EditorFrameHook {
                editor: cx.entity(),
                paint_cache: self.paint_cache.clone(),
                rendered_viewport_w: viewport_w,
            })
            .child(body);

        div()
            .relative()
            .size_full()
            .bg(bg)
            .overflow_hidden()
            .child(scroll_viewport)
            .child(OverlayScrollbar::new(
                "editor-scrollbar",
                self.scroll_handle.clone(),
                self.theme.is_dark,
            ))
    }
}
