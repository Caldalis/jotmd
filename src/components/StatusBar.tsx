import React, { useEffect, useRef, useState } from 'react';
import {
  AlignCenter,
  Code2,
  Eye,
  Lock,
  Maximize2,
  Unlock,
} from 'lucide-react';
import type { DocumentStats } from '@/types';
import { useI18n } from '@/i18n';

interface StatusBarProps {
  autoHide: boolean;
  sourceMode: boolean;
  focusMode: boolean;
  typewriterMode: boolean;
  readOnly: boolean;
  stats: DocumentStats;
  cursorLine: number;
  cursorCol: number;
  selectionWords: number;
  selectionChars: number;
  lineEnding: 'lf' | 'crlf';
  themeName: string;
  onToggleSourceMode: () => void;
  onToggleFocusMode: () => void;
  onToggleTypewriterMode: () => void;
  onToggleZenMode: () => void;
  onToggleReadOnly: () => void;
  onToggleLineEnding: () => void;
  onOpenThemeSettings: () => void;
}

export const StatusBar: React.FC<StatusBarProps> = ({
  autoHide,
  sourceMode,
  focusMode,
  typewriterMode,
  readOnly,
  stats,
  cursorLine,
  cursorCol,
  selectionWords,
  selectionChars,
  lineEnding,
  themeName,
  onToggleSourceMode,
  onToggleFocusMode,
  onToggleTypewriterMode,
  onToggleZenMode,
  onToggleReadOnly,
  onToggleLineEnding,
  onOpenThemeSettings,
}) => {
  const { t } = useI18n();
  const [wcOpen, setWcOpen] = useState(false);
  const popRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!wcOpen) return;
    const onDown = (e: MouseEvent) => {
      if (popRef.current && !popRef.current.contains(e.target as Node)) {
        setWcOpen(false);
      }
    };
    window.addEventListener('mousedown', onDown);
    return () => window.removeEventListener('mousedown', onDown);
  }, [wcOpen]);

  return (
    <footer className={`wb-statusbar ${autoHide ? 'wb-statusbar--autohide' : ''}`}>
      <div className="wb-status-group">
        <button
          type="button"
          className={`wb-status-btn ${sourceMode ? 'wb-status-btn--active' : ''}`}
          title={t('title.sourceMode')}
          onClick={onToggleSourceMode}
        >
          <Code2 size={12} />
          {sourceMode ? t('status.source') : t('status.live')}
        </button>

        <button
          type="button"
          className={`wb-status-btn ${focusMode ? 'wb-status-btn--active' : ''}`}
          title={`${t('sc.focusMode')} (F8)`}
          onClick={onToggleFocusMode}
        >
          <Eye size={12} />
          {t('status.focus')}
        </button>

        <button
          type="button"
          className={`wb-status-btn ${typewriterMode ? 'wb-status-btn--active' : ''}`}
          title={`${t('sc.typewriterMode')} (F9)`}
          onClick={onToggleTypewriterMode}
        >
          <AlignCenter size={12} />
          {t('status.typewriter')}
        </button>

        <button
          type="button"
          className="wb-status-btn"
          title={`${t('sc.zenMode')} (Cmd/Ctrl+Shift+Enter)`}
          onClick={onToggleZenMode}
        >
          <Maximize2 size={11} />
          {t('status.zen')}
        </button>

        <button
          type="button"
          className={`wb-status-btn ${readOnly ? 'wb-status-btn--active' : ''}`}
          title={t('status.readOnlyToggle')}
          onClick={onToggleReadOnly}
        >
          {readOnly ? <Lock size={11} /> : <Unlock size={11} />}
        </button>
      </div>

      <div className="wb-status-group" style={{ position: 'relative' }} ref={popRef}>
        <button
          type="button"
          className="wb-status-btn"
          title={t('status.switchTheme')}
          onClick={onOpenThemeSettings}
        >
          {themeName}
        </button>

        <button
          type="button"
          className="wb-status-btn"
          title={t('status.toggleLineEnding')}
          onClick={onToggleLineEnding}
        >
          {lineEnding.toUpperCase()}
        </button>

        <span className="wb-status-btn" style={{ cursor: 'default' }}>
          {t('status.lnCol', { line: cursorLine, col: cursorCol })}
        </span>

        <button
          type="button"
          className={`wb-status-btn ${wcOpen ? 'wb-status-btn--active' : ''}`}
          onClick={() => setWcOpen((v) => !v)}
          title={t('status.docStats')}
        >
          {selectionChars > 0
            ? `${selectionWords} / ${stats.words} ${t('status.wordsUnit')}`
            : `${stats.words.toLocaleString()} ${t('status.wordsUnit')}`}
        </button>

        {wcOpen && (
          <div className="wb-wordcount-popover">
            <h4>{t('status.docStats')}</h4>
            <div className="wb-wc-row">
              <span>{t('status.wordsLabel')}</span>
              <span>{stats.words.toLocaleString()}</span>
            </div>
            <div className="wb-wc-row">
              <span>{t('detail.characters')}</span>
              <span>{stats.charsWithSpaces.toLocaleString()}</span>
            </div>
            <div className="wb-wc-row">
              <span>{t('status.charsNoSpace')}</span>
              <span>{stats.charsWithoutSpaces.toLocaleString()}</span>
            </div>
            <div className="wb-wc-row">
              <span>{t('status.cjkLabel')}</span>
              <span>{stats.cjkChars.toLocaleString()}</span>
            </div>
            <div className="wb-wc-row">
              <span>{t('detail.paragraphs')}</span>
              <span>{stats.paragraphs.toLocaleString()}</span>
            </div>
            <div className="wb-wc-row">
              <span>{t('detail.lines')}</span>
              <span>{stats.lines.toLocaleString()}</span>
            </div>
            <div className="wb-wc-row">
              <span>{t('status.readingTime')}</span>
              <span>
                {stats.readingTimeMinutes === 0
                  ? t('status.lessThanMin')
                  : t('status.minUnit', { n: stats.readingTimeMinutes })}
              </span>
            </div>
            {selectionChars > 0 && (
              <>
                <div className="wb-menu-sep" />
                <div className="wb-wc-row">
                  <span>{t('status.selection')}</span>
                  <span>
                    {selectionWords} {t('status.wordsUnit')} · {selectionChars}{' '}
                    {t('status.charsUnit')}
                  </span>
                </div>
              </>
            )}
          </div>
        )}
      </div>
    </footer>
  );
};
