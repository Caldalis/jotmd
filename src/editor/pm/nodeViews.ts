import type { Node as PMNode } from 'prosemirror-model';
import { Selection, TextSelection } from 'prosemirror-state';
import type { EditorView as PMEditorView, NodeView, NodeViewConstructor } from 'prosemirror-view';
import { exitCode } from 'prosemirror-commands';
import { Compartment, EditorState as CMState } from '@codemirror/state';
import {
  EditorView as CMView,
  drawSelection,
  keymap as cmKeymap,
  lineNumbers,
} from '@codemirror/view';
import { defaultKeymap, indentWithTab } from '@codemirror/commands';
import { syntaxHighlighting, HighlightStyle } from '@codemirror/language';
import { languages } from '@codemirror/language-data';
import { tags } from '@lezer/highlight';
import katex from 'katex';
import { hostBridge } from '@/services/hostBridge';

export interface NodeViewRuntimeContext {
  getIsDark: () => boolean;
  getDocPath: () => string | null;
  getShowCodeLineNumbers: () => boolean;
  getWrapLongLines: () => boolean;
}

const cmCodeHighlight = HighlightStyle.define([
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

const COMMON_LANGUAGES = [
  '',
  'rust',
  'typescript',
  'javascript',
  'python',
  'go',
  'c',
  'cpp',
  'java',
  'bash',
  'json',
  'yaml',
  'toml',
  'html',
  'css',
  'sql',
  'xml',
  'markdown',
];

function renderKatexSafe(formula: string, displayMode: boolean): string {
  try {
    return katex.renderToString(formula.trim() || '\\;', {
      displayMode,
      throwOnError: false,
      strict: 'ignore',
      trust: false,
    });
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    return `<span class="jot-math-error">${msg.replace(/</g, '&lt;')}</span>`;
  }
}

/* ============================================================================
 * 1. Embedded CodeMirror 6 Code Block NodeView
 * ============================================================================ */

class CodeBlockView implements NodeView {
  dom: HTMLElement;
  private cm: CMView;
  private node: PMNode;
  private view: PMEditorView;
  private getPos: () => number | undefined;
  private updating = false;
  private langCompartment = new Compartment();
  private lineNumCompartment = new Compartment();
  private wrapCompartment = new Compartment();
  private langSelect: HTMLSelectElement;

  constructor(
    node: PMNode,
    view: PMEditorView,
    getPos: () => number | undefined,
    ctx: NodeViewRuntimeContext,
  ) {
    this.node = node;
    this.view = view;
    this.getPos = getPos;

    this.dom = document.createElement('div');
    this.dom.className = 'pm-code-block';

    // Top bar: language selector + Copy
    const header = document.createElement('div');
    header.className = 'pm-code-header';
    header.contentEditable = 'false';

    const select = document.createElement('select');
    select.className = 'jot-fence-lang-select';
    select.title = 'Language';
    const curLang = String(node.attrs.language || '');
    const opts = COMMON_LANGUAGES.includes(curLang)
      ? COMMON_LANGUAGES
      : [curLang, ...COMMON_LANGUAGES];
    for (const l of opts) {
      const o = document.createElement('option');
      o.value = l;
      o.textContent = l || 'plain text';
      if (l === curLang) o.selected = true;
      select.appendChild(o);
    }
    select.addEventListener('change', () => {
      const pos = this.getPos();
      if (pos === undefined) return;
      const nextLang = select.value;
      this.view.dispatch(
        this.view.state.tr.setNodeMarkup(pos, undefined, {
          ...this.node.attrs,
          language: nextLang,
        }),
      );
      void this.loadLanguage(nextLang);
    });
    this.langSelect = select;

    const copyBtn = document.createElement('button');
    copyBtn.type = 'button';
    copyBtn.className = 'jot-fence-btn';
    copyBtn.textContent = 'Copy';
    copyBtn.addEventListener('mousedown', (e) => {
      e.preventDefault();
      e.stopPropagation();
      navigator.clipboard?.writeText(this.node.textContent).then(() => {
        copyBtn.textContent = 'Copied ✓';
        setTimeout(() => {
          copyBtn.textContent = 'Copy';
        }, 1200);
      });
    });

    header.appendChild(select);
    header.appendChild(copyBtn);
    this.dom.appendChild(header);

    const cmHost = document.createElement('div');
    cmHost.className = 'pm-code-cm-host';
    this.dom.appendChild(cmHost);

    this.cm = new CMView({
      state: CMState.create({
        doc: node.textContent,
        extensions: [
          drawSelection(),
          syntaxHighlighting(cmCodeHighlight),
          this.langCompartment.of([]),
          this.lineNumCompartment.of(ctx.getShowCodeLineNumbers() ? lineNumbers() : []),
          this.wrapCompartment.of(ctx.getWrapLongLines() ? CMView.lineWrapping : []),
          cmKeymap.of([
            ...this.escapeKeymap(),
            indentWithTab,
            ...defaultKeymap,
          ]),
          CMView.updateListener.of((update) => {
            if (update.docChanged && !this.updating) {
              this.forwardChangesToPM(update.state.doc.toString());
            }
          }),
        ],
      }),
      parent: cmHost,
    });

    if (curLang) {
      void this.loadLanguage(curLang);
    }
  }

  private async loadLanguage(langName: string) {
    if (!langName) {
      this.cm.dispatch({ effects: this.langCompartment.reconfigure([]) });
      return;
    }
    const found = languages.find(
      (l) =>
        l.name.toLowerCase() === langName.toLowerCase() ||
        l.alias.some((a) => a.toLowerCase() === langName.toLowerCase()),
    );
    if (!found) {
      this.cm.dispatch({ effects: this.langCompartment.reconfigure([]) });
      return;
    }
    try {
      const support = await found.load();
      this.cm.dispatch({ effects: this.langCompartment.reconfigure(support) });
    } catch {
      // ignore unsupported lang
    }
  }

  private escapeKeymap() {
    return [
      {
        key: 'ArrowUp',
        run: (cmView: CMView) => {
          const sel = cmView.state.selection.main;
          if (!sel.empty) return false;
          const line = cmView.state.doc.lineAt(sel.head);
          if (line.number > 1) return false;
          const pos = this.getPos();
          if (pos === undefined) return false;
          const target = Selection.near(this.view.state.doc.resolve(pos), -1);
          this.view.dispatch(this.view.state.tr.setSelection(target).scrollIntoView());
          this.view.focus();
          return true;
        },
      },
      {
        key: 'ArrowDown',
        run: (cmView: CMView) => {
          const sel = cmView.state.selection.main;
          if (!sel.empty) return false;
          const line = cmView.state.doc.lineAt(sel.head);
          if (line.number < cmView.state.doc.lines) return false;
          const pos = this.getPos();
          if (pos === undefined) return false;
          const after = pos + this.node.nodeSize;
          if (after >= this.view.state.doc.content.size) {
            // Create trailing paragraph so user is never stuck at bottom
            const tr = this.view.state.tr.insert(
              after,
              this.view.state.schema.nodes.paragraph.create(),
            );
            tr.setSelection(TextSelection.create(tr.doc, after + 1));
            this.view.dispatch(tr.scrollIntoView());
            this.view.focus();
            return true;
          }
          const target = Selection.near(this.view.state.doc.resolve(after), 1);
          this.view.dispatch(this.view.state.tr.setSelection(target).scrollIntoView());
          this.view.focus();
          return true;
        },
      },
      {
        key: 'Mod-Enter',
        run: () => {
          const pos = this.getPos();
          if (pos === undefined) return false;
          const tr = this.view.state.tr.setSelection(
            TextSelection.create(this.view.state.doc, pos + 1),
          );
          this.view.dispatch(tr);
          exitCode(this.view.state, this.view.dispatch);
          this.view.focus();
          return true;
        },
      },
      {
        key: 'Backspace',
        run: (cmView: CMView) => {
          if (cmView.state.doc.length > 0) return false;
          const pos = this.getPos();
          if (pos === undefined) return false;
          const para = this.view.state.schema.nodes.paragraph.create();
          const tr = this.view.state.tr.replaceWith(pos, pos + this.node.nodeSize, para);
          tr.setSelection(TextSelection.create(tr.doc, pos + 1));
          this.view.dispatch(tr);
          this.view.focus();
          return true;
        },
      },
    ];
  }

  private forwardChangesToPM(nextText: string) {
    const pos = this.getPos();
    if (pos === undefined) return;
    const curText = this.node.textContent;
    if (nextText === curText) return;
    this.updating = true;
    try {
      const start = pos + 1;
      const end = start + curText.length;
      const tr = nextText
        ? this.view.state.tr.replaceWith(start, end, this.view.state.schema.text(nextText))
        : this.view.state.tr.delete(start, end);
      this.view.dispatch(tr);
    } finally {
      this.updating = false;
    }
  }

  setSelection(anchor: number, head: number) {
    this.cm.focus();
    this.updating = true;
    try {
      const len = this.cm.state.doc.length;
      this.cm.dispatch({
        selection: {
          anchor: Math.max(0, Math.min(anchor, len)),
          head: Math.max(0, Math.min(head, len)),
        },
      });
    } finally {
      this.updating = false;
    }
  }

  update(node: PMNode): boolean {
    if (node.type !== this.node.type) return false;
    const prevLang = this.node.attrs.language;
    this.node = node;
    if (node.attrs.language !== prevLang) {
      this.langSelect.value = String(node.attrs.language || '');
      void this.loadLanguage(String(node.attrs.language || ''));
    }
    const nextText = node.textContent;
    const cmText = this.cm.state.doc.toString();
    if (nextText !== cmText) {
      this.updating = true;
      try {
        this.cm.dispatch({
          changes: { from: 0, to: cmText.length, insert: nextText },
        });
      } finally {
        this.updating = false;
      }
    }
    return true;
  }

  stopEvent(): boolean {
    return true;
  }

  ignoreMutation(): boolean {
    return true;
  }

  destroy() {
    this.cm.destroy();
  }
}

/* ============================================================================
 * 2. KaTeX Display Math Block NodeView (Click-to-Edit + Live Preview)
 * ============================================================================ */

class MathBlockView implements NodeView {
  dom: HTMLElement;
  private node: PMNode;
  private view: PMEditorView;
  private getPos: () => number | undefined;
  private editing = false;
  private editorWrap: HTMLElement;
  private textarea: HTMLTextAreaElement;
  private previewEl: HTMLElement;

  constructor(node: PMNode, view: PMEditorView, getPos: () => number | undefined) {
    this.node = node;
    this.view = view;
    this.getPos = getPos;

    this.dom = document.createElement('div');
    this.dom.className = 'pm-math-block';
    this.dom.contentEditable = 'false';

    this.editorWrap = document.createElement('div');
    this.editorWrap.className = 'pm-math-editor-box';
    this.editorWrap.style.display = 'none';

    const openTag = document.createElement('div');
    openTag.className = 'pm-block-fence-label';
    openTag.textContent = '$$';

    this.textarea = document.createElement('textarea');
    this.textarea.className = 'pm-block-textarea';
    this.textarea.rows = 3;
    this.textarea.spellcheck = false;
    this.textarea.value = String(node.attrs.formula || '');

    const closeTag = document.createElement('div');
    closeTag.className = 'pm-block-fence-label';
    closeTag.textContent = '$$';

    this.editorWrap.append(openTag, this.textarea, closeTag);

    this.previewEl = document.createElement('div');
    this.previewEl.className = 'pm-math-preview';
    this.renderPreview(String(node.attrs.formula || ''));

    this.dom.append(this.editorWrap, this.previewEl);

    this.previewEl.addEventListener('click', (e) => {
      e.stopPropagation();
      this.enterEdit();
    });

    this.textarea.addEventListener('input', () => {
      const val = this.textarea.value;
      this.autoGrow();
      this.renderPreview(val);
      this.commit(val);
    });

    this.textarea.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' || (e.key === 'Enter' && (e.metaKey || e.ctrlKey))) {
        e.preventDefault();
        this.exitEdit(true);
      }
    });

    this.textarea.addEventListener('blur', () => {
      this.exitEdit(false);
    });
  }

  private autoGrow() {
    this.textarea.style.height = 'auto';
    this.textarea.style.height = `${Math.max(54, this.textarea.scrollHeight)}px`;
  }

  private renderPreview(formula: string) {
    this.previewEl.innerHTML = renderKatexSafe(formula, true);
  }

  private commit(formula: string) {
    const pos = this.getPos();
    if (pos === undefined) return;
    if (formula === this.node.attrs.formula) return;
    this.view.dispatch(
      this.view.state.tr.setNodeMarkup(pos, undefined, { formula }),
    );
  }

  private enterEdit() {
    if (this.editing) return;
    this.editing = true;
    this.dom.classList.add('pm-math-block--editing');
    this.editorWrap.style.display = 'block';
    this.textarea.value = String(this.node.attrs.formula || '');
    this.autoGrow();
    this.textarea.focus();
  }

  private exitEdit(refocusEditor: boolean) {
    if (!this.editing) return;
    this.editing = false;
    this.dom.classList.remove('pm-math-block--editing');
    this.editorWrap.style.display = 'none';
    if (refocusEditor) {
      const pos = this.getPos();
      if (pos !== undefined) {
        const after = Math.min(this.view.state.doc.content.size, pos + this.node.nodeSize);
        this.view.dispatch(
          this.view.state.tr.setSelection(Selection.near(this.view.state.doc.resolve(after), 1)),
        );
      }
      this.view.focus();
    }
  }

  selectNode() {
    this.enterEdit();
  }

  deselectNode() {
    this.exitEdit(false);
  }

  update(node: PMNode): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    const f = String(node.attrs.formula || '');
    if (!this.editing && this.textarea.value !== f) {
      this.textarea.value = f;
    }
    this.renderPreview(f);
    return true;
  }

  stopEvent(): boolean {
    return this.editing;
  }

  ignoreMutation(): boolean {
    return true;
  }
}

