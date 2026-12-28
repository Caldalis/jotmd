import type { AppearanceSettings, ThemeId } from '@/types';

export interface ThemePalette {
  bg: string;
  sidebarBg: string;
  surface: string;
  surfaceHover: string;
  text: string;
  heading: string;
  muted: string;
  accent: string;
  link: string;
  syntaxMarker: string;
  border: string;
  headingRule: string;
  codeBg: string;
  inlineCodeBg: string;
  codeBorder: string;
  codeInk: string;
  quoteBar: string;
  quoteText: string;
  highlightBg: string;
  selectionBg: string;
  caret: string;
  thBg: string;
  isDark: boolean;
}

export interface BuiltinTheme {
  id: ThemeId;
  name: string;
  description: string;
  colorScheme: 'auto' | 'light' | 'dark';
  bodyFont: string;
  headingFont?: string;
  monoFont: string;
  fontSize: number;
  fontWeight?: number;
  lineHeight: number;
  contentWidth: number;
  paragraphSpacing: number;
  textAlign?: 'left' | 'justify';
  headingStyle?: 'ruled' | 'centered' | 'uppercase' | 'editorial' | 'clean';
  light: ThemePalette;
  dark: ThemePalette;
}

const SANS_DEFAULT =
  '"Open Sans", "Clear Sans", -apple-system, BlinkMacSystemFont, "Segoe UI", "Helvetica Neue", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif';
const MONO_DEFAULT =
  '"SF Mono", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace';

