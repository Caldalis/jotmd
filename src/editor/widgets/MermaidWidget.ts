import { EditorView, WidgetType } from '@codemirror/view';

const svgCache = new Map<string, string>();
let mermaidLoader: Promise<typeof import('mermaid').default> | null = null;
let renderSeq = 0;

async function getMermaid(isDark: boolean) {
  if (!mermaidLoader) {
    mermaidLoader = import('mermaid').then((m) => m.default);
  }
  const mermaid = await mermaidLoader;
  mermaid.initialize({
    startOnLoad: false,
    securityLevel: 'strict',
    theme: isDark ? 'dark' : 'default',
    fontFamily: 'inherit',
  });
  return mermaid;
}

export class MermaidWidget extends WidgetType {
  constructor(
    readonly code: string,
    readonly from: number,
    readonly isDark: boolean,
    readonly isPreviewBelow = false,
  ) {
    super();
  }

  eq(other: MermaidWidget): boolean {
    return (
      other.code === this.code &&
      other.from === this.from &&
      other.isDark === this.isDark &&
      other.isPreviewBelow === this.isPreviewBelow
    );
  }

  toDOM(view: EditorView): HTMLElement {
    const wrap = document.createElement('div');
    wrap.className = 'jot-mermaid-widget';
    wrap.setAttribute('contenteditable', 'false');

    const badge = document.createElement('span');
    badge.className = 'jot-mermaid-badge';
    badge.textContent = this.isPreviewBelow ? 'Mermaid Live Preview' : 'Mermaid · Click to edit';
    wrap.appendChild(badge);

    const container = document.createElement('div');
    container.style.width = '100%';
    container.style.display = 'flex';
    container.style.justifyContent = 'center';
    wrap.appendChild(container);

    const cacheKey = `${this.isDark ? 'd' : 'l'}:${this.code}`;
    const cached = svgCache.get(cacheKey);
    if (cached) {
      container.innerHTML = cached;
    } else {
      container.innerHTML = `<span style="color:var(--muted-color);font-size:12px;">Rendering Mermaid diagram…</span>`;
      const id = `jot-mmd-${++renderSeq}`;
      getMermaid(this.isDark)
        .then((mermaid) => mermaid.render(id, this.code.trim() || 'flowchart LR\n  A --> B'))
        .then(({ svg }) => {
          svgCache.set(cacheKey, svg);
          if (svgCache.size > 120) {
            const firstKey = svgCache.keys().next().value;
            if (firstKey) svgCache.delete(firstKey);
          }
          container.innerHTML = svg;
        })
        .catch((err) => {
          const msg = err instanceof Error ? err.message : String(err);
          container.innerHTML = `<div class="jot-math-error">Mermaid error: ${msg.replace(/</g, '&lt;')}</div>`;
        });
    }

    if (!this.isPreviewBelow) {
      wrap.addEventListener('mousedown', (e) => {
        e.preventDefault();
        const target = Math.min(view.state.doc.length, this.from + 11);
        view.dispatch({ selection: { anchor: target } });
        view.focus();
      });
    }

    return wrap;
  }

  ignoreEvent(): boolean {
    return this.isPreviewBelow;
  }
}