/* ============================================================================
 * 3. KaTeX Inline Math NodeView (Click for Floating LaTeX Popover!)
 * ============================================================================ */

class InlineMathView implements NodeView {
  dom: HTMLElement;
  private node: PMNode;
  private view: PMEditorView;
  private getPos: () => number | undefined;
  private popover: HTMLElement | null = null;

  constructor(node: PMNode, view: PMEditorView, getPos: () => number | undefined) {
    this.node = node;
    this.view = view;
    this.getPos = getPos;

    this.dom = document.createElement('span');
    this.dom.className = 'pm-inline-math';
    this.dom.contentEditable = 'false';
    this.dom.innerHTML = renderKatexSafe(String(node.attrs.formula || ''), false);
    this.dom.title = 'Click to edit formula';

    this.dom.addEventListener('click', (e) => {
      e.preventDefault();
      e.stopPropagation();
      this.openPopover();
    });
  }

  private openPopover() {
    this.closePopover();
    const rect = this.dom.getBoundingClientRect();
    const pop = document.createElement('div');
    pop.className = 'pm-inline-popover';
    pop.style.left = `${Math.max(12, Math.min(rect.left, window.innerWidth - 320))}px`;
    pop.style.top = `${Math.min(rect.bottom + 6, window.innerHeight - 100)}px`;

    const prefix = document.createElement('span');
    prefix.className = 'jot-md-meta';
    prefix.textContent = '$';

    const input = document.createElement('input');
    input.className = 'pm-inline-popover-input';
    input.value = String(this.node.attrs.formula || '');
    input.placeholder = 'LaTeX formula…';

    const suffix = document.createElement('span');
    suffix.className = 'jot-md-meta';
    suffix.textContent = '$';

    pop.append(prefix, input, suffix);
    document.body.appendChild(pop);
    this.popover = pop;

    input.focus();
    input.select();

    const commit = () => {
      const pos = this.getPos();
      if (pos !== undefined) {
        this.view.dispatch(
          this.view.state.tr.setNodeMarkup(pos, undefined, { formula: input.value }),
        );
      }
    };

    input.addEventListener('input', () => {
      this.dom.innerHTML = renderKatexSafe(input.value, false);
      commit();
    });

    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === 'Escape') {
        e.preventDefault();
        commit();
        this.closePopover();
        this.view.focus();
      }
    });

    input.addEventListener('blur', () => {
      commit();
      this.closePopover();
    });
  }

  private closePopover() {
    if (this.popover) {
      this.popover.remove();
      this.popover = null;
    }
  }

  update(node: PMNode): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    this.dom.innerHTML = renderKatexSafe(String(node.attrs.formula || ''), false);
    return true;
  }

  destroy() {
    this.closePopover();
  }

  stopEvent(): boolean {
    return true;
  }

  ignoreMutation(): boolean {
    return true;
  }
}

