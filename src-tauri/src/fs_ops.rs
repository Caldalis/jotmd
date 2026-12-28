use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileNode {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_markdown: bool,
    pub modified: u64,
    pub size: u64,
    pub children: Option<Vec<FileNode>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadFileResult {
    pub path: String,
    pub name: String,
    pub content: String,
    pub line_ending: String,
    pub size: u64,
    pub modified: u64,
}

const IGNORED_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    ".svn",
    ".hg",
    "__pycache__",
    ".DS_Store",
];

pub fn is_markdown_path(path: &Path) -> bool {
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => matches!(
            ext.to_ascii_lowercase().as_str(),
            "md" | "markdown" | "mdown" | "mkd" | "mkdn" | "mdwn" | "mmd" | "txt"
        ),
        None => false,
    }
}

fn file_mtime(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn build_file_tree(
    root: &Path,
    show_hidden: bool,
    sort_by: &str,
    sort_dir: &str,
    max_depth: usize,
) -> Result<Vec<FileNode>, String> {
    if !root.exists() || !root.is_dir() {
        return Err(format!("Directory does not exist: {}", root.display()));
    }
    read_dir_recursive(root, show_hidden, sort_by, sort_dir, 0, max_depth)
}

fn read_dir_recursive(
    dir: &Path,
    show_hidden: bool,
    sort_by: &str,
    sort_dir: &str,
    depth: usize,
    max_depth: usize,
) -> Result<Vec<FileNode>, String> {
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    let mut nodes = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        if IGNORED_DIRS.contains(&name.as_str()) {
            continue;
        }
        if !show_hidden && name.starts_with('.') {
            continue;
        }

        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_dir = meta.is_dir();
        let modified = file_mtime(&meta);
        let size = if is_dir { 0 } else { meta.len() };

        let children = if is_dir && depth < max_depth {
            Some(
                read_dir_recursive(&path, show_hidden, sort_by, sort_dir, depth + 1, max_depth)
                    .unwrap_or_default(),
            )
        } else if is_dir {
            Some(Vec::new())
        } else {
            None
        };

        nodes.push(FileNode {
            name,
            path: path.to_string_lossy().to_string(),
            is_dir,
            is_markdown: !is_dir && is_markdown_path(&path),
            modified,
            size,
            children,
        });
    }

    let desc = sort_dir.eq_ignore_ascii_case("desc");
    nodes.sort_by(|a, b| {
        // Folders always appear before files in the tree
        match (a.is_dir, b.is_dir) {
            (true, false) => return std::cmp::Ordering::Less,
            (false, true) => return std::cmp::Ordering::Greater,
            _ => {}
        }
        let ord = if sort_by == "modified" {
            a.modified.cmp(&b.modified)
        } else {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        };
        if desc {
            ord.reverse()
        } else {
            ord
        }
    });

    Ok(nodes)
}

pub fn read_text_file(path_str: &str) -> Result<ReadFileResult, String> {
    let path = PathBuf::from(path_str);
    let bytes = fs::read(&path).map_err(|e| format!("Failed to read {}: {}", path_str, e))?;
    let raw = String::from_utf8(bytes)
        .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());

    let line_ending = if raw.contains("\r\n") { "crlf" } else { "lf" };
    let normalized = raw.replace("\r\n", "\n");
    let meta = fs::metadata(&path).map_err(|e| e.to_string())?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "Untitled.md".to_string());

    Ok(ReadFileResult {
        path: path.to_string_lossy().to_string(),
        name,
        content: normalized,
        line_ending: line_ending.to_string(),
        size: meta.len(),
        modified: file_mtime(&meta),
    })
}

