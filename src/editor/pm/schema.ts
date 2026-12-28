import { Schema, type MarkSpec, type NodeSpec } from 'prosemirror-model';
import { tableNodes } from 'prosemirror-tables';

const tblNodes = tableNodes({
  tableGroup: 'block',
  cellContent: 'paragraph+',
  cellAttributes: {
    align: {
      default: null,
      getFromDOM(dom) {
        const align = (dom as HTMLElement).style.textAlign || dom.getAttribute('align');
        return align === 'left' || align === 'center' || align === 'right' ? align : null;
      },
      setDOMAttr(value, attrs) {
        if (value) {
          attrs.style = `${attrs.style ? `${attrs.style};` : ''}text-align:${value}`;
        }
      },
    },
  },
});

const nodes: Record<string, NodeSpec> = {
  doc: {
    content: 'front_matter? block+',
  },

  front_matter: {
    attrs: { content: { default: '' } },
    atom: true,
    isolating: true,
    selectable: true,
    parseDOM: [
      {
        tag: 'div[data-jot-frontmatter]',
        getAttrs: (dom) => ({
          content: (dom as HTMLElement).getAttribute('data-content') ?? '',
        }),
      },
    ],
    toDOM(node) {
      return [
        'div',
        { 'data-jot-frontmatter': 'true', 'data-content': node.attrs.content },
      ];
    },
  },

  paragraph: {
    content: 'inline*',
    group: 'block',
    parseDOM: [{ tag: 'p' }],
    toDOM() {
      return ['p', 0];
    },
  },

  heading: {
    attrs: { level: { default: 1 } },
    content: 'inline*',
    group: 'block',
    defining: true,
    parseDOM: [1, 2, 3, 4, 5, 6].map((level) => ({
      tag: `h${level}`,
      attrs: { level },
    })),
    toDOM(node) {
      return [`h${node.attrs.level}`, 0];
    },
  },

  blockquote: {
    content: 'block+',
    group: 'block',
    defining: true,
    parseDOM: [{ tag: 'blockquote' }],
    toDOM() {
      return ['blockquote', 0];
    },
  },

  alert: {
    attrs: { kind: { default: 'note' } },
    content: 'block+',
    group: 'block',
    defining: true,
    parseDOM: [
      {
        tag: 'div[data-jot-alert]',
        getAttrs: (dom) => ({
          kind: (dom as HTMLElement).getAttribute('data-jot-alert') || 'note',
        }),
      },
    ],
    toDOM(node) {
      const kind = String(node.attrs.kind || 'note');
      return [
        'div',
        {
          'data-jot-alert': kind,
          class: `pm-alert pm-alert--${kind}`,
        },
        0,
      ];
    },
  },

  bullet_list: {
    content: 'list_item+',
    group: 'block',
    parseDOM: [{ tag: 'ul:not([data-task-list])' }],
    toDOM() {
      return ['ul', 0];
    },
  },

  ordered_list: {
    attrs: { order: { default: 1 } },
    content: 'list_item+',
    group: 'block',
    parseDOM: [
      {
        tag: 'ol',
        getAttrs: (dom) => {
          const start = (dom as HTMLElement).getAttribute('start');
          return { order: start ? Number(start) || 1 : 1 };
        },
      },
    ],
    toDOM(node) {
      return node.attrs.order === 1 ? ['ol', 0] : ['ol', { start: node.attrs.order }, 0];
    },
  },

  list_item: {
    content: 'paragraph block*',
    defining: true,
    parseDOM: [{ tag: 'li:not([data-task-item])' }],
    toDOM() {
      return ['li', 0];
    },
  },

  task_list: {
    content: 'task_item+',
    group: 'block',
    parseDOM: [{ tag: 'ul[data-task-list]' }],
    toDOM() {
      return ['ul', { 'data-task-list': 'true', class: 'pm-task-list' }, 0];
    },
  },

  task_item: {
    attrs: { checked: { default: false } },
    content: 'paragraph block*',
    defining: true,
    parseDOM: [
      {
        tag: 'li[data-task-item]',
        getAttrs: (dom) => ({
          checked: (dom as HTMLElement).getAttribute('data-checked') === 'true',
        }),
      },
    ],
    toDOM(node) {
      return [
        'li',
        {
          'data-task-item': 'true',
          'data-checked': String(Boolean(node.attrs.checked)),
          class: node.attrs.checked ? 'pm-task-item pm-task-item--done' : 'pm-task-item',
        },
        0,
      ];
    },
  },

  code_block: {
    attrs: { language: { default: '' } },
    content: 'text*',
    marks: '',
    group: 'block',
    code: true,
    defining: true,
    isolating: true,
    parseDOM: [
      {
        tag: 'pre',
        preserveWhitespace: 'full',
        getAttrs: (dom) => {
          const codeEl = (dom as HTMLElement).querySelector('code');
          const cls = codeEl?.className ?? '';
          const m = cls.match(/language-([^\s]+)/);
          return { language: m ? m[1] : '' };
        },
      },
    ],
    toDOM(node) {
      return [
        'pre',
        ['code', { class: node.attrs.language ? `language-${node.attrs.language}` : '' }, 0],
      ];
    },
  },

  math_block: {
    attrs: { formula: { default: '' } },
    group: 'block',
    atom: true,
    selectable: true,
    parseDOM: [
      {
        tag: 'div[data-jot-math-block]',
        getAttrs: (dom) => ({
          formula: (dom as HTMLElement).getAttribute('data-formula') ?? '',
        }),
      },
    ],
    toDOM(node) {
      return [
        'div',
        { 'data-jot-math-block': 'true', 'data-formula': node.attrs.formula },
      ];
    },
  },

  mermaid_block: {
    attrs: { code: { default: '' } },
    group: 'block',
    atom: true,
    selectable: true,
    parseDOM: [
      {
        tag: 'div[data-jot-mermaid]',
        getAttrs: (dom) => ({
          code: (dom as HTMLElement).getAttribute('data-code') ?? '',
        }),
      },
    ],
    toDOM(node) {
      return [
        'div',
        { 'data-jot-mermaid': 'true', 'data-code': node.attrs.code },
      ];
    },
  },

  horizontal_rule: {
    group: 'block',
    atom: true,
    selectable: true,
    parseDOM: [{ tag: 'hr' }],
    toDOM() {
      return ['hr'];
    },
  },

  toc: {
    group: 'block',
    atom: true,
    selectable: true,
    parseDOM: [{ tag: 'div[data-jot-toc]' }],
    toDOM() {
      return ['div', { 'data-jot-toc': 'true' }];
    },
  },

  ...tblNodes,

  text: {
    group: 'inline',
  },

  hard_break: {
    inline: true,
    group: 'inline',
    selectable: false,
    parseDOM: [{ tag: 'br' }],
    toDOM() {
      return ['br'];
    },
  },

  image: {
    inline: true,
    group: 'inline',
    attrs: {
      src: { default: '' },
      alt: { default: '' },
      title: { default: null },
      width: { default: null },
    },
    draggable: true,
    parseDOM: [
      {
        tag: 'img[src]',
        getAttrs: (dom) => {
          const el = dom as HTMLImageElement;
          return {
            src: el.getAttribute('src') ?? '',
            alt: el.getAttribute('alt') ?? '',
            title: el.getAttribute('title'),
            width: el.getAttribute('data-width'),
          };
        },
      },
    ],
    toDOM(node) {
      const attrs: Record<string, string> = {
        src: node.attrs.src,
        alt: node.attrs.alt || '',
      };
      if (node.attrs.title) attrs.title = node.attrs.title;
      if (node.attrs.width) attrs['data-width'] = String(node.attrs.width);
      return ['img', attrs];
    },
  },

  inline_math: {
    inline: true,
    group: 'inline',
    atom: true,
    attrs: { formula: { default: '' } },
    parseDOM: [
      {
        tag: 'span[data-jot-inline-math]',
        getAttrs: (dom) => ({
          formula: (dom as HTMLElement).getAttribute('data-formula') ?? '',
        }),
      },
    ],
    toDOM(node) {
      return [
        'span',
        { 'data-jot-inline-math': 'true', 'data-formula': node.attrs.formula },
      ];
    },
  },
};