/* ============================================================================
 * 4. Lazy-Loaded Mermaid Diagram NodeView
 * ============================================================================ */

const mermaidCache = new Map<string, string>();
let mermaidPromise: Promise<typeof import('mermaid').default> | null = null;
let mermaidSeq = 0;

async function getMermaid(isDark: boolean) {
  if (!mermaidPromise) {
    mermaidPromise = import('mermaid').then((m) => m.default);
  }
  const mermaid = await mermaidPromise;
  mermaid.initialize({
    startOnLoad: false,
    securityLevel: 'strict',
    theme: isDark ? 'dark' : 'default',
    fontFamily: 'inherit',
  });
  return mermaid;
}

class MermaidBlockView implements NodeView {
  dom: HTMLElement;
  private node: PMNode;
  private view: PMEditorView;
  private getPos: () => number | undefined;
  private ctx: NodeViewRuntimeContext;
  private editing = false;
  private editorWrap: HTMLElement;
  private textarea: HTMLTextAreaElement;
  private diagramEl: HTMLElement;

  constructor(
    node: PMNode,
    view: PMEditorView,
    getPos: () => number | undefined,
    ctx: NodeViewRuntimeContext,
  ) {
    this.node = node;
    this.view = view;
    this.getPos = getPos;
    this.ctx = ctx;

    this.dom = document.createElement('div');
    this.dom.className = 'pm-mermaid-block';
    this.dom.contentEditable = 'false';

    const badge = document.createElement('span');
    badge.className = 'jot-mermaid-badge';
    badge.textContent = 'Mermaid · Click to edit';

    this.editorWrap = document.createElement('div');
    this.editorWrap.className = 'pm-math-editor-box';
    this.editorWrap.style.display = 'none';
    this.editorWrap.style.width = '100%';
    this.editorWrap.style.marginBottom = '10px';

    const lbl = document.createElement('div');
    lbl.className = 'pm-block-fence-label';
    lbl.textContent = '```mermaid';

    this.textarea = document.createElement('textarea');
    this.textarea.className = 'pm-block-textarea';
    this.textarea.rows = 5;
    this.textarea.spellcheck = false;
    this.textarea.value = String(node.attrs.code || '');

    this.editorWrap.append(lbl, this.textarea);

    this.diagramEl = document.createElement('div');
    this.diagramEl.className = 'pm-mermaid-svg';

    this.dom.append(badge, this.editorWrap, this.diagramEl);
    void this.renderDiagram(String(node.attrs.code || ''));

    this.diagramEl.addEventListener('click', (e) => {
      e.stopPropagation();
      this.enterEdit();
    });

    let debounceTimer: number | null = null;
    this.textarea.addEventListener('input', () => {
      const val = this.textarea.value;
      this.autoGrow();
      this.commit(val);
      if (debounceTimer) window.clearTimeout(debounceTimer);
      debounceTimer = window.setTimeout(() => void this.renderDiagram(val), 220);
    });

    this.textarea.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' || (e.key === 'Enter' && (e.metaKey || e.ctrlKey))) {
        e.preventDefault();
        this.exitEdit(true);
      }
    });

    this.textarea.addEventListener('blur', () => {
      this.exitEdit(false);
    });
  }

  private autoGrow() {
    this.textarea.style.height = 'auto';
    this.textarea.style.height = `${Math.max(88, this.textarea.scrollHeight)}px`;
  }

  private async renderDiagram(code: string) {
    const isDark = this.ctx.getIsDark();
    const key = `${isDark ? 'd' : 'l'}:${code}`;
    const cached = mermaidCache.get(key);
    if (cached) {
      this.diagramEl.innerHTML = cached;
      return;
    }
    this.diagramEl.innerHTML = `<span style="color:var(--muted-color);font-size:12px;">Rendering Mermaid…</span>`;
    try {
      const mermaid = await getMermaid(isDark);
      const { svg } = await mermaid.render(
        `jot-pm-mmd-${++mermaidSeq}`,
        code.trim() || 'flowchart LR\n  A --> B',
      );
      mermaidCache.set(key, svg);
      if (mermaidCache.size > 100) {
        const first = mermaidCache.keys().next().value;
        if (first) mermaidCache.delete(first);
      }
      this.diagramEl.innerHTML = svg;
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      this.diagramEl.innerHTML = `<div class="jot-math-error">Mermaid error: ${msg.replace(/</g, '&lt;')}</div>`;
    }
  }

  private commit(code: string) {
    const pos = this.getPos();
    if (pos === undefined || code === this.node.attrs.code) return;
    this.view.dispatch(
      this.view.state.tr.setNodeMarkup(pos, undefined, { code }),
    );
  }

  private enterEdit() {
    if (this.editing) return;
    this.editing = true;
    this.editorWrap.style.display = 'block';
    this.textarea.value = String(this.node.attrs.code || '');
    this.autoGrow();
    this.textarea.focus();
  }

  private exitEdit(refocus: boolean) {
    if (!this.editing) return;
    this.editing = false;
    this.editorWrap.style.display = 'none';
    if (refocus) this.view.focus();
  }

  selectNode() {
    this.enterEdit();
  }

  deselectNode() {
    this.exitEdit(false);
  }

  update(node: PMNode): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    const code = String(node.attrs.code || '');
    if (!this.editing && this.textarea.value !== code) {
      this.textarea.value = code;
    }
    void this.renderDiagram(code);
    return true;
  }

  stopEvent(): boolean {
    return this.editing;
  }

  ignoreMutation(): boolean {
    return true;
  }
}

