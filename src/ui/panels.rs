use gpui::{AnyElement, Context, Focusable, FontWeight, SharedString, Window, div, prelude::*, px};
use std::path::Path;

use crate::core::fs_ops::FileNode;
use crate::i18n::tr;
use crate::ui::workbench::{
    ContextMenuKind, ContextMenuState, DetailTab, JotWorkbench, PaletteMode, SettingsSection,
    SidebarTab,
};

impl JotWorkbench {
    pub fn render_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let is_mac = cfg!(target_os = "macos");
        let active_source = self.active_source_mode(cx);

        let icon_btn = |id: &'static str, label: &'static str, active: bool| {
            div()
                .id(id)
                .h(px(26.0))
                .px(px(8.0))
                .rounded(px(6.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.0))
                .text_color(if active { p.accent } else { p.muted })
                .when(active, |d| d.bg(p.accent.opacity(0.14)))
                .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                .cursor_pointer()
                .child(label)
        };

        let mut tabs_strip = div()
            .id("tabs-strip")
            .flex()
            .flex_row()
            .items_end()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap(px(3.0))
            .pt(px(4.0))
            .overflow_x_scroll();

        for (idx, tab) in self.tabs.iter().enumerate() {
            let is_active = idx == self.active_tab;
            let tab_id = tab.id;
            let title = tab.title.clone();
            let dirty = tab.dirty;

            tabs_strip = tabs_strip.child(
                div()
                    .id(("tab", tab_id))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(if is_active { 31.0 } else { 29.0 }))
                    .min_w(px(96.0))
                    .max_w(px(200.0))
                    .px(px(10.0))
                    .rounded_t(px(7.0))
                    .border_t_1()
                    .border_l_1()
                    .border_r_1()
                    .border_color(if is_active {
                        p.border
                    } else {
                        gpui::transparent_black()
                    })
                    .bg(if is_active {
                        p.bg
                    } else {
                        gpui::transparent_black()
                    })
                    .text_color(if is_active { p.text } else { p.muted })
                    .when(is_active, |d| d.font_weight(FontWeight::MEDIUM))
                    .hover(|s| {
                        if is_active {
                            s
                        } else {
                            s.bg(p.surface_hover.opacity(0.65)).text_color(p.text)
                        }
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.switch_to_tab_id(tab_id, window, cx);
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_size(px(12.5))
                            .child(title),
                    )
                    .when(dirty, |d| {
                        d.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(p.accent))
                    })
                    .child(
                        div()
                            .id(("tab-close", tab_id))
                            .w(px(17.0))
                            .h(px(17.0))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.0))
                            .text_color(p.muted)
                            .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                            .child("×")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.close_tab_by_id(tab_id, window, cx);
                            })),
                    ),
            );
        }

        // New tab "+" button
        tabs_strip = tabs_strip.child(
            div()
                .id("new-tab-btn")
                .w(px(26.0))
                .h(px(26.0))
                .mb(px(2.0))
                .rounded(px(6.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(14.0))
                .text_color(p.muted)
                .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                .cursor_pointer()
                .child("+")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.new_document(window, cx);
                })),
        );

        div()
            .h(px(38.0))
            .w_full()
            .flex_shrink_0()
            .bg(p.sidebar_bg)
            .border_b_1()
            .border_color(p.border)
            .flex()
            .flex_row()
            .items_center()
            .pl(px(if is_mac { 78.0 } else { 10.0 }))
            .pr(px(10.0))
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        icon_btn("tb-sidebar", "◧", self.settings.view.sidebar_open)
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx))),
                    )
                    .child(
                        icon_btn("tb-quick-open", "⌘O", false).on_click(cx.listener(
                            |this, _, window, cx| {
                                this.open_palette(PaletteMode::QuickOpen, window, cx);
                            },
                        )),
                    ),
            )
            .child(tabs_strip)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(3.0))
                    .flex_shrink_0()
                    .child(
                        icon_btn("tb-source", "</>", active_source)
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_source_mode(cx))),
                    )
                    .child(
                        icon_btn("tb-split", "◫", self.split_open)
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_split_view(cx))),
                    )
                    .child(
                        icon_btn("tb-export", "↗", false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.export_modal = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        icon_btn(
                            "tb-theme-mode",
                            if self.theme.is_dark { "☀" } else { "☾" },
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_dark_light(cx))),
                    )
                    .child(
                        icon_btn("tb-settings", "⚙", self.settings_modal.is_some())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.settings_modal = Some(SettingsSection::General);
                                cx.notify();
                            })),
                    )
                    .child(
                        icon_btn("tb-detail", "◨", self.settings.view.detail_open)
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_detail_panel(cx))),
                    ),
            )
    }

    pub fn render_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;

        let tbtn = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .px(px(7.0))
                .py(px(3.0))
                .rounded(px(5.0))
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.muted)
                .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                .cursor_pointer()
                .child(label)
        };

        let sep = || div().w(px(1.0)).h(px(15.0)).mx(px(4.0)).bg(p.border);

        div()
            .w_full()
            .flex_shrink_0()
            .px(px(12.0))
            .py(px(4.0))
            .bg(p.surface)
            .border_b_1()
            .border_color(p.border)
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(2.0))
            .child(tbtn("fmt-h1", "H1").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_heading(1, cx));
            })))
            .child(tbtn("fmt-h2", "H2").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_heading(2, cx));
            })))
            .child(tbtn("fmt-h3", "H3").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_heading(3, cx));
            })))
            .child(sep())
            .child(tbtn("fmt-b", "B").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_inline_wrap("**", "**", "bold", cx));
            })))
            .child(tbtn("fmt-i", "I").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_inline_wrap("*", "*", "italic", cx));
            })))
            .child(tbtn("fmt-u", "U").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_inline_wrap("<u>", "</u>", "underline", cx));
            })))
            .child(tbtn("fmt-s", "S̶").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_inline_wrap("~~", "~~", "strike", cx));
            })))
            .child(tbtn("fmt-hl", "HL").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_inline_wrap("==", "==", "highlight", cx));
            })))
            .child(tbtn("fmt-code", "`c`").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_inline_wrap("`", "`", "code", cx));
            })))
            .child(tbtn("fmt-math", "$x$").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_inline_wrap("$", "$", "E=mc^2", cx));
            })))
            .child(tbtn("fmt-link", "Link").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_hyperlink(cx));
            })))
            .child(sep())
            .child(tbtn("fmt-ul", "• List").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_line_prefix("- ", cx));
            })))
            .child(tbtn("fmt-ol", "1. List").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_line_prefix("1. ", cx));
            })))
            .child(tbtn("fmt-task", "☑ Task").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_line_prefix("- [ ] ", cx));
            })))
            .child(tbtn("fmt-quote", "❝").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_line_prefix("> ", cx));
            })))
            .child(tbtn("fmt-note", "Note").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_insert_alert("NOTE", cx));
            })))
            .child(sep())
            .child(tbtn("fmt-table", "Table").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_insert_table(cx));
            })))
            .child(tbtn("fmt-fence", "Code").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_insert_code_fence(cx));
            })))
            .child(tbtn("fmt-mathblk", "$$").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_insert_math_block(cx));
            })))
            .child(tbtn("fmt-mmd", "Mermaid").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_insert_mermaid(cx));
            })))
            .child(tbtn("fmt-hr", "—").on_click(cx.listener(|t, _, _, cx| {
                t.with_active_editor(cx, |ed, cx| ed.cmd_insert_block("---", 3, cx));
            })))
    }

    pub fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let width = px(self.settings.view.sidebar_width.clamp(180, 420) as f32);

        let seg_btn = |id: &'static str, label: &'static str, active: bool| {
            div()
                .id(id)
                .px(px(10.0))
                .py(px(3.0))
                .rounded(px(5.0))
                .text_size(px(11.5))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .bg(if active {
                    p.bg
                } else {
                    gpui::transparent_black()
                })
                .text_color(if active { p.text } else { p.muted })
                .cursor_pointer()
                .child(label)
        };

        let header = div()
            .w_full()
            .px(px(10.0))
            .py(px(8.0))
            .border_b_1()
            .border_color(p.border)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(2.0))
                    .p(px(2.0))
                    .rounded(px(7.0))
                    .bg(p.border.opacity(0.45))
                    .child(
                        seg_btn("sb-tab-files", tr(lang, "sidebar.files"), self.sidebar_tab == SidebarTab::Files)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.sidebar_tab = SidebarTab::Files;
                                cx.notify();
                            })),
                    )
                    .child(
                        seg_btn("sb-tab-search", tr(lang, "sidebar.search"), self.sidebar_tab == SidebarTab::Search)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.sidebar_tab = SidebarTab::Search;
                                window.focus(&this.search_input.read(cx).focus_handle(cx), cx);
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .id("sb-open-folder-icon")
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(px(5.0))
                    .text_size(px(12.0))
                    .text_color(p.muted)
                    .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                    .cursor_pointer()
                    .child("📂")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.prompt_open_folder(window, cx);
                    })),
            );

        let body = match self.sidebar_tab {
            SidebarTab::Files => self.render_sidebar_files(cx),
            SidebarTab::Search => self.render_sidebar_search(cx),
        };

        div()
            .w(width)
            .flex_shrink_0()
            .h_full()
            .bg(p.sidebar_bg)
            .border_r_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .min_h_0()
            .child(header)
            .child(body)
    }

    fn render_sidebar_files(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.theme.palette;
        let lang = self.lang;

        if let Some(root) = &self.workspace_root {
            let folder_name = root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| root.to_string_lossy().to_string());
            let filter = self.file_filter.read(cx).text().trim().to_lowercase();
            let active_path = self.tabs.get(self.active_tab).and_then(|t| t.path.clone());

            let mut list = div()
                .id("file-tree-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(px(6.0))
                .pb(px(12.0));

            let mut row_counter = 0usize;
            list = self.append_tree_nodes(
                list,
                &self.file_tree,
                0,
                &filter,
                active_path.as_deref(),
                &mut row_counter,
                cx,
            );

            if row_counter == 0 {
                list = list.child(
                    div()
                        .py(px(20.0))
                        .text_center()
                        .text_size(px(12.0))
                        .text_color(p.muted)
                        .child(tr(lang, "sidebar.noMatchingFiles")),
                );
            }

            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .px(px(10.0))
                        .pt(px(8.0))
                        .pb(px(4.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.muted)
                                .child(folder_name.to_uppercase()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .id("ft-new-file")
                                        .px(px(5.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .text_size(px(12.0))
                                        .text_color(p.muted)
                                        .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                                        .cursor_pointer()
                                        .child("+")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.create_new_file_in_workspace(window, cx);
                                        })),
                                )
                                .child(
                                    div()
                                        .id("ft-new-folder")
                                        .px(px(5.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .text_size(px(11.0))
                                        .text_color(p.muted)
                                        .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                                        .cursor_pointer()
                                        .child("📁+")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.create_new_folder_in_workspace(cx);
                                        })),
                                )
                                .child(
                                    div()
                                        .id("ft-sort")
                                        .px(px(5.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .text_size(px(11.0))
                                        .text_color(p.muted)
                                        .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                                        .cursor_pointer()
                                        .child(if self.settings.files.tree_sort_by == "modified" {
                                            "⏱"
                                        } else {
                                            "AZ"
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_tree_sort(cx);
                                        })),
                                )
                                .child(
                                    div()
                                        .id("ft-refresh")
                                        .px(px(5.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .text_size(px(11.5))
                                        .text_color(p.muted)
                                        .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                                        .cursor_pointer()
                                        .child("↻")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.refresh_file_tree(cx);
                                        })),
                                ),
                        ),
                )
                .child(div().px(px(8.0)).pb(px(6.0)).child(self.file_filter.clone()))
                .child(list)
                .into_any_element()
        } else {
            let mut empty = div()
                .id("sidebar-empty")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .p(px(14.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .line_height(px(18.0))
                        .text_color(p.muted)
                        .child(tr(lang, "sidebar.emptyFolderHint")),
                )
                .child(
                    div()
                        .id("sb-empty-open-btn")
                        .px(px(12.0))
                        .py(px(7.0))
                        .rounded(px(6.0))
                        .bg(p.accent)
                        .text_color(gpui::white())
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_center()
                        .cursor_pointer()
                        .child(tr(lang, "sidebar.openFolder"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.prompt_open_folder(window, cx);
                        })),
                );

            if !self.settings.files.recent_folders.is_empty() {
                empty = empty.child(
                    div()
                        .pt(px(8.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.muted)
                        .child(tr(lang, "sidebar.recentFolders")),
                );
                for (i, folder) in self.settings.files.recent_folders.iter().take(6).enumerate() {
                    let fpath = folder.clone();
                    let label = Path::new(folder)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| folder.clone());
                    empty = empty.child(
                        div()
                            .id(("rec-dir", i))
                            .px(px(8.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .text_size(px(12.0))
                            .text_color(p.text)
                            .hover(|s| s.bg(p.surface_hover))
                            .cursor_pointer()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(format!("📁 {}", label))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_workspace_folder(Path::new(&fpath).to_path_buf(), cx);
                            })),
                    );
                }
            }

            if !self.settings.files.recent_files.is_empty() {
                empty = empty.child(
                    div()
                        .pt(px(8.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.muted)
                        .child(tr(lang, "sidebar.recentFiles")),
                );
                for (i, file) in self.settings.files.recent_files.iter().take(8).enumerate() {
                    let fpath = file.clone();
                    let label = Path::new(file)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| file.clone());
                    empty = empty.child(
                        div()
                            .id(("rec-file", i))
                            .px(px(8.0))
                            .py(px(5.0))
                            .rounded(px(5.0))
                            .text_size(px(12.0))
                            .text_color(p.text)
                            .hover(|s| s.bg(p.surface_hover))
                            .cursor_pointer()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(format!("📄 {}", label))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_file_path(&fpath, window, cx);
                            })),
                    );
                }
            }

            empty.into_any_element()
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn append_tree_nodes(
        &self,
        mut container: gpui::Stateful<gpui::Div>,
        nodes: &[FileNode],
        depth: usize,
        filter: &str,
        active_path: Option<&str>,
        counter: &mut usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let p = self.theme.palette;

        for node in nodes {
            if !filter.is_empty() && !node.is_dir && !node.name.to_lowercase().contains(filter) {
                continue;
            }
            let row_idx = *counter;
            *counter += 1;
            let indent = px((depth as f32) * 14.0 + 8.0);
            let is_active = active_path == Some(node.path.as_str());
            let node_path = node.path.clone();
            let ctx_path = node.path.clone();

            if node.is_dir {
                let expanded = !filter.is_empty() || self.expanded_dirs.contains(&node.path);
                let chevron = if expanded { "▾" } else { "▸" };
                container = container.child(
                    div()
                        .id(("tree-dir", row_idx))
                        .h(px(27.0))
                        .pl(indent)
                        .pr(px(8.0))
                        .rounded(px(6.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .text_size(px(12.5))
                        .text_color(p.text)
                        .hover(|s| s.bg(p.surface_hover))
                        .cursor_pointer()
                        .on_mouse_down(
                            gpui::MouseButton::Right,
                            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                this.context_menu = Some(ContextMenuState {
                                    position: ev.position,
                                    kind: ContextMenuKind::FileTree {
                                        path: ctx_path.clone(),
                                        is_dir: true,
                                    },
                                });
                                cx.notify();
                            }),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.expanded_dirs.contains(&node_path) {
                                this.expanded_dirs.remove(&node_path);
                            } else {
                                this.expanded_dirs.insert(node_path.clone());
                            }
                            cx.notify();
                        }))
                        .child(div().w(px(12.0)).text_color(p.muted).child(chevron))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(node.name.clone()),
                        ),
                );
                if expanded
                    && let Some(children) = &node.children
                {
                    container = self.append_tree_nodes(
                        container,
                        children,
                        depth + 1,
                        filter,
                        active_path,
                        counter,
                        cx,
                    );
                }
            } else {
                container = container.child(
                    div()
                        .id(("tree-file", row_idx))
                        .h(px(27.0))
                        .pl(indent + px(14.0))
                        .pr(px(8.0))
                        .rounded(px(6.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(12.5))
                        .bg(if is_active {
                            p.accent.opacity(0.16)
                        } else {
                            gpui::transparent_black()
                        })
                        .text_color(if is_active { p.accent } else { p.text })
                        .when(is_active, |d| d.font_weight(FontWeight::MEDIUM))
                        .hover(|s| {
                            if is_active {
                                s
                            } else {
                                s.bg(p.surface_hover)
                            }
                        })
                        .cursor_pointer()
                        .on_mouse_down(
                            gpui::MouseButton::Right,
                            cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                                this.context_menu = Some(ContextMenuState {
                                    position: ev.position,
                                    kind: ContextMenuKind::FileTree {
                                        path: ctx_path.clone(),
                                        is_dir: false,
                                    },
                                });
                                cx.notify();
                            }),
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_file_path(&node_path, window, cx);
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(node.name.clone()),
                        ),
                );
            }
        }
        container
    }

    fn render_sidebar_search(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.theme.palette;
        let lang = self.lang;

        let pill = |id: &'static str, label: &'static str, active: bool| {
            div()
                .id(id)
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(if active { p.accent.opacity(0.5) } else { p.border })
                .bg(if active {
                    p.accent.opacity(0.16)
                } else {
                    gpui::transparent_black()
                })
                .text_size(px(11.0))
                .text_color(if active { p.accent } else { p.muted })
                .cursor_pointer()
                .child(label)
        };

        let mut results_box = div()
            .id("search-results-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(8.0))
            .pb(px(12.0));

        if self.workspace_root.is_none() {
            results_box = results_box.child(
                div()
                    .py(px(24.0))
                    .px(px(8.0))
                    .text_center()
                    .text_size(px(12.0))
                    .text_color(p.muted)
                    .child(tr(lang, "sidebar.openFolderToSearch")),
            );
        } else if self.search_results.is_empty() && !self.search_input.read(cx).text().trim().is_empty() {
            results_box = results_box.child(
                div()
                    .py(px(24.0))
                    .text_center()
                    .text_size(px(12.0))
                    .text_color(p.muted)
                    .child(tr(lang, "sidebar.noMatches")),
            );
        } else {
            for (fi, group) in self.search_results.iter().enumerate() {
                let mut grp = div().mb(px(10.0)).flex().flex_col().gap(px(2.0)).child(
                    div()
                        .px(px(6.0))
                        .py(px(3.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .child(group.file_name.clone()),
                        )
                        .child(
                            div()
                                .px(px(6.0))
                                .rounded_full()
                                .bg(p.surface_hover)
                                .text_size(px(10.5))
                                .text_color(p.muted)
                                .child(format!("{}", group.matches.len())),
                        ),
                );
                for (mi, hit) in group.matches.iter().take(20).enumerate() {
                    let path = group.path.clone();
                    let offset = hit.byte_offset;
                    grp = grp.child(
                        div()
                            .id(("sr-hit", fi * 100 + mi))
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(px(5.0))
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .text_size(px(11.5))
                            .text_color(p.muted)
                            .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_file_and_jump(&path, offset, window, cx);
                            }))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(10.5))
                                    .text_color(p.muted.opacity(0.75))
                                    .child(format!(":{}", hit.line)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(hit.line_text.trim().to_string()),
                            ),
                    );
                }
                results_box = results_box.child(grp);
            }
        }

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(div().p(px(8.0)).child(self.search_input.clone()))
            .child(
                div()
                    .px(px(8.0))
                    .pb(px(8.0))
                    .flex()
                    .flex_row()
                    .gap(px(4.0))
                    .child(
                        pill("sr-case", tr(lang, "sidebar.matchCase"), self.search_case).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.search_case = !this.search_case;
                                this.run_workspace_search(cx);
                            }),
                        ),
                    )
                    .child(
                        pill("sr-word", tr(lang, "sidebar.wholeWord"), self.search_whole).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.search_whole = !this.search_whole;
                                this.run_workspace_search(cx);
                            }),
                        ),
                    )
                    .child(
                        pill("sr-regex", tr(lang, "sidebar.regex"), self.search_regex).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.search_regex = !this.search_regex;
                                this.run_workspace_search(cx);
                            }),
                        ),
                    ),
            )
            .child(results_box)
            .into_any_element()
    }

    pub fn render_detail_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let width = px(self.settings.view.detail_width.clamp(200, 420) as f32);

        let tabs = [
            (DetailTab::Outline, tr(lang, "detail.outline")),
            (DetailTab::Info, tr(lang, "detail.info")),
            (DetailTab::Marks, tr(lang, "detail.marks")),
            (DetailTab::History, tr(lang, "detail.history")),
            (DetailTab::Links, tr(lang, "detail.links")),
        ];

        let mut tab_bar = div()
            .w_full()
            .px(px(6.0))
            .py(px(6.0))
            .border_b_1()
            .border_color(p.border)
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(px(2.0));

        for (i, (tab_kind, label)) in tabs.into_iter().enumerate() {
            let active = self.detail_tab == tab_kind;
            tab_bar = tab_bar.child(
                div()
                    .id(("dt-tab", i))
                    .px(px(7.0))
                    .py(px(4.0))
                    .rounded(px(5.0))
                    .text_size(px(11.5))
                    .bg(if active {
                        p.accent.opacity(0.16)
                    } else {
                        gpui::transparent_black()
                    })
                    .text_color(if active { p.accent } else { p.muted })
                    .when(active, |d| d.font_weight(FontWeight::SEMIBOLD))
                    .hover(|s| {
                        if active {
                            s
                        } else {
                            s.bg(p.surface_hover).text_color(p.text)
                        }
                    })
                    .cursor_pointer()
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.detail_tab = tab_kind;
                        if tab_kind == DetailTab::History {
                            this.reload_active_snapshots(cx);
                        }
                        cx.notify();
                    })),
            );
        }

        let body = match self.detail_tab {
            DetailTab::Outline => self.render_detail_outline(cx),
            DetailTab::Info => self.render_detail_info(cx),
            DetailTab::Marks => self.render_detail_marks(cx),
            DetailTab::History => self.render_detail_history(cx),
            DetailTab::Links => self.render_detail_links(cx),
        };

        div()
            .w(width)
            .flex_shrink_0()
            .h_full()
            .bg(p.sidebar_bg)
            .border_l_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .min_h_0()
            .child(tab_bar)
            .child(body)
    }

    fn render_detail_outline(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let filter = self.outline_filter.read(cx).text().trim().to_lowercase();
        let tab = self.tabs.get(self.active_tab);
        let active_line = tab
            .map(|t| t.editor.read(cx).cursor_line_col().0)
            .unwrap_or(1);

        let mut scroll = div()
            .id("outline-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(6.0))
            .pb(px(12.0));

        if let Some(t) = tab {
            let filtered: Vec<_> = t
                .outline
                .iter()
                .filter(|h| filter.is_empty() || h.text.to_lowercase().contains(&filter))
                .collect();

            if t.outline.is_empty() {
                scroll = scroll.child(
                    div()
                        .py(px(24.0))
                        .px(px(10.0))
                        .text_center()
                        .text_size(px(12.0))
                        .text_color(p.muted)
                        .child(tr(lang, "detail.noHeadings")),
                );
            } else if filtered.is_empty() {
                scroll = scroll.child(
                    div()
                        .py(px(20.0))
                        .text_center()
                        .text_size(px(12.0))
                        .text_color(p.muted)
                        .child(tr(lang, "detail.noMatchingHeadings")),
                );
            } else {
                // Highlight the last heading at or before active_line
                let current_heading_line = filtered
                    .iter()
                    .filter(|h| h.line <= active_line)
                    .map(|h| h.line)
                    .last();

                for (i, h) in filtered.into_iter().enumerate() {
                    let offset = h.offset;
                    let is_curr = current_heading_line == Some(h.line);
                    let pad = px(((h.level.saturating_sub(1)) as f32) * 12.0 + 8.0);
                    scroll = scroll.child(
                        div()
                            .id(("ol-h", i))
                            .pl(pad)
                            .pr(px(8.0))
                            .py(px(4.0))
                            .rounded(px(5.0))
                            .border_l_2()
                            .border_color(if is_curr {
                                p.accent
                            } else {
                                gpui::transparent_black()
                            })
                            .bg(if is_curr {
                                p.accent.opacity(0.12)
                            } else {
                                gpui::transparent_black()
                            })
                            .text_size(px(12.5))
                            .text_color(if is_curr { p.accent } else { p.text })
                            .when(is_curr, |d| d.font_weight(FontWeight::MEDIUM))
                            .hover(|s| {
                                if is_curr {
                                    s
                                } else {
                                    s.bg(p.surface_hover)
                                }
                            })
                            .cursor_pointer()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(h.text.clone())
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.jump_active_editor(offset, window, cx);
                            })),
                    );
                }
            }
        }

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(div().p(px(8.0)).child(self.outline_filter.clone()))
            .child(scroll)
            .into_any_element()
    }

    fn render_detail_info(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let Some(tab) = self.tabs.get(self.active_tab) else {
            return div().into_any_element();
        };
        let s = &tab.stats;

        let stat_card = |value: String, label: &'static str| {
            div()
                .flex_1()
                .p(px(10.0))
                .rounded(px(8.0))
                .bg(p.bg)
                .border_1()
                .border_color(p.border)
                .child(
                    div()
                        .text_size(px(17.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.heading)
                        .child(value),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(11.0))
                        .text_color(p.muted)
                        .child(label),
                )
        };

        let read_time = if s.reading_time_minutes == 0 {
            tr(lang, "status.lessThanMin").to_string()
        } else {
            format!("{} {}", s.reading_time_minutes, tr(lang, "status.minSuffix"))
        };

        let meta_row = |k: &'static str, v: String| {
            div()
                .flex()
                .flex_row()
                .justify_between()
                .gap(px(8.0))
                .text_size(px(12.0))
                .child(div().text_color(p.muted).child(k))
                .child(
                    div()
                        .text_color(p.text)
                        .font_weight(FontWeight::MEDIUM)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(v),
                )
        };

        let reveal_path = tab.path.clone();

        div()
            .id("info-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(10.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(stat_card(s.words.to_string(), tr(lang, "detail.words")))
                    .child(stat_card(read_time, tr(lang, "detail.readTime"))),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(stat_card(
                        s.chars_with_spaces.to_string(),
                        tr(lang, "detail.characters"),
                    ))
                    .child(stat_card(s.cjk_chars.to_string(), tr(lang, "detail.cjkChars"))),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(stat_card(s.paragraphs.to_string(), tr(lang, "detail.paragraphs")))
                    .child(stat_card(s.lines.to_string(), tr(lang, "detail.lines"))),
            )
            .child(
                div()
                    .mt(px(6.0))
                    .px(px(4.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(meta_row(tr(lang, "detail.encoding"), "UTF-8".into()))
                    .child(meta_row(
                        tr(lang, "detail.lineEnding"),
                        tab.line_ending.to_uppercase(),
                    ))
                    .child(meta_row(
                        tr(lang, "detail.headings"),
                        tab.outline.len().to_string(),
                    ))
                    .child(meta_row(
                        tr(lang, "detail.location"),
                        tab.path
                            .as_deref()
                            .unwrap_or(tr(lang, "detail.unsaved"))
                            .to_string(),
                    )),
            )
            .when_some(reveal_path, |d, path_str| {
                d.child(
                    div()
                        .id("info-reveal-btn")
                        .mt(px(6.0))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(6.0))
                        .bg(p.bg)
                        .border_1()
                        .border_color(p.border)
                        .text_size(px(12.0))
                        .text_color(p.text)
                        .text_center()
                        .hover(|s| s.bg(p.surface_hover))
                        .cursor_pointer()
                        .child(tr(lang, "detail.revealInFinder"))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            cx.reveal_path(Path::new(&path_str));
                        })),
                )
            })
            .into_any_element()
    }

    fn render_detail_marks(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let marks = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.marks.clone())
            .unwrap_or_default();

        let mut list = div()
            .id("marks-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(10.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .id("mark-add-btn")
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(p.accent)
                    .text_color(gpui::white())
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_center()
                    .cursor_pointer()
                    .child(tr(lang, "detail.bookmarkLine"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.bookmark_current_line(cx);
                    })),
            );

        if marks.is_empty() {
            list = list.child(
                div()
                    .py(px(20.0))
                    .text_center()
                    .text_size(px(12.0))
                    .text_color(p.muted)
                    .child(tr(lang, "detail.noMarks")),
            );
        } else {
            for (idx, m) in marks.into_iter().enumerate() {
                let line = m.line;
                list = list.child(
                    div()
                        .id(("mark-card", idx))
                        .p(px(9.0))
                        .rounded(px(7.0))
                        .bg(p.bg)
                        .border_1()
                        .border_color(p.border)
                        .hover(|s| s.border_color(p.accent))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.jump_active_editor_line(line, window, cx);
                        }))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(m.label),
                        )
                        .child(
                            div()
                                .mt(px(3.0))
                                .flex()
                                .flex_row()
                                .justify_between()
                                .text_size(px(11.0))
                                .text_color(p.muted)
                                .child(format!("Ln {}", line))
                                .child(
                                    div()
                                        .id(("mark-del", idx))
                                        .px(px(4.0))
                                        .rounded(px(4.0))
                                        .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                                        .child("×")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            if let Some(tab) = this.tabs.get_mut(this.active_tab)
                                                && idx < tab.marks.len()
                                            {
                                                tab.marks.remove(idx);
                                                cx.notify();
                                            }
                                        })),
                                ),
                        ),
                );
            }
        }

        list.into_any_element()
    }

    fn render_detail_history(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let snaps = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.snapshots.clone())
            .unwrap_or_default();

        let mut list = div()
            .id("hist-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(10.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .id("snap-save-btn")
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(p.accent)
                    .text_color(gpui::white())
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_center()
                    .cursor_pointer()
                    .child(tr(lang, "detail.saveSnapshot"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.save_manual_snapshot(cx);
                    })),
            );

        if snaps.is_empty() {
            list = list.child(
                div()
                    .py(px(20.0))
                    .text_center()
                    .text_size(px(12.0))
                    .text_color(p.muted)
                    .child(tr(lang, "detail.noSnapshots")),
            );
        } else {
            for (idx, snap) in snaps.into_iter().enumerate() {
                let id = snap.id.clone();
                let ts_str = chrono::DateTime::from_timestamp_millis(snap.timestamp)
                    .map(|dt| dt.with_timezone(&chrono::Local).format("%m-%d %H:%M:%S").to_string())
                    .unwrap_or_default();
                list = list.child(
                    div()
                        .p(px(9.0))
                        .rounded(px(7.0))
                        .bg(p.bg)
                        .border_1()
                        .border_color(p.border)
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(if snap.preview.is_empty() {
                                    "(empty)".to_string()
                                } else {
                                    snap.preview
                                }),
                        )
                        .child(
                            div()
                                .mt(px(4.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .text_size(px(11.0))
                                .text_color(p.muted)
                                .child(format!("{} · {} B", ts_str, snap.size))
                                .child(
                                    div()
                                        .id(("snap-restore", idx))
                                        .px(px(6.0))
                                        .py(px(2.0))
                                        .rounded(px(4.0))
                                        .bg(p.accent.opacity(0.14))
                                        .text_color(p.accent)
                                        .cursor_pointer()
                                        .child(tr(lang, "detail.restoreVersion"))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.restore_snapshot_id(&id, cx);
                                        })),
                                ),
                        ),
                );
            }
        }

        list.into_any_element()
    }

    fn render_detail_links(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let links = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.links.clone())
            .unwrap_or_default();

        let mut list = div()
            .id("links-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(10.0))
            .flex()
            .flex_col()
            .gap(px(6.0));

        if links.is_empty() {
            list = list.child(
                div()
                    .py(px(20.0))
                    .text_center()
                    .text_size(px(12.0))
                    .text_color(p.muted)
                    .child(tr(lang, "detail.noLinks")),
            );
        } else {
            for (idx, link) in links.into_iter().enumerate() {
                let url = link.url.clone();
                let offset = link.offset;
                list = list.child(
                    div()
                        .id(("link-card", idx))
                        .p(px(8.0))
                        .rounded(px(7.0))
                        .bg(p.bg)
                        .border_1()
                        .border_color(p.border)
                        .hover(|s| s.border_color(p.accent))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if url.starts_with("http://") || url.starts_with("https://") {
                                cx.open_url(&url);
                            } else {
                                this.jump_active_editor(offset, window, cx);
                            }
                        }))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(format!(
                                    "{} {}",
                                    if link.is_image { "🖼" } else { "🔗" },
                                    link.text
                                )),
                        )
                        .child(
                            div()
                                .mt(px(2.0))
                                .text_size(px(10.5))
                                .text_color(p.muted)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(link.url),
                        ),
                );
            }
        }

        list.into_any_element()
    }

    pub fn render_statusbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let active_source = self.active_source_mode(cx);
        let active_focus = self.active_focus_mode(cx);
        let active_typewriter = self.active_typewriter_mode(cx);
        let active_readonly = self.active_read_only(cx);
        let (ln, col) = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.editor.read(cx).cursor_line_col())
            .unwrap_or((1, 1));
        let (words, chars, line_ending) = self
            .tabs
            .get(self.active_tab)
            .map(|t| (t.stats.words, t.stats.chars_with_spaces, t.line_ending.clone()))
            .unwrap_or((0, 0, "lf".into()));

        let sbtn = |id: &'static str, label: SharedString, active: bool| {
            div()
                .id(id)
                .px(px(7.0))
                .py(px(2.0))
                .rounded(px(4.0))
                .text_size(px(11.5))
                .bg(if active {
                    p.accent.opacity(0.14)
                } else {
                    gpui::transparent_black()
                })
                .text_color(if active { p.accent } else { p.muted })
                .when(active, |d| d.font_weight(FontWeight::MEDIUM))
                .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                .cursor_pointer()
                .child(label)
        };

        div()
            .h(px(26.0))
            .w_full()
            .flex_shrink_0()
            .px(px(10.0))
            .bg(p.sidebar_bg)
            .border_t_1()
            .border_color(p.border)
            .when(self.settings.appearance.status_bar_auto_hide, |d| {
                d.opacity(0.22).hover(|s| s.opacity(1.0))
            })
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        sbtn(
                            "st-mode",
                            if active_source {
                                tr(lang, "status.source").into()
                            } else {
                                tr(lang, "status.live").into()
                            },
                            active_source,
                        )
                        .on_click(cx.listener(|t, _, _, cx| t.toggle_source_mode(cx))),
                    )
                    .child(
                        sbtn("st-focus", tr(lang, "status.focus").into(), active_focus)
                            .on_click(cx.listener(|t, _, _, cx| t.toggle_focus_mode(cx))),
                    )
                    .child(
                        sbtn(
                            "st-tw",
                            tr(lang, "status.typewriter").into(),
                            active_typewriter,
                        )
                        .on_click(cx.listener(|t, _, _, cx| t.toggle_typewriter_mode(cx))),
                    )
                    .child(
                        sbtn("st-zen", tr(lang, "status.zen").into(), self.zen_mode)
                            .on_click(cx.listener(|t, _, _, cx| t.toggle_zen_mode(cx))),
                    )
                    .child(
                        sbtn("st-ro", tr(lang, "status.readOnly").into(), active_readonly)
                            .on_click(cx.listener(|t, _, _, cx| t.toggle_read_only(cx))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        sbtn("st-theme", self.theme.name.into(), false).on_click(cx.listener(
                            |t, _, _, cx| {
                                t.settings_modal = Some(SettingsSection::Appearance);
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        sbtn("st-eol", line_ending.to_uppercase().into(), false).on_click(
                            cx.listener(|t, _, _, cx| t.toggle_active_line_ending(cx)),
                        ),
                    )
                    .child(
                        div()
                            .px(px(6.0))
                            .text_size(px(11.5))
                            .text_color(p.muted)
                            .child(format!("Ln {}, Col {}", ln, col)),
                    )
                    .child(
                        sbtn(
                            "st-wc",
                            format!(
                                "{} {} · {} {}",
                                words,
                                tr(lang, "status.wordsUnit"),
                                chars,
                                tr(lang, "status.charsUnit")
                            )
                            .into(),
                            self.wordcount_popover,
                        )
                        .on_click(cx.listener(|t, _, _, cx| {
                            t.wordcount_popover = !t.wordcount_popover;
                            cx.notify();
                        })),
                    ),
            )
    }

    pub fn render_find_bar(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let (total, active_idx) = self
            .tabs
            .get(self.active_tab)
            .map(|t| {
                let ed = t.editor.read(cx);
                (ed.find_matches.len(), ed.active_find_idx)
            })
            .unwrap_or((0, None));
        let count_str = if total == 0 {
            "0 / 0".to_string()
        } else {
            format!("{} / {}", active_idx.unwrap_or(0) + 1, total)
        };

        let small_btn = |id: &'static str, label: &'static str, active: bool| {
            div()
                .id(id)
                .px(px(7.0))
                .py(px(3.0))
                .rounded(px(5.0))
                .border_1()
                .border_color(if active { p.accent } else { p.border })
                .bg(if active {
                    p.accent.opacity(0.16)
                } else {
                    p.surface
                })
                .text_size(px(11.5))
                .text_color(if active { p.accent } else { p.text })
                .hover(|s| s.bg(p.surface_hover))
                .cursor_pointer()
                .child(label)
        };

        div()
            .absolute()
            .top(px(10.0))
            .right(px(20.0))
            .w(px(390.0))
            .p(px(8.0))
            .rounded(px(10.0))
            .bg(p.bg)
            .border_1()
            .border_color(p.border)
            .shadow_md()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .child(
                        small_btn("fb-toggle-rep", if self.replace_open { "▾" } else { "▸" }, false)
                            .on_click(cx.listener(|t, _, _, cx| {
                                t.replace_open = !t.replace_open;
                                cx.notify();
                            })),
                    )
                    .child(div().flex_1().min_w_0().child(self.find_input.clone()))
                    .child(
                        div()
                            .min_w(px(44.0))
                            .text_center()
                            .text_size(px(11.0))
                            .text_color(p.muted)
                            .child(count_str),
                    )
                    .child(small_btn("fb-case", "Aa", self.find_case).on_click(cx.listener(
                        |t, _, _, cx| {
                            t.find_case = !t.find_case;
                            t.sync_find_query(cx);
                        },
                    )))
                    .child(small_btn("fb-regex", ".*", self.find_regex).on_click(cx.listener(
                        |t, _, _, cx| {
                            t.find_regex = !t.find_regex;
                            t.sync_find_query(cx);
                        },
                    )))
                    .child(small_btn("fb-prev", "↑", false).on_click(cx.listener(|t, _, _, cx| {
                        t.with_active_editor(cx, |ed, cx| ed.find_next(true, cx));
                    })))
                    .child(small_btn("fb-next", "↓", false).on_click(cx.listener(|t, _, _, cx| {
                        t.with_active_editor(cx, |ed, cx| ed.find_next(false, cx));
                    })))
                    .child(small_btn("fb-close", "×", false).on_click(cx.listener(
                        |t, _, _, cx| {
                            t.find_open = false;
                            t.with_active_editor(cx, |ed, cx| {
                                ed.update_find(String::new(), false, false, cx)
                            });
                            cx.notify();
                        },
                    ))),
            )
            .when(self.replace_open, |d| {
                d.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .pl(px(26.0))
                        .child(div().flex_1().min_w_0().child(self.replace_input.clone()))
                        .child(small_btn("fb-rep", tr(lang, "find.replace"), false).on_click(
                            cx.listener(|t, _, _, cx| {
                                let rep = t.replace_input.read(cx).text().to_string();
                                t.with_active_editor(cx, |ed, cx| ed.replace_current(&rep, cx));
                            }),
                        ))
                        .child(small_btn("fb-rep-all", tr(lang, "find.replaceAll"), false).on_click(
                            cx.listener(|t, _, _, cx| {
                                let rep = t.replace_input.read(cx).text().to_string();
                                t.with_active_editor(cx, |ed, cx| {
                                    ed.replace_all(&rep, cx);
                                });
                            }),
                        )),
                )
            })
    }
}
