#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod core;
mod editor;
mod i18n;
mod markdown;
mod renderers;
mod themes;
mod ui;

use std::path::PathBuf;

use gpui::{
    App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, prelude::*, px, size,
};
use gpui_platform::application;

use crate::ui::icons::JotAssets;
use crate::ui::menus::{AppQuit, FileNew, OpenPreferences, register_keybindings};
use crate::ui::workbench::{JotWorkbench, SettingsSection};

fn percent_decode_utf8(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Ok(hi), Ok(lo)) = (
                u8::from_str_radix(&input[i + 1..i + 2], 16),
                u8::from_str_radix(&input[i + 2..i + 3], 16),
            )
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn decode_file_url(raw: &str) -> PathBuf {
    let stripped = raw
        .strip_prefix("file://localhost")
        .or_else(|| raw.strip_prefix("file://"))
        .map(percent_decode_utf8)
        .unwrap_or_else(|| raw.to_string());
    PathBuf::from(stripped)
}

fn open_workbench_window(initial_files: Vec<PathBuf>, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1180.0), px(780.0)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("JotMD".into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(12.0), px(12.0))),
            }),
            window_min_size: Some(size(px(760.0), px(520.0))),
            ..Default::default()
        },
        move |window, cx| cx.new(|cx| JotWorkbench::new(initial_files, window, cx)),
    )
    .detach_and_log_err(cx);
    cx.activate(true);
}

fn open_paths_in_app(paths: Vec<PathBuf>, cx: &mut App) {
    if paths.is_empty() {
        return;
    }
    let existing_window = cx
        .windows()
        .into_iter()
        .find_map(|w| w.downcast::<JotWorkbench>());

    if let Some(handle) = existing_window {
        let _ = handle.update(cx, |wb, window, cx| {
            wb.open_external_paths(paths, window, cx);
            window.activate_window();
        });
        cx.activate(true);
    } else {
        open_workbench_window(paths, cx);
    }
}

fn main() {
    let mut cli_files: Vec<PathBuf> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .collect();

    let (open_tx, open_rx) = async_channel::unbounded::<Vec<String>>();

    let app = application().with_assets(JotAssets);
    app.on_open_urls(move |urls| {
        let _ = open_tx.try_send(urls);
    });
    app.on_reopen(|cx: &mut App| {
        let existing = cx
            .windows()
            .into_iter()
            .find_map(|w| w.downcast::<JotWorkbench>());
        if let Some(handle) = existing {
            let _ = handle.update(cx, |_, window, _| {
                window.activate_window();
            });
            cx.activate(true);
        } else {
            open_workbench_window(Vec::new(), cx);
        }
    });

    app.run(move |cx: &mut App| {
        register_keybindings(cx);
        cx.on_action(|_: &AppQuit, cx| cx.quit());
        cx.on_action(|_: &FileNew, cx| {
            if cx.windows().is_empty() {
                open_workbench_window(Vec::new(), cx);
            }
        });
        cx.on_action(|_: &OpenPreferences, cx| {
            if cx.windows().is_empty() {
                let bounds = Bounds::centered(None, size(px(1180.0), px(780.0)), cx);
                cx.open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        titlebar: Some(TitlebarOptions {
                            title: Some("JotMD".into()),
                            appears_transparent: true,
                            traffic_light_position: Some(point(px(12.0), px(12.0))),
                        }),
                        window_min_size: Some(size(px(760.0), px(520.0))),
                        ..Default::default()
                    },
                    move |window, cx| {
                        cx.new(|cx| {
                            let mut wb = JotWorkbench::new(Vec::new(), window, cx);
                            wb.settings_modal = Some(SettingsSection::General);
                            wb
                        })
                    },
                )
                .detach_and_log_err(cx);
                cx.activate(true);
            }
        });

        // Drain any URLs already delivered by macOS LaunchServices before the first window opens
        while let Ok(urls) = open_rx.try_recv() {
            for raw in urls {
                let p = decode_file_url(&raw);
                if p.exists() {
                    cli_files.push(p);
                }
            }
        }

        open_workbench_window(cli_files, cx);

        // App-level listener so Finder double-click / Open With works even when ALL windows
        // were closed (macOS keeps app alive in Dock) or when the window is behind other apps.
        let rx = open_rx.clone();
        cx.spawn(async move |cx| {
            while let Ok(urls) = rx.recv().await {
                let paths: Vec<PathBuf> = urls
                    .into_iter()
                    .map(|raw| decode_file_url(&raw))
                    .filter(|p| p.exists())
                    .collect();
                if paths.is_empty() {
                    continue;
                }
                cx.update(|cx| {
                    open_paths_in_app(paths, cx);
                });
            }
        })
        .detach();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_macos_file_urls_with_cjk_and_spaces() {
        assert_eq!(
            decode_file_url("file:///tmp/%E6%B5%8B%E8%AF%95%20%E6%96%87%E6%A1%A3.md"),
            PathBuf::from("/tmp/测试 文档.md")
        );
        assert_eq!(
            decode_file_url("file://localhost/Users/a1/README.md"),
            PathBuf::from("/Users/a1/README.md")
        );
        assert_eq!(
            decode_file_url("/Users/a1/plain.md"),
            PathBuf::from("/Users/a1/plain.md")
        );
    }
}
