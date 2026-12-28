import {
  InputRule,
  inputRules,
  textblockTypeInputRule,
  wrappingInputRule,
} from 'prosemirror-inputrules';
import { keymap } from 'prosemirror-keymap';
import {
  baseKeymap,
  chainCommands,
  exitCode,
  lift,
  newlineInCode,
  selectParentNode,
  setBlockType,
} from 'prosemirror-commands';
import { liftListItem, sinkListItem, splitListItem } from 'prosemirror-schema-list';
import { undo, redo } from 'prosemirror-history';
import { goToNextCell } from 'prosemirror-tables';
import {
  EditorState,
  Plugin,
  PluginKey,
  TextSelection,
  type Command,
} from 'prosemirror-state';
import { Decoration, DecorationSet, type EditorView } from 'prosemirror-view';
import { jotSchema } from '@/editor/pm/schema';
import { hostBridge } from '@/services/hostBridge';

/* ============================================================================
 * 1. Instant Markdown Input Rules
 * ============================================================================ */

function inlineMarkInputRule(
  regex: RegExp,
  markType: typeof jotSchema.marks.strong,
): InputRule {
  return new InputRule(regex, (state, match, start, end) => {
    const full = match[0];
    const inner = match[1];
    if (!inner) return null;
    // Preserve optional leading guard char (e.g. non-* before *italic*)
    const leadingLen = full.indexOf(match[0].trimStart()) > 0 ? 0 : 0;
    const prefixKeep = match.length > 2 && match[2] !== undefined ? match[1] : '';
    const textContent = match.length > 2 && match[2] !== undefined ? match[2] : inner;
    const replaceStart = start + leadingLen + prefixKeep.length;
    const tr = state.tr.replaceWith(
      replaceStart,
      end,
      jotSchema.text(textContent, [markType.create()]),
    );
    tr.removeStoredMark(markType);
    return tr;
  });
}

