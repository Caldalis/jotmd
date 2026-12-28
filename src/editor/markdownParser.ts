import type { DocumentLinkItem, OutlineHeading } from '@/types';

export type TableAlign = 'left' | 'center' | 'right' | 'none';

export interface ParsedTable {
  headers: string[];
  alignments: TableAlign[];
  rows: string[][];
}

export interface FrontMatterBlock {
  from: number;
  to: number;
  fromLine: number;
  toLine: number;
  raw: string;
  entries: Array<{ key: string; value: string }>;
}

export interface FenceBlock {
  from: number;
  to: number;
  fromLine: number;
  toLine: number;
  lang: string;
  code: string;
  fenceChars: string;
}

export interface MathBlock {
  from: number;
  to: number;
  fromLine: number;
  toLine: number;
  formula: string;
}

export interface TableBlock {
  from: number;
  to: number;
  fromLine: number;
  toLine: number;
  raw: string;
  table: ParsedTable;
}

export interface AlertBlock {
  kind: 'note' | 'tip' | 'important' | 'warning' | 'caution';
  fromLine: number;
  toLine: number;
  titleLine: number;
}

export interface HeadingInfo {
  level: number;
  line: number;
  from: number;
  to: number;
  text: string;
  numberLabel: string;
}

export interface DocumentStructure {
  frontMatter: FrontMatterBlock | null;
  fences: FenceBlock[];
  mathBlocks: MathBlock[];
  tables: TableBlock[];
  alerts: AlertBlock[];
  headings: HeadingInfo[];
  tocLines: number[];
  hrLines: number[];
}

export function splitTableRow(line: string): string[] {
  let trimmed = line.trim();
  if (trimmed.startsWith('|')) trimmed = trimmed.slice(1);
  if (trimmed.endsWith('|') && !trimmed.endsWith('\\|')) trimmed = trimmed.slice(0, -1);

  const cells: string[] = [];
  let cur = '';
  let inCode = false;
  for (let i = 0; i < trimmed.length; i++) {
    const ch = trimmed[i];
    if (ch === '\\' && i + 1 < trimmed.length && trimmed[i + 1] === '|') {
      cur += '|';
      i++;
      continue;
    }
    if (ch === '`') {
      inCode = !inCode;
      cur += ch;
      continue;
    }
    if (ch === '|' && !inCode) {
      cells.push(cur.trim());
      cur = '';
    } else {
      cur += ch;
    }
  }
  cells.push(cur.trim());
  return cells;
}

export function isTableDelimiterLine(line: string): boolean {
  const trimmed = line.trim();
  if (!trimmed.includes('-')) return false;
  const cells = splitTableRow(trimmed);
  if (cells.length === 0) return false;
  return cells.every((c) => /^:?-{2,}:?$/.test(c.trim()));
}

export function parseAlignments(line: string): TableAlign[] {
  return splitTableRow(line).map((c) => {
    const t = c.trim();
    const left = t.startsWith(':');
    const right = t.endsWith(':');
    if (left && right) return 'center';
    if (right) return 'right';
    if (left) return 'left';
    return 'none';
  });
}

export function parseMarkdownTable(raw: string): ParsedTable | null {
  const lines = raw.split('\n').filter((l) => l.trim().length > 0);
  if (lines.length < 2) return null;
  if (!lines[0].includes('|') || !isTableDelimiterLine(lines[1])) return null;

  const headers = splitTableRow(lines[0]);
  const alignments = parseAlignments(lines[1]);
  const colCount = Math.max(headers.length, alignments.length);
  while (headers.length < colCount) headers.push('');
  while (alignments.length < colCount) alignments.push('none');

  const rows: string[][] = [];
  for (let i = 2; i < lines.length; i++) {
    const row = splitTableRow(lines[i]);
    while (row.length < colCount) row.push('');
    rows.push(row.slice(0, colCount));
  }

  return {
    headers: headers.slice(0, colCount),
    alignments: alignments.slice(0, colCount),
    rows,
  };
}

function escapePipe(cell: string): string {
  return cell.replace(/\|/g, '\\|').replace(/\r?\n/g, ' ');
}

