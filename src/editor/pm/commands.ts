import {
  setBlockType,
  toggleMark,
  wrapIn,
  lift,
} from 'prosemirror-commands';
import { wrapInList } from 'prosemirror-schema-list';
import {
  addColumnAfter,
  addColumnBefore,
  addRowAfter,
  addRowBefore,
  deleteColumn,
  deleteRow,
  deleteTable,
  isInTable,
  setCellAttr,
} from 'prosemirror-tables';
import { TextSelection } from 'prosemirror-state';
import type { EditorView } from 'prosemirror-view';
import { jotSchema } from '@/editor/pm/schema';

export function pmSetHeading(view: EditorView, level: number): void {
  const { $from } = view.state.selection;
  const isSame =
    $from.parent.type === jotSchema.nodes.heading &&
    Number($from.parent.attrs.level) === level;
  const cmd =
    level === 0 || isSame
      ? setBlockType(jotSchema.nodes.paragraph)
      : setBlockType(jotSchema.nodes.heading, { level });
  cmd(view.state, view.dispatch);
  view.focus();
}

export function pmAdjustHeading(view: EditorView, delta: 1 | -1): void {
  const { $from } = view.state.selection;
  const cur =
    $from.parent.type === jotSchema.nodes.heading
      ? Number($from.parent.attrs.level)
      : 0;
  const next = Math.max(0, Math.min(6, cur + delta));
  pmSetHeading(view, next);
}

export function pmToggleMark(
  view: EditorView,
  markName: 'strong' | 'em' | 'underline' | 'code' | 'strike' | 'highlight' | 'sup' | 'sub',
): void {
  const markType = jotSchema.marks[markName];
  if (!markType) return;
  toggleMark(markType)(view.state, view.dispatch);
  view.focus();
}

export function pmInsertHyperlink(view: EditorView): void {
  const { from, to, empty } = view.state.selection;
  const selected = empty ? '' : view.state.doc.textBetween(from, to);
  const defaultUrl = /^https?:\/\//i.test(selected.trim()) ? selected.trim() : 'https://';
  const href = window.prompt('URL:', defaultUrl);
  if (!href) {
    view.focus();
    return;
  }
  const linkMark = jotSchema.marks.link.create({ href });
  if (empty) {
    const label = href;
    const tr = view.state.tr.insert(from, jotSchema.text(label, [linkMark]));
    view.dispatch(tr);
  } else {
    view.dispatch(view.state.tr.addMark(from, to, linkMark));
  }
  view.focus();
}

export function pmInsertImage(view: EditorView, src?: string, alt = 'image'): void {
  const finalSrc = src ?? window.prompt('Image URL or local path:', '');
  if (!finalSrc) {
    view.focus();
    return;
  }
  const imgNode = jotSchema.nodes.image.create({ src: finalSrc, alt });
  view.dispatch(view.state.tr.replaceSelectionWith(imgNode).scrollIntoView());
  view.focus();
}

export function pmInsertInlineMath(view: EditorView): void {
  const { from, to, empty } = view.state.selection;
  const formula = empty ? 'x^2' : view.state.doc.textBetween(from, to);
  const node = jotSchema.nodes.inline_math.create({ formula });
  view.dispatch(view.state.tr.replaceSelectionWith(node).scrollIntoView());
  view.focus();
}

export function pmToggleQuote(view: EditorView): void {
  const { $from } = view.state.selection;
  for (let d = $from.depth; d > 0; d--) {
    if ($from.node(d).type === jotSchema.nodes.blockquote) {
      lift(view.state, view.dispatch);
      view.focus();
      return;
    }
  }
  wrapIn(jotSchema.nodes.blockquote)(view.state, view.dispatch);
  view.focus();
}

export function pmToggleList(view: EditorView, kind: 'ul' | 'ol' | 'task'): void {
  if (kind === 'ul') {
    wrapInList(jotSchema.nodes.bullet_list)(view.state, view.dispatch);
  } else if (kind === 'ol') {
    wrapInList(jotSchema.nodes.ordered_list)(view.state, view.dispatch);
  } else {
    const { $from } = view.state.selection;
    const text = $from.parent.textContent;
    const blockPos = $from.before($from.depth);
    const blockEnd = $from.after($from.depth);
    const taskList = jotSchema.nodes.task_list.create(null, [
      jotSchema.nodes.task_item.create({ checked: false }, [
        jotSchema.nodes.paragraph.create(null, text ? [jotSchema.text(text)] : []),
      ]),
    ]);
    const tr = view.state.tr.replaceWith(blockPos, blockEnd, taskList);
    tr.setSelection(TextSelection.create(tr.doc, blockPos + 3 + text.length));
    view.dispatch(tr);
  }
  view.focus();
}

