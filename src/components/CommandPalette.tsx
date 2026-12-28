import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Command, FileText, Search } from 'lucide-react';
import type { PaletteCommand, QuickOpenFile } from '@/types';
import { useI18n } from '@/i18n';

interface CommandPaletteProps {
  mode: 'commands' | 'quickOpen';
  commands: PaletteCommand[];
  files: QuickOpenFile[];
  recentFiles: string[];
  onOpenFile: (path: string) => void;
  onClose: () => void;
}

function fuzzyScore(text: string, query: string): number {
  const t = text.toLowerCase();
  const q = query.toLowerCase();
  if (!q) return 1;
  const idx = t.indexOf(q);
  if (idx >= 0) return 100 - idx;
  let ti = 0;
  let score = 0;
  for (let qi = 0; qi < q.length; qi++) {
    const found = t.indexOf(q[qi], ti);
    if (found < 0) return -1;
    score += found === ti ? 5 : 1;
    ti = found + 1;
  }
  return score;
}

export const CommandPalette: React.FC<CommandPaletteProps> = ({
  mode,
  commands,
  files,
  recentFiles,
  onOpenFile,
  onClose,
}) => {
  const { t } = useI18n();
  const [query, setQuery] = useState('');
  const [selected, setSelected] = useState(0);
  const inputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    inputRef.current?.focus();
    setQuery('');
    setSelected(0);
  }, [mode]);

  const filteredCommands = useMemo(() => {
    if (mode !== 'commands') return [];
    const q = query.trim();
    if (!q) return commands;
    return commands
      .map((c) => {
        const hay = `${c.category} ${c.label} ${(c.keywords ?? []).join(' ')}`;
        return { item: c, score: fuzzyScore(hay, q) };
      })
      .filter((x) => x.score > 0)
      .sort((a, b) => b.score - a.score)
      .map((x) => x.item);
  }, [mode, commands, query]);

  const filteredFiles = useMemo(() => {
    if (mode !== 'quickOpen') return [];
    const seen = new Set<string>();
    const all: QuickOpenFile[] = [];
    for (const f of files) {
      seen.add(f.path);
      all.push(f);
    }
    for (const rp of recentFiles) {
      if (!seen.has(rp)) {
        const name = rp.replace(/\\/g, '/').split('/').pop() ?? rp;
        all.push({ path: rp, relativePath: rp, name, modified: 0 });
      }
    }
    const q = query.trim();
    if (!q) return all.slice(0, 60);
    return all
      .map((f) => ({ item: f, score: fuzzyScore(`${f.name} ${f.relativePath}`, q) }))
      .filter((x) => x.score > 0)
      .sort((a, b) => b.score - a.score)
      .slice(0, 60)
      .map((x) => x.item);
  }, [mode, files, recentFiles, query]);

  const count = mode === 'commands' ? filteredCommands.length : filteredFiles.length;

  useEffect(() => {
    setSelected(0);
  }, [query]);

  const triggerSelected = () => {
    if (mode === 'commands') {
      const cmd = filteredCommands[selected];
      if (cmd) {
        onClose();
        cmd.run();
      }
    } else {
      const f = filteredFiles[selected];
      if (f) {
        onClose();
        onOpenFile(f.path);
      }
    }
  };

  return (
    <div className="wb-overlay" onMouseDown={onClose}>
      <div
        className="wb-palette"
        onMouseDown={(e) => e.stopPropagation()}
        onKeyDown={(e) => {
          if (e.key === 'Escape') {
            e.preventDefault();
            onClose();
          } else if (e.key === 'ArrowDown') {
            e.preventDefault();
            if (count > 0) setSelected((s) => (s + 1) % count);
          } else if (e.key === 'ArrowUp') {
            e.preventDefault();
            if (count > 0) setSelected((s) => (s - 1 + count) % count);
          } else if (e.key === 'Enter') {
            e.preventDefault();
            triggerSelected();
          }
        }}
      >
        <div className="wb-palette-input-wrap">
          {mode === 'commands' ? (
            <Command size={16} style={{ color: 'var(--muted-color)' }} />
          ) : (
            <Search size={16} style={{ color: 'var(--muted-color)' }} />
          )}
          <input
            ref={inputRef}
            className="wb-palette-input"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={
              mode === 'commands'
                ? t('palette.cmdPlaceholder')
                : t('palette.filePlaceholder')
            }
          />
          <span className="wb-kbd">Esc</span>
        </div>

        <div className="wb-palette-list">
          {count === 0 ? (
            <div className="wb-empty-state">
              {mode === 'commands' ? t('palette.noCommands') : t('palette.noFiles')}
            </div>
          ) : mode === 'commands' ? (
            filteredCommands.map((cmd, idx) => (
              <div
                key={cmd.id}
                className={`wb-palette-item ${idx === selected ? 'wb-palette-item--selected' : ''}`}
                onMouseEnter={() => setSelected(idx)}
                onClick={() => {
                  onClose();
                  cmd.run();
                }}
              >
                <div className="wb-palette-item-left">
                  <span className="wb-palette-cat">{cmd.category}</span>
                  <span className="wb-palette-label">
                    {cmd.label}
                    {cmd.active ? ' ✓' : ''}
                  </span>
                </div>
                {cmd.shortcut && <span className="wb-kbd">{cmd.shortcut}</span>}
              </div>
            ))
          ) : (
            filteredFiles.map((f, idx) => (
              <div
                key={f.path}
                className={`wb-palette-item ${idx === selected ? 'wb-palette-item--selected' : ''}`}
                onMouseEnter={() => setSelected(idx)}
                onClick={() => {
                  onClose();
                  onOpenFile(f.path);
                }}
              >
                <div className="wb-palette-item-left">
                  <FileText size={14} style={{ color: 'var(--muted-color)', flexShrink: 0 }} />
                  <div style={{ minWidth: 0 }}>
                    <div className="wb-palette-label">{f.name}</div>
                    <div
                      style={{
                        fontSize: 11,
                        color: 'var(--muted-color)',
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                        whiteSpace: 'nowrap',
                      }}
                    >
                      {f.relativePath}
                    </div>
                  </div>
                </div>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
};
