import { EditorView, WidgetType } from '@codemirror/view';
import { hostBridge } from '@/services/hostBridge';

export class ImageWidget extends WidgetType {
  constructor(
    readonly alt: string,
    readonly src: string,
    readonly from: number,
    readonly to: number,
    readonly docPath: string | null,
  ) {
    super();
  }

  eq(other: ImageWidget): boolean {
    return (
      other.alt === this.alt &&
      other.src === this.src &&
      other.docPath === this.docPath &&
      other.from === this.from
    );
  }

  toDOM(view: EditorView): HTMLElement {
    const wrap = document.createElement('span');
    wrap.className = 'jot-image-widget';
    wrap.setAttribute('contenteditable', 'false');

    const img = document.createElement('img');
    img.alt = this.alt;
    img.loading = 'lazy';

    const toolbar = document.createElement('span');
    toolbar.className = 'jot-image-toolbar';

    const setScale = (pct: number) => {
      img.style.width = pct === 100 ? '' : `${pct}%`;
    };

    for (const pct of [50, 75, 100]) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'jot-fence-btn';
      btn.textContent = `${pct}%`;
      btn.addEventListener('mousedown', (e) => {
        e.preventDefault();
        e.stopPropagation();
        setScale(pct);
      });
      toolbar.appendChild(btn);
    }

    const editBtn = document.createElement('button');
    editBtn.type = 'button';
    editBtn.className = 'jot-fence-btn';
    editBtn.textContent = '</>';
    editBtn.title = 'Edit image Markdown';
    editBtn.addEventListener('mousedown', (e) => {
      e.preventDefault();
      e.stopPropagation();
      view.dispatch({ selection: { anchor: this.from + 2 } });
      view.focus();
    });
    toolbar.appendChild(editBtn);

    wrap.appendChild(toolbar);
    wrap.appendChild(img);

    if (this.alt) {
      const cap = document.createElement('span');
      cap.className = 'jot-image-caption';
      cap.style.display = 'block';
      cap.textContent = this.alt;
      wrap.appendChild(cap);
    }

    img.addEventListener('error', () => {
      img.style.display = 'none';
      const broken = document.createElement('span');
      broken.className = 'jot-image-broken';
      broken.textContent = `🖼 Image not found: ${this.src}`;
      broken.addEventListener('mousedown', (e) => {
        e.preventDefault();
        view.dispatch({ selection: { anchor: this.from + 2 } });
        view.focus();
      });
      wrap.appendChild(broken);
    });

    img.addEventListener('dblclick', () => {
      view.dispatch({ selection: { anchor: this.from + 2 } });
      view.focus();
    });

    hostBridge
      .resolveImageUrl(this.src, this.docPath)
      .then((resolved) => {
        img.src = resolved;
      })
      .catch(() => {
        img.src = this.src;
      });

    return wrap;
  }

  ignoreEvent(): boolean {
    return true;
  }
}