/* ============================================================================
 * 5. Front Matter Card NodeView
 * ============================================================================ */

class FrontMatterView implements NodeView {
  dom: HTMLElement;
  private node: PMNode;
  private view: PMEditorView;
  private getPos: () => number | undefined;
  private editing = false;
  private summaryEl: HTMLElement;
  private textarea: HTMLTextAreaElement;

  constructor(node: PMNode, view: PMEditorView, getPos: () => number | undefined) {
    this.node = node;
    this.view = view;
    this.getPos = getPos;

    this.dom = document.createElement('div');
    this.dom.className = 'jot-frontmatter-card';
    this.dom.contentEditable = 'false';

    const hdr = document.createElement('div');
    hdr.className = 'jot-frontmatter-header';
    hdr.innerHTML = '<span>YAML Front Matter</span><span>Click to edit</span>';

    this.summaryEl = document.createElement('div');
    this.textarea = document.createElement('textarea');
    this.textarea.className = 'pm-block-textarea';
    this.textarea.style.display = 'none';
    this.textarea.spellcheck = false;

    this.dom.append(hdr, this.summaryEl, this.textarea);
    this.renderSummary(String(node.attrs.content || ''));

    this.dom.addEventListener('click', (e) => {
      e.stopPropagation();
      if (!this.editing) this.enterEdit();
    });

    this.textarea.addEventListener('input', () => {
      const pos = this.getPos();
      if (pos !== undefined) {
        this.view.dispatch(
          this.view.state.tr.setNodeMarkup(pos, undefined, { content: this.textarea.value }),
        );
      }
    });

    this.textarea.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' || (e.key === 'Enter' && (e.metaKey || e.ctrlKey))) {
        e.preventDefault();
        this.exitEdit();
        this.view.focus();
      }
    });

    this.textarea.addEventListener('blur', () => this.exitEdit());
  }

  private renderSummary(raw: string) {
    this.summaryEl.innerHTML = '';
    for (const line of raw.split('\n').slice(0, 8)) {
      const m = line.match(/^\s*([\w.-]+)\s*[:=]\s*(.*)$/);
      if (!m) continue;
      const row = document.createElement('div');
      row.className = 'jot-frontmatter-kv';
      const k = document.createElement('span');
      k.className = 'jot-frontmatter-key';
      k.textContent = `${m[1]}:`;
      const v = document.createElement('span');
      v.textContent = m[2].trim();
      row.append(k, v);
      this.summaryEl.appendChild(row);
    }
  }

  private enterEdit() {
    this.editing = true;
    this.summaryEl.style.display = 'none';
    this.textarea.style.display = 'block';
    this.textarea.value = String(this.node.attrs.content || '');
    this.textarea.rows = Math.max(3, this.textarea.value.split('\n').length + 1);
    this.textarea.focus();
  }

  private exitEdit() {
    this.editing = false;
    this.textarea.style.display = 'none';
    this.summaryEl.style.display = 'block';
    this.renderSummary(String(this.node.attrs.content || ''));
  }

  update(node: PMNode): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    if (!this.editing) this.renderSummary(String(node.attrs.content || ''));
    return true;
  }

  stopEvent(): boolean {
    return this.editing;
  }

  ignoreMutation(): boolean {
    return true;
  }
}