export function pmInsertTable(view: EditorView, cols = 3, rows = 3): void {
  const makeCell = (isHeader: boolean, text: string) => {
    const type = isHeader ? jotSchema.nodes.table_header : jotSchema.nodes.table_cell;
    return type.create(null, [
      jotSchema.nodes.paragraph.create(null, text ? [jotSchema.text(text)] : []),
    ]);
  };
  const headerRow = jotSchema.nodes.table_row.create(
    null,
    Array.from({ length: cols }, (_, c) => makeCell(true, `Header ${c + 1}`)),
  );
  const bodyRows = Array.from({ length: Math.max(1, rows - 1) }, () =>
    jotSchema.nodes.table_row.create(
      null,
      Array.from({ length: cols }, () => makeCell(false, '')),
    ),
  );
  const table = jotSchema.nodes.table.create(null, [headerRow, ...bodyRows]);
  const { $to } = view.state.selection;
  const insertPos = $to.depth >= 1 ? $to.after(1) : view.state.doc.content.size;
  const tr = view.state.tr.insert(insertPos, [table, jotSchema.nodes.paragraph.create()]);
  tr.setSelection(TextSelection.create(tr.doc, insertPos + 4));
  view.dispatch(tr.scrollIntoView());
  view.focus();
}

function insertBlockAfterSelection(view: EditorView, node: ReturnType<typeof jotSchema.nodes.paragraph.create>, focusOffset = 1): void {
  const { $from } = view.state.selection;
  const isEmptyPara =
    $from.parent.type === jotSchema.nodes.paragraph && $from.parent.textContent.trim() === '';
  if (isEmptyPara && $from.depth === 1) {
    const pos = $from.before(1);
    const end = $from.after(1);
    const tr = view.state.tr.replaceWith(pos, end, [node, jotSchema.nodes.paragraph.create()]);
    if (focusOffset > 0 && pos + focusOffset < tr.doc.content.size) {
      tr.setSelection(TextSelection.near(tr.doc.resolve(pos + focusOffset)));
    }
    view.dispatch(tr.scrollIntoView());
  } else {
    const pos = $from.depth >= 1 ? $from.after(1) : view.state.doc.content.size;
    const tr = view.state.tr.insert(pos, [node, jotSchema.nodes.paragraph.create()]);
    if (focusOffset > 0 && pos + focusOffset < tr.doc.content.size) {
      tr.setSelection(TextSelection.near(tr.doc.resolve(pos + focusOffset)));
    }
    view.dispatch(tr.scrollIntoView());
  }
  view.focus();
}

export function pmInsertCodeFence(view: EditorView, language = ''): void {
  const { from, to, empty } = view.state.selection;
  const text = empty ? '' : view.state.doc.textBetween(from, to, '\n');
  const codeNode = jotSchema.nodes.code_block.create(
    { language },
    text ? [jotSchema.text(text)] : [],
  );
  insertBlockAfterSelection(view, codeNode, 1);
}

export function pmInsertMathBlock(view: EditorView): void {
  const math = jotSchema.nodes.math_block.create({ formula: '\\sum_{i=1}^{n} x_i' });
  insertBlockAfterSelection(view, math, 0);
}

export function pmInsertMermaid(view: EditorView): void {
  const mmd = jotSchema.nodes.mermaid_block.create({
    code: 'flowchart LR\n    A[Start] --> B[Process] --> C[Done]',
  });
  insertBlockAfterSelection(view, mmd, 0);
}

export function pmInsertAlert(
  view: EditorView,
  kind: 'note' | 'tip' | 'important' | 'warning' | 'caution',
): void {
  const alertNode = jotSchema.nodes.alert.create({ kind }, [
    jotSchema.nodes.paragraph.create(null, [jotSchema.text('')]),
  ]);
  insertBlockAfterSelection(view, alertNode, 2);
}

