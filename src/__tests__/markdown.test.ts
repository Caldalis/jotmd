import { describe, expect, it } from 'vitest';
import { EditorState } from '@codemirror/state';
import {
  extractDocumentLinks,
  parseDocumentStructure,
  parseMarkdownTable,
  serializeMarkdownTable,
} from '@/editor/markdownParser';
import {
  blockDecorationsField,
  createLivePreviewExtension,
} from '@/editor/livePreview';
import { renderMarkdownToHtml } from '@/services/markdownExport';
import { MARKDOWN_REFERENCE_DOC, WELCOME_DOC_CONTENT } from '@/services/welcomeDocs';
import { BUILTIN_THEMES, resolveEffectivePalette } from '@/themes/themes';
import { resolveLanguage, translate } from '@/i18n';
import { DEFAULT_SETTINGS } from '@/types';
import { parseMarkdownToDoc, serializeDocToMarkdown } from '@/editor/pm/markdownCodec';

describe('markdownParser', () => {
  it('parses and serializes GFM tables with alignments cleanly', () => {
    const raw = `| Name | Role | Score |
| :--- | :---: | ---: |
| Alice | Dev | 98 |
| Bob | PM | 91 |`;

    const parsed = parseMarkdownTable(raw);
    expect(parsed).not.toBeNull();
    expect(parsed!.headers).toEqual(['Name', 'Role', 'Score']);
    expect(parsed!.alignments).toEqual(['left', 'center', 'right']);
    expect(parsed!.rows).toHaveLength(2);

    const serialized = serializeMarkdownTable(parsed!);
    const reparsed = parseMarkdownTable(serialized);
    expect(reparsed).toEqual(parsed);
  });

  it('extracts front matter, fences, math blocks, alerts, tables, TOC, HR, and numbered headings', () => {
    const doc = `---
title: Demo
author: Rust
---

# Chapter One

[TOC]

## Section A

> [!TIP]
> Helpful tip

\`\`\`rust
# not a heading
fn main() {}
\`\`\`

$$
E = mc^2
$$

| A | B |
| --- | --- |
| 1 | 2 |

---

### Sub 1`;

    const s = parseDocumentStructure(doc);
    expect(s.frontMatter?.entries).toEqual([
      { key: 'title', value: 'Demo' },
      { key: 'author', value: 'Rust' },
    ]);
    expect(s.fences).toHaveLength(1);
    expect(s.fences[0].lang).toBe('rust');
    expect(s.mathBlocks).toHaveLength(1);
    expect(s.mathBlocks[0].formula).toBe('E = mc^2');
    expect(s.tables).toHaveLength(1);
    expect(s.alerts).toHaveLength(1);
    expect(s.alerts[0].kind).toBe('tip');
    expect(s.tocLines).toHaveLength(1);
    expect(s.hrLines).toHaveLength(1);
    expect(s.headings.map((h) => `${h.numberLabel} ${h.text}`)).toEqual([
      '1 Chapter One',
      '1.1 Section A',
      '1.1.1 Sub 1',
    ]);
  });

  it('extracts links and images while ignoring code fences', () => {
    const md = `Visit [GitHub](https://github.com) and ![Logo](./assets/logo.png)
\`\`\`md
[Ignored](https://example.com)
\`\`\``;
    const links = extractDocumentLinks(md);
    expect(links).toHaveLength(2);
    expect(links[0]).toMatchObject({ kind: 'link', text: 'GitHub', url: 'https://github.com' });
    expect(links[1]).toMatchObject({ kind: 'image', text: 'Logo', url: './assets/logo.png' });
  });
});

describe('markdownExport', () => {
  it('renders headings, inline styles, tables, alerts, and KaTeX math to HTML', () => {
    const html = renderMarkdownToHtml(
      `# Title\n\n**bold** *italic* ==mark== \`code\` $x^2$\n\n> [!NOTE]\n> Hello`,
    );
    expect(html).toContain('<h1>Title</h1>');
    expect(html).toContain('<strong>bold</strong>');
    expect(html).toContain('<em>italic</em>');
    expect(html).toContain('<mark>mark</mark>');
    expect(html).toContain('<code>code</code>');
    expect(html).toContain('katex');
    expect(html).toContain('jot-alert-title');
  });
});

