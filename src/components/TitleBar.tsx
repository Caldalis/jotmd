import React from 'react';
import {
  Code2,
  Columns2,
  Moon,
  PanelLeft,
  PanelRight,
  Plus,
  Search,
  Settings,
  Sun,
  X,
} from 'lucide-react';
import type { DocumentTab } from '@/types';
import { hostBridge } from '@/services/hostBridge';
import { useI18n } from '@/i18n';

interface TitleBarProps {
  platform: 'mac' | 'win' | 'linux';
  tabs: DocumentTab[];
  activeTabId: string;
  sidebarOpen: boolean;
  detailOpen: boolean;
  splitView: boolean;
  sourceMode: boolean;
  isDark: boolean;
  onSelectTab: (id: string) => void;
  onCloseTab: (id: string) => void;
  onNewTab: () => void;
  onToggleSidebar: () => void;
  onToggleDetail: () => void;
  onToggleSplit: () => void;
  onToggleSourceMode: () => void;
  onToggleLightDark: () => void;
  onOpenQuickOpen: () => void;
  onOpenSettings: () => void;
}

export const TitleBar: React.FC<TitleBarProps> = ({
  platform,
  tabs,
  activeTabId,
  sidebarOpen,
  detailOpen,
  splitView,
  sourceMode,
  isDark,
  onSelectTab,
  onCloseTab,
  onNewTab,
  onToggleSidebar,
  onToggleDetail,
  onToggleSplit,
  onToggleSourceMode,
  onToggleLightDark,
  onOpenQuickOpen,
  onOpenSettings,
}) => {
  const { t } = useI18n();

  const handleDragMouseDown = (e: React.MouseEvent) => {
    if (e.button === 0 && (e.target as HTMLElement).closest('button') === null) {
      void hostBridge.startWindowDrag();
    }
  };

  return (
    <header
      className={`wb-titlebar ${platform === 'mac' ? 'wb-titlebar--mac' : ''}`}
      onMouseDown={handleDragMouseDown}
    >
      <div className="wb-titlebar-actions">
        <button
          type="button"
          className={`wb-icon-btn ${sidebarOpen ? 'wb-icon-btn--active' : ''}`}
          title={t('title.toggleSidebar')}
          onClick={onToggleSidebar}
        >
          <PanelLeft size={15} />
        </button>
        <button
          type="button"
          className="wb-icon-btn"
          title={t('title.quickOpen')}
          onClick={onOpenQuickOpen}
        >
          <Search size={14} />
        </button>
      </div>

      <div className="wb-tabs-strip" role="tablist">
        {tabs.map((tab) => {
          const active = tab.id === activeTabId;
          return (
            <div
              key={tab.id}
              role="tab"
              aria-selected={active}
              className={`wb-tab ${active ? 'wb-tab--active' : ''}`}
              onClick={() => onSelectTab(tab.id)}
              onMouseDown={(e) => {
                e.stopPropagation();
                if (e.button === 1) {
                  e.preventDefault();
                  onCloseTab(tab.id);
                }
              }}
              title={tab.path ?? tab.title}
            >
              {tab.dirty && <span className="wb-tab-dirty" title={t('title.unsaved')} />}
              <span className="wb-tab-title">{tab.title}</span>
              <button
                type="button"
                className="wb-tab-close"
                title={t('title.closeTab')}
                onClick={(e) => {
                  e.stopPropagation();
                  onCloseTab(tab.id);
                }}
              >
                <X size={12} />
              </button>
            </div>
          );
        })}

        <button
          type="button"
          className="wb-icon-btn"
          title={t('title.newTab')}
          onClick={onNewTab}
          style={{ marginLeft: 2, marginBottom: 3 }}
        >
          <Plus size={14} />
        </button>

        <div className="wb-drag-spacer" data-tauri-drag-region />
      </div>

      <div className="wb-titlebar-actions">
        <button
          type="button"
          className={`wb-icon-btn ${sourceMode ? 'wb-icon-btn--active' : ''}`}
          title={t('title.sourceMode')}
          onClick={onToggleSourceMode}
        >
          <Code2 size={15} />
        </button>
        <button
          type="button"
          className={`wb-icon-btn ${splitView ? 'wb-icon-btn--active' : ''}`}
          title={t('title.splitView')}
          onClick={onToggleSplit}
        >
          <Columns2 size={15} />
        </button>
        <button
          type="button"
          className="wb-icon-btn"
          title={isDark ? t('title.switchLight') : t('title.switchDark')}
          onClick={onToggleLightDark}
        >
          {isDark ? <Sun size={14} /> : <Moon size={14} />}
        </button>
        <button
          type="button"
          className="wb-icon-btn"
          title={t('title.preferences')}
          onClick={onOpenSettings}
        >
          <Settings size={14} />
        </button>
        <button
          type="button"
          className={`wb-icon-btn ${detailOpen ? 'wb-icon-btn--active' : ''}`}
          title={t('title.toggleDetail')}
          onClick={onToggleDetail}
        >
          <PanelRight size={15} />
        </button>
      </div>
    </header>
  );
};
