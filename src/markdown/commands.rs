use std::ops::Range;

/// Returns `(line_start, line_end)` (UTF-8 byte offsets, excluding trailing `\n`) for `offset`.
pub fn line_bounds_at(text: &str, offset: usize) -> (usize, usize) {
    let offset = clamp_char_boundary(text, offset);
    let start = text[..offset].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = text[offset..]
        .find('\n')
        .map(|i| offset + i)
        .unwrap_or(text.len());
    (start, end)
}

pub fn clamp_char_boundary(text: &str, mut idx: usize) -> usize {
    idx = idx.min(text.len());
    while idx > 0 && !text.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

/// Returns `(1-based line, 1-based column in chars)` for a UTF-8 byte offset.
pub fn line_col_at(text: &str, offset: usize) -> (usize, usize) {
    let offset = clamp_char_boundary(text, offset);
    let prefix = &text[..offset];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let line_start = prefix.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let col = text[line_start..offset].chars().count() + 1;
    (line, col)
}

/// Returns the UTF-8 byte offset of the start of a 1-based line number.
pub fn offset_for_line(text: &str, target_line: usize) -> usize {
    if target_line <= 1 {
        return 0;
    }
    let mut current = 1usize;
    for (idx, b) in text.bytes().enumerate() {
        if b == b'\n' {
            current += 1;
            if current == target_line {
                return (idx + 1).min(text.len());
            }
        }
    }
    text.len()
}

/// Wrap or unwrap the current selection with `before` and `after` (e.g. `**` / `**`).
pub fn toggle_inline_wrap(
    text: &str,
    selection: Range<usize>,
    before: &str,
    after: &str,
    placeholder: &str,
) -> (String, Range<usize>) {
    let start = clamp_char_boundary(text, selection.start);
    let end = clamp_char_boundary(text, selection.end);
    let selected = &text[start..end];

    // Already wrapped outside selection?
    if start >= before.len()
        && end + after.len() <= text.len()
        && &text[start - before.len()..start] == before
        && &text[end..end + after.len()] == after
    {
        let mut out = String::with_capacity(text.len() - before.len() - after.len());
        out.push_str(&text[..start - before.len()]);
        out.push_str(selected);
        out.push_str(&text[end + after.len()..]);
        let new_start = start - before.len();
        return (out, new_start..(new_start + selected.len()));
    }

    // Already wrapped inside selection?
    if selected.len() >= before.len() + after.len()
        && selected.starts_with(before)
        && selected.ends_with(after)
    {
        let inner = &selected[before.len()..selected.len() - after.len()];
        let mut out = String::with_capacity(text.len() - before.len() - after.len());
        out.push_str(&text[..start]);
        out.push_str(inner);
        out.push_str(&text[end..]);
        return (out, start..(start + inner.len()));
    }

    let inner = if selected.is_empty() {
        placeholder
    } else {
        selected
    };
    let mut out = String::with_capacity(text.len() + before.len() + after.len() + inner.len());
    out.push_str(&text[..start]);
    out.push_str(before);
    out.push_str(inner);
    out.push_str(after);
    out.push_str(&text[end..]);
    let new_start = start + before.len();
    (out, new_start..(new_start + inner.len()))
}

/// Set heading level (`1..=6`), or `0` to convert back to a normal paragraph.
pub fn set_heading_level(text: &str, cursor: usize, level: u8) -> (String, Range<usize>) {
    let (line_start, line_end) = line_bounds_at(text, cursor);
    let line = &text[line_start..line_end];
    let trimmed = line.trim_start();
    let existing_hashes = trimmed.chars().take_while(|&c| c == '#').count();
    let stripped = if existing_hashes > 0
        && existing_hashes <= 6
        && trimmed.as_bytes().get(existing_hashes) == Some(&b' ')
    {
        &trimmed[existing_hashes + 1..]
    } else {
        line
    };

    let replacement = if level == 0 || (level as usize == existing_hashes && existing_hashes > 0) {
        stripped.to_string()
    } else {
        format!("{} {}", "#".repeat(level as usize), stripped)
    };

    let mut out = String::with_capacity(text.len() + 8);
    out.push_str(&text[..line_start]);
    out.push_str(&replacement);
    out.push_str(&text[line_end..]);
    let new_cursor = line_start + replacement.len();
    (out, new_cursor..new_cursor)
}

/// Toggle a line prefix such as `- `, `1. `, `- [ ] `, `> `.
pub fn toggle_line_prefix(text: &str, cursor: usize, prefix: &str) -> (String, Range<usize>) {
    let (line_start, line_end) = line_bounds_at(text, cursor);
    let line = &text[line_start..line_end];

    let replacement = if let Some(rest) = line.strip_prefix(prefix) {
        rest.to_string()
    } else {
        format!("{}{}", prefix, line)
    };

    let mut out = String::with_capacity(text.len() + prefix.len());
    out.push_str(&text[..line_start]);
    out.push_str(&replacement);
    out.push_str(&text[line_end..]);
    let new_cursor = line_start + replacement.len();
    (out, new_cursor..new_cursor)
}

/// Insert a Markdown block snippet cleanly on its own paragraph boundary.
pub fn insert_block_snippet(
    text: &str,
    cursor: usize,
    snippet: &str,
    cursor_offset_in_snippet: usize,
) -> (String, Range<usize>) {
    let (_, line_end) = line_bounds_at(text, cursor);
    let prefix = if line_end == 0 {
        ""
    } else if text[..line_end].ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    let suffix = if line_end < text.len() { "\n" } else { "" };

    let mut out = String::with_capacity(text.len() + snippet.len() + 4);
    out.push_str(&text[..line_end]);
    out.push_str(prefix);
    let insert_start = out.len();
    out.push_str(snippet);
    out.push_str(suffix);
    out.push_str(&text[line_end..]);

    let pos = (insert_start + cursor_offset_in_snippet).min(out.len());
    (out, pos..pos)
}

/// Smart Enter: continues bullet, ordered, task, and blockquote lines, or exits empty list items.
pub fn smart_enter(text: &str, selection: Range<usize>) -> (String, Range<usize>) {
    let start = clamp_char_boundary(text, selection.start);
    let end = clamp_char_boundary(text, selection.end);
    let (line_start, line_end) = line_bounds_at(text, start);
    let line = &text[line_start..line_end];
    let indent_len = line.len() - line.trim_start().len();
    let indent = &line[..indent_len];
    let after = &line[indent_len..];

    // Check if cursor is at the end of a list item with no content -> exit list
    let list_continuation: Option<String> = if let Some(rest) = after
        .strip_prefix("- [ ] ")
        .or_else(|| after.strip_prefix("- [x] "))
        .or_else(|| after.strip_prefix("- [X] "))
    {
        if rest.trim().is_empty() && start == end {
            return clear_line_prefix(text, line_start, line_end);
        }
        Some(format!("{}- [ ] ", indent))
    } else if let Some(rest) = after
        .strip_prefix("- ")
        .or_else(|| after.strip_prefix("* "))
        .or_else(|| after.strip_prefix("+ "))
    {
        if rest.trim().is_empty() && start == end {
            return clear_line_prefix(text, line_start, line_end);
        }
        let bullet = &after[..2];
        Some(format!("{}{}", indent, bullet))
    } else if let Some(rest) = after.strip_prefix("> ") {
        if rest.trim().is_empty() && start == end {
            return clear_line_prefix(text, line_start, line_end);
        }
        Some(format!("{}> ", indent))
    } else {
        let digits = after.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0
            && after.len() >= digits + 2
            && after.as_bytes()[digits] == b'.'
            && after.as_bytes()[digits + 1] == b' '
        {
            let rest = &after[digits + 2..];
            if rest.trim().is_empty() && start == end {
                return clear_line_prefix(text, line_start, line_end);
            }
            let next_num = after[..digits].parse::<usize>().unwrap_or(1) + 1;
            Some(format!("{}{}. ", indent, next_num))
        } else {
            None
        }
    };

    let insert = match list_continuation {
        Some(cont) if start > line_start + indent_len => format!("\n{}", cont),
        _ => "\n".to_string(),
    };

    let mut out = String::with_capacity(text.len() + insert.len());
    out.push_str(&text[..start]);
    out.push_str(&insert);
    out.push_str(&text[end..]);
    let pos = start + insert.len();
    (out, pos..pos)
}

fn clear_line_prefix(text: &str, line_start: usize, line_end: usize) -> (String, Range<usize>) {
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..line_start]);
    out.push_str(&text[line_end..]);
    (out, line_start..line_start)
}

