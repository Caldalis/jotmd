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
use crate::ui::menus::{AppQuit, register_keybindings};
use crate::ui::workbench::JotWorkbench;

fn main() {
    let cli_files: Vec<PathBuf> = std::env::args()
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

    app.run(move |cx: &mut App| {
        register_keybindings(cx);
        cx.on_action(|_: &AppQuit, cx| cx.quit());

        let bounds = Bounds::centered(None, size(px(1180.0), px(780.0)), cx);
        let initial_files = cli_files.clone();
        let rx = open_rx.clone();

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
            move |window, cx| cx.new(|cx| JotWorkbench::new(initial_files, rx, window, cx)),
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
