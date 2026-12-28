import React, { useEffect, useMemo, useState } from 'react';
import {
  ArrowUpDown,
  ChevronDown,
  ChevronRight,
  FilePlus2,
  FileText,
  Folder,
  FolderOpen,
  FolderPlus,
  RefreshCw,
  Search,
  X,
} from 'lucide-react';
import type { FileNode, SearchFileResult, SidebarTabId } from '@/types';
import { hostBridge } from '@/services/hostBridge';
import { useI18n } from '@/i18n';

interface SidebarProps {
  width: number;
  activeTab: SidebarTabId;
  workspaceRoot: string | null;
  fileTree: FileNode[];
  activeFilePath: string | null;
  recentFiles: string[];
  recentFolders: string[];
  sortBy: 'name' | 'modified';
  showHidden: boolean;
  onChangeTab: (tab: SidebarTabId) => void;
  onOpenFolder: () => void;
  onOpenFolderPath: (path: string) => void;
  onOpenFile: (path: string, line?: number) => void;
  onRefreshTree: () => void;
  onToggleSort: () => void;
  onCreateFile: (dir: string, name: string) => Promise<void>;
  onCreateFolder: (dir: string, name: string) => Promise<void>;
  onRenameNode: (oldPath: string, newName: string) => Promise<void>;
  onTreeContextMenu: (node: FileNode, pos: { x: number; y: number }) => void;
  renamingPath: string | null;
  onCancelRename: () => void;
}

function filterTree(nodes: FileNode[], q: string): FileNode[] {
  if (!q) return nodes;
  const lower = q.toLowerCase();
  const res: FileNode[] = [];
  for (const n of nodes) {
    if (n.isDir) {
      const kids = filterTree(n.children ?? [], q);
      if (kids.length > 0 || n.name.toLowerCase().includes(lower)) {
        res.push({ ...n, children: kids });
      }
    } else if (n.name.toLowerCase().includes(lower)) {
      res.push(n);
    }
  }
  return res;
}

