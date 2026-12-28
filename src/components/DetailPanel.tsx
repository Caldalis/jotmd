import React, { useMemo, useState } from 'react';
import {
  Bookmark,
  Clock,
  ExternalLink,
  Image as ImageIcon,
  Info,
  Link2,
  ListTree,
  Plus,
  RotateCcw,
  Search,
  Trash2,
} from 'lucide-react';
import type {
  BookmarkMark,
  DetailTabId,
  DocumentLinkItem,
  DocumentStats,
  OutlineHeading,
  SnapshotEntry,
} from '@/types';
import { hostBridge } from '@/services/hostBridge';
import { useI18n } from '@/i18n';

interface DetailPanelProps {
  width: number;
  activeTab: DetailTabId;
  outline: OutlineHeading[];
  cursorLine: number;
  stats: DocumentStats;
  filePath: string | null;
  lineEnding: 'lf' | 'crlf';
  marks: BookmarkMark[];
  snapshots: SnapshotEntry[];
  links: DocumentLinkItem[];
  onChangeTab: (tab: DetailTabId) => void;
  onJumpToLine: (line: number) => void;
  onJumpToOffset: (offset: number) => void;
  onAddMark: () => void;
  onRemoveMark: (id: string) => void;
  onSaveSnapshot: () => void;
  onRestoreSnapshot: (id: string) => void;
}

function formatTime(ts: number): string {
  if (!ts) return '';
  const d = new Date(ts);
  return d.toLocaleString(undefined, {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  });
}