pub fn write_text_file_atomic(
    path_str: &str,
    content: &str,
    line_ending: &str,
    insert_final_newline: bool,
) -> Result<u64, String> {
    let path = PathBuf::from(path_str);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let mut text = content.replace("\r\n", "\n");
    if insert_final_newline && !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    if line_ending.eq_ignore_ascii_case("crlf") {
        text = text.replace('\n', "\r\n");
    }

    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "doc".to_string());
    let tmp_path = path.with_file_name(format!(".{}.jotmd.tmp", file_name));
    fs::write(&tmp_path, text.as_bytes()).map_err(|e| e.to_string())?;
    fs::rename(&tmp_path, &path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        e.to_string()
    })?;

    let meta = fs::metadata(&path).map_err(|e| e.to_string())?;
    Ok(file_mtime(&meta))
}

pub fn create_file(dir_str: &str, file_name: &str, initial_content: &str) -> Result<String, String> {
    let mut target = PathBuf::from(dir_str).join(file_name);
    if target.extension().is_none() {
        target.set_extension("md");
    }
    if target.exists() {
        return Err(format!("File already exists: {}", target.display()));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&target, initial_content.as_bytes()).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().to_string())
}

pub fn create_directory(dir_str: &str, folder_name: &str) -> Result<String, String> {
    let target = PathBuf::from(dir_str).join(folder_name);
    if target.exists() {
        return Err(format!("Folder already exists: {}", target.display()));
    }
    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().to_string())
}

pub fn rename_path(old_path: &str, new_name: &str) -> Result<String, String> {
    let src = PathBuf::from(old_path);
    let parent = src
        .parent()
        .ok_or_else(|| "Cannot determine parent directory".to_string())?;
    let dst = parent.join(new_name);
    if dst.exists() && dst != src {
        return Err(format!("Target already exists: {}", dst.display()));
    }
    fs::rename(&src, &dst).map_err(|e| e.to_string())?;
    Ok(dst.to_string_lossy().to_string())
}

pub fn duplicate_file(path_str: &str) -> Result<String, String> {
    let src = PathBuf::from(path_str);
    let parent = src
        .parent()
        .ok_or_else(|| "Cannot determine parent directory".to_string())?;
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Untitled".to_string());
    let ext = src
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();

    let mut idx = 1;
    let mut dst = parent.join(format!("{} copy{}", stem, ext));
    while dst.exists() {
        idx += 1;
        dst = parent.join(format!("{} copy {}{}", stem, idx, ext));
    }
    fs::copy(&src, &dst).map_err(|e| e.to_string())?;
    Ok(dst.to_string_lossy().to_string())
}

pub fn delete_to_trash(path_str: &str) -> Result<(), String> {
    trash::delete(path_str).map_err(|e| e.to_string())
}

pub fn reveal_in_file_manager(path_str: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-R", path_str])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .args(["/select,", path_str])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        let p = Path::new(path_str);
        let dir = if p.is_dir() {
            p
        } else {
            p.parent().unwrap_or(p)
        };
        Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn save_pasted_image(
    doc_path: Option<&str>,
    assets_folder: &str,
    base64_data: &str,
    extension: &str,
) -> Result<String, String> {
    let raw_b64 = base64_data
        .split(',')
        .last()
        .unwrap_or(base64_data)
        .trim();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(raw_b64)
        .map_err(|e| format!("Invalid image base64: {}", e))?;

    let ext = extension
        .trim_start_matches('.')
        .to_ascii_lowercase();
    let ext = if ext.is_empty() { "png" } else { &ext };
    let ts = chrono::Local::now().format("%Y%m%d-%H%M%S-%3f");
    let filename = format!("image-{}.{}", ts, ext);

    let base_dir = doc_path
        .and_then(|p| Path::new(p).parent().map(Path::to_path_buf))
        .unwrap_or_else(|| crate::settings::config_dir().join("images"));

    let clean_folder = assets_folder.trim().trim_start_matches("./");
    let folder_name = if clean_folder.is_empty() {
        "assets"
    } else {
        clean_folder
    };
    let target_dir = base_dir.join(folder_name);
    fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;

    let target_file = target_dir.join(&filename);
    fs::write(&target_file, &bytes).map_err(|e| e.to_string())?;

    if doc_path.is_some() {
        Ok(format!("./{}/{}", folder_name, filename))
    } else {
        Ok(target_file.to_string_lossy().to_string())
    }
}
