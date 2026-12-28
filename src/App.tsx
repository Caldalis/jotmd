import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  DEFAULT_SETTINGS,
  type AppSettings,
  type DetailTabId,
  type DocumentStats,
  type DocumentTab,
  type FileNode,
  type LanguageSetting,
  type PaletteCommand,
  type QuickOpenFile,
  type SidebarTabId,
  type SnapshotEntry,
  type ThemeId,
} from '@/types';
import { BUILTIN_THEMES, applyThemeToDocument } from '@/themes/themes';
import { hostBridge } from '@/services/hostBridge';
import { MARKDOWN_REFERENCE_DOC, WELCOME_DOC_CONTENT } from '@/services/welcomeDocs';
import { renderMarkdownToHtml } from '@/services/markdownExport';
import { extractDocumentLinks } from '@/editor/markdownParser';
import { MarkdownEditor, type MarkdownEditorHandle } from '@/editor/MarkdownEditor';
import { I18nProvider, resolveLanguage, translate, type I18nKey } from '@/i18n';
import { TitleBar } from '@/components/TitleBar';
import { Sidebar } from '@/components/Sidebar';
import { DetailPanel } from '@/components/DetailPanel';
import { StatusBar } from '@/components/StatusBar';
import { FormattingToolbar } from '@/components/FormattingToolbar';
import { FindReplaceBar } from '@/components/FindReplaceBar';
import { SlashMenu } from '@/components/SlashMenu';
import { ContextMenu, type ContextMenuItem } from '@/components/ContextMenu';
import { CommandPalette } from '@/components/CommandPalette';
import { SettingsModal, type SettingsSection } from '@/components/SettingsModal';
import { ExportModal } from '@/components/ExportModal';

let tabCounter = 1;
function makeTab(partial: Partial<DocumentTab> = {}): DocumentTab {
  const id = `tab-${tabCounter++}`;
  const content = partial.content ?? '';
  return {
    id,
    title: partial.title ?? 'Untitled.md',
    path: partial.path ?? null,
    content,
    savedContent: partial.savedContent ?? content,
    dirty: partial.dirty ?? false,
    lineEnding: partial.lineEnding ?? 'lf',
    sourceMode: partial.sourceMode ?? false,
    readOnly: partial.readOnly ?? false,
    cursorLine: 1,
    cursorCol: 1,
    selectionWords: 0,
    selectionChars: 0,
    marks: [],
    lastModified: Date.now(),
  };
}

const EMPTY_STATS: DocumentStats = {
  words: 0,
  charsWithSpaces: 0,
  charsWithoutSpaces: 0,
  cjkChars: 0,
  latinWords: 0,
  lines: 1,
  paragraphs: 0,
  readingTimeMinutes: 0,
};