export const Sidebar: React.FC<SidebarProps> = ({
  width,
  activeTab,
  workspaceRoot,
  fileTree,
  activeFilePath,
  recentFiles,
  recentFolders,
  sortBy,
  showHidden,
  onChangeTab,
  onOpenFolder,
  onOpenFolderPath,
  onOpenFile,
  onRefreshTree,
  onToggleSort,
  onCreateFile,
  onCreateFolder,
  onRenameNode,
  onTreeContextMenu,
  renamingPath,
  onCancelRename,
}) => {
  const { t } = useI18n();
  const [treeFilter, setTreeFilter] = useState('');
  const [expandedDirs, setExpandedDirs] = useState<Set<string>>(() => new Set());
  const [creatingMode, setCreatingMode] = useState<{
    kind: 'file' | 'folder';
    dir: string;
  } | null>(null);
  const [creatingName, setCreatingName] = useState('');
  const [renameDraft, setRenameDraft] = useState('');

  const [searchQuery, setSearchQuery] = useState('');
  const [caseSensitive, setCaseSensitive] = useState(false);
  const [useRegex, setUseRegex] = useState(false);
  const [wholeWord, setWholeWord] = useState(false);
  const [searchResults, setSearchResults] = useState<SearchFileResult[]>([]);
  const [searching, setSearching] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);

  useEffect(() => {
    if (renamingPath) {
      const base = renamingPath.replace(/\\/g, '/').split('/').pop() ?? '';
      setRenameDraft(base);
    }
  }, [renamingPath]);

  useEffect(() => {
    if (activeTab !== 'search' || !workspaceRoot || !searchQuery.trim()) {
      setSearchResults([]);
      setSearchError(null);
      return;
    }
    let cancelled = false;
    setSearching(true);
    const timer = window.setTimeout(() => {
      hostBridge
        .searchWorkspace(workspaceRoot, searchQuery, {
          caseSensitive,
          useRegex,
          wholeWord,
          showHidden,
        })
        .then((res) => {
          if (!cancelled) {
            setSearchResults(res);
            setSearchError(null);
          }
        })
        .catch((err) => {
          if (!cancelled) {
            setSearchError(String(err));
            setSearchResults([]);
          }
        })
        .finally(() => {
          if (!cancelled) setSearching(false);
        });
    }, 180);

    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [activeTab, workspaceRoot, searchQuery, caseSensitive, useRegex, wholeWord, showHidden]);

  const filteredTree = useMemo(
    () => filterTree(fileTree, treeFilter.trim()),
    [fileTree, treeFilter],
  );

  const toggleDir = (path: string) => {
    setExpandedDirs((prev) => {
      const next = new Set(prev);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });
  };

  const submitCreate = async () => {
    if (!creatingMode || !creatingName.trim()) {
      setCreatingMode(null);
      return;
    }
    const name = creatingName.trim();
    const { kind, dir } = creatingMode;
    setCreatingMode(null);
    setCreatingName('');
    if (kind === 'file') {
      await onCreateFile(dir, name);
    } else {
      await onCreateFolder(dir, name);
    }
  };

  const renderNodes = (nodes: FileNode[], depth: number): React.ReactNode =>
    nodes.map((node) => {
      const isExpanded = treeFilter.trim().length > 0 || expandedDirs.has(node.path);
      const isActive = !node.isDir && node.path === activeFilePath;
      const isRenaming = renamingPath === node.path;

      return (
        <React.Fragment key={node.path}>
          <div
            className={`wb-tree-row ${isActive ? 'wb-tree-row--active' : ''}`}
            style={{ paddingLeft: 8 + depth * 14 }}
            onClick={() => {
              if (node.isDir) toggleDir(node.path);
              else onOpenFile(node.path);
            }}
            onContextMenu={(e) => {
              e.preventDefault();
              onTreeContextMenu(node, { x: e.clientX, y: e.clientY });
            }}
            title={node.path}
          >
            {node.isDir ? (
              <>
                {isExpanded ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
                {isExpanded ? <FolderOpen size={14} /> : <Folder size={14} />}
              </>
            ) : (
              <>
                <span style={{ width: 13, flexShrink: 0 }} />
                <FileText
                  size={14}
                  style={{ opacity: node.isMarkdown ? 0.9 : 0.45, flexShrink: 0 }}
                />
              </>
            )}

            {isRenaming ? (
              <input
                className="wb-tree-rename-input"
                autoFocus
                value={renameDraft}
                onClick={(e) => e.stopPropagation()}
                onChange={(e) => setRenameDraft(e.target.value)}
                onBlur={() => {
                  if (renameDraft.trim()) {
                    void onRenameNode(node.path, renameDraft.trim());
                  } else {
                    onCancelRename();
                  }
                }}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') {
                    e.preventDefault();
                    if (renameDraft.trim()) {
                      void onRenameNode(node.path, renameDraft.trim());
                    }
                  } else if (e.key === 'Escape') {
                    onCancelRename();
                  }
                }}
              />
            ) : (
              <span className="wb-tree-name">{node.name}</span>
            )}
          </div>
          {node.isDir && isExpanded && node.children && node.children.length > 0 && (
            <div>{renderNodes(node.children, depth + 1)}</div>
          )}
        </React.Fragment>
      );
    });

  const folderLabel = workspaceRoot
    ? workspaceRoot.replace(/\\/g, '/').split('/').filter(Boolean).pop() ?? workspaceRoot
    : null;

  const totalHits = searchResults.reduce((acc, f) => acc + f.matches.length, 0);

  return (
    <aside className="wb-sidebar" style={{ width }}>
      <div className="wb-panel-header">
        <div className="wb-segmented">
          <button
            type="button"
            className={`wb-segmented-btn ${activeTab === 'files' ? 'wb-segmented-btn--active' : ''}`}
            onClick={() => onChangeTab('files')}
          >
            <Folder size={12} />
            {t('sidebar.files')}
          </button>
          <button
            type="button"
            className={`wb-segmented-btn ${activeTab === 'search' ? 'wb-segmented-btn--active' : ''}`}
            onClick={() => onChangeTab('search')}
          >
            <Search size={12} />
            {t('sidebar.search')}
          </button>
        </div>

        {activeTab === 'files' && workspaceRoot && (
          <div style={{ display: 'flex', gap: 1 }}>
            <button
              type="button"
              className="wb-icon-btn"
              title={t('sidebar.newFile')}
              onClick={() => {
                setCreatingMode({ kind: 'file', dir: workspaceRoot });
                setCreatingName('');
              }}
            >
              <FilePlus2 size={14} />
            </button>
            <button
              type="button"
              className="wb-icon-btn"
              title={t('sidebar.newFolder')}
              onClick={() => {
                setCreatingMode({ kind: 'folder', dir: workspaceRoot });
                setCreatingName('');
              }}
            >
              <FolderPlus size={14} />
            </button>
            <button
              type="button"
              className="wb-icon-btn"
              title={sortBy === 'name' ? t('sidebar.sortByModified') : t('sidebar.sortByName')}
              onClick={onToggleSort}
            >
              <ArrowUpDown size={13} />
            </button>
            <button
              type="button"
              className="wb-icon-btn"
              title={t('sidebar.refresh')}
              onClick={onRefreshTree}
            >
              <RefreshCw size={13} />
            </button>
          </div>
        )}
      </div>

      {activeTab === 'files' ? (
        workspaceRoot ? (
          <>
            <div className="wb-folder-banner">
              <span className="wb-folder-name" title={workspaceRoot}>
                {folderLabel}
              </span>
              <button
                type="button"
                className="wb-icon-btn"
                title={t('sidebar.switchFolder')}
                onClick={onOpenFolder}
                style={{ width: 22, height: 22 }}
              >
                <FolderOpen size={13} />
              </button>
            </div>

            <div className="wb-search-box">
              <Search size={13} style={{ color: 'var(--muted-color)' }} />
              <input
                value={treeFilter}
                onChange={(e) => setTreeFilter(e.target.value)}
                placeholder={t('sidebar.filterFiles')}
              />
              {treeFilter && (
                <button
                  type="button"
                  className="wb-icon-btn"
                  style={{ width: 18, height: 18 }}
                  onClick={() => setTreeFilter('')}
                >
                  <X size={12} />
                </button>
              )}
            </div>

            {creatingMode && (
              <div style={{ padding: '2px 8px 6px' }}>
                <input
                  className="wb-tree-rename-input"
                  style={{ width: '100%', padding: '4px 8px' }}
                  autoFocus
                  value={creatingName}
                  onChange={(e) => setCreatingName(e.target.value)}
                  placeholder={creatingMode.kind === 'file' ? 'note-name.md' : 'new-folder'}
                  onBlur={() => void submitCreate()}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                      e.preventDefault();
                      void submitCreate();
                    } else if (e.key === 'Escape') {
                      setCreatingMode(null);
                    }
                  }}
                />
              </div>
            )}

            <div className="wb-panel-scroll">
              {filteredTree.length > 0 ? (
                renderNodes(filteredTree, 0)
              ) : (
                <div className="wb-empty-state">{t('sidebar.noMatchingFiles')}</div>
              )}
            </div>
          </>
        ) : (
          <div className="wb-panel-scroll">
            <div className="wb-empty-state">
              <FolderOpen size={28} style={{ opacity: 0.45 }} />
              <div>{t('sidebar.emptyFolderHint')}</div>
              <button type="button" className="wb-primary-btn" onClick={onOpenFolder}>
                <FolderOpen size={14} />
                {t('sidebar.openFolder')}
              </button>
            </div>

            {recentFolders.length > 0 && (
              <div style={{ padding: '6px 8px' }}>
                <div className="wb-folder-banner" style={{ paddingLeft: 2 }}>
                  {t('sidebar.recentFolders')}
                </div>
                {recentFolders.slice(0, 6).map((dir) => (
                  <div
                    key={dir}
                    className="wb-tree-row"
                    style={{ paddingLeft: 6 }}
                    onClick={() => onOpenFolderPath(dir)}
                    title={dir}
                  >
                    <Folder size={13} />
                    <span className="wb-tree-name">
                      {dir.replace(/\\/g, '/').split('/').filter(Boolean).pop() ?? dir}
                    </span>
                  </div>
                ))}
              </div>
            )}

            {recentFiles.length > 0 && (
              <div style={{ padding: '6px 8px' }}>
                <div className="wb-folder-banner" style={{ paddingLeft: 2 }}>
                  {t('sidebar.recentFiles')}
                </div>
                {recentFiles.slice(0, 8).map((fp) => (
                  <div
                    key={fp}
                    className="wb-tree-row"
                    style={{ paddingLeft: 6 }}
                    onClick={() => onOpenFile(fp)}
                    title={fp}
                  >
                    <FileText size={13} />
                    <span className="wb-tree-name">
                      {fp.replace(/\\/g, '/').split('/').pop() ?? fp}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </div>
        )
      ) : (
        <>
          <div className="wb-search-box">
            <Search size={13} style={{ color: 'var(--muted-color)' }} />
            <input
              autoFocus
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder={
                workspaceRoot ? t('sidebar.searchPlaceholder') : t('sidebar.searchDisabled')
              }
              disabled={!workspaceRoot}
            />
            {searchQuery && (
              <button
                type="button"
                className="wb-icon-btn"
                style={{ width: 18, height: 18 }}
                onClick={() => setSearchQuery('')}
              >
                <X size={12} />
              </button>
            )}
          </div>

          <div className="wb-search-toggles">
            <button
              type="button"
              className={`wb-pill-toggle ${caseSensitive ? 'wb-pill-toggle--active' : ''}`}
              title={t('sidebar.matchCase')}
              onClick={() => setCaseSensitive((v) => !v)}
            >
              Aa
            </button>
            <button
              type="button"
              className={`wb-pill-toggle ${wholeWord ? 'wb-pill-toggle--active' : ''}`}
              title={t('sidebar.wholeWord')}
              onClick={() => setWholeWord((v) => !v)}
            >
              \b
            </button>
            <button
              type="button"
              className={`wb-pill-toggle ${useRegex ? 'wb-pill-toggle--active' : ''}`}
              title={t('sidebar.regex')}
              onClick={() => setUseRegex((v) => !v)}
            >
              .*
            </button>
            {searchQuery.trim() && !searching && (
              <span
                style={{
                  marginLeft: 'auto',
                  fontSize: 11,
                  color: 'var(--muted-color)',
                  alignSelf: 'center',
                }}
              >
                {totalHits} {totalHits === 1 ? t('sidebar.hit') : t('sidebar.hits')}
              </span>
            )}
          </div>

          <div className="wb-panel-scroll">
            {!workspaceRoot ? (
              <div className="wb-empty-state">
                {t('sidebar.openFolderToSearch')}
                <button type="button" className="wb-secondary-btn" onClick={onOpenFolder}>
                  {t('sidebar.openFolder')}
                </button>
              </div>
            ) : searchError ? (
              <div className="wb-empty-state" style={{ color: '#dc2626' }}>
                {searchError}
              </div>
            ) : searching ? (
              <div className="wb-empty-state">{t('sidebar.searching')}</div>
            ) : searchQuery.trim() && searchResults.length === 0 ? (
              <div className="wb-empty-state">{t('sidebar.noMatches')}</div>
            ) : (
              searchResults.map((file) => (
                <div key={file.path} className="wb-search-group">
                  <div className="wb-search-file-header" title={file.relativePath}>
                    <span
                      style={{
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                        whiteSpace: 'nowrap',
                      }}
                    >
                      {file.fileName}
                    </span>
                    <span className="wb-search-count">{file.matches.length}</span>
                  </div>
                  {file.matches.map((hit, idx) => {
                    const before = hit.lineText.slice(0, hit.column);
                    const matched = hit.lineText.slice(hit.column, hit.column + hit.length);
                    const after = hit.lineText.slice(hit.column + hit.length);
                    return (
                      <div
                        key={`${file.path}-${hit.line}-${idx}`}
                        className="wb-search-hit"
                        onClick={() => onOpenFile(file.path, hit.line)}
                      >
                        <span className="wb-search-hit-line">{hit.line}</span>
                        <span className="wb-search-hit-text">
                          {before}
                          <mark className="wb-search-mark">{matched}</mark>
                          {after}
                        </span>
                      </div>
                    );
                  })}
                </div>
              ))
            )}
          </div>
        </>
      )}
    </aside>
  );
};
