pub const WELCOME_DOC_CONTENT: &str = r#"---
title: Welcome to JotMD
engine: Pure Rust + GPUI
tags: [markdown, rust, gpu, wysiwyg]
---

# Welcome to JotMD

**JotMD** is a **100% pure-Rust, GPU-accelerated** seamless **WYSIWYG Markdown editor** — zero WebView, zero JavaScript runtime, ultra-low memory footprint, and native 120Hz typography. Type Markdown naturally — **bold**, *italic*, ~~strikethrough~~, ==highlight==, `inline code`, or [hyperlinks](https://github.com/Caldalis/jotmd) — and see it render cleanly in-place.

> [!TIP]
> Press `Cmd/Ctrl + /` to toggle **Source Code Mode** on the exact same buffer. Press `Cmd/Ctrl + Shift + P` for the **Command Palette**, or type `/` on an empty line for the **Slash Menu**.

[TOC]

## Writing & Distraction-Free Modes

- [x] **Pure Rust GPU Engine** — Metal / DirectX / Vulkan native rendering with zero WebView overhead
- [x] **Focus Mode** (`F8`) — gently dims everything outside your active block
- [x] **Typewriter Mode** (`F9`) — keeps your active editing line centered
- [x] **Zen Mode** (`Cmd/Ctrl + Shift + Enter`) — full chrome-less writing canvas
- [ ] Click this checkbox to toggle a task item right now!

> "Simplicity is about subtracting the obvious and adding the meaningful."
> — John Maeda

> [!NOTE]
> **GitHub-style Callouts** support `NOTE`, `TIP`, `IMPORTANT`, `WARNING`, and `CAUTION` natively.

## Visual Table Editor

Click any table below to edit directly, or use the table quick actions to add rows, columns, and align columns:

| Feature | Implementation | Memory |
| :--- | :---: | ---: |
| UI & Typography | Pure Rust GPUI (Metal / DX12 / Vulkan) | ~30 MB |
| Code Highlighting | Rust `syntect` (100+ languages) | On-demand |
| Math & Diagrams | Pure Rust RaTeX + Mermaid | Cached LRU |

## Mathematics (Pure-Rust LaTeX / KaTeX)

Inline math like $e^{i\pi} + 1 = 0$ and display equations below are typeset entirely in Rust with embedded KaTeX fonts:

$$
\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi} \qquad \sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}
$$

## Syntax-Highlighted Code Fences

```rust
use std::path::Path;

/// Atomic write ensures Markdown documents are never corrupted on crash.
pub fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("jotmd.tmp");
    std::fs::write(&tmp, content.as_bytes())?;
    std::fs::rename(&tmp, path)
}
```

## Native Pure-Rust Mermaid Diagrams

Click the diagram below to edit its Mermaid source directly with instant native rendering:

```mermaid
flowchart LR
    A[Markdown Buffer] --> B[Pure Rust AST]
    B --> C[GPUI GPU Renderer]
    B --> D[RaTeX Math]
    B --> E[Rust Mermaid SVG]
    B --> F[Syntect Code]
```

---

## Shortcuts Cheat Sheet

- **Headings 1–6**: `Cmd/Ctrl + 1..6` · **Paragraph**: `Cmd/Ctrl + 0`
- **Strong / Italic / Code / Link**: `Cmd/Ctrl + B` · `I` · `` Shift + ` `` · `K`
- **Insert Table / Code Fence / Math**: `Cmd/Ctrl + Alt + T` · `C` · `B`
- **Sidebar / Detail Panel / Split View**: `Cmd/Ctrl + Shift + L` · `Shift + 1` · `Alt + \`
- **Quick Open / Global Search / Preferences**: `Cmd/Ctrl + Shift + O` · `Shift + F` · `,`
"#;

pub const MARKDOWN_REFERENCE_DOC: &str = r#"# Markdown Reference

## Headings

Use `#` through `######` at the beginning of a line, or press `Cmd/Ctrl + 1..6`.

## Inline Styles

- **Bold**: `**bold**` (`Cmd/Ctrl + B`)
- *Italic*: `*italic*` (`Cmd/Ctrl + I`)
- <u>Underline</u>: `<u>underline</u>` (`Cmd/Ctrl + U`)
- ~~Strikethrough~~: `~~strike~~` (`Alt + Shift + 5`)
- ==Highlight==: `==highlight==`
- Inline code: `` `code` `` (`` Cmd/Ctrl + Shift + ` ``)
- Inline math: `$E = mc^2$` -> $E = mc^2$

## Callout Alerts

> [!NOTE]
> Useful information that readers should know, even when skimming content.

> [!IMPORTANT]
> Key information readers need to know to achieve their goal.

> [!WARNING]
> Urgent info that needs immediate attention to avoid problems.

> [!CAUTION]
> Advises about risks or negative outcomes of certain actions.

## Lists & Tasks

1. Ordered item one
2. Ordered item two
   - Nested bullet
   - Another nested bullet
3. Ordered item three

- [x] Completed task
- [ ] Open task

## Tables

| Shortcut | Action |
| :--- | :--- |
| `Cmd/Ctrl + /` | Toggle Source Code Mode |
| `F8` | Toggle Focus Mode |
| `F9` | Toggle Typewriter Mode |
| `Cmd/Ctrl + Shift + P` | Command Palette |
"#;
