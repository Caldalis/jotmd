use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Wry};

fn item(app: &AppHandle, id: &str, label: &str, accel: Option<&str>) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, label, true, accel)
}

fn is_zh(lang: &str) -> bool {
    let lower = lang.to_ascii_lowercase();
    if lower.starts_with("zh") {
        return true;
    }
    if lower == "auto" {
        if let Ok(env_lang) = std::env::var("LANG") {
            return env_lang.to_ascii_lowercase().starts_with("zh");
        }
    }
    false
}

pub fn build_app_menu(app: &AppHandle, lang: &str) -> tauri::Result<Menu<Wry>> {
    let zh = is_zh(lang);
    let t = |en: &'static str, cn: &'static str| if zh { cn } else { en };
    let sep = || PredefinedMenuItem::separator(app);

    // File Menu
    let file_menu = Submenu::with_items(
        app,
        t("File", "文件"),
        true,
        &[
            &item(app, "file.new", t("New", "新建"), Some("CmdOrCtrl+N"))?,
            &item(app, "file.newTab", t("New Tab", "新建标签页"), Some("CmdOrCtrl+T"))?,
            &sep()?,
            &item(app, "file.open", t("Open…", "打开…"), Some("CmdOrCtrl+O"))?,
            &item(app, "file.openFolder", t("Open Folder…", "打开文件夹…"), None)?,
            &item(app, "file.openQuickly", t("Open Quickly…", "快速打开…"), Some("CmdOrCtrl+Shift+O"))?,
            &sep()?,
            &item(app, "file.save", t("Save", "保存"), Some("CmdOrCtrl+S"))?,
            &item(app, "file.saveAs", t("Save As…", "另存为…"), Some("CmdOrCtrl+Shift+S"))?,
            &sep()?,
            &item(app, "file.exportHtml", t("Export HTML…", "导出 HTML…"), None)?,
            &item(app, "file.exportPlainHtml", t("Export HTML (without styles)…", "导出无样式 HTML…"), None)?,
            &item(app, "file.print", t("Print / Export PDF…", "打印 / 导出 PDF…"), Some("CmdOrCtrl+P"))?,
            &sep()?,
            &item(app, "file.preferences", t("Preferences…", "偏好设置…"), Some("CmdOrCtrl+,"))?,
            &sep()?,
            &item(app, "file.closeTab", t("Close Tab", "关闭标签页"), Some("CmdOrCtrl+W"))?,
        ],
    )?;

    // Edit Menu
    let edit_menu = Submenu::with_items(
        app,
        t("Edit", "编辑"),
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &sep()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
            &sep()?,
            &item(app, "edit.copyAsMarkdown", t("Copy as Markdown", "复制为 Markdown"), Some("CmdOrCtrl+Shift+C"))?,
            &item(app, "edit.copyAsHtml", t("Copy as HTML", "复制为 HTML 代码"), None)?,
            &sep()?,
            &item(app, "edit.find", t("Find…", "查找…"), Some("CmdOrCtrl+F"))?,
            &item(app, "edit.replace", t("Find and Replace…", "查找和替换…"), Some("CmdOrCtrl+Alt+F"))?,
            &item(app, "view.search", t("Search in Workspace…", "全局搜索…"), Some("CmdOrCtrl+Shift+F"))?,
        ],
    )?;

    // Paragraph Menu
    let paragraph_menu = Submenu::with_items(
        app,
        t("Paragraph", "段落"),
        true,
        &[
            &item(app, "paragraph.heading1", t("Heading 1", "一级标题"), Some("CmdOrCtrl+1"))?,
            &item(app, "paragraph.heading2", t("Heading 2", "二级标题"), Some("CmdOrCtrl+2"))?,
            &item(app, "paragraph.heading3", t("Heading 3", "三级标题"), Some("CmdOrCtrl+3"))?,
            &item(app, "paragraph.heading4", t("Heading 4", "四级标题"), Some("CmdOrCtrl+4"))?,
            &item(app, "paragraph.heading5", t("Heading 5", "五级标题"), Some("CmdOrCtrl+5"))?,
            &item(app, "paragraph.heading6", t("Heading 6", "六级标题"), Some("CmdOrCtrl+6"))?,
            &sep()?,
            &item(app, "paragraph.paragraph", t("Paragraph", "段落"), Some("CmdOrCtrl+0"))?,
            &sep()?,
            &item(app, "paragraph.table", t("Insert Table", "插入表格"), Some("CmdOrCtrl+Alt+T"))?,
            &item(app, "paragraph.codeFence", t("Code Fences", "代码块"), Some("CmdOrCtrl+Alt+C"))?,
            &item(app, "paragraph.mathBlock", t("Math Block", "公式块"), Some("CmdOrCtrl+Alt+B"))?,
            &item(app, "paragraph.mermaid", t("Mermaid Diagram", "Mermaid 图表"), None)?,
            &sep()?,
            &item(app, "paragraph.quote", t("Quote", "引用"), Some("CmdOrCtrl+Alt+Q"))?,
            &item(app, "paragraph.alertNote", t("Alert: Note", "提示块：注意"), None)?,
            &item(app, "paragraph.alertTip", t("Alert: Tip", "提示块：技巧"), None)?,
            &item(app, "paragraph.alertWarning", t("Alert: Warning", "提示块：警告"), None)?,
            &sep()?,
            &item(app, "paragraph.orderedList", t("Ordered List", "有序列表"), Some("CmdOrCtrl+Alt+O"))?,
            &item(app, "paragraph.unorderedList", t("Unordered List", "无序列表"), Some("CmdOrCtrl+Alt+U"))?,
            &item(app, "paragraph.taskList", t("Task List", "任务列表"), Some("CmdOrCtrl+Alt+X"))?,
            &sep()?,
            &item(app, "paragraph.hr", t("Horizontal Line", "水平分割线"), None)?,
            &item(app, "paragraph.toc", t("Table of Contents", "内容目录 (TOC)"), None)?,
            &item(app, "paragraph.frontMatter", t("YAML Front Matter", "YAML 元数据块"), None)?,
        ],
    )?;

    // Format Menu
    let format_menu = Submenu::with_items(
        app,
        t("Format", "格式"),
        true,
        &[
            &item(app, "format.strong", t("Strong", "加粗"), Some("CmdOrCtrl+B"))?,
            &item(app, "format.emphasis", t("Emphasis", "斜体"), Some("CmdOrCtrl+I"))?,
            &item(app, "format.underline", t("Underline", "下划线"), Some("CmdOrCtrl+U"))?,
            &item(app, "format.code", t("Code", "行内代码"), Some("CmdOrCtrl+Shift+`"))?,
            &sep()?,
            &item(app, "format.inlineMath", t("Inline Math", "行内公式"), None)?,
            &item(app, "format.strike", t("Strike", "删除线"), Some("Alt+Shift+5"))?,
            &item(app, "format.highlight", t("Highlight", "高亮"), None)?,
            &item(app, "format.superscript", t("Superscript", "上标"), None)?,
            &item(app, "format.subscript", t("Subscript", "下标"), None)?,
            &sep()?,
            &item(app, "format.hyperlink", t("Hyperlink", "超链接"), Some("CmdOrCtrl+K"))?,
            &item(app, "format.image", t("Insert Image", "插入图像"), Some("CmdOrCtrl+Shift+I"))?,
            &sep()?,
            &item(app, "format.clear", t("Clear Format", "清除样式"), Some("CmdOrCtrl+\\"))?,
        ],
    )?;

    // Themes Submenu
    let themes_menu = Submenu::with_items(
        app,
        t("Themes", "主题"),
        true,
        &[
            &item(app, "theme.mode.auto", t("Auto Appearance", "跟随系统外观"), None)?,
            &item(app, "theme.mode.light", t("Light Mode", "浅色模式"), None)?,
            &item(app, "theme.mode.dark", t("Dark Mode", "深色模式"), None)?,
            &sep()?,
            &item(app, "theme.github", "GitHub", None)?,
            &item(app, "theme.night", "Night", None)?,
            &item(app, "theme.gothic", "Gothic", None)?,
            &item(app, "theme.newsprint", "Newsprint", None)?,
            &item(app, "theme.pixyll", "Pixyll", None)?,
            &item(app, "theme.whitey", "Whitey", None)?,
            &item(app, "theme.pastel", "Pastel", None)?,
        ],
    )?;

    // View Menu
    let view_menu = Submenu::with_items(
        app,
        t("View", "视图"),
        true,
        &[
            &themes_menu,
            &sep()?,
            &item(app, "view.toggleSidebar", t("Toggle Sidebar", "显示/隐藏侧边栏"), Some("CmdOrCtrl+Shift+L"))?,
            &item(app, "view.toggleDetail", t("Toggle Detail Panel", "显示/隐藏右侧详情栏"), Some("CmdOrCtrl+Shift+1"))?,
            &item(app, "view.toggleToolbar", t("Toggle Toolbar", "显示/隐藏格式工具栏"), None)?,
            &item(app, "view.toggleStatusBar", t("Toggle Status Bar", "显示/隐藏状态栏"), None)?,
            &sep()?,
            &item(app, "view.sourceMode", t("Source Code Mode", "源代码模式"), Some("CmdOrCtrl+/"))?,
            &item(app, "view.focusMode", t("Focus Mode", "专注模式"), Some("F8"))?,
            &item(app, "view.typewriterMode", t("Typewriter Mode", "打字机模式"), Some("F9"))?,
            &item(app, "view.zenMode", t("Zen Mode", "禅模式"), Some("CmdOrCtrl+Shift+Enter"))?,
            &sep()?,
            &item(app, "view.splitRight", t("Toggle Split View", "分屏视图"), Some("CmdOrCtrl+Alt+\\"))?,
            &item(app, "view.commandPalette", t("Command Palette…", "命令面板…"), Some("CmdOrCtrl+Shift+P"))?,
            &sep()?,
            &item(app, "view.zoomIn", t("Zoom In", "放大"), Some("CmdOrCtrl+Shift+="))?,
            &item(app, "view.zoomOut", t("Zoom Out", "缩小"), Some("CmdOrCtrl+Shift+-"))?,
            &item(app, "view.actualSize", t("Actual Size", "实际大小"), Some("CmdOrCtrl+Shift+0"))?,
        ],
    )?;

    // Help Menu
    let help_menu = Submenu::with_items(
        app,
        t("Help", "帮助"),
        true,
        &[
            &item(app, "help.welcome", t("Welcome & Showcase", "欢迎与功能示例"), None)?,
            &item(app, "help.markdownRef", t("Markdown Reference", "Markdown 语法参考"), None)?,
        ],
    )?;

    #[cfg(target_os = "macos")]
    let app_menu = Submenu::with_items(
        app,
        "JotMD",
        true,
        &[
            &PredefinedMenuItem::about(app, Some(t("About JotMD", "关于 JotMD")), None)?,
            &sep()?,
            &item(app, "file.preferences", t("Preferences…", "偏好设置…"), Some("CmdOrCtrl+,"))?,
            &sep()?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &sep()?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;

    #[cfg(target_os = "macos")]
    let menu = Menu::with_items(
        app,
        &[
            &app_menu,
            &file_menu,
            &edit_menu,
            &paragraph_menu,
            &format_menu,
            &view_menu,
            &help_menu,
        ],
    )?;

    #[cfg(not(target_os = "macos"))]
    let menu = Menu::with_items(
        app,
        &[
            &file_menu,
            &edit_menu,
            &paragraph_menu,
            &format_menu,
            &view_menu,
            &help_menu,
        ],
    )?;

    Ok(menu)
}

pub fn handle_menu_event(app: &AppHandle, id: &str) {
    let _ = app.emit("menu:command", id);
}
