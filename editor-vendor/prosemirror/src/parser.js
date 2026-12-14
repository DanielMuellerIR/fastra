import { DOMParser, Fragment } from 'prosemirror-model';
import { schema as defaultSchema, INLINE_HTML_TAGS } from './schema.js';

const UPPER_INLINE_HTML_TAGS = INLINE_HTML_TAGS.map(tag => tag.toUpperCase());
const INLINE_WRAP_TAGS = new Set(['STRONG', 'B', 'EM', 'I', 'MARK', 'DEL', 'S', 'STRIKE', 'SPAN', 'FONT']);
const ALLOWED_PASTE_ATTRS = new Set(['href', 'src', 'alt', 'title', 'align', 'colspan', 'rowspan', 'span', 'start', 'type', 'checked', 'data-md-table', 'data-task']);
const ALLOWED_CLIPBOARD_TAGS = new Set([
  'P', 'DIV', 'BR', 'STRONG', 'B', 'EM', 'I', 'MARK', 'DEL', 'S', 'STRIKE',
  ...UPPER_INLINE_HTML_TAGS,
  'H1', 'H2', 'H3', 'H4', 'H5', 'H6', 'UL', 'OL', 'LI', 'BLOCKQUOTE',
  'PRE', 'CODE', 'A',
  'TIME', 'DL', 'DT', 'DD', 'FIGURE', 'FIGCAPTION',
  'TABLE', 'CAPTION', 'COLGROUP', 'COL', 'THEAD', 'TBODY', 'TFOOT', 'TR', 'TD', 'TH',
  'SPAN', 'FONT'
]);

/**
 * Entfernt rein interne Bearbeitungsartefakte vor dem Parsen in ProseMirror:
 * WebKit-/Renderer-Platzhalter-<br> in leeren Zeilen, Editiergrenzen,
 * Hervorhebungen innerhalb von Codeblöcken sowie überzählige UI-Attribute.
 */
export function preprocessDOMForParse(container, { stripBlockOrigin = false } = {}) {
  if (!container) return;
  const doc = container.ownerDocument;
  container.querySelectorAll('[data-md-edit-boundary]').forEach(n => n.remove());

  if (stripBlockOrigin) {
    container.querySelectorAll('[data-fastra-md-block-id],[data-fastra-md-context]').forEach(n => {
      n.removeAttribute('data-fastra-md-context');
      n.removeAttribute('data-fastra-md-block-id');
      n.removeAttribute('data-fastra-md-block-sub');
      n.removeAttribute('data-fastra-md-block-total');
    });
  }

  // Geschütztes SVG- und HTML-Markup bleibt für die atomare Darstellung erhalten.
  container.querySelectorAll('pre code').forEach(code => {
    if (!code.closest('[data-md-opaque],[data-tex]')) code.textContent = code.textContent;
  });

  // In sichtbaren Leerzeilen (.fastra-visible-blank-line) und leeren Absätzen
  // (p[data-md-empty]) dient ein einzelnes <br> nur der Browser-Darstellung.
  container.querySelectorAll('div.fastra-visible-blank-line, p[data-md-empty]').forEach(el => {
    const children = Array.from(el.childNodes);
    if (children.length === 1 && children[0].nodeName === 'BR') {
      children[0].remove();
    } else {
      const meaning = Array.from(el.childNodes).filter(n => !(n.nodeType === 3 && !n.data.replace(/\u200b/g, '').length));
      if (meaning.length === 1 && meaning[0].nodeName === 'BR') {
        meaning[0].remove();
      }
    }
  });

  // Geschützte Leerzeichen-Spans (data-md-spaces) für die Modellrepräsentation
  // in echte NBSP-Textknoten (\u00a0) überführen.
  container.querySelectorAll('span[data-md-spaces]').forEach(span => {
    const count = Math.max(1, Number(span.getAttribute('data-md-spaces') || 1));
    span.replaceWith(doc.createTextNode('\u00a0'.repeat(count)));
  });

  // Ineinander geschachtelte <p> innerhalb eines <td>/<th> (falls fremdes HTML
  // eingefügt wird) flachziehen, da table_cell inline* verlangt.
  container.querySelectorAll('td, th').forEach(cell => {
    const blocks = Array.from(cell.querySelectorAll('p, div'));
    if (!blocks.length) return;
    // Nur echte direkte/innere Absatzcontainer außerhalb von Atomen flachziehen.
    for (let i = 0; i < blocks.length; i++) {
      const b = blocks[i];
      if (!cell.contains(b) || b.closest('[data-md-opaque],[data-tex]')) continue;
      const frag = doc.createDocumentFragment();
      while (b.firstChild) frag.appendChild(b.firstChild);
      if (i + 1 < blocks.length && blocks[i + 1].parentNode === b.parentNode) {
        frag.appendChild(doc.createElement('br'));
      }
      b.replaceWith(frag);
    }
  });

  // Textknoten bereinigen: Nullbreiten-Platzhalter (\u200b) entfernen.
  const walker = doc.createTreeWalker(container, 4 /* NodeFilter.SHOW_TEXT */);
  const texts = [];
  while (walker.nextNode()) texts.push(walker.currentNode);
  for (const t of texts) {
    if (t.parentElement?.closest('pre,code,[data-md-opaque],[data-tex]')) continue;
    if (t.data.includes('\u200b')) t.data = t.data.replace(/\u200b/g, '');
  }
}

