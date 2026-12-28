# JotMD

An ultra-low-memory, Rust-powered seamless **WYSIWYG Markdown editor** — built with **Rust + Tauri v2 + TypeScript + React + ProseMirror + CodeMirror 6**.

## Highlights

- **Ultra-Low Memory Native Architecture (Rust + OS WebView)**: Zero bundled Chromium; heavy file I/O, atomic saves, directory watching (`notify`), workspace full-text search (`walkdir` + `regex`), TOML preferences (`~/.config/jotmd/settings.toml`), CJK/Latin word counting, local snapshot history, and native application menus all run natively in Rust.
- **Seamless Live-Preview WYSIWYG Editing**: Single-pane instant rendering with cursor-aware syntax expansion (`**bold**`, `*italic*`, ~~strike~~, ==highlight==, `code`, `[links](url)`, `$math$`, headings, quotes, lists, interactive checkboxes) + instant `Cmd/Ctrl + /` **Source Code Mode** toggle on the same buffer.
- **Rich Interactive Blocks**:
  - Visual interactive **Table Editor** with direct cell editing, `Tab` navigation, and floating alignment/row/column toolbar
  - **KaTeX Math** (inline `$...$` and display `$$...$$` with live preview while editing)
  - Lazy-loaded **Mermaid Diagrams** with theme-aware SVG rendering and click-to-edit live preview
  - **Syntax-Highlighted Code Fences** with language selector, line numbers, and one-click copy
  - **GitHub Callout Alerts** (`[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`), YAML Front Matter card, live `[TOC]`, local image paste/drag-drop
- **Full Writing Workbench**: Multi-tab + Split View, Left Sidebar (File Tree + Rust Global Search), Right Detail Panel (Outline, Document Info, Marks, Local History, Links), Focus (`F8`), Typewriter (`F9`), Zen Mode (`Cmd/Ctrl+Shift+Enter`), `/` Slash Menu, `Cmd/Ctrl+Shift+P` Command Palette, `Cmd/Ctrl+Shift+O` Quick Open, **7 Built-in Themes** (`GitHub`, `Night`, `Gothic`, `Newsprint`, `Pixyll`, `Whitey`, `Pastel`), Bilingual UI (中文 / English), and Styled/Plain HTML + Print/PDF Export.

## Development & Build

```bash
# Install dependencies
pnpm install

# Run full Rust + Frontend desktop app in dev mode
pnpm tauri:dev

# Build optimized native Rust desktop bundle
pnpm tauri:build

# Run unit tests (TypeScript + Rust)
pnpm test
cd src-tauri && cargo test
```

## License

This project is licensed under the [MIT License](LICENSE).
