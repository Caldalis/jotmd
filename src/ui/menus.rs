use gpui::{App, KeyBinding, Menu, MenuItem, SystemMenuType, actions};

use crate::editor::{
    EdBackspace, EdBold, EdCopy, EdCut, EdDelete, EdDocEnd, EdDocStart, EdDown, EdEnter,
    EdHeading0, EdHeading1, EdHeading2, EdHeading3, EdHeading4, EdHeading5, EdHeading6,
    EdHighlight, EdInlineCode, EdInlineMath, EdInsertAlertNote, EdInsertBullet, EdInsertCodeFence,
    EdInsertFrontMatter, EdInsertHr, EdInsertMathBlock, EdInsertMermaid, EdInsertOrdered,
    EdInsertQuote, EdInsertTable, EdInsertTask, EdInsertToc, EdItalic, EdLeft, EdLineEnd,
    EdLineStart, EdLink, EdMoveLineDown, EdMoveLineUp, EdPageDown, EdPageUp, EdPaste, EdRedo,
    EdRight, EdSelectAll,
    EdSelectDown, EdSelectLeft, EdSelectRight, EdSelectUp, EdShiftTab, EdStrike, EdTab,
    EdUnderline, EdUndo, EdUp, EdWordLeft, EdWordRight,
};
use crate::i18n::{ResolvedLang, tr};
use crate::themes::builtin_themes;
use crate::ui::text_field::{
    FieldBackspace, FieldCopy, FieldCut, FieldDelete, FieldEnd, FieldEnter, FieldEscape,
    FieldHome, FieldLeft, FieldPaste, FieldRight, FieldSelectAll, FieldSelectLeft,
    FieldSelectRight,
};

actions!(
    jotmd,
    [
        AppQuit,
        FileNew,
        FileOpen,
        FileOpenFolder,
        FileSave,
        FileSaveAs,
        FileExport,
        TabClose,
        ToggleSourceMode,
        ToggleFocusMode,
        ToggleTypewriterMode,
        ToggleZenMode,
        ToggleSplitView,
        ToggleSidebar,
        ToggleDetailPanel,
        ToggleToolbar,
        OpenFind,
        OpenFindReplace,
        OpenGlobalSearch,
        OpenCommandPalette,
        OpenQuickOpen,
        OpenPreferences,
        CloseOverlay,
        FormatCjkSpacing,
        OpenWelcomeDoc,
        OpenReferenceDoc,
        SetLangZh,
        SetLangEn,
        ThemeGithub,
        ThemeNight,
        ThemeGothic,
        ThemeNewsprint,
        ThemePixyll,
        ThemeWhitey,
        ThemePastel,
    ]
);

#[cfg(target_os = "macos")]
macro_rules! primary {
    ($k:literal) => {
        concat!("cmd-", $k)
    };
}

#[cfg(not(target_os = "macos"))]
macro_rules! primary {
    ($k:literal) => {
        concat!("ctrl-", $k)
    };
}

