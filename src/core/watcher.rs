use async_channel::Sender;
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct WorkspaceWatcher {
    watcher: Option<RecommendedWatcher>,
}

impl WorkspaceWatcher {
    pub fn new() -> Self {
        Self { watcher: None }
    }

    pub fn watch(&mut self, root: &Path, tx: Sender<Vec<String>>) -> Result<(), String> {
        self.watcher = None;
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
                    let _ = tx.try_send(paths);
                }
            },
            Config::default(),
        )
        .map_err(|e| e.to_string())?;

        watcher
            .watch(root, RecursiveMode::Recursive)
            .map_err(|e| e.to_string())?;
        self.watcher = Some(watcher);
        Ok(())
    }

    #[allow(dead_code)]
    pub fn unwatch(&mut self) {
        self.watcher = None;
    }
}
