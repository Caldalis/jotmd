use regex::RegexBuilder;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

use crate::fs_ops::is_markdown_path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchMatch {
    pub line: usize,
    pub column: usize,
    pub length: usize,
    pub line_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchFileResult {
    pub path: String,
    pub relative_path: String,
    pub file_name: String,
    pub matches: Vec<SearchMatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickOpenFile {
    pub path: String,
    pub relative_path: String,
    pub name: String,
    pub modified: u64,
}

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    ".svn",
    ".hg",
    "__pycache__",
    "dist",
];

fn should_visit(entry: &walkdir::DirEntry, show_hidden: bool) -> bool {
    let name = entry.file_name().to_string_lossy();
    if entry.depth() == 0 {
        return true;
    }
    if SKIP_DIRS.contains(&name.as_ref()) {
        return false;
    }
    if !show_hidden && name.starts_with('.') {
        return false;
    }
    true
}

pub fn search_workspace(
    root: &Path,
    query: &str,
    case_sensitive: bool,
    use_regex: bool,
    whole_word: bool,
    show_hidden: bool,
    max_files: usize,
) -> Result<Vec<SearchFileResult>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let pattern = if use_regex {
        if whole_word {
            format!(r"\b(?:{})\b", trimmed)
        } else {
            trimmed.to_string()
        }
    } else {
        let escaped = regex::escape(trimmed);
        if whole_word {
            format!(r"\b{}\b", escaped)
        } else {
            escaped
        }
    };

    let re = RegexBuilder::new(&pattern)
        .case_insensitive(!case_sensitive)
        .build()
        .map_err(|e| format!("Invalid search pattern: {}", e))?;

    let mut results = Vec::new();

    for entry in WalkDir::new(root)
        .max_depth(12)
        .into_iter()
        .filter_entry(|e| should_visit(e, show_hidden))
        .flatten()
    {
        if results.len() >= max_files {
            break;
        }
        let path = entry.path();
        if !path.is_file() || !is_markdown_path(path) {
            continue;
        }
        // Skip very large files (> 5 MB) to preserve ultra-low memory
        if let Ok(meta) = entry.metadata() {
            if meta.len() > 5 * 1024 * 1024 {
                continue;
            }
        }
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };

        let mut matches = Vec::new();
        for (idx, line) in content.lines().enumerate() {
            if let Some(m) = re.find(line) {
                let col_chars = line[..m.start()].chars().count();
                let len_chars = m.as_str().chars().count();
                let preview: String = line.chars().take(240).collect();
                matches.push(SearchMatch {
                    line: idx + 1,
                    column: col_chars,
                    length: len_chars,
                    line_text: preview,
                });
                if matches.len() >= 50 {
                    break;
                }
            }
        }

        if !matches.is_empty() {
            let relative_path = path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| path.to_string_lossy().to_string());
            let file_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            results.push(SearchFileResult {
                path: path.to_string_lossy().to_string(),
                relative_path,
                file_name,
                matches,
            });
        }
    }

    Ok(results)
}

pub fn list_workspace_files(root: &Path, show_hidden: bool) -> Result<Vec<QuickOpenFile>, String> {
    let mut files = Vec::new();
    for entry in WalkDir::new(root)
        .max_depth(12)
        .into_iter()
        .filter_entry(|e| should_visit(e, show_hidden))
        .flatten()
    {
        let path = entry.path();
        if !path.is_file() || !is_markdown_path(path) {
            continue;
        }
        let modified = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let relative_path = path
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| path.to_string_lossy().to_string());
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        files.push(QuickOpenFile {
            path: path.to_string_lossy().to_string(),
            relative_path,
            name,
            modified,
        });
        if files.len() >= 5000 {
            break;
        }
    }
    files.sort_by(|a, b| b.modified.cmp(&a.modified));
    Ok(files)
}
