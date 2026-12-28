import { EditorSelection } from '@codemirror/state';
import type { EditorView } from '@codemirror/view';

export function setHeadingLevel(view: EditorView, level: number): void {
  const sel = view.state.selection.main;
  const line = view.state.doc.lineAt(sel.head);
  const existing = line.text.match(/^(\s{0,3})(#{1,6})\s+/);
  const currentLevel = existing ? existing[2].length : 0;

  // Pressing the same heading level toggles back to paragraph
  const targetLevel = level === currentLevel ? 0 : level;
  const stripped = existing ? line.text.slice(existing[0].length) : line.text;
  const nextText = targetLevel > 0 ? `${'#'.repeat(targetLevel)} ${stripped}` : stripped;

  view.dispatch({
    changes: { from: line.from, to: line.to, insert: nextText },
    selection: EditorSelection.cursor(line.from + nextText.length),
  });
  view.focus();
}

export function adjustHeadingLevel(view: EditorView, delta: 1 | -1): void {
  const line = view.state.doc.lineAt(view.state.selection.main.head);
  const existing = line.text.match(/^(\s{0,3})(#{1,6})\s+/);
  const cur = existing ? existing[2].length : 0;
  const next = Math.max(0, Math.min(6, cur + delta));
  setHeadingLevel(view, next);
}

export function toggleInlineWrap(
  view: EditorView,
  open: string,
  close: string = open,
  placeholder = '',
): void {
  const sel = view.state.selection.main;
  const doc = view.state.doc;

  // Check if selection is already wrapped by open..close
  const beforeStart = Math.max(0, sel.from - open.length);
  const afterEnd = Math.min(doc.length, sel.to + close.length);
  const before = doc.sliceString(beforeStart, sel.from);
  const after = doc.sliceString(sel.to, afterEnd);

  if (before === open && after === close) {
    const inner = doc.sliceString(sel.from, sel.to);
    view.dispatch({
      changes: { from: beforeStart, to: afterEnd, insert: inner },
      selection: EditorSelection.range(beforeStart, beforeStart + inner.length),
    });
    view.focus();
    return;
  }

  const selected = doc.sliceString(sel.from, sel.to);
  if (selected.startsWith(open) && selected.endsWith(close) && selected.length >= open.length + close.length) {
    const inner = selected.slice(open.length, selected.length - close.length);
    view.dispatch({
      changes: { from: sel.from, to: sel.to, insert: inner },
      selection: EditorSelection.range(sel.from, sel.from + inner.length),
    });
    view.focus();
    return;
  }

  const inner = selected || placeholder;
  view.dispatch({
    changes: { from: sel.from, to: sel.to, insert: `${open}${inner}${close}` },
    selection: EditorSelection.range(sel.from + open.length, sel.from + open.length + inner.length),
  });
  view.focus();
}

export function insertHyperlink(view: EditorView): void {
  const sel = view.state.selection.main;
  const selected = view.state.sliceDoc(sel.from, sel.to);
  const isUrl = /^https?:\/\//i.test(selected.trim());
  const label = isUrl ? 'link' : selected || 'link text';
  const url = isUrl ? selected.trim() : 'https://';
  const inserted = `[${label}](${url})`;
  const urlStart = sel.from + label.length + 3;
  view.dispatch({
    changes: { from: sel.from, to: sel.to, insert: inserted },
    selection: EditorSelection.range(urlStart, urlStart + url.length),
  });
  view.focus();
}

export function insertImageMarkdown(view: EditorView, src = '', alt = 'image'): void {
  const sel = view.state.selection.main;
  const inserted = `![${alt}](${src})`;
  const cursorPos = src ? sel.from + inserted.length : sel.from + alt.length + 4;
  view.dispatch({
    changes: { from: sel.from, to: sel.to, insert: inserted },
    selection: EditorSelection.cursor(cursorPos),
  });
  view.focus();
}

export function toggleLinePrefix(
  view: EditorView,
  kind: 'quote' | 'ul' | 'ol' | 'task',
): void {
  const sel = view.state.selection.main;
  const startLine = view.state.doc.lineAt(sel.from).number;
  const endLine = view.state.doc.lineAt(sel.to).number;
  const changes: Array<{ from: number; to: number; insert: string }> = [];

  for (let ln = startLine; ln <= endLine; ln++) {
    const line = view.state.doc.line(ln);
    const t = line.text;
    let next = t;
    if (kind === 'quote') {
      next = /^\s*>\s?/.test(t) ? t.replace(/^(\s*)>\s?/, '$1') : `> ${t}`;
    } else if (kind === 'ul') {
      next = /^\s*[-*+]\s+/.test(t) ? t.replace(/^(\s*)[-*+]\s+/, '$1') : `- ${t}`;
    } else if (kind === 'ol') {
      next = /^\s*\d+\.\s+/.test(t)
        ? t.replace(/^(\s*)\d+\.\s+/, '$1')
        : `${ln - startLine + 1}. ${t}`;
    } else if (kind === 'task') {
      next = /^\s*[-*+]\s+\[[ xX]\]\s+/.test(t)
        ? t.replace(/^(\s*)[-*+]\s+\[[ xX]\]\s+/, '$1')
        : `- [ ] ${t.replace(/^(\s*)[-*+]\s+/, '')}`;
    }
    changes.push({ from: line.from, to: line.to, insert: next });
  }

  view.dispatch({ changes });
  view.focus();
}

export function toggleTaskStatus(view: EditorView): void {
  const line = view.state.doc.lineAt(view.state.selection.main.head);
  const m = line.text.match(/^(\s*[-*+]\s+)(\[([ xX])\])/);
  if (!m) {
    toggleLinePrefix(view, 'task');
    return;
  }
  const from = line.from + m[1].length;
  const to = from + m[2].length;
  const next = m[3].toLowerCase() === 'x' ? '[ ]' : '[x]';
  view.dispatch({ changes: { from, to, insert: next } });
  view.focus();
}

function insertBlock(view: EditorView, blockText: string, cursorOffsetInBlock: number): void {
  const sel = view.state.selection.main;
  const line = view.state.doc.lineAt(sel.head);
  const needLeadingNewline = line.text.trim().length > 0;
  const prefix = needLeadingNewline ? '\n\n' : '';
  const suffix = '\n';
  const insertAt = needLeadingNewline ? line.to : line.from;
  const replaceTo = needLeadingNewline ? line.to : line.to;
  view.dispatch({
    changes: { from: insertAt, to: replaceTo, insert: `${prefix}${blockText}${suffix}` },
    selection: EditorSelection.cursor(insertAt + prefix.length + cursorOffsetInBlock),
  });
  view.focus();
}

export function insertTable(view: EditorView, cols = 3, rows = 2): void {
  const headers = Array.from({ length: cols }, (_, i) => `Header ${i + 1}`);
  const sep = Array.from({ length: cols }, () => '---');
  const body = Array.from({ length: rows }, () =>
    '| ' + Array.from({ length: cols }, () => '   ').join(' | ') + ' |',
  );
  const tableMd = [
    `| ${headers.join(' | ')} |`,
    `| ${sep.join(' | ')} |`,
    ...body,
  ].join('\n');
  insertBlock(view, tableMd, 2);
}

export function insertCodeFence(view: EditorView, lang = ''): void {
  const sel = view.state.selection.main;
  const selected = view.state.sliceDoc(sel.from, sel.to);
  if (selected) {
    const text = `\`\`\`${lang}\n${selected}\n\`\`\``;
    view.dispatch({
      changes: { from: sel.from, to: sel.to, insert: text },
      selection: EditorSelection.cursor(sel.from + 3 + lang.length + 1),
    });
    view.focus();
    return;
  }
  const text = `\`\`\`${lang}\n\n\`\`\``;
  insertBlock(view, text, 3 + lang.length + 1);
}

export function insertMathBlock(view: EditorView): void {
  const text = '$$\n\\sum_{i=1}^{n} x_i\n$$';
  insertBlock(view, text, 3);
}

export function insertMermaidDiagram(view: EditorView): void {
  const text = '```mermaid\nflowchart LR\n    A[Start] --> B[Process] --> C[Done]\n```';
  insertBlock(view, text, 11);
}

export function insertAlertBlock(
  view: EditorView,
  kind: 'NOTE' | 'TIP' | 'IMPORTANT' | 'WARNING' | 'CAUTION',
): void {
  const text = `> [!${kind}]\n> Write your ${kind.toLowerCase()} here.`;
  insertBlock(view, text, `> [!${kind}]\n> `.length);
}

export function insertHorizontalRule(view: EditorView): void {
  insertBlock(view, '---\n', 4);
}

export function insertToc(view: EditorView): void {
  insertBlock(view, '[TOC]', 5);
}

export function insertFrontMatter(view: EditorView): void {
  const docText = view.state.doc.toString();
  if (docText.startsWith('---\n')) {
    view.dispatch({ selection: EditorSelection.cursor(4) });
    view.focus();
    return;
  }
  const today = new Date().toISOString().slice(0, 10);
  const fm = `---\ntitle: Untitled\ndate: ${today}\ntags: []\n---\n\n`;
  view.dispatch({
    changes: { from: 0, to: 0, insert: fm },
    selection: EditorSelection.cursor(11),
  });
  view.focus();
}

export function clearFormat(view: EditorView): void {
  const sel = view.state.selection.main;
  const from = sel.empty ? view.state.doc.lineAt(sel.head).from : sel.from;
  const to = sel.empty ? view.state.doc.lineAt(sel.head).to : sel.to;
  const raw = view.state.sliceDoc(from, to);
  const cleaned = raw
    .replace(/^\s{0,3}#{1,6}\s+/gm, '')
    .replace(/(\*\*\*|___|\*\*|__|~~|==)/g, '')
    .replace(/(?<!\*)\*([^*\n]+)\*(?!\*)/g, '$1')
    .replace(/`([^`\n]+)`/g, '$1')
    .replace(/<\/?u>/g, '');
  view.dispatch({
    changes: { from, to, insert: cleaned },
    selection: EditorSelection.range(from, from + cleaned.length),
  });
  view.focus();
}

export function moveLine(view: EditorView, dir: -1 | 1): void {
  const doc = view.state.doc;
  const sel = view.state.selection.main;
  const curLine = doc.lineAt(sel.head);
  const targetNum = curLine.number + dir;
  if (targetNum < 1 || targetNum > doc.lines) return;
  const other = doc.line(targetNum);
  const col = sel.head - curLine.from;

  if (dir === -1) {
    view.dispatch({
      changes: {
        from: other.from,
        to: curLine.to,
        insert: `${curLine.text}\n${other.text}`,
      },
      selection: EditorSelection.cursor(other.from + col),
    });
  } else {
    view.dispatch({
      changes: {
        from: curLine.from,
        to: other.to,
        insert: `${other.text}\n${curLine.text}`,
      },
      selection: EditorSelection.cursor(curLine.from + other.text.length + 1 + col),
    });
  }
  view.focus();
}

export function addCjkSpacing(view: EditorView): void {
  const sel = view.state.selection.main;
  const from = sel.empty ? 0 : sel.from;
  const to = sel.empty ? view.state.doc.length : sel.to;
  const src = view.state.sliceDoc(from, to);
  const spaced = src
    .replace(/([\u4e00-\u9fff\u3400-\u4dbf])([A-Za-z0-9])/g, '$1 $2')
    .replace(/([A-Za-z0-9])([\u4e00-\u9fff\u3400-\u4dbf])/g, '$1 $2');
  if (spaced !== src) {
    view.dispatch({ changes: { from, to, insert: spaced } });
  }
  view.focus();
}

export function transformTextCase(
  view: EditorView,
  mode: 'upper' | 'lower' | 'title',
): void {
  const sel = view.state.selection.main;
  if (sel.empty) return;
  const src = view.state.sliceDoc(sel.from, sel.to);
  let next = src;
  if (mode === 'upper') next = src.toUpperCase();
  else if (mode === 'lower') next = src.toLowerCase();
  else if (mode === 'title') {
    next = src.replace(/\b\w/g, (c) => c.toUpperCase());
  }
  view.dispatch({
    changes: { from: sel.from, to: sel.to, insert: next },
    selection: EditorSelection.range(sel.from, sel.from + next.length),
  });
  view.focus();
}
