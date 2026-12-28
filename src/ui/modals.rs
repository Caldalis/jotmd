use gpui::{ClipboardItem, Context, FontWeight, Point, Pixels, Window, div, prelude::*, px, rgba};
use std::path::Path;

use crate::i18n::{tr, tr_theme_desc};
use crate::themes::builtin_themes;
use crate::ui::workbench::{
    ContextMenuKind, ContextMenuState, JotWorkbench, PaletteMode, SettingsSection,
};

impl JotWorkbench {
    pub fn render_settings_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let section = self.settings_modal.unwrap_or(SettingsSection::General);

        let nav_items = [
            (SettingsSection::General, tr(lang, "settings.nav.general")),
            (SettingsSection::Appearance, tr(lang, "settings.nav.appearance")),
            (SettingsSection::Editor, tr(lang, "settings.nav.editor")),
            (SettingsSection::Files, tr(lang, "settings.nav.files")),
            (SettingsSection::Shortcuts, tr(lang, "settings.nav.shortcuts")),
        ];

        let mut nav = div()
            .w(px(214.0))
            .flex_shrink_0()
            .h_full()
            .bg(p.sidebar_bg)
            .border_r_1()
            .border_color(p.border)
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(3.0))
            .overflow_hidden()
            .child(
                div()
                    .px(px(10.0))
                    .pb(px(10.0))
                    .pt(px(2.0))
                    .text_size(px(13.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.heading)
                    .child(tr(lang, "settings.title")),
            );

        for (i, (sec, label)) in nav_items.into_iter().enumerate() {
            let active = section == sec;
            nav = nav.child(
                div()
                    .id(("set-nav", i))
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(7.0))
                    .text_size(px(13.0))
                    .bg(if active {
                        p.accent.opacity(0.16)
                    } else {
                        gpui::transparent_black()
                    })
                    .text_color(if active { p.accent } else { p.text })
                    .when(active, |d| d.font_weight(FontWeight::SEMIBOLD))
                    .hover(|s| if active { s } else { s.bg(p.surface_hover) })
                    .cursor_pointer()
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings_modal = Some(sec);
                        cx.notify();
                    })),
            );
        }

        // Clean, non-overflowing TOML config path footer with click-to-copy!
        nav = nav.child(
            div()
                .mt_auto()
                .pt(px(10.0))
                .border_t_1()
                .border_color(p.border.opacity(0.7))
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .px(px(2.0))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(p.muted)
                                .child(tr(lang, "settings.configNote")),
                        )
                        .when(self.copied_config_path, |d| {
                            d.child(
                                div()
                                    .text_size(px(10.5))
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
                        .px(px(7.0))
                        .py(px(5.0))
                        .rounded(px(6.0))
                        .bg(p.bg.opacity(0.7))
                        .border_1()
                        .border_color(p.border.opacity(0.75))
                        .text_size(px(10.5))
                        .line_height(px(15.0))
                        .text_color(p.muted)
                        .hover(|s| {
                            s.bg(p.surface_hover)
                                .border_color(p.accent.opacity(0.5))
                                .text_color(p.text)
                        })
                        .cursor_pointer()
                        .child("~/.config/jotmd/\nsettings.toml")
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                "~/.config/jotmd/settings.toml".to_string(),
                            ));
                            this.copied_config_path = true;
                            this.show_toast(tr(this.lang, "toast.copiedPath"), cx);
                            cx.notify();
                        })),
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
            SettingsSection::General => self.render_settings_general(cx),
            SettingsSection::Appearance => self.render_settings_appearance(cx),
            SettingsSection::Editor => self.render_settings_editor(cx),
            SettingsSection::Files => self.render_settings_files(cx),
            SettingsSection::Shortcuts => self.render_settings_shortcuts(),
        };

        div()
            .id("settings-overlay")
            .absolute()
            .inset_0()
            .bg(rgba(0x00000060))
            .flex()
            .items_center()
            .justify_center()
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings_modal = None;
                this.copied_config_path = false;
                cx.notify();
            }))
            .child(
                div()
                    .id("settings-modal-card")
                    .w(px(820.0))
                    .h(px(580.0))
                    .max_w(px(860.0))
                    .max_h(px(620.0))
                    .bg(p.bg)
                    .border_1()
                    .border_color(p.border)
                    .rounded(px(12.0))
                    .shadow_lg()
                    .overflow_hidden()
                    .flex()
                    .flex_row()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(nav)
                    .child(
                        div()
                            .id("settings-content-scroll")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .px(px(26.0))
                            .py(px(20.0))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .mb(px(14.0))
                                    .child(
                                        div()
                                            .text_size(px(17.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.heading)
                                            .child(section_title),
                                    )
                                    .child(
                                        div()
                                            .id("set-close-x")
                                            .w(px(26.0))
                                            .h(px(26.0))
                                            .rounded(px(6.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(px(14.0))
                                            .text_color(p.muted)
                                            .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                                            .cursor_pointer()
                                            .child("×")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.settings_modal = None;
                                                this.copied_config_path = false;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(body),
                    ),
            )
    }

    fn setting_row(&self, label: &str, desc: Option<&str>, control: gpui::Div) -> gpui::Div {
        let p = self.theme.palette;
        div()
            .w_full()
            .py(px(10.0))
            .border_b_1()
            .border_color(p.border.opacity(0.65))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(14.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text)
                            .child(label.to_string()),
                    )
                    .when_some(desc, |d, txt| {
                        d.child(
                            div()
                                .mt(px(2.0))
                                .text_size(px(12.0))
                                .text_color(p.muted)
                                .child(txt.to_string()),
                        )
                    }),
            )
            .child(control)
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
                .w(px(38.0))
                .h(px(22.0))
                .p(px(2.0))
                .rounded_full()
                .bg(if checked { p.accent } else { p.border })
                .flex()
                .flex_row()
                .items_center()
                .when(checked, |d| d.justify_end())
                .cursor_pointer()
                .child(div().w(px(18.0)).h(px(18.0)).rounded_full().bg(gpui::white()))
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
        let mut bar = div()
            .flex()
            .flex_row()
            .gap(px(2.0))
            .p(px(2.0))
            .rounded(px(7.0))
            .bg(p.surface)
            .border_1()
            .border_color(p.border);

        for (i, &(val, label)) in options.iter().enumerate() {
            let active = val == active_val;
            let cb = on_select.clone();
            bar = bar.child(
                div()
                    .id((id_prefix, i))
                    .px(px(9.0))
                    .py(px(4.0))
                    .rounded(px(5.0))
                    .text_size(px(12.0))
                    .bg(if active {
                        p.accent.opacity(0.16)
                    } else {
                        gpui::transparent_black()
                    })
                    .text_color(if active { p.accent } else { p.muted })
                    .when(active, |d| d.font_weight(FontWeight::SEMIBOLD))
                    .hover(|s| if active { s } else { s.bg(p.surface_hover).text_color(p.text) })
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
            .gap(px(6.0))
            .child(
                div()
                    .id((id_prefix, 0usize))
                    .w(px(26.0))
                    .h(px(26.0))
                    .rounded(px(6.0))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(p.text)
                    .hover(|s| s.bg(p.surface_hover))
                    .cursor_pointer()
                    .child("−")
                    .on_click(cx.listener(move |this, _, _, cx| on_dec(this, cx))),
            )
            .child(
                div()
                    .min_w(px(54.0))
                    .text_center()
                    .text_size(px(12.5))
                    .text_color(p.text)
                    .child(value_label),
            )
            .child(
                div()
                    .id((id_prefix, 1usize))
                    .w(px(26.0))
                    .h(px(26.0))
                    .rounded(px(6.0))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(p.text)
                    .hover(|s| s.bg(p.surface_hover))
                    .cursor_pointer()
                    .child("+")
                    .on_click(cx.listener(move |this, _, _, cx| on_inc(this, cx))),
            )
    }

    fn render_settings_general(&self, cx: &mut Context<Self>) -> gpui::Div {
        let lang = self.lang;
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
            .child(self.setting_row(
                tr(lang, "settings.language"),
                Some(tr(lang, "settings.languageDesc")),
                self.segmented_choice(
                    "set-lang",
                    &lang_opts,
                    &self.settings.general.language,
                    |this, v, cx| this.set_language(v, cx),
                    cx,
                ),
            ))
            .child(self.setting_row(
                tr(lang, "settings.colorMode"),
                Some(tr(lang, "settings.colorModeDesc")),
                self.segmented_choice(
                    "set-mode-gen",
                    &mode_opts,
                    &self.settings.appearance.mode,
                    |this, v, cx| this.set_appearance_mode(v, cx),
                    cx,
                ),
            ))
            .child(self.setting_row(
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
            ))
            .child(
                div()
                    .mt(px(14.0))
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .bg(self.theme.palette.surface)
                    .border_1()
                    .border_color(self.theme.palette.border)
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(self.theme.palette.heading)
                            .child(tr(lang, "settings.aboutRuntime")),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .text_size(px(12.0))
                            .line_height(px(18.0))
                            .text_color(self.theme.palette.muted)
                            .child(tr(lang, "settings.aboutRuntimeDesc")),
                    ),
            )
    }

    fn render_settings_appearance(&self, cx: &mut Context<Self>) -> gpui::Div {
        let p = self.theme.palette;
        let lang = self.lang;
        let mode_opts = [
            ("auto", tr(lang, "settings.colorMode.auto")),
            ("light", tr(lang, "settings.colorMode.light")),
            ("dark", tr(lang, "settings.colorMode.dark")),
        ];

        let mut theme_grid = div().flex().flex_row().flex_wrap().gap(px(10.0)).my(px(10.0));
        for (i, t) in builtin_themes().into_iter().enumerate() {
            let active = self.settings.appearance.theme == t.id;
            let swatch = if t.scheme == crate::themes::ThemeScheme::DarkOnly
                || self.settings.appearance.mode == "dark"
            {
                t.dark
            } else {
                t.light
            };
            let tid = t.id;
            theme_grid = theme_grid.child(
                div()
                    .id(("theme-card", i))
                    .w(px(166.0))
                    .p(px(9.0))
                    .rounded(px(9.0))
                    .bg(p.surface)
                    .border_2()
                    .border_color(if active { p.accent } else { p.border })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_theme_id(tid, cx);
                    }))
                    .child(
                        div()
                            .h(px(46.0))
                            .p(px(7.0))
                            .mb(px(6.0))
                            .rounded(px(6.0))
                            .bg(swatch.bg)
                            .border_1()
                            .border_color(swatch.border)
                            .flex()
                            .flex_col()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(swatch.heading)
                                    .child("Heading"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(5.0))
                                    .items_center()
                                    .child(div().w(px(24.0)).h(px(4.0)).rounded(px(2.0)).bg(swatch.accent))
                                    .child(div().w(px(44.0)).h(px(4.0)).rounded(px(2.0)).bg(swatch.text.opacity(0.45))),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(t.name),
                    )
                    .child(
                        div()
                            .mt(px(2.0))
                            .text_size(px(10.5))
                            .line_height(px(14.5))
                            .text_color(p.muted)
                            .child(tr_theme_desc(lang, t.id)),
                    ),
            );
        }

        div()
            .flex()
            .flex_col()
            .child(self.setting_row(
                tr(lang, "settings.colorMode"),
                Some(tr(lang, "settings.colorModeDesc")),
                self.segmented_choice(
                    "set-mode-app",
                    &mode_opts,
                    &self.settings.appearance.mode,
                    |this, v, cx| this.set_appearance_mode(v, cx),
                    cx,
                ),
            ))
            .child(
                div()
                    .mt(px(12.0))
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.heading)
                    .child(tr(lang, "settings.builtinThemes")),
            )
            .child(theme_grid)
            .child(self.setting_row(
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
            ))
            .child(self.setting_row(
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
            ))
            .child(self.setting_row(
                tr(lang, "settings.contentWidth"),
                None,
                self.stepper_control(
                    "set-cw",
                    format!("{}px", self.settings.appearance.content_width),
                    |this, cx| {
                        this.settings.appearance.content_width =
                            this.settings.appearance.content_width.saturating_sub(40).max(560);
                        this.persist_and_sync_settings(cx);
                    },
                    |this, cx| {
                        this.settings.appearance.content_width =
                            (this.settings.appearance.content_width + 40).min(1200);
                        this.persist_and_sync_settings(cx);
                    },
                    cx,
                ),
            ))
            .child(self.setting_row(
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
            ))
            .child(self.setting_row(
                tr(lang, "settings.showStatusBar"),
                None,
                self.toggle_pill(
                    "set-sb",
                    self.settings.appearance.status_bar,
                    |this, cx| {
                        this.settings.appearance.status_bar = !this.settings.appearance.status_bar;
                        this.persist_and_sync_settings(cx);
                    },
                    cx,
                ),
            ))
            .child(self.setting_row(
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
            ))
    }

    fn render_settings_editor(&self, cx: &mut Context<Self>) -> gpui::Div {
        let lang = self.lang;
        let eol_opts = [("lf", "Unix (LF)"), ("crlf", "Windows (CRLF)")];

        div()
            .flex()
            .flex_col()
            .child(self.setting_row(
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
            ))
            .child(self.setting_row(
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
            ))
            .child(self.setting_row(
                tr(lang, "settings.autoNumbering"),
                Some(tr(lang, "settings.autoNumberingDesc")),
                self.toggle_pill(
                    "set-autonum",
                    self.settings.editor.auto_numbering,
                    |this, cx| {
                        this.settings.editor.auto_numbering = !this.settings.editor.auto_numbering;
                        this.persist_and_sync_settings(cx);
                    },
                    cx,
                ),
            ))
            .child(self.setting_row(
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
            ))
            .child(self.setting_row(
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
            ))
            .child(self.setting_row(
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
            ))
    }

    fn render_settings_files(&self, cx: &mut Context<Self>) -> gpui::Div {
        let lang = self.lang;
        div()
            .flex()
            .flex_col()
            .child(self.setting_row(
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
            ))
            .child(self.setting_row(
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
            ))
            .child(self.setting_row(
                tr(lang, "settings.imageAssetsFolder"),
                Some(tr(lang, "settings.imageAssetsFolderDesc")),
                div().w(px(150.0)).child(self.assets_folder_input.clone()),
            ))
    }

    fn render_settings_shortcuts(&self) -> gpui::Div {
        let p = self.theme.palette;
        let lang = self.lang;
        let rows = [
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
            ("Cmd/Ctrl + 1 .. 6 / 0", tr(lang, "menu.h1")),
            ("Cmd/Ctrl + B / I / U", tr(lang, "menu.strong")),
            ("Cmd/Ctrl + Shift + `", tr(lang, "menu.inlineCode")),
            ("Cmd/Ctrl + K", tr(lang, "menu.hyperlink")),
            ("Cmd/Ctrl + Alt + T / C / B", tr(lang, "menu.table")),
            ("Alt + Up / Down", "Move Line Up / Down"),
            ("Cmd/Ctrl + S / Shift + S", tr(lang, "menu.save")),
        ];

        let mut list = div().flex().flex_col();
        for (keys, desc) in rows {
            list = list.child(
                div()
                    .py(px(7.0))
                    .border_b_1()
                    .border_color(p.border.opacity(0.6))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(div().text_size(px(13.0)).text_color(p.text).child(desc))
                    .child(
                        div()
                            .px(px(6.0))
                            .py(px(2.0))
                            .rounded(px(4.0))
                            .bg(p.surface)
                            .border_1()
                            .border_color(p.border)
                            .text_size(px(11.0))
                            .text_color(p.muted)
                            .child(keys),
                    ),
            );
        }
        list
    }

    pub fn render_export_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;

        let item = |id: &'static str, title: &'static str, desc: &'static str| {
            div()
                .id(id)
                .w_full()
                .p(px(12.0))
                .rounded(px(8.0))
                .bg(p.surface)
                .border_1()
                .border_color(p.border)
                .hover(|s| s.border_color(p.accent).bg(p.surface_hover))
                .cursor_pointer()
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .child(title),
                )
                .child(
                    div()
                        .mt(px(3.0))
                        .text_size(px(12.0))
                        .text_color(p.muted)
                        .child(desc),
                )
        };

        div()
            .id("export-overlay")
            .absolute()
            .inset_0()
            .bg(rgba(0x00000060))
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
                    .w(px(460.0))
                    .p(px(20.0))
                    .rounded(px(12.0))
                    .bg(p.bg)
                    .border_1()
                    .border_color(p.border)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .mb(px(4.0))
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.heading)
                                    .child(tr(lang, "export.title")),
                            )
                            .child(
                                div()
                                    .id("exp-close")
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .rounded(px(5.0))
                                    .text_color(p.muted)
                                    .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                                    .cursor_pointer()
                                    .child("×")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.export_modal = false;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        item(
                            "exp-styled",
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
                            tr(lang, "export.copyHtml"),
                            tr(lang, "export.copyHtmlDesc"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.export_modal = false;
                            this.copy_active_html(cx);
                        })),
                    ),
            )
    }

    pub fn render_palette_modal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let mode = self.palette_mode.unwrap_or(PaletteMode::Commands);
        let query = self.palette_input.read(cx).text().trim().to_lowercase();

        let mut list = div()
            .id("palette-list-scroll")
            .max_h(px(360.0))
            .overflow_y_scroll()
            .p(px(6.0))
            .flex()
            .flex_col()
            .gap(px(2.0));

        match mode {
            PaletteMode::Commands => {
                let cmds = self.filtered_commands(&query);
                if cmds.is_empty() {
                    list = list.child(
                        div()
                            .py(px(20.0))
                            .text_center()
                            .text_size(px(12.5))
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
                                .px(px(10.0))
                                .py(px(8.0))
                                .rounded(px(7.0))
                                .bg(if selected {
                                    p.accent.opacity(0.16)
                                } else {
                                    gpui::transparent_black()
                                })
                                .hover(|s| s.bg(p.accent.opacity(0.12)))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.palette_mode = None;
                                    this.execute_command_id(cmd_id, window, cx);
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .px(px(6.0))
                                                .py(px(2.0))
                                                .rounded(px(4.0))
                                                .bg(p.surface)
                                                .text_size(px(10.0))
                                                .text_color(p.muted)
                                                .child(cmd.category),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(13.0))
                                                .text_color(p.text)
                                                .child(cmd.label),
                                        ),
                                )
                                .when(!cmd.shortcut.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .px(px(6.0))
                                            .py(px(1.0))
                                            .rounded(px(4.0))
                                            .bg(p.surface)
                                            .border_1()
                                            .border_color(p.border)
                                            .text_size(px(10.5))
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
                            .py(px(20.0))
                            .text_center()
                            .text_size(px(12.5))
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
                                .px(px(10.0))
                                .py(px(7.0))
                                .rounded(px(7.0))
                                .bg(if selected {
                                    p.accent.opacity(0.16)
                                } else {
                                    gpui::transparent_black()
                                })
                                .hover(|s| s.bg(p.accent.opacity(0.12)))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.palette_mode = None;
                                    this.open_file_path(&path, window, cx);
                                }))
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .text_color(p.text)
                                        .child(file.name),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.0))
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
            .absolute()
            .inset_0()
            .pt(px(72.0))
            .bg(rgba(0x00000050))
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
                    .w(px(560.0))
                    .rounded(px(12.0))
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
                            .p(px(10.0))
                            .border_b_1()
                            .border_color(p.border)
                            .child(self.palette_input.clone()),
                    )
                    .child(list),
            )
    }

    pub fn render_slash_menu(&self, origin: Point<Pixels>, cx: &mut Context<Self>) -> impl IntoElement {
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

        let mut menu = div()
            .id("slash-menu")
            .absolute()
            .left(origin.x.clamp(px(16.0), px(720.0)))
            .top(origin.y.clamp(px(48.0), px(420.0)))
            .w(px(230.0))
            .max_h(px(300.0))
            .overflow_y_scroll()
            .p(px(4.0))
            .rounded(px(9.0))
            .bg(p.bg)
            .border_1()
            .border_color(p.border)
            .shadow_lg()
            .flex()
            .flex_col();

        for (i, &(action_id, label)) in items.iter().enumerate() {
            menu = menu.child(
                div()
                    .id(("slash-it", i))
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .text_size(px(12.5))
                    .text_color(p.text)
                    .hover(|s| s.bg(p.accent.opacity(0.15)))
                    .cursor_pointer()
                    .child(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_slash_command(action_id, window, cx);
                    })),
            );
        }

        menu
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
            .absolute()
            .left(state.position.x.clamp(px(8.0), px(960.0)))
            .top(state.position.y.clamp(px(40.0), px(520.0)))
            .w(px(220.0))
            .p(px(4.0))
            .rounded(px(9.0))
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
                .px(px(10.0))
                .py(px(6.0))
                .rounded(px(6.0))
                .text_size(px(12.5))
                .text_color(if danger { gpui::rgb(0xdc2626).into() } else { p.text })
                .hover(move |s| {
                    if danger {
                        s.bg(rgba(0xdc262624))
                    } else {
                        s.bg(p.accent.opacity(0.14))
                    }
                })
                .cursor_pointer()
                .child(label)
        };
        let sep = || div().h(px(1.0)).mx(px(6.0)).my(px(4.0)).bg(p.border);

        match state.kind {
            ContextMenuKind::Editor => {
                card = card
                    .child(mitem("cm-bold", tr(lang, "menu.strong"), false).on_click(cx.listener(
                        |t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| {
                                ed.cmd_inline_wrap("**", "**", "bold", cx)
                            });
                            cx.notify();
                        },
                    )))
                    .child(mitem("cm-em", tr(lang, "menu.emphasis"), false).on_click(cx.listener(
                        |t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| {
                                ed.cmd_inline_wrap("*", "*", "italic", cx)
                            });
                            cx.notify();
                        },
                    )))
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
                    .child(mitem("cm-tbl", tr(lang, "menu.table"), false).on_click(cx.listener(
                        |t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| ed.cmd_insert_table(cx));
                            cx.notify();
                        },
                    )))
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
                    .child(mitem("cm-mmd", tr(lang, "menu.mermaid"), false).on_click(cx.listener(
                        |t, _, _, cx| {
                            t.context_menu = None;
                            t.with_active_editor(cx, |ed, cx| ed.cmd_insert_mermaid(cx));
                            cx.notify();
                        },
                    )))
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
                    card = card.child(mitem("ft-cm-open", tr(lang, "menu.openFile"), false).on_click(
                        cx.listener(move |t, _, window, cx| {
                            t.context_menu = None;
                            t.open_file_path(&p_open, window, cx);
                        }),
                    ));
                }
                card = card
                    .child(mitem("ft-cm-new", tr(lang, "sidebar.newFile"), false).on_click(
                        cx.listener(move |t, _, window, cx| {
                            t.context_menu = None;
                            t.create_new_file_in_dir(&p_new, window, cx);
                        }),
                    ))
                    .when(!is_dir, |d| {
                        d.child(mitem("ft-cm-dup", tr(lang, "ctx.duplicate"), false).on_click(cx.listener(
                            move |t, _, window, cx| {
                                t.context_menu = None;
                                t.duplicate_tree_file(&p_dup, window, cx);
                            },
                        )))
                    })
                    .child(mitem("ft-cm-copy", tr(lang, "ctx.copyPath"), false).on_click(cx.listener(
                        move |t, _, _, cx| {
                            t.context_menu = None;
                            cx.write_to_clipboard(ClipboardItem::new_string(p_copy.clone()));
                            t.show_toast(tr(t.lang, "toast.copiedPath"), cx);
                            cx.notify();
                        },
                    )))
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
                    .child(mitem("ft-cm-trash", tr(lang, "ctx.moveToTrash"), true).on_click(cx.listener(
                        move |t, _, _, cx| {
                            t.context_menu = None;
                            t.trash_tree_path(&p_trash, cx);
                        },
                    )));
            }
        }

        div()
            .id("ctx-menu-backdrop")
            .absolute()
            .inset_0()
            .on_click(cx.listener(|this, _, _, cx| {
                this.context_menu = None;
                cx.notify();
            }))
            .child(card)
    }

    pub fn render_wordcount_popover(&self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.theme.palette;
        let lang = self.lang;
        let s = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.stats.clone())
            .unwrap_or_default();

        let row = |k: &'static str, v: String| {
            div()
                .py(px(3.0))
                .flex()
                .flex_row()
                .justify_between()
                .text_size(px(12.0))
                .child(div().text_color(p.muted).child(k))
                .child(div().font_weight(FontWeight::MEDIUM).text_color(p.text).child(v))
        };

        let read_time = if s.reading_time_minutes == 0 {
            tr(lang, "status.lessThanMin").to_string()
        } else {
            format!("{} {}", s.reading_time_minutes, tr(lang, "status.minSuffix"))
        };

        div()
            .absolute()
            .bottom(px(32.0))
            .right(px(12.0))
            .w(px(240.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .bg(p.bg)
            .border_1()
            .border_color(p.border)
            .shadow_lg()
            .flex()
            .flex_col()
            .child(
                div()
                    .mb(px(6.0))
                    .text_size(px(12.5))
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
