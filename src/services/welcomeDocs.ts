export const WELCOME_DOC_CONTENT = `---
title: Welcome to JotMD
author: JotMD
tags: [markdown, rust, wysiwyg]
---

# Welcome to JotMD

**JotMD** is an ultra-low-memory, Rust-powered seamless **WYSIWYG Markdown editor**. Type Markdown naturally — like **bold**, *italic*, ~~strikethrough~~, ==highlight==, \`inline code\`, or [hyperlinks](https://github.com) — and watch it render cleanly in-place with native precision and zero split-pane clutter.

> [!TIP]
> Press \`Cmd/Ctrl + /\` to toggle **Source Code Mode** instantly on the same buffer. Press \`Cmd/Ctrl + Shift + P\` for the **Command Palette**, or type \`/\` on an empty line for the **Slash Menu**.

[TOC]

## Writing & Formatting

You get distraction-free writing modes built right in:

- [x] **Seamless Live Preview** — zero split-pane clutter, true instant rendering
- [x] **Focus Mode** (\`F8\`) — gently dims everything outside your active paragraph
- [x] **Typewriter Mode** (\`F9\`) — keeps your active line comfortably centered
- [x] **Zen Mode** (\`Cmd/Ctrl + Shift + Enter\`) — full chrome-less writing space
- [ ] Try clicking this checkbox to toggle a task item!

> "Simplicity is about subtracting the obvious and adding the meaningful."
> — John Maeda

> [!NOTE]
> **GitHub-style Callouts** support \`NOTE\`, \`TIP\`, \`IMPORTANT\`, \`WARNING\`, and \`CAUTION\` badges out of the box.

## Visual Table Editor

Click inside any cell below to edit directly, press \`Tab\` to move across cells, or use the floating toolbar to insert rows, columns, and align text:

| Feature | Engine | Memory Footprint |
| :--- | :---: | ---: |
| File Tree & Search | Rust Native (\`walkdir\` / \`regex\`) | ~35 MB RSS |
| Live WYSIWYG Editor | Virtualized Hybrid AST | 60 / 120 fps |
| Math & Diagrams | KaTeX + Lazy Mermaid | On-demand |

## Mathematics (LaTeX / KaTeX)

Inline formulas like Euler's identity $e^{i\\pi} + 1 = 0$ and quadratic roots $x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}$ render live inline.

Click the display equation below to edit its LaTeX source with real-time preview:

$$
\\int_{-\\infty}^{\\infty} e^{-x^2}\\,dx = \\sqrt{\\pi} \\qquad \\sum_{n=1}^{\\infty} \\frac{1}{n^2} = \\frac{\\pi^2}{6}
$$

## Syntax-Highlighted Code Fences

\`\`\`rust
use std::path::Path;

/// Atomic write ensures Markdown documents are never corrupted on crash.
pub fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("jotmd.tmp");
    std::fs::write(&tmp, content.as_bytes())?;
    std::fs::rename(&tmp, path)
}
\`\`\`

## Live Mermaid Diagrams

Click the diagram below to edit its Mermaid source directly:

\`\`\`mermaid
flowchart LR
    A[Markdown Buffer] --> B[Rust Native Backend]
    A --> C[Hybrid WYSIWYG Engine]
    B --> D[Fast Search & File Watch]
    B --> E[Atomic Save & Snapshots]
    C --> F[Inline Expand / Collapse]
    C --> G[Tables · Math · Mermaid]
\`\`\`

---

## Shortcuts Cheat Sheet

- **Headings 1–6**: \`Cmd/Ctrl + 1..6\` · **Paragraph**: \`Cmd/Ctrl + 0\`
- **Strong / Italic / Code / Link**: \`Cmd/Ctrl + B\` · \`I\` · \`\` Shift + \` \`\` · \`K\`
- **Insert Table / Code Fence / Math**: \`Cmd/Ctrl + Alt + T\` · \`C\` · \`B\`
- **Sidebar / Detail Panel / Split View**: \`Cmd/Ctrl + Shift + L\` · \`Shift + 1\` · \`Alt + \\\`
- **Quick Open / Global Search / Preferences**: \`Cmd/Ctrl + Shift + O\` · \`Shift + F\` · \`,\`
`;

export const MARKDOWN_REFERENCE_DOC = `# Markdown Reference

## Headings

Use \`#\` through \`######\` at the beginning of a line, or press \`Cmd/Ctrl + 1..6\`.

## Inline Styles

- **Bold**: \`**bold**\` (\`Cmd/Ctrl + B\`)
- *Italic*: \`*italic*\` (\`Cmd/Ctrl + I\`)
- <u>Underline</u>: \`<u>underline</u>\` (\`Cmd/Ctrl + U\`)
- ~~Strikethrough~~: \`~~strike~~\` (\`Alt + Shift + 5\`)
- ==Highlight==: \`==highlight==\`
- Superscript: \`X^2^\` and Subscript: \`H~2~O\`
- Inline code: \`\` \`code\` \`\` (\`Cmd/Ctrl + Shift + \`\`)
- Inline math: \`$E = mc^2$\` -> $E = mc^2$

## Callout Alerts

> [!NOTE]
> Useful information that users should know, even when skimming content.

> [!IMPORTANT]
> Key information users need to know to achieve their goal.

> [!WARNING]
> Urgent info that needs immediate user attention to avoid problems.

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
| \`Cmd/Ctrl + /\` | Toggle Source Code Mode |
| \`F8\` | Toggle Focus Mode |
| \`F9\` | Toggle Typewriter Mode |
| \`Cmd/Ctrl + Shift + P\` | Command Palette |
`;
