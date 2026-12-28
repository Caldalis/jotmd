import React, { useEffect, useRef, useState } from 'react';
import { ChevronDown, ChevronUp, Replace, X } from 'lucide-react';
import type { MarkdownEditorHandle } from '@/editor/MarkdownEditor';
import { useI18n } from '@/i18n';

interface FindReplaceBarProps {
  showReplace: boolean;
  getEditor: () => MarkdownEditorHandle | null;
  onClose: () => void;
}

export const FindReplaceBar: React.FC<FindReplaceBarProps> = ({
  showReplace: initialShowReplace,
  getEditor,
  onClose,
}) => {
  const { t } = useI18n();
  const [query, setQuery] = useState('');
  const [replacement, setReplacement] = useState('');
  const [caseSensitive, setCaseSensitive] = useState(false);
  const [regexp, setRegexp] = useState(false);
  const [wholeWord, setWholeWord] = useState(false);
  const [showReplace, setShowReplace] = useState(initialShowReplace);
  const [matchCount, setMatchCount] = useState(0);
  const inputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    setShowReplace(initialShowReplace);
  }, [initialShowReplace]);

  useEffect(() => {
    inputRef.current?.focus();
    inputRef.current?.select();
  }, []);

  useEffect(() => {
    const editor = getEditor();
    if (!editor) return;
    const n = editor.searchUpdate({
      search: query,
      replace: replacement,
      caseSensitive,
      regexp,
      wholeWord,
    });
    setMatchCount(n);
  }, [query, replacement, caseSensitive, regexp, wholeWord, getEditor]);

  const handleClose = () => {
    const editor = getEditor();
    editor?.searchClear();
    editor?.focus();
    onClose();
  };

  return (
    <div
      className="wb-find-bar"
      onKeyDown={(e) => {
        if (e.key === 'Escape') {
          e.preventDefault();
          handleClose();
        }
      }}
    >
      <div className="wb-find-row">
        <button
          type="button"
          className={`wb-icon-btn ${showReplace ? 'wb-icon-btn--active' : ''}`}
          title={t('find.toggleReplace')}
          onClick={() => setShowReplace((v) => !v)}
        >
          <Replace size={13} />
        </button>
        <input
          ref={inputRef}
          className="wb-find-input"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={t('find.placeholder')}
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              if (e.shiftKey) getEditor()?.searchPrev();
              else getEditor()?.searchNext();
            }
          }}
        />
        <span className="wb-find-count">
          {query ? (matchCount === 0 ? '0' : `${matchCount}`) : ''}
        </span>
        <button
          type="button"
          className={`wb-pill-toggle ${caseSensitive ? 'wb-pill-toggle--active' : ''}`}
          onClick={() => setCaseSensitive((v) => !v)}
          title={t('sidebar.matchCase')}
        >
          Aa
        </button>
        <button
          type="button"
          className={`wb-pill-toggle ${wholeWord ? 'wb-pill-toggle--active' : ''}`}
          onClick={() => setWholeWord((v) => !v)}
          title={t('sidebar.wholeWord')}
        >
          \b
        </button>
        <button
          type="button"
          className={`wb-pill-toggle ${regexp ? 'wb-pill-toggle--active' : ''}`}
          onClick={() => setRegexp((v) => !v)}
          title={t('sidebar.regex')}
        >
          .*
        </button>
        <button
          type="button"
          className="wb-icon-btn"
          title={t('find.prev')}
          onClick={() => getEditor()?.searchPrev()}
        >
          <ChevronUp size={14} />
        </button>
        <button
          type="button"
          className="wb-icon-btn"
          title={t('find.next')}
          onClick={() => getEditor()?.searchNext()}
        >
          <ChevronDown size={14} />
        </button>
        <button type="button" className="wb-icon-btn" title={t('find.close')} onClick={handleClose}>
          <X size={14} />
        </button>
      </div>

      {showReplace && (
        <div className="wb-find-row" style={{ paddingLeft: 33 }}>
          <input
            className="wb-find-input"
            value={replacement}
            onChange={(e) => setReplacement(e.target.value)}
            placeholder={t('find.replacePlaceholder')}
            onKeyDown={(e) => {
              if (e.key === 'Enter') {
                e.preventDefault();
                getEditor()?.searchReplace();
              }
            }}
          />
          <button
            type="button"
            className="wb-secondary-btn"
            style={{ padding: '3px 8px', fontSize: 11.5 }}
            onClick={() => getEditor()?.searchReplace()}
          >
            {t('find.replace')}
          </button>
          <button
            type="button"
            className="wb-secondary-btn"
            style={{ padding: '3px 8px', fontSize: 11.5 }}
            onClick={() => getEditor()?.searchReplaceAll()}
          >
            {t('find.replaceAll')}
          </button>
        </div>
      )}
    </div>
  );
};