/// Toggle task checkbox byte between `' '` and `'x'`.
pub fn toggle_task_checkbox(text: &str, check_byte: usize) -> Option<String> {
    let b = *text.as_bytes().get(check_byte)?;
    let replacement = if b == b'x' || b == b'X' { " " } else { "x" };
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..check_byte]);
    out.push_str(replacement);
    out.push_str(&text[check_byte + 1..]);
    Some(out)
}

/// Move the current line up or down by one line (`Alt+Up` / `Alt+Down`).
pub fn move_line(text: &str, cursor: usize, up: bool) -> (String, Range<usize>) {
    let (line_start, line_end) = line_bounds_at(text, cursor);
    let col_offset = cursor.saturating_sub(line_start);

    if up {
        if line_start == 0 {
            return (text.to_string(), cursor..cursor);
        }
        let prev_end = line_start - 1;
        let prev_start = text[..prev_end].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let prev_line = &text[prev_start..prev_end];
        let curr_line = &text[line_start..line_end];

        let mut out = String::with_capacity(text.len());
        out.push_str(&text[..prev_start]);
        out.push_str(curr_line);
        out.push('\n');
        out.push_str(prev_line);
        out.push_str(&text[line_end..]);
        let new_cursor = prev_start + col_offset.min(curr_line.len());
        (out, new_cursor..new_cursor)
    } else {
        if line_end >= text.len() {
            return (text.to_string(), cursor..cursor);
        }
        let next_start = line_end + 1;
        let next_end = text[next_start..]
            .find('\n')
            .map(|i| next_start + i)
            .unwrap_or(text.len());
        let curr_line = &text[line_start..line_end];
        let next_line = &text[next_start..next_end];

        let mut out = String::with_capacity(text.len());
        out.push_str(&text[..line_start]);
        out.push_str(next_line);
        out.push('\n');
        out.push_str(curr_line);
        out.push_str(&text[next_end..]);
        let new_cursor = line_start + next_line.len() + 1 + col_offset.min(curr_line.len());
        (out, new_cursor..new_cursor)
    }
}

