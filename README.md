# JotMD

A **100% pure-Rust, GPU-accelerated** seamless **WYSIWYG Markdown desktop editor** — zero WebView, zero JavaScript runtime, ultra-low memory footprint, and native 120Hz typography.

## Architecture

- **100% Pure Rust + GPUI**: Direct GPU rendering via Metal (macOS), DirectX (Windows), and Vulkan/Blade (Linux) with native OS text shaping, full CJK + IME support, and native menu bar. Zero Electron, zero WebView, zero Node.js.
- **Native Rust Services**: File tree walking, atomic writes, directory watching (`notify`), workspace full-text regex search (`walkdir` + `regex`), TOML preferences (`~/.config/jotmd/settings.toml`), mixed CJK + Latin statistics, and SHA-256 deduplicated local history snapshots all run in-process with zero IPC overhead.
- **Pure-Rust Rich Rendering**:
  - **Mathematics**: Pure-Rust **RaTeX** typesetting engine with embedded KaTeX fonts (theme-aware Light/Dark rendering + live preview while editing)
  - **Diagrams**: Pure-Rust **`mermaid-rs-renderer`** SVG rendering with active theme colors & click-to-edit live preview
  - **Code Highlighting**: Pure-Rust **`syntect`** syntax highlighting across 100+ languages with optional line numbers and one-click Copy
  - **Visual Tables, Alerts & Media**: Interactive GFM tables (`+ Row` / `+ Col` + column alignment), GitHub Callout Alerts (`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`), YAML Front Matter cards, live clickable `[TOC]`, interactive task checkboxes, and inline local image rendering
- **Full Writing Workbench**: Multi-tab + Split View, Left Sidebar (File Tree + Rust Global Search), Right Detail Panel (Outline, Info, Marks, History, Links), Focus Mode (`F8`), Typewriter Mode (`F9`), Zen Mode (`Cmd/Ctrl+Shift+Enter`), Source Code Mode (`Cmd/Ctrl+/`), Find & Replace, `/` Slash Menu, Command Palette (`Cmd/Ctrl+Shift+P`), Quick Open (`Cmd/Ctrl+Shift+O`), **7 Built-in Themes** (`GitHub`, `Night`, `Gothic`, `Newsprint`, `Pixyll`, `Whitey`, `Pastel`), full **Chinese / English** localization, and Styled/Plain HTML + Print/PDF Export.

> Note: The previous Tauri v2 + TypeScript edition is preserved on the `backup/tauri-v1` branch.

## Development & Build

```bash
# Run the pure-Rust GPU app
cargo run --release

# Run unit tests
cargo test

# Bundle macOS .app (and optional DMG)
CREATE_DMG=1 ./packaging/macos/bundle.sh
```

## License

[MIT License](LICENSE).
