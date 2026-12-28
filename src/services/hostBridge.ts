import type {
  AppSettings,
  DocumentStats,
  FileNode,
  OutlineHeading,
  QuickOpenFile,
  ReadFileResult,
  SearchFileResult,
  SnapshotEntry,
} from '@/types';
import { DEFAULT_SETTINGS } from '@/types';

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && Boolean(window.__TAURI_INTERNALS__);
}

async function invokeTauri<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

// Local lightweight JS fallback for browser preview / vitest when running outside Tauri
const LS_SETTINGS_KEY = 'jotmd:settings:v1';
const LS_HISTORY_PREFIX = 'jotmd:history:';

function computeStatsFallback(text: string): DocumentStats {
  let cjkChars = 0;
  let latinWords = 0;
  let charsWithoutSpaces = 0;
  let inWord = false;
  for (const ch of text) {
    if (!/\s/.test(ch)) charsWithoutSpaces++;
    const code = ch.codePointAt(0) ?? 0;
    const isCjk =
      (code >= 0x4e00 && code <= 0x9fff) ||
      (code >= 0x3400 && code <= 0x4dbf) ||
      (code >= 0x3040 && code <= 0x30ff) ||
      (code >= 0xac00 && code <= 0xd7af);
    if (isCjk) {
      cjkChars++;
      inWord = false;
    } else if (/[\p{L}\p{N}'-]/u.test(ch)) {
      if (!inWord) {
        latinWords++;
        inWord = true;
      }
    } else {
      inWord = false;
    }
  }
  const words = latinWords + cjkChars;
  const lines = text ? text.split('\n').length : 1;
  const paragraphs = text
    .split(/\n\s*\n/)
    .map((p) => p.trim())
    .filter(Boolean).length;
  const readingTimeMinutes =
    words === 0 ? 0 : Math.max(1, Math.ceil(latinWords / 220 + cjkChars / 350));
  return {
    words,
    charsWithSpaces: text.length,
    charsWithoutSpaces,
    cjkChars,
    latinWords,
    lines,
    paragraphs,
    readingTimeMinutes,
  };
}

function extractOutlineFallback(text: string): OutlineHeading[] {
  const result: OutlineHeading[] = [];
  const lines = text.split('\n');
  let inFence = false;
  let fenceChar = '`';
  let fenceLen = 0;
  let offset = 0;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const trimmed = line.trimStart();
    if (!inFence) {
      const fm = trimmed.match(/^(`{3,}|~{3,})/);
      if (fm) {
        inFence = true;
        fenceChar = fm[1][0];
        fenceLen = fm[1].length;
      }
    } else {
      const closeRe = new RegExp(`^${fenceChar}{${fenceLen},}\\s*$`);
      if (closeRe.test(trimmed)) inFence = false;
    }
    if (!inFence) {
      const hm = trimmed.match(/^(#{1,6})\s+(.+?)\s*#*\s*$/);
      if (hm) {
        result.push({
          level: hm[1].length,
          text: hm[2],
          line: i + 1,
          offset,
        });
      }
    }
    offset += line.length + 1;
  }
  return result;
}

export const hostBridge = {
  isDesktop: isTauriRuntime,

  async getPlatform(): Promise<'mac' | 'win' | 'linux'> {
    if (isTauriRuntime()) {
      return invokeTauri<'mac' | 'win' | 'linux'>('get_platform');
    }
    if (typeof navigator !== 'undefined' && /mac/i.test(navigator.platform)) return 'mac';
    if (typeof navigator !== 'undefined' && /win/i.test(navigator.platform)) return 'win';
    return 'linux';
  },

  async loadSettings(): Promise<AppSettings> {
    if (isTauriRuntime()) {
      try {
        const s = await invokeTauri<AppSettings>('get_settings');
        return {
          general: { ...DEFAULT_SETTINGS.general, ...(s.general ?? {}) },
          appearance: { ...DEFAULT_SETTINGS.appearance, ...s.appearance },
          editor: { ...DEFAULT_SETTINGS.editor, ...s.editor },
          files: { ...DEFAULT_SETTINGS.files, ...s.files },
          view: { ...DEFAULT_SETTINGS.view, ...s.view },
        };
      } catch {
        return DEFAULT_SETTINGS;
      }
    }
    try {
      const raw = localStorage.getItem(LS_SETTINGS_KEY);
      if (!raw) return DEFAULT_SETTINGS;
      const parsed = JSON.parse(raw) as Partial<AppSettings>;
      return {
        general: { ...DEFAULT_SETTINGS.general, ...(parsed.general ?? {}) },
        appearance: { ...DEFAULT_SETTINGS.appearance, ...(parsed.appearance ?? {}) },
        editor: { ...DEFAULT_SETTINGS.editor, ...(parsed.editor ?? {}) },
        files: { ...DEFAULT_SETTINGS.files, ...(parsed.files ?? {}) },
        view: { ...DEFAULT_SETTINGS.view, ...(parsed.view ?? {}) },
      };
    } catch {
      return DEFAULT_SETTINGS;
    }
  },

  async saveSettings(settings: AppSettings): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri('save_settings', { newSettings: settings });
      return;
    }
    try {
      localStorage.setItem(LS_SETTINGS_KEY, JSON.stringify(settings));
    } catch {
      // ignore quota errors
    }
  },

  async openFileDialog(): Promise<string | null> {
    if (isTauriRuntime()) {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: 'Markdown',
            extensions: ['md', 'markdown', 'mdown', 'mkd', 'txt'],
          },
          { name: 'All Files', extensions: ['*'] },
        ],
      });
      return typeof selected === 'string' ? selected : null;
    }
    return null;
  },

  async openFolderDialog(): Promise<string | null> {
    if (isTauriRuntime()) {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({ directory: true, multiple: false });
      return typeof selected === 'string' ? selected : null;
    }
    return null;
  },

  async saveFileDialog(defaultName: string, extensions: string[] = ['md']): Promise<string | null> {
    if (isTauriRuntime()) {
      const { save } = await import('@tauri-apps/plugin-dialog');
      const selected = await save({
        defaultPath: defaultName,
        filters: [{ name: extensions[0].toUpperCase(), extensions }],
      });
      return selected ?? null;
    }
    return null;
  },

  async readDirTree(
    root: string,
    showHidden: boolean,
    sortBy: 'name' | 'modified',
    sortDirection: 'asc' | 'desc',
  ): Promise<FileNode[]> {
    if (isTauriRuntime()) {
      return invokeTauri<FileNode[]>('read_dir_tree', {
        root,
        showHidden,
        sortBy,
        sortDirection,
      });
    }
    return [];
  },

  async readTextFile(path: string): Promise<ReadFileResult> {
    return invokeTauri<ReadFileResult>('read_text_file', { path });
  },

  async writeTextFile(
    path: string,
    content: string,
    lineEnding: 'lf' | 'crlf',
    insertFinalNewline: boolean,
  ): Promise<number> {
    return invokeTauri<number>('write_text_file', {
      path,
      content,
      lineEnding,
      insertFinalNewline,
    });
  },

  async createFile(dir: string, name: string, initialContent = ''): Promise<string> {
    return invokeTauri<string>('create_file', { dir, name, initialContent });
  },

  async createDirectory(dir: string, name: string): Promise<string> {
    return invokeTauri<string>('create_directory', { dir, name });
  },

  async renamePath(oldPath: string, newName: string): Promise<string> {
    return invokeTauri<string>('rename_path', { oldPath, newName });
  },

  async duplicateFile(path: string): Promise<string> {
    return invokeTauri<string>('duplicate_file', { path });
  },

  async deleteToTrash(path: string): Promise<void> {
    await invokeTauri('delete_to_trash', { path });
  },

  async revealInFileManager(path: string): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri('reveal_in_file_manager', { path });
    }
  },

  async savePastedImage(
    docPath: string | null,
    assetsFolder: string,
    base64Data: string,
    extension: string,
  ): Promise<string> {
    if (isTauriRuntime()) {
      return invokeTauri<string>('save_pasted_image', {
        docPath,
        assetsFolder,
        base64Data,
        extension,
      });
    }
    return base64Data;
  },

  async searchWorkspace(
    root: string,
    query: string,
    options: {
      caseSensitive: boolean;
      useRegex: boolean;
      wholeWord: boolean;
      showHidden: boolean;
    },
  ): Promise<SearchFileResult[]> {
    if (isTauriRuntime()) {
      return invokeTauri<SearchFileResult[]>('search_workspace', {
        root,
        query,
        ...options,
      });
    }
    return [];
  },

  async listWorkspaceFiles(root: string, showHidden: boolean): Promise<QuickOpenFile[]> {
    if (isTauriRuntime()) {
      return invokeTauri<QuickOpenFile[]>('list_workspace_files', { root, showHidden });
    }
    return [];
  },

  async watchWorkspace(root: string | null): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri('watch_workspace', { root });
    }
  },

  async computeStats(text: string): Promise<DocumentStats> {
    if (isTauriRuntime() && text.length > 4000) {
      return invokeTauri<DocumentStats>('compute_markdown_stats', { text });
    }
    return computeStatsFallback(text);
  },

  extractOutlineSync(text: string): OutlineHeading[] {
    return extractOutlineFallback(text);
  },

  async saveSnapshot(docKey: string, content: string): Promise<SnapshotEntry | null> {
    if (isTauriRuntime()) {
      return invokeTauri<SnapshotEntry | null>('save_doc_snapshot', { docKey, content });
    }
    try {
      const key = LS_HISTORY_PREFIX + docKey;
      const list = JSON.parse(localStorage.getItem(key) || '[]') as Array<
        SnapshotEntry & { content: string }
      >;
      if (list[0]?.content === content) return null;
      const entry = {
        id: String(Date.now()),
        timestamp: Date.now(),
        size: content.length,
        preview:
          content
            .split('\n')
            .find((l) => l.trim())
            ?.slice(0, 80) ?? '',
        content,
      };
      const next = [entry, ...list].slice(0, 20);
      localStorage.setItem(key, JSON.stringify(next));
      return { id: entry.id, timestamp: entry.timestamp, size: entry.size, preview: entry.preview };
    } catch {
      return null;
    }
  },

  async listSnapshots(docKey: string): Promise<SnapshotEntry[]> {
    if (isTauriRuntime()) {
      return invokeTauri<SnapshotEntry[]>('list_doc_snapshots', { docKey });
    }
    try {
      const list = JSON.parse(localStorage.getItem(LS_HISTORY_PREFIX + docKey) || '[]') as Array<
        SnapshotEntry & { content: string }
      >;
      return list.map(({ id, timestamp, size, preview }) => ({ id, timestamp, size, preview }));
    } catch {
      return [];
    }
  },

  async readSnapshot(docKey: string, snapshotId: string): Promise<string> {
    if (isTauriRuntime()) {
      return invokeTauri<string>('read_doc_snapshot', { docKey, snapshotId });
    }
    const list = JSON.parse(localStorage.getItem(LS_HISTORY_PREFIX + docKey) || '[]') as Array<
      SnapshotEntry & { content: string }
    >;
    return list.find((e) => e.id === snapshotId)?.content ?? '';
  },

  async exportHtmlFile(
    outputPath: string,
    title: string,
    bodyHtml: string,
    themeCss?: string,
  ): Promise<void> {
    if (isTauriRuntime()) {
      await invokeTauri('export_html_file', {
        outputPath,
        title,
        bodyHtml,
        themeCss: themeCss ?? null,
      });
      return;
    }
    // Browser download fallback
    const html = `<!doctype html><html><head><meta charset="utf-8"><title>${title}</title>${
      themeCss ? `<style>${themeCss}</style>` : ''
    }</head><body><article class="jot-export-container">${bodyHtml}</article></body></html>`;
    const blob = new Blob([html], { type: 'text/html;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${title.replace(/\.md$/i, '')}.html`;
    a.click();
    URL.revokeObjectURL(url);
  },

  async resolveImageUrl(src: string, docPath: string | null): Promise<string> {
    if (!src) return '';
    if (/^(https?:|data:|blob:|asset:)/i.test(src)) return src;
    if (!isTauriRuntime()) return src;
    const { convertFileSrc } = await import('@tauri-apps/api/core');
    if (src.startsWith('/') || /^[a-zA-Z]:[\\/]/.test(src)) {
      return convertFileSrc(src);
    }
    if (docPath) {
      const normalizedDoc = docPath.replace(/\\/g, '/');
      const dir = normalizedDoc.slice(0, normalizedDoc.lastIndexOf('/'));
      const cleanRel = src.replace(/^\.\//, '');
      return convertFileSrc(`${dir}/${cleanRel}`);
    }
    return src;
  },

  async openExternalUrl(url: string): Promise<void> {
    if (isTauriRuntime()) {
      const { openUrl } = await import('@tauri-apps/plugin-opener');
      await openUrl(url);
      return;
    }
    window.open(url, '_blank', 'noopener,noreferrer');
  },

  async setMenuLanguage(language: string): Promise<void> {
    if (isTauriRuntime()) {
      try {
        await invokeTauri('set_menu_language', { language });
      } catch {
        // ignore
      }
    }
  },

  async setWindowTitle(title: string): Promise<void> {
    document.title = title;
    if (isTauriRuntime()) {
      try {
        const { getCurrentWindow } = await import('@tauri-apps/api/window');
        await getCurrentWindow().setTitle(title);
      } catch {
        // ignore
      }
    }
  },

  async toggleFullscreen(): Promise<void> {
    if (isTauriRuntime()) {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      const win = getCurrentWindow();
      const cur = await win.isFullscreen();
      await win.setFullscreen(!cur);
      return;
    }
    if (!document.fullscreenElement) {
      await document.documentElement.requestFullscreen?.();
    } else {
      await document.exitFullscreen?.();
    }
  },

  async startWindowDrag(): Promise<void> {
    if (isTauriRuntime()) {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().startDragging();
    }
  },

  async takePendingOpenFiles(): Promise<string[]> {
    if (!isTauriRuntime()) return [];
    try {
      return await invokeTauri<string[]>('take_pending_open_files');
    } catch {
      return [];
    }
  },

  async isDirectory(path: string): Promise<boolean> {
    if (!isTauriRuntime()) return false;
    try {
      return await invokeTauri<boolean>('is_directory', { path });
    } catch {
      return false;
    }
  },

  async onOpenFiles(handler: (paths: string[]) => void): Promise<() => void> {
    if (!isTauriRuntime()) return () => {};
    const { listen } = await import('@tauri-apps/api/event');
    return listen<string[]>('app:open-files', (ev) => handler(ev.payload));
  },

  async onMenuCommand(handler: (commandId: string) => void): Promise<() => void> {
    if (!isTauriRuntime()) return () => {};
    const { listen } = await import('@tauri-apps/api/event');
    return listen<string>('menu:command', (ev) => handler(ev.payload));
  },

  async onFsChanged(handler: (paths: string[]) => void): Promise<() => void> {
    if (!isTauriRuntime()) return () => {};
    const { listen } = await import('@tauri-apps/api/event');
    return listen<string[]>('workspace:fs-changed', (ev) => handler(ev.payload));
  },
};
