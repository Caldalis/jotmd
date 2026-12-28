import React, { useEffect, useImperativeHandle, useRef, useState } from 'react';
import { EditorState as PMState, TextSelection } from 'prosemirror-state';
import { EditorView as PMView } from 'prosemirror-view';
import { history as pmHistory } from 'prosemirror-history';
import { dropCursor as pmDropCursor } from 'prosemirror-dropcursor';
import { gapCursor as pmGapCursor } from 'prosemirror-gapcursor';
import { columnResizing, isInTable, tableEditing } from 'prosemirror-tables';
import { Compartment, EditorState as CMState } from '@codemirror/state';
import {
  EditorView as CMView,
  drawSelection,
  keymap as cmKeymap,
  lineNumbers,
} from '@codemirror/view';
import { defaultKeymap, history as cmHistory, historyKeymap } from '@codemirror/commands';
import { markdown, markdownLanguage } from '@codemirror/lang-markdown';
import { languages } from '@codemirror/language-data';
import {
  SearchQuery,
  findNext,
  findPrevious,
  replaceAll,
  replaceNext,
  search,
  setSearchQuery,
} from '@codemirror/search';
import { syntaxHighlighting } from '@codemirror/language';
import { jotHighlightStyle } from '@/editor/livePreview';
import { jotSchema } from '@/editor/pm/schema';
import { parseMarkdownToDoc, serializeDocToMarkdown } from '@/editor/pm/markdownCodec';
import { createNodeViews } from '@/editor/pm/nodeViews';
import {
  buildDecorationsPlugin,
  buildInteractionPlugin,
  buildPMSearchPlugin,
  buildMarkdownInputRules,
  buildEditorKeymap,
  decoOptionsKey,
  pmReplaceAll,
  pmReplaceCurrent,
  pmStepSearch,
  setPMSearchQuery,
  type PMSearchQuery,
} from '@/editor/pm/plugins';
import * as pmCmd from '@/editor/pm/commands';
import * as cmCmd from '@/editor/commands';
import { hostBridge } from '@/services/hostBridge';

export interface MarkdownEditorHandle {
  focus: () => void;
  scrollToLine: (line: number) => void;
  scrollToOffset: (offset: number) => void;
  insertText: (text: string) => void;
  deleteSlashRange: (from: number) => void;
  getSelectedMarkdown: () => string;
  execEditorCommand: (commandId: string) => boolean;
  searchUpdate: (query: PMSearchQuery) => number;
  searchNext: () => void;
  searchPrev: () => void;
  searchReplace: () => void;
  searchReplaceAll: () => void;
  searchClear: () => void;
}

interface MarkdownEditorProps {
  docId: string;
  value: string;
  docPath: string | null;
  sourceMode: boolean;
  readOnly: boolean;
  focusMode: boolean;
  typewriterMode: boolean;
  autoNumbering: boolean;
  showCodeLineNumbers: boolean;
  wrapLongLines: boolean;
  autoPairBrackets: boolean;
  autoPairMarkdown: boolean;
  indentFirstLine: boolean;
  spellCheck: boolean;
  isDark: boolean;
  assetsFolder: string;
  onChange: (nextValue: string) => void;
  onCursorChange: (info: {
    line: number;
    col: number;
    selectionWords: number;
    selectionChars: number;
  }) => void;
  onSlashTrigger?: (pos: { x: number; y: number; from: number; query: string } | null) => void;
  onContextMenu?: (pos: { x: number; y: number }) => void;
  onToast?: (msg: string) => void;
}

function countWordsQuick(str: string): number {
  const cjk = (str.match(/[\u4e00-\u9fff\u3400-\u4dbf\u3040-\u30ff\uac00-\ud7af]/g) ?? []).length;
  const latin = str
    .replace(/[\u4e00-\u9fff\u3400-\u4dbf\u3040-\u30ff\uac00-\ud7af]/g, ' ')
    .trim()
    .split(/\s+/)
    .filter(Boolean).length;
  return cjk + latin;
}