/* ============================================================================
 * 6. Live [TOC] NodeView
 * ============================================================================ */

class TocView implements NodeView {
  dom: HTMLElement;
  private listEl: HTMLElement;
  private view: PMEditorView;

  constructor(_node: PMNode, view: PMEditorView) {
    this.view = view;
    this.dom = document.createElement('div');
    this.dom.className = 'jot-toc-card';
    this.dom.contentEditable = 'false';

    const title = document.createElement('div');
    title.className = 'jot-toc-title';
    title.textContent = 'Table of Contents';

    this.listEl = document.createElement('div');
    this.dom.append(title, this.listEl);
    this.refresh();
  }

  refresh() {
    const headings: Array<{ level: number; text: string; pos: number }> = [];
    this.view.state.doc.forEach((child, offset) => {
      if (child.type.name === 'heading') {
        headings.push({
          level: Number(child.attrs.level) || 1,
          text: child.textContent,
          pos: offset + 1,
        });
      }
    });

    this.listEl.innerHTML = '';
    if (headings.length === 0) {
      const empty = document.createElement('div');
      empty.style.fontSize = '12.5px';
      empty.style.color = 'var(--muted-color)';
      empty.textContent = 'No headings in document yet.';
      this.listEl.appendChild(empty);
      return;
    }
    const minLvl = Math.min(...headings.map((h) => h.level));
    for (const h of headings) {
      const a = document.createElement('a');
      a.className = 'jot-toc-link';
      a.style.paddingLeft = `${(h.level - minLvl) * 16}px`;
      a.textContent = h.text;
      a.addEventListener('mousedown', (e) => {
        e.preventDefault();
        const tr = this.view.state.tr.setSelection(
          TextSelection.create(this.view.state.doc, h.pos),
        );
        this.view.dispatch(tr.scrollIntoView());
        this.view.focus();
      });
      this.listEl.appendChild(a);
    }
  }