export function serializeMarkdownTable(table: ParsedTable): string {
  const colCount = Math.max(1, table.headers.length);
  const widths = new Array<number>(colCount).fill(3);

  const normHeaders = Array.from({ length: colCount }, (_, i) => escapePipe(table.headers[i] ?? ''));
  const normAligns = Array.from({ length: colCount }, (_, i) => table.alignments[i] ?? 'none');
  const normRows = table.rows.map((r) =>
    Array.from({ length: colCount }, (_, i) => escapePipe(r[i] ?? '')),
  );

  for (let c = 0; c < colCount; c++) {
    widths[c] = Math.max(widths[c], normHeaders[c].length);
    for (const r of normRows) {
      widths[c] = Math.max(widths[c], r[c].length);
    }
  }

  const fmtRow = (cells: string[]) =>
    '| ' + cells.map((cell, c) => cell.padEnd(widths[c], ' ')).join(' | ') + ' |';

  const fmtAlign = (a: TableAlign, w: number) => {
    const dashLen = Math.max(3, w);
    if (a === 'center') return ':' + '-'.repeat(Math.max(1, dashLen - 2)) + ':';
    if (a === 'right') return '-'.repeat(Math.max(2, dashLen - 1)) + ':';
    if (a === 'left') return ':' + '-'.repeat(Math.max(2, dashLen - 1));
    return '-'.repeat(dashLen);
  };

  const delim = '| ' + normAligns.map((a, c) => fmtAlign(a, widths[c])).join(' | ') + ' |';
  return [fmtRow(normHeaders), delim, ...normRows.map(fmtRow)].join('\n');
}

