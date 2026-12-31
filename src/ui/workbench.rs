use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use async_channel::Sender;
use gpui::{
    Animation, AnimationExt, App, ClipboardItem, Context, Entity, FocusHandle, Focusable,
    PathPromptOptions, Pixels, Point, ScrollHandle, Window, WindowAppearance, div, ease_out_quint,
    prelude::*, px,
};

use crate::core::export::{build_theme_export_css, export_html_file, render_markdown_to_html_fragment};
use crate::core::fs_ops::{
    FileNode, build_file_tree, create_directory, create_file, delete_to_trash, duplicate_file,
    read_text_file, write_text_file_atomic,
};
use crate::core::history::{SnapshotEntry, list_snapshots, read_snapshot, save_snapshot};
use crate::core::markdown_stats::{
    DocumentLink, DocumentStats, OutlineHeading, compute_stats, extract_links, extract_outline,
};
use crate::core::search::{
    QuickOpenFile, SearchFileResult, list_workspace_files, search_workspace,
};
use crate::core::settings::{AppSettings, load_settings, save_settings};
use crate::core::watcher::WorkspaceWatcher;
use crate::core::welcome::{MARKDOWN_REFERENCE_DOC, WELCOME_DOC_CONTENT};
use crate::editor::{EditorEvent, MarkdownEditor};
use crate::i18n::{ResolvedLang, tr};
use crate::themes::{ResolvedTheme, resolve_theme};
use crate::ui::icons::sp;
use crate::ui::menus::{
    CloseOverlay, FileExport, FileNew, FileOpen, FileOpenFolder, FileSave, FileSaveAs,
    FormatCjkSpacing, OpenCommandPalette, OpenFind, OpenFindReplace, OpenGlobalSearch,
    OpenPreferences, OpenQuickOpen, OpenReferenceDoc, OpenWelcomeDoc, SetLangEn, SetLangZh,
    TabClose, ThemeGithub, ThemeGothic, ThemeNewsprint, ThemeNight, ThemePastel, ThemePixyll,
    ThemeWhitey, ToggleAutoFitWidth, ToggleDetailPanel, ToggleFocusMode, ToggleSidebar,
    ToggleSourceMode, ToggleSplitView, ToggleToolbar, ToggleTypewriterMode, ToggleZenMode, ZoomIn,
    ZoomOut, ZoomReset, apply_native_menus,
};
use crate::ui::text_field::{TextField, TextFieldEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarTab {
    Files,
    Search,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailTab {
    Outline,
    Info,
    Marks,
    History,
    Links,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    General,
    Appearance,
    Editor,
    Files,
    Shortcuts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteMode {
    Commands,
    QuickOpen,
}

#[derive(Debug, Clone)]
pub struct Bookmark {
    pub line: usize,
    pub label: String,
}

#[derive(Debug, Clone)]
pub enum ContextMenuKind {
    Editor,
    FileTree { path: String, is_dir: bool },
}

#[derive(Debug, Clone)]
pub struct ContextMenuState {
    pub position: Point<Pixels>,
    pub kind: ContextMenuKind,
}

pub struct PaletteCommand {
    pub id: &'static str,
    pub category: &'static str,
    pub label: String,
    pub shortcut: &'static str,
}

pub struct DocumentTab {
    pub id: usize,
    pub title: String,
    pub path: Option<String>,
    pub dirty: bool,
    pub line_ending: String,
    pub editor: Entity<MarkdownEditor>,
    pub stats: DocumentStats,
    pub outline: Vec<OutlineHeading>,
    pub links: Vec<DocumentLink>,
    pub marks: Vec<Bookmark>,
    pub snapshots: Vec<SnapshotEntry>,
}

#[derive(Default)]
pub struct PanelScrollHandles {
    pub file_tree: ScrollHandle,
    pub search_results: ScrollHandle,
    pub outline: ScrollHandle,
    pub info: ScrollHandle,
    pub marks: ScrollHandle,
    pub history: ScrollHandle,
    pub links: ScrollHandle,
    pub settings: ScrollHandle,
    pub palette: ScrollHandle,
    pub slash_menu: ScrollHandle,
}

pub struct JotWorkbench {
    pub focus_handle: FocusHandle,
    pub settings: AppSettings,
    pub system_dark: bool,
    pub theme: ResolvedTheme,
    pub lang: ResolvedLang,

    pub tabs: Vec<DocumentTab>,
    pub active_tab: usize,
    next_tab_id: usize,

    pub split_open: bool,
    pub split_editor: Entity<MarkdownEditor>,
    pub zen_mode: bool,

    pub workspace_root: Option<PathBuf>,
    pub file_tree: Vec<FileNode>,
    pub expanded_dirs: HashSet<String>,
    pub quick_open_files: Vec<QuickOpenFile>,
    watcher: WorkspaceWatcher,
    watch_tx: Sender<Vec<String>>,

    pub sidebar_tab: SidebarTab,
    pub file_filter: Entity<TextField>,
    pub search_input: Entity<TextField>,
    pub search_case: bool,
    pub search_whole: bool,
    pub search_regex: bool,
    pub search_results: Vec<SearchFileResult>,

    pub detail_tab: DetailTab,
    pub outline_filter: Entity<TextField>,

    pub find_open: bool,
    pub replace_open: bool,
    pub find_input: Entity<TextField>,
    pub replace_input: Entity<TextField>,
    pub find_case: bool,
    pub find_regex: bool,

    pub settings_modal: Option<SettingsSection>,
    pub confirm_reset_settings: bool,
    pub copied_config_path: bool,
    pub assets_folder_input: Entity<TextField>,
    pub export_modal: bool,
    pub palette_mode: Option<PaletteMode>,
    pub palette_input: Entity<TextField>,
    pub palette_selected: usize,
    pub slash_menu: Option<Point<Pixels>>,
    pub context_menu: Option<ContextMenuState>,
    pub wordcount_popover: bool,
    pub toast: Option<String>,
    toast_seq: u64,
    theme_cache_dirty: bool,
    pub scroll_handles: PanelScrollHandles,
}

impl Focusable for JotWorkbench {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl JotWorkbench {
    pub fn new(
        initial_files: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let settings = load_settings();
        let system_dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let theme = resolve_theme(&settings.appearance, system_dark);
        let lang = ResolvedLang::resolve(&settings.general.language);
        apply_native_menus(cx, lang, theme.id, settings.appearance.auto_fit_width);

        let file_filter = cx.new(|cx| TextField::new(tr(lang, "sidebar.filterFiles"), cx));
        let search_input = cx.new(|cx| TextField::new(tr(lang, "sidebar.searchPlaceholder"), cx));
        let outline_filter = cx.new(|cx| TextField::new(tr(lang, "detail.filterHeadings"), cx));
        let find_input = cx.new(|cx| TextField::new(tr(lang, "find.placeholder"), cx));
        let replace_input = cx.new(|cx| TextField::new(tr(lang, "find.replacePlaceholder"), cx));
        let palette_input = cx.new(|cx| TextField::new(tr(lang, "palette.cmdPlaceholder"), cx));
        let assets_folder_input = cx.new(|cx| {
            let mut f = TextField::new("./assets", cx);
            f.set_text(settings.files.image_assets_folder.clone(), cx);
            f
        });

        // Subscribe to all TextField changes
        cx.subscribe(&file_filter, |_, _, ev: &TextFieldEvent, cx| {
            if matches!(ev, TextFieldEvent::Changed(_)) {
                cx.notify();
            }
        })
        .detach();

        cx.subscribe(&search_input, |this, _, ev: &TextFieldEvent, cx| {
            if matches!(ev, TextFieldEvent::Changed(_) | TextFieldEvent::Submitted(_)) {
                this.run_workspace_search(cx);
            }
        })
        .detach();

        cx.subscribe(&outline_filter, |_, _, ev: &TextFieldEvent, cx| {
            if matches!(ev, TextFieldEvent::Changed(_)) {
                cx.notify();
            }
        })
        .detach();

        cx.subscribe_in(&find_input, window, |this, _, ev: &TextFieldEvent, window, cx| match ev {
            TextFieldEvent::Changed(_) => this.sync_find_query(cx),
            TextFieldEvent::Submitted(_) => {
                this.with_active_editor(cx, |ed, cx| ed.find_next(false, cx));
            }
            TextFieldEvent::Escaped => {
                this.find_open = false;
                this.focus_active_editor(window, cx);
                cx.notify();
            }
            TextFieldEvent::ArrowUp => {
                this.with_active_editor(cx, |ed, cx| ed.find_next(true, cx));
            }
            TextFieldEvent::ArrowDown => {
                this.with_active_editor(cx, |ed, cx| ed.find_next(false, cx));
            }
        })
        .detach();

        cx.subscribe_in(
            &replace_input,
            window,
            |this, _, ev: &TextFieldEvent, window, cx| match ev {
                TextFieldEvent::Submitted(rep) => {
                    let rep = rep.clone();
                    this.with_active_editor(cx, |ed, cx| ed.replace_current(&rep, cx));
                }
                TextFieldEvent::Escaped => {
                    this.find_open = false;
                    this.focus_active_editor(window, cx);
                    cx.notify();
                }
                _ => {}
            },
        )
        .detach();

        cx.subscribe_in(
            &palette_input,
            window,
            |this, _, ev: &TextFieldEvent, window, cx| match ev {
                TextFieldEvent::Changed(_) => {
                    this.palette_selected = 0;
                    cx.notify();
                }
                TextFieldEvent::Submitted(_) => {
                    this.submit_palette_selection(window, cx);
                }
                TextFieldEvent::Escaped => {
                    this.palette_mode = None;
                    this.focus_active_editor(window, cx);
                    cx.notify();
                }
                TextFieldEvent::ArrowUp => {
                    let count = this.palette_item_count(cx);
                    if count > 0 {
                        this.palette_selected = if this.palette_selected == 0 {
                            count - 1
                        } else {
                            this.palette_selected - 1
                        };
                        cx.notify();
                    }
                }
                TextFieldEvent::ArrowDown => {
                    let count = this.palette_item_count(cx);
                    if count > 0 {
                        this.palette_selected = (this.palette_selected + 1) % count;
                        cx.notify();
                    }
                }
            },
        )
        .detach();

        cx.subscribe(&assets_folder_input, |this, _, ev: &TextFieldEvent, cx| {
            if let TextFieldEvent::Changed(val) = ev {
                this.settings.files.image_assets_folder = val.clone();
                this.persist_and_sync_settings(cx);
            }
        })
        .detach();

        // Watch OS light/dark appearance changes dynamically
        cx.observe_window_appearance(window, |this, window, cx| {
            let is_dark = matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            );
            if this.system_dark != is_dark {
                this.system_dark = is_dark;
                this.refresh_theme(cx);
            }
        })
        .detach();

        let split_editor = cx.new(|cx| {
            let mut ed = MarkdownEditor::new(String::new(), None, theme, settings.clone(), cx);
            ed.source_mode = true;
            ed.read_only = true;
            ed
        });

        let (watch_tx, watch_rx) = async_channel::bounded::<Vec<String>>(8);

        let mut wb = Self {
            focus_handle: cx.focus_handle(),
            settings: settings.clone(),
            system_dark,
            theme,
            lang,
            tabs: Vec::new(),
            active_tab: 0,
            next_tab_id: 1,
            split_open: false,
            split_editor,
            zen_mode: false,
            workspace_root: None,
            file_tree: Vec::new(),
            expanded_dirs: HashSet::new(),
            quick_open_files: Vec::new(),
            watcher: WorkspaceWatcher::new(),
            watch_tx,
            sidebar_tab: SidebarTab::Files,
            file_filter,
            search_input,
            search_case: false,
            search_whole: false,
            search_regex: false,
            search_results: Vec::new(),
            detail_tab: DetailTab::Outline,
            outline_filter,
            find_open: false,
            replace_open: false,
            find_input,
            replace_input,
            find_case: false,
            find_regex: false,
            settings_modal: None,
            confirm_reset_settings: false,
            copied_config_path: false,
            assets_folder_input,
            export_modal: false,
            palette_mode: None,
            palette_input,
            palette_selected: 0,
            slash_menu: None,
            context_menu: None,
            wordcount_popover: false,
            toast: None,
            toast_seq: 0,
            theme_cache_dirty: false,
            scroll_handles: PanelScrollHandles::default(),
        };

        wb.apply_colors_to_fields(cx);

        // Restore last workspace folder if it still exists
        if let Some(last) = settings.files.last_folder.clone() {
            let p = PathBuf::from(&last);
            if p.is_dir() {
                wb.open_workspace_folder(p, cx);
            }
        }

        // Open CLI / Finder files, or open Welcome showcase doc
        let mut opened_any = false;
        for file_path in initial_files {
            if file_path.is_dir() {
                wb.open_workspace_folder(file_path, cx);
            } else if file_path.is_file() {
                wb.open_file_path(&file_path.to_string_lossy(), window, cx);
                opened_any = true;
            }
        }
        if !opened_any {
            wb.open_virtual_tab("Welcome.md", WELCOME_DOC_CONTENT, window, cx);
        }

        // Listen for workspace directory watcher events
        cx.spawn(async move |weak, cx| {
            while watch_rx.recv().await.is_ok() {
                let _ = cx.update(|cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.refresh_file_tree(cx);
                    });
                });
            }
        })
        .detach();

        wb
    }

    fn apply_colors_to_fields(&self, cx: &mut Context<Self>) {
        let p = self.theme.palette;
        let fields = [
            &self.file_filter,
            &self.search_input,
            &self.outline_filter,
            &self.find_input,
            &self.replace_input,
            &self.palette_input,
            &self.assets_folder_input,
        ];
        for f in fields {
            f.update(cx, |tf, _| {
                tf.apply_colors(
                    p.text,
                    p.muted,
                    p.caret,
                    p.selection_bg,
                    p.bg,
                    p.border,
                    p.accent,
                );
            });
        }
    }

    fn update_field_placeholders(&self, cx: &mut Context<Self>) {
        let lang = self.lang;
        self.file_filter
            .update(cx, |f, cx| f.set_placeholder(tr(lang, "sidebar.filterFiles"), cx));
        self.search_input
            .update(cx, |f, cx| f.set_placeholder(tr(lang, "sidebar.searchPlaceholder"), cx));
        self.outline_filter
            .update(cx, |f, cx| f.set_placeholder(tr(lang, "detail.filterHeadings"), cx));
        self.find_input
            .update(cx, |f, cx| f.set_placeholder(tr(lang, "find.placeholder"), cx));
        self.replace_input
            .update(cx, |f, cx| f.set_placeholder(tr(lang, "find.replacePlaceholder"), cx));
    }

    fn create_tab_entity(
        &mut self,
        title: String,
        path: Option<String>,
        content: String,
        line_ending: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> usize {
        let tab_id = self.next_tab_id;
        self.next_tab_id += 1;

        let stats = compute_stats(&content);
        let outline = extract_outline(&content);
        let links = extract_links(&content);
        let doc_key = path.clone().unwrap_or_else(|| title.clone());
        let snapshots = list_snapshots(&doc_key).unwrap_or_default();

        let theme = self.theme;
        let settings = self.settings.clone();
        let path_clone = path.clone();
        let editor = cx.new(|cx| MarkdownEditor::new(content, path_clone, theme, settings, cx));

        cx.subscribe_in(&editor, window, move |this, ed_entity, ev: &EditorEvent, _window, cx| {
            match ev {
                EditorEvent::ContentChanged => {
                    this.slash_menu = None;
                    let text = ed_entity.read(cx).content().to_string();
                    if let Some(tab) = this.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.dirty = true;
                        tab.stats = compute_stats(&text);
                        tab.outline = extract_outline(&text);
                        tab.links = extract_links(&text);
                        if this.settings.files.auto_save
                            && let Some(file_path) = tab.path.clone()
                            && write_text_file_atomic(
                                &file_path,
                                &text,
                                &tab.line_ending,
                                this.settings.editor.insert_final_newline,
                            )
                            .is_ok()
                        {
                            tab.dirty = false;
                        }
                    }
                    if this.split_open {
                        this.sync_split_editor(cx);
                    }
                    cx.notify();
                }
                EditorEvent::SelectionChanged { .. } => {
                    this.slash_menu = None;
                    cx.notify();
                }
                EditorEvent::SlashTrigger(pt) => {
                    this.slash_menu = Some(*pt);
                    cx.notify();
                }
                EditorEvent::OpenLink(url) => {
                    if url.starts_with("http://") || url.starts_with("https://") {
                        cx.open_url(url);
                    }
                }
                EditorEvent::CopyToast => {
                    this.show_toast("Copied code", cx);
                }
            }
        })
        .detach();

        self.tabs.push(DocumentTab {
            id: tab_id,
            title,
            path,
            dirty: false,
            line_ending,
            editor: editor.clone(),
            stats,
            outline,
            links,
            marks: Vec::new(),
            snapshots,
        });

        self.active_tab = self.tabs.len() - 1;
        window.focus(&editor.read(cx).focus_handle(cx), cx);
        if self.split_open {
            self.sync_split_editor(cx);
        }
        cx.notify();
        tab_id
    }

    pub fn open_virtual_tab(
        &mut self,
        title: &str,
        content: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.create_tab_entity(
            title.to_string(),
            None,
            content.to_string(),
            self.settings.editor.line_ending.clone(),
            window,
            cx,
        );
    }

    pub fn new_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.create_tab_entity(
            "Untitled.md".to_string(),
            None,
            String::new(),
            self.settings.editor.line_ending.clone(),
            window,
            cx,
        );
    }

    /// Opens files or folders delivered by the OS (Finder double-click, Open With, Dock drop).
    /// Dismisses blocking modals so the opened document is immediately visible.
    pub fn open_external_paths(
        &mut self,
        paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings_modal = None;
        self.confirm_reset_settings = false;
        self.export_modal = false;
        self.palette_mode = None;
        self.slash_menu = None;
        self.context_menu = None;

        for p in paths {
            if p.is_dir() {
                self.open_workspace_folder(p, cx);
            } else if p.is_file() {
                let path_str = p.to_string_lossy().to_string();
                self.open_file_path(&path_str, window, cx);
            }
        }
        cx.notify();
    }

    pub fn open_file_path(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(idx) = self.tabs.iter().position(|t| t.path.as_deref() == Some(path)) {
            self.active_tab = idx;
            self.focus_active_editor(window, cx);
            if self.split_open {
                self.sync_split_editor(cx);
            }
            cx.notify();
            return;
        }
        match read_text_file(path) {
            Ok(res) => {
                // Replace unmodified single empty Untitled or default Welcome virtual tab
                let replace_placeholder = self.tabs.len() == 1
                    && self.tabs[0].path.is_none()
                    && !self.tabs[0].dirty
                    && (self.tabs[0].title == "Welcome.md"
                        || self.tabs[0].editor.read(cx).content().is_empty());
                if replace_placeholder {
                    self.tabs.clear();
                }

                // Track recent files
                self.settings.files.recent_files.retain(|f| f != &res.path);
                self.settings.files.recent_files.insert(0, res.path.clone());
                self.settings.files.recent_files.truncate(16);
                let _ = save_settings(&self.settings);

                self.create_tab_entity(
                    res.name,
                    Some(res.path),
                    res.content,
                    res.line_ending,
                    window,
                    cx,
                );
            }
            Err(err) => {
                self.show_toast(&err, cx);
            }
        }
    }

    pub fn open_file_and_jump(
        &mut self,
        path: &str,
        offset: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_file_path(path, window, cx);
        self.jump_active_editor(offset, window, cx);
    }

    pub fn open_workspace_folder(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let root_str = root.to_string_lossy().to_string();
        self.workspace_root = Some(root.clone());
        self.settings.files.last_folder = Some(root_str.clone());
        self.settings.files.recent_folders.retain(|f| f != &root_str);
        self.settings.files.recent_folders.insert(0, root_str);
        self.settings.files.recent_folders.truncate(10);
        let _ = save_settings(&self.settings);

        let _ = self.watcher.watch(&root, self.watch_tx.clone());
        self.refresh_file_tree(cx);
    }

    pub fn refresh_file_tree(&mut self, cx: &mut Context<Self>) {
        if let Some(root) = &self.workspace_root {
            if let Ok(nodes) = build_file_tree(
                root,
                self.settings.files.show_hidden_files,
                &self.settings.files.tree_sort_by,
                &self.settings.files.tree_sort_direction,
                6,
            ) {
                self.file_tree = nodes;
            }
            if let Ok(files) = list_workspace_files(root, self.settings.files.show_hidden_files) {
                self.quick_open_files = files;
            }
        }
        cx.notify();
    }

    pub fn toggle_tree_sort(&mut self, cx: &mut Context<Self>) {
        if self.settings.files.tree_sort_by == "name" {
            self.settings.files.tree_sort_by = "modified".to_string();
            self.settings.files.tree_sort_direction = "desc".to_string();
        } else {
            self.settings.files.tree_sort_by = "name".to_string();
            self.settings.files.tree_sort_direction = "asc".to_string();
        }
        let _ = save_settings(&self.settings);
        self.refresh_file_tree(cx);
    }

    pub fn create_new_file_in_workspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = self.workspace_root.clone() else {
            self.new_document(window, cx);
            return;
        };
        self.create_new_file_in_dir(&root.to_string_lossy(), window, cx);
    }

    pub fn create_new_file_in_dir(&mut self, dir: &str, window: &mut Window, cx: &mut Context<Self>) {
        let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
        let name = format!("note-{}.md", ts);
        if let Ok(created) = create_file(dir, &name, "# Untitled\n\n") {
            self.refresh_file_tree(cx);
            self.open_file_path(&created, window, cx);
        }
    }

    pub fn create_new_folder_in_workspace(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.workspace_root.clone() else {
            return;
        };
        let ts = chrono::Local::now().format("%H%M%S");
        let name = format!("folder-{}", ts);
        if create_directory(&root.to_string_lossy(), &name).is_ok() {
            self.refresh_file_tree(cx);
        }
    }

    pub fn duplicate_tree_file(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Ok(new_path) = duplicate_file(path) {
            self.refresh_file_tree(cx);
            self.open_file_path(&new_path, window, cx);
        }
    }

    pub fn trash_tree_path(&mut self, path: &str, cx: &mut Context<Self>) {
        if delete_to_trash(path).is_ok() {
            self.refresh_file_tree(cx);
            self.show_toast(tr(self.lang, "toast.trashed"), cx);
        }
    }

    pub fn run_workspace_search(&mut self, cx: &mut Context<Self>) {
        let query = self.search_input.read(cx).text().to_string();
        if let Some(root) = &self.workspace_root {
            match search_workspace(
                root,
                &query,
                self.search_case,
                self.search_regex,
                self.search_whole,
                self.settings.files.show_hidden_files,
                150,
            ) {
                Ok(res) => self.search_results = res,
                Err(_) => self.search_results.clear(),
            }
        } else {
            self.search_results.clear();
        }
        cx.notify();
    }

    pub fn save_active_document(&mut self, save_as: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.get(self.active_tab) else {
            return;
        };
        let content = tab.editor.read(cx).content().to_string();
        let existing_path = tab.path.clone();
        let line_ending = tab.line_ending.clone();
        let title = tab.title.clone();

        if !save_as && let Some(path) = existing_path {
            match write_text_file_atomic(
                &path,
                &content,
                &line_ending,
                self.settings.editor.insert_final_newline,
            ) {
                Ok(_) => {
                    let _ = save_snapshot(&path, &content);
                    if let Some(t) = self.tabs.get_mut(self.active_tab) {
                        t.dirty = false;
                        t.snapshots = list_snapshots(&path).unwrap_or_default();
                    }
                    self.show_toast(tr(self.lang, "toast.saved"), cx);
                    cx.notify();
                }
                Err(e) => self.show_toast(&e, cx),
            }
            return;
        }

        let dir = self
            .workspace_root
            .clone()
            .or_else(dirs::document_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let rx = cx.prompt_for_new_path(&dir, Some(&title));
        let tab_idx = self.active_tab;
        cx.spawn_in(window, async move |weak, cx| {
            if let Ok(Ok(Some(dest))) = rx.await {
                let _ = cx.update(|_, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        let dest_str = dest.to_string_lossy().to_string();
                        if let Some(tab) = this.tabs.get_mut(tab_idx) {
                            let content = tab.editor.read(cx).content().to_string();
                            if write_text_file_atomic(
                                &dest_str,
                                &content,
                                &tab.line_ending,
                                this.settings.editor.insert_final_newline,
                            )
                            .is_ok()
                            {
                                let _ = save_snapshot(&dest_str, &content);
                                tab.path = Some(dest_str.clone());
                                tab.title = dest
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| "Untitled.md".to_string());
                                tab.dirty = false;
                                tab.snapshots = list_snapshots(&dest_str).unwrap_or_default();
                                tab.editor.update(cx, |ed, _| ed.doc_path = Some(dest_str));
                                this.show_toast(tr(this.lang, "toast.saved"), cx);
                                this.refresh_file_tree(cx);
                                cx.notify();
                            }
                        }
                    });
                });
            }
        })
        .detach();
    }

    pub fn prompt_open_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(tr(self.lang, "menu.openFile").into()),
        });
        cx.spawn_in(window, async move |weak, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                let _ = cx.update(|window, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        for p in paths {
                            this.open_file_path(&p.to_string_lossy(), window, cx);
                        }
                    });
                });
            }
        })
        .detach();
    }

    pub fn prompt_open_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(tr(self.lang, "sidebar.openFolder").into()),
        });
        cx.spawn_in(window, async move |weak, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                let _ = cx.update(|_, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        if let Some(dir) = paths.into_iter().next() {
                            this.open_workspace_folder(dir, cx);
                        }
                    });
                });
            }
        })
        .detach();
    }

    pub fn prompt_export_html(&mut self, styled: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.get(self.active_tab) else {
            return;
        };
        let title = tab.title.trim_end_matches(".md").to_string();
        let suggested = format!("{}.html", title);
        let markdown = tab.editor.read(cx).content().to_string();
        let css = if styled {
            let export_width = (!self.settings.appearance.auto_fit_width)
                .then_some(self.settings.appearance.content_width);
            Some(build_theme_export_css(
                &self.theme,
                self.settings.appearance.font_size,
                self.settings.appearance.line_height,
                export_width,
            ))
        } else {
            None
        };
        let dir = self
            .workspace_root
            .clone()
            .or_else(dirs::desktop_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        cx.spawn_in(window, async move |weak, cx| {
            if let Ok(Ok(Some(dest))) = rx.await {
                let res = export_html_file(&dest, &title, &markdown, css.as_deref());
                let _ = cx.update(|_, cx| {
                    let _ = weak.update(cx, |this, cx| match res {
                        Ok(_) => this.show_toast(tr(this.lang, "toast.exported"), cx),
                        Err(e) => this.show_toast(&e, cx),
                    });
                });
            }
        })
        .detach();
    }

    pub fn open_print_preview_in_browser(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.get(self.active_tab) else {
            return;
        };
        let title = tab.title.trim_end_matches(".md").to_string();
        let markdown = tab.editor.read(cx).content().to_string();
        let export_width = (!self.settings.appearance.auto_fit_width)
            .then_some(self.settings.appearance.content_width);
        let css = build_theme_export_css(
            &self.theme,
            self.settings.appearance.font_size,
            self.settings.appearance.line_height,
            export_width,
        );
        let preview_path = std::env::temp_dir().join("jotmd-print-preview.html");
        if export_html_file(&preview_path, &title, &markdown, Some(&css)).is_ok() {
            cx.open_with_system(&preview_path);
        }
    }

    pub fn copy_active_html(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            let md = tab.editor.read(cx).content().to_string();
            let html = render_markdown_to_html_fragment(&md);
            cx.write_to_clipboard(ClipboardItem::new_string(html));
            self.show_toast(tr(self.lang, "toast.copiedHtml"), cx);
        }
    }

    // --- Tab & Editor Helpers ---

    pub fn switch_to_tab_id(&mut self, tab_id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(idx) = self.tabs.iter().position(|t| t.id == tab_id) {
            self.active_tab = idx;
            self.focus_active_editor(window, cx);
            if self.split_open {
                self.sync_split_editor(cx);
            }
            cx.notify();
        }
    }

    pub fn close_tab_by_id(&mut self, tab_id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(idx) = self.tabs.iter().position(|t| t.id == tab_id) {
            self.tabs.remove(idx);
            if self.tabs.is_empty() {
                self.new_document(window, cx);
            } else {
                self.active_tab = self.active_tab.min(self.tabs.len() - 1);
                self.focus_active_editor(window, cx);
            }
            if self.split_open {
                self.sync_split_editor(cx);
            }
            cx.notify();
        }
    }

    pub fn focus_active_editor(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            window.focus(&tab.editor.read(cx).focus_handle(cx), cx);
        }
    }

    pub fn with_active_editor(
        &self,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut MarkdownEditor, &mut Context<MarkdownEditor>),
    ) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            tab.editor.update(cx, f);
        }
    }

    pub fn jump_active_editor(&self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            tab.editor.update(cx, |ed, cx| ed.jump_to_offset(offset, cx));
            window.focus(&tab.editor.read(cx).focus_handle(cx), cx);
        }
    }

    pub fn jump_active_editor_line(&self, line: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            tab.editor.update(cx, |ed, cx| ed.jump_to_line(line, cx));
            window.focus(&tab.editor.read(cx).focus_handle(cx), cx);
        }
    }

    pub fn active_source_mode(&self, cx: &App) -> bool {
        self.tabs
            .get(self.active_tab)
            .map(|t| t.editor.read(cx).source_mode)
            .unwrap_or(false)
    }

    pub fn active_focus_mode(&self, cx: &App) -> bool {
        self.tabs
            .get(self.active_tab)
            .map(|t| t.editor.read(cx).focus_mode)
            .unwrap_or(false)
    }

    pub fn active_typewriter_mode(&self, cx: &App) -> bool {
        self.tabs
            .get(self.active_tab)
            .map(|t| t.editor.read(cx).typewriter_mode)
            .unwrap_or(false)
    }

    pub fn active_read_only(&self, cx: &App) -> bool {
        self.tabs
            .get(self.active_tab)
            .map(|t| t.editor.read(cx).read_only)
            .unwrap_or(false)
    }

    pub fn toggle_source_mode(&mut self, cx: &mut Context<Self>) {
        self.with_active_editor(cx, |ed, cx| {
            ed.source_mode = !ed.source_mode;
            cx.notify();
        });
        cx.notify();
    }

    pub fn toggle_focus_mode(&mut self, cx: &mut Context<Self>) {
        self.with_active_editor(cx, |ed, cx| {
            ed.focus_mode = !ed.focus_mode;
            cx.notify();
        });
        cx.notify();
    }

    pub fn toggle_typewriter_mode(&mut self, cx: &mut Context<Self>) {
        self.with_active_editor(cx, |ed, cx| {
            ed.typewriter_mode = !ed.typewriter_mode;
            cx.notify();
        });
        cx.notify();
    }

    pub fn toggle_read_only(&mut self, cx: &mut Context<Self>) {
        self.with_active_editor(cx, |ed, cx| {
            ed.read_only = !ed.read_only;
            cx.notify();
        });
        cx.notify();
    }

    pub fn toggle_zen_mode(&mut self, cx: &mut Context<Self>) {
        self.zen_mode = !self.zen_mode;
        cx.notify();
    }

    pub fn toggle_split_view(&mut self, cx: &mut Context<Self>) {
        self.split_open = !self.split_open;
        if self.split_open {
            self.sync_split_editor(cx);
        } else {
            // Release duplicate buffer memory when closing Split View
            self.split_editor.update(cx, |ed, cx| {
                ed.set_content_external(String::new(), None, cx);
            });
        }
        cx.notify();
    }

    fn sync_split_editor(&self, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            let content = tab.editor.read(cx).content().to_string();
            let path = tab.path.clone();
            let active_is_source = tab.editor.read(cx).source_mode;
            self.split_editor.update(cx, |ed, cx| {
                ed.source_mode = !active_is_source;
                ed.set_content_external(content, path, cx);
            });
        }
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.settings.view.sidebar_open = !self.settings.view.sidebar_open;
        let _ = save_settings(&self.settings);
        cx.notify();
    }

    pub fn toggle_detail_panel(&mut self, cx: &mut Context<Self>) {
        self.settings.view.detail_open = !self.settings.view.detail_open;
        let _ = save_settings(&self.settings);
        cx.notify();
    }

    pub fn toggle_toolbar(&mut self, cx: &mut Context<Self>) {
        self.settings.appearance.show_toolbar = !self.settings.appearance.show_toolbar;
        let _ = save_settings(&self.settings);
        cx.notify();
    }

    pub fn toggle_auto_fit_width(&mut self, cx: &mut Context<Self>) {
        self.settings.appearance.auto_fit_width = !self.settings.appearance.auto_fit_width;
        self.persist_and_sync_settings(cx);
        let label = if self.settings.appearance.auto_fit_width {
            tr(self.lang, "settings.contentWidth.auto")
        } else {
            tr(self.lang, "settings.contentWidth.fixed")
        };
        self.show_toast(label, cx);
    }

    pub fn toggle_active_line_ending(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            tab.line_ending = if tab.line_ending == "lf" {
                "crlf".to_string()
            } else {
                "lf".to_string()
            };
            tab.dirty = true;
            cx.notify();
        }
    }

    pub fn bookmark_current_line(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            let (line, _) = tab.editor.read(cx).cursor_line_col();
            let label = tab
                .editor
                .read(cx)
                .content()
                .split('\n')
                .nth(line.saturating_sub(1))
                .unwrap_or("")
                .trim()
                .chars()
                .take(60)
                .collect::<String>();
            let label = if label.is_empty() {
                format!("Line {}", line)
            } else {
                label
            };
            if !tab.marks.iter().any(|m| m.line == line) {
                tab.marks.push(Bookmark { line, label });
            }
            self.show_toast(tr(self.lang, "toast.bookmarked"), cx);
            cx.notify();
        }
    }

    pub fn reload_active_snapshots(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            let key = tab.path.clone().unwrap_or_else(|| tab.title.clone());
            tab.snapshots = list_snapshots(&key).unwrap_or_default();
            cx.notify();
        }
    }

    pub fn save_manual_snapshot(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab) {
            let key = tab.path.clone().unwrap_or_else(|| tab.title.clone());
            let content = tab.editor.read(cx).content().to_string();
            let _ = save_snapshot(&key, &content);
            tab.snapshots = list_snapshots(&key).unwrap_or_default();
            self.show_toast(tr(self.lang, "toast.snapshotSaved"), cx);
            cx.notify();
        }
    }

    pub fn restore_snapshot_id(&mut self, snapshot_id: &str, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.get(self.active_tab) {
            let key = tab.path.clone().unwrap_or_else(|| tab.title.clone());
            if let Ok(content) = read_snapshot(&key, snapshot_id) {
                tab.editor.update(cx, |ed, cx| ed.restore_snapshot(content, cx));
                self.show_toast(tr(self.lang, "toast.snapshotRestored"), cx);
            }
        }
    }

    // --- Settings, Theme & Language ---

    pub fn persist_and_sync_settings(&mut self, cx: &mut Context<Self>) {
        let _ = save_settings(&self.settings);
        self.refresh_theme(cx);
    }

    pub fn set_language(&mut self, lang_setting: &str, cx: &mut Context<Self>) {
        self.settings.general.language = lang_setting.to_string();
        self.lang = ResolvedLang::resolve(&self.settings.general.language);
        let _ = save_settings(&self.settings);
        apply_native_menus(
            cx,
            self.lang,
            self.theme.id,
            self.settings.appearance.auto_fit_width,
        );
        self.update_field_placeholders(cx);
        self.show_toast(self.lang.display_name(), cx);
        cx.notify();
    }

    pub fn set_appearance_mode(&mut self, mode: &str, cx: &mut Context<Self>) {
        self.settings.appearance.mode = mode.to_string();
        self.persist_and_sync_settings(cx);
    }

    pub fn set_theme_id(&mut self, id: &str, cx: &mut Context<Self>) {
        self.settings.appearance.theme = id.to_string();
        self.settings.appearance.dark_theme = id.to_string();
        self.persist_and_sync_settings(cx);
        self.show_toast(self.theme.name, cx);
    }

    pub fn toggle_dark_light(&mut self, cx: &mut Context<Self>) {
        let want_dark = !self.theme.is_dark;
        let next = if want_dark { "dark" } else { "light" };
        let current_scheme = crate::themes::builtin_themes()
            .into_iter()
            .find(|t| t.id == self.settings.appearance.theme)
            .map(|t| t.scheme)
            .unwrap_or(crate::themes::ThemeScheme::Auto);
        if (!want_dark && current_scheme == crate::themes::ThemeScheme::DarkOnly)
            || (want_dark && current_scheme == crate::themes::ThemeScheme::LightOnly)
        {
            self.settings.appearance.theme = "github".to_string();
            self.settings.appearance.dark_theme = "github".to_string();
        }
        self.set_appearance_mode(next, cx);
    }

    pub fn zoom_level(&self) -> f32 {
        self.settings.view.zoom_level.clamp(0.7, 1.5)
    }

    pub fn set_zoom_level(&mut self, zoom: f32, cx: &mut Context<Self>) {
        let snapped = (zoom.clamp(0.7, 1.5) * 100.0).round() / 100.0;
        if (self.settings.view.zoom_level - snapped).abs() < 0.001 {
            return;
        }
        self.settings.view.zoom_level = snapped;
        self.persist_and_sync_settings(cx);
        let pct = format!("{}%", (snapped * 100.0).round() as u32);
        self.show_toast(&pct, cx);
    }

    pub fn zoom_in(&mut self, cx: &mut Context<Self>) {
        self.set_zoom_level(self.zoom_level() + 0.1, cx);
    }

    pub fn zoom_out(&mut self, cx: &mut Context<Self>) {
        self.set_zoom_level(self.zoom_level() - 0.1, cx);
    }

    pub fn zoom_reset(&mut self, cx: &mut Context<Self>) {
        self.set_zoom_level(1.0, cx);
    }

    pub fn reset_to_defaults(&mut self, cx: &mut Context<Self>) {
        let recent_files = self.settings.files.recent_files.clone();
        let recent_folders = self.settings.files.recent_folders.clone();
        let last_folder = self.settings.files.last_folder.clone();

        let mut defaults = AppSettings::default();
        defaults.files.recent_files = recent_files;
        defaults.files.recent_folders = recent_folders;
        defaults.files.last_folder = last_folder;

        self.settings = defaults;
        self.lang = ResolvedLang::resolve(&self.settings.general.language);
        self.confirm_reset_settings = false;
        self.theme_cache_dirty = true;

        let default_assets = self.settings.files.image_assets_folder.clone();
        self.assets_folder_input.update(cx, |tf, cx| {
            tf.set_text(default_assets, cx);
        });
        self.update_field_placeholders(cx);
        self.persist_and_sync_settings(cx);
        self.refresh_file_tree(cx);
        self.show_toast(tr(self.lang, "toast.resetDefaults"), cx);
    }

    fn refresh_theme(&mut self, cx: &mut Context<Self>) {
        let next = resolve_theme(&self.settings.appearance, self.system_dark);
        if next.id != self.theme.id || next.is_dark != self.theme.is_dark {
            self.theme_cache_dirty = true;
        }
        self.theme = next;
        apply_native_menus(
            cx,
            self.lang,
            self.theme.id,
            self.settings.appearance.auto_fit_width,
        );
        self.apply_colors_to_fields(cx);
        for tab in &self.tabs {
            tab.editor
                .update(cx, |ed, cx| ed.apply_theme_and_settings(self.theme, self.settings.clone(), cx));
        }
        self.split_editor
            .update(cx, |ed, cx| ed.apply_theme_and_settings(self.theme, self.settings.clone(), cx));
        cx.notify();
    }

    // --- Find, Palette & Slash Menu ---

    pub fn open_find_bar(&mut self, with_replace: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.find_open = true;
        self.replace_open = with_replace;
        window.focus(&self.find_input.read(cx).focus_handle(cx), cx);
        cx.notify();
    }

    pub fn sync_find_query(&mut self, cx: &mut Context<Self>) {
        let query = self.find_input.read(cx).text().to_string();
        let case = self.find_case;
        let regex = self.find_regex;
        self.with_active_editor(cx, |ed, cx| ed.update_find(query, case, regex, cx));
        cx.notify();
    }

    pub fn open_palette(&mut self, mode: PaletteMode, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_mode = Some(mode);
        self.palette_selected = 0;
        let placeholder = match mode {
            PaletteMode::Commands => tr(self.lang, "palette.cmdPlaceholder"),
            PaletteMode::QuickOpen => tr(self.lang, "palette.filePlaceholder"),
        };
        self.palette_input.update(cx, |f, cx| {
            f.set_placeholder(placeholder, cx);
            f.set_text("", cx);
        });
        window.focus(&self.palette_input.read(cx).focus_handle(cx), cx);
        cx.notify();
    }

    pub fn filtered_commands(&self, query: &str) -> Vec<PaletteCommand> {
        let lang = self.lang;
        let all = vec![
            PaletteCommand { id: "new", category: "File", label: tr(lang, "menu.new").into(), shortcut: "⌘N" },
            PaletteCommand { id: "open", category: "File", label: tr(lang, "menu.openFile").into(), shortcut: "⌘O" },
            PaletteCommand { id: "folder", category: "File", label: tr(lang, "menu.openFolder").into(), shortcut: "" },
            PaletteCommand { id: "save", category: "File", label: tr(lang, "menu.save").into(), shortcut: "⌘S" },
            PaletteCommand { id: "export", category: "Export", label: tr(lang, "menu.export").into(), shortcut: "" },
            PaletteCommand { id: "source", category: "View", label: tr(lang, "menu.sourceMode").into(), shortcut: "⌘/" },
            PaletteCommand { id: "focus", category: "View", label: tr(lang, "menu.focusMode").into(), shortcut: "F8" },
            PaletteCommand { id: "typewriter", category: "View", label: tr(lang, "menu.typewriterMode").into(), shortcut: "F9" },
            PaletteCommand { id: "zen", category: "View", label: tr(lang, "menu.zenMode").into(), shortcut: "⌘⇧⏎" },
            PaletteCommand { id: "split", category: "View", label: tr(lang, "menu.splitView").into(), shortcut: "⌘⌥\\" },
            PaletteCommand { id: "sidebar", category: "View", label: tr(lang, "menu.sidebar").into(), shortcut: "⌘⇧L" },
            PaletteCommand { id: "detail", category: "View", label: tr(lang, "menu.detail").into(), shortcut: "⌘⇧1" },
            PaletteCommand { id: "toolbar", category: "View", label: tr(lang, "menu.toolbar").into(), shortcut: "" },
            PaletteCommand { id: "autofit", category: "View", label: tr(lang, "menu.autoFitWidth").into(), shortcut: "" },
            PaletteCommand { id: "zoom:in", category: "View", label: tr(lang, "menu.zoomIn").into(), shortcut: "⌘=" },
            PaletteCommand { id: "zoom:out", category: "View", label: tr(lang, "menu.zoomOut").into(), shortcut: "⌘-" },
            PaletteCommand { id: "zoom:reset", category: "View", label: tr(lang, "menu.zoomReset").into(), shortcut: "⌘⇧0" },
            PaletteCommand { id: "cjk", category: "Edit", label: tr(lang, "menu.cjkSpacing").into(), shortcut: "" },
            PaletteCommand { id: "table", category: "Insert", label: tr(lang, "menu.table").into(), shortcut: "⌘⌥T" },
            PaletteCommand { id: "fence", category: "Insert", label: tr(lang, "menu.codeFence").into(), shortcut: "⌘⌥C" },
            PaletteCommand { id: "math", category: "Insert", label: tr(lang, "menu.mathBlock").into(), shortcut: "⌘⌥B" },
            PaletteCommand { id: "mermaid", category: "Insert", label: tr(lang, "menu.mermaid").into(), shortcut: "" },
            PaletteCommand { id: "toc", category: "Insert", label: tr(lang, "menu.toc").into(), shortcut: "" },
            PaletteCommand { id: "theme:github", category: "Theme", label: "Theme: GitHub".into(), shortcut: "" },
            PaletteCommand { id: "theme:night", category: "Theme", label: "Theme: Night".into(), shortcut: "" },
            PaletteCommand { id: "theme:gothic", category: "Theme", label: "Theme: Gothic".into(), shortcut: "" },
            PaletteCommand { id: "theme:newsprint", category: "Theme", label: "Theme: Newsprint".into(), shortcut: "" },
            PaletteCommand { id: "theme:pixyll", category: "Theme", label: "Theme: Pixyll".into(), shortcut: "" },
            PaletteCommand { id: "theme:whitey", category: "Theme", label: "Theme: Whitey".into(), shortcut: "" },
            PaletteCommand { id: "theme:pastel", category: "Theme", label: "Theme: Pastel".into(), shortcut: "" },
            PaletteCommand { id: "lang:zh", category: "Settings", label: tr(lang, "menu.langZh").into(), shortcut: "" },
            PaletteCommand { id: "lang:en", category: "Settings", label: tr(lang, "menu.langEn").into(), shortcut: "" },
            PaletteCommand { id: "prefs", category: "Settings", label: tr(lang, "menu.preferences").into(), shortcut: "⌘," },
            PaletteCommand { id: "welcome", category: "Help", label: tr(lang, "menu.welcomeDoc").into(), shortcut: "" },
            PaletteCommand { id: "ref", category: "Help", label: tr(lang, "menu.refDoc").into(), shortcut: "" },
        ];
        if query.is_empty() {
            return all;
        }
        all.into_iter()
            .filter(|c| {
                c.label.to_lowercase().contains(query) || c.category.to_lowercase().contains(query)
            })
            .collect()
    }

    pub fn filtered_quick_open_files(&self, query: &str) -> Vec<QuickOpenFile> {
        let mut pool = self.quick_open_files.clone();
        if pool.is_empty() {
            for rf in &self.settings.files.recent_files {
                let name = Path::new(rf)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| rf.clone());
                pool.push(QuickOpenFile {
                    path: rf.clone(),
                    relative_path: rf.clone(),
                    name,
                    modified: 0,
                });
            }
        }
        if query.is_empty() {
            return pool;
        }
        pool.into_iter()
            .filter(|f| {
                f.name.to_lowercase().contains(query)
                    || f.relative_path.to_lowercase().contains(query)
            })
            .collect()
    }

    fn palette_item_count(&self, cx: &Context<Self>) -> usize {
        let query = self.palette_input.read(cx).text().trim().to_lowercase();
        match self.palette_mode {
            Some(PaletteMode::Commands) => self.filtered_commands(&query).len(),
            Some(PaletteMode::QuickOpen) => self.filtered_quick_open_files(&query).len(),
            None => 0,
        }
    }

    fn submit_palette_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let query = self.palette_input.read(cx).text().trim().to_lowercase();
        match self.palette_mode {
            Some(PaletteMode::Commands) => {
                let cmds = self.filtered_commands(&query);
                if let Some(cmd) = cmds.get(self.palette_selected) {
                    let id = cmd.id;
                    self.palette_mode = None;
                    self.execute_command_id(id, window, cx);
                }
            }
            Some(PaletteMode::QuickOpen) => {
                let files = self.filtered_quick_open_files(&query);
                if let Some(file) = files.get(self.palette_selected) {
                    let path = file.path.clone();
                    self.palette_mode = None;
                    self.open_file_path(&path, window, cx);
                }
            }
            None => {}
        }
    }

    pub fn execute_command_id(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        match id {
            "new" => self.new_document(window, cx),
            "open" => self.prompt_open_file(window, cx),
            "folder" => self.prompt_open_folder(window, cx),
            "save" => self.save_active_document(false, window, cx),
            "export" => {
                self.export_modal = true;
                cx.notify();
            }
            "source" => self.toggle_source_mode(cx),
            "focus" => self.toggle_focus_mode(cx),
            "typewriter" => self.toggle_typewriter_mode(cx),
            "zen" => self.toggle_zen_mode(cx),
            "split" => self.toggle_split_view(cx),
            "sidebar" => self.toggle_sidebar(cx),
            "detail" => self.toggle_detail_panel(cx),
            "toolbar" => self.toggle_toolbar(cx),
            "autofit" => self.toggle_auto_fit_width(cx),
            "zoom:in" => self.zoom_in(cx),
            "zoom:out" => self.zoom_out(cx),
            "zoom:reset" => self.zoom_reset(cx),
            "cjk" => self.with_active_editor(cx, |ed, cx| ed.cmd_cjk_spacing(cx)),
            "table" => self.with_active_editor(cx, |ed, cx| ed.cmd_insert_table(cx)),
            "fence" => self.with_active_editor(cx, |ed, cx| ed.cmd_insert_code_fence(cx)),
            "math" => self.with_active_editor(cx, |ed, cx| ed.cmd_insert_math_block(cx)),
            "mermaid" => self.with_active_editor(cx, |ed, cx| ed.cmd_insert_mermaid(cx)),
            "toc" => self.with_active_editor(cx, |ed, cx| ed.cmd_insert_block("[TOC]", 5, cx)),
            "lang:zh" => self.set_language("zh-CN", cx),
            "lang:en" => self.set_language("en", cx),
            "prefs" => {
                self.settings_modal = Some(SettingsSection::General);
                cx.notify();
            }
            "welcome" => self.open_virtual_tab("Welcome.md", WELCOME_DOC_CONTENT, window, cx),
            "ref" => self.open_virtual_tab("Markdown-Reference.md", MARKDOWN_REFERENCE_DOC, window, cx),
            s if s.starts_with("theme:") => {
                self.set_theme_id(&s["theme:".len()..], cx);
            }
            _ => {}
        }
    }

    pub fn apply_slash_command(&mut self, action_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.slash_menu = None;
        // Remove the leading `/` character that triggered the slash menu
        self.with_active_editor(cx, |ed, cx| {
            let cursor = ed.cursor_offset();
            if cursor > 0 && ed.content().as_bytes().get(cursor - 1) == Some(&b'/') {
                let mut next = String::with_capacity(ed.content().len() - 1);
                next.push_str(&ed.content()[..cursor - 1]);
                next.push_str(&ed.content()[cursor..]);
                ed.restore_snapshot(next, cx);
                ed.jump_to_offset(cursor - 1, cx);
            }
            match action_id {
                "h1" => ed.cmd_heading(1, cx),
                "h2" => ed.cmd_heading(2, cx),
                "h3" => ed.cmd_heading(3, cx),
                "table" => ed.cmd_insert_table(cx),
                "fence" => ed.cmd_insert_code_fence(cx),
                "math" => ed.cmd_insert_math_block(cx),
                "mermaid" => ed.cmd_insert_mermaid(cx),
                "task" => ed.cmd_line_prefix("- [ ] ", cx),
                "quote" => ed.cmd_line_prefix("> ", cx),
                "note" => ed.cmd_insert_alert("NOTE", cx),
                "toc" => ed.cmd_insert_block("[TOC]", 5, cx),
                "hr" => ed.cmd_insert_block("---", 3, cx),
                "fm" => ed.cmd_insert_block("---\ntitle: Untitled\n---", 11, cx),
                _ => {}
            }
        });
        self.focus_active_editor(window, cx);
        cx.notify();
    }

    pub fn show_toast(&mut self, msg: &str, cx: &mut Context<Self>) {
        self.toast_seq += 1;
        let seq = self.toast_seq;
        self.toast = Some(msg.to_string());
        cx.notify();
        cx.spawn(async move |weak, cx| {
            cx.background_executor().timer(Duration::from_millis(2000)).await;
            let _ = cx.update(|cx| {
                let _ = weak.update(cx, |this, cx| {
                    if this.toast_seq == seq {
                        this.toast = None;
                        cx.notify();
                    }
                });
            });
        })
        .detach();
    }
}