export function buildMarkdownInputRules(): Plugin {
  const rules: InputRule[] = [
    // Headings: `# ` .. `###### `
    textblockTypeInputRule(
      /^(#{1,6})\s$/,
      jotSchema.nodes.heading,
      (match) => ({ level: match[1].length }),
    ),

    // Blockquote: `> `
    wrappingInputRule(/^\s*>\s$/, jotSchema.nodes.blockquote),

    // Alert Callout inside blockquote: `[!NOTE] ` etc.
    new InputRule(
      /^\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s$/i,
      (state, match, start, end) => {
        const $pos = state.doc.resolve(start);
        for (let d = $pos.depth; d > 0; d--) {
          if ($pos.node(d).type === jotSchema.nodes.blockquote) {
            const bqPos = $pos.before(d);
            const kind = match[1].toLowerCase();
            const tr = state.tr.delete(start, end);
            tr.setNodeMarkup(bqPos, jotSchema.nodes.alert, { kind });
            return tr;
          }
        }
        // Even outside a blockquote, turn the paragraph into an Alert block!
        const kind = match[1].toLowerCase();
        const blockPos = $pos.before($pos.depth);
        const blockEnd = $pos.after($pos.depth);
        const alertNode = jotSchema.nodes.alert.create(
          { kind },
          [jotSchema.nodes.paragraph.create()],
        );
        const tr = state.tr.replaceWith(blockPos, blockEnd, alertNode);
        tr.setSelection(TextSelection.create(tr.doc, blockPos + 2));
        return tr;
      },
    ),

    // Task list: `- [ ] ` or `- [x] `
    new InputRule(/^[-*+]\s+\[([ xX])\]\s$/, (state, match, start, end) => {
      const $pos = state.doc.resolve(start);
      if ($pos.parent.type !== jotSchema.nodes.paragraph) return null;
      const checked = match[1].toLowerCase() === 'x';
      const paraPos = $pos.before($pos.depth);
      const paraEnd = $pos.after($pos.depth);
      const taskList = jotSchema.nodes.task_list.create(null, [
        jotSchema.nodes.task_item.create({ checked }, [jotSchema.nodes.paragraph.create()]),
      ]);
      const tr = state.tr.replaceWith(paraPos, paraEnd, taskList);
      tr.setSelection(TextSelection.create(tr.doc, paraPos + 3));
      return tr;
    }),

    // Unordered list: `- `, `* `, `+ `
    wrappingInputRule(/^\s*([-+*])\s$/, jotSchema.nodes.bullet_list),

    // Ordered list: `1. `
    wrappingInputRule(
      /^(\d+)\.\s$/,
      jotSchema.nodes.ordered_list,
      (match) => ({ order: +match[1] }),
      (match, node) => node.childCount + node.attrs.order === +match[1],
    ),

    // Code block or Mermaid diagram: ```lang + space
    new InputRule(/^```([a-zA-Z0-9_+-]*)\s$/, (state, match, start) => {
      const $pos = state.doc.resolve(start);
      if ($pos.parent.type !== jotSchema.nodes.paragraph) return null;
      const lang = (match[1] || '').toLowerCase();
      const paraPos = $pos.before($pos.depth);
      const paraEnd = $pos.after($pos.depth);
      if (lang === 'mermaid') {
        const mmd = jotSchema.nodes.mermaid_block.create({
          code: 'flowchart LR\n  A[Start] --> B[End]',
        });
        const tr = state.tr.replaceWith(paraPos, paraEnd, [
          mmd,
          jotSchema.nodes.paragraph.create(),
        ]);
        return tr;
      }
      const code = jotSchema.nodes.code_block.create({ language: lang });
      const tr = state.tr.replaceWith(paraPos, paraEnd, code);
      tr.setSelection(TextSelection.create(tr.doc, paraPos + 1));
      return tr;
    }),

    // Display Math Block: `$$ `
    new InputRule(/^\$\$\s$/, (state, _match, start) => {
      const $pos = state.doc.resolve(start);
      if ($pos.parent.type !== jotSchema.nodes.paragraph) return null;
      const paraPos = $pos.before($pos.depth);
      const paraEnd = $pos.after($pos.depth);
      const math = jotSchema.nodes.math_block.create({ formula: '' });
      const tr = state.tr.replaceWith(paraPos, paraEnd, [
        math,
        jotSchema.nodes.paragraph.create(),
      ]);
      return tr;
    }),

    // Horizontal Rule: `--- ` or `*** `
    new InputRule(/^(?:---|___|\*\*\*)\s$/, (state, _match, start) => {
      const $pos = state.doc.resolve(start);
      if ($pos.parent.type !== jotSchema.nodes.paragraph) return null;
      const paraPos = $pos.before($pos.depth);
      const paraEnd = $pos.after($pos.depth);
      const hr = jotSchema.nodes.horizontal_rule.create();
      const p = jotSchema.nodes.paragraph.create();
      const tr = state.tr.replaceWith(paraPos, paraEnd, [hr, p]);
      tr.setSelection(TextSelection.create(tr.doc, paraPos + 2));
      return tr;
    }),

    // [TOC] + space
    new InputRule(/^\[toc\]\s$/i, (state, _match, start) => {
      const $pos = state.doc.resolve(start);
      if ($pos.parent.type !== jotSchema.nodes.paragraph) return null;
      const paraPos = $pos.before($pos.depth);
      const paraEnd = $pos.after($pos.depth);
      const toc = jotSchema.nodes.toc.create();
      const p = jotSchema.nodes.paragraph.create();
      const tr = state.tr.replaceWith(paraPos, paraEnd, [toc, p]);
      tr.setSelection(TextSelection.create(tr.doc, paraPos + 2));
      return tr;
    }),

    // Inline formatting instant conversions
    inlineMarkInputRule(/\*\*([^*\n]+)\*\*$/, jotSchema.marks.strong),
    inlineMarkInputRule(/(^|[^*])\*([^*\n]+)\*$/, jotSchema.marks.em),
    inlineMarkInputRule(/~~([^~\n]+)~~$/, jotSchema.marks.strike),
    inlineMarkInputRule(/==([^=\n]+)==$/, jotSchema.marks.highlight),
    inlineMarkInputRule(/`([^`\n]+)`$/, jotSchema.marks.code),

    // Inline math: $formula$
    new InputRule(/(^|[^$\\])\$([^$\n]+)\$$/, (state, match, start, end) => {
      const guard = match[1] || '';
      const formula = match[2].trim();
      if (!formula) return null;
      return state.tr.replaceWith(
        start + guard.length,
        end,
        jotSchema.nodes.inline_math.create({ formula }),
      );
    }),

    // Inline image: ![alt](src)
    new InputRule(/!\[([^\]]*)\]\(([^)\s]+)\)$/, (state, match, start, end) => {
      return state.tr.replaceWith(
        start,
        end,
        jotSchema.nodes.image.create({ alt: match[1], src: match[2] }),
      );
    }),

    // Inline link: [label](url)
    new InputRule(/(^|[^!])\[([^\]]+)\]\(([^)\s]+)\)$/, (state, match, start, end) => {
      const guard = match[1] || '';
      const label = match[2];
      const href = match[3];
      const linkMark = jotSchema.marks.link.create({ href });
      const tr = state.tr.replaceWith(
        start + guard.length,
        end,
        jotSchema.text(label, [linkMark]),
      );
      tr.removeStoredMark(jotSchema.marks.link);
      return tr;
    }),
  ];

  return inputRules({ rules });
}

/* ============================================================================
 * 2. Smart Editor Keymap
 * ============================================================================ */