export function parseDocumentStructure(text: string): DocumentStructure {
  const lines = text.split('\n');
  const lineOffsets: number[] = [];
  let acc = 0;
  for (const line of lines) {
    lineOffsets.push(acc);
    acc += line.length + 1;
  }

  let frontMatter: FrontMatterBlock | null = null;
  const fences: FenceBlock[] = [];
  const mathBlocks: MathBlock[] = [];
  const tables: TableBlock[] = [];
  const alerts: AlertBlock[] = [];
  const headings: HeadingInfo[] = [];
  const tocLines: number[] = [];
  const hrLines: number[] = [];

  const headingCounters = [0, 0, 0, 0, 0, 0];

  let i = 0;
  // 1. YAML / TOML Front Matter at line 0
  if (lines.length >= 3 && (lines[0].trim() === '---' || lines[0].trim() === '+++')) {
    const delim = lines[0].trim();
    for (let j = 1; j < Math.min(lines.length, 80); j++) {
      if (lines[j].trim() === delim) {
        const bodyLines = lines.slice(1, j);
        const entries: Array<{ key: string; value: string }> = [];
        for (const bl of bodyLines) {
          const kv = bl.match(/^\s*([\w.-]+)\s*[:=]\s*(.*)$/);
          if (kv) entries.push({ key: kv[1], value: kv[2].trim() });
        }
        frontMatter = {
          from: 0,
          to: lineOffsets[j] + lines[j].length,
          fromLine: 1,
          toLine: j + 1,
          raw: bodyLines.join('\n'),
          entries,
        };
        i = j + 1;
        break;
      }
    }
  }

  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();

    // 2. Fenced Code Blocks (``` or ~~~)
    const fenceOpen = trimmed.match(/^(`{3,}|~{3,})(.*)$/);
    if (fenceOpen) {
      const fenceChars = fenceOpen[1];
      const fc = fenceChars[0];
      const fl = fenceChars.length;
      const lang = fenceOpen[2].trim().split(/\s+/)[0]?.toLowerCase() ?? '';
      let endIdx = lines.length - 1;
      for (let j = i + 1; j < lines.length; j++) {
        const t = lines[j].trim();
        if (t.startsWith(fc.repeat(fl)) && t.replace(new RegExp(`^${fc}+`), '').trim() === '') {
          endIdx = j;
          break;
        }
      }
      const codeLines = lines.slice(i + 1, endIdx === lines.length - 1 && !lines[endIdx].trim().startsWith(fc.repeat(fl)) ? endIdx + 1 : endIdx);
      fences.push({
        from: lineOffsets[i],
        to: lineOffsets[endIdx] + lines[endIdx].length,
        fromLine: i + 1,
        toLine: endIdx + 1,
        lang,
        code: codeLines.join('\n'),
        fenceChars,
      });
      i = endIdx + 1;
      continue;
    }

    // 3. Display Math Blocks ($$ ... $$)
    if (trimmed.startsWith('$$')) {
      // Single-line $$formula$$
      if (trimmed.length > 4 && trimmed.endsWith('$$')) {
        mathBlocks.push({
          from: lineOffsets[i],
          to: lineOffsets[i] + line.length,
          fromLine: i + 1,
          toLine: i + 1,
          formula: trimmed.slice(2, -2).trim(),
        });
        i++;
        continue;
      }
      // Multi-line $$ ... $$
      if (trimmed === '$$') {
        let endIdx = -1;
        for (let j = i + 1; j < lines.length; j++) {
          if (lines[j].trim() === '$$') {
            endIdx = j;
            break;
          }
        }
        if (endIdx > i) {
          mathBlocks.push({
            from: lineOffsets[i],
            to: lineOffsets[endIdx] + lines[endIdx].length,
            fromLine: i + 1,
            toLine: endIdx + 1,
            formula: lines.slice(i + 1, endIdx).join('\n').trim(),
          });
          i = endIdx + 1;
          continue;
        }
      }
    }

    // 4. GFM Pipe Table
    if (
      i + 1 < lines.length &&
      line.includes('|') &&
      !trimmed.startsWith('>') &&
      isTableDelimiterLine(lines[i + 1])
    ) {
      let endIdx = i + 1;
      while (
        endIdx + 1 < lines.length &&
        lines[endIdx + 1].trim().length > 0 &&
        lines[endIdx + 1].includes('|')
      ) {
        endIdx++;
      }
      const rawTable = lines.slice(i, endIdx + 1).join('\n');
      const parsed = parseMarkdownTable(rawTable);
      if (parsed) {
        tables.push({
          from: lineOffsets[i],
          to: lineOffsets[endIdx] + lines[endIdx].length,
          fromLine: i + 1,
          toLine: endIdx + 1,
          raw: rawTable,
          table: parsed,
        });
        i = endIdx + 1;
        continue;
      }
    }

    // 5. GitHub Callout Alerts (> [!NOTE] ...)
    const alertMatch = trimmed.match(/^>\s*\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*$/i);
    if (alertMatch) {
      const kind = alertMatch[1].toLowerCase() as AlertBlock['kind'];
      let endIdx = i;
      while (endIdx + 1 < lines.length && lines[endIdx + 1].trimStart().startsWith('>')) {
        endIdx++;
      }
      alerts.push({
        kind,
        fromLine: i + 1,
        toLine: endIdx + 1,
        titleLine: i + 1,
      });
      i = endIdx + 1;
      continue;
    }

    // 6. Headings (# .. ######)
    const headingMatch = line.match(/^\s{0,3}(#{1,6})\s+(.+?)\s*#*\s*$/);
    if (headingMatch) {
      const level = headingMatch[1].length;
      headingCounters[level - 1]++;
      for (let k = level; k < 6; k++) headingCounters[k] = 0;
      // Find first non-zero level to avoid leading 0.
      const firstActive = headingCounters.findIndex((n) => n > 0);
      const numberLabel = headingCounters
        .slice(Math.max(0, firstActive), level)
        .map((n) => Math.max(1, n))
        .join('.');
      headings.push({
        level,
        line: i + 1,
        from: lineOffsets[i],
        to: lineOffsets[i] + line.length,
        text: headingMatch[2],
        numberLabel,
      });
      i++;
      continue;
    }

    // 7. Standalone [TOC]
    if (/^\[toc\]$/i.test(trimmed)) {
      tocLines.push(i + 1);
      i++;
      continue;
    }

    // 8. Horizontal Rule (---, ***, ___)
    if (/^(?:---+|\*\*\*+|___+)$/.test(trimmed.replace(/\s+/g, ''))) {
      hrLines.push(i + 1);
      i++;
      continue;
    }

    i++;
  }

  return {
    frontMatter,
    fences,
    mathBlocks,
    tables,
    alerts,
    headings,
    tocLines,
    hrLines,
  };
}

export function extractOutlineFromStructure(structure: DocumentStructure): OutlineHeading[] {
  return structure.headings.map((h) => ({
    level: h.level,
    text: h.text,
    line: h.line,
    offset: h.from,
  }));
}

export function extractDocumentLinks(text: string): DocumentLinkItem[] {
  const items: DocumentLinkItem[] = [];
  const lines = text.split('\n');
  let offset = 0;
  let inFence = false;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (/^\s*(`{3,}|~{3,})/.test(line)) {
      inFence = !inFence;
      offset += line.length + 1;
      continue;
    }
    if (!inFence) {
      const re = /(!?)\[([^\]]*)\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g;
      let m: RegExpExecArray | null;
      while ((m = re.exec(line)) !== null) {
        items.push({
          kind: m[1] === '!' ? 'image' : 'link',
          text: m[2] || m[3],
          url: m[3],
          line: i + 1,
          offset: offset + m.index,
        });
      }
    }
    offset += line.length + 1;
  }
  return items;
}
