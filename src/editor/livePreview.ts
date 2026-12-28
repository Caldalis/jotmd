import {
  Compartment,
  EditorSelection,
  type Extension,
  Facet,
  RangeSetBuilder,
  StateField,
  type EditorState,
} from '@codemirror/state';
import {
  Decoration,
  type DecorationSet,
  EditorView,
  ViewPlugin,
  type ViewUpdate,
  keymap,
} from '@codemirror/view';
import { syntaxHighlighting, HighlightStyle } from '@codemirror/language';
import { tags } from '@lezer/highlight';
import {
  parseDocumentStructure,
  type DocumentStructure,
} from '@/editor/markdownParser';
import { TableWidget } from '@/editor/widgets/TableWidget';
import { InlineMathWidget, MathBlockWidget } from '@/editor/widgets/MathWidget';
import { MermaidWidget } from '@/editor/widgets/MermaidWidget';
import { ImageWidget } from '@/editor/widgets/ImageWidget';
import {
  AlertBadgeWidget,
  BulletWidget,
  CodeFenceHeaderWidget,
  CodeLineNumberWidget,
  FrontMatterWidget,
  HeadingNumberWidget,
  HorizontalRuleWidget,
  TaskCheckboxWidget,
  TocWidget,
} from '@/editor/widgets/BlockWidgets';
import { hostBridge } from '@/services/hostBridge';

export interface LivePreviewConfig {
  sourceMode: boolean;
  focusMode: boolean;
  typewriterMode: boolean;
  autoNumbering: boolean;
  showCodeLineNumbers: boolean;
  autoPairBrackets: boolean;
  autoPairMarkdown: boolean;
  isDark: boolean;
  docPath: string | null;
}

const DEFAULT_CONFIG: LivePreviewConfig = {
  sourceMode: false,
  focusMode: false,
  typewriterMode: false,
  autoNumbering: false,
  showCodeLineNumbers: true,
  autoPairBrackets: true,
  autoPairMarkdown: true,
  isDark: false,
  docPath: null,
};

export const livePreviewConfigFacet = Facet.define<LivePreviewConfig, LivePreviewConfig>({
  combine: (vals) => vals[vals.length - 1] ?? DEFAULT_CONFIG,
});

export const livePreviewCompartment = new Compartment();

export const jotHighlightStyle = HighlightStyle.define([
  { tag: [tags.keyword, tags.controlKeyword, tags.moduleKeyword], class: 'tok-keyword' },
  { tag: [tags.string, tags.special(tags.string)], class: 'tok-string' },
  { tag: [tags.number, tags.integer, tags.float], class: 'tok-number' },
  { tag: [tags.comment, tags.lineComment, tags.blockComment], class: 'tok-comment' },
  { tag: [tags.function(tags.variableName), tags.function(tags.propertyName)], class: 'tok-function' },
  { tag: [tags.typeName, tags.className, tags.namespace], class: 'tok-typeName' },
  { tag: [tags.propertyName, tags.attributeName], class: 'tok-propertyName' },
  { tag: [tags.variableName], class: 'tok-variableName' },
  { tag: [tags.operator], class: 'tok-operator' },
  { tag: [tags.bool, tags.null, tags.atom], class: 'tok-bool' },
  { tag: [tags.meta, tags.processingInstruction], class: 'tok-meta' },
  { tag: [tags.tagName], class: 'tok-tagName' },
]);

export const documentStructureField = StateField.define<DocumentStructure>({
  create(state) {
    return parseDocumentStructure(state.doc.toString());
  },
  update(value, tr) {
    if (!tr.docChanged) return value;
    return parseDocumentStructure(tr.newDoc.toString());
  },
});

function selectionOverlaps(state: EditorState, from: number, to: number): boolean {
  for (const r of state.selection.ranges) {
    if (r.from <= to && r.to >= from) return true;
  }
  return false;
}

function cursorOnLine(state: EditorState, lineNo: number): boolean {
  const line = state.doc.line(lineNo);
  return selectionOverlaps(state, line.from, line.to);
}

interface RawDeco {
  from: number;
  to: number;
  deco: Decoration;
  order: number;
}