export const BUILTIN_THEMES: BuiltinTheme[] = [
  {
    id: 'github',
    name: 'GitHub',
    description: "GitHub README look: crisp sans-serif, ruled H1/H2 headings, clean neutral surfaces.",
    colorScheme: 'auto',
    bodyFont: SANS_DEFAULT,
    monoFont: MONO_DEFAULT,
    fontSize: 16,
    lineHeight: 1.6,
    contentWidth: 820,
    paragraphSpacing: 0.85,
    headingStyle: 'ruled',
    light: {
      bg: '#ffffff',
      sidebarBg: '#f6f8fa',
      surface: '#f6f8fa',
      surfaceHover: '#eaeef2',
      text: '#24292f',
      heading: '#1f2328',
      muted: '#656d76',
      accent: '#0969da',
      link: '#0969da',
      syntaxMarker: '#8c959f',
      border: '#d8dee4',
      headingRule: '#eaecef',
      codeBg: '#f6f8fa',
      inlineCodeBg: 'rgba(175, 184, 193, 0.22)',
      codeBorder: '#e1e4e8',
      codeInk: '#24292f',
      quoteBar: '#d0d7de',
      quoteText: '#57606a',
      highlightBg: '#fff8c5',
      selectionBg: 'rgba(9, 105, 218, 0.18)',
      caret: '#0969da',
      thBg: '#f6f8fa',
      isDark: false,
    },
    dark: {
      bg: '#0d1117',
      sidebarBg: '#161b22',
      surface: '#161b22',
      surfaceHover: '#21262d',
      text: '#e6edf3',
      heading: '#f0f6fc',
      muted: '#8b949e',
      accent: '#58a6ff',
      link: '#58a6ff',
      syntaxMarker: '#6e7681',
      border: '#30363d',
      headingRule: '#21262d',
      codeBg: '#161b22',
      inlineCodeBg: 'rgba(110, 118, 129, 0.35)',
      codeBorder: '#30363d',
      codeInk: '#e6edf3',
      quoteBar: '#3b434b',
      quoteText: '#8b949e',
      highlightBg: 'rgba(210, 153, 34, 0.35)',
      selectionBg: 'rgba(88, 166, 255, 0.28)',
      caret: '#58a6ff',
      thBg: '#161b22',
      isDark: true,
    },
  },
  {
    id: 'night',
    name: 'Night',
    description: 'Classic slate dark theme: restful charcoal canvas, soft silver ink.',
    colorScheme: 'dark',
    bodyFont: '"Helvetica Neue", Helvetica, Arial, "PingFang SC", sans-serif',
    headingFont: '"Lucida Grande", "Segoe UI", "Helvetica Neue", sans-serif',
    monoFont: 'Monaco, Consolas, "SF Mono", monospace',
    fontSize: 16,
    lineHeight: 1.65,
    contentWidth: 854,
    paragraphSpacing: 1.0,
    headingStyle: 'clean',
    light: {
      bg: '#363b40',
      sidebarBg: '#2e3236',
      surface: '#2e3033',
      surfaceHover: '#3d4247',
      text: '#b8bfc6',
      heading: '#e2e6ea',
      muted: '#8b9298',
      accent: '#6dc1e7',
      link: '#8ccdf0',
      syntaxMarker: '#7c848c',
      border: '#474d54',
      headingRule: '#474d54',
      codeBg: '#2b2f33',
      inlineCodeBg: 'rgba(0, 0, 0, 0.22)',
      codeBorder: '#474d54',
      codeInk: '#d2d8de',
      quoteBar: '#5c6670',
      quoteText: '#9aa2aa',
      highlightBg: 'rgba(228, 175, 0, 0.32)',
      selectionBg: 'rgba(74, 137, 220, 0.42)',
      caret: '#6dc1e7',
      thBg: '#2e3236',
      isDark: true,
    },
    dark: {
      bg: '#363b40',
      sidebarBg: '#2e3236',
      surface: '#2e3033',
      surfaceHover: '#3d4247',
      text: '#b8bfc6',
      heading: '#e2e6ea',
      muted: '#8b9298',
      accent: '#6dc1e7',
      link: '#8ccdf0',
      syntaxMarker: '#7c848c',
      border: '#474d54',
      headingRule: '#474d54',
      codeBg: '#2b2f33',
      inlineCodeBg: 'rgba(0, 0, 0, 0.22)',
      codeBorder: '#474d54',
      codeInk: '#d2d8de',
      quoteBar: '#5c6670',
      quoteText: '#9aa2aa',
      highlightBg: 'rgba(228, 175, 0, 0.32)',
      selectionBg: 'rgba(74, 137, 220, 0.42)',
      caret: '#6dc1e7',
      thBg: '#2e3236',
      isDark: true,
    },
  },
  {
    id: 'gothic',
    name: 'Gothic',
    description: 'Geometric and airy: crisp Century Gothic lines with bold oxblood accents.',
    colorScheme: 'auto',
    bodyFont: '"Century Gothic", "Avenir Next", "Didact Gothic", "PingFang SC", sans-serif',
    monoFont: MONO_DEFAULT,
    fontSize: 16,
    fontWeight: 400,
    lineHeight: 1.75,
    contentWidth: 854,
    paragraphSpacing: 1.1,
    headingStyle: 'uppercase',
    light: {
      bg: '#fcfcfc',
      sidebarBg: '#f5f5f5',
      surface: '#f5f5f5',
      surfaceHover: '#ebebeb',
      text: '#111111',
      heading: '#111111',
      muted: '#777777',
      accent: '#990000',
      link: '#990000',
      syntaxMarker: '#999999',
      border: '#dddddd',
      headingRule: '#dddddd',
      codeBg: '#f7f7f7',
      inlineCodeBg: 'rgba(153, 0, 0, 0.06)',
      codeBorder: '#cccccc',
      codeInk: '#333333',
      quoteBar: '#808080',
      quoteText: '#6f6f6f',
      highlightBg: 'rgba(255, 220, 120, 0.5)',
      selectionBg: 'rgba(153, 0, 0, 0.14)',
      caret: '#990000',
      thBg: '#f4f4f4',
      isDark: false,
    },
    dark: {
      bg: '#2c2c2c',
      sidebarBg: '#242424',
      surface: '#353535',
      surfaceHover: '#404040',
      text: '#e2e2e2',
      heading: '#f5f5f5',
      muted: '#999999',
      accent: '#e57373',
      link: '#ffb3b3',
      syntaxMarker: '#8a8a8a',
      border: '#4a4a4a',
      headingRule: '#4a4a4a',
      codeBg: '#252525',
      inlineCodeBg: 'rgba(229, 115, 115, 0.14)',
      codeBorder: '#4d4d4d',
      codeInk: '#e8e8e8',
      quoteBar: '#888888',
      quoteText: '#b5b5b5',
      highlightBg: 'rgba(229, 115, 115, 0.25)',
      selectionBg: 'rgba(229, 115, 115, 0.28)',
      caret: '#e57373',
      thBg: '#333333',
      isDark: true,
    },
  },
  {
    id: 'newsprint',
    name: 'Newsprint',
    description: 'Editorial newspaper column: warm paper sheet, serif prose, calm lamplight dark mode.',
    colorScheme: 'auto',
    bodyFont: '"PT Serif", Georgia, "Songti SC", "Times New Roman", serif',
    monoFont: MONO_DEFAULT,
    fontSize: 16,
    lineHeight: 1.55,
    contentWidth: 680,
    paragraphSpacing: 1.15,
    headingStyle: 'editorial',
    light: {
      bg: '#f3f2ee',
      sidebarBg: '#eae8e1',
      surface: '#e8e6df',
      surfaceHover: '#dedbd2',
      text: '#1f0909',
      heading: '#1f0909',
      muted: '#656565',
      accent: '#065588',
      link: '#065588',
      syntaxMarker: '#999999',
      border: '#c9c6bc',
      headingRule: '#c9c6bc',
      codeBg: '#e4e2da',
      inlineCodeBg: '#e0ded5',
      codeBorder: '#cbc8be',
      codeInk: '#2a1c1c',
      quoteBar: '#b0ada4',
      quoteText: '#554d48',
      highlightBg: 'rgba(245, 200, 76, 0.45)',
      selectionBg: 'rgba(32, 43, 51, 0.2)',
      caret: '#1f0909',
      thBg: '#e6e4dc',
      isDark: false,
    },
    dark: {
      bg: '#22201d',
      sidebarBg: '#1c1a17',
      surface: '#2c2926',
      surfaceHover: '#35312d',
      text: '#dcd6cc',
      heading: '#ebe5da',
      muted: '#9a948a',
      accent: '#7fb3dc',
      link: '#7fb3dc',
      syntaxMarker: '#6e685f',
      border: '#4a453e',
      headingRule: '#4a453e',
      codeBg: '#2c2925',
      inlineCodeBg: '#35322e',
      codeBorder: '#4a453e',
      codeInk: '#e0d9ce',
      quoteBar: '#6e685f',
      quoteText: '#ada69b',
      highlightBg: 'rgba(218, 175, 68, 0.28)',
      selectionBg: 'rgba(220, 214, 204, 0.2)',
      caret: '#dcd6cc',
      thBg: '#2c2926',
      isDark: true,
    },
  },
  {
    id: 'pixyll',
    name: 'Pixyll',
    description: 'Big, airy editorial typography: generous serif prose paired with bold modern headings.',
    colorScheme: 'auto',
    bodyFont: 'Merriweather, Georgia, "Songti SC", serif',
    headingFont: 'Lato, -apple-system, "Helvetica Neue", sans-serif',
    monoFont: MONO_DEFAULT,
    fontSize: 18,
    lineHeight: 1.8,
    contentWidth: 854,
    paragraphSpacing: 1.0,
    headingStyle: 'clean',
    light: {
      bg: '#ffffff',
      sidebarBg: '#f9f9fb',
      surface: '#f5f4f8',
      surfaceHover: '#eae8f0',
      text: '#333333',
      heading: '#222222',
      muted: '#7a7a7a',
      accent: '#463f5c',
      link: '#463f5c',
      syntaxMarker: '#9a95aa',
      border: '#dedce6',
      headingRule: '#e5e3ec',
      codeBg: '#f7f6fa',
      inlineCodeBg: '#f1eff6',
      codeBorder: '#e2dfec',
      codeInk: '#3d3652',
      quoteBar: '#463f5c',
      quoteText: '#555555',
      highlightBg: 'rgba(255, 226, 130, 0.5)',
      selectionBg: 'rgba(70, 63, 92, 0.16)',
      caret: '#463f5c',
      thBg: '#f4f3f8',
      isDark: false,
    },
    dark: {
      bg: '#1c1c1e',
      sidebarBg: '#161618',
      surface: '#262628',
      surfaceHover: '#2e2e31',
      text: '#d4d4d6',
      heading: '#ededee',
      muted: '#8e8e93',
      accent: '#b4a9d6',
      link: '#b4a9d6',
      syntaxMarker: '#6c6c70',
      border: '#3a3a3e',
      headingRule: '#3a3a3e',
      codeBg: '#232326',
      inlineCodeBg: '#2c2c30',
      codeBorder: '#3a3a3e',
      codeInk: '#dcd6ec',
      quoteBar: '#b4a9d6',
      quoteText: '#aeaeb2',
      highlightBg: 'rgba(180, 169, 214, 0.25)',
      selectionBg: 'rgba(180, 169, 214, 0.28)',
      caret: '#b4a9d6',
      thBg: '#262628',
      isDark: true,
    },
  },
  {
    id: 'whitey',
    name: 'Whitey',
    description: 'A quiet book page: classic Palatino typography, centered headings, short rule under H2.',
    colorScheme: 'light',
    bodyFont: 'Palatino, "Palatino Linotype", "Book Antiqua", Georgia, "Songti SC", serif',
    monoFont: MONO_DEFAULT,
    fontSize: 18,
    lineHeight: 1.58,
    contentWidth: 880,
    paragraphSpacing: 0.9,
    headingStyle: 'centered',
    light: {
      bg: '#fefefe',
      sidebarBg: '#f7f7f7',
      surface: '#f5f5f5',
      surfaceHover: '#ececec',
      text: '#333333',
      heading: '#222222',
      muted: '#888888',
      accent: '#2484c1',
      link: '#2484c1',
      syntaxMarker: '#aaaaaa',
      border: '#dddddd',
      headingRule: '#2f2f2f',
      codeBg: '#f9f9f9',
      inlineCodeBg: '#f3f3f3',
      codeBorder: '#e2e2e2',
      codeInk: '#333333',
      quoteBar: '#cccccc',
      quoteText: '#666666',
      highlightBg: 'rgba(255, 232, 130, 0.55)',
      selectionBg: 'rgba(36, 132, 193, 0.18)',
      caret: '#2484c1',
      thBg: '#f6f6f6',
      isDark: false,
    },
    dark: {
      bg: '#fefefe',
      sidebarBg: '#f7f7f7',
      surface: '#f5f5f5',
      surfaceHover: '#ececec',
      text: '#333333',
      heading: '#222222',
      muted: '#888888',
      accent: '#2484c1',
      link: '#2484c1',
      syntaxMarker: '#aaaaaa',
      border: '#dddddd',
      headingRule: '#2f2f2f',
      codeBg: '#f9f9f9',
      inlineCodeBg: '#f3f3f3',
      codeBorder: '#e2e2e2',
      codeInk: '#333333',
      quoteBar: '#cccccc',
      quoteText: '#666666',
      highlightBg: 'rgba(255, 232, 130, 0.55)',
      selectionBg: 'rgba(36, 132, 193, 0.18)',
      caret: '#2484c1',
      thBg: '#f6f6f6',
      isDark: false,
    },
  },
  {
    id: 'pastel',
    name: 'Pastel',
    description: 'Soft lavender & dusk plum palette with calm cards and gentle violet highlights.',
    colorScheme: 'auto',
    bodyFont: '-apple-system, BlinkMacSystemFont, "Helvetica Neue", "PingFang SC", sans-serif',
    monoFont: MONO_DEFAULT,
    fontSize: 17,
    lineHeight: 1.7,
    contentWidth: 780,
    paragraphSpacing: 0.9,
    headingStyle: 'clean',
    light: {
      bg: '#ffffff',
      sidebarBg: '#f8f4fa',
      surface: '#f8f4fa',
      surfaceHover: '#efe7f4',
      text: '#414047',
      heading: '#34323b',
      muted: '#99919e',
      accent: '#ac83b9',
      link: '#748dca',
      syntaxMarker: '#b5a5bd',
      border: '#eee8ef',
      headingRule: '#eee8ef',
      codeBg: '#faf8fc',
      inlineCodeBg: '#f6f0f8',
      codeBorder: '#eae0ef',
      codeInk: '#9364a3',
      quoteBar: '#d6bfe2',
      quoteText: '#8c7d94',
      highlightBg: 'rgba(230, 196, 245, 0.48)',
      selectionBg: 'rgba(217, 200, 229, 0.5)',
      caret: '#8e639e',
      thBg: '#f8f4fa',
      isDark: false,
    },
    dark: {
      bg: '#211e26',
      sidebarBg: '#1b1820',
      surface: '#2a2630',
      surfaceHover: '#332e3a',
      text: '#d8d2dd',
      heading: '#ece6f0',
      muted: '#8f8696',
      accent: '#c29dd0',
      link: '#94a9dd',
      syntaxMarker: '#6d6176',
      border: '#38323e',
      headingRule: '#38323e',
      codeBg: '#27232c',
      inlineCodeBg: '#342d3b',
      codeBorder: '#3c3544',
      codeInk: '#d2b0df',
      quoteBar: '#6e5a7c',
      quoteText: '#a59aad',
      highlightBg: 'rgba(194, 157, 208, 0.25)',
      selectionBg: 'rgba(154, 120, 176, 0.35)',
      caret: '#c9a3d8',
      thBg: '#2a2630',
      isDark: true,
    },
  },
];

