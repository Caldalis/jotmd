import { EditorView, WidgetType } from '@codemirror/view';
import katex from 'katex';

function renderKatexSafe(formula: string, displayMode: boolean): string {
  try {
    return katex.renderToString(formula || '\\;', {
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

export class InlineMathWidget extends WidgetType {
  constructor(
    readonly formula: string,
    readonly from: number,
  ) {
    super();
  }

  eq(other: InlineMathWidget): boolean {
    return other.formula === this.formula && other.from === this.from;
  }

  toDOM(view: EditorView): HTMLElement {
    const span = document.createElement('span');
    span.className = 'jot-inline-math';
    span.innerHTML = renderKatexSafe(this.formula, false);
    span.title = 'Click to edit LaTeX formula';
    span.addEventListener('mousedown', (e) => {
      e.preventDefault();
      view.dispatch({ selection: { anchor: this.from + 1 } });
      view.focus();
    });
    return span;
  }

  ignoreEvent(): boolean {
    return false;
  }
}

export class MathBlockWidget extends WidgetType {
  constructor(
    readonly formula: string,
    readonly from: number,
    readonly isPreviewBelow = false,
  ) {
    super();
  }

  eq(other: MathBlockWidget): boolean {
    return (
      other.formula === this.formula &&
      other.from === this.from &&
      other.isPreviewBelow === this.isPreviewBelow
    );
  }

  toDOM(view: EditorView): HTMLElement {
    const el = document.createElement('div');
    el.className = this.isPreviewBelow ? 'jot-math-preview-box' : 'jot-math-block-widget';
    el.innerHTML = renderKatexSafe(this.formula, true);
    if (!this.isPreviewBelow) {
      el.title = 'Click to edit display math block';
      el.addEventListener('mousedown', (e) => {
        e.preventDefault();
        const target = Math.min(view.state.doc.length, this.from + 3);
        view.dispatch({ selection: { anchor: target } });
        view.focus();
      });
    }
    return el;
  }

  ignoreEvent(): boolean {
    return this.isPreviewBelow;
  }
}
