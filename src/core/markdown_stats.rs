use regex::Regex;
use std::sync::OnceLock;

#[allow(dead_code)]
#[derive(Debug, Clone, Default)]
pub struct DocumentStats {
    pub words: usize,
    pub chars_with_spaces: usize,
    pub chars_without_spaces: usize,
    pub cjk_chars: usize,
    pub latin_words: usize,
    pub lines: usize,
    pub paragraphs: usize,
    pub reading_time_minutes: usize,
}

#[derive(Debug, Clone)]
pub struct OutlineHeading {
    pub level: u8,
    pub text: String,
    pub line: usize,
    pub offset: usize,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct DocumentLink {
    pub text: String,
    pub url: String,
    pub is_image: bool,
    pub line: usize,
    pub offset: usize,
}

fn is_cjk(c: char) -> bool {
    matches!(
        c as u32,
        0x4E00..=0x9FFF
            | 0x3400..=0x4DBF
            | 0x20000..=0x2A6DF
            | 0xF900..=0xFAFF
            | 0x3040..=0x309F
            | 0x30A0..=0x30FF
            | 0xAC00..=0xD7AF
    )
}

pub fn compute_stats(text: &str) -> DocumentStats {
    let mut chars_with_spaces = 0usize;
    let mut chars_without_spaces = 0usize;
    let mut cjk_chars = 0usize;
    let mut latin_words = 0usize;
    let mut in_word = false;

    for ch in text.chars() {
        chars_with_spaces += 1;
        if !ch.is_whitespace() {
            chars_without_spaces += 1;
        }
        if is_cjk(ch) {
            cjk_chars += 1;
            in_word = false;
        } else if ch.is_alphanumeric() || ch == '\'' || ch == '-' {
            if !in_word {
                latin_words += 1;
                in_word = true;
            }
        } else {
            in_word = false;
        }
    }

    let words = latin_words + cjk_chars;
    let lines = if text.is_empty() {
        1
    } else {
        text.split('\n').count().max(1)
    };

    let mut paragraphs = 0usize;
    let mut in_para = false;
    for line in text.lines() {
        if line.trim().is_empty() {
            in_para = false;
        } else if !in_para {
            paragraphs += 1;
            in_para = true;
        }
    }

    let reading_time_minutes = if words == 0 {
        0
    } else {
        let minutes = (latin_words as f64 / 220.0) + (cjk_chars as f64 / 350.0);
        minutes.ceil().max(1.0) as usize
    };

    DocumentStats {
        words,
        chars_with_spaces,
        chars_without_spaces,
        cjk_chars,
        latin_words,
        lines,
        paragraphs,
        reading_time_minutes,
    }
}

pub fn extract_outline(text: &str) -> Vec<OutlineHeading> {
    let mut headings = Vec::new();
    let mut in_fence = false;
    let mut fence_char: char = '`';
    let mut fence_len: usize = 0;
    let mut offset = 0usize;

    for (idx, line) in text.split('\n').enumerate() {
        let trimmed = line.trim_start();
        if !in_fence {
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                let fc = trimmed.chars().next().unwrap();
                let fl = trimmed.chars().take_while(|&c| c == fc).count();
                if fl >= 3 {
                    in_fence = true;
                    fence_char = fc;
                    fence_len = fl;
                }
            }
        } else if trimmed.starts_with(fence_char) {
            let fl = trimmed.chars().take_while(|&c| c == fence_char).count();
            if fl >= fence_len && trimmed[fl..].trim().is_empty() {
                in_fence = false;
            }
        }

        if !in_fence && trimmed.starts_with('#') {
            let hashes = trimmed.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&hashes) {
                let rest = &trimmed[hashes..];
                if rest.starts_with(' ') || rest.starts_with('\t') {
                    let clean = rest.trim().trim_end_matches('#').trim().to_string();
                    if !clean.is_empty() {
                        headings.push(OutlineHeading {
                            level: hashes as u8,
                            text: clean,
                            line: idx + 1,
                            offset,
                        });
                    }
                }
            }
        }

        offset += line.len() + 1;
    }

    headings
}

pub fn extract_links(text: &str) -> Vec<DocumentLink> {
    static LINK_RE: OnceLock<Regex> = OnceLock::new();
    let re = LINK_RE.get_or_init(|| Regex::new(r"(!?)\[([^\]]*)\]\(([^)\s]+)[^)]*\)").unwrap());

    let mut links = Vec::new();
    let mut in_fence = false;
    let mut fence_char: char = '`';
    let mut fence_len: usize = 0;
    let mut offset = 0usize;

    for (idx, line) in text.split('\n').enumerate() {
        let trimmed = line.trim_start();
        if !in_fence {
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                let fc = trimmed.chars().next().unwrap();
                let fl = trimmed.chars().take_while(|&c| c == fc).count();
                if fl >= 3 {
                    in_fence = true;
                    fence_char = fc;
                    fence_len = fl;
                }
            }
        } else if trimmed.starts_with(fence_char) {
            let fl = trimmed.chars().take_while(|&c| c == fence_char).count();
            if fl >= fence_len && trimmed[fl..].trim().is_empty() {
                in_fence = false;
            }
        }

        if !in_fence {
            for cap in re.captures_iter(line) {
                let full = cap.get(0).unwrap();
                let is_image = cap.get(1).is_some_and(|m| m.as_str() == "!");
                let label = cap.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
                let url = cap.get(3).map(|m| m.as_str()).unwrap_or("").to_string();
                links.push(DocumentLink {
                    text: if label.is_empty() { url.clone() } else { label },
                    url,
                    is_image,
                    line: idx + 1,
                    offset: offset + full.start(),
                });
            }
        }

        offset += line.len() + 1;
    }

    links
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_mixed_cjk_and_latin_words() {
        let stats = compute_stats("# Hello World\n\n你好世界 Rust 编辑器");
        assert_eq!(stats.latin_words, 3);
        assert_eq!(stats.cjk_chars, 7);
        assert_eq!(stats.words, 10);
        assert_eq!(stats.paragraphs, 2);
    }

    #[test]
    fn extracts_outline_and_links_ignoring_fences() {
        let md = "# Title\n\n```python\n# not a heading\n[no](https://skip.dev)\n```\n\n## Section 1\nSee [GitHub](https://github.com) and ![logo](./a.png)";
        let outline = extract_outline(md);
        assert_eq!(outline.len(), 2);
        let links = extract_links(md);
        assert_eq!(links.len(), 2);
        assert!(!links[0].is_image);
        assert!(links[1].is_image);
    }
}