const backspaceInHeading: Command = (state, dispatch) => {
  const { $from, empty } = state.selection;
  if (!empty || $from.parentOffset !== 0) return false;
  if ($from.parent.type === jotSchema.nodes.heading) {
    return setBlockType(jotSchema.nodes.paragraph)(state, dispatch);
  }
  return false;
};

const enterOnEmptyQuoteLine: Command = (state, dispatch) => {
  const { $from, empty } = state.selection;
  if (!empty || $from.parent.textContent.length > 0) return false;
  for (let d = $from.depth; d > 0; d--) {
    const t = $from.node(d).type;
    if (t === jotSchema.nodes.blockquote || t === jotSchema.nodes.alert) {
      return lift(state, dispatch);
    }
  }
  return false;
};

const splitTaskItem: Command = (state, dispatch) => {
  return splitListItem(jotSchema.nodes.task_item, { checked: false })(state, dispatch);
};

export function buildEditorKeymap(): Plugin[] {
  return [
    keymap({
      'Mod-z': undo,
      'Shift-Mod-z': redo,
      'Mod-y': redo,
      Enter: chainCommands(
        newlineInCode,
        splitTaskItem,
        splitListItem(jotSchema.nodes.list_item),
        enterOnEmptyQuoteLine,
      ),
      'Mod-Enter': exitCode,
      'Shift-Enter': (state, dispatch) => {
        if (dispatch) {
          dispatch(state.tr.replaceSelectionWith(jotSchema.nodes.hard_break.create()).scrollIntoView());
        }
        return true;
      },
      Backspace: chainCommands(
        backspaceInHeading,
        liftListItem(jotSchema.nodes.task_item),
        liftListItem(jotSchema.nodes.list_item),
      ),
      Tab: chainCommands(
        goToNextCell(1),
        sinkListItem(jotSchema.nodes.task_item),
        sinkListItem(jotSchema.nodes.list_item),
      ),
      'Shift-Tab': chainCommands(
        goToNextCell(-1),
        liftListItem(jotSchema.nodes.task_item),
        liftListItem(jotSchema.nodes.list_item),
      ),
      Escape: selectParentNode,
    }),
    keymap(baseKeymap),
  ];
}

/* ============================================================================
 * 3. WYSIWYG Decorations Plugin (Focus Mode + Auto-Numbering Headings)
 * ============================================================================ */

export interface EditorDecorationOptions {
  focusMode: boolean;
  autoNumbering: boolean;
}

export const decoOptionsKey = new PluginKey<EditorDecorationOptions>('jotDecoOptions');

export function buildDecorationsPlugin(initial: EditorDecorationOptions): Plugin {
  return new Plugin<EditorDecorationOptions>({
    key: decoOptionsKey,
    state: {
      init: () => initial,
      apply(tr, prev) {
        const next = tr.getMeta(decoOptionsKey) as EditorDecorationOptions | undefined;
        return next ?? prev;
      },
    },
    props: {
      decorations(state) {
        const opts = decoOptionsKey.getState(state) ?? initial;
        const decos: Decoration[] = [];

        // Focus Mode: highlight active top-level block containing cursor
        if (opts.focusMode) {
          const $head = state.selection.$head;
          if ($head.depth >= 1) {
            const topPos = $head.before(1);
            const topEnd = $head.after(1);
            decos.push(Decoration.node(topPos, topEnd, { class: 'jot-active-block' }));
          }
        }

        // Auto-Numbering Headings
        if (opts.autoNumbering) {
          const counters = [0, 0, 0, 0, 0, 0];
          state.doc.forEach((child, offset) => {
            if (child.type === jotSchema.nodes.heading) {
              const lvl = Math.max(1, Math.min(6, Number(child.attrs.level) || 1));
              counters[lvl - 1]++;
              for (let k = lvl; k < 6; k++) counters[k] = 0;
              const first = counters.findIndex((n) => n > 0);
              const label = counters
                .slice(Math.max(0, first), lvl)
                .map((n) => Math.max(1, n))
                .join('.');
              decos.push(
                Decoration.widget(
                  offset + 1,
                  () => {
                    const span = document.createElement('span');
                    span.className = 'jot-heading-num';
                    span.textContent = `${label}.`;
                    return span;
                  },
                  { side: -1, ignoreSelection: true },
                ),
              );
            }
          });
        }

        return DecorationSet.create(state.doc, decos);
      },
    },
  });
}

/* ============================================================================
 * 4. WYSIWYG Find & Replace Plugin
 * ============================================================================ */

export interface PMSearchQuery {
  search: string;
  replace: string;
  caseSensitive: boolean;
  regexp: boolean;
  wholeWord: boolean;
}

export interface PMSearchState {
  query: PMSearchQuery;
  matches: Array<{ from: number; to: number }>;
  activeIndex: number;
}

