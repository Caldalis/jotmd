mod export;
mod fs_ops;
mod history;
mod markdown_stats;
mod menu;
mod search;
mod settings;
mod watcher;

use std::path::Path;
use std::sync::Mutex;
#[allow(unused_imports)]
use tauri::{AppHandle, Emitter, Manager, State};

use crate::fs_ops::{FileNode, ReadFileResult};
use crate::history::SnapshotEntry;
use crate::markdown_stats::{DocumentStats, OutlineHeading};
use crate::search::{QuickOpenFile, SearchFileResult};
use crate::settings::AppSettings;
use crate::watcher::WorkspaceWatcherState;

struct PendingOpenFiles(Mutex<Vec<String>>);

impl PendingOpenFiles {
    fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }
    fn push_all(&self, paths: &[String]) {
        if let Ok(mut guard) = self.0.lock() {
            for p in paths {
                if !guard.contains(p) {
                    guard.push(p.clone());
                }
            }
        }
    }
    fn take_all(&self) -> Vec<String> {
        if let Ok(mut guard) = self.0.lock() {
            std::mem::take(&mut *guard)
        } else {
            Vec::new()
        }
    }
}

#[tauri::command]
fn take_pending_open_files(state: State<'_, PendingOpenFiles>) -> Vec<String> {
    state.take_all()
}

#[tauri::command]
fn is_directory(path: String) -> bool {
    Path::new(&path).is_dir()
}

#[tauri::command]
fn get_settings() -> AppSettings {
    settings::load_settings()
}

#[tauri::command]
fn save_settings(new_settings: AppSettings) -> Result<(), String> {
    settings::save_settings(&new_settings)
}

#[tauri::command]
fn read_dir_tree(
    root: String,
    show_hidden: bool,
    sort_by: String,
    sort_direction: String,
) -> Result<Vec<FileNode>, String> {
    fs_ops::build_file_tree(Path::new(&root), show_hidden, &sort_by, &sort_direction, 8)
}

#[tauri::command]
fn read_text_file(path: String) -> Result<ReadFileResult, String> {
    fs_ops::read_text_file(&path)
}

#[tauri::command]
fn write_text_file(
    path: String,
    content: String,
    line_ending: String,
    insert_final_newline: bool,
) -> Result<u64, String> {
    fs_ops::write_text_file_atomic(&path, &content, &line_ending, insert_final_newline)
}

#[tauri::command]
fn create_file(dir: String, name: String, initial_content: String) -> Result<String, String> {
    fs_ops::create_file(&dir, &name, &initial_content)
}

#[tauri::command]
fn create_directory(dir: String, name: String) -> Result<String, String> {
    fs_ops::create_directory(&dir, &name)
}

#[tauri::command]
fn rename_path(old_path: String, new_name: String) -> Result<String, String> {
    fs_ops::rename_path(&old_path, &new_name)
}

#[tauri::command]
fn duplicate_file(path: String) -> Result<String, String> {
    fs_ops::duplicate_file(&path)
}

#[tauri::command]
fn delete_to_trash(path: String) -> Result<(), String> {
    fs_ops::delete_to_trash(&path)
}

#[tauri::command]
fn reveal_in_file_manager(path: String) -> Result<(), String> {
    fs_ops::reveal_in_file_manager(&path)
}

#[tauri::command]
fn save_pasted_image(
    doc_path: Option<String>,
    assets_folder: String,
    base64_data: String,
    extension: String,
) -> Result<String, String> {
    fs_ops::save_pasted_image(
        doc_path.as_deref(),
        &assets_folder,
        &base64_data,
        &extension,
    )
}

#[tauri::command]
fn search_workspace(
    root: String,
    query: String,
    case_sensitive: bool,
    use_regex: bool,
    whole_word: bool,
    show_hidden: bool,
) -> Result<Vec<SearchFileResult>, String> {
    search::search_workspace(
        Path::new(&root),
        &query,
        case_sensitive,
        use_regex,
        whole_word,
        show_hidden,
        200,
    )
}

#[tauri::command]
fn list_workspace_files(root: String, show_hidden: bool) -> Result<Vec<QuickOpenFile>, String> {
    search::list_workspace_files(Path::new(&root), show_hidden)
}