const marks: Record<string, MarkSpec> = {
  link: {
    attrs: {
      href: { default: '' },
      title: { default: null },
    },
    inclusive: false,
    parseDOM: [
      {
        tag: 'a[href]',
        getAttrs: (dom) => {
          const el = dom as HTMLAnchorElement;
          return {
            href: el.getAttribute('href') ?? '',
            title: el.getAttribute('title'),
          };
        },
      },
    ],
    toDOM(mark) {
      const attrs: Record<string, string> = {
        href: mark.attrs.href,
        class: 'pm-link',
      };
      if (mark.attrs.title) attrs.title = mark.attrs.title;
      return ['a', attrs, 0];
    },
  },

  strong: {
    parseDOM: [
      { tag: 'strong' },
      {
        tag: 'b',
        getAttrs: (dom) =>
          (dom as HTMLElement).style.fontWeight !== 'normal' && null,
      },
    ],
    toDOM() {
      return ['strong', 0];
    },
  },

  em: {
    parseDOM: [{ tag: 'i' }, { tag: 'em' }],
    toDOM() {
      return ['em', 0];
    },
  },

  strike: {
    parseDOM: [{ tag: 's' }, { tag: 'del' }, { tag: 'strike' }],
    toDOM() {
      return ['del', 0];
    },
  },

  highlight: {
    parseDOM: [{ tag: 'mark' }],
    toDOM() {
      return ['mark', 0];
    },
  },

  underline: {
    parseDOM: [{ tag: 'u' }],
    toDOM() {
      return ['u', 0];
    },
  },

  sup: {
    parseDOM: [{ tag: 'sup' }],
    toDOM() {
      return ['sup', 0];
    },
  },

  sub: {
    parseDOM: [{ tag: 'sub' }],
    toDOM() {
      return ['sub', 0];
    },
  },

  code: {
    excludes: '_',
    inclusive: false,
    parseDOM: [{ tag: 'code' }],
    toDOM() {
      return ['code', 0];
    },
  },
};

export const jotSchema = new Schema({ nodes, marks });
