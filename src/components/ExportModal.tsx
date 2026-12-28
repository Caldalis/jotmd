import React, { useState } from 'react';
import { Code, Copy, FileCode2, Printer, X } from 'lucide-react';
import type { AppearanceSettings } from '@/types';
import { buildExportThemeCss } from '@/themes/themes';
import { renderMarkdownToHtml } from '@/services/markdownExport';
import { hostBridge } from '@/services/hostBridge';
import { useI18n } from '@/i18n';

interface ExportModalProps {
  title: string;
  markdown: string;
  appearance: AppearanceSettings;
  systemDark: boolean;
  onToast: (msg: string) => void;
  onClose: () => void;
}

export const ExportModal: React.FC<ExportModalProps> = ({
  title,
  markdown,
  appearance,
  systemDark,
  onToast,
  onClose,
}) => {
  const { t } = useI18n();
  const [exporting, setExporting] = useState(false);
  const baseName = title.replace(/\.(md|markdown|txt)$/i, '') || 'Untitled';

  const doHtmlExport = async (withStyles: boolean) => {
    setExporting(true);
    try {
      const bodyHtml = renderMarkdownToHtml(markdown);
      const css = withStyles ? buildExportThemeCss(appearance, systemDark) : undefined;
      if (hostBridge.isDesktop()) {
        const dest = await hostBridge.saveFileDialog(`${baseName}.html`, ['html']);
        if (!dest) return;
        await hostBridge.exportHtmlFile(dest, baseName, bodyHtml, css);
        onToast(t('toast.saved', { name: dest }));
      } else {
        await hostBridge.exportHtmlFile(`${baseName}.html`, baseName, bodyHtml, css);
        onToast(t('toast.saved', { name: `${baseName}.html` }));
      }
      onClose();
    } catch (err) {
      onToast(String(err));
    } finally {
      setExporting(false);
    }
  };

  const doPrintPdf = () => {
    onClose();
    setTimeout(() => window.print(), 80);
  };

  const doCopyHtml = async () => {
    const html = renderMarkdownToHtml(markdown);
    await navigator.clipboard?.writeText(html);
    onToast(t('toast.copiedHtml'));
    onClose();
  };

  return (
    <div className="wb-overlay wb-overlay--center" onMouseDown={onClose}>
      <div
        className="wb-palette"
        style={{ width: 460 }}
        onMouseDown={(e) => e.stopPropagation()}
      >
        <div
          className="wb-panel-header"
          style={{ padding: '12px 16px', background: 'var(--sidebar-bg)' }}
        >
          <span style={{ fontWeight: 600, fontSize: 14 }}>
            {t('export.title', { title })}
          </span>
          <button type="button" className="wb-icon-btn" onClick={onClose}>
            <X size={15} />
          </button>
        </div>

        <div style={{ padding: 14, display: 'flex', flexDirection: 'column', gap: 8 }}>
          <button
            type="button"
            className="wb-list-card"
            disabled={exporting}
            style={{ textAlign: 'left', display: 'flex', alignItems: 'center', gap: 12 }}
            onClick={() => void doHtmlExport(true)}
          >
            <FileCode2 size={18} style={{ color: 'var(--accent-color)' }} />
            <div>
              <div className="wb-list-card-title">{t('export.styledHtml')}</div>
              <div className="wb-list-card-sub">{t('export.styledHtmlDesc')}</div>
            </div>
          </button>

          <button
            type="button"
            className="wb-list-card"
            disabled={exporting}
            style={{ textAlign: 'left', display: 'flex', alignItems: 'center', gap: 12 }}
            onClick={() => void doHtmlExport(false)}
          >
            <Code size={18} style={{ color: 'var(--muted-color)' }} />
            <div>
              <div className="wb-list-card-title">{t('export.plainHtml')}</div>
              <div className="wb-list-card-sub">{t('export.plainHtmlDesc')}</div>
            </div>
          </button>

          <button
            type="button"
            className="wb-list-card"
            disabled={exporting}
            style={{ textAlign: 'left', display: 'flex', alignItems: 'center', gap: 12 }}
            onClick={doPrintPdf}
          >
            <Printer size={18} style={{ color: 'var(--accent-color)' }} />
            <div>
              <div className="wb-list-card-title">{t('export.printPdf')}</div>
              <div className="wb-list-card-sub">{t('export.printPdfDesc')}</div>
            </div>
          </button>

          <button
            type="button"
            className="wb-list-card"
            disabled={exporting}
            style={{ textAlign: 'left', display: 'flex', alignItems: 'center', gap: 12 }}
            onClick={() => void doCopyHtml()}
          >
            <Copy size={18} style={{ color: 'var(--muted-color)' }} />
            <div>
              <div className="wb-list-card-title">{t('export.copyHtml')}</div>
              <div className="wb-list-card-sub">{t('export.copyHtmlDesc')}</div>
            </div>
          </button>
        </div>
      </div>
    </div>
  );
};
