import React, { useEffect } from 'react';

export interface ContextMenuItem {
  type?: 'item' | 'separator';
  label?: string;
  shortcut?: string;
  danger?: boolean;
  onClick?: () => void;
}

interface ContextMenuProps {
  x: number;
  y: number;
  items: ContextMenuItem[];
  onClose: () => void;
}

export const ContextMenu: React.FC<ContextMenuProps> = ({ x, y, items, onClose }) => {
  useEffect(() => {
    const close = () => onClose();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('mousedown', close);
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('mousedown', close);
      window.removeEventListener('keydown', onKey);
    };
  }, [onClose]);

  const left = Math.min(x, window.innerWidth - 230);
  const top = Math.min(y, window.innerHeight - Math.min(340, items.length * 30 + 16));

  return (
    <div
      className="wb-floating-menu"
      style={{ left: Math.max(8, left), top: Math.max(8, top) }}
      onMouseDown={(e) => e.stopPropagation()}
    >
      {items.map((item, idx) =>
        item.type === 'separator' ? (
          <div key={`sep-${idx}`} className="wb-menu-sep" />
        ) : (
          <button
            key={`${item.label}-${idx}`}
            type="button"
            className={`wb-menu-item ${item.danger ? 'wb-menu-item--danger' : ''}`}
            onClick={() => {
              onClose();
              item.onClick?.();
            }}
          >
            <span>{item.label}</span>
            {item.shortcut && <span className="wb-kbd">{item.shortcut}</span>}
          </button>
        ),
      )}
    </div>
  );
};
