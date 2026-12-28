import { EditorView, WidgetType } from '@codemirror/view';
import type { HeadingInfo } from '@/editor/markdownParser';

export class BulletWidget extends WidgetType {
  constructor(readonly depth: number) {
    super();
  }
  eq(other: BulletWidget): boolean {
    return other.depth === this.depth;
  }
  toDOM(): HTMLElement {
    const span = document.createElement('span');
    span.className = 'jot-bullet-dot';
    span.textContent = this.depth === 0 ? '•' : this.depth === 1 ? '◦' : '▪';
    return span;
  }
}

export class TaskCheckboxWidget extends WidgetType {
  constructor(
    readonly checked: boolean,
    readonly markerFrom: number,
    readonly markerTo: number,
  ) {
    super();
  }
  eq(other: TaskCheckboxWidget): boolean {
    return (
      other.checked === this.checked &&
      other.markerFrom === this.markerFrom &&
      other.markerTo === this.markerTo
    );
  }
  toDOM(view: EditorView): HTMLElement {
    const input = document.createElement('input');
    input.type = 'checkbox';
    input.checked = this.checked;
    input.className = 'jot-task-checkbox';
    input.setAttribute('aria-label', this.checked ? 'Mark incomplete' : 'Mark complete');
    input.addEventListener('mousedown', (e) => {
      e.preventDefault();
      e.stopPropagation();
      const next = this.checked ? '[ ]' : '[x]';
      view.dispatch({
        changes: { from: this.markerFrom, to: this.markerTo, insert: next },
      });
    });
    return input;
  }
  ignoreEvent(): boolean {
    return true;
  }
}

export class HorizontalRuleWidget extends WidgetType {
  constructor(readonly from: number) {
    super();
  }
  eq(other: HorizontalRuleWidget): boolean {
    return other.from === this.from;
  }
  toDOM(view: EditorView): HTMLElement {
    const div = document.createElement('div');
    div.className = 'jot-hr-widget';
    div.addEventListener('mousedown', (e) => {
      e.preventDefault();
      view.dispatch({ selection: { anchor: this.from } });
      view.focus();
    });
    return div;
  }
}

export class HeadingNumberWidget extends WidgetType {
  constructor(readonly label: string) {
    super();
  }
  eq(other: HeadingNumberWidget): boolean {
    return other.label === this.label;
  }
  toDOM(): HTMLElement {
    const span = document.createElement('span');
    span.className = 'jot-heading-num';
    span.textContent = `${this.label}.`;
    return span;
  }
}

export class CodeLineNumberWidget extends WidgetType {
  constructor(readonly num: number) {
    super();
  }
  eq(other: CodeLineNumberWidget): boolean {
    return other.num === this.num;
  }
  toDOM(): HTMLElement {
    const span = document.createElement('span');
    span.className = 'jot-code-lineno';
    span.textContent = String(this.num);
    return span;
  }
}

const ALERT_META: Record<string, { icon: string; label: string }> = {
  note: { icon: 'ℹ', label: 'Note' },
  tip: { icon: '💡', label: 'Tip' },
  important: { icon: '⚡', label: 'Important' },
  warning: { icon: '⚠', label: 'Warning' },
  caution: { icon: '🛑', label: 'Caution' },
};

export class AlertBadgeWidget extends WidgetType {
  constructor(
    readonly kind: string,
    readonly lineFrom: number,
  ) {
    super();
  }
  eq(other: AlertBadgeWidget): boolean {
    return other.kind === this.kind && other.lineFrom === this.lineFrom;
  }
  toDOM(view: EditorView): HTMLElement {
    const info = ALERT_META[this.kind] ?? ALERT_META.note;
    const span = document.createElement('span');
    span.className = 'jot-alert-badge';
    span.innerHTML = `<span>${info.icon}</span><span>${info.label}</span>`;
    span.addEventListener('mousedown', (e) => {
      e.preventDefault();
      view.dispatch({ selection: { anchor: this.lineFrom } });
      view.focus();
    });
    return span;
  }
}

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
  'mermaid',
];

export class CodeFenceHeaderWidget extends WidgetType {
  constructor(
    readonly lang: string,
    readonly code: string,
    readonly fenceLineFrom: number,
    readonly fenceLineTo: number,
    readonly fenceChars: string,
  ) {
    super();
  }

  eq(other: CodeFenceHeaderWidget): boolean {
    return (
      other.lang === this.lang &&
      other.code === this.code &&
      other.fenceLineFrom === this.fenceLineFrom
    );
  }