  update(): boolean {
    this.refresh();
    return true;
  }

  ignoreMutation(): boolean {
    return true;
  }
}

/* ============================================================================
 * 7. Interactive Task List Item NodeView
 * ============================================================================ */

class TaskItemView implements NodeView {
  dom: HTMLLIElement;
  contentDOM: HTMLDivElement;
  private checkbox: HTMLInputElement;
  private node: PMNode;
  private view: PMEditorView;
  private getPos: () => number | undefined;

  constructor(node: PMNode, view: PMEditorView, getPos: () => number | undefined) {
    this.node = node;
    this.view = view;
    this.getPos = getPos;

    this.dom = document.createElement('li');
    this.dom.className = node.attrs.checked ? 'pm-task-item pm-task-item--done' : 'pm-task-item';

    const boxWrap = document.createElement('span');
    boxWrap.className = 'pm-task-gutter';
    boxWrap.contentEditable = 'false';

    this.checkbox = document.createElement('input');
    this.checkbox.type = 'checkbox';
    this.checkbox.className = 'jot-task-checkbox';
    this.checkbox.checked = Boolean(node.attrs.checked);
    this.checkbox.addEventListener('mousedown', (e) => {
      e.preventDefault();
      e.stopPropagation();
      const pos = this.getPos();
      if (pos === undefined) return;
      this.view.dispatch(
        this.view.state.tr.setNodeMarkup(pos, undefined, {
          checked: !this.node.attrs.checked,
        }),
      );
    });
    boxWrap.appendChild(this.checkbox);

    this.contentDOM = document.createElement('div');
    this.contentDOM.className = 'pm-task-content';

    this.dom.append(boxWrap, this.contentDOM);
  }

