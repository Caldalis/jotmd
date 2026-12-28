use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl AlertKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Note => "NOTE",
            Self::Tip => "TIP",
            Self::Important => "IMPORTANT",
            Self::Warning => "WARNING",
            Self::Caution => "CAUTION",
        }
    }

    pub fn from_marker(s: &str) -> Option<Self> {
        match s.trim() {
            "[!NOTE]" => Some(Self::Note),
            "[!TIP]" => Some(Self::Tip),
            "[!IMPORTANT]" => Some(Self::Important),
            "[!WARNING]" => Some(Self::Warning),
            "[!CAUTION]" => Some(Self::Caution),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Bullet,
    Ordered(usize),
    Task { checked: bool, check_byte: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableAlign {
    Left,
    Center,
    Right,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TableCellSpan {
    pub text: String,
    pub range: Range<usize>,
}

#[derive(Debug, Clone)]
pub enum DocBlock {
    FrontMatter {
        range: Range<usize>,
        fields: Vec<(String, String)>,
    },
    Heading {
        range: Range<usize>,
        level: u8,
        content_range: Range<usize>,
        number_prefix: String,
    },
    Alert {
        range: Range<usize>,
        kind: AlertKind,
        body_lines: Vec<Range<usize>>,
    },
    Blockquote {
        range: Range<usize>,
        lines: Vec<Range<usize>>,
    },
    CodeFence {
        range: Range<usize>,
        lang: String,
        code_range: Range<usize>,
    },
    MermaidBlock {
        range: Range<usize>,
        code_range: Range<usize>,
    },
    MathBlock {
        range: Range<usize>,
        latex_range: Range<usize>,
    },
    Table {
        range: Range<usize>,
        alignments: Vec<TableAlign>,
        header: Vec<TableCellSpan>,
        rows: Vec<Vec<TableCellSpan>>,
    },
    HorizontalRule {
        range: Range<usize>,
    },
    Toc {
        range: Range<usize>,
    },
    ImageBlock {
        range: Range<usize>,
        alt: String,
        url: String,
    },
    ListItem {
        range: Range<usize>,
        kind: ListKind,
        indent: usize,
        content_range: Range<usize>,
    },
    Paragraph {
        range: Range<usize>,
    },
    BlankLine {
        range: Range<usize>,
    },
}

impl DocBlock {
    pub fn range(&self) -> Range<usize> {
        match self {
            Self::FrontMatter { range, .. }
            | Self::Heading { range, .. }
            | Self::Alert { range, .. }
            | Self::Blockquote { range, .. }
            | Self::CodeFence { range, .. }
            | Self::MermaidBlock { range, .. }
            | Self::MathBlock { range, .. }
            | Self::Table { range, .. }
            | Self::HorizontalRule { range }
            | Self::Toc { range }
            | Self::ImageBlock { range, .. }
            | Self::ListItem { range, .. }
            | Self::Paragraph { range }
            | Self::BlankLine { range } => range.clone(),
        }
    }

    pub fn contains_cursor(&self, cursor: usize) -> bool {
        let r = self.range();
        cursor >= r.start && cursor <= r.end
    }
}

#[derive(Debug, Clone)]
struct LineSpan<'a> {
    text: &'a str,
    start: usize,
    end: usize, // excludes '\n'
}

fn split_lines(doc: &str) -> Vec<LineSpan<'_>> {
    let mut lines = Vec::new();
    let mut start = 0usize;
    for raw in doc.split('\n') {
        let end = start + raw.len();
        lines.push(LineSpan {
            text: raw,
            start,
            end,
        });
        start = end + 1;
    }
    lines
}

fn is_hr(trimmed: &str) -> bool {
    if trimmed.len() < 3 {
        return false;
    }
    let chars: Vec<char> = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    chars.len() >= 3 && (chars.iter().all(|&c| c == '-') || chars.iter().all(|&c| c == '*') || chars.iter().all(|&c| c == '_'))
}

fn parse_table_separator(line: &str) -> Option<Vec<TableAlign>> {
    let trimmed = line.trim();
    if !trimmed.contains('|') {
        return None;
    }
    let inner = trimmed.trim_start_matches('|').trim_end_matches('|');
    let parts: Vec<&str> = inner.split('|').collect();
    if parts.is_empty() {
        return None;
    }
    let mut aligns = Vec::with_capacity(parts.len());
    for part in parts {
        let p = part.trim();
        if p.is_empty() {
            return None;
        }
        let left_colon = p.starts_with(':');
        let right_colon = p.ends_with(':');
        let dashes = p.trim_start_matches(':').trim_end_matches(':');
        if dashes.len() < 2 || !dashes.chars().all(|c| c == '-') {
            return None;
        }
        let align = match (left_colon, right_colon) {
            (true, true) => TableAlign::Center,
            (false, true) => TableAlign::Right,
            _ => TableAlign::Left,
        };
        aligns.push(align);
    }
    Some(aligns)
}

fn parse_table_row_cells(line: &LineSpan<'_>, col_count: usize) -> Vec<TableCellSpan> {
    let raw = line.text;
    let mut pipe_positions = Vec::new();
    let mut prev_backslash = false;
    for (idx, ch) in raw.char_indices() {
        if ch == '|' && !prev_backslash {
            pipe_positions.push(idx);
        }
        prev_backslash = ch == '\\' && !prev_backslash;
    }

    let trimmed = raw.trim();
    let mut ranges = Vec::new();
    if pipe_positions.is_empty() {
        ranges.push((0, raw.len()));
    } else {
        let starts_with_pipe = trimmed.starts_with('|');
        let ends_with_pipe = trimmed.ends_with('|') && pipe_positions.len() > 1;
        let start_idx = if starts_with_pipe { 0 } else { usize::MAX };
        let mut cur = if starts_with_pipe {
            pipe_positions[0] + 1
        } else {
            0
        };
        let end_pipes = if ends_with_pipe {
            &pipe_positions[..pipe_positions.len() - 1]
        } else {
            &pipe_positions[..]
        };
        for (i, &p) in end_pipes.iter().enumerate() {
            if i == start_idx {
                continue;
            }
            ranges.push((cur, p));
            cur = p + 1;
        }
        if ends_with_pipe {
            let last_pipe = *pipe_positions.last().unwrap();
            if cur <= last_pipe {
                ranges.push((cur, last_pipe));
            }
        } else if cur <= raw.len() {
            ranges.push((cur, raw.len()));
        }
    }

    let mut cells = Vec::with_capacity(col_count);
    for (s, e) in ranges.into_iter().take(col_count) {
        let slice = &raw[s..e];
        let leading = slice.len() - slice.trim_start().len();
        let trailing = slice.len() - slice.trim_end().len();
        let cell_start = (s + leading).min(e);
        let cell_end = e.saturating_sub(trailing).max(cell_start);
        cells.push(TableCellSpan {
            text: raw[cell_start..cell_end].replace(r"\|", "|"),
            range: (line.start + cell_start)..(line.start + cell_end),
        });
    }
    while cells.len() < col_count {
        cells.push(TableCellSpan {
            text: String::new(),
            range: line.end..line.end,
        });
    }
    cells
}

fn parse_standalone_image(line: &str) -> Option<(String, String)> {
    let t = line.trim();
    if !t.starts_with("![") || !t.ends_with(')') {
        return None;
    }
    let close_bracket = t.find("](")?;
    let alt = t[2..close_bracket].to_string();
    let rest = &t[close_bracket + 2..t.len() - 1];
    let url = rest.split_whitespace().next()?.trim_matches(['<', '>']).to_string();
    if url.is_empty() {
        return None;
    }
    Some((alt, url))
}

pub fn parse_blocks(doc: &str) -> Vec<DocBlock> {
    let lines = split_lines(doc);
    let mut blocks = Vec::new();
    let mut i = 0usize;
    let mut heading_counters = [0usize; 6];

    // YAML Front Matter at top of file
    if !lines.is_empty() && lines[0].text.trim() == "---" {
        let mut close_idx = None;
        for (j, line) in lines.iter().enumerate().skip(1) {
            if line.text.trim() == "---" || line.text.trim() == "..." {
                close_idx = Some(j);
                break;
            }
        }
        if let Some(end_idx) = close_idx {
            let mut fields = Vec::new();
            for line in &lines[1..end_idx] {
                if let Some((k, v)) = line.text.split_once(':') {
                    fields.push((k.trim().to_string(), v.trim().to_string()));
                }
            }
            blocks.push(DocBlock::FrontMatter {
                range: lines[0].start..lines[end_idx].end,
                fields,
            });
            i = end_idx + 1;
        }
    }

    while i < lines.len() {
        let line = &lines[i];
        let trimmed = line.text.trim();

        // Blank line
        if trimmed.is_empty() {
            blocks.push(DocBlock::BlankLine {
                range: line.start..line.end,
            });
            i += 1;
            continue;
        }

        // Fenced Code Block or Mermaid Block
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let fence_char = trimmed.chars().next().unwrap();
            let fence_len = trimmed.chars().take_while(|&c| c == fence_char).count();
            if fence_len >= 3 {
                let lang = trimmed[fence_len..].trim().split_whitespace().next().unwrap_or("").to_string();
                let start_byte = line.start;
                let code_start = if i + 1 < lines.len() {
                    lines[i + 1].start
                } else {
                    line.end
                };
                let mut end_idx = lines.len() - 1;
                let mut found_close = false;
                for (j, cand) in lines.iter().enumerate().skip(i + 1) {
                    let ct = cand.text.trim();
                    let cl = ct.chars().take_while(|&c| c == fence_char).count();
                    if cl >= fence_len && ct[cl..].trim().is_empty() {
                        end_idx = j;
                        found_close = true;
                        break;
                    }
                }
                let code_end = if found_close {
                    if end_idx > i + 1 {
                        lines[end_idx - 1].end
                    } else {
                        code_start
                    }
                } else {
                    lines[end_idx].end
                };
                let full_range = start_byte..lines[end_idx].end;
                let code_range = code_start..code_end.max(code_start);

                if lang.eq_ignore_ascii_case("mermaid") {
                    blocks.push(DocBlock::MermaidBlock {
                        range: full_range,
                        code_range,
                    });
                } else {
                    blocks.push(DocBlock::CodeFence {
                        range: full_range,
                        lang,
                        code_range,
                    });
                }
                i = end_idx + 1;
                continue;
            }
        }

        // Display Math Block $$ ... $$
        if trimmed.starts_with("$$") {
            let start_byte = line.start;
            // Single-line $$ expr $$
            if trimmed.len() > 4 && trimmed.ends_with("$$") {
                let lead = line.text.find("$$").unwrap() + 2;
                let tail = line.text.rfind("$$").unwrap();
                blocks.push(DocBlock::MathBlock {
                    range: start_byte..line.end,
                    latex_range: (line.start + lead)..(line.start + tail),
                });
                i += 1;
                continue;
            }
            // Multi-line $$ ... $$
            if trimmed == "$$" {
                let mut end_idx = None;
                for (j, cand) in lines.iter().enumerate().skip(i + 1) {
                    if cand.text.trim() == "$$" {
                        end_idx = Some(j);
                        break;
                    }
                }
                if let Some(close_j) = end_idx {
                    let latex_start = if i + 1 < close_j {
                        lines[i + 1].start
                    } else {
                        line.end
                    };
                    let latex_end = if close_j > i + 1 {
                        lines[close_j - 1].end
                    } else {
                        latex_start
                    };
                    blocks.push(DocBlock::MathBlock {
                        range: start_byte..lines[close_j].end,
                        latex_range: latex_start..latex_end.max(latex_start),
                    });
                    i = close_j + 1;
                    continue;
                }
            }
        }

        // [TOC]
        if trimmed.eq_ignore_ascii_case("[toc]") {
            blocks.push(DocBlock::Toc {
                range: line.start..line.end,
            });
            i += 1;
            continue;
        }

        // Heading # .. ######
        if trimmed.starts_with('#') {
            let hashes = trimmed.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&hashes) {
                let leading_ws = line.text.len() - line.text.trim_start().len();
                let after_hashes = leading_ws + hashes;
                if after_hashes < line.text.len()
                    && (line.text.as_bytes()[after_hashes] == b' '
                        || line.text.as_bytes()[after_hashes] == b'\t')
                {
                    let content_start = line.start + after_hashes + 1;
                    let level = hashes as u8;
                    heading_counters[hashes - 1] += 1;
                    for c in &mut heading_counters[hashes..] {
                        *c = 0;
                    }
                    let number_prefix = heading_counters[..hashes]
                        .iter()
                        .filter(|&&n| n > 0)
                        .map(|n| n.to_string())
                        .collect::<Vec<_>>()
                        .join(".")
                        + ".";

                    blocks.push(DocBlock::Heading {
                        range: line.start..line.end,
                        level,
                        content_range: content_start..line.end,
                        number_prefix,
                    });
                    i += 1;
                    continue;
                }
            }
        }

        // Horizontal rule
        if is_hr(trimmed) {
            blocks.push(DocBlock::HorizontalRule {
                range: line.start..line.end,
            });
            i += 1;
            continue;
        }

        // GFM Table (header row + separator row + body rows)
        if trimmed.contains('|') && i + 1 < lines.len() {
            if let Some(alignments) = parse_table_separator(lines[i + 1].text) {
                let col_count = alignments.len();
                let header = parse_table_row_cells(line, col_count);
                let start_byte = line.start;
                let mut end_idx = i + 1;
                let mut rows = Vec::new();
                let mut j = i + 2;
                while j < lines.len() {
                    let row_trim = lines[j].text.trim();
                    if row_trim.is_empty() || !row_trim.contains('|') {
                        break;
                    }
                    rows.push(parse_table_row_cells(&lines[j], col_count));
                    end_idx = j;
                    j += 1;
                }
                blocks.push(DocBlock::Table {
                    range: start_byte..lines[end_idx].end,
                    alignments,
                    header,
                    rows,
                });
                i = end_idx + 1;
                continue;
            }
        }

        // Blockquote or GitHub Callout Alert
        if trimmed.starts_with('>') {
            let start_byte = line.start;
            let mut end_idx = i;
            let mut quote_lines = Vec::new();
            let mut j = i;
            while j < lines.len() && lines[j].text.trim_start().starts_with('>') {
                let l = &lines[j];
                let gt_pos = l.text.find('>').unwrap();
                let mut content_start = gt_pos + 1;
                if l.text.as_bytes().get(content_start) == Some(&b' ') {
                    content_start += 1;
                }
                quote_lines.push((l.start + content_start)..l.end);
                end_idx = j;
                j += 1;
            }

            let first_content = &doc[quote_lines[0].clone()];
            if let Some(kind) = AlertKind::from_marker(first_content) {
                let body_lines = if quote_lines.len() > 1 {
                    quote_lines[1..].to_vec()
                } else {
                    Vec::new()
                };
                blocks.push(DocBlock::Alert {
                    range: start_byte..lines[end_idx].end,
                    kind,
                    body_lines,
                });
            } else {
                blocks.push(DocBlock::Blockquote {
                    range: start_byte..lines[end_idx].end,
                    lines: quote_lines,
                });
            }
            i = end_idx + 1;
            continue;
        }

        // Standalone Image Block
        if let Some((alt, url)) = parse_standalone_image(line.text) {
            blocks.push(DocBlock::ImageBlock {
                range: line.start..line.end,
                alt,
                url,
            });
            i += 1;
            continue;
        }

        // List Item (Task / Bullet / Ordered)
        let indent_bytes = line.text.len() - line.text.trim_start().len();
        let after_indent = &line.text[indent_bytes..];
        let indent_level = indent_bytes / 2;

        // Task list: - [ ] / - [x] / * [ ] / + [X]
        if after_indent.starts_with("- [ ] ")
            || after_indent.starts_with("- [x] ")
            || after_indent.starts_with("- [X] ")
            || after_indent.starts_with("* [ ] ")
            || after_indent.starts_with("* [x] ")
            || after_indent.starts_with("* [X] ")
        {
            let check_char = after_indent.as_bytes()[3];
            let checked = check_char == b'x' || check_char == b'X';
            let check_byte = line.start + indent_bytes + 3;
            let content_start = line.start + indent_bytes + 6;
            blocks.push(DocBlock::ListItem {
                range: line.start..line.end,
                kind: ListKind::Task {
                    checked,
                    check_byte,
                },
                indent: indent_level,
                content_range: content_start..line.end,
            });
            i += 1;
            continue;
        }

        // Bullet list: - / * / +
        if after_indent.starts_with("- ")
            || after_indent.starts_with("* ")
            || after_indent.starts_with("+ ")
        {
            let content_start = line.start + indent_bytes + 2;
            blocks.push(DocBlock::ListItem {
                range: line.start..line.end,
                kind: ListKind::Bullet,
                indent: indent_level,
                content_range: content_start..line.end,
            });
            i += 1;
            continue;
        }

        // Ordered list: 1. / 2)
        let digits = after_indent.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0
            && after_indent.len() > digits + 1
            && (after_indent.as_bytes()[digits] == b'.' || after_indent.as_bytes()[digits] == b')')
            && after_indent.as_bytes()[digits + 1] == b' '
        {
            let num = after_indent[..digits].parse::<usize>().unwrap_or(1);
            let content_start = line.start + indent_bytes + digits + 2;
            blocks.push(DocBlock::ListItem {
                range: line.start..line.end,
                kind: ListKind::Ordered(num),
                indent: indent_level,
                content_range: content_start..line.end,
            });
            i += 1;
            continue;
        }

        // Regular paragraph line (each line kept as its own block for razor-sharp 1:1 editing)
        blocks.push(DocBlock::Paragraph {
            range: line.start..line.end,
        });
        i += 1;
    }

    if blocks.is_empty() {
        blocks.push(DocBlock::BlankLine { range: 0..0 });
    }

    blocks
}