  toDOM(view: EditorView): HTMLElement {
    const header = document.createElement('div');
    header.className = 'jot-fence-header';
    header.setAttribute('contenteditable', 'false');

    const select = document.createElement('select');
    select.className = 'jot-fence-lang-select';
    select.title = 'Code block language';

    const langs = COMMON_LANGUAGES.includes(this.lang)
      ? COMMON_LANGUAGES
      : [this.lang, ...COMMON_LANGUAGES];
    for (const l of langs) {
      const opt = document.createElement('option');
      opt.value = l;
      opt.textContent = l || 'plain text';
      if (l === this.lang) opt.selected = true;
      select.appendChild(opt);
    }

    select.addEventListener('change', () => {
      view.dispatch({
        changes: {
          from: this.fenceLineFrom,
          to: this.fenceLineTo,
          insert: `${this.fenceChars}${select.value}`,
        },
      });
    });

    const actions = document.createElement('div');
    actions.className = 'jot-fence-actions';

    const copyBtn = document.createElement('button');
    copyBtn.type = 'button';
    copyBtn.className = 'jot-fence-btn';
    copyBtn.textContent = 'Copy';
    copyBtn.addEventListener('mousedown', (e) => {
      e.preventDefault();
      e.stopPropagation();
      navigator.clipboard?.writeText(this.code).then(() => {
        copyBtn.textContent = 'Copied ✓';
        setTimeout(() => {
          copyBtn.textContent = 'Copy';
        }, 1400);
      });
    });
    actions.appendChild(copyBtn);

    header.appendChild(select);
    header.appendChild(actions);
    return header;
  }

  ignoreEvent(): boolean {
    return true;
  }
}

export class FrontMatterWidget extends WidgetType {
  constructor(
    readonly entries: Array<{ key: string; value: string }>,
    readonly from: number,
  ) {
    super();
  }

  eq(other: FrontMatterWidget): boolean {
    return (
      other.from === this.from &&
      JSON.stringify(other.entries) === JSON.stringify(this.entries)
    );
  }

  toDOM(view: EditorView): HTMLElement {
    const card = document.createElement('div');
    card.className = 'jot-frontmatter-card';
    card.title = 'Click to edit Front Matter';

    const hdr = document.createElement('div');
    hdr.className = 'jot-frontmatter-header';
    hdr.innerHTML = '<span>Front Matter</span><span>Click to edit</span>';
    card.appendChild(hdr);

    for (const { key, value } of this.entries.slice(0, 8)) {
      const row = document.createElement('div');
      row.className = 'jot-frontmatter-kv';
      const k = document.createElement('span');
      k.className = 'jot-frontmatter-key';
      k.textContent = `${key}:`;
      const v = document.createElement('span');
      v.textContent = value;
      row.appendChild(k);
      row.appendChild(v);
      card.appendChild(row);
    }

    card.addEventListener('mousedown', (e) => {
      e.preventDefault();
      view.dispatch({ selection: { anchor: this.from + 4 } });
      view.focus();
    });
    return card;
  }
}

export class TocWidget extends WidgetType {
  constructor(
    readonly headings: HeadingInfo[],
    readonly lineFrom: number,
  ) {
    super();
  }

  eq(other: TocWidget): boolean {
    if (other.lineFrom !== this.lineFrom || other.headings.length !== this.headings.length) {
      return false;
    }
    return other.headings.every(
      (h, idx) => h.text === this.headings[idx].text && h.level === this.headings[idx].level,
    );
  }

  toDOM(view: EditorView): HTMLElement {
    const card = document.createElement('div');
    card.className = 'jot-toc-card';
    card.setAttribute('contenteditable', 'false');

    const title = document.createElement('div');
    title.className = 'jot-toc-title';
    title.textContent = 'Table of Contents';
    title.addEventListener('dblclick', () => {
      view.dispatch({ selection: { anchor: this.lineFrom } });
      view.focus();
    });
    card.appendChild(title);

    if (this.headings.length === 0) {
      const empty = document.createElement('div');
      empty.style.fontSize = '12.5px';
      empty.style.color = 'var(--muted-color)';
      empty.textContent = 'No headings in document yet.';
      card.appendChild(empty);
    } else {
      const minLevel = Math.min(...this.headings.map((h) => h.level));
      for (const h of this.headings) {
        const a = document.createElement('a');
        a.className = 'jot-toc-link';
        a.style.paddingLeft = `${(h.level - minLevel) * 16}px`;
        a.textContent = h.text;
        a.addEventListener('mousedown', (e) => {
          e.preventDefault();
          e.stopPropagation();
          view.dispatch({
            selection: { anchor: h.from },
            effects: EditorView.scrollIntoView(h.from, { y: 'start', yMargin: 48 }),
          });
          view.focus();
        });
        card.appendChild(a);
      }
    }

    return card;
  }

  ignoreEvent(): boolean {
    return true;
  }
}
