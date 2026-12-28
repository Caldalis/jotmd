import katex from 'katex';
import { isTableDelimiterLine, parseMarkdownTable } from '@/editor/markdownParser';

function escapeHtml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function renderInlineMarkdownToHtml(raw: string): string {
  // Preserve inline code & inline math first using tokens
  const slots: string[] = [];
  const stash = (html: string) => {
    const idx = slots.length;
    slots.push(html);
    return `\u0000SLOT${idx}\u0000`;
  };

  let s = raw.replace(/`([^`\n]+)`/g, (_, code: string) =>
    stash(`<code>${escapeHtml(code)}</code>`),
  );

  s = s.replace(/(?<!\\)\$(?!\$)([^$\n]+?)(?<!\\)\$(?!\$)/g, (_, math: string) => {
    try {
      return stash(katex.renderToString(math.trim(), { displayMode: false, throwOnError: false }));
    } catch {
      return stash(`<code>${escapeHtml(math)}</code>`);
    }
  });

  s = escapeHtml(s);

  // Images & links
  s = s.replace(
    /!\[([^\]]*)\]\(([^)\s]+)(?:\s+&quot;[^&]*&quot;)?\)/g,
    '<img src="$2" alt="$1" />',
  );
  s = s.replace(
    /\[([^\]]+)\]\(([^)\s]+)(?:\s+&quot;[^&]*&quot;)?\)/g,
    '<a href="$2">$1</a>',
  );

  // Inline styles
  s = s.replace(/\*\*\*(.+?)\*\*\*/g, '<strong><em>$1</em></strong>');
  s = s.replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>');
  s = s.replace(/__(.+?)__/g, '<strong>$1</strong>');
  s = s.replace(/(?<!\*)\*([^*\n]+)\*(?!\*)/g, '<em>$1</em>');
  s = s.replace(/~~([^~\n]+)~~/g, '<del>$1</del>');
  s = s.replace(/==([^=\n]+)==/g, '<mark>$1</mark>');
  s = s.replace(/&lt;u&gt;([^&\n]+)&lt;\/u&gt;/g, '<u>$1</u>');
  s = s.replace(/\^([^\s^\n]+)\^/g, '<sup>$1</sup>');
  s = s.replace(/(?<!~)~([^\s~\n]+)~(?!~)/g, '<sub>$1</sub>');

  return s.replace(/\u0000SLOT(\d+)\u0000/g, (_, idx: string) => slots[Number(idx)] ?? '');
}

export function renderMarkdownToHtml(markdown: string): string {
  const lines = markdown.replace(/\r\n/g, '\n').split('\n');
  const out: string[] = [];
  let i = 0;

  // Strip YAML front matter on export
  if (lines.length >= 3 && lines[0].trim() === '---') {
    for (let j = 1; j < Math.min(lines.length, 80); j++) {
      if (lines[j].trim() === '---') {
        i = j + 1;
        break;
      }
    }
  }

  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();

    if (!trimmed) {
      i++;
      continue;
    }

    // Fenced code block
    const fenceM = trimmed.match(/^(`{3,}|~{3,})(.*)$/);
    if (fenceM) {
      const fc = fenceM[1][0];
      const fl = fenceM[1].length;
      const lang = fenceM[2].trim();
      const codeLines: string[] = [];
      i++;
      while (i < lines.length) {
        const t = lines[i].trim();
        if (t.startsWith(fc.repeat(fl)) && t.replace(new RegExp(`^${fc}+`), '').trim() === '') {
          i++;
          break;
        }
        codeLines.push(lines[i]);
        i++;
      }
      out.push(
        `<pre><code class="language-${escapeHtml(lang)}">${escapeHtml(codeLines.join('\n'))}</code></pre>`,
      );
      continue;
    }

    // Display Math Block
    if (trimmed === '$$') {
      const mathLines: string[] = [];
      i++;
      while (i < lines.length && lines[i].trim() !== '$$') {
        mathLines.push(lines[i]);
        i++;
      }
      if (i < lines.length) i++;
      try {
        out.push(
          `<div class="math-block">${katex.renderToString(mathLines.join('\n'), {
            displayMode: true,
            throwOnError: false,
          })}</div>`,
        );
      } catch {
        out.push(`<pre>${escapeHtml(mathLines.join('\n'))}</pre>`);
      }
      continue;
    }

    // Table
    if (i + 1 < lines.length && line.includes('|') && isTableDelimiterLine(lines[i + 1])) {
      let endIdx = i + 1;
      while (
        endIdx + 1 < lines.length &&
        lines[endIdx + 1].trim().length > 0 &&
        lines[endIdx + 1].includes('|')
      ) {
        endIdx++;
      }
      const parsed = parseMarkdownTable(lines.slice(i, endIdx + 1).join('\n'));
      if (parsed) {
        const ths = parsed.headers
          .map((h, c) => {
            const al = parsed.alignments[c];
            const st = al && al !== 'none' ? ` style="text-align:${al}"` : '';
            return `<th${st}>${renderInlineMarkdownToHtml(h)}</th>`;
          })
          .join('');
        const trs = parsed.rows
          .map(
            (r) =>
              `<tr>${r
                .map((cell, c) => {
                  const al = parsed.alignments[c];
                  const st = al && al !== 'none' ? ` style="text-align:${al}"` : '';
                  return `<td${st}>${renderInlineMarkdownToHtml(cell)}</td>`;
                })
                .join('')}</tr>`,
          )
          .join('');
        out.push(`<table><thead><tr>${ths}</tr></thead><tbody>${trs}</tbody></table>`);
        i = endIdx + 1;
        continue;
      }
    }

    // Headings
    const hM = line.match(/^\s{0,3}(#{1,6})\s+(.+?)\s*#*\s*$/);
    if (hM) {
      const lvl = hM[1].length;
      out.push(`<h${lvl}>${renderInlineMarkdownToHtml(hM[2])}</h${lvl}>`);
      i++;
      continue;
    }

    // Horizontal Rule
    if (/^(?:---+|\*\*\*+|___+)$/.test(trimmed.replace(/\s+/g, ''))) {
      out.push('<hr />');
      i++;
      continue;
    }

    // [TOC]
    if (/^\[toc\]$/i.test(trimmed)) {
      i++;
      continue;
    }

    // Alert Callout or Blockquote
    if (trimmed.startsWith('>')) {
      const alertM = trimmed.match(/^>\s*\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*$/i);
      const qLines: string[] = [];
      if (alertM) {
        const kind = alertM[1].toUpperCase();
        i++;
        while (i < lines.length && lines[i].trimStart().startsWith('>')) {
          qLines.push(lines[i].replace(/^\s*>\s?/, ''));
          i++;
        }
        out.push(
          `<div class="jot-alert"><div class="jot-alert-title">${kind}</div><p>${qLines
            .map(renderInlineMarkdownToHtml)
            .join('<br />')}</p></div>`,
        );
      } else {
        while (i < lines.length && lines[i].trimStart().startsWith('>')) {
          qLines.push(lines[i].replace(/^\s*>\s?/, ''));
          i++;
        }
        out.push(
          `<blockquote><p>${qLines.map(renderInlineMarkdownToHtml).join('<br />')}</p></blockquote>`,
        );
      }
      continue;
    }

    // Unordered / Task list
    if (/^\s*[-*+]\s+/.test(line)) {
      const items: string[] = [];
      while (i < lines.length && /^\s*[-*+]\s+/.test(lines[i])) {
        const tm = lines[i].match(/^\s*[-*+]\s+\[([ xX])\]\s+(.*)$/);
        if (tm) {
          const chk = tm[1].toLowerCase() === 'x' ? ' checked' : '';
          items.push(
            `<li style="list-style:none;"><input type="checkbox" disabled${chk} /> ${renderInlineMarkdownToHtml(
              tm[2],
            )}</li>`,
          );
        } else {
          const text = lines[i].replace(/^\s*[-*+]\s+/, '');
          items.push(`<li>${renderInlineMarkdownToHtml(text)}</li>`);
        }
        i++;
      }
      out.push(`<ul>${items.join('')}</ul>`);
      continue;
    }

    // Ordered list
    if (/^\s*\d+\.\s+/.test(line)) {
      const items: string[] = [];
      while (i < lines.length && /^\s*\d+\.\s+/.test(lines[i])) {
        const text = lines[i].replace(/^\s*\d+\.\s+/, '');
        items.push(`<li>${renderInlineMarkdownToHtml(text)}</li>`);
        i++;
      }
      out.push(`<ol>${items.join('')}</ol>`);
      continue;
    }

    // Paragraph (collect consecutive non-special lines)
    const paraLines: string[] = [line];
    i++;
    while (
      i < lines.length &&
      lines[i].trim() !== '' &&
      !/^\s{0,3}(?:#{1,6}\s|>|[-*+]\s|\d+\.\s|```|~~~|\$\$)/.test(lines[i])
    ) {
      paraLines.push(lines[i]);
      i++;
    }
    out.push(`<p>${paraLines.map(renderInlineMarkdownToHtml).join('<br />')}</p>`);
  }

  return out.join('\n');
}