/**
 * Stellt fest, ob ein gerendertes <div> nur mehrere leere Zeilen (<br>) enthält
 * (z. B. nach WebKit/Linux-Imports) und wandelt es ggf. in `blank_line`-Elemente um.
 */
function normalizeLooseBlankDivs(container, { convertEmptyParagraphs = false } = {}) {
  const doc = container.ownerDocument;
  container.querySelectorAll('div:not([data-md-block]):not([data-md-opaque]):not([data-tex]), p').forEach(el => {
    if (el.classList.contains('fastra-visible-blank-line')) return;
    if (el.closest('[data-md-opaque],[data-tex],pre,table,li')) return;
    if (el.hasAttribute('data-md-empty')) return;
    if (el.textContent.replace(/\u200b/g, '').length) return;
    if (el.querySelector('p,div,h1,h2,h3,h4,h5,h6,ul,ol,li,blockquote,table,pre,code,img,input,hr,[data-md-opaque],[data-tex]')) return;
    const onlyInline = Array.from(el.querySelectorAll('*')).every(c => c.tagName === 'BR' || INLINE_WRAP_TAGS.has(c.tagName));
    if (!onlyInline) return;
    const rawBrCount = el.querySelectorAll('br').length;
    if (el.tagName === 'P' && rawBrCount < 2 && !convertEmptyParagraphs) return;
    const brCount = Math.max(1, rawBrCount);
    const frag = doc.createDocumentFragment();
    for (let i = 0; i < brCount; i++) {
      const blank = doc.createElement('div');
      blank.className = 'fastra-visible-blank-line';
      frag.appendChild(blank);
    }
    el.replaceWith(frag);
  });
}

/**
 * Überträgt die ursprüngliche `<div data-md-block="ID">` Blockzuordnung auf alle
 * Top-Level-Knoten, die aus diesem Gerüstblock entstehen.
 */
export function stampBlockOriginOnNode(node, mdContext, mdBlockId, mdBlockSub, mdBlockTotal) {
  if (!node.type.spec.attrs || !('mdBlockId' in node.type.spec.attrs)) return node;
  return node.type.create(
    {
      ...node.attrs,
      mdContext,
      mdBlockId,
      mdBlockSub,
      mdBlockTotal
    },
    node.content,
    node.marks
  );
}

/**
 * Entfernt Block-Herkunftsattribute rekursiv (z. B. beim externen Einfügen, damit
 * eingefügte Blöcke nie fremde Originalquellen aus dem Dokument kapern).
 */
export function stripOriginFromNode(node) {
  let attrs = node.attrs;
  if (attrs && ('mdBlockId' in attrs || 'mdContext' in attrs)) {
    attrs = { ...attrs, mdContext: '', mdBlockId: null, mdBlockSub: 0, mdBlockTotal: 1 };
  }
  if (!node.content.size) {
    return attrs === node.attrs ? node : node.type.create(attrs, node.content, node.marks);
  }
  const children = [];
  let changed = attrs !== node.attrs;
  node.content.forEach(child => {
    const cleaned = stripOriginFromNode(child);
    if (cleaned !== child) changed = true;
    children.push(cleaned);
  });
  return changed ? node.type.create(attrs, Fragment.fromArray(children), node.marks) : node;
}

/**
 * Berechnet eine kanonische JSON-Darstellung eines Knotens für den Vergleich mit
 * dem Originalblock. Interne Zuordnungsattribute, temporäre Asset-URLs (wenn
 * `mdSrc` gesetzt ist), UI-Flags und bereits gesondert gesicherte Rohquellen
 * werden dabei ignoriert.
 */