function buildBlockDecorations(state: EditorState): DecorationSet {
  const cfg = state.facet(livePreviewConfigFacet);
  const doc = state.doc;
  const struct = state.field(documentStructureField);
  const items: RawDeco[] = [];

  const push = (from: number, to: number, deco: Decoration, order = 0) => {
    items.push({ from, to, deco, order });
  };

  // Track lines occupied by replaced multi-line widgets so we don't collide
  const replacedLines = new Set<number>();

  // Focus Mode: compute active paragraph/block range (applied after replacedLines are known)
  let focusStartLine = -1;
  let focusEndLine = -1;
  if (cfg.focusMode) {
    const headLine = doc.lineAt(state.selection.main.head).number;
    focusStartLine = headLine;
    focusEndLine = headLine;
    while (focusStartLine > 1 && doc.line(focusStartLine - 1).text.trim() !== '') {
      focusStartLine--;
    }
    while (focusEndLine < doc.lines && doc.line(focusEndLine + 1).text.trim() !== '') {
      focusEndLine++;
    }
  }

  if (cfg.sourceMode) {
    if (cfg.focusMode && focusStartLine > 0) {
      for (let ln = focusStartLine; ln <= focusEndLine; ln++) {
        const l = doc.line(ln);
        push(l.from, l.from, Decoration.line({ class: 'jot-active-block' }), -10);
      }
    }
    return compileDecos(items);
  }

  // 1. YAML Front Matter
  if (struct.frontMatter) {
    const fm = struct.frontMatter;
    if (!selectionOverlaps(state, fm.from, fm.to)) {
      push(
        fm.from,
        fm.to,
        Decoration.replace({
          widget: new FrontMatterWidget(fm.entries, fm.from),
          block: true,
        }),
        1,
      );
      for (let ln = fm.fromLine; ln <= fm.toLine; ln++) replacedLines.add(ln);
    } else {
      for (let ln = fm.fromLine; ln <= fm.toLine; ln++) {
        const l = doc.line(ln);
        const cls = [
          'jot-code-line',
          ln === fm.fromLine ? 'jot-code-first' : '',
          ln === fm.toLine ? 'jot-code-last' : '',
        ]
          .filter(Boolean)
          .join(' ');
        push(l.from, l.from, Decoration.line({ class: cls }), 0);
      }
    }
  }

  // 2. Tables
  for (const tbl of struct.tables) {
    if (!selectionOverlaps(state, tbl.from, tbl.to)) {
      push(
        tbl.from,
        tbl.to,
        Decoration.replace({
          widget: new TableWidget(tbl.table, tbl.raw, tbl.from, tbl.to),
          block: true,
        }),
        1,
      );
      for (let ln = tbl.fromLine; ln <= tbl.toLine; ln++) replacedLines.add(ln);
    } else {
      for (let ln = tbl.fromLine; ln <= tbl.toLine; ln++) {
        const l = doc.line(ln);
        push(l.from, l.from, Decoration.line({ class: 'jot-code-line' }), 0);
      }
    }
  }

  // 3. Display Math Blocks ($$ ... $$)
  for (const mb of struct.mathBlocks) {
    if (!selectionOverlaps(state, mb.from, mb.to)) {
      push(
        mb.from,
        mb.to,
        Decoration.replace({
          widget: new MathBlockWidget(mb.formula, mb.from, false),
          block: true,
        }),
        1,
      );
      for (let ln = mb.fromLine; ln <= mb.toLine; ln++) replacedLines.add(ln);
    } else {
      for (let ln = mb.fromLine; ln <= mb.toLine; ln++) {
        const l = doc.line(ln);
        const cls = [
          'jot-code-line',
          ln === mb.fromLine ? 'jot-code-first' : '',
        ]
          .filter(Boolean)
          .join(' ');
        push(l.from, l.from, Decoration.line({ class: cls }), 0);
      }
      // Show live KaTeX preview right beneath editing block!
      push(
        mb.to,
        mb.to,
        Decoration.widget({
          widget: new MathBlockWidget(mb.formula, mb.from, true),
          block: true,
          side: 1,
        }),
        2,
      );
    }
  }

  // 4. Fenced Code Blocks & Mermaid Diagrams
  for (const fence of struct.fences) {
    const isMermaid = fence.lang === 'mermaid';
    const isActive = selectionOverlaps(state, fence.from, fence.to);

    if (isMermaid && !isActive) {
      push(
        fence.from,
        fence.to,
        Decoration.replace({
          widget: new MermaidWidget(fence.code, fence.from, cfg.isDark, false),
          block: true,
        }),
        1,
      );
      for (let ln = fence.fromLine; ln <= fence.toLine; ln++) replacedLines.add(ln);
      continue;
    }

    const openLine = doc.line(fence.fromLine);
    const closeLine = doc.line(fence.toLine);

    for (let ln = fence.fromLine; ln <= fence.toLine; ln++) {
      const l = doc.line(ln);
      const cls = [
        'jot-code-line',
        ln === fence.fromLine ? 'jot-code-first' : '',
        ln === fence.toLine ? 'jot-code-last' : '',
      ]
        .filter(Boolean)
        .join(' ');
      push(l.from, l.from, Decoration.line({ class: cls }), 0);

      if (
        cfg.showCodeLineNumbers &&
        ln > fence.fromLine &&
        ln < fence.toLine
      ) {
        push(
          l.from,
          l.from,
          Decoration.widget({
            widget: new CodeLineNumberWidget(ln - fence.fromLine),
            side: -1,
          }),
          1,
        );
      }
    }

    // Replace opening fence line text with sleek Language + Copy Header when cursor isn't on line 1
    if (!cursorOnLine(state, fence.fromLine)) {
      push(
        openLine.from,
        openLine.to,
        Decoration.replace({
          widget: new CodeFenceHeaderWidget(
            fence.lang,
            fence.code,
            openLine.from,
            openLine.to,
            fence.fenceChars,
          ),
        }),
        2,
      );
    }

    // Hide closing ``` line text cleanly when cursor isn't on closing line
    if (fence.toLine > fence.fromLine && !cursorOnLine(state, fence.toLine)) {
      push(closeLine.from, closeLine.to, Decoration.replace({}), 2);
    }

    // Mermaid live preview beneath source when editing
    if (isMermaid && isActive) {
      push(
        fence.to,
        fence.to,
        Decoration.widget({
          widget: new MermaidWidget(fence.code, fence.from, cfg.isDark, true),
          block: true,
          side: 1,
        }),
        3,
      );
    }
  }

  // 5. [TOC] lines
  for (const ln of struct.tocLines) {
    if (replacedLines.has(ln)) continue;
    const line = doc.line(ln);
    if (!selectionOverlaps(state, line.from, line.to)) {
      push(
        line.from,
        line.to,
        Decoration.replace({
          widget: new TocWidget(struct.headings, line.from),
          block: true,
        }),
        1,
      );
      replacedLines.add(ln);
    }
  }

  // 6. Horizontal Rules
  for (const ln of struct.hrLines) {
    if (replacedLines.has(ln)) continue;
    const line = doc.line(ln);
    if (!selectionOverlaps(state, line.from, line.to)) {
      push(
        line.from,
        line.to,
        Decoration.replace({
          widget: new HorizontalRuleWidget(line.from),
          block: true,
        }),
        1,
      );
      replacedLines.add(ln);
    }
  }

  // 7. GitHub Alert Callout Blocks
  const alertLineMap = new Map<number, { kind: string; isFirst: boolean; isLast: boolean }>();
  for (const alert of struct.alerts) {
    for (let ln = alert.fromLine; ln <= alert.toLine; ln++) {
      if (replacedLines.has(ln)) continue;
      alertLineMap.set(ln, {
        kind: alert.kind,
        isFirst: ln === alert.fromLine,
        isLast: ln === alert.toLine,
      });
      const l = doc.line(ln);
      const cls = [
        'jot-alert',
        `jot-alert--${alert.kind}`,
        ln === alert.fromLine ? 'jot-alert-first' : '',
        ln === alert.toLine ? 'jot-alert-last' : '',
      ]
        .filter(Boolean)
        .join(' ');
      push(l.from, l.from, Decoration.line({ class: cls }), 0);

      if (ln === alert.titleLine && !selectionOverlaps(state, l.from, l.to)) {
        push(
          l.from,
          l.to,
          Decoration.replace({
            widget: new AlertBadgeWidget(alert.kind, l.from),
          }),
          2,
        );
      }
    }
  }

  // 8. Headings H1..H6 + Optional Auto-Numbering
  for (const h of struct.headings) {
    if (replacedLines.has(h.line)) continue;
    const l = doc.line(h.line);
    push(l.from, l.from, Decoration.line({ class: `jot-h${h.level}` }), 0);
    if (cfg.autoNumbering) {
      const m = l.text.match(/^(\s{0,3}#{1,6}\s+)/);
      if (m) {
        const insertPos = l.from + m[1].length;
        push(
          insertPos,
          insertPos,
          Decoration.widget({
            widget: new HeadingNumberWidget(h.numberLabel),
            side: -1,
          }),
          1,
        );
      }
    }
  }

  // 9. Plain Blockquotes & Task-done lines
  const fenceLines = new Set<number>();
  for (const f of struct.fences) {
    for (let ln = f.fromLine; ln <= f.toLine; ln++) fenceLines.add(ln);
  }
  for (let ln = 1; ln <= doc.lines; ln++) {
    if (replacedLines.has(ln) || fenceLines.has(ln)) continue;
    const l = doc.line(ln);
    const trimmed = l.text.trimStart();
    if (!alertLineMap.has(ln) && /^>\s?/.test(trimmed)) {
      push(l.from, l.from, Decoration.line({ class: 'jot-blockquote' }), 0);
    }
    if (/^\s*[-*+]\s+\[[xX]\]\s+/.test(l.text)) {
      push(l.from, l.from, Decoration.line({ class: 'jot-task-done' }), 0);
    }
  }

  // 10. Focus Mode active-block line class (skipping replaced multi-line widgets)
  if (cfg.focusMode && focusStartLine > 0) {
    for (let ln = focusStartLine; ln <= focusEndLine; ln++) {
      if (replacedLines.has(ln)) continue;
      const l = doc.line(ln);
      push(l.from, l.from, Decoration.line({ class: 'jot-active-block' }), -10);
    }
  }

  return compileDecos(items);
}

function compileDecos(items: RawDeco[]): DecorationSet {
  items.sort(
    (a, b) =>
      a.from - b.from ||
      a.deco.startSide - b.deco.startSide ||
      a.order - b.order ||
      a.to - b.to,
  );
  const builder = new RangeSetBuilder<Decoration>();
  let lastBlockReplaceEnd = -1;
  for (const it of items) {
    if (it.from < lastBlockReplaceEnd) {
      continue;
    }
    if (it.deco.spec.block && it.from < it.to) {
      lastBlockReplaceEnd = it.to;
    }
    builder.add(it.from, it.to, it.deco);
  }
  return builder.finish();
}

export const blockDecorationsField = StateField.define<DecorationSet>({
  create(state) {
    return buildBlockDecorations(state);
  },
  update(prev, tr) {
    if (
      tr.docChanged ||
      tr.selection ||
      tr.reconfigured
    ) {
      return buildBlockDecorations(tr.state);
    }
    return prev;
  },
  provide: (f) => EditorView.decorations.from(f),
});

/* ============================================================================
 * Viewport-scoped Inline Live-Preview Plugin (Cursor-Aware Expand / Collapse)
 * ============================================================================ */

function buildInlineDecorations(view: EditorView): DecorationSet {
  const state = view.state;
  const cfg = state.facet(livePreviewConfigFacet);
  if (cfg.sourceMode) return Decoration.none;

  const struct = state.field(documentStructureField);
  const skipLines = new Set<number>();
  if (struct.frontMatter) {
    for (let ln = struct.frontMatter.fromLine; ln <= struct.frontMatter.toLine; ln++) {
      skipLines.add(ln);
    }
  }
  for (const f of struct.fences) {
    for (let ln = f.fromLine; ln <= f.toLine; ln++) skipLines.add(ln);
  }
  for (const m of struct.mathBlocks) {
    for (let ln = m.fromLine; ln <= m.toLine; ln++) skipLines.add(ln);
  }
  for (const t of struct.tables) {
    for (let ln = t.fromLine; ln <= t.toLine; ln++) skipLines.add(ln);
  }
  for (const ln of struct.tocLines) skipLines.add(ln);
  for (const ln of struct.hrLines) skipLines.add(ln);
  const alertTitleLines = new Set(struct.alerts.map((a) => a.titleLine));

  const decos: Array<{ from: number; to: number; deco: Decoration }> = [];
  const doc = state.doc;

  const addHideOrMeta = (from: number, to: number, active: boolean) => {
    if (from >= to) return;
    if (active) {
      decos.push({ from, to, deco: Decoration.mark({ class: 'jot-md-meta' }) });
    } else {
      decos.push({ from, to, deco: Decoration.replace({}) });
    }
  };

  for (const range of view.visibleRanges) {
    const startLine = doc.lineAt(range.from).number;
    const endLine = doc.lineAt(range.to).number;

    for (let ln = startLine; ln <= endLine; ln++) {
      if (skipLines.has(ln) || alertTitleLines.has(ln)) continue;
      const line = doc.line(ln);
      const text = line.text;
      if (!text) continue;

      const lineActive = selectionOverlaps(state, line.from, line.to);

      // 1. Heading `# ` marker
      const hMatch = text.match(/^(\s{0,3}#{1,6}\s+)/);
      if (hMatch) {
        addHideOrMeta(line.from, line.from + hMatch[1].length, lineActive);
      }

      // 2. Blockquote `> ` marker
      const qMatch = text.match(/^(\s*>\s?)/);
      if (qMatch) {
        addHideOrMeta(line.from, line.from + qMatch[1].length, lineActive);
      }

      // 3. Task list `- [ ] ` / `- [x] `
      const taskMatch = text.match(/^(\s*)([-*+]\s+)(\[([ xX])\])(\s+)/);
      if (taskMatch) {
        const indentLen = taskMatch[1].length;
        const bulletLen = taskMatch[2].length;
        const boxLen = taskMatch[3].length;
        const checked = taskMatch[4].toLowerCase() === 'x';
        const markerStart = line.from + indentLen;
        const boxStart = markerStart + bulletLen;
        const boxEnd = boxStart + boxLen;
        const replaceEnd = boxEnd + taskMatch[5].length;
        const markerActive = selectionOverlaps(state, markerStart, replaceEnd);
        if (!markerActive) {
          decos.push({
            from: markerStart,
            to: replaceEnd,
            deco: Decoration.replace({
              widget: new TaskCheckboxWidget(checked, boxStart, boxEnd),
            }),
          });
        } else {
          decos.push({
            from: markerStart,
            to: boxEnd,
            deco: Decoration.mark({ class: 'jot-md-meta' }),
          });
        }
      } else {
        // 4. Unordered list bullet `- ` / `* ` / `+ `
        const ulMatch = text.match(/^(\s*)([-*+])(\s+)/);
        if (ulMatch) {
          const indentLen = ulMatch[1].length;
          const depth = Math.floor(indentLen / 2);
          const mStart = line.from + indentLen;
          const mEnd = mStart + ulMatch[2].length + ulMatch[3].length;
          if (!selectionOverlaps(state, mStart, mEnd)) {
            decos.push({
              from: mStart,
              to: mEnd,
              deco: Decoration.replace({ widget: new BulletWidget(depth) }),
            });
          } else {
            decos.push({
              from: mStart,
              to: mEnd,
              deco: Decoration.mark({ class: 'jot-md-meta' }),
            });
          }
        } else {
          // 5. Ordered list `1. `
          const olMatch = text.match(/^(\s*)(\d+\.)(\s+)/);
          if (olMatch) {
            const mStart = line.from + olMatch[1].length;
            const mEnd = mStart + olMatch[2].length;
            decos.push({
              from: mStart,
              to: mEnd,
              deco: Decoration.mark({ class: 'jot-ordered-num' }),
            });
          }
        }
      }

      // Track ranges occupied by inline code/math/images so nested markdown regexes skip them
      const protectedRanges: Array<[number, number]> = [];
      const isProtected = (s: number, e: number) =>
        protectedRanges.some(([ps, pe]) => s < pe && e > ps);

      // 6. Inline Code: `code`
      const codeRe = /(`+)([^`\n]+?)\1/g;
      let m: RegExpExecArray | null;
      while ((m = codeRe.exec(text)) !== null) {
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const ticks = m[1].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        protectedRanges.push([m.index, m.index + m[0].length]);
        addHideOrMeta(fullFrom, fullFrom + ticks, active);
        decos.push({
          from: fullFrom + ticks,
          to: fullTo - ticks,
          deco: Decoration.mark({ class: 'jot-inline-code' }),
        });
        addHideOrMeta(fullTo - ticks, fullTo, active);
      }

      // 7. Inline Math: $formula$
      const mathRe = /(?<!\\)\$(?!\$)([^$\n]+?)(?<!\\)\$(?!\$)/g;
      while ((m = mathRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        protectedRanges.push([m.index, m.index + m[0].length]);
        if (!active) {
          decos.push({
            from: fullFrom,
            to: fullTo,
            deco: Decoration.replace({
              widget: new InlineMathWidget(m[1].trim(), fullFrom),
            }),
          });
        } else {
          decos.push({ from: fullFrom, to: fullFrom + 1, deco: Decoration.mark({ class: 'jot-md-meta' }) });
          decos.push({ from: fullTo - 1, to: fullTo, deco: Decoration.mark({ class: 'jot-md-meta' }) });
        }
      }

      // 8. Images: ![alt](src)
      const imgRe = /!\[([^\]]*)\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g;
      while ((m = imgRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        protectedRanges.push([m.index, m.index + m[0].length]);
        if (!active) {
          decos.push({
            from: fullFrom,
            to: fullTo,
            deco: Decoration.replace({
              widget: new ImageWidget(m[1], m[2], fullFrom, fullTo, cfg.docPath),
            }),
          });
        } else {
          decos.push({ from: fullFrom, to: fullTo, deco: Decoration.mark({ class: 'jot-md-meta' }) });
        }
      }

      // 9. Links: [label](url)
      const linkRe = /(?<!!)\[([^\]]+)\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g;
      while ((m = linkRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const labelFrom = fullFrom + 1;
        const labelTo = labelFrom + m[1].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        protectedRanges.push([m.index, m.index + m[0].length]);
        addHideOrMeta(fullFrom, labelFrom, active);
        decos.push({
          from: labelFrom,
          to: labelTo,
          deco: Decoration.mark({
            class: 'jot-link',
            attributes: { 'data-href': m[2], title: `${m[2]} (Cmd/Ctrl+Click to open)` },
          }),
        });
        addHideOrMeta(labelTo, fullTo, active);
      }

      // 10. Bold + Italic: ***text***
      const biRe = /(\*\*\*|___)(?=\S)(.+?)(?<=\S)\1/g;
      while ((m = biRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        protectedRanges.push([m.index, m.index + m[0].length]);
        addHideOrMeta(fullFrom, fullFrom + 3, active);
        decos.push({
          from: fullFrom + 3,
          to: fullTo - 3,
          deco: Decoration.mark({ class: 'jot-strong jot-em' }),
        });
        addHideOrMeta(fullTo - 3, fullTo, active);
      }

      // 11. Bold: **text** or __text__
      const boldRe = /(\*\*|__)(?=\S)(.+?)(?<=\S)\1/g;
      while ((m = boldRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        protectedRanges.push([m.index, m.index + m[0].length]);
        addHideOrMeta(fullFrom, fullFrom + 2, active);
        decos.push({
          from: fullFrom + 2,
          to: fullTo - 2,
          deco: Decoration.mark({ class: 'jot-strong' }),
        });
        addHideOrMeta(fullTo - 2, fullTo, active);
      }

      // 12. Italic: *text* or _text_
      const emRe = /(?<!\*)\*(?!\*)([^*\n]+?)(?<!\*)\*(?!\*)|(?<!\w)_([^_\n]+?)_(?!\w)/g;
      while ((m = emRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        addHideOrMeta(fullFrom, fullFrom + 1, active);
        decos.push({
          from: fullFrom + 1,
          to: fullTo - 1,
          deco: Decoration.mark({ class: 'jot-em' }),
        });
        addHideOrMeta(fullTo - 1, fullTo, active);
      }

      // 13. Strikethrough: ~~text~~
      const strikeRe = /~~([^~\n]+?)~~/g;
      while ((m = strikeRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        addHideOrMeta(fullFrom, fullFrom + 2, active);
        decos.push({
          from: fullFrom + 2,
          to: fullTo - 2,
          deco: Decoration.mark({ class: 'jot-strike' }),
        });
        addHideOrMeta(fullTo - 2, fullTo, active);
      }

      // 14. Highlight: ==text==
      const hlRe = /==([^=\n]+?)==/g;
      while ((m = hlRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        addHideOrMeta(fullFrom, fullFrom + 2, active);
        decos.push({
          from: fullFrom + 2,
          to: fullTo - 2,
          deco: Decoration.mark({ class: 'jot-highlight' }),
        });
        addHideOrMeta(fullTo - 2, fullTo, active);
      }

      // 15. Underline: <u>text</u>
      const uRe = /<u>([^<\n]+?)<\/u>/g;
      while ((m = uRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        addHideOrMeta(fullFrom, fullFrom + 3, active);
        decos.push({
          from: fullFrom + 3,
          to: fullTo - 4,
          deco: Decoration.mark({ class: 'jot-underline' }),
        });
        addHideOrMeta(fullTo - 4, fullTo, active);
      }

      // 16. Superscript ^text^ & Subscript ~text~
      const supRe = /\^([^\s^\n]+?)\^/g;
      while ((m = supRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        addHideOrMeta(fullFrom, fullFrom + 1, active);
        decos.push({
          from: fullFrom + 1,
          to: fullTo - 1,
          deco: Decoration.mark({ class: 'jot-sup' }),
        });
        addHideOrMeta(fullTo - 1, fullTo, active);
      }
      const subRe = /(?<!~)~([^\s~\n]+?)~(?!~)/g;
      while ((m = subRe.exec(text)) !== null) {
        if (isProtected(m.index, m.index + m[0].length)) continue;
        const fullFrom = line.from + m.index;
        const fullTo = fullFrom + m[0].length;
        const active = selectionOverlaps(state, fullFrom, fullTo);
        addHideOrMeta(fullFrom, fullFrom + 1, active);
        decos.push({
          from: fullFrom + 1,
          to: fullTo - 1,
          deco: Decoration.mark({ class: 'jot-sub' }),
        });
        addHideOrMeta(fullTo - 1, fullTo, active);
      }
    }
  }

  decos.sort(
    (a, b) => a.from - b.from || a.deco.startSide - b.deco.startSide || a.to - b.to,
  );
  const builder = new RangeSetBuilder<Decoration>();
  let replaceEnd = -1;
  for (const d of decos) {
    const isReplace =
      d.deco.spec.widget !== undefined ||
      (d.deco.spec.inclusive === undefined && !d.deco.spec.class);
    if (d.from < replaceEnd) continue;
    builder.add(d.from, d.to, d.deco);
    if (isReplace && d.to > d.from) {
      replaceEnd = Math.max(replaceEnd, d.to);
    }
  }
  return builder.finish();
}

export const inlineLivePreviewPlugin = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = buildInlineDecorations(view);
    }
    update(update: ViewUpdate) {
      if (
        update.docChanged ||
        update.selectionSet ||
        update.viewportChanged ||
        update.startState.facet(livePreviewConfigFacet) !==
          update.state.facet(livePreviewConfigFacet)
      ) {
        this.decorations = buildInlineDecorations(update.view);
      }
    }
  },
  {
    decorations: (v) => v.decorations,
  },
);

/* ============================================================================
 * Typewriter Mode Smooth Vertical Centering
 * ============================================================================ */

export const typewriterPlugin = ViewPlugin.fromClass(
  class {
    update(update: ViewUpdate) {
      const cfg = update.state.facet(livePreviewConfigFacet);
      if (!cfg.typewriterMode) return;
      if (!update.selectionSet && !update.docChanged) return;
      const head = update.state.selection.main.head;
      requestAnimationFrame(() => {
        const coords = update.view.coordsAtPos(head);
        if (!coords) return;
        const scroller = update.view.scrollDOM;
        const rect = scroller.getBoundingClientRect();
        const targetY = rect.top + rect.height * 0.45;
        const delta = coords.top - targetY;
        if (Math.abs(delta) > 8) {
          scroller.scrollTop += delta;
        }
      });
    }
  },
);

/* ============================================================================
 * Smart List Continuation, Indentation & Auto-Pair Markdown / Brackets
 * ============================================================================ */

export const smartMarkdownKeymap = keymap.of([
  {
    key: 'Enter',
    run(view) {
      const sel = view.state.selection.main;
      if (!sel.empty) return false;
      const line = view.state.doc.lineAt(sel.head);
      if (sel.head < line.from) return false;

      // Task list continuation
      const taskM = line.text.match(/^(\s*)([-*+])\s+\[[ xX]\]\s+(.*)$/);
      if (taskM) {
        if (taskM[3].trim() === '' && sel.head === line.to) {
          view.dispatch({
            changes: { from: line.from, to: line.to, insert: '' },
            selection: { anchor: line.from },
          });
          return true;
        }
        const prefix = `${taskM[1]}${taskM[2]} [ ] `;
        view.dispatch({
          changes: { from: sel.head, to: sel.head, insert: `\n${prefix}` },
          selection: { anchor: sel.head + 1 + prefix.length },
        });
        return true;
      }

      // Unordered list continuation
      const ulM = line.text.match(/^(\s*)([-*+])\s+(.*)$/);
      if (ulM) {
        if (ulM[3].trim() === '' && sel.head === line.to) {
          view.dispatch({
            changes: { from: line.from, to: line.to, insert: '' },
            selection: { anchor: line.from },
          });
          return true;
        }
        const prefix = `${ulM[1]}${ulM[2]} `;
        view.dispatch({
          changes: { from: sel.head, to: sel.head, insert: `\n${prefix}` },
          selection: { anchor: sel.head + 1 + prefix.length },
        });
        return true;
      }

      // Ordered list continuation
      const olM = line.text.match(/^(\s*)(\d+)\.\s+(.*)$/);
      if (olM) {
        if (olM[3].trim() === '' && sel.head === line.to) {
          view.dispatch({
            changes: { from: line.from, to: line.to, insert: '' },
            selection: { anchor: line.from },
          });
          return true;
        }
        const nextNum = parseInt(olM[2], 10) + 1;
        const prefix = `${olM[1]}${nextNum}. `;
        view.dispatch({
          changes: { from: sel.head, to: sel.head, insert: `\n${prefix}` },
          selection: { anchor: sel.head + 1 + prefix.length },
        });
        return true;
      }

      // Blockquote continuation
      const qM = line.text.match(/^(\s*>\s?)(.*)$/);
      if (qM) {
        if (qM[2].trim() === '' && sel.head === line.to) {
          view.dispatch({
            changes: { from: line.from, to: line.to, insert: '' },
            selection: { anchor: line.from },
          });
          return true;
        }
        const prefix = qM[1];
        view.dispatch({
          changes: { from: sel.head, to: sel.head, insert: `\n${prefix}` },
          selection: { anchor: sel.head + 1 + prefix.length },
        });
        return true;
      }

      return false;
    },
  },
  {
    key: 'Tab',
    run(view) {
      const sel = view.state.selection.main;
      const line = view.state.doc.lineAt(sel.head);
      if (/^\s*([-*+]|\d+\.)\s+/.test(line.text)) {
        view.dispatch({
          changes: { from: line.from, to: line.from, insert: '  ' },
          selection: EditorSelection.cursor(sel.head + 2),
        });
        return true;
      }
      return false;
    },
  },
  {
    key: 'Shift-Tab',
    run(view) {
      const sel = view.state.selection.main;
      const line = view.state.doc.lineAt(sel.head);
      if (/^  /.test(line.text)) {
        view.dispatch({
          changes: { from: line.from, to: line.from + 2, insert: '' },
          selection: EditorSelection.cursor(Math.max(line.from, sel.head - 2)),
        });
        return true;
      }
      return false;
    },
  },
]);

const BRACKET_PAIRS: Record<string, string> = {
  '(': ')',
  '[': ']',
  '{': '}',
  '"': '"',
  '（': '）',
  '「': '」',
  '【': '】',
};

const MD_PAIRS: Record<string, string> = {
  '*': '*',
  '`': '`',
  '$': '$',
  '~': '~',
};

export const autoPairInputHandler = EditorView.inputHandler.of((view, from, to, text) => {
  const cfg = view.state.facet(livePreviewConfigFacet);
  if (text.length !== 1) return false;

  const pairBracket = cfg.autoPairBrackets ? BRACKET_PAIRS[text] : undefined;
  const pairMd = cfg.autoPairMarkdown ? MD_PAIRS[text] : undefined;
  const close = pairBracket ?? pairMd;
  if (!close) return false;

  // Wrap non-empty selection cleanly
  if (from !== to) {
    const selected = view.state.sliceDoc(from, to);
    view.dispatch({
      changes: { from, to, insert: `${text}${selected}${close}` },
      selection: EditorSelection.range(from + 1, to + 1),
    });
    return true;
  }

  // Skip over matching closing character when already present
  const nextChar = view.state.sliceDoc(from, Math.min(view.state.doc.length, from + 1));
  if (text === close && nextChar === close && (text === '"' || text === '`' || text === '$')) {
    view.dispatch({ selection: { anchor: from + 1 } });
    return true;
  }

  // Avoid auto-pairing `*` at start of line (list bullet!)
  if (text === '*') {
    const line = view.state.doc.lineAt(from);
    if (line.text.slice(0, from - line.from).trim() === '') return false;
  }

  view.dispatch({
    changes: { from, to, insert: `${text}${close}` },
    selection: { anchor: from + 1 },
  });
  return true;
});

/* ============================================================================
 * Clickable Links Handler
 * ============================================================================ */

export const linkClickHandler = EditorView.domEventHandlers({
  mousedown(event) {
    const target = event.target as HTMLElement | null;
    const linkEl = target?.closest<HTMLElement>('.jot-link[data-href]');
    if (!linkEl) return false;
    if (event.metaKey || event.ctrlKey) {
      const href = linkEl.getAttribute('data-href');
      if (href) {
        event.preventDefault();
        void hostBridge.openExternalUrl(href);
        return true;
      }
    }
    return false;
  },
});

export function createLivePreviewExtension(config: LivePreviewConfig): Extension {
  return [
    livePreviewConfigFacet.of(config),
    syntaxHighlighting(jotHighlightStyle),
    documentStructureField,
    blockDecorationsField,
    inlineLivePreviewPlugin,
    typewriterPlugin,
    smartMarkdownKeymap,
    autoPairInputHandler,
    linkClickHandler,
  ];
}
