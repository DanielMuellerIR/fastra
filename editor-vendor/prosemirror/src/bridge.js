import { EditorState, Plugin, Selection, TextSelection, NodeSelection, AllSelection } from 'prosemirror-state';
import { EditorView } from 'prosemirror-view';
import { history, undo as pmUndo, redo as pmRedo, closeHistory } from 'prosemirror-history';
import { gapCursor, GapCursor } from 'prosemirror-gapcursor';
import { Fragment, Slice, DOMSerializer } from 'prosemirror-model';
import { schema } from './schema.js';
import {
  parseDocumentContainer,
  parseHTMLToNodes,
  sanitizePasteHTML,
  inspectAndCleanClipboardHTML
} from './parser.js';
import { serializeDocument, serializeBlockNode, serializeInline } from './serializer.js';
import { createNodeViews } from './nodeviews.js';
import {
  buildInputRules,
  buildKeymap,
  executeVisualCommand,
  getHistoryState
} from './commands.js';
import { createDiagnosticsController, sanitizeDiagnosticKey } from './diagnostics.js';
import { createTableEditor } from './tables.js';

const MAX_SOURCE_CONTEXT_BYTES = 33554432;

function postVisualMessage(payload) {
  try {
    window.webkit?.messageHandlers?.visualMarkdown?.postMessage(payload);
  } catch (_) {}
}

function postCopyMessage(payload) {
  try {
    window.webkit?.messageHandlers?.markdownCopy?.postMessage(payload);
  } catch (_) {}
}

function collectImageTransactions(doc) {
  const seen = new Set();
  doc.descendants(node => {
    if (node.type.name === 'image' && node.attrs.imageTransaction) {
      seen.add(node.attrs.imageTransaction);
    }
    return true;
  });
  return Array.from(seen);
}

function collectOrderedImageTransactions(doc) {
  return collectImageTransactions(doc).slice().sort();
}

