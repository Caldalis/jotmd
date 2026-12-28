use gpui::{Font, FontStyle, FontWeight, Hsla, TextRun, rgb};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};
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

#[derive(Hash, Eq, PartialEq, Clone)]
struct HighlightKey {
    code_hash: u64,
    code_len: usize,
    lang: String,
    is_dark: bool,
}

/// Compact POD token: (byte_len, rgb_hex, style_flags: 1=bold, 2=italic).
type CachedHighlightLines = Arc<Vec<Vec<(usize, u32, u8)>>>;

struct BoundedHighlightCache {
    map: HashMap<HighlightKey, CachedHighlightLines>,
    order: VecDeque<HighlightKey>,
    capacity: usize,
}

impl BoundedHighlightCache {
    fn new(capacity: usize) -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
            capacity,
        }
    }

    fn get(&self, key: &HighlightKey) -> Option<CachedHighlightLines> {
        self.map.get(key).cloned()
    }

    fn insert(&mut self, key: HighlightKey, val: CachedHighlightLines) {
        if !self.map.contains_key(&key) {
            if self.order.len() >= self.capacity
                && let Some(evicted) = self.order.pop_front()
            {
                self.map.remove(&evicted);
            }
            self.order.push_back(key.clone());
        }
        self.map.insert(key, val);
    }
}

static HIGHLIGHT_CACHE: OnceLock<Mutex<BoundedHighlightCache>> = OnceLock::new();

fn highlight_cache() -> &'static Mutex<BoundedHighlightCache> {
    HIGHLIGHT_CACHE.get_or_init(|| Mutex::new(BoundedHighlightCache::new(64)))
}

fn compute_tokens(code: &str, lang: &str, is_dark: bool) -> CachedHighlightLines {
    let mut hasher = DefaultHasher::new();
    code.hash(&mut hasher);
    let key = HighlightKey {
        code_hash: hasher.finish(),
        code_len: code.len(),
        lang: lang.to_ascii_lowercase(),
        is_dark,
    };

    if let Ok(guard) = highlight_cache().lock()
        && let Some(hit) = guard.get(&key)
    {
        return hit;
    }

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

    let syntax = ss
        .find_syntax_by_token(lang)
        .or_else(|| ss.find_syntax_by_extension(lang))
        .unwrap_or_else(|| ss.find_syntax_plain_text());

    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut lines = Vec::new();

    for line in code.split('\n') {
        if line.is_empty() {
            lines.push(Vec::new());
            continue;
        }
        let mut tokens = Vec::new();
        if let Ok(ranges) = highlighter.highlight_line(line, ss) {
            for (style, slice) in ranges {
                if slice.is_empty() {
                    continue;
                }
                let fg = style.foreground;
                let hex = ((fg.r as u32) << 16) | ((fg.g as u32) << 8) | (fg.b as u32);
                let mut flags = 0u8;
                if style.font_style.contains(SynFontStyle::BOLD) {
                    flags |= 1;
                }
                if style.font_style.contains(SynFontStyle::ITALIC) {
                    flags |= 2;
                }
                tokens.push((slice.len(), hex, flags));
            }
        }
        lines.push(tokens);
    }

    let arc = Arc::new(lines);
    if let Ok(mut guard) = highlight_cache().lock() {
        guard.insert(key, arc.clone());
    }
    arc
}

/// Highlights a multi-line code snippet with cached `syntect` tokens into per-line GPUI `Vec<TextRun>`.
pub fn highlight_code_lines(
    code: &str,
    lang: &str,
    is_dark: bool,
    base_font: &Font,
    default_color: Hsla,
) -> Vec<Vec<TextRun>> {
    let trimmed_lang = lang.trim();
    if trimmed_lang.is_empty()
        || trimmed_lang.eq_ignore_ascii_case("text")
        || trimmed_lang.eq_ignore_ascii_case("plain")
        || trimmed_lang.eq_ignore_ascii_case("plaintext")
    {
        return code
            .split('\n')
            .map(|line| {
                if line.is_empty() {
                    Vec::new()
                } else {
                    vec![TextRun {
                        len: line.len(),
                        font: base_font.clone(),
                        color: default_color,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    }]
                }
            })
            .collect();
    }

    let cached = compute_tokens(code, trimmed_lang, is_dark);
    let mut all_lines = Vec::with_capacity(cached.len());

    for (idx, line) in code.split('\n').enumerate() {
        if line.is_empty() {
            all_lines.push(Vec::new());
            continue;
        }
        if let Some(tokens) = cached.get(idx)
            && !tokens.is_empty()
        {
            let mut runs = Vec::with_capacity(tokens.len());
            for &(len, hex, flags) in tokens {
                let mut font = base_font.clone();
                if flags & 1 != 0 {
                    font.weight = FontWeight::SEMIBOLD;
                }
                if flags & 2 != 0 {
                    font.style = FontStyle::Italic;
                }
                runs.push(TextRun {
                    len,
                    font,
                    color: rgb(hex).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                });
            }
            all_lines.push(runs);
        } else {
            all_lines.push(vec![TextRun {
                len: line.len(),
                font: base_font.clone(),
                color: default_color,
                background_color: None,
                underline: None,
                strikethrough: None,
            }]);
        }
    }

    all_lines
}