/// Inline Markdown styling flags for rich text runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub highlight: bool,
    pub code: bool,
    pub math: bool,
    pub link_url: Option<String>,
    pub is_syntax_marker: bool,
}

#[derive(Debug, Clone)]
pub struct InlineSegment {
    pub raw_range: Range<usize>,
    pub style: InlineStyle,
    pub visible_when_inactive: bool,
}

/// Parses inline Markdown syntax within a single line/slice, producing contiguous segments
/// covering `0..text.len()`.
pub fn parse_inline_segments(text: &str) -> Vec<InlineSegment> {
    let mut segs = Vec::new();
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut plain_start = 0usize;

    let flush_plain = |segs: &mut Vec<InlineSegment>, start: usize, end: usize| {
        if start < end {
            segs.push(InlineSegment {
                raw_range: start..end,
                style: InlineStyle::default(),
                visible_when_inactive: true,
            });
        }
    };

    while i < len {
        // Escaped char
        if bytes[i] == b'\\' && i + 1 < len {
            i += 2;
            continue;
        }

        // Inline code: one or more backticks
        if bytes[i] == b'`' {
            let tick_count = bytes[i..].iter().take_while(|&&b| b == b'`').count();
            let search_from = i + tick_count;
            let mut close_pos = None;
            let mut j = search_from;
            while j < len {
                if bytes[j] == b'`' {
                    let run = bytes[j..].iter().take_while(|&&b| b == b'`').count();
                    if run == tick_count {
                        close_pos = Some(j);
                        break;
                    }
                    j += run;
                } else {
                    j += 1;
                }
            }
            if let Some(close) = close_pos {
                flush_plain(&mut segs, plain_start, i);
                segs.push(InlineSegment {
                    raw_range: i..search_from,
                    style: InlineStyle {
                        is_syntax_marker: true,
                        ..Default::default()
                    },
                    visible_when_inactive: false,
                });
                segs.push(InlineSegment {
                    raw_range: search_from..close,
                    style: InlineStyle {
                        code: true,
                        ..Default::default()
                    },
                    visible_when_inactive: true,
                });
                segs.push(InlineSegment {
                    raw_range: close..(close + tick_count),
                    style: InlineStyle {
                        is_syntax_marker: true,
                        ..Default::default()
                    },
                    visible_when_inactive: false,
                });
                i = close + tick_count;
                plain_start = i;
                continue;
            }
        }

        // Inline math: $...$
        if bytes[i] == b'$' && (i + 1 >= len || bytes[i + 1] != b'$') {
            if let Some(rel_close) = text[i + 1..].find('$') {
                let close = i + 1 + rel_close;
                if close > i + 1 {
                    flush_plain(&mut segs, plain_start, i);
                    segs.push(InlineSegment {
                        raw_range: i..(i + 1),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    segs.push(InlineSegment {
                        raw_range: (i + 1)..close,
                        style: InlineStyle {
                            math: true,
                            italic: true,
                            ..Default::default()
                        },
                        visible_when_inactive: true,
                    });
                    segs.push(InlineSegment {
                        raw_range: close..(close + 1),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    i = close + 1;
                    plain_start = i;
                    continue;
                }
            }
        }

        // Bold + Italic ***...***
        if text[i..].starts_with("***") {
            if let Some(rel_close) = text[i + 3..].find("***") {
                let close = i + 3 + rel_close;
                if close > i + 3 {
                    flush_plain(&mut segs, plain_start, i);
                    segs.push(InlineSegment {
                        raw_range: i..(i + 3),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    segs.push(InlineSegment {
                        raw_range: (i + 3)..close,
                        style: InlineStyle {
                            bold: true,
                            italic: true,
                            ..Default::default()
                        },
                        visible_when_inactive: true,
                    });
                    segs.push(InlineSegment {
                        raw_range: close..(close + 3),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    i = close + 3;
                    plain_start = i;
                    continue;
                }
            }
        }

        // Bold **...** or __...__
        if text[i..].starts_with("**") || text[i..].starts_with("__") {
            let delim = &text[i..i + 2];
            if let Some(rel_close) = text[i + 2..].find(delim) {
                let close = i + 2 + rel_close;
                if close > i + 2 {
                    flush_plain(&mut segs, plain_start, i);
                    segs.push(InlineSegment {
                        raw_range: i..(i + 2),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    segs.push(InlineSegment {
                        raw_range: (i + 2)..close,
                        style: InlineStyle {
                            bold: true,
                            ..Default::default()
                        },
                        visible_when_inactive: true,
                    });
                    segs.push(InlineSegment {
                        raw_range: close..(close + 2),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    i = close + 2;
                    plain_start = i;
                    continue;
                }
            }
        }

        // Strikethrough ~~...~~
        if text[i..].starts_with("~~") {
            if let Some(rel_close) = text[i + 2..].find("~~") {
                let close = i + 2 + rel_close;
                if close > i + 2 {
                    flush_plain(&mut segs, plain_start, i);
                    segs.push(InlineSegment {
                        raw_range: i..(i + 2),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    segs.push(InlineSegment {
                        raw_range: (i + 2)..close,
                        style: InlineStyle {
                            strikethrough: true,
                            ..Default::default()
                        },
                        visible_when_inactive: true,
                    });
                    segs.push(InlineSegment {
                        raw_range: close..(close + 2),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    i = close + 2;
                    plain_start = i;
                    continue;
                }
            }
        }

        // Highlight ==...==
        if text[i..].starts_with("==") {
            if let Some(rel_close) = text[i + 2..].find("==") {
                let close = i + 2 + rel_close;
                if close > i + 2 {
                    flush_plain(&mut segs, plain_start, i);
                    segs.push(InlineSegment {
                        raw_range: i..(i + 2),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    segs.push(InlineSegment {
                        raw_range: (i + 2)..close,
                        style: InlineStyle {
                            highlight: true,
                            ..Default::default()
                        },
                        visible_when_inactive: true,
                    });
                    segs.push(InlineSegment {
                        raw_range: close..(close + 2),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    i = close + 2;
                    plain_start = i;
                    continue;
                }
            }
        }

        // Underline <u>...</u>
        if text[i..].starts_with("<u>") {
            if let Some(rel_close) = text[i + 3..].find("</u>") {
                let close = i + 3 + rel_close;
                flush_plain(&mut segs, plain_start, i);
                segs.push(InlineSegment {
                    raw_range: i..(i + 3),
                    style: InlineStyle {
                        is_syntax_marker: true,
                        ..Default::default()
                    },
                    visible_when_inactive: false,
                });
                segs.push(InlineSegment {
                    raw_range: (i + 3)..close,
                    style: InlineStyle {
                        underline: true,
                        ..Default::default()
                    },
                    visible_when_inactive: true,
                });
                segs.push(InlineSegment {
                    raw_range: close..(close + 4),
                    style: InlineStyle {
                        is_syntax_marker: true,
                        ..Default::default()
                    },
                    visible_when_inactive: false,
                });
                i = close + 4;
                plain_start = i;
                continue;
            }
        }

        // Italic *...*
        if bytes[i] == b'*' && (i + 1 >= len || bytes[i + 1] != b'*') {
            if let Some(rel_close) = text[i + 1..].find('*') {
                let close = i + 1 + rel_close;
                if close > i + 1 && !text[i + 1..close].starts_with(' ') {
                    flush_plain(&mut segs, plain_start, i);
                    segs.push(InlineSegment {
                        raw_range: i..(i + 1),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    segs.push(InlineSegment {
                        raw_range: (i + 1)..close,
                        style: InlineStyle {
                            italic: true,
                            ..Default::default()
                        },
                        visible_when_inactive: true,
                    });
                    segs.push(InlineSegment {
                        raw_range: close..(close + 1),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    i = close + 1;
                    plain_start = i;
                    continue;
                }
            }
        }

        // Hyperlink [label](url)
        if bytes[i] == b'[' {
            if let Some(rel_mid) = text[i + 1..].find("](") {
                let mid = i + 1 + rel_mid;
                if let Some(rel_end) = text[mid + 2..].find(')') {
                    let end = mid + 2 + rel_end;
                    let url = text[mid + 2..end].trim().to_string();
                    flush_plain(&mut segs, plain_start, i);
                    segs.push(InlineSegment {
                        raw_range: i..(i + 1),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    segs.push(InlineSegment {
                        raw_range: (i + 1)..mid,
                        style: InlineStyle {
                            underline: true,
                            link_url: Some(url),
                            ..Default::default()
                        },
                        visible_when_inactive: true,
                    });
                    segs.push(InlineSegment {
                        raw_range: mid..(end + 1),
                        style: InlineStyle {
                            is_syntax_marker: true,
                            ..Default::default()
                        },
                        visible_when_inactive: false,
                    });
                    i = end + 1;
                    plain_start = i;
                    continue;
                }
            }
        }

        // Advance one UTF-8 char
        let ch_len = text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        i += ch_len;
    }

    flush_plain(&mut segs, plain_start, len);
    segs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_semantic_blocks() {
        let md = crate::core::welcome::WELCOME_DOC_CONTENT;
        let blocks = parse_blocks(md);
        assert!(blocks.iter().any(|b| matches!(b, DocBlock::FrontMatter { .. })));
        assert!(blocks.iter().any(|b| matches!(b, DocBlock::Heading { level: 1, .. })));
        assert!(blocks.iter().any(|b| matches!(b, DocBlock::Alert { kind: AlertKind::Tip, .. })));
        assert!(blocks.iter().any(|b| matches!(b, DocBlock::Toc { .. })));
        assert!(blocks.iter().any(|b| matches!(b, DocBlock::Table { .. })));
        assert!(blocks.iter().any(|b| matches!(b, DocBlock::MathBlock { .. })));
        assert!(blocks.iter().any(|b| matches!(b, DocBlock::CodeFence { .. })));
        assert!(blocks.iter().any(|b| matches!(b, DocBlock::MermaidBlock { .. })));
        assert!(blocks.iter().any(|b| matches!(b, DocBlock::HorizontalRule { .. })));
    }

    #[test]
    fn parses_inline_formatting_and_links() {
        let line = "Hello **bold** and *italic* and `code` and [link](https://example.com)";
        let segs = parse_inline_segments(line);
        assert!(segs.iter().any(|s| s.style.bold && &line[s.raw_range.clone()] == "bold"));
        assert!(segs.iter().any(|s| s.style.italic && &line[s.raw_range.clone()] == "italic"));
        assert!(segs.iter().any(|s| s.style.code && &line[s.raw_range.clone()] == "code"));
        assert!(segs.iter().any(|s| s.style.link_url.as_deref() == Some("https://example.com")));
    }
}
