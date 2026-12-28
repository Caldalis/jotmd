import MarkdownIt, { type Token } from 'markdown-it';
import { Fragment, Mark, type Node as PMNode } from 'prosemirror-model';
import { jotSchema } from '@/editor/pm/schema';
import { serializeMarkdownTable, type TableAlign } from '@/editor/markdownParser';

/* ============================================================================
 * markdown-it custom rules for extended Markdown syntax:
 *   - Display Math block: $$ ... $$
 *   - Standalone [TOC]
 *   - Inline Math: $...$
 *   - Highlight: ==...==
 *   - Underline: <u>...</u>
 *   - Superscript: ^...^  and Subscript: ~...~
 * ============================================================================ */

function createMarkdownIt() {
  const md = new MarkdownIt({
    html: true,
    linkify: false,
    typographer: false,
  });

  // Block rule: $$ ... $$
  md.block.ruler.before('fence', 'math_block', (state, startLine, endLine, silent) => {
    const startPos = state.bMarks[startLine] + state.tShift[startLine];
    const maxPos = state.eMarks[startLine];
    const firstLine = state.src.slice(startPos, maxPos).trim();
    if (!firstLine.startsWith('$$')) return false;

    // Single-line $$formula$$
    if (firstLine.length > 4 && firstLine.endsWith('$$')) {
      if (silent) return true;
      const token = state.push('math_block', 'div', 0);
      token.content = firstLine.slice(2, -2).trim();
      token.map = [startLine, startLine + 1];
      state.line = startLine + 1;
      return true;
    }

    if (firstLine !== '$$') return false;

    let nextLine = startLine + 1;
    let found = false;
    while (nextLine < endLine) {
      const p = state.bMarks[nextLine] + state.tShift[nextLine];
      const e = state.eMarks[nextLine];
      if (state.src.slice(p, e).trim() === '$$') {
        found = true;
        break;
      }
      nextLine++;
    }
    if (!found) return false;
    if (silent) return true;

    const lines: string[] = [];
    for (let ln = startLine + 1; ln < nextLine; ln++) {
      lines.push(state.src.slice(state.bMarks[ln], state.eMarks[ln]));
    }
    const token = state.push('math_block', 'div', 0);
    token.content = lines.join('\n').trim();
    token.map = [startLine, nextLine + 1];
    state.line = nextLine + 1;
    return true;
  });

  // Block rule: [TOC]
  md.block.ruler.before('paragraph', 'toc_block', (state, startLine, _endLine, silent) => {
    const startPos = state.bMarks[startLine] + state.tShift[startLine];
    const maxPos = state.eMarks[startLine];
    const line = state.src.slice(startPos, maxPos).trim();
    if (!/^\[toc\]$/i.test(line)) return false;
    if (silent) return true;
    const token = state.push('toc_block', 'div', 0);
    token.map = [startLine, startLine + 1];
    state.line = startLine + 1;
    return true;
  });

  // Inline rule: $inline math$
  md.inline.ruler.before('escape', 'inline_math', (state, silent) => {
    const start = state.pos;
    if (state.src.charCodeAt(start) !== 0x24 /* $ */) return false;
    if (state.src.charCodeAt(start + 1) === 0x24) return false; // $$
    if (start > 0 && state.src.charCodeAt(start - 1) === 0x5c /* \ */) return false;

    let end = start + 1;
    while (end < state.posMax) {
      if (
        state.src.charCodeAt(end) === 0x24 &&
        state.src.charCodeAt(end - 1) !== 0x5c
      ) {
        break;
      }
      if (state.src.charCodeAt(end) === 0x0a) return false;
      end++;
    }
    if (end >= state.posMax || end === start + 1) return false;
    const formula = state.src.slice(start + 1, end);
    if (!formula.trim()) return false;
    if (!silent) {
      const token = state.push('inline_math', 'span', 0);
      token.content = formula.trim();
    }
    state.pos = end + 1;
    return true;
  });

  // Inline rule: ==highlight==
  md.inline.ruler.before('emphasis', 'highlight', (state, silent) => {
    const start = state.pos;
    if (state.src.slice(start, start + 2) !== '==') return false;
    const end = state.src.indexOf('==', start + 2);
    if (end < 0 || end === start + 2) return false;
    const inner = state.src.slice(start + 2, end);
    if (inner.includes('\n')) return false;
    if (!silent) {
      state.push('highlight_open', 'mark', 1);
      const t = state.push('text', '', 0);
      t.content = inner;
      state.push('highlight_close', 'mark', -1);
    }
    state.pos = end + 2;
    return true;
  });

  // Inline rule: <u>underline</u>
  md.inline.ruler.before('html_inline', 'underline_tag', (state, silent) => {
    const rest = state.src.slice(state.pos);
    const m = rest.match(/^<u>([^<\n]+?)<\/u>/i);
    if (!m) return false;
    if (!silent) {
      state.push('underline_open', 'u', 1);
      const t = state.push('text', '', 0);
      t.content = m[1];
      state.push('underline_close', 'u', -1);
    }
    state.pos += m[0].length;
    return true;
  });

  // Inline rule: ^sup^
  md.inline.ruler.after('emphasis', 'sup', (state, silent) => {
    const start = state.pos;
    if (state.src.charCodeAt(start) !== 0x5e /* ^ */) return false;
    const m = state.src.slice(start).match(/^\^([^\s^\n]+?)\^/);
    if (!m) return false;
    if (!silent) {
      state.push('sup_open', 'sup', 1);
      const t = state.push('text', '', 0);
      t.content = m[1];
      state.push('sup_close', 'sup', -1);
    }
    state.pos += m[0].length;
    return true;
  });

  // Inline rule: ~sub~ (not ~~strike~~)
  md.inline.ruler.after('strikethrough', 'sub', (state, silent) => {
    const start = state.pos;
    if (state.src.charCodeAt(start) !== 0x7e /* ~ */) return false;
    if (state.src.charCodeAt(start + 1) === 0x7e) return false;
    const m = state.src.slice(start).match(/^~([^\s~\n]+?)~(?!~)/);
    if (!m) return false;
    if (!silent) {
      state.push('sub_open', 'sub', 1);
      const t = state.push('text', '', 0);
      t.content = m[1];
      state.push('sub_close', 'sub', -1);
    }
    state.pos += m[0].length;
    return true;
  });

  return md;
}

