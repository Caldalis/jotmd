use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

use crate::settings::config_dir;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotEntry {
    pub id: String,
    pub timestamp: i64,
    pub size: usize,
    pub preview: String,
}

fn doc_history_dir(doc_key: &str) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(doc_key.as_bytes());
    let digest = format!("{:x}", hasher.finalize());
    config_dir().join("history").join(&digest[..16])
}

fn content_hash(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())[..12].to_string()
}

pub fn save_snapshot(doc_key: &str, content: &str) -> Result<Option<SnapshotEntry>, String> {
    if content.trim().is_empty() {
        return Ok(None);
    }
    let dir = doc_history_dir(doc_key);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let hash = content_hash(content);
    let mut entries: Vec<PathBuf> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    entries.sort();

    // Avoid saving duplicate consecutive snapshot
    if let Some(last) = entries.last() {
        if let Some(stem) = last.file_stem().and_then(|s| s.to_str()) {
            if stem.ends_with(&hash) {
                return Ok(None);
            }
        }
    }

    let ts = chrono::Utc::now().timestamp_millis();
    let id = format!("{}-{}", ts, hash);
    let file_path = dir.join(format!("{}.md", id));
    fs::write(&file_path, content.as_bytes()).map_err(|e| e.to_string())?;

    // Prune older snapshots beyond 40 to keep disk & memory minimal
    entries.push(file_path);
    if entries.len() > 40 {
        let excess = entries.len() - 40;
        for old in entries.iter().take(excess) {
            let _ = fs::remove_file(old);
        }
    }

    let preview = content
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .chars()
        .take(80)
        .collect();

    Ok(Some(SnapshotEntry {
        id,
        timestamp: ts,
        size: content.len(),
        preview,
    }))
}

pub fn list_snapshots(doc_key: &str) -> Result<Vec<SnapshotEntry>, String> {
    let dir = doc_history_dir(doc_key);
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut paths: Vec<PathBuf> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    paths.sort();
    paths.reverse();

    let mut result = Vec::new();
    for path in paths {
        let Some(id) = path.file_stem().and_then(|s| s.to_str()).map(String::from) else {
            continue;
        };
        let timestamp = id
            .split('-')
            .next()
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0);
        let content = fs::read_to_string(&path).unwrap_or_default();
        let preview = content
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .chars()
            .take(80)
            .collect();
        result.push(SnapshotEntry {
            id,
            timestamp,
            size: content.len(),
            preview,
        });
    }
    Ok(result)
}

pub fn read_snapshot(doc_key: &str, snapshot_id: &str) -> Result<String, String> {
    // Sanitize snapshot_id to prevent path traversal
    if snapshot_id.contains('/') || snapshot_id.contains('\\') || snapshot_id.contains("..") {
        return Err("Invalid snapshot id".to_string());
    }
    let path = doc_history_dir(doc_key).join(format!("{}.md", snapshot_id));
    fs::read_to_string(&path).map_err(|e| e.to_string())
}
