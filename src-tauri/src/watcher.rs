use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

pub struct WorkspaceWatcherState {
    watcher: Mutex<Option<RecommendedWatcher>>,
}

impl WorkspaceWatcherState {
    pub fn new() -> Self {
        Self {
            watcher: Mutex::new(None),
        }
    }

    pub fn watch(&self, app: AppHandle, root: &Path) -> Result<(), String> {
        let mut guard = self.watcher.lock().map_err(|e| e.to_string())?;
        // Drop previous watcher before creating a new one
        *guard = None;

        let last_emit = Mutex::new(Instant::now() - Duration::from_secs(5));
        let mut watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    let should_ignore = event.paths.iter().all(|p| {
                        let s = p.to_string_lossy();
                        s.contains("/.git/")
                            || s.contains("/node_modules/")
                            || s.contains("/target/")
                            || s.ends_with(".jotmd.tmp")
                    });
                    if should_ignore {
                        return;
                    }
                    if let Ok(mut last) = last_emit.lock() {
                        if last.elapsed() < Duration::from_millis(350) {
                            return;
                        }
                        *last = Instant::now();
                    }
                    let paths: Vec<String> = event
                        .paths
                        .iter()
                        .map(|p| p.to_string_lossy().to_string())
                        .collect();
                    let _ = app.emit("workspace:fs-changed", paths);
                }
            },
            Config::default(),
        )
        .map_err(|e| e.to_string())?;

        watcher
            .watch(root, RecursiveMode::Recursive)
            .map_err(|e| e.to_string())?;
        *guard = Some(watcher);
        Ok(())
    }

    pub fn unwatch(&self) {
        if let Ok(mut guard) = self.watcher.lock() {
            *guard = None;
        }
    }
}