const mdParser = createMarkdownIt();

/* ============================================================================
 * Parse markdown-it Token stream -> ProseMirror Doc
 * ============================================================================ */

function parseInlineTokens(tokens: Token[]): PMNode[] {
  const out: PMNode[] = [];
  let activeMarks: readonly Mark[] = Mark.none;

  const pushText = (text: string) => {
    if (!text) return;
    out.push(jotSchema.text(text, activeMarks));
  };

  for (const tok of tokens) {
    switch (tok.type) {
      case 'text':
        pushText(tok.content);
        break;
      case 'softbreak':
        pushText('\n');
        break;
      case 'hardbreak':
        out.push(jotSchema.nodes.hard_break.create(null, null, activeMarks));
        break;
      case 'code_inline':
        out.push(
          jotSchema.text(tok.content, jotSchema.marks.code.create().addToSet(activeMarks)),
        );
        break;
      case 'inline_math':
        out.push(jotSchema.nodes.inline_math.create({ formula: tok.content }));
        break;
      case 'image': {
        const src = tok.attrGet('src') ?? '';
        const title = tok.attrGet('title');
        const alt = tok.children?.map((c) => c.content).join('') || tok.content || '';
        out.push(jotSchema.nodes.image.create({ src, alt, title }));
        break;
      }
      case 'strong_open':
        activeMarks = jotSchema.marks.strong.create().addToSet(activeMarks);
        break;
      case 'strong_close':
        activeMarks = jotSchema.marks.strong.removeFromSet(activeMarks);
        break;
      case 'em_open':
        activeMarks = jotSchema.marks.em.create().addToSet(activeMarks);
        break;
      case 'em_close':
        activeMarks = jotSchema.marks.em.removeFromSet(activeMarks);
        break;
      case 's_open':
        activeMarks = jotSchema.marks.strike.create().addToSet(activeMarks);
        break;
      case 's_close':
        activeMarks = jotSchema.marks.strike.removeFromSet(activeMarks);
        break;
      case 'highlight_open':
        activeMarks = jotSchema.marks.highlight.create().addToSet(activeMarks);
        break;
      case 'highlight_close':
        activeMarks = jotSchema.marks.highlight.removeFromSet(activeMarks);
        break;
      case 'underline_open':
        activeMarks = jotSchema.marks.underline.create().addToSet(activeMarks);
        break;
      case 'underline_close':
        activeMarks = jotSchema.marks.underline.removeFromSet(activeMarks);
        break;
      case 'sup_open':
        activeMarks = jotSchema.marks.sup.create().addToSet(activeMarks);
        break;
      case 'sup_close':
        activeMarks = jotSchema.marks.sup.removeFromSet(activeMarks);
        break;
      case 'sub_open':
        activeMarks = jotSchema.marks.sub.create().addToSet(activeMarks);
        break;
      case 'sub_close':
        activeMarks = jotSchema.marks.sub.removeFromSet(activeMarks);
        break;
      case 'link_open': {
        const href = tok.attrGet('href') ?? '';
        const title = tok.attrGet('title');
        activeMarks = jotSchema.marks.link.create({ href, title }).addToSet(activeMarks);
        break;
      }
      case 'link_close':
        activeMarks = jotSchema.marks.link.removeFromSet(activeMarks);
        break;
      case 'html_inline': {
        if (/^<br\s*\/?>$/i.test(tok.content)) {
          out.push(jotSchema.nodes.hard_break.create());
        } else {
          pushText(tok.content);
        }
        break;
      }
      default:
        if (tok.content) pushText(tok.content);
        break;
    }
  }
  return out;
}

