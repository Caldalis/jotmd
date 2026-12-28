import { EditorView, WidgetType } from '@codemirror/view';
import {
  type ParsedTable,
  type TableAlign,
  serializeMarkdownTable,
} from '@/editor/markdownParser';

export class TableWidget extends WidgetType {
  constructor(
    readonly table: ParsedTable,
    readonly raw: string,
    readonly from: number,
    readonly to: number,
  ) {
    super();
  }

  eq(other: TableWidget): boolean {
    return other.raw === this.raw && other.from === this.from && other.to === this.to;
  }

  toDOM(view: EditorView): HTMLElement {
    const wrap = document.createElement('div');
    wrap.className = 'jot-table-wrap';
    wrap.setAttribute('contenteditable', 'false');

    // Deep mutable clone for interactive edits
    const model: ParsedTable = {
      headers: [...this.table.headers],
      alignments: [...this.table.alignments],
      rows: this.table.rows.map((r) => [...r]),
    };

    let activeRow = -1; // -1 = header, >=0 = body row
    let activeCol = 0;

    const commit = (refocus?: { row: number; col: number }) => {
      const nextMd = serializeMarkdownTable(model);
      if (nextMd === this.raw) return;
      view.dispatch({
        changes: { from: this.from, to: this.to, insert: nextMd },
      });
      if (refocus) {
        requestAnimationFrame(() => {
          const selector = `[data-jot-table-from="${this.from}"] [data-cell="${refocus.row}:${refocus.col}"]`;
          const el = view.dom.querySelector<HTMLElement>(selector);
          el?.focus();
        });
      }
    };

    wrap.dataset.jotTableFrom = String(this.from);

    // Floating Table Toolbar
    const toolbar = document.createElement('div');
    toolbar.className = 'jot-table-toolbar';

    const addBtn = (
      label: string,
      title: string,
      onClick: () => void,
      extraClass = '',
    ) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = `jot-table-btn ${extraClass}`.trim();
      btn.textContent = label;
      btn.title = title;
      btn.addEventListener('mousedown', (e) => {
        e.preventDefault();
        e.stopPropagation();
        onClick();
      });
      toolbar.appendChild(btn);
      return btn;
    };

    const addSep = () => {
      const sep = document.createElement('span');
      sep.className = 'jot-table-sep';
      toolbar.appendChild(sep);
    };

    const setAlign = (align: TableAlign) => {
      model.alignments[activeCol] = align;
      commit({ row: activeRow, col: activeCol });
    };

    addBtn('⇽', 'Align Column Left', () => setAlign('left'));
    addBtn('↔', 'Align Column Center', () => setAlign('center'));
    addBtn('⇾', 'Align Column Right', () => setAlign('right'));
    addSep();
    addBtn('+ Row', 'Add Row Below', () => {
      const insertIdx = activeRow < 0 ? 0 : activeRow + 1;
      model.rows.splice(insertIdx, 0, new Array(model.headers.length).fill(''));
      commit({ row: insertIdx, col: activeCol });
    });
    addBtn('− Row', 'Delete Active Row', () => {
      if (activeRow >= 0 && model.rows.length > 0) {
        model.rows.splice(activeRow, 1);
        commit({ row: Math.min(activeRow, model.rows.length - 1), col: activeCol });
      }
    });
    addSep();
    addBtn('+ Col', 'Add Column After', () => {
      const idx = activeCol + 1;
      model.headers.splice(idx, 0, `Col ${idx + 1}`);
      model.alignments.splice(idx, 0, 'none');
      for (const r of model.rows) r.splice(idx, 0, '');
      commit({ row: activeRow, col: idx });
    });
    addBtn('− Col', 'Delete Active Column', () => {
      if (model.headers.length <= 1) return;
      model.headers.splice(activeCol, 1);
      model.alignments.splice(activeCol, 1);
      for (const r of model.rows) r.splice(activeCol, 1);
      commit({ row: activeRow, col: Math.max(0, activeCol - 1) });
    });
    addSep();
    addBtn('←', 'Move Column Left', () => {
      if (activeCol <= 0) return;
      const swap = <T,>(arr: T[], a: number, b: number) => {
        [arr[a], arr[b]] = [arr[b], arr[a]];
      };
      swap(model.headers, activeCol, activeCol - 1);
      swap(model.alignments, activeCol, activeCol - 1);
      for (const r of model.rows) swap(r, activeCol, activeCol - 1);
      commit({ row: activeRow, col: activeCol - 1 });
    });
    addBtn('→', 'Move Column Right', () => {
      if (activeCol >= model.headers.length - 1) return;
      const swap = <T,>(arr: T[], a: number, b: number) => {
        [arr[a], arr[b]] = [arr[b], arr[a]];
      };
      swap(model.headers, activeCol, activeCol + 1);
      swap(model.alignments, activeCol, activeCol + 1);
      for (const r of model.rows) swap(r, activeCol, activeCol + 1);
      commit({ row: activeRow, col: activeCol + 1 });
    });
    addSep();
    addBtn('</>', 'Edit Markdown Source', () => {
      view.dispatch({ selection: { anchor: this.from } });
      view.focus();
    });
    addBtn(
      '✕',
      'Delete Table',
      () => {
        view.dispatch({ changes: { from: this.from, to: this.to, insert: '' } });
        view.focus();
      },
      'jot-table-btn--danger',
    );