export function canonicalNodeSnapshot(node) {
  if (node.isText) {
    return {
      type: 'text',
      text: node.text,
      marks: node.marks.map(m => ({ type: m.type.name, attrs: m.attrs }))
    };
  }
  const attrs = {};
  for (const [key, value] of Object.entries(node.attrs || {})) {
    if (
      key === 'mdContext' ||
      key === 'mdBlockId' ||
      key === 'mdBlockSub' ||
      key === 'mdBlockTotal' ||
      key === 'outlineIgnore' ||
      key === 'rawHTML'
    ) {
      continue;
    }
    if (node.type.name === 'image' && key === 'src' && node.attrs.mdSrc != null) {
      continue;
    }
    attrs[key] = value;
  }
  const children = [];
  node.content.forEach(child => children.push(canonicalNodeSnapshot(child)));
  return {
    type: node.type.name,
    attrs,
    marks: node.marks.map(m => ({ type: m.type.name, attrs: m.attrs })),
    content: children
  };
}

function findUnusedSentinel(text) {
  for (const ch of ['\uE001', '\uE002', '\uF001', '\uF002']) {
    if (!text.includes(ch)) return ch;
  }
  return '\uE003FASTRACODESPACE\uE004';
}

function parseWithInlineCodeSpaces(wrapper, pmParser) {
  const inlineCodes = Array.from(wrapper.querySelectorAll('code')).filter(
    c => !c.closest('pre,[data-md-opaque],[data-tex]')
  );
  const inlineTextContainers = Array.from(wrapper.querySelectorAll('p,h1,h2,h3,h4,h5,h6,li,td,th,blockquote'));
  const doc = wrapper.ownerDocument;
  const rawText = wrapper.textContent || '';
  const hasDoubleSpaces = inlineTextContainers.some(el => / {2,}/.test(el.textContent || ''));
  let sentinel = null;
  if (inlineCodes.length || hasDoubleSpaces) {
    sentinel = findUnusedSentinel(rawText);
    for (const code of inlineCodes) {
      const walker = doc.createTreeWalker(code, 4 /* NodeFilter.SHOW_TEXT */);
      while (walker.nextNode()) {
        if (walker.currentNode.data.includes(' ')) {
          walker.currentNode.data = walker.currentNode.data.replace(/ /g, sentinel);
        }
      }
    }
    if (hasDoubleSpaces) {
      const walker = doc.createTreeWalker(wrapper, 4 /* NodeFilter.SHOW_TEXT */);
      while (walker.nextNode()) {
        const tn = walker.currentNode;
        if (tn.parentElement?.closest('pre,code,[data-md-opaque],[data-tex]')) continue;
        if (/(?<=\S)( {2,})(?=\S)/.test(tn.data)) {
          tn.data = tn.data.replace(/(?<=\S)( {2,})(?=\S)/g, m => sentinel.repeat(m.length));
        }
      }
    }
  }
  const parsed = pmParser.parse(wrapper);
  if (!sentinel) return parsed;

  function restoreNode(node) {
    if (node.isText) {
      return node.text.includes(sentinel) ? node.withText(node.text.replaceAll(sentinel, ' ')) : node;
    }
    if (!node.content.size) return node;
    const kids = [];
    let changed = false;
    node.content.forEach(child => {
      const next = restoreNode(child);
      if (next !== child) changed = true;
      kids.push(next);
    });
    return changed ? node.type.create(node.attrs, Fragment.fromArray(kids), node.marks) : node;
  }
  return restoreNode(parsed);
}

/**
 * Parst die gerenderte HTML-Containerstruktur (`#fastra-visual` oder einen
 * ReplaceSource-Holder) in ein ProseMirror-`doc` und baut gleichzeitig die
 * erwarteten Original-Snapshots pro `(context, blockId)` für verlustfreie
 * Serialisierung zurück.
 */