export const DetailPanel: React.FC<DetailPanelProps> = ({
  width,
  activeTab,
  outline,
  cursorLine,
  stats,
  filePath,
  lineEnding,
  marks,
  snapshots,
  links,
  onChangeTab,
  onJumpToLine,
  onJumpToOffset,
  onAddMark,
  onRemoveMark,
  onSaveSnapshot,
  onRestoreSnapshot,
}) => {
  const { t } = useI18n();
  const [outlineFilter, setOutlineFilter] = useState('');

  const minLevel = useMemo(
    () => (outline.length ? Math.min(...outline.map((h) => h.level)) : 1),
    [outline],
  );

  const activeHeadingLine = useMemo(() => {
    let active = -1;
    for (const h of outline) {
      if (h.line <= cursorLine) active = h.line;
      else break;
    }
    return active;
  }, [outline, cursorLine]);

  const filteredOutline = useMemo(() => {
    const q = outlineFilter.trim().toLowerCase();
    if (!q) return outline;
    return outline.filter((h) => h.text.toLowerCase().includes(q));
  }, [outline, outlineFilter]);

  const tabs: Array<{ id: DetailTabId; label: string; icon: React.ReactNode }> = [
    { id: 'outline', label: t('detail.outline'), icon: <ListTree size={13} /> },
    { id: 'info', label: t('detail.info'), icon: <Info size={13} /> },
    { id: 'marks', label: t('detail.marks'), icon: <Bookmark size={13} /> },
    { id: 'history', label: t('detail.history'), icon: <Clock size={13} /> },
    { id: 'links', label: t('detail.links'), icon: <Link2 size={13} /> },
  ];

  return (
    <aside className="wb-detail" style={{ width }}>
      <div className="wb-detail-tabs">
        {tabs.map((tabItem) => (
          <button
            key={tabItem.id}
            type="button"
            className={`wb-detail-tab-btn ${
              activeTab === tabItem.id ? 'wb-detail-tab-btn--active' : ''
            }`}
            title={tabItem.label}
            onClick={() => onChangeTab(tabItem.id)}
          >
            {tabItem.icon}
          </button>
        ))}
        <span
          style={{
            marginLeft: 'auto',
            fontSize: 11.5,
            fontWeight: 600,
            color: 'var(--muted-color)',
            paddingRight: 4,
          }}
        >
          {tabs.find((x) => x.id === activeTab)?.label}
        </span>
      </div>

      {activeTab === 'outline' && (
        <>
          <div className="wb-search-box">
            <Search size={12} style={{ color: 'var(--muted-color)' }} />
            <input
              value={outlineFilter}
              onChange={(e) => setOutlineFilter(e.target.value)}
              placeholder={t('detail.filterHeadings')}
            />
          </div>
          <div className="wb-panel-scroll">
            {filteredOutline.length === 0 ? (
              <div className="wb-empty-state">
                {outline.length === 0
                  ? t('detail.noHeadings')
                  : t('detail.noMatchingHeadings')}
              </div>
            ) : (
              filteredOutline.map((h, idx) => (
                <div
                  key={`${h.line}-${idx}`}
                  className={`wb-outline-item ${
                    h.line === activeHeadingLine ? 'wb-outline-item--active' : ''
                  }`}
                  style={{ paddingLeft: 10 + (h.level - minLevel) * 14 }}
                  onClick={() => onJumpToLine(h.line)}
                  title={`L${h.line}: ${h.text}`}
                >
                  <span className="wb-outline-text">{h.text}</span>
                </div>
              ))
            )}
          </div>
        </>
      )}

      {activeTab === 'info' && (
        <div className="wb-panel-scroll">
          <div className="wb-stat-grid">
            <div className="wb-stat-card">
              <div className="wb-stat-value">{stats.words.toLocaleString()}</div>
              <div className="wb-stat-label">{t('detail.words')}</div>
            </div>
            <div className="wb-stat-card">
              <div className="wb-stat-value">
                {stats.readingTimeMinutes === 0
                  ? t('status.lessThanMin')
                  : t('status.minUnit', { n: stats.readingTimeMinutes })}
              </div>
              <div className="wb-stat-label">{t('detail.readTime')}</div>
            </div>
            <div className="wb-stat-card">
              <div className="wb-stat-value">{stats.charsWithSpaces.toLocaleString()}</div>
              <div className="wb-stat-label">{t('detail.characters')}</div>
            </div>
            <div className="wb-stat-card">
              <div className="wb-stat-value">{stats.cjkChars.toLocaleString()}</div>
              <div className="wb-stat-label">{t('detail.cjkChars')}</div>
            </div>
            <div className="wb-stat-card">
              <div className="wb-stat-value">{stats.paragraphs.toLocaleString()}</div>
              <div className="wb-stat-label">{t('detail.paragraphs')}</div>
            </div>
            <div className="wb-stat-card">
              <div className="wb-stat-value">{stats.lines.toLocaleString()}</div>
              <div className="wb-stat-label">{t('detail.lines')}</div>
            </div>
          </div>

          <div className="wb-info-meta">
            <div className="wb-info-row">
              <span>{t('detail.encoding')}</span>
              <strong>UTF-8</strong>
            </div>
            <div className="wb-info-row">
              <span>{t('detail.lineEnding')}</span>
              <strong>{lineEnding.toUpperCase()}</strong>
            </div>
            <div className="wb-info-row">
              <span>{t('detail.headings')}</span>
              <strong>{outline.length}</strong>
            </div>
            <div className="wb-info-row">
              <span>{t('detail.location')}</span>
              <strong title={filePath ?? t('detail.unsaved')}>
                {filePath ? filePath.replace(/\\/g, '/').split('/').pop() : t('detail.unsaved')}
              </strong>
            </div>
            {filePath && (
              <button
                type="button"
                className="wb-secondary-btn"
                style={{ marginTop: 6, justifyContent: 'center' }}
                onClick={() => void hostBridge.revealInFileManager(filePath)}
              >
                {t('detail.revealInFinder')}
              </button>
            )}
          </div>
        </div>
      )}

      {activeTab === 'marks' && (
        <div className="wb-panel-scroll">
          <div style={{ padding: '4px 4px 10px' }}>
            <button
              type="button"
              className="wb-secondary-btn"
              style={{ width: '100%', justifyContent: 'center' }}
              onClick={onAddMark}
            >
              <Plus size={13} />
              {t('detail.bookmarkLine', { line: cursorLine })}
            </button>
          </div>
          {marks.length === 0 ? (
            <div className="wb-empty-state">{t('detail.noMarks')}</div>
          ) : (
            marks.map((mk) => (
              <div
                key={mk.id}
                className="wb-list-card"
                onClick={() => onJumpToLine(mk.line)}
              >
                <div className="wb-list-card-title">{mk.label}</div>
                <div className="wb-list-card-sub">
                  <span>{t('detail.lineNum', { line: mk.line })}</span>
                  <button
                    type="button"
                    className="wb-icon-btn"
                    style={{ width: 20, height: 20 }}
                    title={t('detail.removeMark')}
                    onClick={(e) => {
                      e.stopPropagation();
                      onRemoveMark(mk.id);
                    }}
                  >
                    <Trash2 size={12} />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>
      )}

      {activeTab === 'history' && (
        <div className="wb-panel-scroll">
          <div style={{ padding: '4px 4px 10px' }}>
            <button
              type="button"
              className="wb-secondary-btn"
              style={{ width: '100%', justifyContent: 'center' }}
              onClick={onSaveSnapshot}
            >
              <Clock size={13} />
              {t('detail.saveSnapshot')}
            </button>
          </div>
          {snapshots.length === 0 ? (
            <div className="wb-empty-state">{t('detail.noSnapshots')}</div>
          ) : (
            snapshots.map((snap) => (
              <div key={snap.id} className="wb-list-card">
                <div className="wb-list-card-title">{snap.preview || '(empty)'}</div>
                <div className="wb-list-card-sub">
                  <span>
                    {formatTime(snap.timestamp)} · {(snap.size / 1024).toFixed(1)} KB
                  </span>
                  <button
                    type="button"
                    className="wb-icon-btn"
                    style={{ width: 22, height: 22 }}
                    title={t('detail.restoreVersion')}
                    onClick={() => onRestoreSnapshot(snap.id)}
                  >
                    <RotateCcw size={12} />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>
      )}

      {activeTab === 'links' && (
        <div className="wb-panel-scroll">
          {links.length === 0 ? (
            <div className="wb-empty-state">{t('detail.noLinks')}</div>
          ) : (
            links.map((item, idx) => (
              <div
                key={`${item.offset}-${idx}`}
                className="wb-list-card"
                onClick={() => onJumpToOffset(item.offset)}
              >
                <div
                  className="wb-list-card-title"
                  style={{ display: 'flex', alignItems: 'center', gap: 6 }}
                >
                  {item.kind === 'image' ? <ImageIcon size={13} /> : <Link2 size={13} />}
                  <span style={{ overflow: 'hidden', textOverflow: 'ellipsis' }}>
                    {item.text}
                  </span>
                </div>
                <div className="wb-list-card-sub">
                  <span
                    style={{
                      overflow: 'hidden',
                      textOverflow: 'ellipsis',
                      whiteSpace: 'nowrap',
                      maxWidth: 165,
                    }}
                    title={item.url}
                  >
                    L{item.line} · {item.url}
                  </span>
                  {/^https?:\/\//i.test(item.url) && (
                    <button
                      type="button"
                      className="wb-icon-btn"
                      style={{ width: 20, height: 20 }}
                      title={t('detail.openUrl')}
                      onClick={(e) => {
                        e.stopPropagation();
                        void hostBridge.openExternalUrl(item.url);
                      }}
                    >
                      <ExternalLink size={12} />
                    </button>
                  )}
                </div>
              </div>
            ))
          )}
        </div>
      )}
    </aside>
  );
};