impl Render for JotWorkbench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(px(16.0 * self.zoom_level()));
        if self.theme_cache_dirty {
            crate::renderers::clear_theme_caches(window);
            self.theme_cache_dirty = false;
        }
        let p = self.theme.palette;
        let lang = self.lang;
        let active_editor = self.tabs.get(self.active_tab).map(|t| t.editor.clone());

        let mut shell = div()
            .id("jotmd-shell")
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(p.bg)
            .text_color(p.text)
            .flex()
            .flex_col()
            .relative()
            .overflow_hidden()
            .on_action(cx.listener(|this, _: &FileNew, window, cx| this.new_document(window, cx)))
            .on_action(cx.listener(|this, _: &FileOpen, window, cx| this.prompt_open_file(window, cx)))
            .on_action(cx.listener(|this, _: &FileOpenFolder, window, cx| this.prompt_open_folder(window, cx)))
            .on_action(cx.listener(|this, _: &FileSave, window, cx| this.save_active_document(false, window, cx)))
            .on_action(cx.listener(|this, _: &FileSaveAs, window, cx| this.save_active_document(true, window, cx)))
            .on_action(cx.listener(|this, _: &FileExport, _, cx| {
                this.export_modal = true;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &TabClose, window, cx| {
                if let Some(tab) = this.tabs.get(this.active_tab) {
                    let id = tab.id;
                    this.close_tab_by_id(id, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleSourceMode, _, cx| this.toggle_source_mode(cx)))
            .on_action(cx.listener(|this, _: &ToggleFocusMode, _, cx| this.toggle_focus_mode(cx)))
            .on_action(cx.listener(|this, _: &ToggleTypewriterMode, _, cx| this.toggle_typewriter_mode(cx)))
            .on_action(cx.listener(|this, _: &ToggleZenMode, _, cx| this.toggle_zen_mode(cx)))
            .on_action(cx.listener(|this, _: &ToggleSplitView, _, cx| this.toggle_split_view(cx)))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            .on_action(cx.listener(|this, _: &ToggleDetailPanel, _, cx| this.toggle_detail_panel(cx)))
            .on_action(cx.listener(|this, _: &ToggleToolbar, _, cx| this.toggle_toolbar(cx)))
            .on_action(cx.listener(|this, _: &ToggleAutoFitWidth, _, cx| this.toggle_auto_fit_width(cx)))
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| this.zoom_in(cx)))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| this.zoom_out(cx)))
            .on_action(cx.listener(|this, _: &ZoomReset, _, cx| this.zoom_reset(cx)))
            .on_action(cx.listener(|this, _: &OpenFind, window, cx| this.open_find_bar(false, window, cx)))
            .on_action(cx.listener(|this, _: &OpenFindReplace, window, cx| this.open_find_bar(true, window, cx)))
            .on_action(cx.listener(|this, _: &OpenGlobalSearch, window, cx| {
                this.settings.view.sidebar_open = true;
                this.sidebar_tab = SidebarTab::Search;
                window.focus(&this.search_input.read(cx).focus_handle(cx), cx);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &OpenCommandPalette, window, cx| {
                this.open_palette(PaletteMode::Commands, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenQuickOpen, window, cx| {
                this.open_palette(PaletteMode::QuickOpen, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenPreferences, _, cx| {
                this.settings_modal = Some(SettingsSection::General);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CloseOverlay, window, cx| {
                if this.confirm_reset_settings {
                    this.confirm_reset_settings = false;
                    cx.notify();
                } else if this.settings_modal.is_some()
                    || this.export_modal
                    || this.palette_mode.is_some()
                    || this.slash_menu.is_some()
                    || this.context_menu.is_some()
                    || this.wordcount_popover
                    || this.find_open
                {
                    this.settings_modal = None;
                    this.confirm_reset_settings = false;
                    this.export_modal = false;
                    this.palette_mode = None;
                    this.slash_menu = None;
                    this.context_menu = None;
                    this.wordcount_popover = false;
                    this.find_open = false;
                    this.focus_active_editor(window, cx);
                    cx.notify();
                } else if this.zen_mode {
                    this.zen_mode = false;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &FormatCjkSpacing, _, cx| {
                this.with_active_editor(cx, |ed, cx| ed.cmd_cjk_spacing(cx));
            }))
            .on_action(cx.listener(|this, _: &OpenWelcomeDoc, window, cx| {
                this.open_virtual_tab("Welcome.md", WELCOME_DOC_CONTENT, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenReferenceDoc, window, cx| {
                this.open_virtual_tab("Markdown-Reference.md", MARKDOWN_REFERENCE_DOC, window, cx);
            }))
            .on_action(cx.listener(|this, _: &SetLangZh, _, cx| this.set_language("zh-CN", cx)))
            .on_action(cx.listener(|this, _: &SetLangEn, _, cx| this.set_language("en", cx)))
            .on_action(cx.listener(|this, _: &ThemeGithub, _, cx| this.set_theme_id("github", cx)))
            .on_action(cx.listener(|this, _: &ThemeNight, _, cx| this.set_theme_id("night", cx)))
            .on_action(cx.listener(|this, _: &ThemeGothic, _, cx| this.set_theme_id("gothic", cx)))
            .on_action(cx.listener(|this, _: &ThemeNewsprint, _, cx| this.set_theme_id("newsprint", cx)))
            .on_action(cx.listener(|this, _: &ThemePixyll, _, cx| this.set_theme_id("pixyll", cx)))
            .on_action(cx.listener(|this, _: &ThemeWhitey, _, cx| this.set_theme_id("whitey", cx)))
            .on_action(cx.listener(|this, _: &ThemePastel, _, cx| this.set_theme_id("pastel", cx)));

        if !self.zen_mode {
            shell = shell.child(self.render_titlebar(cx));
        }

        // Main horizontal body: [Sidebar] | [Editor + Split] | [Detail Panel]
        let mut center = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .relative()
            .overflow_hidden();

        if !self.zen_mode && self.settings.appearance.show_toolbar {
            center = center.child(self.render_toolbar(cx));
        }

        let mut editor_panes = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_row()
            .overflow_hidden();

        if let Some(ed) = active_editor {
            editor_panes = editor_panes.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .on_mouse_down(
                        gpui::MouseButton::Right,
                        cx.listener(|this, ev: &gpui::MouseDownEvent, _, cx| {
                            this.context_menu = Some(ContextMenuState {
                                position: ev.position,
                                kind: ContextMenuKind::Editor,
                            });
                            cx.notify();
                        }),
                    )
                    .child(ed),
            );
        }

        if self.split_open {
            editor_panes = editor_panes.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .border_l_1()
                    .border_color(p.border)
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .px(sp(12.0))
                            .py(sp(4.0))
                            .bg(p.sidebar_bg)
                            .border_b_1()
                            .border_color(p.border)
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .text_size(sp(11.5))
                            .text_color(p.muted)
                            .child(tr(lang, "app.splitPane"))
                            .child(
                                div()
                                    .id("split-close-btn")
                                    .px(sp(6.0))
                                    .rounded(sp(4.0))
                                    .hover(|s| s.bg(p.surface_hover).text_color(p.text))
                                    .cursor_pointer()
                                    .child(tr(lang, "app.closeSplit"))
                                    .on_click(cx.listener(|t, _, _, cx| t.toggle_split_view(cx))),
                            ),
                    )
                    .child(div().flex_1().min_h_0().child(self.split_editor.clone())),
            );
        }

        center = center.child(editor_panes);

        if self.find_open {
            center = center.child(self.render_find_bar(window, cx));
        }

        let mut body = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_row()
            .overflow_hidden();

        if !self.zen_mode && self.settings.view.sidebar_open {
            body = body.child(self.render_sidebar(cx));
        }
        body = body.child(center);
        if !self.zen_mode && self.settings.view.detail_open {
            body = body.child(self.render_detail_panel(cx));
        }

        shell = shell.child(body);

        if !self.zen_mode && self.settings.appearance.status_bar {
            shell = shell.child(self.render_statusbar(cx));
        }

        if self.zen_mode {
            shell = shell.child(
                div()
                    .id("zen-exit-pill")
                    .absolute()
                    .top(sp(12.0))
                    .right(sp(16.0))
                    .px(sp(10.0))
                    .py(sp(5.0))
                    .rounded(sp(6.0))
                    .bg(p.surface)
                    .border_1()
                    .border_color(p.border)
                    .text_size(sp(11.5))
                    .text_color(p.muted)
                    .opacity(0.25)
                    .hover(|s| s.opacity(1.0).text_color(p.text))
                    .cursor_pointer()
                    .child(tr(lang, "app.exitZen"))
                    .on_click(cx.listener(|t, _, _, cx| {
                        t.zen_mode = false;
                        cx.notify();
                    })),
            );
        }

        if self.wordcount_popover {
            shell = shell.child(self.render_wordcount_popover(window, cx));
        }

        if let Some(origin) = self.slash_menu {
            shell = shell.child(self.render_slash_menu(origin, cx));
        }

        if let Some(ctx_menu) = self.context_menu.clone() {
            shell = shell.child(self.render_context_menu(ctx_menu, cx));
        }

        if self.palette_mode.is_some() {
            shell = shell.child(self.render_palette_modal(cx));
        }

        if self.export_modal {
            shell = shell.child(self.render_export_modal(cx));
        }

        if self.settings_modal.is_some() {
            shell = shell.child(self.render_settings_modal(cx));
        }

        if self.confirm_reset_settings {
            shell = shell.child(self.render_reset_confirm_modal(cx));
        }

        if let Some(msg) = &self.toast {
            let seq = self.toast_seq;
            shell = shell.child(
                div()
                    .absolute()
                    .bottom(sp(36.0))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .px(sp(14.0))
                            .py(sp(7.0))
                            .rounded(sp(8.0))
                            .bg(p.heading)
                            .text_color(p.bg)
                            .text_size(sp(12.5))
                            .shadow_md()
                            .child(msg.clone())
                            .with_animation(
                                ("toast-anim", seq as usize),
                                Animation::new(Duration::from_millis(160))
                                    .with_easing(ease_out_quint()),
                                |el, delta| el.opacity(delta).mb(sp((1.0 - delta) * 8.0)),
                            ),
                    ),
            );
        }

        shell
    }
}