export function parseDocumentContainer(container, blocks, {
  schema = defaultSchema,
  mdContext = '',
  ownerDocument = container.ownerDocument
} = {}) {
  const pmParser = DOMParser.fromSchema(schema);
  const work = container.cloneNode(true);
  preprocessDOMForParse(work);
  normalizeLooseBlankDivs(work);

  const blockMap = new Map();
  for (const b of blocks || []) {
    if (!b.hidden) blockMap.set(String(b.id), b);
  }

  const topNodes = [];
  const parsedGroups = new Map();

  for (const child of Array.from(work.childNodes)) {
    if (child.nodeType === 3) {
      if (!child.data.trim()) continue;
      const p = ownerDocument.createElement('p');
      p.textContent = child.data;
      const parsed = pmParser.parse(p);
      parsed.content.forEach(n => topNodes.push(n));
      continue;
    }
    if (child.nodeType !== 1) continue;

    const blockId = child.getAttribute('data-md-block');
    if (blockId != null) {
      // Wrapper <div data-md-block="ID"> in seine Kinder zerlegen und parsen.
      const subHolder = ownerDocument.createElement('div');
      while (child.firstChild) subHolder.appendChild(child.firstChild);
      normalizeLooseBlankDivs(subHolder);
      const original = blockMap.get(blockId);
      if (original?.bulletMarkers?.length) {
        const lists = subHolder.querySelectorAll('ul');
        if (lists.length === original.bulletMarkers.length) {
          lists.forEach((list, index) => {
            const marker = original.bulletMarkers[index];
            if (['+', '-', '*'].includes(marker)) list.setAttribute('data-md-bullet-marker', marker);
          });
        }
      }

      if (original?.orderedDelimiters?.length) {
        const lists = subHolder.querySelectorAll('ol');
        if (lists.length === original.orderedDelimiters.length) {
          lists.forEach((list, index) => {
            const delimiter = original.orderedDelimiters[index];
            if (['.', ')'].includes(delimiter)) list.setAttribute('data-md-ordered-delimiter', delimiter);
          });
        }
      }

      // Leeren Block als leeren Absatz bewahren (z. B. reine Referenz-Dokumente).
      const parsedSub = subHolder.childNodes.length
        ? parseWithInlineCodeSpaces(subHolder, pmParser)
        : schema.nodes.doc.create(null, schema.nodes.paragraph.create({ mdEmpty: true }));

      const group = [];
      const total = parsedSub.content.childCount;
      parsedSub.content.forEach((n, _offset, idx) => {
        const stamped = stampBlockOriginOnNode(n, mdContext, blockId, idx, total);
        group.push(stamped);
        topNodes.push(stamped);
      });

      if (original) {
        parsedGroups.set(blockId, {
          nodes: group,
          canonicalSnapshot: JSON.stringify(group.map(canonicalNodeSnapshot))
        });
      }
    } else {
      const subHolder = ownerDocument.createElement('div');
      subHolder.appendChild(child.cloneNode(true));
      const parsed = parseWithInlineCodeSpaces(subHolder, pmParser);
      parsed.content.forEach(n => topNodes.push(n));
    }
  }

  if (!topNodes.length) {
    topNodes.push(schema.nodes.paragraph.create({ mdEmpty: true }));
  }

  // Falls die Start-DOM bereits ohne `<div data-md-block>`-Hüllen neu eingelesen
  // wurde (z. B. geklontes ProseMirror-Root beim Same-Session-Start), sichtbare
  // Top-Level-Knoten positionell wieder ihren Originalblöcken zuordnen.
  if (!parsedGroups.size) {
    const visibleBlocks = (blocks || []).filter(b => !b.hidden);
    if (visibleBlocks.length && visibleBlocks.length === topNodes.length) {
      topNodes.forEach((node, idx) => {
        const b = visibleBlocks[idx];
        const bid = String(b.id);
        const stamped = stampBlockOriginOnNode(node, mdContext, bid, 0, 1);
        topNodes[idx] = stamped;
        parsedGroups.set(bid, {
          nodes: [stamped],
          canonicalSnapshot: JSON.stringify([canonicalNodeSnapshot(stamped)])
        });
      });
    }
  }

  const doc = schema.nodes.doc.create({ sourceContext: mdContext }, topNodes);
  return { doc, parsedGroups };
}

/**
 * Parst ein beliebiges HTML-Fragment (z. B. aus insertBookmarked oder Paste)
 * in eine ProseMirror-`Slice` bzw. Knotenliste ohne Block-Herkunftsbindung.
 */
export function parseHTMLToNodes(html, { schema = defaultSchema, ownerDocument = document } = {}) {
  const template = ownerDocument.createElement('template');
  template.innerHTML = html || '';
  preprocessDOMForParse(template.content, { stripBlockOrigin: true });
  const topBlockCount = Array.from(template.content.childNodes).filter(
    n => n.nodeType === 1 || (n.nodeType === 3 && n.data.trim())
  ).length;
  const hasBlankParagraph = topBlockCount > 1 || Array.from(template.content.querySelectorAll('p')).some(
    p => !p.textContent.replace(/\u200b/g, '').length && p.querySelector('br') && !p.querySelector('img,[data-tex],[data-md-opaque]')
  );
  normalizeLooseBlankDivs(template.content, { convertEmptyParagraphs: hasBlankParagraph });
  const wrapper = ownerDocument.createElement('div');
  wrapper.appendChild(template.content.cloneNode(true));
  const parsed = parseWithInlineCodeSpaces(wrapper, DOMParser.fromSchema(schema));
  const nodes = [];
  parsed.content.forEach(n => nodes.push(stripOriginFromNode(n)));
  return nodes;
}