export const App: React.FC = () => {
  const [platform, setPlatform] = useState<'mac' | 'win' | 'linux'>('mac');
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [systemDark, setSystemDark] = useState<boolean>(
    () =>
      typeof window !== 'undefined' &&
      window.matchMedia?.('(prefers-color-scheme: dark)').matches,
  );

  // Resolve UI language (auto -> zh-CN on Chinese locale, en otherwise)
  const resolvedLang = useMemo(
    () => resolveLanguage(settings.general.language),
    [settings.general.language],
  );
  const t = useCallback(
    (key: I18nKey, params?: Record<string, string | number>) =>
      translate(resolvedLang, key, params),
    [resolvedLang],
  );

  // Sync native OS menu bar language whenever resolved language changes
  useEffect(() => {
    document.documentElement.lang = resolvedLang;
    void hostBridge.setMenuLanguage(resolvedLang);
  }, [resolvedLang]);

  // Documents & Tabs
  const [tabs, setTabs] = useState<DocumentTab[]>(() => [
    makeTab({
      title: 'Welcome to JotMD.md',
      content: WELCOME_DOC_CONTENT,
      savedContent: WELCOME_DOC_CONTENT,
    }),
  ]);
  const [activeTabId, setActiveTabId] = useState<string>(() => tabs[0].id);
  const [splitView, setSplitView] = useState(false);
  const [secondaryTabId, setSecondaryTabId] = useState<string | null>(null);

  // Writing Modes
  const [focusMode, setFocusMode] = useState(false);
  const [typewriterMode, setTypewriterMode] = useState(false);
  const [zenMode, setZenMode] = useState(false);

  // Workspace & Sidebar
  const [sidebarTab, setSidebarTab] = useState<SidebarTabId>('files');
  const [workspaceRoot, setWorkspaceRoot] = useState<string | null>(null);
  const [fileTree, setFileTree] = useState<FileNode[]>([]);
  const [quickOpenFiles, setQuickOpenFiles] = useState<QuickOpenFile[]>([]);
  const [renamingPath, setRenamingPath] = useState<string | null>(null);

  // Detail Panel Data
  const [stats, setStats] = useState<DocumentStats>(EMPTY_STATS);
  const [snapshots, setSnapshots] = useState<SnapshotEntry[]>([]);

  // Overlays & Menus
  const [findState, setFindState] = useState<{ open: boolean; replace: boolean }>({
    open: false,
    replace: false,
  });
  const [paletteMode, setPaletteMode] = useState<'commands' | 'quickOpen' | null>(null);
  const [settingsModal, setSettingsModal] = useState<{
    open: boolean;
    section?: SettingsSection;
  }>({ open: false });
  const [exportOpen, setExportOpen] = useState(false);
  const [slashState, setSlashState] = useState<{
    x: number;
    y: number;
    from: number;
    query: string;
  } | null>(null);
  const [contextMenu, setContextMenu] = useState<{
    x: number;
    y: number;
    items: ContextMenuItem[];
  } | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const primaryEditorRef = useRef<MarkdownEditorHandle | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const autoSaveTimerRef = useRef<number | null>(null);

  const activeTab = useMemo(
    () => tabs.find((x) => x.id === activeTabId) ?? tabs[0],
    [tabs, activeTabId],
  );

  const secondaryTab = useMemo(() => {
    if (!splitView) return null;
    return tabs.find((x) => x.id === secondaryTabId) ?? activeTab;
  }, [splitView, tabs, secondaryTabId, activeTab]);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    toastTimerRef.current = window.setTimeout(() => setToast(null), 2400);
  }, []);

  const persistSettings = useCallback((next: AppSettings) => {
    setSettings(next);
    void hostBridge.saveSettings(next);
  }, []);

  // Theme application
  const { theme: activeThemeObj, isDark } = useMemo(
    () => applyThemeToDocument(settings.appearance, systemDark),
    [settings.appearance, systemDark],
  );

  // Watch OS light/dark changes
  useEffect(() => {
    const mq = window.matchMedia?.('(prefers-color-scheme: dark)');
    if (!mq) return;
    const onChange = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    mq.addEventListener('change', onChange);
    return () => mq.removeEventListener('change', onChange);
  }, []);

  // Load workspace tree helper
  const refreshTree = useCallback(
    async (root: string, s: AppSettings = settings) => {
      try {
        const tree = await hostBridge.readDirTree(
          root,
          s.files.showHiddenFiles,
          s.files.treeSortBy,
          s.files.treeSortDirection,
        );
        setFileTree(tree);
        const flat = await hostBridge.listWorkspaceFiles(root, s.files.showHiddenFiles);
        setQuickOpenFiles(flat);
      } catch (err) {
        console.warn('readDirTree failed:', err);
      }
    },
    [settings],
  );

  // Initial bootstrap: platform + TOML settings + last folder
  useEffect(() => {
    hostBridge.getPlatform().then(setPlatform).catch(() => {});
    hostBridge.loadSettings().then((loaded) => {
      setSettings(loaded);
      if (loaded.files.lastFolder && hostBridge.isDesktop()) {
        setWorkspaceRoot(loaded.files.lastFolder);
        void refreshTree(loaded.files.lastFolder, loaded);
        void hostBridge.watchWorkspace(loaded.files.lastFolder);
      }
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Subscribe to Rust filesystem watcher events
  useEffect(() => {
    if (!workspaceRoot) return;
    let unlisten: (() => void) | null = null;
    hostBridge
      .onFsChanged(() => {
        void refreshTree(workspaceRoot);
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => {
      unlisten?.();
    };
  }, [workspaceRoot, refreshTree]);

  // Update window title
  useEffect(() => {
    const dirtyPrefix = activeTab.dirty ? '● ' : '';
    void hostBridge.setWindowTitle(`${dirtyPrefix}${activeTab.title} — JotMD`);
  }, [activeTab.title, activeTab.dirty]);

  // Outline & Links + Rust stats
  const outline = useMemo(
    () => hostBridge.extractOutlineSync(activeTab.content),
    [activeTab.content],
  );
  const docLinks = useMemo(
    () => extractDocumentLinks(activeTab.content),
    [activeTab.content],
  );

  useEffect(() => {
    let cancelled = false;
    const timer = window.setTimeout(() => {
      hostBridge.computeStats(activeTab.content).then((s) => {
        if (!cancelled) setStats(s);
      });
    }, 120);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [activeTab.content]);

  // Load snapshots for active doc
  const activeDocKey = activeTab.path ?? `untitled:${activeTab.id}`;
  const refreshSnapshots = useCallback(async () => {
    const list = await hostBridge.listSnapshots(activeDocKey);
    setSnapshots(list);
  }, [activeDocKey]);

  useEffect(() => {
    void refreshSnapshots();
  }, [refreshSnapshots]);

  const updateTab = useCallback(
    (tabId: string, updater: (tab: DocumentTab) => DocumentTab) => {
      setTabs((prev) => prev.map((x) => (x.id === tabId ? updater(x) : x)));
    },
    [],
  );

  const handleOpenFolderPath = useCallback(
    async (dir: string) => {
      setWorkspaceRoot(dir);
      const nextRecent = [dir, ...settings.files.recentFolders.filter((d) => d !== dir)].slice(0, 10);
      const nextSettings: AppSettings = {
        ...settings,
        files: { ...settings.files, lastFolder: dir, recentFolders: nextRecent },
        view: { ...settings.view, sidebarOpen: true },
      };
      persistSettings(nextSettings);
      await refreshTree(dir, nextSettings);
      await hostBridge.watchWorkspace(dir);
      showToast(t('toast.openedFolder', { name: dir.split(/[\\/]/).pop() ?? dir }));
    },
    [settings, persistSettings, refreshTree, showToast, t],
  );

  const handleOpenFolder = useCallback(async () => {
    const dir = await hostBridge.openFolderDialog();
    if (dir) await handleOpenFolderPath(dir);
  }, [handleOpenFolderPath]);

  const handleOpenFilePath = useCallback(
    async (path: string, jumpLine?: number, replaceUntouchedWelcome = false) => {
      const existing = tabs.find((x) => x.path === path);
      if (existing) {
        setActiveTabId(existing.id);
        if (jumpLine) {
          setTimeout(() => primaryEditorRef.current?.scrollToLine(jumpLine), 40);
        }
        return;
      }
      try {
        const res = await hostBridge.readTextFile(path);
        const tab = makeTab({
          title: res.name,
          path: res.path,
          content: res.content,
          savedContent: res.content,
          dirty: false,
          lineEnding: res.lineEnding,
        });
        setTabs((prev) => {
          if (
            replaceUntouchedWelcome &&
            prev.length === 1 &&
            prev[0].path === null &&
            !prev[0].dirty &&
            prev[0].title === 'Welcome to JotMD.md'
          ) {
            return [tab];
          }
          return [...prev, tab];
        });
        setActiveTabId(tab.id);
        const nextRecent = [path, ...settings.files.recentFiles.filter((f) => f !== path)].slice(0, 15);
        persistSettings({
          ...settings,
          files: { ...settings.files, recentFiles: nextRecent },
        });
        if (jumpLine) {
          setTimeout(() => primaryEditorRef.current?.scrollToLine(jumpLine), 60);
        }
      } catch (err) {
        showToast(String(err));
      }
    },
    [tabs, settings, persistSettings, showToast],
  );

  // Open files/folders passed via macOS Finder double-click, Open With, or CLI args
  const openExternalPaths = useCallback(
    async (paths: string[]) => {
      for (const p of paths) {
        if (!p) continue;
        const isDir = await hostBridge.isDirectory(p);
        if (isDir) {
          await handleOpenFolderPath(p);
        } else {
          await handleOpenFilePath(p, undefined, true);
        }
      }
    },
    [handleOpenFolderPath, handleOpenFilePath],
  );

  useEffect(() => {
    if (!hostBridge.isDesktop()) return;
    let unlisten: (() => void) | null = null;
    hostBridge.takePendingOpenFiles().then((pending) => {
      if (pending.length > 0) void openExternalPaths(pending);
    });
    hostBridge.onOpenFiles((paths) => {
      if (paths.length > 0) {
        // Also drain pending buffer so we don't duplicate
        void hostBridge.takePendingOpenFiles();
        void openExternalPaths(paths);
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, [openExternalPaths]);

  const handleOpenFileDialog = useCallback(async () => {
    if (hostBridge.isDesktop()) {
      const path = await hostBridge.openFileDialog();
      if (path) await handleOpenFilePath(path);
      return;
    }
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.md,.markdown,.txt';
    input.onchange = () => {
      const file = input.files?.[0];
      if (!file) return;
      file.text().then((text) => {
        const tab = makeTab({ title: file.name, content: text, savedContent: text });
        setTabs((prev) => [...prev, tab]);
        setActiveTabId(tab.id);
      });
    };
    input.click();
  }, [handleOpenFilePath]);

  const saveTab = useCallback(
    async (tab: DocumentTab, forceSaveAs = false) => {
      let targetPath = forceSaveAs ? null : tab.path;
      if (!targetPath) {
        if (hostBridge.isDesktop()) {
          targetPath = await hostBridge.saveFileDialog(tab.title || 'Untitled.md', ['md']);
          if (!targetPath) return;
        } else {
          const blob = new Blob([tab.content], { type: 'text/markdown;charset=utf-8' });
          const url = URL.createObjectURL(blob);
          const a = document.createElement('a');
          a.href = url;
          a.download = tab.title.endsWith('.md') ? tab.title : `${tab.title}.md`;
          a.click();
          URL.revokeObjectURL(url);
          updateTab(tab.id, (x) => ({ ...x, savedContent: x.content, dirty: false }));
          showToast(t('toast.saved', { name: tab.title }));
          return;
        }
      }

      try {
        await hostBridge.writeTextFile(
          targetPath,
          tab.content,
          tab.lineEnding,
          settings.editor.insertFinalNewline,
        );
        const name = targetPath.replace(/\\/g, '/').split('/').pop() ?? tab.title;
        updateTab(tab.id, (x) => ({
          ...x,
          path: targetPath,
          title: name,
          savedContent: x.content,
          dirty: false,
          lastModified: Date.now(),
        }));
        await hostBridge.saveSnapshot(targetPath, tab.content);
        if (tab.id === activeTabId) void refreshSnapshots();
        if (workspaceRoot) void refreshTree(workspaceRoot);
        if (!settings.files.autoSave || forceSaveAs) {
          showToast(t('toast.saved', { name }));
        }
      } catch (err) {
        showToast(String(err));
      }
    },
    [
      settings.editor.insertFinalNewline,
      settings.files.autoSave,
      updateTab,
      activeTabId,
      refreshSnapshots,
      workspaceRoot,
      refreshTree,
      showToast,
      t,
    ],
  );

  // Auto-save debounced
  useEffect(() => {
    if (!settings.files.autoSave || !activeTab.dirty || !activeTab.path) return;
    if (autoSaveTimerRef.current) window.clearTimeout(autoSaveTimerRef.current);
    autoSaveTimerRef.current = window.setTimeout(() => {
      void saveTab(activeTab, false);
    }, 900);
    return () => {
      if (autoSaveTimerRef.current) window.clearTimeout(autoSaveTimerRef.current);
    };
  }, [activeTab, settings.files.autoSave, saveTab]);

  const handleNewTab = useCallback((initial?: Partial<DocumentTab>) => {
    const tab = makeTab({ title: 'Untitled.md', content: '', ...initial });
    setTabs((prev) => [...prev, tab]);
    setActiveTabId(tab.id);
    setTimeout(() => primaryEditorRef.current?.focus(), 30);
  }, []);

  const handleCloseTab = useCallback(
    (id: string) => {
      setTabs((prev) => {
        if (prev.length <= 1) {
          const fresh = makeTab({ title: 'Untitled.md', content: '' });
          setActiveTabId(fresh.id);
          return [fresh];
        }
        const idx = prev.findIndex((x) => x.id === id);
        const next = prev.filter((x) => x.id !== id);
        if (id === activeTabId) {
          const fallback = next[Math.min(idx, next.length - 1)];
          setActiveTabId(fallback.id);
        }
        if (id === secondaryTabId) {
          setSecondaryTabId(null);
        }
        return next;
      });
    },
    [activeTabId, secondaryTabId],
  );

  const switchLanguage = useCallback(
    (language: LanguageSetting) => {
      persistSettings({
        ...settings,
        general: { ...settings.general, language },
      });
      const label = language === 'zh-CN' ? '简体中文' : language === 'en' ? 'English' : 'Auto';
      showToast(translate(resolveLanguage(language), 'toast.language', { lang: label }));
    },
    [settings, persistSettings, showToast],
  );

  // Unified Command Router
  const executeCommand = useCallback(
    (commandId: string) => {
      if (primaryEditorRef.current?.execEditorCommand(commandId)) {
        return;
      }

      if (commandId.startsWith('theme.mode.')) {
        const mode = commandId.replace('theme.mode.', '') as 'auto' | 'light' | 'dark';
        persistSettings({
          ...settings,
          appearance: { ...settings.appearance, mode },
        });
        showToast(t('toast.appearance', { mode }));
        return;
      }
      if (commandId.startsWith('theme.')) {
        const themeId = commandId.replace('theme.', '') as ThemeId;
        persistSettings({
          ...settings,
          appearance: { ...settings.appearance, theme: themeId },
        });
        const themeObj = BUILTIN_THEMES.find((x) => x.id === themeId);
        showToast(t('toast.theme', { name: themeObj?.name ?? themeId }));
        return;
      }

      switch (commandId) {
        case 'file.new':
        case 'file.newTab':
          handleNewTab();
          break;
        case 'file.open':
          void handleOpenFileDialog();
          break;
        case 'file.openFolder':
          void handleOpenFolder();
          break;
        case 'file.openQuickly':
          setPaletteMode('quickOpen');
          break;
        case 'file.save':
          void saveTab(activeTab, false);
          break;
        case 'file.saveAs':
          void saveTab(activeTab, true);
          break;
        case 'file.closeTab':
          handleCloseTab(activeTab.id);
          break;
        case 'file.preferences':
          setSettingsModal({ open: true, section: 'general' });
          break;
        case 'file.exportHtml':
        case 'file.exportPlainHtml':
          setExportOpen(true);
          break;
        case 'file.print':
          window.print();
          break;
        case 'edit.copyAsMarkdown': {
          const md = primaryEditorRef.current?.getSelectedMarkdown() ?? activeTab.content;
          void navigator.clipboard?.writeText(md);
          showToast(t('toast.copiedMd'));
          break;
        }
        case 'edit.copyAsHtml': {
          const md = primaryEditorRef.current?.getSelectedMarkdown() ?? activeTab.content;
          void navigator.clipboard?.writeText(renderMarkdownToHtml(md));
          showToast(t('toast.copiedHtml'));
          break;
        }
        case 'edit.find':
          setFindState({ open: true, replace: false });
          break;
        case 'edit.replace':
          setFindState({ open: true, replace: true });
          break;
        case 'view.search':
          persistSettings({ ...settings, view: { ...settings.view, sidebarOpen: true } });
          setSidebarTab('search');
          break;
        case 'view.toggleSidebar':
          persistSettings({
            ...settings,
            view: { ...settings.view, sidebarOpen: !settings.view.sidebarOpen },
          });
          break;
        case 'view.toggleDetail':
          persistSettings({
            ...settings,
            view: { ...settings.view, detailOpen: !settings.view.detailOpen },
          });
          break;
        case 'view.toggleToolbar':
          persistSettings({
            ...settings,
            appearance: {
              ...settings.appearance,
              showToolbar: !settings.appearance.showToolbar,
            },
          });
          break;
        case 'view.toggleStatusBar':
          persistSettings({
            ...settings,
            appearance: {
              ...settings.appearance,
              statusBar: !settings.appearance.statusBar,
            },
          });
          break;
        case 'view.sourceMode':
          updateTab(activeTab.id, (x) => ({ ...x, sourceMode: !x.sourceMode }));
          break;
        case 'view.focusMode':
          setFocusMode((v) => !v);
          break;
        case 'view.typewriterMode':
          setTypewriterMode((v) => !v);
          break;
        case 'view.zenMode':
          setZenMode((v) => !v);
          break;
        case 'view.splitRight':
          setSplitView((v) => {
            if (!v) {
              const other = tabs.find((x) => x.id !== activeTab.id);
              setSecondaryTabId(other?.id ?? activeTab.id);
            }
            return !v;
          });
          break;
        case 'view.commandPalette':
          setPaletteMode('commands');
          break;
        case 'view.zoomIn':
          persistSettings({
            ...settings,
            appearance: {
              ...settings.appearance,
              fontSize: Math.min(28, settings.appearance.fontSize + 1),
            },
          });
          break;
        case 'view.zoomOut':
          persistSettings({
            ...settings,
            appearance: {
              ...settings.appearance,
              fontSize: Math.max(12, settings.appearance.fontSize - 1),
            },
          });
          break;
        case 'view.actualSize':
          persistSettings({
            ...settings,
            appearance: { ...settings.appearance, fontSize: 16 },
          });
          break;
        case 'help.welcome':
          handleNewTab({
            title: 'Welcome to JotMD.md',
            content: WELCOME_DOC_CONTENT,
            savedContent: WELCOME_DOC_CONTENT,
          });
          break;
        case 'help.markdownRef':
          handleNewTab({
            title: 'Markdown Reference.md',
            content: MARKDOWN_REFERENCE_DOC,
            savedContent: MARKDOWN_REFERENCE_DOC,
          });
          break;
        default:
          break;
      }
    },
    [
      activeTab,
      tabs,
      settings,
      persistSettings,
      handleNewTab,
      handleOpenFileDialog,
      handleOpenFolder,
      saveTab,
      handleCloseTab,
      updateTab,
      showToast,
      t,
    ],
  );

  // Listen to native Tauri menu events
  useEffect(() => {
    let unlisten: (() => void) | null = null;
    hostBridge.onMenuCommand((id) => executeCommand(id)).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, [executeCommand]);

  // Global keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const mod = platform === 'mac' ? e.metaKey : e.ctrlKey;
      const key = e.key.toLowerCase();

      if (e.key === 'F8') { e.preventDefault(); executeCommand('view.focusMode'); return; }
      if (e.key === 'F9') { e.preventDefault(); executeCommand('view.typewriterMode'); return; }
      if (e.key === 'Escape' && zenMode) { setZenMode(false); return; }

      if (e.altKey && !mod && e.key === 'ArrowUp') { e.preventDefault(); executeCommand('edit.moveUp'); return; }
      if (e.altKey && !mod && e.key === 'ArrowDown') { e.preventDefault(); executeCommand('edit.moveDown'); return; }
      if (e.altKey && e.shiftKey && key === '5') { e.preventDefault(); executeCommand('format.strike'); return; }

      if (!mod) return;

      if (e.shiftKey && !e.altKey) {
        if (key === 'p') { e.preventDefault(); executeCommand('view.commandPalette'); return; }
        if (key === 'o') { e.preventDefault(); executeCommand('file.openQuickly'); return; }
        if (key === 'f') { e.preventDefault(); executeCommand('view.search'); return; }
        if (key === 'l') { e.preventDefault(); executeCommand('view.toggleSidebar'); return; }
        if (key === '1') { e.preventDefault(); executeCommand('view.toggleDetail'); return; }
        if (key === 's') { e.preventDefault(); executeCommand('file.saveAs'); return; }
        if (key === 'c') { e.preventDefault(); executeCommand('edit.copyAsMarkdown'); return; }
        if (key === 'i') { e.preventDefault(); executeCommand('format.image'); return; }
        if (key === '`') { e.preventDefault(); executeCommand('format.code'); return; }
        if (e.key === 'Enter') { e.preventDefault(); executeCommand('view.zenMode'); return; }
        if (key === '=' || key === '+') { e.preventDefault(); executeCommand('view.zoomIn'); return; }
        if (key === '-' || key === '_') { e.preventDefault(); executeCommand('view.zoomOut'); return; }
        if (key === '0') { e.preventDefault(); executeCommand('view.actualSize'); return; }
      }

      if (e.altKey && !e.shiftKey) {
        if (key === 't') { e.preventDefault(); executeCommand('paragraph.table'); return; }
        if (key === 'c') { e.preventDefault(); executeCommand('paragraph.codeFence'); return; }
        if (key === 'b') { e.preventDefault(); executeCommand('paragraph.mathBlock'); return; }
        if (key === 'q') { e.preventDefault(); executeCommand('paragraph.quote'); return; }
        if (key === 'u') { e.preventDefault(); executeCommand('paragraph.unorderedList'); return; }
        if (key === 'o') { e.preventDefault(); executeCommand('paragraph.orderedList'); return; }
        if (key === 'x') { e.preventDefault(); executeCommand('paragraph.taskList'); return; }
        if (key === 'f') { e.preventDefault(); executeCommand('edit.replace'); return; }
        if (key === '\\') { e.preventDefault(); executeCommand('view.splitRight'); return; }
      }

      if (!e.shiftKey && !e.altKey) {
        if (key === '/') { e.preventDefault(); executeCommand('view.sourceMode'); return; }
        if (key === ',') { e.preventDefault(); executeCommand('file.preferences'); return; }
        if (key === 's') { e.preventDefault(); executeCommand('file.save'); return; }
        if (key === 'n') { e.preventDefault(); executeCommand('file.new'); return; }
        if (key === 't') { e.preventDefault(); executeCommand('file.newTab'); return; }
        if (key === 'w') { e.preventDefault(); executeCommand('file.closeTab'); return; }
        if (key === 'o') { e.preventDefault(); executeCommand('file.open'); return; }
        if (key === 'f') { e.preventDefault(); executeCommand('edit.find'); return; }
        if (key === 'p') { e.preventDefault(); executeCommand('file.print'); return; }
        if (key === 'b') { e.preventDefault(); executeCommand('format.strong'); return; }
        if (key === 'i') { e.preventDefault(); executeCommand('format.emphasis'); return; }
        if (key === 'u') { e.preventDefault(); executeCommand('format.underline'); return; }
        if (key === 'k') { e.preventDefault(); executeCommand('format.hyperlink'); return; }
        if (key === '\\') { e.preventDefault(); executeCommand('format.clear'); return; }
        if (/^[0-6]$/.test(key)) {
          e.preventDefault();
          executeCommand(key === '0' ? 'paragraph.paragraph' : `paragraph.heading${key}`);
        }
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [platform, zenMode, executeCommand]);

  // Drag-resize handlers
  const startResize = (side: 'sidebar' | 'detail') => (e: React.MouseEvent) => {
    e.preventDefault();
    const startX = e.clientX;
    const startW =
      side === 'sidebar' ? settings.view.sidebarWidth : settings.view.detailWidth;

    const onMove = (ev: MouseEvent) => {
      const dx = ev.clientX - startX;
      const raw = side === 'sidebar' ? startW + dx : startW - dx;
      const clamped = Math.max(190, Math.min(460, raw));
      setSettings((prev) => ({
        ...prev,
        view:
          side === 'sidebar'
            ? { ...prev.view, sidebarWidth: clamped }
            : { ...prev.view, detailWidth: clamped },
      }));
    };

    const onUp = () => {
      window.removeEventListener('mousemove', onMove);
      window.removeEventListener('mouseup', onUp);
      setSettings((latest) => {
        void hostBridge.saveSettings(latest);
        return latest;
      });
    };

    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
  };

  // Slash Menu Selection
  const handleSlashSelect = (commandId: string) => {
    if (slashState) {
      primaryEditorRef.current?.deleteSlashRange(slashState.from);
    }
    setSlashState(null);
    executeCommand(commandId);
  };

  // Context Menu for Editor
  const openEditorContextMenu = (pos: { x: number; y: number }) => {
    setContextMenu({
      ...pos,
      items: [
        { label: t('app.ctx.strong'), shortcut: '⌘B', onClick: () => executeCommand('format.strong') },
        { label: t('app.ctx.emphasis'), shortcut: '⌘I', onClick: () => executeCommand('format.emphasis') },
        { label: t('app.ctx.inlineCode'), shortcut: '⇧⌘`', onClick: () => executeCommand('format.code') },
        { label: t('app.ctx.highlight'), onClick: () => executeCommand('format.highlight') },
        { label: t('app.ctx.hyperlink'), shortcut: '⌘K', onClick: () => executeCommand('format.hyperlink') },
        { type: 'separator' },
        { label: t('app.ctx.insertTable'), shortcut: '⌥⌘T', onClick: () => executeCommand('paragraph.table') },
        { label: t('app.ctx.insertFence'), shortcut: '⌥⌘C', onClick: () => executeCommand('paragraph.codeFence') },
        { label: t('app.ctx.insertMath'), shortcut: '⌥⌘B', onClick: () => executeCommand('paragraph.mathBlock') },
        { label: t('app.ctx.insertMermaid'), onClick: () => executeCommand('paragraph.mermaid') },
        { label: t('app.ctx.insertNote'), onClick: () => executeCommand('paragraph.alertNote') },
        { type: 'separator' },
        { label: t('app.ctx.cjkSpacing'), onClick: () => executeCommand('edit.cjkSpacing') },
        { label: t('app.ctx.copyMd'), shortcut: '⇧⌘C', onClick: () => executeCommand('edit.copyAsMarkdown') },
        { label: t('app.ctx.copyHtml'), onClick: () => executeCommand('edit.copyAsHtml') },
        { type: 'separator' },
        {
          label: activeTab.sourceMode ? t('app.ctx.toLive') : t('app.ctx.toSource'),
          shortcut: '⌘/',
          onClick: () => executeCommand('view.sourceMode'),
        },
      ],
    });
  };

  // Context Menu for File Tree
  const openTreeContextMenu = (node: FileNode, pos: { x: number; y: number }) => {
    const parentDir = node.isDir
      ? node.path
      : node.path.replace(/\\/g, '/').slice(0, node.path.replace(/\\/g, '/').lastIndexOf('/'));
    const items: ContextMenuItem[] = [
      ...(!node.isDir
        ? [{ label: t('app.tree.open'), onClick: () => void handleOpenFilePath(node.path) }]
        : []),
      {
        label: t('app.tree.newFile'),
        onClick: async () => {
          const name = window.prompt(t('sidebar.newFile'), 'Untitled.md');
          if (!name) return;
          const created = await hostBridge.createFile(
            parentDir,
            name,
            `# ${name.replace(/\.md$/i, '')}\n\n`,
          );
          if (workspaceRoot) await refreshTree(workspaceRoot);
          await handleOpenFilePath(created);
        },
      },
      { label: t('app.tree.rename'), onClick: () => setRenamingPath(node.path) },
      ...(!node.isDir
        ? [
            {
              label: t('app.tree.duplicate'),
              onClick: async () => {
                const dup = await hostBridge.duplicateFile(node.path);
                if (workspaceRoot) await refreshTree(workspaceRoot);
                await handleOpenFilePath(dup);
              },
            },
          ]
        : []),
      { type: 'separator' as const },
      {
        label: t('app.tree.copyPath'),
        onClick: () => {
          void navigator.clipboard?.writeText(node.path);
          showToast(t('toast.copiedPath'));
        },
      },
      {
        label: t('app.tree.reveal'),
        onClick: () => void hostBridge.revealInFileManager(node.path),
      },
      { type: 'separator' as const },
      {
        label: t('app.tree.trash'),
        danger: true,
        onClick: async () => {
          try {
            await hostBridge.deleteToTrash(node.path);
            if (workspaceRoot) await refreshTree(workspaceRoot);
            showToast(t('toast.trashed', { name: node.name }));
          } catch (err) {
            showToast(String(err));
          }
        },
      },
    ];
    setContextMenu({ ...pos, items });
  };

  // Command Palette registry (fully bilingual + dual-language search keywords!)
  const paletteCommands: PaletteCommand[] = useMemo(
    () => [
      { id: 'file.new', category: t('cat.file'), label: t('cmd.newDoc'), shortcut: '⌘N', keywords: ['new', '新建'], run: () => executeCommand('file.new') },
      { id: 'file.open', category: t('cat.file'), label: t('cmd.openFile'), shortcut: '⌘O', keywords: ['open', '打开'], run: () => executeCommand('file.open') },
      { id: 'file.openFolder', category: t('cat.file'), label: t('cmd.openFolder'), keywords: ['folder', '文件夹'], run: () => executeCommand('file.openFolder') },
      { id: 'file.save', category: t('cat.file'), label: t('cmd.saveDoc'), shortcut: '⌘S', keywords: ['save', '保存'], run: () => executeCommand('file.save') },
      { id: 'file.saveAs', category: t('cat.file'), label: t('cmd.saveAs'), shortcut: '⇧⌘S', keywords: ['save as', '另存为'], run: () => executeCommand('file.saveAs') },
      { id: 'file.export', category: t('cat.export'), label: t('cmd.exportDialog'), keywords: ['export', 'html', 'pdf', '导出'], run: () => setExportOpen(true) },
      { id: 'file.print', category: t('cat.export'), label: t('cmd.printPdf'), shortcut: '⌘P', keywords: ['print', 'pdf', '打印'], run: () => executeCommand('file.print') },
      { id: 'view.sourceMode', category: t('cat.view'), label: t('cmd.toggleSource'), shortcut: '⌘/', active: activeTab.sourceMode, keywords: ['source', '源码'], run: () => executeCommand('view.sourceMode') },
      { id: 'view.focusMode', category: t('cat.view'), label: t('cmd.toggleFocus'), shortcut: 'F8', active: focusMode, keywords: ['focus', '专注'], run: () => executeCommand('view.focusMode') },
      { id: 'view.typewriterMode', category: t('cat.view'), label: t('cmd.toggleTypewriter'), shortcut: 'F9', active: typewriterMode, keywords: ['typewriter', '打字机'], run: () => executeCommand('view.typewriterMode') },
      { id: 'view.zenMode', category: t('cat.view'), label: t('cmd.toggleZen'), shortcut: '⇧⌘↵', active: zenMode, keywords: ['zen', '禅模式'], run: () => executeCommand('view.zenMode') },
      { id: 'view.splitRight', category: t('cat.view'), label: t('cmd.toggleSplit'), shortcut: '⌥⌘\\', active: splitView, keywords: ['split', '分屏'], run: () => executeCommand('view.splitRight') },
      { id: 'view.toggleSidebar', category: t('cat.view'), label: t('cmd.toggleSidebar'), shortcut: '⇧⌘L', active: settings.view.sidebarOpen, keywords: ['sidebar', '侧边栏'], run: () => executeCommand('view.toggleSidebar') },
      { id: 'view.toggleDetail', category: t('cat.view'), label: t('cmd.toggleDetail'), shortcut: '⇧⌘1', active: settings.view.detailOpen, keywords: ['outline', 'detail', '大纲'], run: () => executeCommand('view.toggleDetail') },
      { id: 'view.toggleToolbar', category: t('cat.view'), label: t('cmd.toggleToolbar'), active: settings.appearance.showToolbar, keywords: ['toolbar', '工具栏'], run: () => executeCommand('view.toggleToolbar') },
      { id: 'view.search', category: t('cat.search'), label: t('cmd.searchWorkspace'), shortcut: '⇧⌘F', keywords: ['search', '搜索'], run: () => executeCommand('view.search') },
      { id: 'edit.find', category: t('cat.edit'), label: t('cmd.findInDoc'), shortcut: '⌘F', keywords: ['find', '查找'], run: () => executeCommand('edit.find') },
      { id: 'edit.replace', category: t('cat.edit'), label: t('cmd.findReplace'), shortcut: '⌥⌘F', keywords: ['replace', '替换'], run: () => executeCommand('edit.replace') },
      { id: 'edit.cjkSpacing', category: t('cat.edit'), label: t('cmd.cjkSpacing'), keywords: ['cjk', 'spacing', '空格', '中文'], run: () => executeCommand('edit.cjkSpacing') },
      { id: 'edit.copyAsHtml', category: t('cat.edit'), label: t('cmd.copyHtml'), keywords: ['html', 'copy', '复制'], run: () => executeCommand('edit.copyAsHtml') },
      { id: 'paragraph.table', category: t('cat.insert'), label: t('cmd.insertTable'), shortcut: '⌥⌘T', keywords: ['table', '表格'], run: () => executeCommand('paragraph.table') },
      { id: 'paragraph.codeFence', category: t('cat.insert'), label: t('cmd.insertFence'), shortcut: '⌥⌘C', keywords: ['code', '代码'], run: () => executeCommand('paragraph.codeFence') },
      { id: 'paragraph.mathBlock', category: t('cat.insert'), label: t('cmd.insertMath'), shortcut: '⌥⌘B', keywords: ['math', 'latex', '公式'], run: () => executeCommand('paragraph.mathBlock') },
      { id: 'paragraph.mermaid', category: t('cat.insert'), label: t('cmd.insertMermaid'), keywords: ['mermaid', 'diagram', '图表'], run: () => executeCommand('paragraph.mermaid') },
      { id: 'paragraph.toc', category: t('cat.insert'), label: t('cmd.insertToc'), keywords: ['toc', '目录'], run: () => executeCommand('paragraph.toc') },
      { id: 'paragraph.frontMatter', category: t('cat.insert'), label: t('cmd.insertFm'), keywords: ['yaml', 'frontmatter'], run: () => executeCommand('paragraph.frontMatter') },
      { id: 'paragraph.alertNote', category: t('cat.insert'), label: t('cmd.insertNote'), keywords: ['note', 'callout', '提示'], run: () => executeCommand('paragraph.alertNote') },
      { id: 'paragraph.alertTip', category: t('cat.insert'), label: t('cmd.insertTip'), keywords: ['tip', 'callout', '技巧'], run: () => executeCommand('paragraph.alertTip') },
      { id: 'paragraph.alertWarning', category: t('cat.insert'), label: t('cmd.insertWarning'), keywords: ['warning', '警告'], run: () => executeCommand('paragraph.alertWarning') },
      ...BUILTIN_THEMES.map((themeItem) => ({
        id: `theme.${themeItem.id}`,
        category: t('cat.theme'),
        label: t('cmd.switchTheme', { name: themeItem.name }),
        keywords: ['theme', '主题', themeItem.id, themeItem.name],
        active: settings.appearance.theme === themeItem.id,
        run: () => executeCommand(`theme.${themeItem.id}`),
      })),
      {
        id: 'lang.zh',
        category: t('cat.settings'),
        label: t('cmd.langZh'),
        keywords: ['language', 'chinese', '中文', '简体中文', '语言'],
        active: resolvedLang === 'zh-CN',
        run: () => switchLanguage('zh-CN'),
      },
      {
        id: 'lang.en',
        category: t('cat.settings'),
        label: t('cmd.langEn'),
        keywords: ['language', 'english', '英文', '语言'],
        active: resolvedLang === 'en',
        run: () => switchLanguage('en'),
      },
      { id: 'file.preferences', category: t('cat.settings'), label: t('cmd.openPreferences'), shortcut: '⌘,', keywords: ['settings', 'preferences', '设置', '偏好'], run: () => executeCommand('file.preferences') },
      { id: 'help.welcome', category: t('cat.help'), label: t('cmd.openWelcome'), keywords: ['welcome', '欢迎'], run: () => executeCommand('help.welcome') },
      { id: 'help.markdownRef', category: t('cat.help'), label: t('cmd.openRef'), keywords: ['markdown', 'reference', '参考'], run: () => executeCommand('help.markdownRef') },
    ],
    [
      t,
      activeTab.sourceMode,
      focusMode,
      typewriterMode,
      zenMode,
      splitView,
      settings,
      resolvedLang,
      executeCommand,
      switchLanguage,
    ],
  );

  const handleAddMark = () => {
    const lines = activeTab.content.split('\n');
    const lineText =
      (lines[activeTab.cursorLine - 1] ?? '').trim() ||
      t('detail.lineNum', { line: activeTab.cursorLine });
    const label = lineText.replace(/^#+\s*/, '').slice(0, 64);
    updateTab(activeTab.id, (x) => ({
      ...x,
      marks: [
        {
          id: `mk-${Date.now()}`,
          line: x.cursorLine,
          label,
          createdAt: Date.now(),
        },
        ...x.marks.filter((m) => m.line !== x.cursorLine),
      ],
    }));
    showToast(t('toast.bookmarked', { line: activeTab.cursorLine }));
  };

  return (
    <I18nProvider lang={resolvedLang}>
      <div className={`wb-shell ${zenMode ? 'wb-shell--zen' : ''}`}>
        {zenMode && (
          <div className="wb-zen-exit-pill">
            <button
              type="button"
              className="wb-secondary-btn"
              onClick={() => setZenMode(false)}
            >
              {t('app.exitZen')}
            </button>
          </div>
        )}

        <TitleBar
          platform={platform}
          tabs={tabs}
          activeTabId={activeTab.id}
          sidebarOpen={settings.view.sidebarOpen}
          detailOpen={settings.view.detailOpen}
          splitView={splitView}
          sourceMode={activeTab.sourceMode}
          isDark={isDark}
          onSelectTab={setActiveTabId}
          onCloseTab={handleCloseTab}
          onNewTab={() => handleNewTab()}
          onToggleSidebar={() => executeCommand('view.toggleSidebar')}
          onToggleDetail={() => executeCommand('view.toggleDetail')}
          onToggleSplit={() => executeCommand('view.splitRight')}
          onToggleSourceMode={() => executeCommand('view.sourceMode')}
          onToggleLightDark={() =>
            persistSettings({
              ...settings,
              appearance: {
                ...settings.appearance,
                mode: isDark ? 'light' : 'dark',
              },
            })
          }
          onOpenQuickOpen={() => setPaletteMode('quickOpen')}
          onOpenSettings={() => setSettingsModal({ open: true, section: 'general' })}
        />

        <div className="wb-body">
          {settings.view.sidebarOpen && (
            <>
              <Sidebar
                width={settings.view.sidebarWidth}
                activeTab={sidebarTab}
                workspaceRoot={workspaceRoot}
                fileTree={fileTree}
                activeFilePath={activeTab.path}
                recentFiles={settings.files.recentFiles}
                recentFolders={settings.files.recentFolders}
                sortBy={settings.files.treeSortBy}
                showHidden={settings.files.showHiddenFiles}
                onChangeTab={setSidebarTab}
                onOpenFolder={() => void handleOpenFolder()}
                onOpenFolderPath={(p) => void handleOpenFolderPath(p)}
                onOpenFile={(p, ln) => void handleOpenFilePath(p, ln)}
                onRefreshTree={() => {
                  if (workspaceRoot) void refreshTree(workspaceRoot);
                }}
                onToggleSort={() => {
                  const nextSort = settings.files.treeSortBy === 'name' ? 'modified' : 'name';
                  const nextSettings: AppSettings = {
                    ...settings,
                    files: { ...settings.files, treeSortBy: nextSort },
                  };
                  persistSettings(nextSettings);
                  if (workspaceRoot) void refreshTree(workspaceRoot, nextSettings);
                }}
                onCreateFile={async (dir, name) => {
                  try {
                    const created = await hostBridge.createFile(
                      dir,
                      name,
                      `# ${name.replace(/\.md$/i, '')}\n\n`,
                    );
                    if (workspaceRoot) await refreshTree(workspaceRoot);
                    await handleOpenFilePath(created);
                  } catch (err) {
                    showToast(String(err));
                  }
                }}
                onCreateFolder={async (dir, name) => {
                  try {
                    await hostBridge.createDirectory(dir, name);
                    if (workspaceRoot) await refreshTree(workspaceRoot);
                  } catch (err) {
                    showToast(String(err));
                  }
                }}
                onRenameNode={async (oldPath, newName) => {
                  setRenamingPath(null);
                  try {
                    const newPath = await hostBridge.renamePath(oldPath, newName);
                    setTabs((prev) =>
                      prev.map((x) =>
                        x.path === oldPath ? { ...x, path: newPath, title: newName } : x,
                      ),
                    );
                    if (workspaceRoot) await refreshTree(workspaceRoot);
                  } catch (err) {
                    showToast(String(err));
                  }
                }}
                onTreeContextMenu={openTreeContextMenu}
                renamingPath={renamingPath}
                onCancelRename={() => setRenamingPath(null)}
              />
              <div className="wb-resizer" onMouseDown={startResize('sidebar')} />
            </>
          )}

          <main className="wb-main">
            {settings.appearance.showToolbar && (
              <FormattingToolbar onCommand={executeCommand} />
            )}

            {findState.open && (
              <FindReplaceBar
                showReplace={findState.replace}
                getEditor={() => primaryEditorRef.current}
                onClose={() => setFindState({ open: false, replace: false })}
              />
            )}

            <div className="wb-editor-panes">
              <div className="wb-editor-pane">
                <MarkdownEditor
                  ref={primaryEditorRef}
                  docId={activeTab.id}
                  value={activeTab.content}
                  docPath={activeTab.path}
                  sourceMode={activeTab.sourceMode}
                  readOnly={activeTab.readOnly}
                  focusMode={focusMode}
                  typewriterMode={typewriterMode}
                  autoNumbering={settings.editor.autoNumbering}
                  showCodeLineNumbers={settings.editor.showLineNumbersForFence}
                  wrapLongLines={settings.editor.wrapLongLinesInFence}
                  autoPairBrackets={settings.editor.autoPairBrackets}
                  autoPairMarkdown={settings.editor.autoPairMarkdown}
                  indentFirstLine={settings.editor.indentFirstLine}
                  spellCheck={settings.editor.spellCheck}
                  isDark={isDark}
                  assetsFolder={settings.files.imageAssetsFolder}
                  onChange={(nextVal) =>
                    updateTab(activeTab.id, (x) => ({
                      ...x,
                      content: nextVal,
                      dirty: nextVal !== x.savedContent,
                    }))
                  }
                  onCursorChange={(info) =>
                    updateTab(activeTab.id, (x) => ({
                      ...x,
                      cursorLine: info.line,
                      cursorCol: info.col,
                      selectionWords: info.selectionWords,
                      selectionChars: info.selectionChars,
                    }))
                  }
                  onSlashTrigger={setSlashState}
                  onContextMenu={openEditorContextMenu}
                  onToast={showToast}
                />
              </div>

              {splitView && secondaryTab && (
                <div className="wb-editor-pane">
                  <div className="wb-split-header">
                    <span>
                      {t('app.splitPane')} ·{' '}
                      <select
                        className="wb-select"
                        style={{ padding: '1px 6px', fontSize: 11.5 }}
                        value={secondaryTab.id}
                        onChange={(e) => setSecondaryTabId(e.target.value)}
                      >
                        {tabs.map((tabItem) => (
                          <option key={tabItem.id} value={tabItem.id}>
                            {tabItem.title}
                          </option>
                        ))}
                      </select>
                    </span>
                    <button
                      type="button"
                      className="wb-status-btn"
                      onClick={() => setSplitView(false)}
                    >
                      {t('app.closeSplit')}
                    </button>
                  </div>
                  <MarkdownEditor
                    docId={`split:${secondaryTab.id}`}
                    value={secondaryTab.content}
                    docPath={secondaryTab.path}
                    sourceMode={
                      secondaryTab.id === activeTab.id
                        ? !activeTab.sourceMode
                        : secondaryTab.sourceMode
                    }
                    readOnly={secondaryTab.readOnly}
                    focusMode={false}
                    typewriterMode={false}
                    autoNumbering={settings.editor.autoNumbering}
                    showCodeLineNumbers={settings.editor.showLineNumbersForFence}
                    wrapLongLines={settings.editor.wrapLongLinesInFence}
                    autoPairBrackets={settings.editor.autoPairBrackets}
                    autoPairMarkdown={settings.editor.autoPairMarkdown}
                    indentFirstLine={settings.editor.indentFirstLine}
                    spellCheck={settings.editor.spellCheck}
                    isDark={isDark}
                    assetsFolder={settings.files.imageAssetsFolder}
                    onChange={(nextVal) =>
                      updateTab(secondaryTab.id, (x) => ({
                        ...x,
                        content: nextVal,
                        dirty: nextVal !== x.savedContent,
                      }))
                    }
                    onCursorChange={() => {}}
                    onToast={showToast}
                  />
                </div>
              )}
            </div>
          </main>

          {settings.view.detailOpen && (
            <>
              <div className="wb-resizer" onMouseDown={startResize('detail')} />
              <DetailPanel
                width={settings.view.detailWidth}
                activeTab={settings.view.detailTab}
                outline={outline}
                cursorLine={activeTab.cursorLine}
                stats={stats}
                filePath={activeTab.path}
                lineEnding={activeTab.lineEnding}
                marks={activeTab.marks}
                snapshots={snapshots}
                links={docLinks}
                onChangeTab={(tab: DetailTabId) =>
                  persistSettings({ ...settings, view: { ...settings.view, detailTab: tab } })
                }
                onJumpToLine={(ln) => primaryEditorRef.current?.scrollToLine(ln)}
                onJumpToOffset={(off) => primaryEditorRef.current?.scrollToOffset(off)}
                onAddMark={handleAddMark}
                onRemoveMark={(id) =>
                  updateTab(activeTab.id, (x) => ({
                    ...x,
                    marks: x.marks.filter((m) => m.id !== id),
                  }))
                }
                onSaveSnapshot={async () => {
                  await hostBridge.saveSnapshot(activeDocKey, activeTab.content);
                  await refreshSnapshots();
                  showToast(t('toast.snapshotSaved'));
                }}
                onRestoreSnapshot={async (snapId) => {
                  const content = await hostBridge.readSnapshot(activeDocKey, snapId);
                  updateTab(activeTab.id, (x) => ({
                    ...x,
                    content,
                    dirty: content !== x.savedContent,
                  }));
                  showToast(t('toast.snapshotRestored'));
                }}
              />
            </>
          )}
        </div>

        {settings.appearance.statusBar && (
          <StatusBar
            autoHide={settings.appearance.statusBarAutoHide}
            sourceMode={activeTab.sourceMode}
            focusMode={focusMode}
            typewriterMode={typewriterMode}
            readOnly={activeTab.readOnly}
            stats={stats}
            cursorLine={activeTab.cursorLine}
            cursorCol={activeTab.cursorCol}
            selectionWords={activeTab.selectionWords}
            selectionChars={activeTab.selectionChars}
            lineEnding={activeTab.lineEnding}
            themeName={activeThemeObj.name}
            onToggleSourceMode={() => executeCommand('view.sourceMode')}
            onToggleFocusMode={() => executeCommand('view.focusMode')}
            onToggleTypewriterMode={() => executeCommand('view.typewriterMode')}
            onToggleZenMode={() => executeCommand('view.zenMode')}
            onToggleReadOnly={() =>
              updateTab(activeTab.id, (x) => ({ ...x, readOnly: !x.readOnly }))
            }
            onToggleLineEnding={() =>
              updateTab(activeTab.id, (x) => ({
                ...x,
                lineEnding: x.lineEnding === 'lf' ? 'crlf' : 'lf',
                dirty: true,
              }))
            }
            onOpenThemeSettings={() =>
              setSettingsModal({ open: true, section: 'appearance' })
            }
          />
        )}

        {slashState && (
          <SlashMenu
            x={slashState.x}
            y={slashState.y}
            query={slashState.query}
            onSelect={handleSlashSelect}
            onClose={() => setSlashState(null)}
          />
        )}

        {contextMenu && (
          <ContextMenu
            x={contextMenu.x}
            y={contextMenu.y}
            items={contextMenu.items}
            onClose={() => setContextMenu(null)}
          />
        )}

        {paletteMode && (
          <CommandPalette
            mode={paletteMode}
            commands={paletteCommands}
            files={quickOpenFiles}
            recentFiles={settings.files.recentFiles}
            onOpenFile={(p) => void handleOpenFilePath(p)}
            onClose={() => setPaletteMode(null)}
          />
        )}

        {settingsModal.open && (
          <SettingsModal
            settings={settings}
            initialSection={settingsModal.section}
            onUpdate={persistSettings}
            onClose={() => setSettingsModal({ open: false })}
          />
        )}

        {exportOpen && (
          <ExportModal
            title={activeTab.title}
            markdown={activeTab.content}
            appearance={settings.appearance}
            systemDark={systemDark}
            onToast={showToast}
            onClose={() => setExportOpen(false)}
          />
        )}

        {toast && <div className="wb-toast">{toast}</div>}
      </div>
    </I18nProvider>
  );
};