  update(node: PMNode): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    const checked = Boolean(node.attrs.checked);
    this.checkbox.checked = checked;
    this.dom.className = checked ? 'pm-task-item pm-task-item--done' : 'pm-task-item';
    return true;
  }
}

/* ============================================================================
 * 8. GitHub Alert Callout NodeView
 * ============================================================================ */

const ALERT_KINDS = ['note', 'tip', 'important', 'warning', 'caution'] as const;
const ALERT_INFO: Record<string, { icon: string; label: string }> = {
  note: { icon: 'ℹ', label: 'Note' },
  tip: { icon: '💡', label: 'Tip' },
  important: { icon: '⚡', label: 'Important' },
  warning: { icon: '⚠', label: 'Warning' },
  caution: { icon: '🛑', label: 'Caution' },
};

class AlertView implements NodeView {
  dom: HTMLDivElement;
  contentDOM: HTMLDivElement;
  private titleEl: HTMLDivElement;
  private node: PMNode;
  private view: PMEditorView;
  private getPos: () => number | undefined;

  constructor(node: PMNode, view: PMEditorView, getPos: () => number | undefined) {
    this.node = node;
    this.view = view;
    this.getPos = getPos;

    this.dom = document.createElement('div');
    this.titleEl = document.createElement('div');
    this.titleEl.className = 'pm-alert-title';
    this.titleEl.contentEditable = 'false';
    this.titleEl.title = 'Click to cycle callout type';

    this.titleEl.addEventListener('click', (e) => {
      e.preventDefault();
      e.stopPropagation();
      const pos = this.getPos();
      if (pos === undefined) return;
      const idx = ALERT_KINDS.indexOf(
        (this.node.attrs.kind || 'note') as (typeof ALERT_KINDS)[number],
      );
      const nextKind = ALERT_KINDS[(idx + 1) % ALERT_KINDS.length];
      this.view.dispatch(
        this.view.state.tr.setNodeMarkup(pos, undefined, { kind: nextKind }),
      );
    });

    this.contentDOM = document.createElement('div');
    this.contentDOM.className = 'pm-alert-body';

    this.dom.append(this.titleEl, this.contentDOM);
    this.syncKind(String(node.attrs.kind || 'note'));
  }

