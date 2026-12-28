import React, { useEffect, useRef, useState } from 'react';
import {
  FileText,
  Globe,
  Keyboard,
  Palette,
  Sliders,
  Sparkles,
  X,
} from 'lucide-react';
import type {
  AppSettings,
  AppearanceMode,
  LanguageSetting,
  ThemeId,
} from '@/types';
import { BUILTIN_THEMES } from '@/themes/themes';
import { type I18nKey, themeDescKey, useI18n } from '@/i18n';

export type SettingsSection =
  | 'general'
  | 'appearance'
  | 'editor'
  | 'files'
  | 'customCss'
  | 'shortcuts';

interface SettingsModalProps {
  settings: AppSettings;
  initialSection?: SettingsSection;
  onUpdate: (next: AppSettings) => void;
  onClose: () => void;
}

const SHORTCUT_LIST: Array<{ keys: string; descKey: I18nKey }> = [
  { keys: 'Cmd/Ctrl + /', descKey: 'sc.sourceMode' },
  { keys: 'F8', descKey: 'sc.focusMode' },
  { keys: 'F9', descKey: 'sc.typewriterMode' },
  { keys: 'Cmd/Ctrl + Shift + Enter', descKey: 'sc.zenMode' },
  { keys: 'Cmd/Ctrl + Shift + P', descKey: 'sc.commandPalette' },
  { keys: 'Cmd/Ctrl + Shift + O', descKey: 'sc.quickOpen' },
  { keys: 'Cmd/Ctrl + Shift + F', descKey: 'sc.globalSearch' },
  { keys: 'Cmd/Ctrl + F / Alt + F', descKey: 'sc.findReplace' },
  { keys: 'Cmd/Ctrl + Shift + L', descKey: 'sc.sidebar' },
  { keys: 'Cmd/Ctrl + Shift + 1', descKey: 'sc.detail' },
  { keys: 'Cmd/Ctrl + Alt + \\', descKey: 'sc.splitView' },
  { keys: 'Cmd/Ctrl + 1 .. 6 / 0', descKey: 'sc.headings' },
  { keys: 'Cmd/Ctrl + B / I / U', descKey: 'sc.inlineFormat' },
  { keys: 'Cmd/Ctrl + Shift + `', descKey: 'sc.inlineCode' },
  { keys: 'Cmd/Ctrl + K', descKey: 'sc.hyperlink' },
  { keys: 'Cmd/Ctrl + Alt + T', descKey: 'sc.table' },
  { keys: 'Cmd/Ctrl + Alt + C / B', descKey: 'sc.fenceMath' },
  { keys: 'Alt + Up / Down', descKey: 'sc.moveLine' },
  { keys: 'Cmd/Ctrl + S / Shift + S', descKey: 'sc.save' },
  { keys: 'Cmd/Ctrl + P', descKey: 'sc.print' },
];