function clipboardURL(value, scheme, relative = false) {
  const url = value.trim();
  if (!url || /[\s\\\u0000-\u001f\u007f]/.test(url) || /[\u0000-\u001f\u007f]/.test(value)) return null;
  if (scheme.test(url) || (relative && !url.startsWith('/') && /^[^:/]+(?:\/|$)/.test(url))) return url;
  return null;
}

function inlineClipboardStyles(node) {
  if ((node.tagName !== 'SPAN' && node.tagName !== 'FONT') ||
      node.closest('pre,code') || !node.style) return [];
  const { backgroundColor, fontWeight, fontStyle, textDecorationLine } = node.style;
  return [
    backgroundColor && !['transparent', 'rgba(0, 0, 0, 0)'].includes(backgroundColor) && 'mark',
    textDecorationLine?.includes('line-through') && 'del',
    (fontWeight === 'bold' || Number(fontWeight) >= 600) && 'strong',
    (fontStyle === 'italic' || fontStyle === 'oblique') && 'em'
  ].filter(Boolean);
}

function replaceStyledInline(node, tags, ownerDocument) {
  let content = ownerDocument.createDocumentFragment();
  content.append(...node.childNodes);
  for (const tag of tags) {
    const wrap = ownerDocument.createElement(tag);
    wrap.append(content);
    content = wrap;
  }
  node.replaceWith(content);
}

function normalizedTableAlign(node) {
  const raw = (node.getAttribute('align') || node.style?.textAlign || '').trim().toLowerCase();
  if (raw === 'left' || raw === 'center' || raw === 'right') return raw;
  return null;
}

function nextOpaquePasteKey(opaqueSources, existingOpaqueSources = null) {
  let key = '';
  for (let attempt = 0; attempt < 16; attempt++) {
    const rand = (typeof crypto !== 'undefined' && crypto.getRandomValues)
      ? Array.from(crypto.getRandomValues(new Uint32Array(3)), n => n.toString(16)).join('')
      : Math.random().toString(16).slice(2) + Math.random().toString(16).slice(2);
    key = `paste-table-${rand}`;
    if ((!opaqueSources || !(key in opaqueSources)) && (!existingOpaqueSources || !(key in existingOpaqueSources))) {
      return key;
    }
  }
  return `paste-table-${Date.now()}`;
}

const SAFE_OPAQUE_TABLE_TAGS = new Set([
  'TABLE', 'CAPTION', 'COLGROUP', 'COL', 'THEAD', 'TBODY', 'TFOOT', 'TR', 'TH', 'TD',
  'P', 'DIV', 'BR', 'STRONG', 'B', 'EM', 'I', 'MARK', 'DEL', 'S', 'STRIKE',
  ...UPPER_INLINE_HTML_TAGS,
  'H1', 'H2', 'H3', 'H4', 'H5', 'H6', 'PRE', 'BLOCKQUOTE',
  'TIME', 'DL', 'DT', 'DD', 'FIGURE', 'FIGCAPTION',
  'CODE', 'A', 'SPAN', 'UL', 'OL', 'LI', 'IMG'
]);

// Gefährliche oder Rawtext-Elemente werden samt Unterbaum entfernt; andere
// unbekannte Wrapper-Tags (z. B. <font>, <section>) werden entpackt, damit
// Zelltext beim Tabellenimport nicht still verschwindet.
const DROP_OPAQUE_TABLE_TAGS = new Set([
  'SCRIPT', 'STYLE', 'IFRAME', 'OBJECT', 'EMBED', 'SVG', 'MATH', 'LINK', 'META',
  'TEMPLATE', 'BASE', 'TITLE', 'HEAD', 'FORM', 'INPUT', 'BUTTON', 'TEXTAREA',
  'SELECT', 'OPTION', 'OPTGROUP', 'AUDIO', 'VIDEO', 'SOURCE', 'TRACK', 'PICTURE',
  'NOSCRIPT', 'FRAME', 'FRAMESET', 'APPLET', 'CANVAS', 'DIALOG', 'PORTAL', 'SLOT',
  'NOFRAMES'
]);