export function getThemeById(id: ThemeId): BuiltinTheme {
  return BUILTIN_THEMES.find((t) => t.id === id) ?? BUILTIN_THEMES[0];
}

export function resolveEffectivePalette(
  appearance: AppearanceSettings,
  systemDark: boolean,
): { theme: BuiltinTheme; palette: ThemePalette; isDark: boolean } {
  const preferDark =
    appearance.mode === 'dark' || (appearance.mode === 'auto' && systemDark);

  const chosenId =
    appearance.mode === 'auto' && preferDark
      ? appearance.theme === 'github'
        ? appearance.darkTheme || 'github'
        : appearance.theme
      : appearance.theme;

  const theme = getThemeById(chosenId);

  let palette: ThemePalette;
  if (theme.colorScheme === 'dark') {
    palette = theme.dark;
  } else if (theme.colorScheme === 'light') {
    palette = theme.light;
  } else {
    palette = preferDark ? theme.dark : theme.light;
  }

  return { theme, palette, isDark: palette.isDark };
}

export function applyThemeToDocument(
  appearance: AppearanceSettings,
  systemDark: boolean,
): { theme: BuiltinTheme; palette: ThemePalette; isDark: boolean } {
  const resolved = resolveEffectivePalette(appearance, systemDark);
  const { theme, palette, isDark } = resolved;
  const root = document.documentElement;

  root.dataset.jotTheme = theme.id;
  root.dataset.jotMode = isDark ? 'dark' : 'light';
  root.dataset.jotHeadingStyle = theme.headingStyle ?? 'clean';
  root.style.colorScheme = isDark ? 'dark' : 'light';

  const bodyFont = appearance.fontFamily.trim() || theme.bodyFont;
  const headingFont = appearance.fontFamily.trim() || theme.headingFont || theme.bodyFont;
  const monoFont = appearance.monoFontFamily.trim() || theme.monoFont;

  const vars: Record<string, string> = {
    '--bg-color': palette.bg,
    '--sidebar-bg': palette.sidebarBg,
    '--surface-bg': palette.surface,
    '--surface-hover': palette.surfaceHover,
    '--text-color': palette.text,
    '--heading-color': palette.heading,
    '--muted-color': palette.muted,
    '--accent-color': palette.accent,
    '--link-color': palette.link,
    '--syntax-marker': palette.syntaxMarker,
    '--border-color': palette.border,
    '--heading-rule': palette.headingRule,
    '--code-bg': palette.codeBg,
    '--inline-code-bg': palette.inlineCodeBg,
    '--code-border': palette.codeBorder,
    '--code-ink': palette.codeInk,
    '--quote-bar': palette.quoteBar,
    '--quote-text': palette.quoteText,
    '--highlight-bg': palette.highlightBg,
    '--selection-bg': palette.selectionBg,
    '--caret-color': palette.caret,
    '--th-bg': palette.thBg,
    '--font-body': bodyFont,
    '--font-heading': headingFont,
    '--font-mono': monoFont,
    '--editor-font-size': `${appearance.fontSize || theme.fontSize}px`,
    '--editor-line-height': `${appearance.lineHeight || theme.lineHeight}`,
    '--editor-content-width': `${appearance.contentWidth || theme.contentWidth}px`,
    '--editor-para-spacing': `${appearance.paragraphSpacing ?? theme.paragraphSpacing}em`,
  };

  for (const [k, v] of Object.entries(vars)) {
    root.style.setProperty(k, v);
  }

  // Inject custom CSS cleanly
  let customStyleEl = document.getElementById('jot-custom-css') as HTMLStyleElement | null;
  if (!customStyleEl) {
    customStyleEl = document.createElement('style');
    customStyleEl.id = 'jot-custom-css';
    document.head.appendChild(customStyleEl);
  }
  customStyleEl.textContent = appearance.customCss || '';

  return resolved;
}