pub fn register_keybindings(cx: &mut App) {
    cx.bind_keys([
        // Global workspace shortcuts
        KeyBinding::new(primary!("q"), AppQuit, None),
        KeyBinding::new(primary!("n"), FileNew, None),
        KeyBinding::new(primary!("t"), FileNew, None),
        KeyBinding::new(primary!("o"), FileOpen, None),
        KeyBinding::new(primary!("s"), FileSave, None),
        KeyBinding::new(primary!("shift-s"), FileSaveAs, None),
        KeyBinding::new(primary!("w"), TabClose, None),
        KeyBinding::new(primary!(","), OpenPreferences, None),
        KeyBinding::new(primary!("/"), ToggleSourceMode, None),
        KeyBinding::new("f8", ToggleFocusMode, None),
        KeyBinding::new("f9", ToggleTypewriterMode, None),
        KeyBinding::new(primary!("shift-enter"), ToggleZenMode, None),
        KeyBinding::new(primary!("alt-\\"), ToggleSplitView, None),
        KeyBinding::new(primary!("shift-l"), ToggleSidebar, None),
        KeyBinding::new(primary!("shift-1"), ToggleDetailPanel, None),
        KeyBinding::new(primary!("f"), OpenFind, None),
        KeyBinding::new(primary!("alt-f"), OpenFindReplace, None),
        KeyBinding::new(primary!("shift-f"), OpenGlobalSearch, None),
        KeyBinding::new(primary!("shift-p"), OpenCommandPalette, None),
        KeyBinding::new(primary!("shift-o"), OpenQuickOpen, None),
        KeyBinding::new("escape", CloseOverlay, None),
        // Markdown Editor shortcuts
        KeyBinding::new("backspace", EdBackspace, Some("MarkdownEditor")),
        KeyBinding::new("delete", EdDelete, Some("MarkdownEditor")),
        KeyBinding::new("enter", EdEnter, Some("MarkdownEditor")),
        KeyBinding::new("tab", EdTab, Some("MarkdownEditor")),
        KeyBinding::new("shift-tab", EdShiftTab, Some("MarkdownEditor")),
        KeyBinding::new("left", EdLeft, Some("MarkdownEditor")),
        KeyBinding::new("right", EdRight, Some("MarkdownEditor")),
        KeyBinding::new("up", EdUp, Some("MarkdownEditor")),
        KeyBinding::new("down", EdDown, Some("MarkdownEditor")),
        KeyBinding::new("pageup", EdPageUp, Some("MarkdownEditor")),
        KeyBinding::new("pagedown", EdPageDown, Some("MarkdownEditor")),
        KeyBinding::new("shift-left", EdSelectLeft, Some("MarkdownEditor")),
        KeyBinding::new("shift-right", EdSelectRight, Some("MarkdownEditor")),
        KeyBinding::new("shift-up", EdSelectUp, Some("MarkdownEditor")),
        KeyBinding::new("shift-down", EdSelectDown, Some("MarkdownEditor")),
        KeyBinding::new("alt-left", EdWordLeft, Some("MarkdownEditor")),
        KeyBinding::new("alt-right", EdWordRight, Some("MarkdownEditor")),
        KeyBinding::new("home", EdLineStart, Some("MarkdownEditor")),
        KeyBinding::new("end", EdLineEnd, Some("MarkdownEditor")),
        KeyBinding::new(primary!("left"), EdLineStart, Some("MarkdownEditor")),
        KeyBinding::new(primary!("right"), EdLineEnd, Some("MarkdownEditor")),
        KeyBinding::new(primary!("up"), EdDocStart, Some("MarkdownEditor")),
        KeyBinding::new(primary!("down"), EdDocEnd, Some("MarkdownEditor")),
        KeyBinding::new(primary!("a"), EdSelectAll, Some("MarkdownEditor")),
        KeyBinding::new(primary!("z"), EdUndo, Some("MarkdownEditor")),
        KeyBinding::new(primary!("shift-z"), EdRedo, Some("MarkdownEditor")),
        KeyBinding::new(primary!("c"), EdCopy, Some("MarkdownEditor")),
        KeyBinding::new(primary!("x"), EdCut, Some("MarkdownEditor")),
        KeyBinding::new(primary!("v"), EdPaste, Some("MarkdownEditor")),
        KeyBinding::new("alt-up", EdMoveLineUp, Some("MarkdownEditor")),
        KeyBinding::new("alt-down", EdMoveLineDown, Some("MarkdownEditor")),
        KeyBinding::new(primary!("b"), EdBold, Some("MarkdownEditor")),
        KeyBinding::new(primary!("i"), EdItalic, Some("MarkdownEditor")),
        KeyBinding::new(primary!("u"), EdUnderline, Some("MarkdownEditor")),
        KeyBinding::new("alt-shift-5", EdStrike, Some("MarkdownEditor")),
        KeyBinding::new(primary!("shift-h"), EdHighlight, Some("MarkdownEditor")),
        KeyBinding::new(primary!("shift-`"), EdInlineCode, Some("MarkdownEditor")),
        KeyBinding::new(primary!("shift-m"), EdInlineMath, Some("MarkdownEditor")),
        KeyBinding::new(primary!("k"), EdLink, Some("MarkdownEditor")),
        KeyBinding::new(primary!("0"), EdHeading0, Some("MarkdownEditor")),
        KeyBinding::new(primary!("1"), EdHeading1, Some("MarkdownEditor")),
        KeyBinding::new(primary!("2"), EdHeading2, Some("MarkdownEditor")),
        KeyBinding::new(primary!("3"), EdHeading3, Some("MarkdownEditor")),
        KeyBinding::new(primary!("4"), EdHeading4, Some("MarkdownEditor")),
        KeyBinding::new(primary!("5"), EdHeading5, Some("MarkdownEditor")),
        KeyBinding::new(primary!("6"), EdHeading6, Some("MarkdownEditor")),
        KeyBinding::new(primary!("alt-t"), EdInsertTable, Some("MarkdownEditor")),
        KeyBinding::new(primary!("alt-c"), EdInsertCodeFence, Some("MarkdownEditor")),
        KeyBinding::new(primary!("alt-b"), EdInsertMathBlock, Some("MarkdownEditor")),
        // Single-line TextField shortcuts
        KeyBinding::new("backspace", FieldBackspace, Some("TextField")),
        KeyBinding::new("delete", FieldDelete, Some("TextField")),
        KeyBinding::new("left", FieldLeft, Some("TextField")),
        KeyBinding::new("right", FieldRight, Some("TextField")),
        KeyBinding::new("shift-left", FieldSelectLeft, Some("TextField")),
        KeyBinding::new("shift-right", FieldSelectRight, Some("TextField")),
        KeyBinding::new("home", FieldHome, Some("TextField")),
        KeyBinding::new("end", FieldEnd, Some("TextField")),
        KeyBinding::new(primary!("a"), FieldSelectAll, Some("TextField")),
        KeyBinding::new(primary!("c"), FieldCopy, Some("TextField")),
        KeyBinding::new(primary!("x"), FieldCut, Some("TextField")),
        KeyBinding::new(primary!("v"), FieldPaste, Some("TextField")),
        KeyBinding::new("enter", FieldEnter, Some("TextField")),
        KeyBinding::new("escape", FieldEscape, Some("TextField")),
    ]);
}