    wrap.appendChild(toolbar);

    // Build interactive HTML Table
    const tableEl = document.createElement('table');
    tableEl.className = 'jot-table';

    const bindCell = (
      cellEl: HTMLTableCellElement,
      rowIdx: number,
      colIdx: number,
      value: string,
    ) => {
      cellEl.contentEditable = 'true';
      cellEl.spellcheck = false;
      cellEl.dataset.cell = `${rowIdx}:${colIdx}`;
      cellEl.textContent = value;
      const align = model.alignments[colIdx];
      if (align && align !== 'none') {
        cellEl.style.textAlign = align;
      }

      cellEl.addEventListener('focus', () => {
        activeRow = rowIdx;
        activeCol = colIdx;
      });

      cellEl.addEventListener('blur', () => {
        const nextVal = cellEl.textContent ?? '';
        if (rowIdx === -1) {
          model.headers[colIdx] = nextVal;
        } else {
          model.rows[rowIdx][colIdx] = nextVal;
        }
        commit();
      });

      cellEl.addEventListener('keydown', (e) => {
        e.stopPropagation();
        if (e.key === 'Escape') {
          cellEl.blur();
          view.dispatch({ selection: { anchor: Math.min(view.state.doc.length, this.to + 1) } });
          view.focus();
          return;
        }
        if (e.key === 'Tab') {
          e.preventDefault();
          const nextVal = cellEl.textContent ?? '';
          if (rowIdx === -1) model.headers[colIdx] = nextVal;
          else model.rows[rowIdx][colIdx] = nextVal;

          const totalCols = model.headers.length;
          let nextRow = rowIdx;
          let nextCol = colIdx + (e.shiftKey ? -1 : 1);
          if (nextCol >= totalCols) {
            nextCol = 0;
            nextRow++;
            if (nextRow >= model.rows.length) {
              model.rows.push(new Array(totalCols).fill(''));
              commit({ row: nextRow, col: 0 });
              return;
            }
          } else if (nextCol < 0) {
            nextCol = totalCols - 1;
            nextRow--;
            if (nextRow < -1) nextRow = -1;
          }
          commit({ row: nextRow, col: nextCol });
          const nextEl = tableEl.querySelector<HTMLElement>(`[data-cell="${nextRow}:${nextCol}"]`);
          nextEl?.focus();
          return;
        }
        if (e.key === 'Enter' && (e.metaKey || e.ctrlKey || !e.shiftKey)) {
          e.preventDefault();
          const nextVal = cellEl.textContent ?? '';
          if (rowIdx === -1) model.headers[colIdx] = nextVal;
          else model.rows[rowIdx][colIdx] = nextVal;

          if (e.metaKey || e.ctrlKey || rowIdx === model.rows.length - 1) {
            const insertIdx = rowIdx < 0 ? 0 : rowIdx + 1;
            model.rows.splice(insertIdx, 0, new Array(model.headers.length).fill(''));
            commit({ row: insertIdx, col: colIdx });
          } else {
            const nextEl = tableEl.querySelector<HTMLElement>(
              `[data-cell="${rowIdx + 1}:${colIdx}"]`,
            );
            nextEl?.focus();
          }
        }
      });
    };

    const thead = document.createElement('thead');
    const headTr = document.createElement('tr');
    model.headers.forEach((h, c) => {
      const th = document.createElement('th');
      bindCell(th, -1, c, h);
      headTr.appendChild(th);
    });
    thead.appendChild(headTr);
    tableEl.appendChild(thead);

    const tbody = document.createElement('tbody');
    model.rows.forEach((row, r) => {
      const tr = document.createElement('tr');
      row.forEach((val, c) => {
        const td = document.createElement('td');
        bindCell(td, r, c, val);
        tr.appendChild(td);
      });
      tbody.appendChild(tr);
    });
    tableEl.appendChild(tbody);
    wrap.appendChild(tableEl);

    return wrap;
  }

  ignoreEvent(): boolean {
    return true;
  }
}
