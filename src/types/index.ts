export type LanguageSetting = 'auto' | 'zh-CN' | 'en';
export type ResolvedLanguage = 'zh-CN' | 'en';
export type AppearanceMode = 'auto' | 'light' | 'dark';

export interface GeneralSettings {
  language: LanguageSetting;
}
export type DetailTabId = 'outline' | 'info' | 'marks' | 'history' | 'links';
export type SidebarTabId = 'files' | 'search';
export type ThemeId =
  | 'github'
  | 'night'
  | 'gothic'
  | 'newsprint'
  | 'pixyll'
  | 'whitey'
  | 'pastel';

export interface AppearanceSettings {
  theme: ThemeId;
  darkTheme: ThemeId;
  mode: AppearanceMode;
  fontFamily: string;
  monoFontFamily: string;
  fontSize: number;
  lineHeight: number;
  contentWidth: number;
  paragraphSpacing: number;
  showToolbar: boolean;
  statusBar: boolean;
  statusBarAutoHide: boolean;
  customCss: string;
}

export interface EditorSettings {
  autoPairBrackets: boolean;
  autoPairMarkdown: boolean;
  smartQuotes: boolean;
  smartDashes: boolean;
  cjkSpacing: boolean;
  indentSize: number;
  lineEnding: 'lf' | 'crlf';
  insertFinalNewline: boolean;
  autoNumbering: boolean;
  showLineNumbersForFence: boolean;
  wrapLongLinesInFence: boolean;
  spellCheck: boolean;
  indentFirstLine: boolean;
}

export interface FilesSettings {
  autoSave: boolean;
  showHiddenFiles: boolean;
  treeSortBy: 'name' | 'modified';
  treeSortDirection: 'asc' | 'desc';
  recentFiles: string[];
  recentFolders: string[];
  lastFolder: string | null;
  imageAssetsFolder: string;
}

export interface ViewSettings {
  sidebarOpen: boolean;
  sidebarWidth: number;
  detailOpen: boolean;
  detailWidth: number;
  detailTab: DetailTabId;
  zoomLevel: number;
}

export interface AppSettings {
  general: GeneralSettings;
  appearance: AppearanceSettings;
  editor: EditorSettings;
  files: FilesSettings;
  view: ViewSettings;
}

export interface FileNode {
  name: string;
  path: string;
  isDir: boolean;
  isMarkdown: boolean;
  modified: number;
  size: number;
  children?: FileNode[] | null;
}

export interface ReadFileResult {
  path: string;
  name: string;
  content: string;
  lineEnding: 'lf' | 'crlf';
  size: number;
  modified: number;
}

export interface SearchMatch {
  line: number;
  column: number;
  length: number;
  lineText: string;
}

export interface SearchFileResult {
  path: string;
  relativePath: string;
  fileName: string;
  matches: SearchMatch[];
}

export interface QuickOpenFile {
  path: string;
  relativePath: string;
  name: string;
  modified: number;
}

export interface DocumentStats {
  words: number;
  charsWithSpaces: number;
  charsWithoutSpaces: number;
  cjkChars: number;
  latinWords: number;
  lines: number;
  paragraphs: number;
  readingTimeMinutes: number;
}

export interface OutlineHeading {
  level: number;
  text: string;
  line: number;
  offset: number;
}

export interface SnapshotEntry {
  id: string;
  timestamp: number;
  size: number;
  preview: string;
}

export interface BookmarkMark {
  id: string;
  line: number;
  label: string;
  createdAt: number;
}

export interface DocumentLinkItem {
  kind: 'link' | 'image';
  text: string;
  url: string;
  line: number;
  offset: number;
}

export interface DocumentTab {
  id: string;
  title: string;
  path: string | null;
  content: string;
  savedContent: string;
  dirty: boolean;
  lineEnding: 'lf' | 'crlf';
  sourceMode: boolean;
  readOnly: boolean;
  cursorLine: number;
  cursorCol: number;
  selectionWords: number;
  selectionChars: number;
  marks: BookmarkMark[];
  lastModified: number;
}

export interface PaletteCommand {
  id: string;
  label: string;
  category: string;
  shortcut?: string;
  keywords?: string[];
  active?: boolean;
  run: () => void;
}

export const DEFAULT_SETTINGS: AppSettings = {
  general: {
    language: 'auto',
  },
  appearance: {
    theme: 'github',
    darkTheme: 'night',
    mode: 'auto',
    fontFamily: '',
    monoFontFamily: '',
    fontSize: 16,
    lineHeight: 1.65,
    contentWidth: 820,
    paragraphSpacing: 0.85,
    showToolbar: false,
    statusBar: true,
    statusBarAutoHide: false,
    customCss: '',
  },
  editor: {
    autoPairBrackets: true,
    autoPairMarkdown: true,
    smartQuotes: false,
    smartDashes: false,
    cjkSpacing: false,
    indentSize: 2,
    lineEnding: 'lf',
    insertFinalNewline: true,
    autoNumbering: false,
    showLineNumbersForFence: true,
    wrapLongLinesInFence: true,
    spellCheck: false,
    indentFirstLine: false,
  },
  files: {
    autoSave: true,
    showHiddenFiles: false,
    treeSortBy: 'name',
    treeSortDirection: 'asc',
    recentFiles: [],
    recentFolders: [],
    lastFolder: null,
    imageAssetsFolder: './assets',
  },
  view: {
    sidebarOpen: true,
    sidebarWidth: 256,
    detailOpen: true,
    detailWidth: 264,
    detailTab: 'outline',
    zoomLevel: 1.0,
  },
};