function stripDisallowedTagsInSubtree(rootEl) {
  for (const el of Array.from(rootEl.querySelectorAll('*'))) {
    if (DROP_OPAQUE_TABLE_TAGS.has(el.tagName)) {
      el.remove();
    }
  }
  for (const el of Array.from(rootEl.querySelectorAll('*')).reverse()) {
    if (!SAFE_OPAQUE_TABLE_TAGS.has(el.tagName)) {
      el.replaceWith(...el.childNodes);
    }
  }
}

function stripInternalMarkdownAttrs(rootEl) {
  for (const el of [rootEl, ...Array.from(rootEl.querySelectorAll('*'))]) {
    for (const attr of Array.from(el.attributes)) {
      if (attr.name.startsWith('data-md-')) {
        el.removeAttribute(attr.name);
      }
    }
  }
}

function serializeOpaqueTableHTML(table) {
  const clone = table.cloneNode(true);
  stripInternalMarkdownAttrs(clone);
  const raw = clone.outerHTML;
  // CommonMark-HTML-Blöcke vom Typ 6 (<table>) enden an der ersten physischen
  // Leerzeile. In <pre>-Blöcken bleiben Zeilenumbrüche als &#10; erhalten;
  // außerhalb werden leere Zeilen zu einem einzelnen Umbruch verdichtet.
  const prePattern = /<pre(?:\s[^>]*)?>[\s\S]*?<\/pre>/gi;
  let result = '';
  let lastIndex = 0;
  let match;
  while ((match = prePattern.exec(raw)) !== null) {
    const before = raw.slice(lastIndex, match.index).replace(/\r\n?/g, '\n').replace(/\n(?:[ \t]*\n)+/g, '\n');
    const preBlock = match[0].replace(/\r\n?|\n/g, '&#10;');
    result += before + preBlock;
    lastIndex = match.index + match[0].length;
  }
  result += raw.slice(lastIndex).replace(/\r\n?/g, '\n').replace(/\n(?:[ \t]*\n)+/g, '\n');
  return result.trim();
}

function normalizedPositiveSpan(node) {
  const raw = (node.getAttribute('span') || '').trim();
  return /^[1-9]\d{0,2}$/.test(raw) ? raw : null;
}

/**
 * Überführt eingefügte HTML-Tabellen aus Fremdanwendungen (z. B. Browser, ChatGPT)
 * in normierte GFM-Tabellen (`data-md-table="gfm"`), sofern sie ohne Zellverbund,
 * ohne `<caption>`, ohne `<colgroup>`/`<col>` und innerhalb der Tabellengrenzen
 * darstellbar sind. Komplexe verbundene, betitelte, spaltengruppierte oder
 * verschachtelte HTML-Tabellen werden bereinigt und direkt als geschützter Block
 * (`data-md-opaque`) gekapselt, damit Anzeige und gespeichertes Markdown von
 * Beginn an übereinstimmen.
 */