export function pmInsertHorizontalRule(view: EditorView): void {
  insertBlockAfterSelection(view, jotSchema.nodes.horizontal_rule.create(), 2);
}

export function pmInsertToc(view: EditorView): void {
  insertBlockAfterSelection(view, jotSchema.nodes.toc.create(), 2);
}

export function pmInsertFrontMatter(view: EditorView): void {
  const first = view.state.doc.firstChild;
  if (first && first.type === jotSchema.nodes.front_matter) return;
  const today = new Date().toISOString().slice(0, 10);
  const fm = jotSchema.nodes.front_matter.create({
    content: `title: Untitled\ndate: ${today}\ntags: []`,
  });
  view.dispatch(view.state.tr.insert(0, fm).scrollIntoView());
  view.focus();
}

export function pmClearFormat(view: EditorView): void {
  const { from, to, empty } = view.state.selection;
  let tr = view.state.tr;
  if (!empty) {
    for (const mark of Object.values(jotSchema.marks)) {
      tr = tr.removeMark(from, to, mark);
    }
    view.dispatch(tr);
  }
  setBlockType(jotSchema.nodes.paragraph)(view.state, view.dispatch);
  view.focus();
}

export function pmAddCjkSpacing(view: EditorView): void {
  let tr = view.state.tr;
  const replacements: Array<{ from: number; to: number; text: string; marks: typeof view.state.doc.marks }> = [];
  view.state.doc.descendants((node, pos) => {
    if (!node.isText || !node.text) return;
    const spaced = node.text
      .replace(/([\u4e00-\u9fff\u3400-\u4dbf])([A-Za-z0-9])/g, '$1 $2')
      .replace(/([A-Za-z0-9])([\u4e00-\u9fff\u3400-\u4dbf])/g, '$1 $2');
    if (spaced !== node.text) {
      replacements.push({ from: pos, to: pos + node.text.length, text: spaced, marks: node.marks });
    }
  });
  for (let i = replacements.length - 1; i >= 0; i--) {
    const r = replacements[i];
    tr = tr.replaceWith(r.from, r.to, jotSchema.text(r.text, r.marks));
  }
  if (replacements.length > 0) view.dispatch(tr);
  view.focus();
}

export function pmMoveTopBlock(view: EditorView, dir: -1 | 1): void {
  const { $from } = view.state.selection;
  if ($from.depth < 1) return;
  const idx = $from.index(0);
  const doc = view.state.doc;
  const targetIdx = idx + dir;
  if (targetIdx < 0 || targetIdx >= doc.childCount) return;

  const curStart = $from.before(1);
  const curNode = doc.child(idx);
  const otherNode = doc.child(targetIdx);
  if (otherNode.type === jotSchema.nodes.front_matter) return;

  if (dir === -1) {
    const otherStart = curStart - otherNode.nodeSize;
    const tr = view.state.tr.replaceWith(otherStart, curStart + curNode.nodeSize, [
      curNode,
      otherNode,
    ]);
    tr.setSelection(TextSelection.near(tr.doc.resolve(otherStart + 1)));
    view.dispatch(tr.scrollIntoView());
  } else {
    const otherEnd = curStart + curNode.nodeSize + otherNode.nodeSize;
    const tr = view.state.tr.replaceWith(curStart, otherEnd, [otherNode, curNode]);
    tr.setSelection(TextSelection.near(tr.doc.resolve(curStart + otherNode.nodeSize + 1)));
    view.dispatch(tr.scrollIntoView());
  }
  view.focus();
}

export function pmTableAction(
  view: EditorView,
  action:
    | 'addRowBefore'
    | 'addRowAfter'
    | 'deleteRow'
    | 'addColBefore'
    | 'addColAfter'
    | 'deleteCol'
    | 'deleteTable'
    | 'alignLeft'
    | 'alignCenter'
    | 'alignRight',
): void {
  if (!isInTable(view.state)) return;
  const map = {
    addRowBefore,
    addRowAfter,
    deleteRow,
    addColBefore: addColumnBefore,
    addColAfter: addColumnAfter,
    deleteCol: deleteColumn,
    deleteTable,
    alignLeft: setCellAttr('align', 'left'),
    alignCenter: setCellAttr('align', 'center'),
    alignRight: setCellAttr('align', 'right'),
  };
  map[action](view.state, view.dispatch);
  view.focus();
}
