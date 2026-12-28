import React from 'react';
import {
  Bold,
  CheckSquare,
  Code,
  FileCode2,
  GitBranch,
  Heading1,
  Heading2,
  Heading3,
  Highlighter,
  Image,
  Info,
  Italic,
  Link,
  List,
  ListOrdered,
  Minus,
  Quote,
  Sigma,
  Strikethrough,
  Table,
  Underline,
} from 'lucide-react';
import { useI18n } from '@/i18n';

interface FormattingToolbarProps {
  onCommand: (id: string) => void;
}

export const FormattingToolbar: React.FC<FormattingToolbarProps> = ({ onCommand }) => {
  const { t } = useI18n();

  const btn = (id: string, title: string, icon: React.ReactNode) => (
    <button
      key={id}
      type="button"
      className="wb-icon-btn"
      title={title}
      onMouseDown={(e) => {
        e.preventDefault();
        onCommand(id);
      }}
    >
      {icon}
    </button>
  );

  return (
    <div className="wb-toolbar" role="toolbar" aria-label="Formatting Toolbar">
      {btn('paragraph.heading1', t('toolbar.h1'), <Heading1 size={15} />)}
      {btn('paragraph.heading2', t('toolbar.h2'), <Heading2 size={15} />)}
      {btn('paragraph.heading3', t('toolbar.h3'), <Heading3 size={15} />)}
      <span className="wb-toolbar-sep" />
      {btn('format.strong', t('toolbar.strong'), <Bold size={14} />)}
      {btn('format.emphasis', t('toolbar.emphasis'), <Italic size={14} />)}
      {btn('format.underline', t('toolbar.underline'), <Underline size={14} />)}
      {btn('format.strike', t('toolbar.strike'), <Strikethrough size={14} />)}
      {btn('format.highlight', t('toolbar.highlight'), <Highlighter size={14} />)}
      {btn('format.code', t('toolbar.code'), <Code size={14} />)}
      {btn('format.inlineMath', t('toolbar.inlineMath'), <Sigma size={14} />)}
      <span className="wb-toolbar-sep" />
      {btn('format.hyperlink', t('toolbar.link'), <Link size={14} />)}
      {btn('format.image', t('toolbar.image'), <Image size={14} />)}
      <span className="wb-toolbar-sep" />
      {btn('paragraph.unorderedList', t('toolbar.ul'), <List size={15} />)}
      {btn('paragraph.orderedList', t('toolbar.ol'), <ListOrdered size={15} />)}
      {btn('paragraph.taskList', t('toolbar.task'), <CheckSquare size={14} />)}
      {btn('paragraph.quote', t('toolbar.quote'), <Quote size={14} />)}
      {btn('paragraph.alertNote', t('toolbar.note'), <Info size={14} />)}
      <span className="wb-toolbar-sep" />
      {btn('paragraph.table', t('toolbar.table'), <Table size={14} />)}
      {btn('paragraph.codeFence', t('toolbar.codeFence'), <FileCode2 size={14} />)}
      {btn('paragraph.mathBlock', t('toolbar.mathBlock'), <Sigma size={14} />)}
      {btn('paragraph.mermaid', t('toolbar.mermaid'), <GitBranch size={14} />)}
      {btn('paragraph.hr', t('toolbar.hr'), <Minus size={14} />)}
    </div>
  );
};