function normalizePastedTables(container, ownerDocument, {
  opaqueSources = null,
  existingOpaqueSources = null,
  rejectOpaqueImages = false
} = {}) {
  const tables = Array.from(container.querySelectorAll('table')).filter(
    table => !table.parentElement?.closest('table,[data-md-opaque],[data-tex]')
  );
  for (const table of tables) {
    table.querySelectorAll('th,td').forEach(cell => {
      if (cell.getAttribute('colspan') === '1') cell.removeAttribute('colspan');
      if (cell.getAttribute('rowspan') === '1') cell.removeAttribute('rowspan');
    });
    const rows = Array.from(table.querySelectorAll('tr')).filter(tr => tr.closest('table') === table);
    const hasNestedTable = !!table.querySelector('table');
    const hasCaption = Array.from(table.children).some(
      child => child.tagName === 'CAPTION'
        && ((child.textContent || '').trim().length > 0 || child.childElementCount > 0)
    );
    const hasColGroup = Array.from(table.querySelectorAll('colgroup,col')).some(
      el => el.closest('table') === table
    );
    const hasMerged = Array.from(table.querySelectorAll('th,td')).some(cell => {
      if (cell.closest('table') !== table) return false;
      const cs = cell.getAttribute('colspan');
      const rs = cell.getAttribute('rowspan');
      return (cs !== null && (Number(cs) === 0 || Number(cs) > 1)) || (rs !== null && (Number(rs) === 0 || Number(rs) > 1));
    });
    const rowCells = rows.map(tr => Array.from(tr.children).filter(c => c.tagName === 'TH' || c.tagName === 'TD'));
    const maxCols = rowCells.reduce((m, cells) => Math.max(m, cells.length), 0);
    const canBeGfm =
      !hasNestedTable &&
      !hasCaption &&
      !hasColGroup &&
      !hasMerged &&
      rows.length >= 1 &&
      rows.length <= 1000 &&
      maxCols >= 1 &&
      maxCols <= 100 &&
      rows.length * maxCols <= 10000;

    if (canBeGfm) {
      const colAligns = Array.from({ length: maxCols }, (_, col) => {
        for (let r = 0; r < rowCells.length; r++) {
          const cell = rowCells[r][col];
          const align = cell ? normalizedTableAlign(cell) : null;
          if (align) return align;
        }
        return null;
      });
      const cleanTable = ownerDocument.createElement('table');
      cleanTable.setAttribute('data-md-table', 'gfm');
      const thead = ownerDocument.createElement('thead');
      const headTr = ownerDocument.createElement('tr');
      for (let col = 0; col < maxCols; col++) {
        const th = ownerDocument.createElement('th');
        const src = rowCells[0][col];
        if (src) {
          while (src.firstChild) th.appendChild(src.firstChild);
        }
        if (colAligns[col]) th.setAttribute('align', colAligns[col]);
        headTr.appendChild(th);
      }
      thead.appendChild(headTr);
      cleanTable.appendChild(thead);

      if (rowCells.length > 1) {
        const tbody = ownerDocument.createElement('tbody');
        for (let r = 1; r < rowCells.length; r++) {
          const tr = ownerDocument.createElement('tr');
          for (let col = 0; col < maxCols; col++) {
            const td = ownerDocument.createElement('td');
            const src = rowCells[r][col];
            if (src) {
              while (src.firstChild) td.appendChild(src.firstChild);
            }
            if (colAligns[col]) td.setAttribute('align', colAligns[col]);
            tr.appendChild(td);
          }
          tbody.appendChild(tr);
        }
        cleanTable.appendChild(tbody);
      }
      table.replaceWith(cleanTable);
    } else if (opaqueSources) {
      if (rejectOpaqueImages && table.querySelector('img')) {
        return { ok: false, reason: 'images' };
      }
      stripDisallowedTagsInSubtree(table);
      stripInternalMarkdownAttrs(table);
      const key = nextOpaquePasteKey(opaqueSources, existingOpaqueSources);
      opaqueSources[key] = serializeOpaqueTableHTML(table);
      const section = ownerDocument.createElement('section');
      section.setAttribute('data-md-opaque', key);
      section.setAttribute('contenteditable', 'false');
      section.appendChild(table.cloneNode(true));
      table.replaceWith(section);
    }
  }
  return { ok: true };
}

/**
 * Bereinigt eingefügtes HTML aus der System-Zwischenablage (Fremdquellen).
 */