export const MarkdownEditor = React.forwardRef<MarkdownEditorHandle, MarkdownEditorProps>(
  function MarkdownEditor(props, ref) {
    const scrollRef = useRef<HTMLDivElement | null>(null);
    const pmHostRef = useRef<HTMLDivElement | null>(null);
    const cmHostRef = useRef<HTMLDivElement | null>(null);

    const pmViewRef = useRef<PMView | null>(null);
    const cmViewRef = useRef<CMView | null>(null);

    const lastDocIdRef = useRef<string>(props.docId);
    const lastSerializedRef = useRef<string>(props.value);
    const serializeTimerRef = useRef<number | null>(null);

    const propsRef = useRef(props);
    propsRef.current = props;

    // Floating Table & Link Toolbars state (in WYSIWYG mode)
    const [tableBarPos, setTableBarPos] = useState<{ top: number; left: number } | null>(null);
    const [linkBar, setLinkBar] = useState<{
      top: number;
      left: number;
      href: string;
      from: number;
      to: number;
    } | null>(null);

    // CodeMirror compartments for Source Mode
    const cmReadOnlyComp = useRef(new Compartment());
    const cmWrapComp = useRef(new Compartment());

    const handleImageFile = async (file: File) => {
      const ext = (file.type.split('/')[1] || file.name.split('.').pop() || 'png').replace(
        'jpeg',
        'jpg',
      );
      const reader = new FileReader();
      reader.onload = async () => {
        const dataUrl = String(reader.result || '');
        try {
          const savedPath = await hostBridge.savePastedImage(
            propsRef.current.docPath,
            propsRef.current.assetsFolder,
            dataUrl,
            ext,
          );
          const alt = file.name ? file.name.replace(/\.[^.]+$/, '') : 'image';
          if (propsRef.current.sourceMode && cmViewRef.current) {
            cmCmd.insertImageMarkdown(cmViewRef.current, savedPath, alt);
          } else if (pmViewRef.current) {
            pmCmd.pmInsertImage(pmViewRef.current, savedPath, alt);
          }
          propsRef.current.onToast?.(`Inserted image ${alt}`);
        } catch (err) {
          propsRef.current.onToast?.(`Image paste failed: ${String(err)}`);
        }
      };
      reader.readAsDataURL(file);
    };

    const updateFloatingOverlays = (view: PMView) => {
      const state = view.state;
      // 1. Table toolbar
      if (isInTable(state)) {
        const domAt = view.domAtPos(state.selection.from);
        const el =
          domAt.node instanceof HTMLElement ? domAt.node : domAt.node.parentElement;
        const tableEl = el?.closest('table');
        if (tableEl) {
          const r = tableEl.getBoundingClientRect();
          setTableBarPos({
            top: Math.max(46, r.top - 36),
            left: Math.max(16, r.left),
          });
        } else {
          setTableBarPos(null);
        }
      } else {
        setTableBarPos(null);
      }

      // 2. Link popover when cursor is inside a link
      const { $from } = state.selection;
      const linkMark =
        $from.marks().find((m) => m.type === jotSchema.marks.link) ??
        ($from.nodeAfter?.marks.find((m) => m.type === jotSchema.marks.link));
      if (linkMark && state.selection.empty) {
        let start = $from.pos;
        let end = $from.pos;
        const parentStart = $from.start();
        $from.parent.forEach((child, offset) => {
          const cFrom = parentStart + offset;
          const cTo = cFrom + child.nodeSize;
          if (
            cFrom <= $from.pos &&
            cTo >= $from.pos &&
            child.marks.some((m) => m.type === jotSchema.marks.link && m.attrs.href === linkMark.attrs.href)
          ) {
            start = cFrom;
            end = cTo;
          }
        });
        try {
          const coords = view.coordsAtPos($from.pos);
          setLinkBar({
            top: Math.min(window.innerHeight - 52, coords.bottom + 6),
            left: Math.max(16, Math.min(coords.left, window.innerWidth - 360)),
            href: String(linkMark.attrs.href || ''),
            from: start,
            to: end,
          });
        } catch {
          setLinkBar(null);
        }
      } else {
        setLinkBar(null);
      }
    };

    const estimateLineNumber = (view: PMView): { line: number; col: number } => {
      const { $head } = view.state.selection;
      let blockIdx = 0;
      if ($head.depth >= 1) {
        blockIdx = $head.index(0);
      }
      // Approximate source line for Outline active heading tracking
      let line = 1;
      for (let i = 0; i < blockIdx; i++) {
        const child = view.state.doc.child(i);
        const mdChunk = serializeDocToMarkdown(
          jotSchema.nodes.doc.create(null, [child]),
        );
        line += mdChunk.split('\n').length + 1;
      }
      return { line, col: $head.parentOffset + 1 };
    };

    // Mount / unmount ProseMirror WYSIWYG vs CodeMirror 6 Source Mode
    useEffect(() => {
      setTableBarPos(null);
      setLinkBar(null);
      propsRef.current.onSlashTrigger?.(null);

      if (!props.sourceMode) {
        const host = pmHostRef.current;
        if (!host) return;

        const doc = parseMarkdownToDoc(propsRef.current.value);
        const state = PMState.create({
          doc,
          plugins: [
            pmHistory(),
            buildMarkdownInputRules(),
            ...buildEditorKeymap(),
            pmDropCursor({ color: 'var(--accent-color)', width: 2 }),
            pmGapCursor(),
            columnResizing(),
            tableEditing(),
            buildDecorationsPlugin({
              focusMode: propsRef.current.focusMode,
              autoNumbering: propsRef.current.autoNumbering,
            }),
            buildPMSearchPlugin(),
            buildInteractionPlugin(),
          ],
        });

        const view = new PMView(host, {
          state,
          editable: () => !propsRef.current.readOnly,
          attributes: {
            class: 'ProseMirror jot-pm-doc',
            spellcheck: propsRef.current.spellCheck ? 'true' : 'false',
          },
          nodeViews: createNodeViews({
            getIsDark: () => propsRef.current.isDark,
            getDocPath: () => propsRef.current.docPath,
            getShowCodeLineNumbers: () => propsRef.current.showCodeLineNumbers,
            getWrapLongLines: () => propsRef.current.wrapLongLines,
          }),
          dispatchTransaction(tr) {
            const nextState = view.state.apply(tr);
            view.updateState(nextState);

            if (tr.docChanged) {
              if (serializeTimerRef.current) window.clearTimeout(serializeTimerRef.current);
              serializeTimerRef.current = window.setTimeout(() => {
                const md = serializeDocToMarkdown(view.state.doc);
                lastSerializedRef.current = md;
                propsRef.current.onChange(md);
              }, 80);
            }

            if (tr.selectionSet || tr.docChanged) {
              const sel = nextState.selection;
              const selectedText = sel.empty
                ? ''
                : nextState.doc.textBetween(sel.from, sel.to, ' ');
              const { line, col } = estimateLineNumber(view);
              propsRef.current.onCursorChange({
                line,
                col,
                selectionWords: selectedText ? countWordsQuick(selectedText) : 0,
                selectionChars: selectedText.length,
              });

              updateFloatingOverlays(view);

              // Typewriter mode smooth vertical centering
              if (propsRef.current.typewriterMode && scrollRef.current) {
                requestAnimationFrame(() => {
                  try {
                    const coords = view.coordsAtPos(sel.head);
                    const scroller = scrollRef.current;
                    if (!scroller) return;
                    const rect = scroller.getBoundingClientRect();
                    const targetY = rect.top + rect.height * 0.45;
                    const delta = coords.top - targetY;
                    if (Math.abs(delta) > 10) {
                      scroller.scrollTop += delta;
                    }
                  } catch {
                    // ignore
                  }
                });
              }

              // Slash Command detection
              if (propsRef.current.onSlashTrigger && sel.empty) {
                const { $from } = sel;
                if ($from.parent.isTextblock && $from.parent.type !== jotSchema.nodes.code_block) {
                  const before = $from.parent.textBetween(0, $from.parentOffset);
                  const m = before.match(/(?:^|\s)\/([a-zA-Z0-9_\u4e00-\u9fff-]*)$/);
                  if (m) {
                    const slashStart = sel.from - m[1].length - 1;
                    try {
                      const coords = view.coordsAtPos(sel.from);
                      propsRef.current.onSlashTrigger({
                        x: coords.left,
                        y: coords.bottom + 6,
                        from: slashStart,
                        query: m[1],
                      });
                    } catch {
                      propsRef.current.onSlashTrigger(null);
                    }
                  } else {
                    propsRef.current.onSlashTrigger(null);
                  }
                } else {
                  propsRef.current.onSlashTrigger(null);
                }
              }
            }
          },
          handleDOMEvents: {
            paste(_view, event) {
              const items = event.clipboardData?.items;
              if (items) {
                for (const item of Array.from(items)) {
                  if (item.type.startsWith('image/')) {
                    const f = item.getAsFile();
                    if (f) {
                      event.preventDefault();
                      void handleImageFile(f);
                      return true;
                    }
                  }
                }
              }
              return false;
            },
            drop(_view, event) {
              const files = event.dataTransfer?.files;
              if (files && files.length > 0) {
                const img = Array.from(files).find((f) => f.type.startsWith('image/'));
                if (img) {
                  event.preventDefault();
                  void handleImageFile(img);
                  return true;
                }
              }
              return false;
            },
            contextmenu(_view, event) {
              if (propsRef.current.onContextMenu) {
                event.preventDefault();
                propsRef.current.onContextMenu({ x: event.clientX, y: event.clientY });
                return true;
              }
              return false;
            },
          },
        });

        pmViewRef.current = view;
        lastDocIdRef.current = propsRef.current.docId;
        lastSerializedRef.current = propsRef.current.value;

        return () => {
          if (serializeTimerRef.current) {
            window.clearTimeout(serializeTimerRef.current);
            const md = serializeDocToMarkdown(view.state.doc);
            if (md !== lastSerializedRef.current) {
              lastSerializedRef.current = md;
              propsRef.current.onChange(md);
            }
          }
          view.destroy();
          pmViewRef.current = null;
        };
      } else {
        // Source Code Mode: pure CodeMirror 6 monospace Markdown editor
        const host = cmHostRef.current;
        if (!host) return;

        const cm = new CMView({
          state: CMState.create({
            doc: propsRef.current.value,
            extensions: [
              cmHistory(),
              drawSelection(),
              lineNumbers(),
              search({ top: false }),
              markdown({ base: markdownLanguage, codeLanguages: languages }),
              syntaxHighlighting(jotHighlightStyle),
              cmKeymap.of([...defaultKeymap, ...historyKeymap]),
              cmReadOnlyComp.current.of(CMState.readOnly.of(propsRef.current.readOnly)),
              cmWrapComp.current.of(
                propsRef.current.wrapLongLines ? CMView.lineWrapping : [],
              ),
              CMView.updateListener.of((update) => {
                if (update.docChanged) {
                  const txt = update.state.doc.toString();
                  lastSerializedRef.current = txt;
                  propsRef.current.onChange(txt);
                }
                if (update.selectionSet || update.docChanged) {
                  const sel = update.state.selection.main;
                  const lineObj = update.state.doc.lineAt(sel.head);
                  const selectedText = sel.empty
                    ? ''
                    : update.state.sliceDoc(sel.from, sel.to);
                  propsRef.current.onCursorChange({
                    line: lineObj.number,
                    col: sel.head - lineObj.from + 1,
                    selectionWords: selectedText ? countWordsQuick(selectedText) : 0,
                    selectionChars: selectedText.length,
                  });
                }
              }),
              CMView.domEventHandlers({
                contextmenu(event) {
                  if (propsRef.current.onContextMenu) {
                    event.preventDefault();
                    propsRef.current.onContextMenu({ x: event.clientX, y: event.clientY });
                    return true;
                  }
                  return false;
                },
              }),
            ],
          }),
          parent: host,
        });

        cmViewRef.current = cm;
        lastDocIdRef.current = propsRef.current.docId;
        lastSerializedRef.current = propsRef.current.value;

        return () => {
          cm.destroy();
          cmViewRef.current = null;
        };
      }
      // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [props.sourceMode]);

    // Sync document switches & external edits (tab change, snapshot restore, split sync)
    useEffect(() => {
      const switched = lastDocIdRef.current !== props.docId;
      if (!switched && props.value === lastSerializedRef.current) return;
      lastDocIdRef.current = props.docId;
      lastSerializedRef.current = props.value;

      if (!props.sourceMode && pmViewRef.current) {
        const view = pmViewRef.current;
        const nextDoc = parseMarkdownToDoc(props.value);
        const nextState = PMState.create({
          doc: nextDoc,
          plugins: view.state.plugins,
        });
        view.updateState(nextState);
        if (switched && scrollRef.current) scrollRef.current.scrollTop = 0;
      } else if (props.sourceMode && cmViewRef.current) {
        const cm = cmViewRef.current;
        const cur = cm.state.doc.toString();
        if (cur !== props.value) {
          cm.dispatch({
            changes: { from: 0, to: cur.length, insert: props.value },
            selection: switched ? { anchor: 0 } : undefined,
          });
        }
        if (switched) cm.scrollDOM.scrollTop = 0;
      }
    }, [props.docId, props.value, props.sourceMode]);

    // Sync reactive options (focusMode, autoNumbering, readOnly, spellCheck, wrap)
    useEffect(() => {
      if (!props.sourceMode && pmViewRef.current) {
        const view = pmViewRef.current;
        view.setProps({
          editable: () => !props.readOnly,
          attributes: {
            class: 'ProseMirror jot-pm-doc',
            spellcheck: props.spellCheck ? 'true' : 'false',
          },
        });
        view.dispatch(
          view.state.tr.setMeta(decoOptionsKey, {
            focusMode: props.focusMode,
            autoNumbering: props.autoNumbering,
          }),
        );
      } else if (props.sourceMode && cmViewRef.current) {
        cmViewRef.current.dispatch({
          effects: [
            cmReadOnlyComp.current.reconfigure(CMState.readOnly.of(props.readOnly)),
            cmWrapComp.current.reconfigure(props.wrapLongLines ? CMView.lineWrapping : []),
          ],
        });
      }
    }, [
      props.sourceMode,
      props.focusMode,
      props.autoNumbering,
      props.readOnly,
      props.spellCheck,
      props.wrapLongLines,
    ]);

    // Clicking empty area below document content smoothly focuses/creates trailing paragraph
    const handleScrollContainerMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
      if (props.sourceMode) return;
      const view = pmViewRef.current;
      if (!view) return;
      if (e.target !== scrollRef.current && e.target !== pmHostRef.current) return;
      const pmRect = view.dom.getBoundingClientRect();
      if (e.clientY >= pmRect.bottom - 12) {
        e.preventDefault();
        const doc = view.state.doc;
        const last = doc.lastChild;
        if (last && last.type === jotSchema.nodes.paragraph) {
          const endPos = doc.content.size - 1;
          view.dispatch(
            view.state.tr.setSelection(TextSelection.create(doc, endPos)),
          );
        } else {
          const endPos = doc.content.size;
          const tr = view.state.tr.insert(endPos, jotSchema.nodes.paragraph.create());
          tr.setSelection(TextSelection.create(tr.doc, endPos + 1));
          view.dispatch(tr);
        }
        view.focus();
      }
    };

    useImperativeHandle(ref, () => ({
      focus() {
        if (propsRef.current.sourceMode) cmViewRef.current?.focus();
        else pmViewRef.current?.focus();
      },
      scrollToLine(lineNum: number) {
        if (propsRef.current.sourceMode && cmViewRef.current) {
          const cm = cmViewRef.current;
          const clamped = Math.max(1, Math.min(lineNum, cm.state.doc.lines));
          const l = cm.state.doc.line(clamped);
          cm.dispatch({
            selection: { anchor: l.from },
            effects: CMView.scrollIntoView(l.from, { y: 'start', yMargin: 56 }),
          });
          cm.focus();
          return;
        }
        const view = pmViewRef.current;
        if (!view) return;
        // Map target markdown line to corresponding top-level ProseMirror node
        const mdLines = propsRef.current.value.split('\n');
        const targetText = (mdLines[lineNum - 1] ?? '').replace(/^#+\s+/, '').trim();
        let bestPos = 1;
        let runningLine = 1;
        view.state.doc.forEach((child, offset) => {
          if (targetText && child.textContent.trim() === targetText) {
            bestPos = offset + 1;
          } else if (runningLine <= lineNum) {
            bestPos = offset + 1;
          }
          const chunk = serializeDocToMarkdown(jotSchema.nodes.doc.create(null, [child]));
          runningLine += chunk.split('\n').length + 1;
        });
        const pos = Math.max(1, Math.min(bestPos, view.state.doc.content.size));
        const tr = view.state.tr.setSelection(TextSelection.near(view.state.doc.resolve(pos)));
        view.dispatch(tr.scrollIntoView());
        try {
          const domInfo = view.domAtPos(pos);
          const el =
            domInfo.node instanceof HTMLElement ? domInfo.node : domInfo.node.parentElement;
          el?.scrollIntoView({ behavior: 'smooth', block: 'start' });
        } catch {
          // ignore
        }
        view.focus();
      },
      scrollToOffset(offset: number) {
        if (propsRef.current.sourceMode && cmViewRef.current) {
          const cm = cmViewRef.current;
          const pos = Math.max(0, Math.min(offset, cm.state.doc.length));
          cm.dispatch({
            selection: { anchor: pos },
            effects: CMView.scrollIntoView(pos, { y: 'center' }),
          });
          cm.focus();
          return;
        }
        const before = propsRef.current.value.slice(0, offset);
        const lineNum = before.split('\n').length;
        // Delegate to scrollToLine
        const view = pmViewRef.current;
        if (!view) return;
        const mdLines = propsRef.current.value.split('\n');
        const targetLine = (mdLines[lineNum - 1] ?? '').trim();
        let targetPos = 1;
        view.state.doc.descendants((node, pos) => {
          if (targetLine && node.isTextblock && targetLine.includes(node.textContent.trim()) && node.textContent.trim().length > 2) {
            targetPos = pos + 1;
            return false;
          }
        });
        view.dispatch(
          view.state.tr
            .setSelection(TextSelection.near(view.state.doc.resolve(targetPos)))
            .scrollIntoView(),
        );
        view.focus();
      },
      insertText(text: string) {
        if (propsRef.current.sourceMode && cmViewRef.current) {
          const cm = cmViewRef.current;
          const sel = cm.state.selection.main;
          cm.dispatch({
            changes: { from: sel.from, to: sel.to, insert: text },
            selection: { anchor: sel.from + text.length },
          });
          cm.focus();
        } else if (pmViewRef.current) {
          const view = pmViewRef.current;
          view.dispatch(view.state.tr.insertText(text));
          view.focus();
        }
      },
      deleteSlashRange(from: number) {
        const view = pmViewRef.current;
        if (!view) return;
        const to = view.state.selection.from;
        if (from >= 0 && to >= from) {
          view.dispatch(view.state.tr.delete(from, to));
        }
      },
      getSelectedMarkdown(): string {
        if (propsRef.current.sourceMode && cmViewRef.current) {
          const cm = cmViewRef.current;
          const sel = cm.state.selection.main;
          return sel.empty ? cm.state.doc.toString() : cm.state.sliceDoc(sel.from, sel.to);
        }
        const view = pmViewRef.current;
        if (!view) return propsRef.current.value;
        const sel = view.state.selection;
        if (sel.empty) return serializeDocToMarkdown(view.state.doc);
        const slice = sel.content();
        const tmp = jotSchema.nodes.doc.createAndFill(null, slice.content);
        return tmp ? serializeDocToMarkdown(tmp) : view.state.doc.textBetween(sel.from, sel.to, '\n');
      },
      execEditorCommand(commandId: string): boolean {
        if (propsRef.current.sourceMode && cmViewRef.current) {
          const cm = cmViewRef.current;
          switch (commandId) {
            case 'paragraph.heading1': cmCmd.setHeadingLevel(cm, 1); return true;
            case 'paragraph.heading2': cmCmd.setHeadingLevel(cm, 2); return true;
            case 'paragraph.heading3': cmCmd.setHeadingLevel(cm, 3); return true;
            case 'paragraph.heading4': cmCmd.setHeadingLevel(cm, 4); return true;
            case 'paragraph.heading5': cmCmd.setHeadingLevel(cm, 5); return true;
            case 'paragraph.heading6': cmCmd.setHeadingLevel(cm, 6); return true;
            case 'paragraph.paragraph': cmCmd.setHeadingLevel(cm, 0); return true;
            case 'paragraph.table': cmCmd.insertTable(cm); return true;
            case 'paragraph.codeFence': cmCmd.insertCodeFence(cm); return true;
            case 'paragraph.mathBlock': cmCmd.insertMathBlock(cm); return true;
            case 'paragraph.mermaid': cmCmd.insertMermaidDiagram(cm); return true;
            case 'paragraph.quote': cmCmd.toggleLinePrefix(cm, 'quote'); return true;
            case 'paragraph.alertNote': cmCmd.insertAlertBlock(cm, 'NOTE'); return true;
            case 'paragraph.alertTip': cmCmd.insertAlertBlock(cm, 'TIP'); return true;
            case 'paragraph.alertImportant': cmCmd.insertAlertBlock(cm, 'IMPORTANT'); return true;
            case 'paragraph.alertWarning': cmCmd.insertAlertBlock(cm, 'WARNING'); return true;
            case 'paragraph.alertCaution': cmCmd.insertAlertBlock(cm, 'CAUTION'); return true;
            case 'paragraph.orderedList': cmCmd.toggleLinePrefix(cm, 'ol'); return true;
            case 'paragraph.unorderedList': cmCmd.toggleLinePrefix(cm, 'ul'); return true;
            case 'paragraph.taskList': cmCmd.toggleLinePrefix(cm, 'task'); return true;
            case 'paragraph.hr': cmCmd.insertHorizontalRule(cm); return true;
            case 'paragraph.toc': cmCmd.insertToc(cm); return true;
            case 'paragraph.frontMatter': cmCmd.insertFrontMatter(cm); return true;
            case 'format.strong': cmCmd.toggleInlineWrap(cm, '**', '**', 'bold'); return true;
            case 'format.emphasis': cmCmd.toggleInlineWrap(cm, '*', '*', 'italic'); return true;
            case 'format.underline': cmCmd.toggleInlineWrap(cm, '<u>', '</u>', 'underline'); return true;
            case 'format.code': cmCmd.toggleInlineWrap(cm, '`', '`', 'code'); return true;
            case 'format.inlineMath': cmCmd.toggleInlineWrap(cm, '$', '$', 'x^2'); return true;
            case 'format.strike': cmCmd.toggleInlineWrap(cm, '~~', '~~', 'strike'); return true;
            case 'format.highlight': cmCmd.toggleInlineWrap(cm, '==', '==', 'highlight'); return true;
            case 'format.superscript': cmCmd.toggleInlineWrap(cm, '^', '^', '2'); return true;
            case 'format.subscript': cmCmd.toggleInlineWrap(cm, '~', '~', '2'); return true;
            case 'format.hyperlink': cmCmd.insertHyperlink(cm); return true;
            case 'format.image': cmCmd.insertImageMarkdown(cm); return true;
            case 'format.clear': cmCmd.clearFormat(cm); return true;
            case 'edit.moveUp': cmCmd.moveLine(cm, -1); return true;
            case 'edit.moveDown': cmCmd.moveLine(cm, 1); return true;
            case 'edit.cjkSpacing': cmCmd.addCjkSpacing(cm); return true;
            default: return false;
          }
        }

        const view = pmViewRef.current;
        if (!view) return false;
        switch (commandId) {
          case 'paragraph.heading1': pmCmd.pmSetHeading(view, 1); return true;
          case 'paragraph.heading2': pmCmd.pmSetHeading(view, 2); return true;
          case 'paragraph.heading3': pmCmd.pmSetHeading(view, 3); return true;
          case 'paragraph.heading4': pmCmd.pmSetHeading(view, 4); return true;
          case 'paragraph.heading5': pmCmd.pmSetHeading(view, 5); return true;
          case 'paragraph.heading6': pmCmd.pmSetHeading(view, 6); return true;
          case 'paragraph.paragraph': pmCmd.pmSetHeading(view, 0); return true;
          case 'paragraph.increaseHeading': pmCmd.pmAdjustHeading(view, 1); return true;
          case 'paragraph.decreaseHeading': pmCmd.pmAdjustHeading(view, -1); return true;
          case 'paragraph.table': pmCmd.pmInsertTable(view); return true;
          case 'paragraph.codeFence': pmCmd.pmInsertCodeFence(view); return true;
          case 'paragraph.mathBlock': pmCmd.pmInsertMathBlock(view); return true;
          case 'paragraph.mermaid': pmCmd.pmInsertMermaid(view); return true;
          case 'paragraph.quote': pmCmd.pmToggleQuote(view); return true;
          case 'paragraph.alertNote': pmCmd.pmInsertAlert(view, 'note'); return true;
          case 'paragraph.alertTip': pmCmd.pmInsertAlert(view, 'tip'); return true;
          case 'paragraph.alertImportant': pmCmd.pmInsertAlert(view, 'important'); return true;
          case 'paragraph.alertWarning': pmCmd.pmInsertAlert(view, 'warning'); return true;
          case 'paragraph.alertCaution': pmCmd.pmInsertAlert(view, 'caution'); return true;
          case 'paragraph.orderedList': pmCmd.pmToggleList(view, 'ol'); return true;
          case 'paragraph.unorderedList': pmCmd.pmToggleList(view, 'ul'); return true;
          case 'paragraph.taskList': pmCmd.pmToggleList(view, 'task'); return true;
          case 'paragraph.hr': pmCmd.pmInsertHorizontalRule(view); return true;
          case 'paragraph.toc': pmCmd.pmInsertToc(view); return true;
          case 'paragraph.frontMatter': pmCmd.pmInsertFrontMatter(view); return true;
          case 'format.strong': pmCmd.pmToggleMark(view, 'strong'); return true;
          case 'format.emphasis': pmCmd.pmToggleMark(view, 'em'); return true;
          case 'format.underline': pmCmd.pmToggleMark(view, 'underline'); return true;
          case 'format.code': pmCmd.pmToggleMark(view, 'code'); return true;
          case 'format.inlineMath': pmCmd.pmInsertInlineMath(view); return true;
          case 'format.strike': pmCmd.pmToggleMark(view, 'strike'); return true;
          case 'format.highlight': pmCmd.pmToggleMark(view, 'highlight'); return true;
          case 'format.superscript': pmCmd.pmToggleMark(view, 'sup'); return true;
          case 'format.subscript': pmCmd.pmToggleMark(view, 'sub'); return true;
          case 'format.hyperlink': pmCmd.pmInsertHyperlink(view); return true;
          case 'format.image': pmCmd.pmInsertImage(view); return true;
          case 'format.clear': pmCmd.pmClearFormat(view); return true;
          case 'edit.moveUp': pmCmd.pmMoveTopBlock(view, -1); return true;
          case 'edit.moveDown': pmCmd.pmMoveTopBlock(view, 1); return true;
          case 'edit.cjkSpacing': pmCmd.pmAddCjkSpacing(view); return true;
          default: return false;
        }
      },
      searchUpdate(q: PMSearchQuery): number {
        if (propsRef.current.sourceMode && cmViewRef.current) {
          const cm = cmViewRef.current;
          const sq = new SearchQuery(q);
          cm.dispatch({ effects: setSearchQuery.of(sq) });
          if (!q.search) return 0;
          try {
            const cur = sq.getCursor(cm.state.doc);
            let n = 0;
            while (!cur.next().done && n < 9999) n++;
            return n;
          } catch {
            return 0;
          }
        }
        if (pmViewRef.current) {
          return setPMSearchQuery(pmViewRef.current, q);
        }
        return 0;
      },
      searchNext() {
        if (propsRef.current.sourceMode && cmViewRef.current) findNext(cmViewRef.current);
        else if (pmViewRef.current) pmStepSearch(pmViewRef.current, 1);
      },
      searchPrev() {
        if (propsRef.current.sourceMode && cmViewRef.current) findPrevious(cmViewRef.current);
        else if (pmViewRef.current) pmStepSearch(pmViewRef.current, -1);
      },
      searchReplace() {
        if (propsRef.current.sourceMode && cmViewRef.current) replaceNext(cmViewRef.current);
        else if (pmViewRef.current) pmReplaceCurrent(pmViewRef.current);
      },
      searchReplaceAll() {
        if (propsRef.current.sourceMode && cmViewRef.current) replaceAll(cmViewRef.current);
        else if (pmViewRef.current) pmReplaceAll(pmViewRef.current);
      },
      searchClear() {
        if (propsRef.current.sourceMode && cmViewRef.current) {
          cmViewRef.current.dispatch({
            effects: setSearchQuery.of(new SearchQuery({ search: '' })),
          });
        } else if (pmViewRef.current) {
          setPMSearchQuery(pmViewRef.current, {
            search: '',
            replace: '',
            caseSensitive: false,
            regexp: false,
            wholeWord: false,
          });
        }
      },
    }));

    const classes = [
      'jot-editor-host',
      props.sourceMode ? 'jot-source-mode' : 'jot-wysiwyg-mode',
      props.focusMode ? 'jot-focus-mode' : '',
      props.indentFirstLine ? 'jot-indent-first' : '',
    ]
      .filter(Boolean)
      .join(' ');

    return (
      <div className={classes}>
        {!props.sourceMode ? (
          <div
            ref={scrollRef}
            className="pm-scroll-container"
            onMouseDown={handleScrollContainerMouseDown}
          >
            <div ref={pmHostRef} className="pm-mount-host" />
          </div>
        ) : (
          <div ref={cmHostRef} className="cm-source-host" />
        )}

        {/* Floating Table Toolbar */}
        {!props.sourceMode && tableBarPos && pmViewRef.current && (
          <div
            className="pm-floating-bar"
            style={{ top: tableBarPos.top, left: tableBarPos.left }}
            onMouseDown={(e) => e.preventDefault()}
          >
            <button type="button" className="jot-table-btn" title="Align Left" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'alignLeft')}>⇽</button>
            <button type="button" className="jot-table-btn" title="Align Center" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'alignCenter')}>↔</button>
            <button type="button" className="jot-table-btn" title="Align Right" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'alignRight')}>⇾</button>
            <span className="jot-table-sep" />
            <button type="button" className="jot-table-btn" title="Add Row Above" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'addRowBefore')}>↑+Row</button>
            <button type="button" className="jot-table-btn" title="Add Row Below" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'addRowAfter')}>↓+Row</button>
            <button type="button" className="jot-table-btn" title="Delete Row" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'deleteRow')}>−Row</button>
            <span className="jot-table-sep" />
            <button type="button" className="jot-table-btn" title="Add Column Before" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'addColBefore')}>←+Col</button>
            <button type="button" className="jot-table-btn" title="Add Column After" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'addColAfter')}>→+Col</button>
            <button type="button" className="jot-table-btn" title="Delete Column" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'deleteCol')}>−Col</button>
            <span className="jot-table-sep" />
            <button type="button" className="jot-table-btn jot-table-btn--danger" title="Delete Table" onClick={() => pmCmd.pmTableAction(pmViewRef.current!, 'deleteTable')}>✕</button>
          </div>
        )}

        {/* Floating Link Toolbar */}
        {!props.sourceMode && linkBar && pmViewRef.current && (
          <div
            className="pm-floating-bar"
            style={{ top: linkBar.top, left: linkBar.left }}
            onMouseDown={(e) => e.preventDefault()}
          >
            <span className="pm-link-url-preview" title={linkBar.href}>
              {linkBar.href}
            </span>
            <button
              type="button"
              className="jot-table-btn"
              onClick={() => void hostBridge.openExternalUrl(linkBar.href)}
            >
              Open
            </button>
            <button
              type="button"
              className="jot-table-btn"
              onClick={() => {
                const next = window.prompt('Edit URL:', linkBar.href);
                if (!next || !pmViewRef.current) return;
                const view = pmViewRef.current;
                const tr = view.state.tr
                  .removeMark(linkBar.from, linkBar.to, jotSchema.marks.link)
                  .addMark(linkBar.from, linkBar.to, jotSchema.marks.link.create({ href: next }));
                view.dispatch(tr);
                view.focus();
              }}
            >
              Edit
            </button>
            <button
              type="button"
              className="jot-table-btn jot-table-btn--danger"
              onClick={() => {
                if (!pmViewRef.current) return;
                const view = pmViewRef.current;
                view.dispatch(
                  view.state.tr.removeMark(linkBar.from, linkBar.to, jotSchema.marks.link),
                );
                setLinkBar(null);
                view.focus();
              }}
            >
              Unlink
            </button>
          </div>
        )}
      </div>
    );
  },
);