/// Insert a space between CJK characters and Latin letters/digits (skipping fenced code blocks).
pub fn add_cjk_latin_spacing(text: &str) -> String {
    let is_cjk = |c: char| {
        matches!(
            c as u32,
            0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0x3040..=0x30FF | 0xAC00..=0xD7AF
        )
    };
    let is_latin_num = |c: char| c.is_ascii_alphanumeric();

    let mut out = String::with_capacity(text.len() + 32);
    let mut in_fence = false;
    for (idx, line) in text.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            out.push_str(line);
            continue;
        }
        if in_fence {
            out.push_str(line);
            continue;
        }
        let mut prev: Option<char> = None;
        for ch in line.chars() {
            if let Some(p) = prev
                && ((is_cjk(p) && is_latin_num(ch)) || (is_latin_num(p) && is_cjk(ch)))
            {
                out.push(' ');
            }
            out.push(ch);
            prev = Some(ch);
        }
    }
    out
}

/// Auto-pair closing delimiter for typed character when enabled in settings.
pub fn closing_pair_for(ch: &str, auto_md: bool, auto_brackets: bool) -> Option<&'static str> {
    if auto_brackets {
        match ch {
            "(" => return Some(")"),
            "[" => return Some("]"),
            "{" => return Some("}"),
            "\"" => return Some("\""),
            "（" => return Some("）"),
            "「" => return Some("」"),
            "【" => return Some("】"),
            "《" => return Some("》"),
            _ => {}
        }
    }
    if auto_md {
        match ch {
            "*" => return Some("*"),
            "`" => return Some("`"),
            "$" => return Some("$"),
            "~" => return Some("~"),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_bold_and_headings_cleanly() {
        let (out, sel) = toggle_inline_wrap("hello world", 6..11, "**", "**", "bold");
        assert_eq!(out, "hello **world**");
        assert_eq!(sel, 8..13);
        let (unwrapped, sel2) = toggle_inline_wrap(&out, sel, "**", "**", "bold");
        assert_eq!(unwrapped, "hello world");
        assert_eq!(sel2, 6..11);

        let (h1, _) = set_heading_level("Title", 2, 1);
        assert_eq!(h1, "# Title");
        let (p, _) = set_heading_level(&h1, 3, 1);
        assert_eq!(p, "Title");
    }

    #[test]
    fn adds_cjk_spacing_ignoring_code_blocks() {
        let input = "使用Rust编写\n```\n使用Rust\n```\n支持Markdown语法";
        let out = add_cjk_latin_spacing(input);
        assert_eq!(out, "使用 Rust 编写\n```\n使用Rust\n```\n支持 Markdown 语法");
    }
}