export function buildExportThemeCss(appearance: AppearanceSettings, systemDark: boolean): string {
  const { theme, palette } = resolveEffectivePalette(appearance, systemDark);
  const bodyFont = appearance.fontFamily.trim() || theme.bodyFont;
  const monoFont = appearance.monoFontFamily.trim() || theme.monoFont;

  return `
:root {
  --bg: ${palette.bg};
  --text: ${palette.text};
  --heading: ${palette.heading};
  --muted: ${palette.muted};
  --accent: ${palette.accent};
  --link: ${palette.link};
  --border: ${palette.border};
  --heading-rule: ${palette.headingRule};
  --code-bg: ${palette.codeBg};
  --inline-code-bg: ${palette.inlineCodeBg};
  --code-border: ${palette.codeBorder};
  --quote-bar: ${palette.quoteBar};
  --quote-text: ${palette.quoteText};
  --th-bg: ${palette.thBg};
}
* { box-sizing: border-box; }
body {
  margin: 0;
  padding: 40px 24px;
  background: var(--bg);
  color: var(--text);
  font-family: ${bodyFont};
  font-size: ${appearance.fontSize || theme.fontSize}px;
  line-height: ${appearance.lineHeight || theme.lineHeight};
  -webkit-font-smoothing: antialiased;
}
.jot-export-container {
  max-width: ${appearance.contentWidth || theme.contentWidth}px;
  margin: 0 auto;
}
h1, h2, h3, h4, h5, h6 {
  color: var(--heading);
  margin: 1.4em 0 0.6em;
  line-height: 1.3;
  font-weight: 600;
}
h1 { font-size: 2.1em; padding-bottom: 0.25em; border-bottom: 1px solid var(--heading-rule); }
h2 { font-size: 1.6em; padding-bottom: 0.2em; border-bottom: 1px solid var(--heading-rule); }
h3 { font-size: 1.3em; }
p { margin: 0 0 ${appearance.paragraphSpacing}em; }
a { color: var(--link); text-decoration: none; }
a:hover { text-decoration: underline; }
code {
  font-family: ${monoFont};
  font-size: 0.9em;
  background: var(--inline-code-bg);
  padding: 0.15em 0.35em;
  border-radius: 4px;
}
pre {
  background: var(--code-bg);
  border: 1px solid var(--code-border);
  border-radius: 8px;
  padding: 14px 16px;
  overflow-x: auto;
  font-family: ${monoFont};
  font-size: 0.88em;
  line-height: 1.55;
}
pre code { background: none; padding: 0; }
blockquote {
  margin: 1em 0;
  padding: 0.25em 1em;
  border-left: 4px solid var(--quote-bar);
  color: var(--quote-text);
}
table {
  border-collapse: collapse;
  width: 100%;
  margin: 1.2em 0;
}
th, td {
  border: 1px solid var(--border);
  padding: 8px 12px;
  text-align: left;
}
th { background: var(--th-bg); font-weight: 600; }
img { max-width: 100%; border-radius: 6px; }
hr { border: none; border-top: 1px solid var(--border); margin: 1.8em 0; }
mark { background: ${palette.highlightBg}; padding: 0 3px; border-radius: 2px; }
.jot-alert {
  border-left: 4px solid var(--accent);
  background: ${palette.surface};
  padding: 10px 14px;
  border-radius: 6px;
  margin: 1em 0;
}
.jot-alert-title { font-weight: 600; margin-bottom: 4px; }
${appearance.customCss || ''}
`.trim();
}