  private syncKind(kind: string) {
    const info = ALERT_INFO[kind] ?? ALERT_INFO.note;
    this.dom.className = `pm-alert pm-alert--${kind}`;
    this.titleEl.innerHTML = `<span>${info.icon}</span><span>${info.label}</span>`;
  }

  update(node: PMNode): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    this.syncKind(String(node.attrs.kind || 'note'));
    return true;
  }
}

/* ============================================================================
 * 9. Image NodeView (Local Tauri Path Resolution + Zoom + Edit Toolbar)
 * ============================================================================ */

class ImageView implements NodeView {
  dom: HTMLSpanElement;
  private img: HTMLImageElement;
  private node: PMNode;
  private view: PMEditorView;
  private getPos: () => number | undefined;
  private ctx: NodeViewRuntimeContext;

  constructor(
    node: PMNode,
    view: PMEditorView,
    getPos: () => number | undefined,
    ctx: NodeViewRuntimeContext,
  ) {
    this.node = node;
    this.view = view;
    this.getPos = getPos;
    this.ctx = ctx;

    this.dom = document.createElement('span');
    this.dom.className = 'jot-image-widget';
    this.dom.contentEditable = 'false';

    const toolbar = document.createElement('span');
    toolbar.className = 'jot-image-toolbar';

    for (const pct of [25, 50, 75, 100]) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'jot-fence-btn';
      btn.textContent = `${pct}%`;
      btn.addEventListener('mousedown', (e) => {
        e.preventDefault();
        e.stopPropagation();
        const pos = this.getPos();
        if (pos === undefined) return;
        this.view.dispatch(
          this.view.state.tr.setNodeMarkup(pos, undefined, {
            ...this.node.attrs,
            width: pct === 100 ? null : `${pct}%`,
          }),
        );
      });
      toolbar.appendChild(btn);
    }

    const delBtn = document.createElement('button');
    delBtn.type = 'button';
    delBtn.className = 'jot-fence-btn';
    delBtn.textContent = '✕';
    delBtn.title = 'Delete Image';
    delBtn.addEventListener('mousedown', (e) => {
      e.preventDefault();
      e.stopPropagation();
      const pos = this.getPos();
      if (pos === undefined) return;
      this.view.dispatch(this.view.state.tr.delete(pos, pos + this.node.nodeSize));
      this.view.focus();
    });
    toolbar.appendChild(delBtn);

    this.img = document.createElement('img');
    this.img.loading = 'lazy';
    this.dom.append(toolbar, this.img);
    this.sync(node);
  }

  private sync(node: PMNode) {
    this.img.alt = String(node.attrs.alt || '');
    this.img.style.width = node.attrs.width ? String(node.attrs.width) : '';
    const src = String(node.attrs.src || '');
    hostBridge
      .resolveImageUrl(src, this.ctx.getDocPath())
      .then((resolved) => {
        this.img.src = resolved;
      })
      .catch(() => {
        this.img.src = src;
      });
  }

  update(node: PMNode): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    this.sync(node);
    return true;
  }

  stopEvent(): boolean {
    return true;
  }

  ignoreMutation(): boolean {
    return true;
  }
}

export function createNodeViews(
  ctx: NodeViewRuntimeContext,
): Record<string, NodeViewConstructor> {
  return {
    code_block: (node, view, getPos) => new CodeBlockView(node, view, getPos, ctx),
    math_block: (node, view, getPos) => new MathBlockView(node, view, getPos),
    inline_math: (node, view, getPos) => new InlineMathView(node, view, getPos),
    mermaid_block: (node, view, getPos) => new MermaidBlockView(node, view, getPos, ctx),
    front_matter: (node, view, getPos) => new FrontMatterView(node, view, getPos),
    toc: (node, view) => new TocView(node, view),
    task_item: (node, view, getPos) => new TaskItemView(node, view, getPos),
    alert: (node, view, getPos) => new AlertView(node, view, getPos),
    image: (node, view, getPos) => new ImageView(node, view, getPos, ctx),
  };
}