export const pmSearchKey = new PluginKey<PMSearchState>('jotPMSearch');

function findMatchesInDoc(
  state: EditorState,
  query: PMSearchQuery,
): Array<{ from: number; to: number }> {
  if (!query.search) return [];
  let re: RegExp;
  try {
    let pattern = query.regexp
      ? query.search
      : query.search.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    if (query.wholeWord) pattern = `\\b(?:${pattern})\\b`;
    re = new RegExp(pattern, query.caseSensitive ? 'g' : 'gi');
  } catch {
    return [];
  }

  const matches: Array<{ from: number; to: number }> = [];
  state.doc.descendants((node, pos) => {
    if (!node.isText || !node.text) return;
    re.lastIndex = 0;
    let m: RegExpExecArray | null;
    while ((m = re.exec(node.text)) !== null) {
      if (m[0].length === 0) {
        re.lastIndex++;
        continue;
      }
      matches.push({ from: pos + m.index, to: pos + m.index + m[0].length });
      if (matches.length >= 2000) return false;
    }
  });
  return matches;
}

const EMPTY_SEARCH: PMSearchState = {
  query: { search: '', replace: '', caseSensitive: false, regexp: false, wholeWord: false },
  matches: [],
  activeIndex: -1,
};

export function buildPMSearchPlugin(): Plugin {
  return new Plugin<PMSearchState>({
    key: pmSearchKey,
    state: {
      init: () => EMPTY_SEARCH,
      apply(tr, prev, _oldState, newState) {
        const meta = tr.getMeta(pmSearchKey) as
          | { query?: PMSearchQuery; activeIndex?: number }
          | undefined;
        if (!meta && !tr.docChanged) return prev;
        const query = meta?.query ?? prev.query;
        const matches = findMatchesInDoc(newState, query);
        let activeIndex = meta?.activeIndex ?? prev.activeIndex;
        if (matches.length === 0) activeIndex = -1;
        else if (activeIndex < 0 || activeIndex >= matches.length) activeIndex = 0;
        return { query, matches, activeIndex };
      },
    },
    props: {
      decorations(state) {
        const st = pmSearchKey.getState(state);
        if (!st || st.matches.length === 0) return DecorationSet.empty;
        const decos = st.matches.map((m, idx) =>
          Decoration.inline(m.from, m.to, {
            class:
              idx === st.activeIndex
                ? 'pm-find-match pm-find-match--active'
                : 'pm-find-match',
          }),
        );
        return DecorationSet.create(state.doc, decos);
      },
    },
  });
}

export function setPMSearchQuery(view: EditorView, query: PMSearchQuery): number {
  view.dispatch(view.state.tr.setMeta(pmSearchKey, { query, activeIndex: 0 }));
  return pmSearchKey.getState(view.state)?.matches.length ?? 0;
}

export function pmStepSearch(view: EditorView, delta: 1 | -1): void {
  const st = pmSearchKey.getState(view.state);
  if (!st || st.matches.length === 0) return;
  const next = (st.activeIndex + delta + st.matches.length) % st.matches.length;
  const hit = st.matches[next];
  const tr = view.state.tr
    .setMeta(pmSearchKey, { activeIndex: next })
    .setSelection(TextSelection.create(view.state.doc, hit.from, hit.to))
    .scrollIntoView();
  view.dispatch(tr);
}

export function pmReplaceCurrent(view: EditorView): void {
  const st = pmSearchKey.getState(view.state);
  if (!st || st.matches.length === 0) return;
  const hit = st.matches[Math.max(0, st.activeIndex)];
  if (!hit) return;
  const tr = view.state.tr.insertText(st.query.replace, hit.from, hit.to);
  view.dispatch(tr);
  pmStepSearch(view, 1);
}

export function pmReplaceAll(view: EditorView): void {
  const st = pmSearchKey.getState(view.state);
  if (!st || st.matches.length === 0) return;
  let tr = view.state.tr;
  for (let i = st.matches.length - 1; i >= 0; i--) {
    const m = st.matches[i];
    tr = tr.insertText(st.query.replace, m.from, m.to);
  }
  view.dispatch(tr);
}

/* ============================================================================
 * 5. Link Click & Bottom Margin Click Helper Plugin
 * ============================================================================ */

export function buildInteractionPlugin(): Plugin {
  return new Plugin({
    props: {
      handleClick(_view, _pos, event) {
        const target = event.target as HTMLElement | null;
        const link = target?.closest<HTMLAnchorElement>('a.pm-link');
        if (link && (event.metaKey || event.ctrlKey)) {
          const href = link.getAttribute('href');
          if (href) {
            event.preventDefault();
            void hostBridge.openExternalUrl(href);
            return true;
          }
        }
        return false;
      },
    },
  });
}
