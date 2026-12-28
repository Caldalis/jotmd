import React, { useEffect, useMemo, useState } from 'react';
import { type I18nKey, useI18n } from '@/i18n';

interface SlashDef {
  id: string;
  labelKey: I18nKey;
  hint: string;
  keywords: string[];
  commandId: string;
}

const SLASH_DEFS: SlashDef[] = [
  { id: 'h1', labelKey: 'slash.h1', hint: '#', keywords: ['h1', 'title', 'heading', '标题'], commandId: 'paragraph.heading1' },
  { id: 'h2', labelKey: 'slash.h2', hint: '##', keywords: ['h2', 'section', 'heading', '标题'], commandId: 'paragraph.heading2' },
  { id: 'h3', labelKey: 'slash.h3', hint: '###', keywords: ['h3', 'sub', 'heading', '标题'], commandId: 'paragraph.heading3' },
  { id: 'table', labelKey: 'slash.table', hint: '| |', keywords: ['table', 'grid', '表格'], commandId: 'paragraph.table' },
  { id: 'code', labelKey: 'slash.code', hint: '```', keywords: ['code', 'fence', 'snippet', '代码'], commandId: 'paragraph.codeFence' },
  { id: 'math', labelKey: 'slash.math', hint: '$$', keywords: ['math', 'latex', 'equation', 'katex', '公式'], commandId: 'paragraph.mathBlock' },
  { id: 'mermaid', labelKey: 'slash.mermaid', hint: 'mmd', keywords: ['mermaid', 'diagram', 'flowchart', 'chart', '图表'], commandId: 'paragraph.mermaid' },
  { id: 'task', labelKey: 'slash.task', hint: '[ ]', keywords: ['todo', 'task', 'checkbox', '任务'], commandId: 'paragraph.taskList' },
  { id: 'quote', labelKey: 'slash.quote', hint: '>', keywords: ['quote', 'blockquote', '引用'], commandId: 'paragraph.quote' },
  { id: 'note', labelKey: 'slash.note', hint: '[!NOTE]', keywords: ['note', 'callout', 'alert', '提示'], commandId: 'paragraph.alertNote' },
  { id: 'tip', labelKey: 'slash.tip', hint: '[!TIP]', keywords: ['tip', 'callout', 'alert', '技巧'], commandId: 'paragraph.alertTip' },
  { id: 'warning', labelKey: 'slash.warning', hint: '[!WARN]', keywords: ['warn', 'warning', 'alert', '警告'], commandId: 'paragraph.alertWarning' },
  { id: 'toc', labelKey: 'slash.toc', hint: '[TOC]', keywords: ['toc', 'outline', 'contents', '目录'], commandId: 'paragraph.toc' },
  { id: 'hr', labelKey: 'slash.hr', hint: '---', keywords: ['hr', 'divider', 'line', '分割线'], commandId: 'paragraph.hr' },
  { id: 'fm', labelKey: 'slash.fm', hint: '---', keywords: ['yaml', 'frontmatter', 'meta', '元数据'], commandId: 'paragraph.frontMatter' },
  { id: 'image', labelKey: 'slash.image', hint: '![]()', keywords: ['img', 'image', 'photo', '图片'], commandId: 'format.image' },
];

interface SlashMenuProps {
  x: number;
  y: number;
  query: string;
  onSelect: (commandId: string) => void;
  onClose: () => void;
}

export const SlashMenu: React.FC<SlashMenuProps> = ({ x, y, query, onSelect, onClose }) => {
  const { t } = useI18n();
  const [selectedIndex, setSelectedIndex] = useState(0);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    const mapped = SLASH_DEFS.map((d) => ({ ...d, label: t(d.labelKey) }));
    if (!q) return mapped;
    return mapped.filter(
      (it) =>
        it.label.toLowerCase().includes(q) ||
        it.keywords.some((k) => k.includes(q)),
    );
  }, [query, t]);

  useEffect(() => {
    setSelectedIndex(0);
  }, [query]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (filtered.length === 0) return;
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        setSelectedIndex((i) => (i + 1) % filtered.length);
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        setSelectedIndex((i) => (i - 1 + filtered.length) % filtered.length);
      } else if (e.key === 'Enter' || e.key === 'Tab') {
        e.preventDefault();
        onSelect(filtered[selectedIndex].commandId);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [filtered, selectedIndex, onSelect, onClose]);

  if (filtered.length === 0) return null;

  const clampedX = Math.min(x, window.innerWidth - 250);
  const clampedY = Math.min(y, window.innerHeight - 300);

  return (
    <div
      className="wb-floating-menu"
      style={{ left: Math.max(8, clampedX), top: Math.max(8, clampedY) }}
      onMouseDown={(e) => e.preventDefault()}
    >
      {filtered.map((item, idx) => (
        <button
          key={item.id}
          type="button"
          className={`wb-menu-item ${idx === selectedIndex ? 'wb-menu-item--active' : ''}`}
          onMouseEnter={() => setSelectedIndex(idx)}
          onClick={() => onSelect(item.commandId)}
        >
          <span>{item.label}</span>
          <span className="wb-kbd">{item.hint}</span>
        </button>
      ))}
    </div>
  );
};