export function sanitizePasteHTML(html, ownerDocument = document, { opaqueSources = null, existingOpaqueSources = null } = {}) {
  const template = ownerDocument.createElement('template');
  template.innerHTML = html || '';
  template.content.querySelectorAll('script,style,iframe,object,embed,svg,math,link,meta,template,base,title,form,input,button,textarea,select,option,audio,video,source,track,picture,noscript,frame,frameset,applet,canvas,dialog').forEach(n => n.remove());
  template.content.querySelectorAll('*').forEach(n => {
    const language = n.tagName === 'CODE' ? n.className.match(/(?:^|\s)language-([\w+-]+)(?=\s|$)/)?.[1] : null;
    const styles = inlineClipboardStyles(n);
    const cellAlign = (n.tagName === 'TH' || n.tagName === 'TD') ? normalizedTableAlign(n) : null;
    const colSpan = (n.tagName === 'COLGROUP' || n.tagName === 'COL') ? normalizedPositiveSpan(n) : null;

    for (const a of Array.from(n.attributes)) {
      if (!ALLOWED_PASTE_ATTRS.has(a.name)) n.removeAttribute(a.name);
      else if (a.name === 'span' && n.tagName !== 'COLGROUP' && n.tagName !== 'COL') n.removeAttribute(a.name);
    }
    if (n.tagName === 'COLGROUP' || n.tagName === 'COL') {
      if (colSpan) n.setAttribute('span', colSpan);
      else n.removeAttribute('span');
    }
    if (cellAlign && !n.hasAttribute('align')) n.setAttribute('align', cellAlign);
    if (language) n.className = 'language-' + language;
    if (n.tagName === 'IMG') {
      const src = clipboardURL(n.getAttribute('src') || '', /^https?:\/\//i, true);
      if (src === null) n.remove();
      else {
        n.setAttribute('src', src);
        n.dataset.mdSrc = src;
      }
    }
    if (n.hasAttribute('href')) {
      const href = clipboardURL(n.getAttribute('href'), /^(?:https?:\/\/|mailto:|#)/i, true);
      if (href === null) n.removeAttribute('href');
      else n.setAttribute('href', href);
    }
    if (styles.length) replaceStyledInline(n, styles, ownerDocument);
  });
  normalizePastedTables(template.content, ownerDocument, { opaqueSources, existingOpaqueSources });
  return template.innerHTML;
}

/**
 * Prüft und bereinigt HTML für Fastras Linux-/native Clipboard-Brücke
 * inklusive eingebetteter Data-URL-Bilder.
 */
export function inspectAndCleanClipboardHTML(html, collectImages = false, ownerDocument = document, { opaqueSources = null, existingOpaqueSources = null } = {}) {
  const images = [];
  if (new TextEncoder().encode(html || '').length > 2097152) return { ok: false, reason: 'size' };
  const template = ownerDocument.createElement('template');
  template.innerHTML = html || '';
  const nodes = Array.from(template.content.querySelectorAll('*'));
  if (nodes.length > 20000) return { ok: false, reason: 'size' };

  for (const node of nodes) {
    if (collectImages && node.tagName === 'IMG') {
      const source = node.getAttribute('src') || '';
      const match = source.match(/^data:image\/(png|jpeg|gif|webp|tiff);base64,([A-Za-z0-9+/]+={0,2})$/i);
      if (!match || images.length >= 32 || match[2].length % 4) return { ok: false, reason: 'images' };
      const ext = ({ jpeg: 'jpg' }[match[1].toLowerCase()]) || match[1].toLowerCase();
      const name = `image${images.length}.${ext}`;
      const alt = node.getAttribute('alt');
      const title = node.getAttribute('title');
      for (const attr of Array.from(node.attributes)) node.removeAttribute(attr.name);
      node.dataset.mdSrc = name;
      if (alt) node.setAttribute('alt', alt);
      if (title) node.setAttribute('title', title);
      images.push({ url: `file:///fastra-html-clipboard/${name}`, base64: match[2] });
      continue;
    }
    if (node.tagName === 'META' || node.tagName === 'TITLE') {
      node.remove();
      continue;
    }
    if (!ALLOWED_CLIPBOARD_TAGS.has(node.tagName)) {
      return { ok: false, reason: node.tagName === 'IMG' ? 'images' : 'format' };
    }
    if (node.hasAttribute('href')) {
      const href = clipboardURL(node.getAttribute('href'), /^(?:https?:\/\/|#)/i);
      if (href === null) return { ok: false, reason: 'url' };
      node.setAttribute('href', href);
    }
    const styles = inlineClipboardStyles(node);
    const cellAlign = (node.tagName === 'TH' || node.tagName === 'TD') ? normalizedTableAlign(node) : null;
    const colSpan = (node.tagName === 'COLGROUP' || node.tagName === 'COL') ? normalizedPositiveSpan(node) : null;

    for (const attr of Array.from(node.attributes)) {
      const permitted = (node.tagName === 'A' && (attr.name === 'href' || attr.name === 'title'))
        || (node.tagName === 'OL' && attr.name === 'start')
        || ((node.tagName === 'COLGROUP' || node.tagName === 'COL') && attr.name === 'span')
        || ((node.tagName === 'TH' || node.tagName === 'TD') && (attr.name === 'align' || attr.name === 'colspan' || attr.name === 'rowspan'));
      if (!permitted) node.removeAttribute(attr.name);
    }
    if (node.tagName === 'COLGROUP' || node.tagName === 'COL') {
      if (colSpan) node.setAttribute('span', colSpan);
      else node.removeAttribute('span');
    }
    if (cellAlign && !node.hasAttribute('align')) node.setAttribute('align', cellAlign);

    if (node.tagName === 'SPAN' || node.tagName === 'FONT') {
      replaceStyledInline(node, styles, ownerDocument);
    }
  }

  const normalized = normalizePastedTables(template.content, ownerDocument, {
    opaqueSources,
    existingOpaqueSources,
    rejectOpaqueImages: collectImages
  });
  if (!normalized.ok) {
    return { ok: false, reason: normalized.reason };
  }
  return { ok: true, html: template.innerHTML, images };
}