#[tauri::command]
fn watch_workspace(
    app: AppHandle,
    watcher_state: State<'_, WorkspaceWatcherState>,
    root: Option<String>,
) -> Result<(), String> {
    match root {
        Some(dir) => watcher_state.watch(app, Path::new(&dir)),
        None => {
            watcher_state.unwatch();
            Ok(())
        }
    }
}

#[tauri::command]
fn compute_markdown_stats(text: String) -> DocumentStats {
    markdown_stats::compute_stats(&text)
}

#[tauri::command]
fn extract_markdown_outline(text: String) -> Vec<OutlineHeading> {
    markdown_stats::extract_outline(&text)
}

#[tauri::command]
fn save_doc_snapshot(doc_key: String, content: String) -> Result<Option<SnapshotEntry>, String> {
    history::save_snapshot(&doc_key, &content)
}

#[tauri::command]
fn list_doc_snapshots(doc_key: String) -> Result<Vec<SnapshotEntry>, String> {
    history::list_snapshots(&doc_key)
}

#[tauri::command]
fn read_doc_snapshot(doc_key: String, snapshot_id: String) -> Result<String, String> {
    history::read_snapshot(&doc_key, &snapshot_id)
}

#[tauri::command]
fn export_html_file(
    output_path: String,
    title: String,
    body_html: String,
    theme_css: Option<String>,
) -> Result<(), String> {
    export::export_html_file(&output_path, &title, &body_html, theme_css.as_deref())
}

#[tauri::command]
fn set_menu_language(app: AppHandle, language: String) -> Result<(), String> {
    let app_menu = menu::build_app_menu(&app, &language).map_err(|e| e.to_string())?;
    app.set_menu(app_menu).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_platform() -> String {
    #[cfg(target_os = "macos")]
    return "mac".to_string();
    #[cfg(target_os = "windows")]
    return "win".to_string();
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    return "linux".to_string();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(WorkspaceWatcherState::new())
        .manage(PendingOpenFiles::new())
        .setup(|app| {
            let handle = app.handle();
            let loaded = settings::load_settings();
            if let Ok(app_menu) = menu::build_app_menu(handle, &loaded.general.language) {
                let _ = app.set_menu(app_menu);
            }
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title("JotMD");
            }
            // Collect any file/folder paths passed on CLI launch
            let cli_paths: Vec<String> = std::env::args()
                .skip(1)
                .filter(|arg| !arg.starts_with('-') && Path::new(arg).exists())
                .map(|arg| {
                    std::fs::canonicalize(&arg)
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or(arg)
                })
                .collect();
            if !cli_paths.is_empty() {
                app.state::<PendingOpenFiles>().push_all(&cli_paths);
            }
            Ok(())
        })
        .on_menu_event(|app, event| {
            menu::handle_menu_event(app, event.id().as_ref());
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            read_dir_tree,
            read_text_file,
            write_text_file,
            create_file,
            create_directory,
            rename_path,
            duplicate_file,
            delete_to_trash,
            reveal_in_file_manager,
            save_pasted_image,
            search_workspace,
            list_workspace_files,
            watch_workspace,
            compute_markdown_stats,
            extract_markdown_outline,
            save_doc_snapshot,
            list_doc_snapshots,
            read_doc_snapshot,
            export_html_file,
            set_menu_language,
            take_pending_open_files,
            is_directory,
            get_platform,
        ])
        .build(tauri::generate_context!())
        .expect("error while building JotMD");

    app.run(|_app_handle, _event| {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        if let tauri::RunEvent::Opened { urls } = _event {
            let paths: Vec<String> = urls
                .into_iter()
                .filter_map(|u| u.to_file_path().ok())
                .map(|p| p.to_string_lossy().to_string())
                .collect();
            if !paths.is_empty() {
                _app_handle.state::<PendingOpenFiles>().push_all(&paths);
                let _ = _app_handle.emit("app:open-files", paths);
                if let Some(win) = _app_handle.get_webview_window("main") {
                    let _ = win.unminimize();
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
        }
    });
}