function stripLeadingPrefix(para: PMNode, prefixLen: number): PMNode {
  if (prefixLen <= 0) return para;
  let remaining = prefixLen;
  const children: PMNode[] = [];
  para.content.forEach((child) => {
    if (remaining <= 0) {
      children.push(child);
      return;
    }
    if (child.isText && child.text) {
      if (child.text.length <= remaining) {
        remaining -= child.text.length;
      } else {
        children.push(jotSchema.text(child.text.slice(remaining), child.marks));
        remaining = 0;
      }
    } else {
      remaining = 0;
      children.push(child);
    }
  });
  return jotSchema.nodes.paragraph.create(para.attrs, children);
}

function parseBlockSlice(tokens: Token[], startIdx: number, endIdx: number): PMNode[] {
  const blocks: PMNode[] = [];
  let i = startIdx;

  const findClose = (openIdx: number, openType: string, closeType: string): number => {
    let depth = 0;
    for (let j = openIdx; j < endIdx; j++) {
      if (tokens[j].type === openType) depth++;
      else if (tokens[j].type === closeType) {
        depth--;
        if (depth === 0) return j;
      }
    }
    return endIdx - 1;
  };

  while (i < endIdx) {
    const tok = tokens[i];

    if (tok.type === 'paragraph_open') {
      const close = findClose(i, 'paragraph_open', 'paragraph_close');
      const inlineTok = tokens[i + 1];
      const inlines =
        inlineTok && inlineTok.type === 'inline' && inlineTok.children
          ? parseInlineTokens(inlineTok.children)
          : [];
      blocks.push(jotSchema.nodes.paragraph.create(null, inlines));
      i = close + 1;
      continue;
    }

    if (tok.type === 'heading_open') {
      const close = findClose(i, 'heading_open', 'heading_close');
      const level = Math.max(1, Math.min(6, Number(tok.tag.slice(1)) || 1));
      const inlineTok = tokens[i + 1];
      const inlines =
        inlineTok && inlineTok.type === 'inline' && inlineTok.children
          ? parseInlineTokens(inlineTok.children)
          : [];
      blocks.push(jotSchema.nodes.heading.create({ level }, inlines));
      i = close + 1;
      continue;
    }

    if (tok.type === 'blockquote_open') {
      const close = findClose(i, 'blockquote_open', 'blockquote_close');
      const inner = parseBlockSlice(tokens, i + 1, close);
      const safeInner = inner.length ? inner : [jotSchema.nodes.paragraph.create()];

      // Detect GitHub-style Callout Alert: first paragraph starts with [!NOTE|TIP|IMPORTANT|WARNING|CAUTION]
      const first = safeInner[0];
      if (first.type === jotSchema.nodes.paragraph) {
        const text = first.textContent;
        const alertM = text.match(/^\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\](?:\n|$)/i);
        if (alertM) {
          const kind = alertM[1].toLowerCase();
          const restFirst = stripLeadingPrefix(first, alertM[0].length);
          const alertChildren =
            restFirst.textContent.trim().length > 0 || restFirst.childCount > 0
              ? [restFirst, ...safeInner.slice(1)]
              : safeInner.slice(1).length > 0
                ? safeInner.slice(1)
                : [jotSchema.nodes.paragraph.create()];
          blocks.push(jotSchema.nodes.alert.create({ kind }, alertChildren));
          i = close + 1;
          continue;
        }
      }

      blocks.push(jotSchema.nodes.blockquote.create(null, safeInner));
      i = close + 1;
      continue;
    }

    if (tok.type === 'bullet_list_open' || tok.type === 'ordered_list_open') {
      const isOrdered = tok.type === 'ordered_list_open';
      const close = findClose(
        i,
        tok.type,
        isOrdered ? 'ordered_list_close' : 'bullet_list_close',
      );
      const items: PMNode[] = [];
      let j = i + 1;
      let isTaskList = !isOrdered;
      const parsedTaskItems: Array<{ checked: boolean; children: PMNode[] }> = [];

      while (j < close) {
        if (tokens[j].type === 'list_item_open') {
          const itemClose = findClose(j, 'list_item_open', 'list_item_close');
          const innerBlocks = parseBlockSlice(tokens, j + 1, itemClose);
          const safeBlocks =
            innerBlocks.length && innerBlocks[0].type === jotSchema.nodes.paragraph
              ? innerBlocks
              : [jotSchema.nodes.paragraph.create(), ...innerBlocks];

          if (isTaskList) {
            const firstText = safeBlocks[0].textContent;
            const tm = firstText.match(/^\[([ xX])\]\s+/);
            if (tm) {
              const checked = tm[1].toLowerCase() === 'x';
              const strippedFirst = stripLeadingPrefix(safeBlocks[0], tm[0].length);
              parsedTaskItems.push({
                checked,
                children: [strippedFirst, ...safeBlocks.slice(1)],
              });
            } else {
              isTaskList = false;
            }
          }
          items.push(jotSchema.nodes.list_item.create(null, safeBlocks));
          j = itemClose + 1;
        } else {
          j++;
        }
      }

      if (isTaskList && parsedTaskItems.length > 0) {
        const taskNodes = parsedTaskItems.map((ti) =>
          jotSchema.nodes.task_item.create({ checked: ti.checked }, ti.children),
        );
        blocks.push(jotSchema.nodes.task_list.create(null, taskNodes));
      } else if (items.length > 0) {
        if (isOrdered) {
          const startAttr = tok.attrGet('start');
          const order = startAttr ? Number(startAttr) || 1 : 1;
          blocks.push(jotSchema.nodes.ordered_list.create({ order }, items));
        } else {
          blocks.push(jotSchema.nodes.bullet_list.create(null, items));
        }
      }

      i = close + 1;
      continue;
    }

    if (tok.type === 'fence' || tok.type === 'code_block') {
      const lang = (tok.info || '').trim().split(/\s+/)[0]?.toLowerCase() ?? '';
      const code = tok.content.replace(/\n$/, '');
      if (lang === 'mermaid') {
        blocks.push(jotSchema.nodes.mermaid_block.create({ code }));
      } else {
        const textNode = code ? [jotSchema.text(code)] : [];
        blocks.push(jotSchema.nodes.code_block.create({ language: lang }, textNode));
      }
      i++;
      continue;
    }

    if (tok.type === 'math_block') {
      blocks.push(jotSchema.nodes.math_block.create({ formula: tok.content }));
      i++;
      continue;
    }

    if (tok.type === 'toc_block') {
      blocks.push(jotSchema.nodes.toc.create());
      i++;
      continue;
    }

    if (tok.type === 'hr') {
      blocks.push(jotSchema.nodes.horizontal_rule.create());
      i++;
      continue;
    }

    if (tok.type === 'table_open') {
      const close = findClose(i, 'table_open', 'table_close');
      const rows: PMNode[] = [];
      let j = i + 1;
      while (j < close) {
        if (tokens[j].type === 'tr_open') {
          const trClose = findClose(j, 'tr_open', 'tr_close');
          const cells: PMNode[] = [];
          let k = j + 1;
          while (k < trClose) {
            if (tokens[k].type === 'th_open' || tokens[k].type === 'td_open') {
              const isHeader = tokens[k].type === 'th_open';
              const cellClose = findClose(
                k,
                tokens[k].type,
                isHeader ? 'th_close' : 'td_close',
              );
              const style = String(tokens[k].attrGet('style') ?? '');
              const alignM = style.match(/text-align\s*:\s*(left|center|right)/i);
              const align = alignM ? alignM[1].toLowerCase() : null;
              const inlineTok = tokens[k + 1];
              const inlines =
                inlineTok && inlineTok.type === 'inline' && inlineTok.children
                  ? parseInlineTokens(inlineTok.children)
                  : [];
              const para = jotSchema.nodes.paragraph.create(null, inlines);
              const cellType = isHeader
                ? jotSchema.nodes.table_header
                : jotSchema.nodes.table_cell;
              cells.push(cellType.create({ align }, [para]));
              k = cellClose + 1;
            } else {
              k++;
            }
          }
          if (cells.length > 0) {
            rows.push(jotSchema.nodes.table_row.create(null, cells));
          }
          j = trClose + 1;
        } else {
          j++;
        }
      }
      if (rows.length > 0) {
        blocks.push(jotSchema.nodes.table.create(null, rows));
      }
      i = close + 1;
      continue;
    }

    if (tok.type === 'html_block') {
      const trimmed = tok.content.trim();
      if (trimmed) {
        blocks.push(jotSchema.nodes.paragraph.create(null, [jotSchema.text(trimmed)]));
      }
      i++;
      continue;
    }

    i++;
  }

  return blocks;
}