export const SettingsModal: React.FC<SettingsModalProps> = ({
  settings,
  initialSection = 'general',
  onUpdate,
  onClose,
}) => {
  const { t } = useI18n();
  const [section, setSection] = useState<SettingsSection>(initialSection);
  const [copiedPath, setCopiedPath] = useState(false);
  const copyTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (copyTimerRef.current !== null) {
        window.clearTimeout(copyTimerRef.current);
      }
    };
  }, []);

  const handleCopyConfigPath = () => {
    void navigator.clipboard?.writeText('~/.config/jotmd/settings.toml').then(() => {
      setCopiedPath(true);
      if (copyTimerRef.current !== null) {
        window.clearTimeout(copyTimerRef.current);
      }
      copyTimerRef.current = window.setTimeout(() => {
        setCopiedPath(false);
        copyTimerRef.current = null;
      }, 1600);
    });
  };

  const patchGeneral = (partial: Partial<AppSettings['general']>) =>
    onUpdate({ ...settings, general: { ...settings.general, ...partial } });

  const patchAppearance = (partial: Partial<AppSettings['appearance']>) =>
    onUpdate({ ...settings, appearance: { ...settings.appearance, ...partial } });

  const patchEditor = (partial: Partial<AppSettings['editor']>) =>
    onUpdate({ ...settings, editor: { ...settings.editor, ...partial } });

  const patchFiles = (partial: Partial<AppSettings['files']>) =>
    onUpdate({ ...settings, files: { ...settings.files, ...partial } });

  const navItems: Array<{ id: SettingsSection; label: string; icon: React.ReactNode }> = [
    { id: 'general', label: t('settings.nav.general'), icon: <Globe size={15} /> },
    { id: 'appearance', label: t('settings.nav.appearance'), icon: <Palette size={15} /> },
    { id: 'editor', label: t('settings.nav.editor'), icon: <Sliders size={15} /> },
    { id: 'files', label: t('settings.nav.files'), icon: <FileText size={15} /> },
    { id: 'customCss', label: t('settings.nav.customCss'), icon: <Sparkles size={15} /> },
    { id: 'shortcuts', label: t('settings.nav.shortcuts'), icon: <Keyboard size={15} /> },
  ];

  const renderLanguageRow = () => (
    <div className="wb-setting-row">
      <div className="wb-setting-info">
        <div className="wb-setting-label">{t('settings.language')}</div>
        <div className="wb-setting-desc">{t('settings.languageDesc')}</div>
      </div>
      <select
        className="wb-select"
        value={settings.general.language}
        onChange={(e) =>
          patchGeneral({ language: e.target.value as LanguageSetting })
        }
      >
        <option value="auto">{t('settings.language.auto')}</option>
        <option value="zh-CN">{t('settings.language.zh')}</option>
        <option value="en">{t('settings.language.en')}</option>
      </select>
    </div>
  );

  return (
    <div
      className="wb-overlay wb-overlay--center"
      onMouseDown={onClose}
      onKeyDown={(e) => {
        if (e.key === 'Escape') onClose();
      }}
    >
      <div className="wb-settings-modal" onMouseDown={(e) => e.stopPropagation()}>
        <nav className="wb-settings-nav">
          <div className="wb-settings-nav-title">{t('settings.title')}</div>
          {navItems.map((it) => (
            <button
              key={it.id}
              type="button"
              className={`wb-settings-nav-item ${
                section === it.id ? 'wb-settings-nav-item--active' : ''
              }`}
              onClick={() => setSection(it.id)}
            >
              {it.icon}
              {it.label}
            </button>
          ))}
          <div className="wb-settings-footer">
            <div className="wb-settings-footer-head">
              <span className="wb-settings-footer-label">{t('settings.configNote')}</span>
              {copiedPath && (
                <span className="wb-settings-footer-copied">{t('settings.copied')}</span>
              )}
            </div>
            <button
              type="button"
              className="wb-settings-footer-path"
              title={t('settings.copyConfigPath')}
              onClick={handleCopyConfigPath}
            >
              ~/.config/<wbr />jotmd/<wbr />settings.toml
            </button>
          </div>
        </nav>

        <div className="wb-settings-content">
          <div className="wb-settings-content-header">
            <h2 className="wb-settings-section-title">
              {navItems.find((n) => n.id === section)?.label}
            </h2>
            <button
              type="button"
              className="wb-icon-btn"
              onClick={onClose}
              title={t('find.close')}
            >
              <X size={16} />
            </button>
          </div>

          {section === 'general' && (
            <>
              {renderLanguageRow()}

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.colorMode')}</div>
                  <div className="wb-setting-desc">{t('settings.colorModeDesc')}</div>
                </div>
                <select
                  className="wb-select"
                  value={settings.appearance.mode}
                  onChange={(e) =>
                    patchAppearance({ mode: e.target.value as AppearanceMode })
                  }
                >
                  <option value="auto">{t('settings.colorMode.auto')}</option>
                  <option value="light">{t('settings.colorMode.light')}</option>
                  <option value="dark">{t('settings.colorMode.dark')}</option>
                </select>
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.autoSave')}</div>
                  <div className="wb-setting-desc">{t('settings.autoSaveDesc')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.files.autoSave}
                  onChange={(e) => patchFiles({ autoSave: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row" style={{ borderBottom: 'none', marginTop: 8 }}>
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.aboutRuntime')}</div>
                  <div className="wb-setting-desc">{t('settings.aboutRuntimeDesc')}</div>
                </div>
              </div>
            </>
          )}

          {section === 'appearance' && (
            <>
              {renderLanguageRow()}

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.colorMode')}</div>
                  <div className="wb-setting-desc">{t('settings.colorModeDesc')}</div>
                </div>
                <select
                  className="wb-select"
                  value={settings.appearance.mode}
                  onChange={(e) =>
                    patchAppearance({ mode: e.target.value as AppearanceMode })
                  }
                >
                  <option value="auto">{t('settings.colorMode.auto')}</option>
                  <option value="light">{t('settings.colorMode.light')}</option>
                  <option value="dark">{t('settings.colorMode.dark')}</option>
                </select>
              </div>

              <div style={{ marginTop: 14, fontSize: 13, fontWeight: 600 }}>
                {t('settings.builtinThemes')}
              </div>
              <div className="wb-theme-grid">
                {BUILTIN_THEMES.map((themeItem) => {
                  const active = settings.appearance.theme === themeItem.id;
                  const swatch =
                    themeItem.colorScheme === 'dark' || settings.appearance.mode === 'dark'
                      ? themeItem.dark
                      : themeItem.light;
                  return (
                    <button
                      key={themeItem.id}
                      type="button"
                      className={`wb-theme-card ${active ? 'wb-theme-card--active' : ''}`}
                      style={{ background: 'var(--surface-bg)' }}
                      onClick={() => patchAppearance({ theme: themeItem.id as ThemeId })}
                    >
                      <div
                        className="wb-theme-preview"
                        style={{ background: swatch.bg, color: swatch.text }}
                      >
                        <div
                          style={{
                            fontWeight: 700,
                            fontSize: 13,
                            color: swatch.heading,
                            fontFamily: themeItem.headingFont || themeItem.bodyFont,
                          }}
                        >
                          Heading
                        </div>
                        <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                          <span
                            style={{
                              width: 24,
                              height: 5,
                              borderRadius: 2,
                              background: swatch.accent,
                            }}
                          />
                          <span
                            style={{
                              width: 44,
                              height: 4,
                              borderRadius: 2,
                              background: swatch.text,
                              opacity: 0.45,
                            }}
                          />
                        </div>
                      </div>
                      <div style={{ fontSize: 13, fontWeight: 600, color: 'var(--text-color)' }}>
                        {themeItem.name}
                      </div>
                      <div
                        style={{
                          fontSize: 11,
                          color: 'var(--muted-color)',
                          marginTop: 2,
                          lineHeight: 1.35,
                        }}
                      >
                        {t(themeDescKey(themeItem.id))}
                      </div>
                    </button>
                  );
                })}
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">
                    {t('settings.fontSize', { n: settings.appearance.fontSize })}
                  </div>
                </div>
                <input
                  type="range"
                  min={13}
                  max={24}
                  value={settings.appearance.fontSize}
                  onChange={(e) => patchAppearance({ fontSize: Number(e.target.value) })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">
                    {t('settings.lineHeight', {
                      n: settings.appearance.lineHeight.toFixed(2),
                    })}
                  </div>
                </div>
                <input
                  type="range"
                  min={1.3}
                  max={2.2}
                  step={0.05}
                  value={settings.appearance.lineHeight}
                  onChange={(e) => patchAppearance({ lineHeight: Number(e.target.value) })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">
                    {t('settings.contentWidth', { n: settings.appearance.contentWidth })}
                  </div>
                </div>
                <input
                  type="range"
                  min={600}
                  max={1200}
                  step={20}
                  value={settings.appearance.contentWidth}
                  onChange={(e) => patchAppearance({ contentWidth: Number(e.target.value) })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.showToolbar')}</div>
                  <div className="wb-setting-desc">{t('settings.showToolbarDesc')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.appearance.showToolbar}
                  onChange={(e) => patchAppearance({ showToolbar: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.showStatusBar')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.appearance.statusBar}
                  onChange={(e) => patchAppearance({ statusBar: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.autoHideStatusBar')}</div>
                  <div className="wb-setting-desc">{t('settings.autoHideStatusBarDesc')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.appearance.statusBarAutoHide}
                  onChange={(e) => patchAppearance({ statusBarAutoHide: e.target.checked })}
                />
              </div>
            </>
          )}

          {section === 'editor' && (
            <>
              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.autoPairMd')}</div>
                  <div className="wb-setting-desc">{t('settings.autoPairMdDesc')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.editor.autoPairMarkdown}
                  onChange={(e) => patchEditor({ autoPairMarkdown: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.autoPairBrackets')}</div>
                  <div className="wb-setting-desc">{t('settings.autoPairBracketsDesc')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.editor.autoPairBrackets}
                  onChange={(e) => patchEditor({ autoPairBrackets: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.autoNumbering')}</div>
                  <div className="wb-setting-desc">{t('settings.autoNumberingDesc')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.editor.autoNumbering}
                  onChange={(e) => patchEditor({ autoNumbering: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.fenceLineNumbers')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.editor.showLineNumbersForFence}
                  onChange={(e) =>
                    patchEditor({ showLineNumbersForFence: e.target.checked })
                  }
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.wrapLongLines')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.editor.wrapLongLinesInFence}
                  onChange={(e) => patchEditor({ wrapLongLinesInFence: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.spellCheck')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.editor.spellCheck}
                  onChange={(e) => patchEditor({ spellCheck: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.defaultLineEnding')}</div>
                </div>
                <select
                  className="wb-select"
                  value={settings.editor.lineEnding}
                  onChange={(e) =>
                    patchEditor({ lineEnding: e.target.value as 'lf' | 'crlf' })
                  }
                >
                  <option value="lf">Unix (LF)</option>
                  <option value="crlf">Windows (CRLF)</option>
                </select>
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.insertFinalNewline')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.editor.insertFinalNewline}
                  onChange={(e) => patchEditor({ insertFinalNewline: e.target.checked })}
                />
              </div>
            </>
          )}

          {section === 'files' && (
            <>
              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.autoSave')}</div>
                  <div className="wb-setting-desc">{t('settings.autoSaveDesc')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.files.autoSave}
                  onChange={(e) => patchFiles({ autoSave: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.showHiddenFiles')}</div>
                  <div className="wb-setting-desc">{t('settings.showHiddenFilesDesc')}</div>
                </div>
                <input
                  type="checkbox"
                  checked={settings.files.showHiddenFiles}
                  onChange={(e) => patchFiles({ showHiddenFiles: e.target.checked })}
                />
              </div>

              <div className="wb-setting-row">
                <div className="wb-setting-info">
                  <div className="wb-setting-label">{t('settings.imageAssetsFolder')}</div>
                  <div className="wb-setting-desc">{t('settings.imageAssetsFolderDesc')}</div>
                </div>
                <input
                  className="wb-input-text"
                  value={settings.files.imageAssetsFolder}
                  onChange={(e) => patchFiles({ imageAssetsFolder: e.target.value })}
                  style={{ width: 150 }}
                />
              </div>
            </>
          )}

          {section === 'customCss' && (
            <div>
              <p style={{ fontSize: 12.5, color: 'var(--muted-color)', marginTop: 0 }}>
                {t('settings.customCssHint')}{' '}
                <code>{`:root { --accent-color: #e11d48; }`}</code>
              </p>
              <textarea
                className="wb-input-text"
                style={{
                  width: '100%',
                  height: 360,
                  fontFamily: 'var(--font-mono)',
                  fontSize: 12.5,
                  lineHeight: 1.55,
                  resize: 'vertical',
                }}
                value={settings.appearance.customCss}
                onChange={(e) => patchAppearance({ customCss: e.target.value })}
                placeholder={t('settings.customCssPlaceholder')}
              />
            </div>
          )}

          {section === 'shortcuts' && (
            <div>
              {SHORTCUT_LIST.map((row) => (
                <div key={row.keys} className="wb-setting-row" style={{ padding: '7px 0' }}>
                  <span style={{ fontSize: 13 }}>{t(row.descKey)}</span>
                  <span className="wb-kbd">{row.keys}</span>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