pub fn apply_native_menus(cx: &mut App, lang: ResolvedLang, active_theme_id: &str) {
    let theme_items: Vec<MenuItem> = builtin_themes()
        .into_iter()
        .map(|t| {
            let checked = t.id == active_theme_id;
            match t.id {
                "night" => MenuItem::action(t.name, ThemeNight).checked(checked),
                "gothic" => MenuItem::action(t.name, ThemeGothic).checked(checked),
                "newsprint" => MenuItem::action(t.name, ThemeNewsprint).checked(checked),
                "pixyll" => MenuItem::action(t.name, ThemePixyll).checked(checked),
                "whitey" => MenuItem::action(t.name, ThemeWhitey).checked(checked),
                "pastel" => MenuItem::action(t.name, ThemePastel).checked(checked),
                _ => MenuItem::action(t.name, ThemeGithub).checked(checked),
            }
        })
        .collect();

    cx.set_menus([
        Menu::new("JotMD").items([
            MenuItem::action(tr(lang, "menu.preferences"), OpenPreferences),
            MenuItem::separator(),
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.quit"), AppQuit),
        ]),
        Menu::new(tr(lang, "menu.file")).items([
            MenuItem::action(tr(lang, "menu.new"), FileNew),
            MenuItem::action(tr(lang, "menu.openFile"), FileOpen),
            MenuItem::action(tr(lang, "menu.openFolder"), FileOpenFolder),
            MenuItem::action(tr(lang, "menu.quickOpen"), OpenQuickOpen),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.save"), FileSave),
            MenuItem::action(tr(lang, "menu.saveAs"), FileSaveAs),
            MenuItem::action(tr(lang, "menu.export"), FileExport),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.closeTab"), TabClose),
        ]),
        Menu::new(tr(lang, "menu.edit")).items([
            MenuItem::action(tr(lang, "menu.undo"), EdUndo),
            MenuItem::action(tr(lang, "menu.redo"), EdRedo),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.cut"), EdCut),
            MenuItem::action(tr(lang, "menu.copy"), EdCopy),
            MenuItem::action(tr(lang, "menu.paste"), EdPaste),
            MenuItem::action(tr(lang, "menu.selectAll"), EdSelectAll),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.find"), OpenFind),
            MenuItem::action(tr(lang, "menu.replace"), OpenFindReplace),
            MenuItem::action(tr(lang, "menu.globalSearch"), OpenGlobalSearch),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.cjkSpacing"), FormatCjkSpacing),
        ]),
        Menu::new(tr(lang, "menu.paragraph")).items([
            MenuItem::action(tr(lang, "menu.h1"), EdHeading1),
            MenuItem::action(tr(lang, "menu.h2"), EdHeading2),
            MenuItem::action(tr(lang, "menu.h3"), EdHeading3),
            MenuItem::action(tr(lang, "menu.h4"), EdHeading4),
            MenuItem::action(tr(lang, "menu.paragraphItem"), EdHeading0),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.table"), EdInsertTable),
            MenuItem::action(tr(lang, "menu.codeFence"), EdInsertCodeFence),
            MenuItem::action(tr(lang, "menu.mathBlock"), EdInsertMathBlock),
            MenuItem::action(tr(lang, "menu.mermaid"), EdInsertMermaid),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.quote"), EdInsertQuote),
            MenuItem::action(tr(lang, "menu.ul"), EdInsertBullet),
            MenuItem::action(tr(lang, "menu.ol"), EdInsertOrdered),
            MenuItem::action(tr(lang, "menu.task"), EdInsertTask),
            MenuItem::action(tr(lang, "menu.alertNote"), EdInsertAlertNote),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.toc"), EdInsertToc),
            MenuItem::action(tr(lang, "menu.hr"), EdInsertHr),
            MenuItem::action(tr(lang, "menu.frontMatter"), EdInsertFrontMatter),
        ]),
        Menu::new(tr(lang, "menu.format")).items([
            MenuItem::action(tr(lang, "menu.strong"), EdBold),
            MenuItem::action(tr(lang, "menu.emphasis"), EdItalic),
            MenuItem::action(tr(lang, "menu.underline"), EdUnderline),
            MenuItem::action(tr(lang, "menu.strike"), EdStrike),
            MenuItem::action(tr(lang, "menu.highlight"), EdHighlight),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.inlineCode"), EdInlineCode),
            MenuItem::action(tr(lang, "menu.inlineMath"), EdInlineMath),
            MenuItem::action(tr(lang, "menu.hyperlink"), EdLink),
        ]),
        Menu::new(tr(lang, "menu.view")).items([
            MenuItem::action(tr(lang, "menu.commandPalette"), OpenCommandPalette),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.sourceMode"), ToggleSourceMode),
            MenuItem::action(tr(lang, "menu.focusMode"), ToggleFocusMode),
            MenuItem::action(tr(lang, "menu.typewriterMode"), ToggleTypewriterMode),
            MenuItem::action(tr(lang, "menu.zenMode"), ToggleZenMode),
            MenuItem::action(tr(lang, "menu.splitView"), ToggleSplitView),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.sidebar"), ToggleSidebar),
            MenuItem::action(tr(lang, "menu.detail"), ToggleDetailPanel),
            MenuItem::action(tr(lang, "menu.toolbar"), ToggleToolbar),
        ]),
        Menu::new(tr(lang, "menu.theme")).items(theme_items),
        Menu::new(tr(lang, "menu.help")).items([
            MenuItem::action(tr(lang, "menu.welcomeDoc"), OpenWelcomeDoc),
            MenuItem::action(tr(lang, "menu.refDoc"), OpenReferenceDoc),
            MenuItem::separator(),
            MenuItem::action(tr(lang, "menu.langZh"), SetLangZh).checked(lang.is_zh()),
            MenuItem::action(tr(lang, "menu.langEn"), SetLangEn).checked(!lang.is_zh()),
        ]),
    ]);
}
