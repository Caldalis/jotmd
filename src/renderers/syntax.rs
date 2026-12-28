use gpui::{Font, FontStyle, FontWeight, Hsla, TextRun, rgb};
use std::sync::OnceLock;
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle as SynFontStyle, ThemeSet};
use syntect::parsing::SyntaxSet;

static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();
static THEME_SET: OnceLock<ThemeSet> = OnceLock::new();

fn syntax_set() -> &'static SyntaxSet {
    SYNTAX_SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

fn theme_set() -> &'static ThemeSet {
    THEME_SET.get_or_init(ThemeSet::load_defaults)
}

/// Highlights a multi-line code snippet with `syntect` into per-line GPUI `Vec<TextRun>`.
pub fn highlight_code_lines(
    code: &str,
    lang: &str,
    is_dark: bool,
    base_font: &Font,
    default_color: Hsla,
) -> Vec<Vec<TextRun>> {
    let ss = syntax_set();
    let ts = theme_set();
    let theme_name = if is_dark {
        "base16-ocean.dark"
    } else {
        "InspiredGitHub"
    };
    let theme = ts
        .themes
        .get(theme_name)
        .or_else(|| ts.themes.values().next())
        .expect("syntect default themes");

    let syntax = if lang.is_empty() {
        ss.find_syntax_plain_text()
    } else {
        ss.find_syntax_by_token(lang)
            .or_else(|| ss.find_syntax_by_extension(lang))
            .unwrap_or_else(|| ss.find_syntax_plain_text())
    };

    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut all_lines = Vec::new();

    for line in code.split('\n') {
        if line.is_empty() {
            all_lines.push(Vec::new());
            continue;
        }
        let mut runs = Vec::new();
        match highlighter.highlight_line(line, ss) {
            Ok(ranges) => {
                for (style, slice) in ranges {
                    if slice.is_empty() {
                        continue;
                    }
                    let fg = style.foreground;
                    let hex = ((fg.r as u32) << 16) | ((fg.g as u32) << 8) | (fg.b as u32);
                    let mut font = base_font.clone();
                    if style.font_style.contains(SynFontStyle::BOLD) {
                        font.weight = FontWeight::SEMIBOLD;
                    }
                    if style.font_style.contains(SynFontStyle::ITALIC) {
                        font.style = FontStyle::Italic;
                    }
                    runs.push(TextRun {
                        len: slice.len(),
                        font,
                        color: rgb(hex).into(),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    });
                }
            }
            Err(_) => {
                runs.push(TextRun {
                    len: line.len(),
                    font: base_font.clone(),
                    color: default_color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                });
            }
        }
        all_lines.push(runs);
    }

    all_lines
}