export function installFastraVisualBridge() {
  let view = null;
  let root = null;
  let session = '';
  let base = '';
  let revision = 0;
  let docMutationVersion = 0;
  let publishedMutationVersion = 0;
  let composing = false;
  let notifyCompositionEnd = false;
  let fenced = false;
  let failed = false;
  let initializing = false;
  let actionFenced = false;
  let lastEditableProp = null;
  let domObserverPausedForOversizedTable = false;
  let flushingDom = false;
  let clipboardBookmark = null;
  let imageFenceRevision = null;
  let lastImageTransactions = '[]';
  let lastInputType = '';
  let emittedInputType = '';
  let pendingInputType = '';
  let emittedEditorState = null;
  let clipboardLimit = 0;
  let copiedHTML = null;
  let lastTableContext = null;
  let lastReportedTableKey = null;
  let selectingWithMouse = false;
  let mouseDragGestureId = 0;
  let mouseDragAnchor = null;
  let mouseDragStart = null;
  let mouseDragLast = null;
  let mouseDragMoved = false;
  let mouseDragHadButtons = false;
  let mouseDragNative = false;
  let mouseDragTookOver = false;
  let dragAutoScrollFrame = null;
  let dragAutoScrollLastTime = 0;
  let lastPointerDown = null;
  let lastTrWasPointerOnly = false;
  let sourceReplacementEnabled = false;
  let sourceContextBytes = 0;
  let bookmarkID = 0;
  let clipboardSelectionGeneration = 0;
  let observedClipboardSel = null;
  let viewportRestoring = false;
  let viewportGeneration = 0;
  let viewportPending = false;
  let listenersInstalledOnRoot = new WeakSet();
  let globalListenersInstalled = false;
  let tables = null;
  let lastPreOpSnapshot = null;

  const nativeActionIDs = new Set();
  const bookmarks = new Map();
  const opaqueSources = Object.create(null);
  const imageUrlOverrides = new Map();
  const unresolvedImageSources = new Set();
  let trackUnresolvedImages = false;
  const originals = new Map();
  const contexts = new Map();

  function postMessage(payload) {
    postVisualMessage(payload);
  }

  function viewportPosition() {
    return { x: Math.max(0, window.scrollX || 0), y: Math.max(0, window.scrollY || 0) };
  }

  function reportViewport() {
    if (!viewportRestoring && session) {
      postMessage({ kind: 'viewport', session, revision, viewport: viewportPosition() });
    }
  }

  async function restoreViewport(value) {
    if (!value || ![value.x, value.y].every(n => Number.isFinite(n) && n >= 0 && n <= 100000000)) return;
    const req = ++viewportGeneration;
    viewportRestoring = true;
    let settled = 0;
    for (let attempt = 0; attempt < 60 && req === viewportGeneration; attempt++) {
      window.scrollTo?.(value.x, value.y);
      const actual = viewportPosition();
      if (Math.abs(actual.x - value.x) < 1 && Math.abs(actual.y - value.y) < 1) {
        if (++settled === 2) break;
      } else {
        settled = 0;
      }
      await new Promise(resolve => setTimeout(resolve, 16));
    }
    if (req === viewportGeneration) {
      viewportRestoring = false;
      reportViewport();
    }
  }

  function serialize() {
    if (!view) return base;
    return serializeDocument(view.state.doc, {
      contexts,
      originals,
      opaqueSources
    });
  }

  const diagnostics = createDiagnosticsController({
    postMessage,
    getSession: () => session,
    getRevision: () => revision,
    getRoot: () => root,
    isFenced: () => fenced,
    isComposing: () => composing,
    getLastInputType: () => lastInputType,
    serializeMarkdown: serialize
  });

  function updateFence() {
    const wasFenced = fenced;
    fenced =
      failed ||
      initializing ||
      actionFenced ||
      nativeActionIDs.size > 0 ||
      clipboardBookmark !== null ||
      imageFenceRevision !== null;
    const nextEditable = !fenced && !failed;
    if (view && lastEditableProp !== nextEditable) {
      if (nextEditable && !(view.state.selection instanceof NodeSelection)) syncDOMSelectionToProseMirror();
      lastEditableProp = nextEditable;
      // Editierbarkeit direkt an der gemounteten ProseMirror-View nachführen (Astra #2, Sol #2).
      view.setProps({ editable: () => !fenced && !failed });
    }
    if (root) {
      const desired = (fenced || failed) ? 'false' : 'true';
      if (root.contentEditable !== desired) {
        root.contentEditable = desired;
      }
    }
    // Die Freigabe ändert die möglichen Tabellenbefehle auch ohne Zellwechsel.
    if (wasFenced && !fenced && lastTableContext?.reason === 'busy') reportTableContext();
  }

  function notifyHistoryAndOutline() {
    if (!view || !session) return;
    const hist = getHistoryState(view.state);
    postMessage({
      kind: 'historyState',
      session,
      revision,
      historyState: hist,
      ...hist
    });
    postMessage({
      kind: 'outlinePosition',
      session,
      revision,
      index: outlinePosition()
    });
    reportTableContext();
  }

  let pendingEmitTimer = null;

  function clearPendingEmitTimer() {
    if (pendingEmitTimer !== null) {
      clearTimeout(pendingEmitTimer);
      pendingEmitTimer = null;
    }
  }

  function flushDOMObserver() {
    try {
      view?.domObserver?.flush?.();
    } catch (_) {}
  }

  function resumeDomObserverIfPaused() {
    if (!domObserverPausedForOversizedTable) return;
    try { view?.domObserver?.start?.(); } catch (_) {}
    domObserverPausedForOversizedTable = false;
  }

  function captureDOMSelectionSnapshot() {
    if (!root) return null;
    const winSel = document.getSelection?.();
    if (!winSel || !winSel.rangeCount) return null;
    const range = winSel.getRangeAt(0);
    if (!root.contains(range.commonAncestorContainer)) return null;
    return {
      startContainer: range.startContainer,
      startOffset: range.startOffset,
      endContainer: range.endContainer,
      endOffset: range.endOffset,
      collapsed: range.collapsed,
      anchorNode: winSel.anchorNode || range.startContainer,
      anchorOffset: winSel.anchorNode ? winSel.anchorOffset : range.startOffset,
      focusNode: winSel.focusNode || range.endContainer,
      focusOffset: winSel.focusNode ? winSel.focusOffset : range.endOffset
    };
  }

  /**
   * Übernimmt eine direkt im DOM gesetzte Auswahl (z. B. durch Tests oder
   * WebKit-Drag) synchron in `view.state.selection`, bevor ein Befehl darauf läuft.
   */
  function syncDOMSelectionToProseMirror(snapshot = null) {
    if (!view || !root) return false;
    const active =
      snapshot && root.contains(snapshot.startContainer) && root.contains(snapshot.endContainer)
        ? snapshot
        : captureDOMSelectionSnapshot();
    if (!active) return false;
    if ((view.state.selection instanceof NodeSelection || view.state.selection instanceof GapCursor) && active.collapsed) return false;

    try {
      const doc = view.state.doc;

      // Komplettauswahl über das Wurzelelement als AllSelection binden, damit auch
      // führende/abschließende Atome (Mermaid, Formelblöcke, Bilder) vollständig greifen.
      if (
        active.startContainer === root &&
        active.startOffset === 0 &&
        active.endContainer === root &&
        active.endOffset === root.childNodes.length &&
        !active.collapsed
      ) {
        const allSel = new AllSelection(doc);
        if (!(view.state.selection instanceof AllSelection)) {
          view.dispatch(view.state.tr.setSelection(allSel).setMeta('addToHistory', false).setMeta('fastraAllowFenced', true));
          return true;
        }
        return false;
      }

      // Einzelnes ausgewähltes Atom-Element (`img`, KaTeX, Opaque) als NodeSelection binden.
      if (
        active.startContainer === active.endContainer &&
        active.endOffset === active.startOffset + 1 &&
        active.startContainer.nodeType === 1
      ) {
        const selectedNode = active.startContainer.childNodes[active.startOffset];
        if (selectedNode?.nodeType === 1 && (selectedNode.tagName === 'IMG' || selectedNode.hasAttribute?.('data-tex') || selectedNode.hasAttribute?.('data-md-opaque'))) {
          const candidates = [];
          try {
            candidates.push(view.posAtDOM(active.startContainer, active.startOffset));
          } catch (_) {}
          try {
            const domPos = view.posAtDOM(selectedNode, 0);
            candidates.push(domPos - 1, domPos);
          } catch (_) {}
          for (const rawPos of candidates) {
            const pos = Math.max(0, Math.min(rawPos, doc.content.size));
            const atNode = doc.nodeAt(pos);
            if (atNode && (atNode.type.name === 'image' || atNode.type.name === 'math_inline' || atNode.type.name === 'opaque_inline' || atNode.type.name === 'math_block' || atNode.type.name === 'opaque_block')) {
              const nodeSel = NodeSelection.create(doc, pos);
              if (!(view.state.selection instanceof NodeSelection) || view.state.selection.from !== nodeSel.from) {
                view.dispatch(view.state.tr.setSelection(nodeSel).setMeta('addToHistory', false).setMeta('fastraAllowFenced', true));
                return true;
              }
              return false;
            }
          }
        }
      }

      const anchorPos = Math.max(0, Math.min(view.posAtDOM(active.anchorNode, active.anchorOffset), doc.content.size));
      const focusPos = Math.max(0, Math.min(view.posAtDOM(active.focusNode, active.focusOffset), doc.content.size));

      let nextSel;
      if (active.collapsed && active.startContainer.nodeType === 1) {
        const el = active.startContainer;
        const offset = active.startOffset;
        if (offset === el.childNodes.length && offset > 0) {
          if (el === root) {
            nextSel = Selection.near(doc.resolve(doc.content.size), -1);
          } else {
            // Am Ende eines Blockelements (`r.selectNodeContents(li); r.collapse(false)`)
            // innerhalb des Elements bleiben, statt in das nächste Element (`table` / `li`) zu springen.
            let targetNode = el;
            while (targetNode.nodeType === 1) {
              let child = targetNode.lastChild;
              while (child && child.nodeType === 1 && (child.classList?.contains('ProseMirror-trailingBreak') || child.classList?.contains('ProseMirror-separator'))) {
                child = child.previousSibling;
              }
              if (!child) break;
              targetNode = child;
            }
            let innerPos;
            if (targetNode.nodeType === 3) {
              innerPos = view.posAtDOM(targetNode, targetNode.data.length);
            } else if (
              /^(BR|IMG|HR|INPUT|WBR)$/.test(targetNode.tagName) ||
              targetNode.hasAttribute?.('data-tex') ||
              targetNode.hasAttribute?.('data-md-opaque')
            ) {
              const parent = targetNode.parentNode;
              const childIdx = parent ? Array.prototype.indexOf.call(parent.childNodes, targetNode) : -1;
              innerPos = parent && childIdx >= 0
                ? view.posAtDOM(parent, childIdx + 1)
                : view.posAtDOM(el, offset);
            } else {
              innerPos = view.posAtDOM(targetNode, targetNode.childNodes?.length || 0);
            }
            nextSel = Selection.near(doc.resolve(Math.max(0, Math.min(innerPos, doc.content.size))), -1);
          }
        } else if (offset === 0) {
          nextSel = Selection.near(doc.resolve(anchorPos), 1);
        } else {
          nextSel = TextSelection.between(doc.resolve(anchorPos), doc.resolve(focusPos));
        }
      } else {
        nextSel = TextSelection.between(doc.resolve(anchorPos), doc.resolve(focusPos));
      }

      if (
        view.state.selection.anchor !== nextSel.anchor ||
        view.state.selection.head !== nextSel.head ||
        view.state.selection instanceof NodeSelection ||
        view.state.selection instanceof AllSelection
      ) {
        view.dispatch(view.state.tr.setSelection(nextSel).setMeta('addToHistory', false).setMeta('fastraAllowFenced', true));
        return true;
      }
    } catch (_) {
      // Unvollständige DOM-Ranges außerhalb des PM-Textbaums still ignorieren.
    }
    return false;
  }

  function syncProseMirrorSelectionToDOM({ force = false } = {}) {
    if (!view || !root || (!force && view.hasFocus?.())) return;
    try {
      const sel = view.state.selection;
      const winSel = document.getSelection?.();
      if (!winSel) return;
      const anchorDOM = view.domAtPos(sel.anchor);
      const headDOM = sel.empty ? anchorDOM : view.domAtPos(sel.head);
      if (anchorDOM?.node && headDOM?.node) {
        if (
          winSel.rangeCount &&
          winSel.anchorNode === anchorDOM.node &&
          winSel.anchorOffset === anchorDOM.offset &&
          winSel.focusNode === headDOM.node &&
          winSel.focusOffset === headDOM.offset
        ) {
          return;
        }
        if (sel.anchor <= sel.head && winSel.removeAllRanges && winSel.addRange) {
          const range = document.createRange();
          range.setStart(anchorDOM.node, anchorDOM.offset);
          range.setEnd(headDOM.node, headDOM.offset);
          winSel.removeAllRanges();
          winSel.addRange(range);
        } else {
          winSel.setBaseAndExtent?.(anchorDOM.node, anchorDOM.offset, headDOM.node, headDOM.offset);
        }
      }
    } catch (_) {}
  }

  function syncFromDOM() {
    const snap = captureDOMSelectionSnapshot();
    flushDOMObserver();
    return syncDOMSelectionToProseMirror(snap);
  }

  function observeClipboardSelection() {
    if (!view) return null;
    const { from, to, anchor, head } = view.state.selection;
    const current = { from, to, anchor, head };
    if (
      !observedClipboardSel ||
      observedClipboardSel.from !== current.from ||
      observedClipboardSel.to !== current.to ||
      observedClipboardSel.anchor !== current.anchor ||
      observedClipboardSel.head !== current.head
    ) {
      clipboardSelectionGeneration++;
      observedClipboardSel = current;
    }
    return current;
  }

  function currentClipboardSelection(saved) {
    if (saved.clipboardSelectionGeneration === undefined) return true;
    const current = observeClipboardSelection();
    return (
      !!current &&
      saved.clipboardSelectionGeneration === clipboardSelectionGeneration &&
      saved.clipboardSelection?.from === current.from &&
      saved.clipboardSelection?.to === current.to
    );
  }

  function toolbarTableContext() {
    if (!selectingWithMouse) {
      lastTableContext = tables?.context?.() || null;
    }
    return lastTableContext;
  }

  function reportTableContext() {
    if (selectingWithMouse || domObserverPausedForOversizedTable || !session) return;
    const context = toolbarTableContext();
    const key = JSON.stringify({ session, revision, context });
    if (key === lastReportedTableKey) return;
    lastReportedTableKey = key;
    postMessage({
      kind: 'tableContext',
      session,
      revision,
      context
    });
  }

  function outlineHeadings() {
    if (!root) return [];
    return Array.from(root.querySelectorAll('h1,h2,h3,h4,h5,h6')).filter(
      n => !n.closest('[data-md-opaque],[data-tex]') && !n.hasAttribute('data-md-outline-ignore')
    );
  }

  function outlinePosition() {
    if (!view || !root) return -1;
    const headings = outlineHeadings();
    if (!headings.length) return -1;
    let anchorDOM = null;
    try {
      const domPos = view.domAtPos(view.state.selection.anchor);
      anchorDOM = domPos.node?.nodeType === 1 ? domPos.node : domPos.node?.parentElement;
    } catch (_) {
      return -1;
    }
    if (!anchorDOM || !root.contains(anchorDOM)) return -1;
    let index = -1;
    headings.forEach((heading, i) => {
      if (heading.contains(anchorDOM) || heading === anchorDOM || (heading.compareDocumentPosition(anchorDOM) & 4 /* FOLLOWING */)) {
        index = i;
      }
    });
    return index;
  }

  function buildContextEntry(cfg, prefix, parsedGroups, targetOriginals, targetContexts, targetOpaque) {
    const context = {
      blocks: (cfg.blocks || []).map(b => ({ ...b, id: prefix + String(b.id) })),
      hiddenPrefixes: new Map(),
      trailingHidden: new Set(),
      trailingOwner: null
    };
    let preceding = [];
    for (const block of context.blocks) {
      if (block.hidden) {
        preceding.push(block);
        continue;
      }
      context.hiddenPrefixes.set(block.id, preceding);
      preceding = [];
      context.trailingOwner = block.id;
      const originalID = block.id.slice(prefix.length);
      const parsed = parsedGroups.get(originalID);
      if (parsed) {
        targetOriginals.set(block.id, {
          source: block.source,
          list: parsed.nodes.length === 1 && parsed.nodes[0].type === schema.nodes.bullet_list
            ? parsed.nodes[0] : null,
          canonicalSnapshot: parsed.canonicalSnapshot,
          context
        });
      }
    }
    context.trailingHidden = new Set(preceding.map(b => b.id));
    Object.assign(targetOpaque, cfg.opaqueSources || {});
    targetContexts.set(prefix, context);
    return context;
  }

  function emitChangeIfNeeded(forceImageTransactions = null) {
    clearPendingEmitTimer();
    if (!view || initializing || failed || composing) return;
    const previousBase = base;
    const current = serialize();
    const currentImageTx = forceImageTransactions || collectOrderedImageTransactions(view.state.doc);
    const currentImageState = JSON.stringify(currentImageTx);
    if (currentImageState === lastImageTransactions && imageFenceRevision === null) lastPreOpSnapshot = null;
    if (current === previousBase && currentImageState === lastImageTransactions) {
      publishedMutationVersion = docMutationVersion;
      notifyHistoryAndOutline();
      return;
    }

    const imageChanged = currentImageState !== lastImageTransactions;
    if (imageChanged) {
      imageFenceRevision = revision + 1;
      updateFence();
    }
    revision += 1;
    publishedMutationVersion = docMutationVersion;
    base = current;
    lastImageTransactions = currentImageState;
    emittedEditorState = view.state;

    const hist = getHistoryState(view.state);
    emittedInputType = lastInputType;
    postMessage({
      kind: 'change',
      session,
      base: previousBase,
      markdown: current,
      revision,
      imageTransactions: currentImageTx,
      imageFenceRevision,
      inputType: emittedInputType,
      viewport: viewportPosition(),
      historyState: hist,
      ...hist
    });
    // Nach dem Übermitteln des Events einen einmaligen History-/Edit-Typ zurücksetzen (Sol #6).
    lastInputType = '';
    lastReportedTableKey = null;
    notifyHistoryAndOutline();
  }

  function scheduleEmitChange() {
    clearPendingEmitTimer();
    pendingInputType = lastInputType;
    pendingEmitTimer = setTimeout(() => {
      pendingEmitTimer = null;
      emitChangeIfNeeded();
    }, 80);
  }

  function createBridgePlugin() {
    return new Plugin({
      appendTransaction(transactions, oldState, newState) {
        if (!transactions.some(tr => tr.docChanged)) return null;
        let fixTr = null;

        // WebKit wandelt ein nachgestelltes Leerzeichen am Zeilenende zunächst in
        // `\u00a0` um und beim nächsten Buchstaben wieder in ein normales `' '`.
        // Wenn dazwischen eine Formatierung aktiviert oder beendet wurde, darf das
        // umgewandelte Leerzeichen nicht die neue Tipp-Formatierung übernehmen.
        if (transactions.length === 1 && oldState.selection.empty && !composing) {
          const tr = transactions[0];
          if (!tr.getMeta('history$') && !tr.getMeta('uiEvent') && !tr.getMeta('composition') && tr.steps.length === 1) {
            const step = tr.steps[0];
            if (
              typeof step.from === 'number' &&
              typeof step.to === 'number' &&
              step.from === oldState.selection.from - 1 &&
              step.to === oldState.selection.from &&
              step.slice &&
              step.slice.size >= 2
            ) {
              const oldAfter = oldState.doc.resolve(step.from).nodeAfter;
              const newAfter = newState.doc.resolve(step.from).nodeAfter;
              if (
                oldAfter?.isText &&
                oldAfter.text.startsWith('\u00a0') &&
                newAfter?.isText &&
                (newAfter.text.startsWith(' ') || newAfter.text.startsWith('\u00a0'))
              ) {
                const shared = oldAfter.marks.filter(m => newAfter.marks.some(nm => nm.eq(m)));
                const extraMarks = newAfter.marks.filter(nm => !shared.some(s => s.eq(nm)));
                if (extraMarks.length) {
                  fixTr = fixTr || newState.tr;
                  for (const m of extraMarks) {
                    fixTr.removeMark(step.from, step.from + 1, m);
                  }
                }
              }
            }
          }
        }

        newState.doc.descendants((node, pos) => {
          rememberUnresolvedImage(node);
          if (node.type === schema.nodes.blank_line && node.content.size > 0) {
            if (!fixTr) fixTr = newState.tr;
            fixTr.setNodeMarkup(pos, schema.nodes.paragraph, {
              mdContext: node.attrs.mdContext || '',
              mdBlockId: node.attrs.mdBlockId || null,
              mdBlockSub: node.attrs.mdBlockSub || 0,
              mdBlockTotal: node.attrs.mdBlockTotal || 1,
              mdEmpty: false
            }, node.marks);
            return false;
          }
          if (node.type === schema.nodes.paragraph && node.attrs.mdEmpty && node.content.size > 0) {
            if (!fixTr) fixTr = newState.tr;
            fixTr.setNodeMarkup(pos, null, { ...node.attrs, mdEmpty: false }, node.marks);
          }
          return true;
        });

        const oldImages = JSON.stringify(collectOrderedImageTransactions(oldState.doc));
        const newImages = JSON.stringify(collectOrderedImageTransactions(newState.doc));
        if (oldImages !== newImages) {
          fixTr = closeHistory(fixTr || newState.tr);
        }
        return fixTr;
      }
    });
  }

  function rememberUnresolvedImage(node) {
    if (trackUnresolvedImages && node.type === schema.nodes.image && !node.attrs.src && node.attrs.mdSrc) {
      unresolvedImageSources.add(node.attrs.mdSrc);
    }
  }

  function applyTransaction(tr, { allowFenced = false, inputType = '' } = {}) {
    if (!view) return false;
    if (fenced && !allowFenced && tr.docChanged) return false;
    if (inputType) lastInputType = inputType;
    if (allowFenced) tr.setMeta('fastraAllowFenced', true);
    tr.setMeta('fastraImmediate', true);
    view.dispatch(tr);
    return true;
  }

  function toggleTaskAtPos(pos, checked) {
    if (!view || fenced) return;
    const node = view.state.doc.nodeAt(pos);
    if (!node || node.type !== schema.nodes.list_item || node.attrs.task === null) return;
    const tr = closeHistory(view.state.tr.setNodeMarkup(pos, null, { ...node.attrs, task: checked }));
    applyTransaction(tr, { inputType: 'taskToggle' });
  }

  function extractUriToken(src) {
    if (!src) return '';
    const withoutQuery = String(src).split(/[?#]/)[0];
    return withoutQuery.split('/').pop() || '';
  }

  function applyStoredImageOverrides(doc, allowedImage) {
    if (!view) return;
    const tr = view.state.tr.setMeta('addToHistory', false).setMeta('fastraAllowFenced', true);
    let previewOnly = true;
    doc.descendants((node, pos) => {
      if (node.type === schema.nodes.image && allowedImage(node)) {
        const mapped = imageUrlOverrides.get(node.attrs.src || node.attrs.mdSrc);
        if (mapped && mapped !== node.attrs.src) {
          if (node.attrs.mdSrc == null) previewOnly = false;
          tr.setNodeMarkup(pos, null, { ...node.attrs, src: mapped });
        }
      }
      return true;
    });
    if (tr.docChanged) {
      if (previewOnly) tr.setMeta('fastraPreviewOnly', true);
      view.dispatch(tr);
    }
  }

  function imageNodePosition(target) {
    const img = target?.closest?.('img');
    if (!img || img.closest('[data-md-opaque],[data-tex]')) return null;
    try {
      const pos = view.posAtDOM(img, 0);
      if (view.state.doc.nodeAt(pos)?.type === schema.nodes.image && view.nodeDOM(pos) === img) return pos;
    } catch (_) {}
    return null;
  }

  function createEditorView(doc, rawContainer) {
    domObserverPausedForOversizedTable = false;
    lastEditableProp = null;
    lastReportedTableKey = null;
    mouseDragGestureId++;
    selectingWithMouse = false;
    mouseDragAnchor = null;
    mouseDragStart = null;
    mouseDragLast = null;
    mouseDragMoved = false;
    mouseDragHadButtons = false;
    mouseDragNative = false;
    mouseDragTookOver = false;
    stopDragAutoScroll();
    if (view) {
      tables?.destroy?.();
      view.destroy();
      view = null;
    }

    while (rawContainer.firstChild) rawContainer.firstChild.remove();

    let tableEditorInstance = null;
    const km = buildKeymap({
      schema,
      getTableEditor: () => tableEditorInstance,
      isBlocked: () => fenced || composing,
      onProtectedFormat: () => postMessage({ kind: 'protectedFormat', session }),
      onUndo: () => runHistory('undo'),
      onRedo: () => runHistory('redo')
    });

    const state = EditorState.create({
      schema,
      doc,
      plugins: [
        history(),
        buildInputRules(schema),
        km,
        gapCursor(),
        createBridgePlugin()
      ]
    });

    // ProseMirror direkt auf `#fastra-visual` mounten (`mount: rawContainer`), damit
    // kein inneres `.ProseMirror`-Div entsteht und `contentEditable`/`class` stabil bleiben (Astra #2, Sol #2).
    view = new EditorView({ mount: rawContainer }, {
      state,
      editable: () => !fenced && !failed,
      nodeViews: createNodeViews({
        getImageOverrides: () => imageUrlOverrides,
        isBlocked: () => fenced || composing || failed,
        onToggleTask: toggleTaskAtPos
      }),
      handleKeyDown(v, event) {
        if (event.isComposing) return false;
        lastPointerDown = null;
        lastTrWasPointerOnly = false;
        syncDOMSelectionToProseMirror();
        if (tableEditorInstance?.handleKeyDown?.(v, event)) return true;
        return false;
      },
      handleClick(v, pos, event) {
        tableEditorInstance?.handleClick?.(v, pos, event);
        return false;
      },
      handleScrollToSelection() {
        // Mausklicks auf sichtbaren Text sollen den Ausschnitt nicht verspringen
        // lassen; beim Ziehen über den Rand steuert die eigene Auto-Scroll-Schleife.
        if (selectingWithMouse) return true;
        if (lastTrWasPointerOnly && lastPointerDown && !lastPointerDown.draggingOutside) {
          return true;
        }
        return false;
      },
      handleDOMEvents: {
        keydown(_view, event) {
          if (event.isComposing) return true;
          return false;
        },
        beforeinput(_view, event) {
          if (fenced || failed) {
            event.preventDefault();
            return true;
          }
          resumeDomObserverIfPaused();
          lastPointerDown = null;
          lastTrWasPointerOnly = false;
          lastInputType = event.inputType || '';
          if (event.inputType === 'historyUndo') {
            event.preventDefault();
            runHistory('undo');
            return true;
          }
          if (event.inputType === 'historyRedo') {
            event.preventDefault();
            runHistory('redo');
            return true;
          }
          return false;
        },
        compositionstart() {
          composing = true;
          return false;
        },
        compositionend() {
          composing = false;
          emitChangeIfNeeded();
          if (notifyCompositionEnd) {
            notifyCompositionEnd = false;
            postMessage({ kind: 'retryExternalCheck', session });
          }
          return false;
        },
        paste(_view, event) {
          if (fenced || failed) {
            event.preventDefault();
            return true;
          }
          resumeDomObserverIfPaused();
          syncDOMSelectionToProseMirror();
          const plain = event.clipboardData?.getData('text/plain') || '';
          const html = event.clipboardData?.getData('text/html') || '';
          if (tableEditorInstance?.handlePaste?.(_view, event)) {
            return true;
          }
          if (event.clipboardData?.getData('application/x-fastra-markdown')) {
            event.preventDefault();
            postMessage({ kind: 'pasteMarkdown', session, bookmark: window.fastraVisual.bookmark() });
            return true;
          }
          if (event.clipboardData?.files?.length) {
            event.preventDefault();
            postMessage({ kind: 'pasteImage', session, bookmark: window.fastraVisual.bookmark() });
            return true;
          }
          if (html) {
            event.preventDefault();
            if (isCodeSelection(view.state.selection)) {
              insertPlainText(view.state.selection, plain || clipboardPlainText(html));
              return true;
            }
            const pastedOpaque = Object.create(null);
            const cleaned = sanitizePasteHTML(html, root.ownerDocument, {
              opaqueSources: pastedOpaque,
              existingOpaqueSources: opaqueSources
            });
            const slice = buildPasteSlice(cleaned);
            if (slice) {
              const tr = closeHistory(view.state.tr).replaceSelection(slice).scrollIntoView();
              if (tr.docChanged) {
                Object.assign(opaqueSources, pastedOpaque);
                applyTransaction(tr, { inputType: 'insertFromPaste' });
              }
            }
            return true;
          }
          if (plain) {
            event.preventDefault();
            insertPlainText(view.state.selection, plain);
            return true;
          }
          return false;
        },
        drop(_view, event) {
          event.preventDefault();
          const coords = view.posAtCoords({ left: event.clientX, top: event.clientY });
          if (coords) {
            applyTransaction(view.state.tr.setSelection(TextSelection.near(view.state.doc.resolve(coords.pos))), { allowFenced: true });
          }
          return true;
        },
        dragover(_view, event) {
          event.preventDefault();
          return false;
        },
        contextmenu(_view, event) {
          // Das DOM löst relative Ziele gegen die interne WebView-Adresse auf.
          // Nur das unveränderte Attribut gehört zum Markdown-Dokument.
          const target = event.target?.nodeType === 3 ? event.target.parentElement : event.target;
          const link = target?.closest?.('a[href]');
          const pos = imageNodePosition(target);
          if (pos !== null) {
            if (fenced) {
              if (link) {
                event.preventDefault();
                return true;
              }
              return false;
            }
            event.preventDefault();
            applyTransaction(view.state.tr.setSelection(NodeSelection.create(view.state.doc, pos)));
            postMessage({ kind: 'imageMenu', session, x: event.clientX, y: event.clientY });
            return true;
          }
          if (link) {
            const href = link.getAttribute('href');
            event.preventDefault();
            if (href && !fenced) postMessage({ kind: 'linkMenu', session, href, x: event.clientX, y: event.clientY });
            return true;
          }
          return false;
        },
        click(_view, event) {
          if (fenced) {
            event.preventDefault();
            return true;
          }
          const pos = imageNodePosition(event.target);
          if (pos !== null) {
            event.preventDefault();
            applyTransaction(view.state.tr.setSelection(NodeSelection.create(view.state.doc, pos)));
            return true;
          }
          if (event.target?.closest?.('a')) {
            event.preventDefault();
            return true;
          }
          return false;
        },
        copy(_view, event) {
          if (tableEditorInstance?.handleCopy?.(_view, event)) return true;
          return handleCopyOrCut(event, false);
        },
        cut(_view, event) {
          return handleCopyOrCut(event, true);
        }
      },
      dispatchTransaction(tr) {
        const allowFenced = tr.getMeta('fastraAllowFenced') === true || flushingDom;
        if (tr.docChanged && (fenced || failed) && !allowFenced) {
          return;
        }
        const prevState = view.state;
        const previewOnly = tr.getMeta('fastraPreviewOnly') === true;
        lastTrWasPointerOnly = tr.getMeta('pointer') === true && !tr.docChanged;
        let candidateState = prevState.apply(tr);
        const imageChanged = tr.docChanged && !previewOnly &&
          JSON.stringify(collectOrderedImageTransactions(prevState.doc)) !== JSON.stringify(collectOrderedImageTransactions(candidateState.doc));
        if (imageChanged) {
          const inputType = lastInputType;
          if (imageFenceRevision === null && lastPreOpSnapshot === null) {
            if (!composing && serialize() !== base) {
              lastInputType = pendingInputType;
              emitChangeIfNeeded();
              lastInputType = inputType;
            }
            // Eine laufende Komposition hat noch keine veröffentlichte Teilrevision.
            const editorState = composing ? emittedEditorState : prevState;
            lastPreOpSnapshot = { revision: revision + 1, markdown: base, editorState };
          }
          if (!inputType.startsWith('history') && tr.getMeta('addToHistory') !== false) {
            // History-Gruppe vor der Bildänderung trennen (Astra #13).
            const sepState = prevState.apply(closeHistory(prevState.tr));
            candidateState = sepState.apply(tr);
          }
        }

        view.updateState(candidateState);
        if (tr.docChanged && !previewOnly) docMutationVersion += 1;
        observeClipboardSelection();

        if (tr.docChanged) {
          if (!previewOnly && !composing) {
            if (flushingDom || imageChanged || tr.getMeta('fastraImmediate') === true) {
              emitChangeIfNeeded();
            } else {
              scheduleEmitChange();
            }
          }
        } else if (tr.selectionSet) {
          notifyHistoryAndOutline();
        }
      }
    });

    tableEditorInstance = createTableEditor({
      view,
      schema,
      blocked: () => fenced || composing || failed,
      revision: () => revision,
      applyTransaction: tr => applyTransaction(tr, { inputType: 'editTable' }),
      report: () => reportTableContext(),
      fail: reason => postMessage({ kind: 'tableError', session, reason })
    });
    tables = tableEditorInstance;
    return view;
  }

  function wrapAncestorChain(innerFragment, $pos, startDepth) {
    let current = innerFragment;
    const parent = $pos.parent;
    const leafAttrs = parent.attrs && 'mdBlockId' in parent.attrs
      ? { ...parent.attrs, mdContext: '', mdBlockId: null, mdBlockSub: 0, mdBlockTotal: 1 }
      : parent.attrs;
    current = parent.type.create(leafAttrs, current);
    for (let d = startDepth; d >= 1; d--) {
      const anc = $pos.node(d);
      if (anc.type === schema.nodes.list_item) {
        current = anc.type.create({ ...anc.attrs }, current);
      } else if (anc.type === schema.nodes.bullet_list) {
        current = anc.type.create({ ...anc.attrs, mdContext: '', mdBlockId: null, mdBlockSub: 0, mdBlockTotal: 1 }, current);
      } else if (anc.type === schema.nodes.ordered_list) {
        const startOrder = Math.max(0, Number(anc.attrs.order ?? 1)) + $pos.index(d);
        current = anc.type.create({ ...anc.attrs, mdContext: '', mdBlockId: null, mdBlockSub: 0, mdBlockTotal: 1, order: startOrder }, current);
      } else if (anc.type === schema.nodes.blockquote) {
        current = anc.type.create({ ...anc.attrs, mdContext: '', mdBlockId: null, mdBlockSub: 0, mdBlockTotal: 1 }, current);
      }
    }
    return Fragment.from(current);
  }

  function buildCopyFragment(slice, selection) {
    if (!slice.content.childCount) return slice.content;
    const { $from, $to } = selection;
    const findCell = $pos => {
      for (let d = $pos.depth; d > 0; d--) {
        const t = $pos.node(d).type;
        if (t === schema.nodes.table_cell || t === schema.nodes.table_header) return $pos.before(d);
      }
      return null;
    };
    const fromCell = findCell($from);
    if (fromCell !== null && fromCell === findCell($to)) {
      if (slice.content.childCount === 1 && (slice.content.firstChild.type === schema.nodes.table_cell || slice.content.firstChild.type === schema.nodes.table_header)) {
        return slice.content.firstChild.content;
      }
      if (slice.content.childCount === 1 && slice.content.firstChild.type === schema.nodes.table_row) {
        const cell = slice.content.firstChild.firstChild;
        if (cell) return cell.content;
      }
      if (slice.content.childCount === 1 && slice.content.firstChild.type === schema.nodes.table) {
        const cell = slice.content.firstChild.firstChild?.firstChild;
        if (cell) return cell.content;
      }
      return slice.content;
    }

    if ($from.sameParent($to)) {
      const parent = $from.parent;
      const inlineContent = slice.content.childCount === 1 && slice.content.firstChild.isTextblock
        ? slice.content.firstChild.content
        : slice.content;
      // Ein einzelnes <br> ohne Text wird von Markdown als HTML-Block gelesen.
      // Für reine Umbruchauswahlen deshalb den bisherigen Listenkontext behalten.
      const partialParagraph = parent.type === schema.nodes.paragraph &&
        inlineContent.content.some(node => node.type !== schema.nodes.hard_break) &&
        ($from.parentOffset > 0 || $to.parentOffset < parent.content.size);
      let hasContainerAncestor = false;
      for (let d = $from.depth - 1; d >= 1; d--) {
        const t = $from.node(d).type;
        // Ein Textausschnitt aus einem Listenpunkt soll sich im Zielabsatz einfügen lassen.
        if (partialParagraph && t === schema.nodes.list_item) return inlineContent;
        if (t === schema.nodes.blockquote || t === schema.nodes.list_item || t === schema.nodes.bullet_list || t === schema.nodes.ordered_list) {
          hasContainerAncestor = true;
        }
      }
      if (parent.type === schema.nodes.heading || parent.type === schema.nodes.code_block || hasContainerAncestor) {
        return wrapAncestorChain(inlineContent, $from, $from.depth - 1);
      }
      if (slice.openStart > 0 && slice.openEnd > 0 && slice.content.childCount === 1 && slice.content.firstChild.type === schema.nodes.paragraph) {
        return inlineContent;
      }
      return slice.content;
    }

    if (slice.openStart > 0 && slice.content.firstChild?.type === schema.nodes.ordered_list) {
      const children = [];
      slice.content.forEach((child, _offset, idx) => {
        if (idx === 0 && child.type === schema.nodes.ordered_list) {
          let listAncestor = null;
          for (let d = 1; d < $from.depth; d++) {
            if ($from.node(d).type === schema.nodes.ordered_list) {
              listAncestor = { node: $from.node(d), index: $from.index(d) };
              break;
            }
          }
          if (listAncestor) {
            const startOrder = Math.max(0, Number(listAncestor.node.attrs.order ?? 1)) + listAncestor.index;
            children.push(child.type.create({ ...child.attrs, order: startOrder }, child.content, child.marks));
            return;
          }
        }
        children.push(child);
      });
      return Fragment.fromArray(children);
    }

    return slice.content;
  }

  /**
   * Serialisiert kopierte oder ausgeschnittene Slices einschließlich umgebendem
   * Block-Kontext (Überschrift, Zitat, Liste/Aufgabe, Codeblock) (Astra #6, Sol #7).
   */
  function serializeSliceMarkdown(contextFragment) {
    if (!contextFragment.childCount) return '';
    if (contextFragment.firstChild?.isInline) {
      // Ein Umbruch am Rand eines Ausschnitts muss das erneute Rendern aus Markdown überstehen.
      return serializeInline(contextFragment, {
        opaqueSources,
        htmlBreaks: contextFragment.childCount > 1 &&
          (contextFragment.firstChild.type === schema.nodes.hard_break || contextFragment.lastChild.type === schema.nodes.hard_break)
      });
    }
    const parts = [];
    contextFragment.forEach(child => {
      if (child.isBlock) {
        if (child.type.name === 'paragraph' && child.content.size === 0 && contextFragment.childCount > 1) {
          parts.push('  ');
        } else {
          parts.push(serializeBlockNode(child, { opaqueSources }));
        }
      }
    });
    return parts.filter(p => p !== '').join('\n\n');
  }

  function handleCopyOrCut(event, isCut) {
    if (!view || fenced) return false;
    syncFromDOM();
    if (view.state.selection.empty) return false;

    const { from, to } = view.state.selection;
    const slice = view.state.doc.slice(from, to);
    const copyFragment = buildCopyFragment(slice, view.state.selection);
    const holder = document.createElement('div');
    const domFrag = DOMSerializer.fromSchema(schema).serializeFragment(copyFragment, { document });
    holder.appendChild(domFrag);
    holder.querySelectorAll('li[data-task]').forEach(li => {
      if (!li.querySelector(':scope > input[type="checkbox"]')) {
        const cb = document.createElement('input');
        cb.type = 'checkbox';
        if (li.getAttribute('data-task') === 'checked') cb.setAttribute('checked', '');
        li.prepend(cb);
      }
    });

    const markdown = serializeSliceMarkdown(copyFragment);
    const imageSources = Array.from(holder.querySelectorAll('img'), im => im.getAttribute('src'));

    const markEl = root?.querySelector('mark');
    if (markEl && typeof getComputedStyle === 'function') {
      const style = getComputedStyle(markEl);
      holder.querySelectorAll('mark').forEach(m => {
        m.style.backgroundColor = style.backgroundColor;
        m.style.color = style.color;
      });
    }
    holder.querySelectorAll('.fastra-visible-blank-line').forEach(n => {
      if (!n.textContent.length) n.replaceWith(document.createElement('br'));
      else {
        n.classList.remove('fastra-visible-blank-line');
        if (!n.classList.length) n.removeAttribute('class');
      }
    });
    holder.querySelectorAll('*').forEach(n => {
      for (const a of Array.from(n.attributes)) {
        if (a.name.startsWith('data-md-') || a.name.startsWith('data-fastra-') || a.name === 'contenteditable') {
          n.removeAttribute(a.name);
        }
      }
    });

    event.preventDefault();
    event.stopPropagation();

    const first = slice.content.childCount === 1 ? slice.content.firstChild : null;
    const singleImage = first?.type === schema.nodes.image ||
      (first?.type === schema.nodes.paragraph && first.childCount === 1 && first.firstChild.type === schema.nodes.image);
    const plain = view.state.doc.textBetween(from, to, '\n', '\n');
    const htmlStr = holder.innerHTML;
    const enc = new TextEncoder();
    if (clipboardLimit && [plain, htmlStr, markdown].some(v => enc.encode(v).length > clipboardLimit)) {
      postMessage({ kind: 'clipboardError', session, reason: 'size' });
      return true;
    }

    const key = window.fastraVisual.bookmark();
    copiedHTML = holder;
    clipboardBookmark = key;
    updateFence();
    postCopyMessage({
      plain,
      html: htmlStr,
      markdown,
      imageSources,
      singleImage,
      session,
      bookmark: key,
      cut: isCut
    });
    return true;
  }

  /**
   * Baut aus HTML-Markup ein passendes Inline- oder Block-Slice ohne unnötige
   * Absatz-Aufspaltung bei einzeiligen Inhalten (Sol #8, Bildeinfügung).
   */
  function buildPasteSlice(htmlString) {
    const doc = root?.ownerDocument || document;
    const tpl = doc.createElement('template');
    tpl.innerHTML = htmlString || '';
    const hasBlocks = !!tpl.content.querySelector('h1,h2,h3,h4,h5,h6,ul,ol,li,blockquote,pre,hr,table,div,section[data-md-opaque]');
    const pCount = tpl.content.querySelectorAll('p').length;
    const onlyMultiBreakParagraph = pCount === 1 && (() => {
      const p = tpl.content.querySelector('p');
      return p.querySelectorAll('br').length >= 2 &&
        !p.textContent.replace(/\u200b/g, '').length &&
        !p.querySelector('img,[data-tex],[data-md-opaque]');
    })();
    if (!hasBlocks && pCount <= 1 && !onlyMultiBreakParagraph) {
      if (pCount === 1) {
        const p = tpl.content.querySelector('p');
        p.replaceWith(...p.childNodes);
      }
      const parsedInlineNodes = parseHTMLToNodes(tpl.innerHTML, { schema, ownerDocument: doc });
      const inlineRuns = [];
      for (const b of parsedInlineNodes) {
        if (b.type === schema.nodes.paragraph || b.isTextblock) {
          b.content.forEach(c => inlineRuns.push(c));
        } else {
          inlineRuns.push(b);
        }
      }
      if (inlineRuns.length) {
        return new Slice(Fragment.fromArray(inlineRuns), 0, 0);
      }
    }
    const nodes = parseHTMLToNodes(htmlString, { schema, ownerDocument: doc });
    return nodes.length ? new Slice(Fragment.fromArray(nodes), 0, 0) : null;
  }

  function isCodeSelection({ $from, $to }) {
    return $from.sameParent($to) && $from.parent.type === schema.nodes.code_block;
  }

  function clipboardPlainText(html) {
    const nodes = parseHTMLToNodes(sanitizePasteHTML(html, document), { schema, ownerDocument: document });
    const fragment = Fragment.fromArray(nodes);
    return fragment.textBetween(0, fragment.size, '\n', node => node.type === schema.nodes.hard_break ? '\n' : '');
  }

  function insertPlainText(selection, value) {
    const text = value.replace(/\r\n?|\n/g, '\n');
    if (!text) return false;
    const tr = closeHistory(view.state.tr.setSelection(selection));
    if (isCodeSelection(selection)) {
      tr.insertText(text);
    } else if (!text.includes('\n')) {
      tr.insertText(text.replaceAll('\t', '\u00a0\u00a0\u00a0\u00a0'));
    } else {
      const marks = view.state.storedMarks || (selection.empty
        ? selection.$from.marks()
        : selection.$from.marksAcross(selection.$to) || []);
      const paragraphs = text.split('\n').map(line => /^[ \t]*$/.test(line)
        ? schema.nodes.blank_line.create()
        : schema.nodes.paragraph.create(null, schema.text(line.replaceAll('\t', '\u00a0\u00a0\u00a0\u00a0'), marks)));
      tr.replaceSelection(Slice.maxOpen(Fragment.fromArray(paragraphs)));
    }
    if (!tr.docChanged) return false;
    applyTransaction(tr.scrollIntoView(), { inputType: 'insertFromPaste' });
    return true;
  }

  function runHistory(dir) {
    if (!view || fenced || failed || composing) return false;
    resumeDomObserverIfPaused();
    lastInputType = dir === 'undo' ? 'historyUndo' : 'historyRedo';
    const fn = dir === 'undo' ? pmUndo : pmRedo;
    const ok = fn(view.state, tr => applyTransaction(tr, { inputType: lastInputType }));
    if (ok) emitChangeIfNeeded();
    else lastInputType = '';
    return ok;
  }

  function stopDragAutoScroll() {
    if (dragAutoScrollFrame !== null) {
      cancelAnimationFrame(dragAutoScrollFrame);
      dragAutoScrollFrame = null;
    }
    dragAutoScrollLastTime = 0;
  }

  function viewportScrollMetrics() {
    const scrollingEl = document.scrollingElement || document.documentElement || document.body;
    const vw = document.documentElement?.clientWidth || window.innerWidth || 0;
    const vh = document.documentElement?.clientHeight || window.innerHeight || 0;
    const scrollHeight = Math.max(
      scrollingEl?.scrollHeight || 0,
      document.documentElement?.scrollHeight || 0,
      document.body?.scrollHeight || 0
    );
    return { vw, vh, maxScroll: Math.max(0, scrollHeight - vh) };
  }

  function hitForDocPos(doc, pos) {
    const clamped = Math.max(0, Math.min(pos, doc.content.size));
    const $pos = doc.resolve(clamped);
    const inside = $pos.depth > 0 ? $pos.before($pos.depth) : -1;
    return { pos: clamped, inside };
  }

  const DRAG_LEAF_SELECTOR =
    'p, h1, h2, h3, h4, h5, h6, pre > code, pre, td, th, .fastra-visible-blank-line, hr, .math-block, .mermaid-render, section[data-md-opaque]';

  function combineVisualBand(group, probeY) {
    let left = Infinity;
    let right = -Infinity;
    let top = Infinity;
    let bottom = -Infinity;
    for (const item of group) {
      if (item.rect.left < left) left = item.rect.left;
      if (item.rect.right > right) right = item.rect.right;
      if (item.rect.top < top) top = item.rect.top;
      if (item.rect.bottom > bottom) bottom = item.rect.bottom;
    }
    group.sort((a, b) => a.rect.left - b.rect.left);
    return { left, right, top, bottom, probeY, elements: group.map(item => item.el), relation: 'band' };
  }

  function measureDragLeaf(el) {
    if (el.tagName === 'PRE' && el.querySelector(':scope > code')) return null;
    const rect = el.getBoundingClientRect?.();
    return rect && rect.width > 0 && rect.height > 0 ? { el, rect } : null;
  }

  function probeVisualBand(targetY, left, right, rawX) {
    const probeXs = new Set([Math.max(left, Math.min(right, rawX)), (left + right) / 2]);
    for (const probeX of probeXs) {
      const hit = document.elementFromPoint?.(probeX, targetY);
      if (!hit || !root.contains(hit)) continue;
      // Der opake Block ist für ProseMirror eine unteilbare Einheit.
      const leaf = hit.closest('section[data-md-opaque]') ?? hit.closest(DRAG_LEAF_SELECTOR);
      if (!leaf || !root.contains(leaf)) continue;
      const row = leaf.closest('tr');
      const candidates = row ? row.querySelectorAll(DRAG_LEAF_SELECTOR) : [leaf];
      const band = Array.from(candidates, measureDragLeaf).filter(item =>
        item && item.rect.top <= targetY && item.rect.bottom >= targetY
      );
      if (band.length) return combineVisualBand(band, targetY);
    }
    return null;
  }

  function nearbyDragLeaves(container, targetY) {
    if (container !== root && container.matches(DRAG_LEAF_SELECTOR)) {
      const leaf = container.tagName === 'PRE' ? container.querySelector(':scope > code') ?? container : container;
      const item = measureDragLeaf(leaf);
      return item ? [item] : [];
    }
    const children = container.children;
    if (container.tagName === 'TR') {
      return Array.from(children).flatMap(cell => nearbyDragLeaves(cell, targetY));
    }
    // Fließende Blöcke und Tabellenzeilen sind vertikal geordnet. Bei einem
    // Zwischenraum reichen die angrenzenden Blöcke, auch in verschachtelten Listen.
    let first = 0;
    let end = children.length;
    while (first < end) {
      const middle = Math.floor((first + end) / 2);
      if (children[middle].getBoundingClientRect().bottom < targetY) first = middle + 1;
      else end = middle;
    }
    // Oberhalb des gesamten Teilbaums genügt sein erstes sichtbares Blatt.
    // Sonst verdoppelt sich die Suche bei jeder weiteren Listenebene.
    if (first === 0 && children.length && children[0].getBoundingClientRect().top > targetY) {
      for (const child of children) {
        const edge = nearbyDragLeaves(child, targetY);
        if (edge.length) return edge;
      }
      return [];
    }
    const items = [];
    for (let i = Math.max(0, first - 1); i < Math.min(children.length, first + 2); i++) {
      items.push(...nearbyDragLeaves(children[i], targetY));
    }
    return items;
  }

  function findVisualBandAtY(targetY, direction, visTop, visBottom, scrollY) {
    const items = nearbyDragLeaves(root, targetY);
    if (!items.length) return null;

    let firstTop = Infinity;
    let lastBottom = -Infinity;
    const overlapping = [];
    for (const item of items) {
      if (item.rect.top < firstTop) firstTop = item.rect.top;
      if (item.rect.bottom > lastBottom) lastBottom = item.rect.bottom;
      if (item.rect.top <= targetY && item.rect.bottom >= targetY) {
        overlapping.push(item);
      }
    }

    if (overlapping.length) {
      return combineVisualBand(overlapping, targetY);
    }

    if (direction === 0) {
      if (targetY < firstTop && scrollY <= 0) return { relation: 'before-doc' };
      if (targetY > lastBottom) return { relation: 'after-doc' };
    }

    let picked = null;
    if (direction < 0) {
      for (const item of items) {
        if (item.rect.bottom <= visTop) continue;
        if (!picked || item.rect.top < picked.rect.top) picked = item;
      }
    } else if (direction > 0) {
      for (const item of items) {
        if (item.rect.top >= visBottom) continue;
        if (!picked || item.rect.bottom > picked.rect.bottom) picked = item;
      }
    }
    if (!picked) {
      let bestDist = Infinity;
      for (const item of items) {
        const dist = targetY < item.rect.top ? item.rect.top - targetY : targetY - item.rect.bottom;
        if (dist < bestDist) {
          bestDist = dist;
          picked = item;
        }
      }
    }
    if (!picked) return null;

    // Alle Zellen derselben visuellen Zeile (z. B. Tabellenzeile) zusammenfassen.
    const sameRow = items.filter(
      item => item.rect.top < picked.rect.bottom && item.rect.bottom > picked.rect.top
    );
    const group = sameRow.length ? sameRow : [picked];
    let probeY;
    if (direction < 0) {
      probeY = Math.max(visTop, Math.min(visBottom, picked.rect.top + Math.min(6, picked.rect.height / 2)));
    } else if (direction > 0) {
      probeY = Math.max(visTop, Math.min(visBottom, picked.rect.bottom - Math.min(6, picked.rect.height / 2)));
    } else if (targetY < picked.rect.top) {
      probeY = Math.max(visTop, Math.min(visBottom, picked.rect.top + Math.min(4, picked.rect.height / 2)));
    } else {
      probeY = Math.max(visTop, Math.min(visBottom, picked.rect.bottom - Math.min(4, picked.rect.height / 2)));
    }
    return combineVisualBand(group, probeY);
  }

  function resolveProjectedDragHit(rawX, rawY, scrollY, maxScroll) {
    if (!view || !root) return null;
    const doc = view.state.doc;
    const { vw, vh } = viewportScrollMetrics();

    if (rawY < 0 && scrollY <= 0.5) {
      return hitForDocPos(doc, Selection.atStart(doc).head);
    }
    if (vh > 0 && rawY >= vh && scrollY >= maxScroll - 1) {
      return hitForDocPos(doc, Selection.atEnd(doc).head);
    }

    const direction = rawY < 0 ? -1 : (vh > 0 && rawY >= vh ? 1 : 0);
    const rootRect = root.getBoundingClientRect?.();
    const hasLayout = !!(rootRect && rootRect.width > 0 && rootRect.height > 0 && vw > 0 && vh > 0);
    if (!hasLayout) {
      const fallbackX = vw > 0 ? Math.max(1, Math.min(vw - 1, rawX)) : rawX;
      const fallbackY = vh > 0 ? Math.max(1, Math.min(vh - 1, rawY)) : rawY;
      try {
        const direct = view.posAtCoords({ left: fallbackX, top: fallbackY });
        if (direct && typeof direct.pos === 'number') return direct;
      } catch (_) {}
      return null;
    }

    const visLeft = Math.max(1, Math.min(vw - 1, Math.ceil(rootRect.left) + 1));
    const visRight = Math.min(vw - 1, Math.max(visLeft, Math.floor(rootRect.right) - 1));
    const visTop = Math.max(1, Math.min(vh - 1, Math.ceil(rootRect.top) + 1));
    const visBottom = Math.min(vh - 1, Math.max(visTop, Math.floor(rootRect.bottom) - 1));
    const targetY = direction < 0 ? visTop : direction > 0 ? visBottom : Math.max(visTop, Math.min(visBottom, rawY));

    const band = probeVisualBand(targetY, visLeft, visRight, rawX)
      ?? findVisualBandAtY(targetY, direction, visTop, visBottom, scrollY);
    if (band?.relation === 'before-doc') {
      return hitForDocPos(doc, Selection.atStart(doc).head);
    }
    if (band?.relation === 'after-doc') {
      return hitForDocPos(doc, Selection.atEnd(doc).head);
    }

    const bandLeft = band ? Math.max(visLeft, Math.min(visRight, Math.ceil(band.left) + 1)) : visLeft;
    const bandRight = band ? Math.min(visRight, Math.max(bandLeft, Math.floor(band.right) - 1)) : visRight;
    const probeX = Math.max(bandLeft, Math.min(bandRight, rawX));
    const primaryY = band ? Math.max(visTop, Math.min(visBottom, band.probeY)) : targetY;

    const probeYList = [primaryY];
    if (direction < 0) {
      probeYList.push(Math.min(visBottom, primaryY + 10), Math.min(visBottom, primaryY + 24));
    } else if (direction > 0) {
      probeYList.push(Math.max(visTop, primaryY - 10), Math.max(visTop, primaryY - 24));
    } else if (band) {
      const midY = Math.max(visTop, Math.min(visBottom, (band.top + band.bottom) / 2));
      if (Math.abs(midY - primaryY) >= 2) probeYList.push(midY);
    }

    for (const py of probeYList) {
      try {
        const hit = view.posAtCoords({ left: probeX, top: py });
        if (hit && typeof hit.pos === 'number') return hit;
      } catch (_) {}
    }

    if (band?.elements?.length) {
      const edgeEl = rawX > band.right ? band.elements[band.elements.length - 1] : band.elements[0];
      const domOffset = rawX > band.right ? edgeEl.childNodes.length : 0;
      try {
        const domPos = view.posAtDOM(edgeEl, domOffset);
        if (typeof domPos === 'number') return hitForDocPos(doc, domPos);
      } catch (_) {}
    }

    return null;
  }

  function applyProjectedDragHit(hit) {
    if (!view || !hit || typeof hit.pos !== 'number') return false;
    const mouseDown = view.input?.mouseDown;
    if (mouseDown && typeof mouseDown.select === 'function') {
      // Draggable-Objekte (Bilder) und Ziehversuche aus bestehender Auswahl gehören
      // dem nativen Drag-and-drop; `mightDrag` darf hier nicht überschrieben werden.
      if (mouseDown.mightDrag) return false;
      mouseDown.didMove = true;
      const prevSel = view.state.selection;
      mouseDown.select(hit, false);
      if (!view.state.selection.eq(prevSel)) {
        mouseDragTookOver = true;
        syncProseMirrorSelectionToDOM({ force: true });
        reportTableContext();
      }
      return true;
    }

    const anchorPos = typeof mouseDragAnchor === 'number'
      ? mouseDragAnchor
      : view.state.selection.anchor;
    if (typeof anchorPos !== 'number') return false;
    try {
      const doc = view.state.doc;
      const $anchor = doc.resolve(Math.max(0, Math.min(anchorPos, doc.content.size)));
      const $head = doc.resolve(Math.max(0, Math.min(hit.pos, doc.content.size)));
      const sel = TextSelection.between($anchor, $head);
      if (!view.state.selection.eq(sel)) {
        mouseDragTookOver = true;
        view.dispatch(view.state.tr.setSelection(sel).setMeta('pointer', true).setMeta('addToHistory', false));
        syncProseMirrorSelectionToDOM({ force: true });
        reportTableContext();
      }
      return true;
    } catch (_) {
      return false;
    }
  }

  function updateDragSelectionForPoint(rawX, rawY, scrollY, maxScroll) {
    const hit = resolveProjectedDragHit(rawX, rawY, scrollY, maxScroll);
    if (!hit) return false;
    return applyProjectedDragHit(hit);
  }

  function startDragAutoScroll() {
    if (dragAutoScrollFrame !== null) return;
    dragAutoScrollLastTime = 0;
    const step = now => {
      dragAutoScrollFrame = null;
      if (!selectingWithMouse || !mouseDragLast || !view || !root || fenced || composing || domObserverPausedForOversizedTable) {
        dragAutoScrollLastTime = 0;
        return;
      }
      const { vh, maxScroll } = viewportScrollMetrics();
      if (vh <= 0) {
        dragAutoScrollLastTime = 0;
        return;
      }
      const y = mouseDragLast.y;
      let direction = 0;
      let overshoot = 0;
      if (y < 0) {
        direction = -1;
        overshoot = -y;
      } else if (y >= vh) {
        direction = 1;
        overshoot = y - vh;
      } else {
        dragAutoScrollLastTime = 0;
        return;
      }
      const dt = dragAutoScrollLastTime ? Math.min(0.05, Math.max(0.004, (now - dragAutoScrollLastTime) / 1000)) : (1 / 60);
      dragAutoScrollLastTime = now;
      const speedPxPerSec = Math.min(2200, 180 + overshoot * 14);
      const currentY = window.scrollY || 0;
      let nextY = currentY + direction * speedPxPerSec * dt;
      if (direction < 0) {
        nextY = nextY <= 2 ? 0 : Math.max(0, nextY);
      } else {
        nextY = nextY >= maxScroll - 2 ? maxScroll : Math.min(maxScroll, nextY);
      }
      const attemptedScroll = Math.abs(nextY - currentY) >= 0.5;
      if (attemptedScroll) {
        window.scrollTo(window.scrollX || 0, nextY);
      }
      const afterY = window.scrollY || 0;
      const noProgress = attemptedScroll && Math.abs(afterY - currentY) < 0.5;
      const effectiveMaxScroll = noProgress && direction > 0 ? afterY : maxScroll;
      updateDragSelectionForPoint(mouseDragLast.x, mouseDragLast.y, afterY, effectiveMaxScroll);
      const atLimit = noProgress || (direction < 0 && afterY <= 0) || (direction > 0 && afterY >= maxScroll - 0.5);
      if (!atLimit) {
        dragAutoScrollFrame = requestAnimationFrame(step);
      } else {
        dragAutoScrollLastTime = 0;
      }
    };
    dragAutoScrollFrame = requestAnimationFrame(step);
  }

  function installDOMListeners(targetRoot) {
    if (!listenersInstalledOnRoot.has(targetRoot)) {
      listenersInstalledOnRoot.add(targetRoot);
      targetRoot.addEventListener(
        'keydown',
        event => {
          if (event.isComposing) return;
          if (tables?.rejectOversizedTabAtDOM(event)) {
            event.preventDefault();
            event.stopImmediatePropagation();
            try {
              view?.domObserver?.observer?.takeRecords?.();
              if (Array.isArray(view?.domObserver?.queue)) view.domObserver.queue.length = 0;
              view?.domObserver?.stop?.();
              domObserverPausedForOversizedTable = true;
            } catch (_) {}
            return;
          }
          resumeDomObserverIfPaused();
          // DOM-Mutationen und -Auswahl VOR ProseMirrors `domObserver.forceFlush()`
          // auflösen; DOM-Auswahl im fokussierten Zustand nur bei echter Abweichung nachziehen.
          const selChanged = syncFromDOM();
          if (!view?.hasFocus?.() || selChanged) {
            syncProseMirrorSelectionToDOM({ force: true });
          }
        },
        true
      );
      targetRoot.addEventListener('pointerdown', () => {
        resumeDomObserverIfPaused();
      });
      targetRoot.addEventListener(
        'mousedown',
        e => {
          if (e.button === 0) {
            lastPointerDown = { draggingOutside: false };
          }
        },
        true
      );
      targetRoot.addEventListener('mousedown', e => {
        if (e.button === 0) {
          mouseDragGestureId++;
          selectingWithMouse = true;
          mouseDragStart = { x: e.clientX, y: e.clientY };
          mouseDragLast = { x: e.clientX, y: e.clientY };
          mouseDragMoved = false;
          // Erst ein echtes `mousemove` mit gedrückter Primärtaste markiert den
          // Nicht-Synthetik-Pfad (AppKit-Synthetik liefert teils mousedown buttons:1,
          // danach mousemove buttons:0).
          mouseDragHadButtons = false;
          mouseDragTookOver = false;
          stopDragAutoScroll();
          // Nach ProseMirrors mousedown-Handler stehen Drag-Art und Anker fest.
          mouseDragNative = !!view?.input?.mouseDown?.mightDrag;
          const currentAnchor = view?.state?.selection?.anchor;
          if (e.shiftKey && typeof currentAnchor === 'number') {
            mouseDragAnchor = currentAnchor;
          } else {
            try {
              const coords = view?.posAtCoords?.({ left: e.clientX, top: e.clientY });
              mouseDragAnchor = coords && typeof coords.pos === 'number'
                ? coords.pos
                : (typeof currentAnchor === 'number' ? currentAnchor : null);
            } catch (_) {
              mouseDragAnchor = typeof currentAnchor === 'number' ? currentAnchor : null;
            }
          }
        }
        clipboardSelectionGeneration++;
      });
      targetRoot.addEventListener(
        'dragstart',
        () => {
          stopDragAutoScroll();
          selectingWithMouse = false;
          mouseDragAnchor = null;
          mouseDragStart = null;
          mouseDragLast = null;
          mouseDragMoved = false;
          mouseDragHadButtons = false;
          mouseDragNative = false;
          mouseDragTookOver = false;
          if (tables) tables.selectingWithMouse = false;
        },
        true
      );
      targetRoot.addEventListener('keydown', event => {
        if (
          ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'PageUp', 'PageDown'].includes(event.key) ||
          ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'a')
        ) {
          clipboardSelectionGeneration++;
        }
        if (event.metaKey || event.ctrlKey || ['Enter', 'Backspace', 'Delete', 'Tab', 'ArrowUp', 'ArrowDown'].includes(event.key)) {
          diagnostics.pushDiagnosticEvent('keydown', {
            key: sanitizeDiagnosticKey(event.key, !!(event.metaKey || event.ctrlKey)),
            meta: event.metaKey,
            ctrl: event.ctrlKey,
            shift: event.shiftKey,
            alt: event.altKey,
            sel: diagnostics.selectionSummary(view)
          });
        }
        if (!['Shift', 'Alt', 'Control', 'Meta'].includes(event.key)) {
          lastPointerDown = null;
          stopDragAutoScroll();
          if (selectingWithMouse) {
            selectingWithMouse = false;
            reportTableContext();
          }
        }
      });
    }

    if (!globalListenersInstalled) {
      globalListenersInstalled = true;
      window.addEventListener('pagehide', event => {
        if (event.persisted) return;
        clearPendingEmitTimer();
        stopDragAutoScroll();
        tables?.destroy();
        view?.destroy();
        tables = null;
        view = null;
      });
      const finishMouseSelection = () => {
        stopDragAutoScroll();
        if (selectingWithMouse) {
          const gestureId = mouseDragGestureId;
          const didSyntheticDrag = mouseDragMoved && !mouseDragHadButtons;
          const tookOver = mouseDragTookOver;
          selectingWithMouse = false;
          mouseDragAnchor = null;
          mouseDragStart = null;
          mouseDragLast = null;
          mouseDragMoved = false;
          mouseDragHadButtons = false;
          mouseDragNative = false;
          mouseDragTookOver = false;
          if (tookOver || didSyntheticDrag) {
            try { view?.input?.mouseDown?.done?.(); } catch (_) {}
          }
          if (tables) tables.selectingWithMouse = false;
          if (didSyntheticDrag || tookOver) {
            syncProseMirrorSelectionToDOM({ force: true });
          } else if (!(view?.state?.selection instanceof NodeSelection)) {
            syncDOMSelectionToProseMirror();
          }
          reportTableContext();
          requestAnimationFrame(() => {
            if (gestureId !== mouseDragGestureId) return;
            if (!selectingWithMouse && !fenced && !composing && !domObserverPausedForOversizedTable) {
              if (didSyntheticDrag || tookOver) {
                syncProseMirrorSelectionToDOM({ force: true });
              } else if (!(view?.state?.selection instanceof NodeSelection)) {
                syncDOMSelectionToProseMirror();
              }
              reportTableContext();
            }
          });
        }
      };

      const handleDragPointerMove = (rawX, rawY, { primaryDown, event = null } = {}) => {
        if (!selectingWithMouse || fenced || composing || domObserverPausedForOversizedTable || !view || !root) {
          stopDragAutoScroll();
          return;
        }
        // Native Drag-and-drop-Geste (Bild oder bestehende Textauswahl ziehen) niemals
        // vorzeitig als Textauswahl überschreiben.
        const pmMouseDown = view.input?.mouseDown;
        // Nach einer echten Innenbewegung kann ProseMirror vor dragstart
        // zur Textauswahl wechseln. Bewegungen ohne Tastenbit zählen dabei nicht.
        if (primaryDown && pmMouseDown?.didMove && !pmMouseDown.mightDrag) {
          mouseDragNative = false;
        }
        if (mouseDragNative || pmMouseDown?.mightDrag) {
          mouseDragNative = true;
          // AppKit-Moves ohne Tastenbit dürfen ProseMirrors native Geste nicht beenden.
          if (!primaryDown) event?.stopImmediatePropagation();
          stopDragAutoScroll();
          return;
        }

        mouseDragLast = { x: rawX, y: rawY };
        const { vw, vh, maxScroll } = viewportScrollMetrics();
        const rootRect = root.getBoundingClientRect?.();
        const hasRootRect = !!(rootRect && rootRect.width > 0 && rootRect.height > 0);

        const aboveViewport = rawY < 0;
        const belowViewport = vh > 0 && rawY >= vh;
        const leftOfViewport = rawX < 0;
        const rightOfViewport = vw > 0 && rawX >= vw;
        const outsideViewportVertically = aboveViewport || belowViewport;
        const outsideRoot =
          hasRootRect &&
          (rawX < rootRect.left || rawX > rootRect.right || rawY < rootRect.top || rawY > rootRect.bottom);
        const needsProjectedSelection =
          outsideViewportVertically || leftOfViewport || rightOfViewport || outsideRoot;

        if (lastPointerDown && outsideViewportVertically) {
          lastPointerDown.draggingOutside = true;
        }

        if (primaryDown) {
          mouseDragHadButtons = true;
          if (
            !mouseDragMoved &&
            mouseDragStart &&
            Math.hypot(rawX - mouseDragStart.x, rawY - mouseDragStart.y) >= 4
          ) {
            mouseDragMoved = true;
          }
          if (mouseDragMoved && needsProjectedSelection) {
            if (outsideViewportVertically) {
              startDragAutoScroll();
            } else {
              stopDragAutoScroll();
            }
            if (event) {
              event.preventDefault();
              event.stopImmediatePropagation();
            }
            updateDragSelectionForPoint(rawX, rawY, window.scrollY || 0, maxScroll);
          } else {
            stopDragAutoScroll();
            // Beim Wiedereintritt nach eigener Projektion `lastPos` ungültig machen,
            // damit ProseMirror die nächste Innenposition garantiert übernimmt.
            if (mouseDragTookOver && pmMouseDown) {
              pmMouseDown.lastPos = -1;
            }
          }
          return;
        }

        if (mouseDragHadButtons) {
          finishMouseSelection();
          return;
        }
        if (mouseDragAnchor === null || !mouseDragStart) return;
        // Synthetische `buttons === 0`-Moves abfangen, bevor ProseMirrors `MouseDown.move`
        // die Geste (und damit Doppelklick-/Shift-Anker) über `done()` vorzeitig beendet.
        if (event) {
          event.preventDefault();
          event.stopImmediatePropagation();
        }
        if (!mouseDragMoved && Math.hypot(rawX - mouseDragStart.x, rawY - mouseDragStart.y) < 4) return;
        mouseDragMoved = true;
        if (outsideViewportVertically) {
          startDragAutoScroll();
        } else {
          stopDragAutoScroll();
        }
        if (needsProjectedSelection) {
          updateDragSelectionForPoint(rawX, rawY, window.scrollY || 0, maxScroll);
          return;
        }
        try {
          const head = view.posAtCoords({ left: rawX, top: rawY });
          if (!head || typeof head.pos !== 'number') return;
          applyProjectedDragHit(head);
        } catch (_) {}
      };

      // Synthetische AppKit-Drag-Events kommen in WebKit oft mit `buttons === 0` an;
      // ProseMirror bricht `MouseDown.move` dann sofort ab. Gleichzeitig projiziert
      // dieser Capture-Handler Bewegungen außerhalb des Editor-/Fensterbereichs
      // auf die nächste sichtbare Textzeile und steuert vertikales Auto-Scrollen
      // ausschließlich außerhalb des Viewports (`y < 0` oder `y >= vh`).
      window.addEventListener(
        'mousemove',
        e => {
          handleDragPointerMove(e.clientX, e.clientY, {
            primaryDown: (e.buttons & 1) !== 0,
            event: e
          });
        },
        true
      );
      // Bubble-Phase auf `window`, damit ProseMirrors `document`-mouseup für normale
      // Klicks zuerst läuft und unsere Bereinigung danach zuverlässig aufräumt.
      window.addEventListener('mouseup', finishMouseSelection, false);
      document.addEventListener('pointercancel', finishMouseSelection, true);
      document.documentElement.addEventListener('mouseleave', e => {
        if (!selectingWithMouse) return;
        // Ziehen über beliebige Fensterränder bei gedrückter Maustaste
        // darf die laufende Auswahl und das Auto-Scrollen nicht abbrechen.
        if ((e.buttons & 1) === 0 && mouseDragHadButtons) {
          finishMouseSelection();
        }
      });
      document.addEventListener('selectionchange', () => {
        if (initializing || fenced || composing || selectingWithMouse || domObserverPausedForOversizedTable || !view || !root) return;
        if (view.state.selection instanceof NodeSelection) return;
        const winSel = document.getSelection?.();
        if (!winSel || !winSel.rangeCount || !root.contains(winSel.anchorNode)) return;
        syncDOMSelectionToProseMirror();
        reportTableContext();
      });
      window.addEventListener('blur', finishMouseSelection);
      window.addEventListener(
        'scroll',
        () => {
          if (viewportRestoring || viewportPending) return;
          viewportPending = true;
          requestAnimationFrame(() => {
            viewportPending = false;
            reportViewport();
          });
        },
        { passive: true }
      );
      for (const t of ['wheel', 'pointerdown', 'keydown']) {
        window.addEventListener(
          t,
          () => {
            viewportGeneration++;
            viewportRestoring = false;
          },
          { passive: true }
        );
      }
      if (!window.__fastraDiagnosticErrorsInstalled) {
        window.__fastraDiagnosticErrorsInstalled = true;
        window.addEventListener('error', ev => {
          diagnostics.recordAnomaly('js-error', String(ev.message || 'Unknown JS error'), {
            lineno: ev.lineno,
            colno: ev.colno
          });
        });
        window.addEventListener('unhandledrejection', ev => {
          diagnostics.recordAnomaly('js-rejection', String(ev.reason || 'Unhandled promise rejection'));
        });
      }
    }
  }

  window.fastraVisual = {
    tableContext() {
      return tables?.context?.() || null;
    },
    tableState() {
      return { revision, context: toolbarTableContext() };
    },
    tableCommand(name, value, token) {
      if (name !== 'insertTable') {
        const winSel = document.getSelection?.();
        const aNode = winSel?.anchorNode;
        const tableEl = (aNode?.nodeType === 1 ? aNode : aNode?.parentElement)?.closest?.('table');
        if (tableEl && root?.contains(tableEl) && (tableEl.getAttribute('data-md-table') !== 'gfm' || tableEl.querySelector('[colspan],[rowspan],table'))) {
          return { ok: false, reason: 'html' };
        }
      }
      syncFromDOM();
      view?.focus?.();
      const res = tables?.command?.(name, value, token);
      emitChangeIfNeeded();
      return res;
    },
    canUndo() {
      return view ? getHistoryState(view.state).canUndo : false;
    },
    canRedo() {
      return view ? getHistoryState(view.state).canRedo : false;
    },
    historyState() {
      return view ? getHistoryState(view.state) : { canUndo: false, canRedo: false, undoDepth: 0, redoDepth: 0 };
    },
    undo() {
      return runHistory('undo');
    },
    redo() {
      return runHistory('redo');
    },
    setFailed() {
      failed = true;
      updateFence();
    },
    outlinePosition,
    outlineSnapshot() {
      const nodes = outlineHeadings();
      if (nodes.length > 10000) return { ok: false, reason: 'limit' };
      const enc = new TextEncoder();
      let bytes = 0;
      const headings = [];
      for (const node of nodes) {
        const title = node.textContent.trim();
        const len = enc.encode(title).length;
        bytes += len;
        if (len > 16384 || bytes > 2097152) return { ok: false, reason: 'limit' };
        headings.push({ level: Number(node.tagName.slice(1)), title });
      }
      return { ok: true, session, revision, index: outlinePosition(), headings };
    },
    revealHeading(index) {
      if (composing || !view) return false;
      const headings = outlineHeadings();
      const heading = index >= 0 ? headings[index] : null;
      if (index >= 0 && !heading) return false;
      view.focus();
      if (heading) {
        try {
          const pos = view.posAtDOM(heading, 0);
          applyTransaction(view.state.tr.setSelection(TextSelection.near(view.state.doc.resolve(pos))), { allowFenced: true });
        } catch (_) {}
        heading.scrollIntoView?.({ block: 'center' });
      } else {
        applyTransaction(view.state.tr.setSelection(Selection.atStart(view.state.doc)), { allowFenced: true });
        window.scrollTo?.(0, 0);
      }
      return true;
    },
    async start(configuration) {
      if (failed) return false;
      initializing = true;
      const nextRoot = document.getElementById('fastra-visual');
      if (session !== configuration.session) {
        nativeActionIDs.clear();
        originals.clear();
        contexts.clear();
        imageUrlOverrides.clear();
        unresolvedImageSources.clear();
      }
      trackUnresolvedImages = configuration.trackUnresolvedImages === true;
      const sameMountedSession =
        !!view &&
        view.dom === nextRoot &&
        root === nextRoot &&
        session === configuration.session &&
        nextRoot?.classList?.contains('ProseMirror');

      session = configuration.session;
      root = nextRoot;
      lastReportedTableKey = null;
      updateFence();

      const until = Date.now() + 5000;
      while (!document.documentElement.hasAttribute('data-fastra-enhanced')) {
        if (Date.now() >= until) {
          failed = true;
          initializing = false;
          updateFence();
          return false;
        }
        await new Promise(r => setTimeout(r, 10));
      }

      clipboardLimit = configuration.clipboardLimit || 0;
      sourceReplacementEnabled = configuration.sourceReplacements === true;
      if (sourceReplacementEnabled) {
        sourceContextBytes = new TextEncoder().encode(configuration.markdown).length + root.innerHTML.length + 256;
      }

      if (sameMountedSession && serialize() === configuration.markdown) {
        publishedMutationVersion = docMutationVersion;
        await restoreViewport(configuration.viewport);
        initializing = false;
        updateFence();
        notifyHistoryAndOutline();
        return true;
      }

      base = configuration.markdown;
      originals.clear();
      contexts.clear();
      Object.keys(opaqueSources).forEach(k => delete opaqueSources[k]);
      Object.assign(opaqueSources, configuration.opaqueSources || {});

      root.querySelectorAll('img').forEach(img => {
        const token = img.getAttribute('src')?.split('/').pop();
        const tx = configuration.imageTransactions?.[token];
        if (tx) img.dataset.mdImageTransaction = tx;
      });

      const { doc, parsedGroups } = parseDocumentContainer(root, configuration.blocks, {
        schema,
        mdContext: '',
        ownerDocument: document
      });
      buildContextEntry(configuration, '', parsedGroups, originals, contexts, opaqueSources);

      if (trackUnresolvedImages) doc.descendants(rememberUnresolvedImage);
      createEditorView(doc, root);
      root.setAttribute('role', 'textbox');
      root.setAttribute('aria-multiline', 'true');
      installDOMListeners(root);

      lastImageTransactions = JSON.stringify(collectOrderedImageTransactions(view.state.doc));
      emittedEditorState = view.state;
      publishedMutationVersion = docMutationVersion;
      diagnostics.pushDiagnosticEvent('start', {
        blockCount: (configuration.blocks || []).length,
        markdownLen: base.length,
        empty: !base.length
      });

      if (serialize() !== base) {
        failed = true;
        initializing = false;
        updateFence();
        return false;
      }

      await restoreViewport(configuration.viewport);
      initializing = false;
      updateFence();
      root.focus({ preventScroll: true });
      if (configuration.viewport) {
        await restoreViewport(configuration.viewport);
      }
      notifyHistoryAndOutline();
      return true;
    },
    command(command, value) {
      if (fenced || failed || composing || !view) return false;
      resumeDomObserverIfPaused();
      if (command === 'delete') {
        lastInputType = 'deleteContentBackward';
      } else if (command !== 'undo' && command !== 'redo') {
        lastInputType = '';
      }
      syncFromDOM();
      const beforeTextLen = diagnostics.visibleTextLength();
      const selBefore = diagnostics.selectionSummary(view);
      const hadNonEmptySelection = !view.state.selection.empty;
      diagnostics.pushDiagnosticEvent('command', { command, beforeTextLen, sel: selBefore });

      try {
        const res = executeVisualCommand(view, command, value, {
          schema,
          tableEditor: tables,
          postMessage,
          session,
          onHistoryCommand: dir => runHistory(dir)
        });
        if (!res.executed) {
          if (!['protected', 'table', 'idempotent', 'empty-history'].includes(res.reason)) {
            diagnostics.recordAnomaly('command-noop', `Command ${command} had no effect`, { command });
          }
          return false;
        }
        syncProseMirrorSelectionToDOM({ force: true });
        const afterTextLen = diagnostics.visibleTextLength();
        const checkTextLoss = [
          'bold', 'italic', 'code', 'highlight', 'strike',
          'heading1', 'heading2', 'heading3', 'heading4', 'heading5', 'heading6',
          'plainParagraph', 'bulletList', 'orderedList', 'taskList', 'quote', 'link'
        ].includes(command) || (command === 'hardBreak' && !hadNonEmptySelection);
        emitChangeIfNeeded();
        if (checkTextLoss && afterTextLen < beforeTextLen) {
          diagnostics.recordAnomaly(
            'unexpected-text-loss',
            `Command ${command} reduced visible text (${beforeTextLen} -> ${afterTextLen})`,
            { command, beforeTextLen, afterTextLen }
          );
        }
        return true;
      } catch (err) {
        diagnostics.recordAnomaly('command-exception', `Command ${command} threw: ${err?.message || err}`, { command });
        throw err;
      }
    },
    adoptDocumentURL(addresses, expectedSession) {
      if (!view || expectedSession !== session) return;
      trackUnresolvedImages = false;
      unresolvedImageSources.clear();
      this.refreshImageSources(addresses, null, expectedSession);
    },
    refreshImageSources(addresses, transactions, expectedSession = session) {
      if (!view || expectedSession !== session) return;
      const txMap = transactions && !Array.isArray(transactions) && typeof transactions === 'object' ? transactions : null;
      const txSet = Array.isArray(transactions) ? new Set(transactions) : null;
      const allowedImage = node => !txSet || txSet.has(node.attrs.imageTransaction);
      if (!txSet) {
        for (const [srcKey, url] of Object.entries(addresses || {})) {
          if (typeof url === 'string' && url) imageUrlOverrides.set(srcKey, url);
        }
      }
      const tr = view.state.tr.setMeta('addToHistory', false).setMeta('fastraAllowFenced', true);
      let previewOnly = true;
      view.state.doc.descendants((node, pos) => {
        if (node.type.name === 'image') {
          const mdSrc = node.attrs.mdSrc;
          const oldSrc = node.attrs.src;
          const nextTx = (mdSrc && txMap?.[mdSrc]) || node.attrs.imageTransaction;
          const mappedSrc = allowedImage(node)
            ? (addresses?.[oldSrc] || (mdSrc && addresses?.[mdSrc]) || oldSrc)
            : oldSrc;
          if (oldSrc && mappedSrc && mappedSrc !== oldSrc) {
            imageUrlOverrides.set(oldSrc, mappedSrc);
          }
          if (nextTx !== node.attrs.imageTransaction || mappedSrc !== oldSrc) {
            // Reine Vorschau-Token-Wechsel ändern weder imageTransaction noch den
            // serialisierten Markdown-Pfad (serializer.js nutzt ohne mdSrc das src).
            if (nextTx !== node.attrs.imageTransaction || mdSrc == null) {
              previewOnly = false;
            }
            tr.setNodeMarkup(pos, null, {
              ...node.attrs,
              src: mappedSrc,
              imageTransaction: nextTx
            });
          }
        }
        return true;
      });
      if (tr.docChanged) {
        if (previewOnly) tr.setMeta('fastraPreviewOnly', true);
        view.dispatch(tr);
      } else {
        applyStoredImageOverrides(view.state.doc, allowedImage);
      }
    },
    updateLocalImages(mapping) {
      if (!view || !mapping) return;
      const tr = view.state.tr.setMeta('addToHistory', false).setMeta('fastraAllowFenced', true);
      let previewOnly = true;
      view.state.doc.descendants((node, pos) => {
        if (node.type.name !== 'image') return true;
        // Token im aktuellen Knoten-URI zuerst prüfen, Rohpfad nur als sekundäre
        // Gegenprobe nutzen, damit Undo alte Bildversionen nicht überschreibt (Sol #5).
        const token = extractUriToken(node.attrs.src);
        let entry = token ? mapping[token] : null;
        if (entry && typeof entry === 'object' && entry.raw && node.attrs.mdSrc && entry.raw !== node.attrs.mdSrc) {
          entry = null;
        }
        const nextUri = typeof entry === 'string' ? entry : entry?.uri;
        if (nextUri && nextUri !== node.attrs.src) {
          if (node.attrs.mdSrc == null) previewOnly = false;
          tr.setNodeMarkup(pos, null, { ...node.attrs, src: nextUri });
        }
        return true;
      });
      if (tr.docChanged) {
        if (previewOnly) tr.setMeta('fastraPreviewOnly', true);
        view.dispatch(tr);
      }
    },
    exportClipboardHTML(key, replacements) {
      if (key !== clipboardBookmark || !copiedHTML) return null;
      const copy = copiedHTML.cloneNode(true);
      for (const img of copy.querySelectorAll('img')) {
        const data = replacements?.[img.getAttribute('src')];
        if (!data?.startsWith('data:image/')) return null;
        img.setAttribute('src', data);
      }
      return copy.innerHTML;
    },
    caretClipboard(x, y) {
      if (!view) return null;
      const coords = view.posAtCoords({ left: x, top: y });
      if (!coords) return null;
      applyTransaction(view.state.tr.setSelection(TextSelection.near(view.state.doc.resolve(coords.pos))), { allowFenced: true });
      return window.fastraVisual.bookmarkClipboard();
    },
    caret(x, y) {
      if (!view) return null;
      const coords = view.posAtCoords({ left: x, top: y });
      if (!coords) return null;
      applyTransaction(view.state.tr.setSelection(TextSelection.near(view.state.doc.resolve(coords.pos))), { allowFenced: true });
      return window.fastraVisual.bookmark();
    },
    bookmark(existing) {
      if (!view) return null;
      if (existing) return bookmarks.has(existing) ? existing : null;
      syncFromDOM();
      const key = String(++bookmarkID);
      bookmarks.set(key, {
        selectionJSON: view.state.selection.toJSON(),
        base: serialize()
      });
      return key;
    },
    bookmarkClipboard() {
      const key = window.fastraVisual.bookmark();
      const saved = bookmarks.get(key);
      if (saved) {
        saved.clipboardSelection = observeClipboardSelection();
        saved.clipboardSelectionGeneration = clipboardSelectionGeneration;
      }
      return key;
    },
    validateClipboardBookmark(key) {
      const saved = bookmarks.get(key);
      return !!saved && saved.base === serialize() && currentClipboardSelection(saved);
    },
    clipboardState() {
      const imageTransactions = view ? collectImageTransactions(view.state.doc) : [];
      return { markdown: serialize(), revision, imageTransactions };
    },
    discardBookmark(key) {
      return bookmarks.delete(key);
    },
    insertBookmarked(key, html, atoms, transaction, imageSources, singleLine = false, imageEnding = null) {
      if (fenced || failed || composing || !view) return false;
      const saved = bookmarks.get(key);
      bookmarks.delete(key);
      if (!saved || saved.base !== serialize() || !currentClipboardSelection(saved)) return false;

      const template = document.createElement('template');
      template.innerHTML = html;
      if (transaction) {
        template.content.querySelectorAll('img').forEach(n => {
          const src = n.getAttribute('src');
          if (!imageSources?.includes(src)) return;
          n.dataset.mdSrc = n.dataset.mdSrc || src;
          n.dataset.mdImageTransaction = transaction;
          if (imageEnding === 'crlf' || imageEnding === 'cr') n.dataset.mdImageEnding = imageEnding;
        });
      }

      const sel = Selection.fromJSON(view.state.doc, saved.selectionJSON);
      if (isCodeSelection(sel)) {
        if (transaction && imageSources?.length) return false;
        return insertPlainText(sel, clipboardPlainText(html));
      }
      const slice = buildPasteSlice(template.innerHTML);
      if (!slice) return false;
      const tr = closeHistory(view.state.tr.setSelection(sel));
      if (singleLine && tables?.context?.()) {
        const { $from, $to } = sel;
        if (tables.context().reason || !$from.sameParent($to) ||
            ![schema.nodes.table_cell, schema.nodes.table_header].includes($from.parent.type) ||
            !$from.parent.type.validContent(slice.content)) return false;
      }
      tr.replaceSelection(slice).scrollIntoView();
      if (!tr.docChanged) return false;
      Object.assign(opaqueSources, atoms || {});
      applyTransaction(tr, { inputType: 'insertFromPaste' });
      return true;
    },
    async replaceSource(expected, html, configuration, prefix) {
      if (!sourceReplacementEnabled || !view) return 'unsupported';
      if (composing || fenced) return 'busy';
      if (serialize() !== expected) return 'stale';
      const cost = new TextEncoder().encode(configuration.markdown).length + new TextEncoder().encode(html).length + 256;
      if (contexts.has(prefix) || sourceContextBytes + cost > MAX_SOURCE_CONTEXT_BYTES) return 'limit';

      const holder = document.createElement('div');
      holder.innerHTML = html;
      const ownedImages = new Map();
      view.state.doc.descendants(n => {
        if (n.type === schema.nodes.image && n.attrs.mdSrc && n.attrs.imageTransaction) {
          ownedImages.set(n.attrs.mdSrc, n.attrs.imageTransaction);
        }
        return true;
      });
      holder.querySelectorAll('img[data-md-src]').forEach(n => {
        const tx = ownedImages.get(n.getAttribute('data-md-src'));
        if (tx) n.dataset.mdImageTransaction = tx;
      });

      if (holder.querySelector('pre > code.language-mermaid') && window.fastraEnhanceMarkdown) {
        // Der Renderer benötigt verbundene DOM-Knoten, bevor ProseMirror sie als Atom übernimmt.
        const owner = view;
        const ownerSession = session;
        holder.style.cssText = 'position:fixed;left:-100000px;visibility:hidden;pointer-events:none';
        document.body.append(holder);
        try {
          await window.fastraEnhanceMarkdown(holder);
        } finally {
          holder.remove();
        }
        if (owner !== view || ownerSession !== session || composing || fenced ||
            serialize() !== expected || contexts.has(prefix) || sourceContextBytes + cost > MAX_SOURCE_CONTEXT_BYTES) return 'stale';
      }

      const { doc: parsedDoc, parsedGroups } = parseDocumentContainer(holder, configuration.blocks, {
        schema,
        mdContext: prefix,
        ownerDocument: document
      });

      // Probe in isolierten Hilfsmengen ausführen, damit ein fehlgeschlagenes
      // `replaceSource` weder `originals`, `opaqueSources` noch das Bytebudget belastet (Astra #12).
      const trialContexts = new Map(contexts);
      const trialOriginals = new Map(originals);
      const trialOpaque = Object.assign(Object.create(null), opaqueSources);
      buildContextEntry(configuration, prefix, parsedGroups, trialOriginals, trialContexts, trialOpaque);

      const trial = serializeDocument(parsedDoc, {
        contexts: trialContexts,
        originals: trialOriginals,
        opaqueSources: trialOpaque
      });
      if (trial !== configuration.markdown) {
        return 'incomplete';
      }

      const confirmedContext = trialContexts.get(prefix);
      contexts.set(prefix, confirmedContext);
      for (const [k, v] of trialOriginals.entries()) originals.set(k, v);
      Object.assign(opaqueSources, trialOpaque);
      sourceContextBytes += cost;

      const prevDoc = view.state.doc;
      const tr = view.state.tr;
      tr.replaceWith(0, prevDoc.content.size, parsedDoc.content);
      tr.setDocAttribute('sourceContext', prefix);
      tr.setSelection(Selection.atStart(tr.doc));
      applyTransaction(closeHistory(tr), { inputType: 'replaceSource' });

      if (serialize() !== configuration.markdown) {
        actionFenced = true;
        updateFence();
        return 'insert';
      }
      return true;
    },
    requestClipboardCopy(cut = false) {
      if (!view) return;
      syncDOMSelectionToProseMirror();
      view.focus();
      (view.dom || root)?.dispatchEvent(new Event(cut ? 'cut' : 'copy', { bubbles: true, cancelable: true }));
    },
    requestClipboardPaste(plain = false) {
      if (!fenced) {
        postMessage({
          kind: 'linuxPaste',
          session,
          bookmark: window.fastraVisual.bookmarkClipboard(),
          plain
        });
      }
    },
    inspectClipboardHTML(html) {
      const tempOpaque = Object.create(null);
      const cleaned = inspectAndCleanClipboardHTML(html, true, document, {
        opaqueSources: tempOpaque,
        existingOpaqueSources: opaqueSources
      });
      if (cleaned.ok && cleaned.images.length) {
        const nodes = parseHTMLToNodes(cleaned.html, { schema, ownerDocument: document });
        const doc = schema.nodes.doc.create(null, nodes.length ? nodes : undefined);
        const markdown = serializeDocument(doc, { contexts: new Map(), originals: new Map(), opaqueSources: { ...opaqueSources, ...tempOpaque } });
        return {
          ok: true,
          markdown,
          url: 'file:///fastra-html-clipboard/Clipboard.md',
          images: cleaned.images
        };
      }
      return cleaned;
    },
    insertClipboardHTML(key, html) {
      const pastedOpaque = Object.create(null);
      const cleaned = inspectAndCleanClipboardHTML(html, false, document, {
        opaqueSources: pastedOpaque,
        existingOpaqueSources: opaqueSources
      });
      if (!cleaned.ok) {
        bookmarks.delete(key);
        return cleaned;
      }
      return {
        ok: window.fastraVisual.insertBookmarked(key, cleaned.html, pastedOpaque, null, [], false),
        reason: 'stale'
      };
    },
    insertClipboardText(key, text) {
      const saved = bookmarks.get(key);
      bookmarks.delete(key);
      if (fenced || failed || composing || !view || !saved || saved.base !== serialize() || !currentClipboardSelection(saved)) return false;
      const sel = Selection.fromJSON(view.state.doc, saved.selectionJSON);
      if (!text) return false;
      if (!view.state.selection.eq(sel)) view.dispatch(view.state.tr.setSelection(sel));
      const tableResult = tables?.pasteText(text);
      return tableResult ?? insertPlainText(sel, text);
    },
    cancelClipboard() {
      if (clipboardBookmark !== null) {
        window.fastraVisual.completeClipboard(clipboardBookmark, false, false);
      }
    },
    completeClipboard(key, cut, succeeded) {
      if (key !== clipboardBookmark || !view) return false;
      const saved = bookmarks.get(key);
      bookmarks.delete(key);
      const unchanged = saved && saved.base === serialize();
      copiedHTML = null;
      clipboardBookmark = null;
      updateFence();
      if (cut && succeeded && unchanged) {
        const sel = Selection.fromJSON(view.state.doc, saved.selectionJSON);
        if (!sel.empty) {
          applyTransaction(view.state.tr.setSelection(sel).deleteSelection().scrollIntoView(), { inputType: 'deleteByCut' });
        }
      }
      return !!unchanged;
    },
    async updateStyle(font, size, dark) {
      document.body.style.setProperty('--fastra-copy-border', dark ? '#484848' : '#D7D7D7');
      document.body.style.setProperty('--fastra-copy-background', dark ? '#333333' : '#ECECEC');
      let sheet = document.getElementById('fastra-visual-style');
      if (!sheet) {
        sheet = document.createElement('style');
        sheet.id = 'fastra-visual-style';
        document.head.append(sheet);
      }
      const family = font === 'System'
        ? '-apple-system, BlinkMacSystemFont, sans-serif'
        : `${JSON.stringify(font)}, -apple-system, sans-serif`;
      sheet.textContent =
        `body{font-family:${family};font-size:${size}px;color:${dark ? '#F2F2F2' : '#363636'};background:${dark ? '#171717' : '#FFFFFF'}}` +
        `h1,h2,h3,h4,h5,h6{color:inherit}` +
        `blockquote,pre.mermaid-error::before{color:${dark ? '#A8A8A8' : '#737373'}}` +
        `a{color:${dark ? '#8BB7F2' : '#3F69A8'}}` +
        `code,pre{background:${dark ? '#333333' : '#ECECEC'}}` +
        `td,th,blockquote,hr{border-color:${dark ? '#484848' : '#D7D7D7'}}` +
        `mark{background:${dark ? '#665200' : '#FFEE9A'};color:inherit}`;
      window.fastraMarkdownPresentation?.update?.();
      await window.fastraUpdateMarkdownTheme?.(root, dark);
      window.fastraMarkdownPresentation?.update?.();
    },
    prepareAction(expectedSession, actionID, retryAfterComposition = false) {
      const isNative = arguments.length !== 0;
      if (isNative && (arguments.length < 2 || arguments.length > 3 || expectedSession !== session || typeof actionID !== 'string' || !actionID.length || nativeActionIDs.has(actionID))) {
        return null;
      }
      if (initializing || failed) return null;
      if (composing) {
        if (retryAfterComposition) notifyCompositionEnd = true;
        return { composing: true };
      }
      // Ausstehende DOM-Eingaben synchron einlesen, BEVOR die Sperre aktiviert wird (Astra #4).
      syncFromDOM();
      emitChangeIfNeeded();

      if (isNative) nativeActionIDs.add(actionID);
      else actionFenced = true;
      if (clipboardBookmark !== null) {
        bookmarks.delete(clipboardBookmark);
        clipboardBookmark = null;
      }
      updateFence();

      const imageTransactions = view ? collectImageTransactions(view.state.doc) : [];
      const snapshot = {
        markdown: serialize(),
        revision,
        imageTransactions,
        inputType: emittedInputType,
        imageFenceRevision,
        viewport: viewportPosition(),
        historyState: view ? getHistoryState(view.state) : { canUndo: false, canRedo: false, undoDepth: 0, redoDepth: 0 }
      };
      if (isNative) {
        snapshot.session = session;
        snapshot.actionID = actionID;
        snapshot.mutationVersion = docMutationVersion;
        if (trackUnresolvedImages) snapshot.unresolvedImageSources = [...unresolvedImageSources];
      }
      return snapshot;
    },
    compareSaveAppearance(expectedSession, actionID, expectedRevision, html, expectedMutationVersion) {
      if (expectedSession !== session || !nativeActionIDs.has(actionID) || revision !== expectedRevision) return null;
      if (docMutationVersion !== expectedMutationVersion) return null;
      return { outcome: diagnostics.compareSave(html), mutationVersion: docMutationVersion };
    },
    inspectAppearance(expectedSession, expectedRevision, html) {
      if (
        expectedSession !== session ||
        revision !== expectedRevision ||
        composing ||
        pendingEmitTimer !== null ||
        docMutationVersion !== publishedMutationVersion
      ) return null;
      return { ...diagnostics.inspect(html), mutationVersion: docMutationVersion };
    },
    diagnosticReport(includeContent = false) {
      return diagnostics.report(includeContent);
    },
    completeAction(expectedSession, actionID) {
      if (expectedSession !== session) return;
      if (arguments.length === 1) {
        actionFenced = false;
      } else {
        if (arguments.length !== 2 || typeof actionID !== 'string' || !actionID.length || !nativeActionIDs.delete(actionID)) {
          return;
        }
      }
      updateFence();
    },
    completeImageAction(expectedSession, expectedRevision) {
      if (expectedSession !== session || expectedRevision !== imageFenceRevision) return;
      imageFenceRevision = null;
      lastPreOpSnapshot = null;
      updateFence();
    },
    rollbackImageChange(expectedRevision, previous) {
      if (!view || expectedRevision !== imageFenceRevision) return false;
      if (lastPreOpSnapshot?.revision === expectedRevision && lastPreOpSnapshot.markdown === previous) {
        // Exakten EditorState inkl. Doc, Selection & History atomar wiederherstellen (Astra #14).
        view.updateState(lastPreOpSnapshot.editorState);
        emittedEditorState = view.state;
        publishedMutationVersion = docMutationVersion;
        base = previous;
        lastImageTransactions = JSON.stringify(collectOrderedImageTransactions(view.state.doc));
        lastPreOpSnapshot = null;
        lastInputType = '';
        updateFence();
        notifyHistoryAndOutline();
        return true;
      }
      return false;
    },
    viewport: viewportPosition,
    markdown: serialize,
    flush: () => {
      flushingDom = true;
      try {
        syncFromDOM();
        if (view && root && (fenced || !view.editable)) {
          // Während aktiver Sperre (`editable: false`) stoppt ProseMirror den DOMObserver;
          // direkte DOM-Bildentfernungen vor `flush()` gezielt nachsynchronisieren (`5334`).
          const liveTx = new Set(
            Array.from(root.querySelectorAll('img[data-md-image-transaction]'), n => n.dataset.mdImageTransaction)
          );
          const missingRanges = [];
          view.state.doc.descendants((node, pos) => {
            if (node.type === schema.nodes.image && node.attrs.imageTransaction && !liveTx.has(node.attrs.imageTransaction)) {
              missingRanges.push([pos, pos + node.nodeSize]);
            }
            return true;
          });
          if (missingRanges.length) {
            const tr = view.state.tr;
            for (let i = missingRanges.length - 1; i >= 0; i--) {
              tr.delete(missingRanges[i][0], missingRanges[i][1]);
            }
            applyTransaction(tr, { allowFenced: true });
          }
        }
      } finally {
        flushingDom = false;
      }
      emitChangeIfNeeded();
    }
  };

  return window.fastraVisual;
}