describe('themes', () => {
  it('provides all 7 built-in themes and resolves dark/light properly', () => {
    expect(BUILTIN_THEMES.map((t) => t.id)).toEqual([
      'github',
      'night',
      'gothic',
      'newsprint',
      'pixyll',
      'whitey',
      'pastel',
    ]);
    const light = resolveEffectivePalette({ ...DEFAULT_SETTINGS.appearance, mode: 'light' }, false);
    expect(light.isDark).toBe(false);
    const dark = resolveEffectivePalette({ ...DEFAULT_SETTINGS.appearance, mode: 'dark' }, true);
    expect(dark.isDark).toBe(true);
  });
});

describe('livePreview CodeMirror 6 state', () => {
  it('builds block decorations without throwing across Welcome & Reference docs and Focus Mode', () => {
    for (const doc of [
      WELCOME_DOC_CONTENT,
      MARKDOWN_REFERENCE_DOC,
      'Paragraph directly above table\n| A | B |\n| --- | --- |\n| 1 | 2 |',
    ]) {
      for (const focusMode of [false, true]) {
        for (const sourceMode of [false, true]) {
          let state = EditorState.create({
            doc,
            extensions: [
              createLivePreviewExtension({
                sourceMode,
                focusMode,
                typewriterMode: false,
                autoNumbering: true,
                showCodeLineNumbers: true,
                autoPairBrackets: true,
                autoPairMarkdown: true,
                isDark: false,
                docPath: null,
              }),
            ],
          });
          expect(state.field(blockDecorationsField)).toBeDefined();

          // Sweep cursor through sample positions across every line
          for (let ln = 1; ln <= state.doc.lines; ln += 3) {
            const line = state.doc.line(ln);
            state = state.update({ selection: { anchor: line.from } }).state;
            expect(state.field(blockDecorationsField)).toBeDefined();
          }
        }
      }
    }
  });
});

describe('i18n', () => {
  it('supports Chinese and English translations and explicit language resolution', () => {
    expect(resolveLanguage('zh-CN')).toBe('zh-CN');
    expect(resolveLanguage('en')).toBe('en');
    expect(translate('zh-CN', 'settings.title')).toBe('偏好设置');
    expect(translate('en', 'settings.title')).toBe('Preferences');
    expect(translate('zh-CN', 'settings.fontSize', { n: 16 })).toBe('字体大小 (16px)');
  });
});

describe('ProseMirror Markdown Codec', () => {
  it('parses and round-trips Welcome & Reference docs preserving all semantic blocks and marks', () => {
    for (const src of [WELCOME_DOC_CONTENT, MARKDOWN_REFERENCE_DOC]) {
      const doc = parseMarkdownToDoc(src);
      expect(doc.childCount).toBeGreaterThan(3);
      const md1 = serializeDocToMarkdown(doc);
      const doc2 = parseMarkdownToDoc(md1);
      const md2 = serializeDocToMarkdown(doc2);
      // Idempotent round-trip after canonical normalization
      expect(md2).toBe(md1);
    }

    const welcomeDoc = parseMarkdownToDoc(WELCOME_DOC_CONTENT);
    const nodeNames: string[] = [];
    welcomeDoc.forEach((child) => nodeNames.push(child.type.name));
    expect(nodeNames).toContain('front_matter');
    expect(nodeNames).toContain('heading');
    expect(nodeNames).toContain('alert');
    expect(nodeNames).toContain('toc');
    expect(nodeNames).toContain('task_list');
    expect(nodeNames).toContain('table');
    expect(nodeNames).toContain('math_block');
    expect(nodeNames).toContain('code_block');
    expect(nodeNames).toContain('mermaid_block');
    expect(nodeNames).toContain('horizontal_rule');
  });
});