export function parseMarkdownToDoc(raw: string): PMNode {
  const normalized = raw.replace(/\r\n/g, '\n');
  let body = normalized;
  let frontMatterNode: PMNode | null = null;

  // Extract leading YAML front matter (--- ... ---)
  const fmMatch = normalized.match(/^---\n([\s\S]*?)\n---(?:\n+|$)/);
  if (fmMatch) {
    frontMatterNode = jotSchema.nodes.front_matter.create({ content: fmMatch[1] });
    body = normalized.slice(fmMatch[0].length);
  }

  const tokens = mdParser.parse(body, {});
  const blocks = parseBlockSlice(tokens, 0, tokens.length);
  if (blocks.length === 0) {
    blocks.push(jotSchema.nodes.paragraph.create());
  }

  const children = frontMatterNode ? [frontMatterNode, ...blocks] : blocks;
  return jotSchema.nodes.doc.create(null, Fragment.fromArray(children));
}

/* ============================================================================
 * Serialize ProseMirror Doc -> Canonical GFM Markdown
 * ============================================================================ */

function serializeInline(fragment: Fragment): string {
  let out = '';
  fragment.forEach((node) => {
    if (node.isText && node.text) {
      let chunk = node.text;
      const marks = node.marks;
      const hasCode = marks.some((m) => m.type === jotSchema.marks.code);
      if (hasCode) {
        const runs = chunk.match(/`+/g);
        const maxRun = runs ? Math.max(...runs.map((r) => r.length)) : 0;
        const ticks = '`'.repeat(maxRun + 1);
        const needsPad =
          chunk.startsWith('`') ||
          chunk.endsWith('`') ||
          (chunk.startsWith(' ') && chunk.endsWith(' ') && chunk.trim().length > 0);
        chunk = needsPad ? `${ticks} ${chunk} ${ticks}` : `${ticks}${chunk}${ticks}`;
      } else {
        for (const m of marks) {
          if (m.type === jotSchema.marks.strong) chunk = `**${chunk}**`;
          else if (m.type === jotSchema.marks.em) chunk = `*${chunk}*`;
          else if (m.type === jotSchema.marks.strike) chunk = `~~${chunk}~~`;
          else if (m.type === jotSchema.marks.highlight) chunk = `==${chunk}==`;
          else if (m.type === jotSchema.marks.underline) chunk = `<u>${chunk}</u>`;
          else if (m.type === jotSchema.marks.sup) chunk = `^${chunk}^`;
          else if (m.type === jotSchema.marks.sub) chunk = `~${chunk}~`;
        }
      }
      const linkMark = marks.find((m) => m.type === jotSchema.marks.link);
      if (linkMark) {
        const href = String(linkMark.attrs.href || '');
        const title = linkMark.attrs.title ? ` "${String(linkMark.attrs.title)}"` : '';
        chunk = `[${chunk}](${href}${title})`;
      }
      out += chunk;
    } else if (node.type === jotSchema.nodes.hard_break) {
      out += '  \n';
    } else if (node.type === jotSchema.nodes.inline_math) {
      out += `$${String(node.attrs.formula || '')}$`;
    } else if (node.type === jotSchema.nodes.image) {
      const alt = String(node.attrs.alt || '');
      const src = String(node.attrs.src || '');
      const title = node.attrs.title ? ` "${String(node.attrs.title)}"` : '';
      out += `![${alt}](${src}${title})`;
    }
  });
  return out;
}

function prefixLines(text: string, prefix: string): string {
  return text
    .split('\n')
    .map((line) => (line.length > 0 ? `${prefix}${line}` : prefix.trimEnd()))
    .join('\n');
}

function serializeBlock(node: PMNode): string {
  switch (node.type.name) {
    case 'front_matter':
      return `---\n${String(node.attrs.content || '')}\n---`;

    case 'paragraph':
      return serializeInline(node.content);

    case 'heading': {
      const lvl = Math.max(1, Math.min(6, Number(node.attrs.level) || 1));
      return `${'#'.repeat(lvl)} ${serializeInline(node.content)}`;
    }

    case 'blockquote': {
      const parts: string[] = [];
      node.forEach((child) => parts.push(serializeBlock(child)));
      return prefixLines(parts.join('\n\n'), '> ');
    }

    case 'alert': {
      const kind = String(node.attrs.kind || 'note').toUpperCase();
      const parts: string[] = [];
      node.forEach((child) => parts.push(serializeBlock(child)));
      return `> [!${kind}]\n${prefixLines(parts.join('\n\n'), '> ')}`;
    }

    case 'bullet_list': {
      const items: string[] = [];
      node.forEach((li) => {
        const parts: string[] = [];
        li.forEach((child) => parts.push(serializeBlock(child)));
        const first = parts[0] ?? '';
        const rest = parts.slice(1).map((p) => prefixLines(p, '  ')).join('\n');
        items.push(rest ? `- ${first}\n${rest}` : `- ${first}`);
      });
      return items.join('\n');
    }

    case 'ordered_list': {
      let num = Number(node.attrs.order) || 1;
      const items: string[] = [];
      node.forEach((li) => {
        const parts: string[] = [];
        li.forEach((child) => parts.push(serializeBlock(child)));
        const prefix = `${num}. `;
        const indent = ' '.repeat(prefix.length);
        const first = parts[0] ?? '';
        const rest = parts.slice(1).map((p) => prefixLines(p, indent)).join('\n');
        items.push(rest ? `${prefix}${first}\n${rest}` : `${prefix}${first}`);
        num++;
      });
      return items.join('\n');
    }

    case 'task_list': {
      const items: string[] = [];
      node.forEach((ti) => {
        const mark = ti.attrs.checked ? '[x]' : '[ ]';
        const parts: string[] = [];
        ti.forEach((child) => parts.push(serializeBlock(child)));
        const first = parts[0] ?? '';
        const rest = parts.slice(1).map((p) => prefixLines(p, '  ')).join('\n');
        items.push(rest ? `- ${mark} ${first}\n${rest}` : `- ${mark} ${first}`);
      });
      return items.join('\n');
    }

    case 'code_block': {
      const lang = String(node.attrs.language || '');
      const code = node.textContent;
      const fence = code.includes('```') ? '````' : '```';
      return `${fence}${lang}\n${code}\n${fence}`;
    }

    case 'mermaid_block': {
      const code = String(node.attrs.code || '');
      return `\`\`\`mermaid\n${code}\n\`\`\``;
    }

    case 'math_block': {
      const formula = String(node.attrs.formula || '');
      return `$$\n${formula}\n$$`;
    }

    case 'horizontal_rule':
      return '---';

    case 'toc':
      return '[TOC]';

    case 'table': {
      const headers: string[] = [];
      const alignments: TableAlign[] = [];
      const rows: string[][] = [];

      let rowIdx = 0;
      node.forEach((row) => {
        const cells: string[] = [];
        let colIdx = 0;
        row.forEach((cell) => {
          const cellParts: string[] = [];
          cell.forEach((p) => cellParts.push(serializeInline(p.content)));
          cells.push(cellParts.join(' <br> '));
          if (rowIdx === 0) {
            const a = cell.attrs.align;
            alignments[colIdx] =
              a === 'left' || a === 'center' || a === 'right' ? a : 'none';
          }
          colIdx++;
        });
        if (rowIdx === 0) {
          headers.push(...cells);
        } else {
          rows.push(cells);
        }
        rowIdx++;
      });

      if (headers.length === 0) return '';
      return serializeMarkdownTable({ headers, alignments, rows });
    }

    default:
      return node.textContent;
  }
}

export function serializeDocToMarkdown(doc: PMNode): string {
  const blocks: string[] = [];
  doc.forEach((child) => {
    blocks.push(serializeBlock(child));
  });
  return blocks.join('\n\n');
}
