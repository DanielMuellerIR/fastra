import test from 'node:test';
import assert from 'node:assert/strict';
import { JSDOM } from 'jsdom';
import { EditorState, NodeSelection, TextSelection, Selection } from 'prosemirror-state';
import { EditorView } from 'prosemirror-view';
import { history, undo as pmUndo, redo as pmRedo } from 'prosemirror-history';

import { schema } from '../src/schema.js';
import { parseDocumentContainer, parseHTMLToNodes, inspectAndCleanClipboardHTML } from '../src/parser.js';
import { serializeDocument, serializeBlockNode } from '../src/serializer.js';
import { executeVisualCommand, buildKeymap, buildInputRules } from '../src/commands.js';
import { saveAppearance, diffAppearance, createDiagnosticsController } from '../src/diagnostics.js';
import { installFastraVisualBridge } from '../src/bridge.js';

const fixtures = new WeakMap();

function createDOMEnv(t, html = '') {
  const dom = new JSDOM(`<!DOCTYPE html><html><body><div id="fastra-visual">${html}</div></body></html>`, { pretendToBeVisual: true });
  const { window } = dom;
  const { document } = window;
  if (!window.Range.prototype.getClientRects) {
    window.Range.prototype.getClientRects = () => [];
    window.Range.prototype.getBoundingClientRect = () => ({ top: 0, bottom: 0, left: 0, right: 0, width: 0, height: 0 });
  }
  if (!window.Element.prototype.getClientRects) {
    window.Element.prototype.getClientRects = () => [];
  }
  let fixture = fixtures.get(t);
  if (!fixture) {
    const globals = ['window', 'document', 'getComputedStyle', 'requestAnimationFrame', 'cancelAnimationFrame'];
    const descriptors = globals.map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)]);
    fixture = [];
    fixtures.set(t, fixture);
    t.after(() => {
      for (const environment of fixture) {
        environment.window.dispatchEvent(new environment.window.Event('pagehide'));
        environment.window.close();
      }
      for (const [key, descriptor] of descriptors) {
        if (descriptor) Object.defineProperty(globalThis, key, descriptor);
        else delete globalThis[key];
      }
    });
  }
  fixture.push(dom);
  globalThis.window = window;
  globalThis.document = document;
  globalThis.getComputedStyle = window.getComputedStyle.bind(window);
  globalThis.requestAnimationFrame = window.requestAnimationFrame.bind(window);
  globalThis.cancelAnimationFrame = window.cancelAnimationFrame.bind(window);
  return { dom, window, document, root: document.getElementById('fastra-visual') };
}

function makeView(root, doc) {
  const km = buildKeymap({
    schema,
    isBlocked: () => false,
    onUndo: () => pmUndo(view.state, tr => view.dispatch(tr)),
    onRedo: () => pmRedo(view.state, tr => view.dispatch(tr))
  });
  const state = EditorState.create({
    schema,
    doc,
    plugins: [history(), buildInputRules(schema), km]
  });
  const view = new EditorView(root, { state });
  return view;
}

test('test_1.md: blank_line (.fastra-visible-blank-line) converts cleanly to H2 when collapsed or selected', t => {
  const { document, root } = createDOMEnv(t,
    '<div data-md-block="0"><h1>Kopf</h1></div>' +
    '<div data-md-block="1"><div class="fastra-visible-blank-line"><br></div></div>' +
    '<div data-md-block="2"><p>Danach</p></div>'
  );
  const blocks = [
    { id: 0, hidden: false, source: '# Kopf\n\n' },
    { id: 1, hidden: false, source: '  \n\n' },
    { id: 2, hidden: false, source: 'Danach\n' }
  ];
  const { doc, parsedGroups } = parseDocumentContainer(root, blocks, { schema, ownerDocument: document });
  assert.equal(doc.childCount, 3);
  assert.equal(doc.child(1).type.name, 'blank_line');

  const originals = new Map();
  const hiddenPrefixes = new Map();
  blocks.forEach(b => {
    const p = parsedGroups.get(String(b.id));
    originals.set(String(b.id), { source: b.source, ...p });
  });
  const contexts = new Map([['', { blocks, hiddenPrefixes, trailingHidden: new Set(), trailingOwner: '2' }]]);

  while (root.firstChild) root.firstChild.remove();
  const view = makeView(root, doc);

  // Cursor genau in die `blank_line` setzen (Block 1).
  const posInsideBlank = doc.child(0).nodeSize + 1;
  view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, posInsideBlank)));

  const res = executeVisualCommand(view, 'heading2', null, { schema });
  assert.equal(res.executed, true);
  assert.equal(res.changed, true);
  assert.equal(view.state.doc.child(1).type.name, 'heading');
  assert.equal(view.state.doc.child(1).attrs.level, 2);

  // Tippen nach H2-Umwandlung und Serialisieren prüfen.
  view.dispatch(view.state.tr.insertText('Neu'));
  const md = serializeDocument(view.state.doc, { contexts, originals });
  assert.equal(md, '# Kopf\n\n## Neu\n\nDanach\n');

  // Undo stellt die sichtbare Leerzeile & ursprüngliche Quelle verlustfrei wieder her.
  pmUndo(view.state, tr => view.dispatch(tr)); // Tippen rückgängig
  pmUndo(view.state, tr => view.dispatch(tr)); // H2 rückgängig
  assert.equal(view.state.doc.child(1).type.name, 'blank_line');
  assert.equal(serializeDocument(view.state.doc, { contexts, originals }), '# Kopf\n\n  \n\nDanach\n');
  view.destroy();
});

test('partial multi-subblock survival: editing subblock 1 forces clean full re-serialization without stale original source', t => {
  const { document, root } = createDOMEnv(t, '<div data-md-block="0"><p>Eins</p><p>Zwei</p></div>');
  const blocks = [{ id: 0, hidden: false, source: 'Eins\n\nZwei\n' }];
  const { doc, parsedGroups } = parseDocumentContainer(root, blocks, { schema, ownerDocument: document });
  assert.equal(doc.childCount, 2);
  assert.equal(doc.child(0).attrs.mdBlockTotal, 2);

  const originals = new Map([['0', { source: blocks[0].source, ...parsedGroups.get('0') }]]);
  const contexts = new Map([['', { blocks, hiddenPrefixes: new Map(), trailingHidden: new Set(), trailingOwner: '0' }]]);

  assert.equal(serializeDocument(doc, { contexts, originals }), 'Eins\n\nZwei\n');

  // Zweiten Unterblock ändern -> Original darf nicht wiederverwendet werden.
  while (root.firstChild) root.firstChild.remove();
  const view = makeView(root, doc);
  const posInSecond = doc.child(0).nodeSize + 1 + doc.child(1).content.size;
  view.dispatch(view.state.tr.insertText('!!', posInSecond));
  assert.equal(serializeDocument(view.state.doc, { contexts, originals }), 'Eins\n\nZwei!!\n');

  // Ersten Unterblock löschen -> nur verbliebener zweiter Teil (Sub 1 != 0) -> kein Stale-Source-Reuse.
  pmUndo(view.state, tr => view.dispatch(tr));
  view.dispatch(view.state.tr.delete(0, doc.child(0).nodeSize));
  assert.equal(serializeDocument(view.state.doc, { contexts, originals }), 'Zwei\n\n');
  view.destroy();
});

test('Finding #7: heading & list commands work cleanly on loose and nested lists', t => {
  const { document, root } = createDOMEnv(t,
    '<div data-md-block="0"><ul>' +
    '<li><p>Oberpunkt</p><ul><li><p>Unterpunkt</p></li></ul></li>' +
    '<li><p>Zweiter</p></li>' +
    '</ul></div>'
  );
  const { doc } = parseDocumentContainer(root, [{ id: 0, hidden: false, source: '' }], { schema, ownerDocument: document });
  while (root.firstChild) root.firstChild.remove();
  const view = makeView(root, doc);

  // Cursor in verschachtelten Unterpunkt ("Unterpunkt").
  let targetPos = null;
  view.state.doc.descendants((node, pos) => {
    if (node.isText && node.text === 'Unterpunkt') {
      targetPos = pos + 2;
      return false;
    }
    return true;
  });
  assert.ok(targetPos !== null);
  view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, targetPos)));

  const hRes = executeVisualCommand(view, 'heading2', null, { schema });
  assert.equal(hRes.executed, true);
  assert.equal(hRes.changed, true);

  const md = serializeDocument(view.state.doc, {});
  assert.ok(md.includes('## Unterpunkt'), `Expected heading2 in serialized output, got: ${md}`);
  assert.ok(md.includes('Oberpunkt'), 'Outer list item must survive');
  assert.ok(md.includes('Zweiter'), 'Sibling list item must survive');
  view.destroy();
});

test('break diagnostics locate late omissions and changes in blank-line count', t => {
  const { root } = createDOMEnv(t, '<p>A<br>B</p>'.repeat(18) + '<p>C<br><br>D</p>');
  const live = saveAppearance(root);
  root.querySelector('p:last-child br').remove();
  const saved = saveAppearance(root);
  const mismatch = diffAppearance(live, saved);
  assert.equal(mismatch.outcome, 'breaks');
  assert.equal(mismatch.diff.offset, live.text.indexOf('C') + 1);
  assert.equal(mismatch.diff.liveAtOffset, 2);
  assert.equal(mismatch.diff.savedAtOffset, 1);
  root.querySelector('p:last-child br').replaceWith(' ');
  assert.equal(diffAppearance(live, saveAppearance(root)).diff.savedAtOffset, 0);
});

test('Finding #2: diagnosticReport redacts snippets/summaries when includeContent=false', t => {
  const { document, root } = createDOMEnv(t, '<p>Geheimer Text im Absatz</p>');
  const sent = [];
  const diag = createDiagnosticsController({
    postMessage: msg => sent.push(msg),
    getSession: () => 'sess-1',
    getRevision: () => 3,
    getRoot: () => root,
    isFenced: () => false,
    isComposing: () => false,
    getLastInputType: () => 'insertText',
    serializeMarkdown: () => 'Geheimer Text im Absatz\n'
  });

  diag.inspect('<p>Abweichender Geheimtext</p>');
  diag.recordAnomaly('command-exception', 'Geheimer Text im Absatz: Fehler', { command: 'bold', rawSecret: 'LEAK' });

  const redacted = diag.report(false);
  const jsonRedacted = JSON.stringify(redacted);
  assert.ok(!jsonRedacted.includes('Geheimer Text'), 'Redacted report must not contain live document text');
  assert.ok(!jsonRedacted.includes('Abweichender'), 'Redacted report must not contain saved snippet text');
  assert.ok(!jsonRedacted.includes('LEAK'), 'Redacted report must strip unknown anomaly keys');
  assert.ok(sent.every(m => !String(m.summary || '').includes('Geheimer Text')));

  const full = diag.report(true);
  assert.ok(JSON.stringify(full).includes('Geheimer Text'));
});

test('Shift-Tab preserves numbering and keeps typing in another item in its own undo group', t => {
  const { document, window, root } = createDOMEnv(t);
  const doc = schema.nodes.doc.create(null, parseHTMLToNodes(
    '<ol start="4"><li>One</li><li>Two</li><li>Three</li><li>Four</li></ol>',
    { schema, ownerDocument: document }
  ));
  const view = makeView(root, doc);
  t.after(() => view.destroy());

  view.dispatch(view.state.tr.insertText('!', 6).setTime(Date.now()));
  const list = view.state.doc.firstChild;
  const third = 3 + list.child(0).nodeSize + list.child(1).nodeSize;
  view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, third)));
  view.dom.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true }));

  assert.equal(view.state.doc.child(1).textContent, 'Three');
  assert.equal(view.state.doc.child(2).attrs.order, 7);

  // Direktes Weitertippen (< 500 ms) in einem unberührten Listenpunkt darf nicht
  // mit dem Shift-Tab in dieselbe Undo-Gruppe verschmelzen.
  view.dispatch(view.state.tr.insertText('?', 7).setTime(Date.now() + 100));
  assert.equal(view.state.doc.firstChild.firstChild.textContent, 'One!?');

  assert.equal(pmUndo(view.state, tr => view.dispatch(tr)), true);
  assert.equal(view.state.doc.firstChild.firstChild.textContent, 'One!');
  assert.equal(view.state.doc.child(1).textContent, 'Three');

  assert.equal(pmUndo(view.state, tr => view.dispatch(tr)), true);
  assert.equal(view.state.doc.firstChild.childCount, 4);
  assert.equal(view.state.doc.firstChild.firstChild.textContent, 'One!');
  assert.equal(pmUndo(view.state, tr => view.dispatch(tr)), true);
  assert.ok(view.state.doc.eq(doc));
});

test('Shift-Tab preserves the selected image when lifting a middle list item', t => {
  const { document, window, root } = createDOMEnv(t);
  const doc = schema.nodes.doc.create(null, parseHTMLToNodes(
    '<ul><li>Before</li><li>Left <img src="image.png" alt="Image"> right</li><li>After</li></ul>',
    { schema, ownerDocument: document }
  ));
  const view = makeView(root, doc);
  t.after(() => view.destroy());
  doc.descendants((node, pos) => {
    if (node.type === schema.nodes.image) view.dispatch(view.state.tr.setSelection(NodeSelection.create(doc, pos)));
  });
  view.dom.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true }));

  assert.equal(view.state.doc.child(1).type, schema.nodes.paragraph);
  assert.ok(view.state.selection instanceof NodeSelection);
  assert.equal(view.state.selection.node, view.state.doc.child(1).child(1));
});

test('save diagnostics preserve IPv6 host delimiters and normalize brackets in the path', t => {
  const { document, root } = createDOMEnv(
    t,
    '<p>' +
      '<a href="http://[::1]:8080/a[0]">v6</a> ' +
      '<a href="http://[fe80::1%25en0]/ok">zone</a> ' +
      '<a href="http://a@b@[::1]/">multiat</a> ' +
      '<a href="https://[1234]/">bad1</a> ' +
      '<a href="http://[::::]/">bad2</a>' +
    '</p>'
  );
  const saved = document.createElement('div');
  saved.innerHTML =
    '<p>' +
      '<a href="http://[::1]:8080/a%5B0%5D">v6</a> ' +
      '<a href="http://[fe80::1%25en0]/ok">zone</a> ' +
      '<a href="http://a@b@[::1]/">multiat</a> ' +
      '<a href="https://%5B1234%5D/">bad1</a> ' +
      '<a href="http://%5B::::%5D/">bad2</a>' +
    '</p>';
  const live = saveAppearance(root);
  assert.equal(diffAppearance(live, saveAppearance(saved)).outcome, 'ok');
  saved.querySelector('a').setAttribute('href', 'http://%5B::1%5D:8080/a%5B0%5D');
  assert.equal(diffAppearance(live, saveAppearance(saved)).diff.kind, 'links');
});

test('diagnostics track block-type mismatches (paragraph vs heading2 / list) as format diff', t => {
  const { document } = createDOMEnv(t, '');
  const live = document.createElement('div');
  live.innerHTML = '<h2>Titel</h2>';
  const saved = document.createElement('div');
  saved.innerHTML = '<p>Titel</p>';

  const diff = diffAppearance(saveAppearance(live), saveAppearance(saved), { includeContent: false });
  assert.equal(diff.outcome, 'format');
});

test('CommonMark flanking, &nbsp;, code span backticks, and HTML inline marks roundtrip cleanly', t => {
  const { document } = createDOMEnv(t);
  const html = '<p><strong>!</strong>A&nbsp;B <code>x`y</code> <mark>==z==</mark> <u title="hint">Unter</u></p>';
  const nodes = parseHTMLToNodes(html, { schema, ownerDocument: document });
  const doc = schema.nodes.doc.create(null, nodes);
  const md = serializeBlockNode(doc.firstChild, {});
  assert.ok(md.includes('<strong>!</strong>'), `Expected HTML fallback for flanking punctuation: ${md}`);
  assert.ok(md.includes('A&nbsp;B'), `Expected &nbsp; preserved: ${md}`);
  assert.ok(md.includes('`` x`y ``') || md.includes('``x`y``'), `Expected multi-backtick fence for code span: ${md}`);
  assert.ok(md.includes('<mark>\\=\\=z\\=\\=</mark>'), `Expected <mark> fallback when = touches highlight: ${md}`);
  assert.ok(md.includes('<u title="hint">Unter</u>'), `Expected inline html attribute preservation: ${md}`);
});

test('definitions-only replaceSource changes the undoable source context', t => {
  const { document, root } = createDOMEnv(t, '<div data-md-block="0"><p data-md-empty="true"><br></p></div>');
  const { doc } = parseDocumentContainer(root, [{ id: 0, hidden: false, source: '' }], { schema, ownerDocument: document });
  while (root.firstChild) root.firstChild.remove();
  const view = makeView(root, doc);

  const ctx0 = { blocks: [{ id: '0', hidden: true, source: '[a]: /eins\n' }], hiddenPrefixes: new Map(), trailingHidden: new Set(), trailingOwner: null };
  const ctx1 = { blocks: [{ id: 'r0', hidden: true, source: '[a]: /zwei\n' }], hiddenPrefixes: new Map(), trailingHidden: new Set(), trailingOwner: null };
  const contexts = new Map([['', ctx0], ['r:', ctx1]]);

  assert.equal(serializeDocument(view.state.doc, { contexts }), '[a]: /eins\n');

  const tr = view.state.tr;
  tr.setDocAttribute('sourceContext', 'r:');
  view.dispatch(tr);
  assert.equal(view.state.doc.attrs.sourceContext, 'r:');
  assert.equal(serializeDocument(view.state.doc, { contexts }), '[a]: /zwei\n');

  assert.equal(pmUndo(view.state, t => view.dispatch(t)), true);
  assert.equal(serializeDocument(view.state.doc, { contexts }), '[a]: /eins\n');

  assert.equal(pmRedo(view.state, t => view.dispatch(t)), true);
  assert.equal(serializeDocument(view.state.doc, { contexts }), '[a]: /zwei\n');
  view.destroy();
});

test('clipboard inspection validates and preserves safe formatting and rejects unsafe protocols', t => {
  const { document } = createDOMEnv(t, '');
  const bad = inspectAndCleanClipboardHTML('<a href="javascript:alert(1)">bad</a>', false, document);
  assert.equal(bad.ok, false);
  assert.equal(bad.reason, 'url');

  const good = inspectAndCleanClipboardHTML('<p><span style="font-weight:bold;background-color:#ffee9a">Hi</span></p>', false, document);
  assert.equal(good.ok, true);
  assert.ok(good.html.includes('<strong>'));
  assert.ok(good.html.includes('<mark>'));
});

test('blank_line promotes to paragraph on typing and repeated trailing hard breaks serialize cleanly without <br><br>', t => {
  const { document, root } = createDOMEnv(t,
    '<div data-md-block="0"><div class="fastra-visible-blank-line"><br></div></div>'
  );
  const { doc } = parseDocumentContainer(root, [{ id: 0, hidden: false, source: '  \n\n' }], { schema, ownerDocument: document });
  assert.equal(doc.firstChild.type.name, 'blank_line');

  // Text direkt in `blank_line` serialisiert als Text (auch vor Plugin-Umwandlung).
  const typedDoc = doc.type.create(doc.attrs, doc.firstChild.type.create(doc.firstChild.attrs, schema.text('Eingabe')));
  assert.equal(serializeBlockNode(typedDoc.firstChild, {}), 'Eingabe');

  // Absatz mit zwei abschließenden `hard_break`-Knoten -> zwei sichtbare `  `-Leerzeilen ohne `<br><br>`.
  const p = schema.nodes.paragraph.create(null, [
    schema.text('Zeile 1'),
    schema.nodes.hard_break.create(),
    schema.nodes.hard_break.create()
  ]);
  const md = serializeBlockNode(p, {});
  assert.equal(md, 'Zeile 1\n\n  \n\n  ');
});

test('ordered list start order, tight/loose separation, dynamic code fences, and opaque atoms roundtrip cleanly', t => {
  const { document } = createDOMEnv(t);
  const html =
    '<ol start="3"><li>Drei</li><li>Vier<ul><li>Unter</li></ul></li></ol>' +
    '<pre><code class="language-js">const x = ```fence```;</code></pre>' +
    '<div data-md-opaque="k1"><svg><g></g></svg></div>';
  const nodes = parseHTMLToNodes(html, { schema, ownerDocument: document });
  const doc = schema.nodes.doc.create(null, nodes);

  const listMd = serializeBlockNode(doc.child(0), {});
  assert.ok(listMd.startsWith('3. Drei\n'), `Expected start="3": ${listMd}`);
  assert.ok(listMd.includes('4. Vier\n'), `Expected sequential index 4: ${listMd}`);
  assert.ok(listMd.includes('   - Unter'), `Expected nested bullet indent: ${listMd}`);

  const codeMd = serializeBlockNode(doc.child(1), {});
  assert.ok(codeMd.startsWith('````js\n'), `Expected 4-backtick fence around triple backticks: ${codeMd}`);

  const opaqueMd = serializeBlockNode(doc.child(2), {
    opaqueSources: { k1: '```mermaid\ngraph LR; A-->B\n```' }
  });
  assert.equal(opaqueMd, '```mermaid\ngraph LR; A-->B\n```');
});

test('mounted bridge sends base in change, mounts directly on #fastra-visual, keeps Undo on same-session restart, and redacts printable keys', async t => {
  const { window, document, root } = createDOMEnv(t, '<div data-md-block="0"><p>abc</p></div>');
  document.documentElement.setAttribute('data-fastra-enhanced', 'true');

  const messages = [];
  window.webkit = {
    messageHandlers: {
      visualMarkdown: { postMessage: m => messages.push(m) },
      markdownCopy: { postMessage: m => messages.push({ handler: 'copy', ...m }) }
    }
  };

  const api = installFastraVisualBridge();
  const ok = await api.start({
    session: 's1',
    markdown: 'abc',
    blocks: [{ id: 0, hidden: false, source: 'abc' }],
    opaqueSources: {}
  });
  assert.equal(ok, true);
  assert.equal(root.classList.contains('ProseMirror'), true);
  assert.equal(root.isContentEditable || root.contentEditable === 'true', true);
  assert.equal(root.querySelector('.ProseMirror'), null);

  // Tippen / Einfügen sendet `change` MIT `base`.
  api.command('insertText', 'X');
  const change = messages.findLast(m => m.kind === 'change');
  assert.ok(change);
  assert.equal(change.base, 'abc');
  assert.equal(change.markdown, 'Xabc');

  // Same-session restart mit identischem Markdown behält Undo-Verlauf!
  const restarted = await api.start({
    session: 's1',
    markdown: 'Xabc',
    blocks: [{ id: 0, hidden: false, source: 'Xabc' }],
    opaqueSources: {}
  });
  assert.equal(restarted, true);
  assert.equal(api.canUndo(), true);

  // Druckbare Zeichen in keydown-Diagnose werden redigiert.
  root.dispatchEvent(new window.KeyboardEvent('keydown', { key: '文', metaKey: true, bubbles: true }));
  const redacted = api.diagnosticReport(false);
  assert.ok(!JSON.stringify(redacted).includes('文'));
});

test('inline formatting protects math atoms, space-padding flanking preserves spaces, NBSP avoids token collision, and link titles stay escaped', t => {
  const { document, root } = createDOMEnv(t, '<p>before <span data-tex="x">x</span> after</p>');
  const nodes = parseHTMLToNodes(root.innerHTML, { schema, ownerDocument: document });
  const view = makeView(root, schema.nodes.doc.create(null, nodes));
  view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, 2, view.state.doc.content.size - 2)));

  let rejected = false;
  const res = executeVisualCommand(view, 'code', null, {
    schema,
    postMessage: msg => { if (msg.kind === 'protectedFormat') rejected = true; }
  });
  assert.equal(res.executed, false);
  assert.equal(rejected, true);
  view.destroy();

  // Astra #9 & #10 & Sol #16
  const mdNodes = parseHTMLToNodes(
    '<p>a<strong> b </strong>c <mark> d </mark>e FASTRANBSPTOKEN0X\u00a0 <a href="https://example.com/a b" title="Co &amp; copy: &amp;copy;">link</a></p>',
    { schema, ownerDocument: document }
  );
  const md = serializeBlockNode(mdNodes[0], {});
  assert.ok(md.includes('a **b** c'), `Spaces lost around bold: ${md}`);
  assert.ok(md.includes('==d== e'), `Highlight should preserve spaces around marks: ${md}`);
  assert.ok(md.includes('FASTRANBSPTOKEN0X&nbsp;'), `Literal token overwritten: ${md}`);
  assert.ok(md.includes('<https://example.com/a b>'), `Space URL must use angle delimiters: ${md}`);
  assert.ok(md.includes('&amp;copy;'), `Entity-like sequence in title must be escaped: ${md}`);

  // Nested mark ordering (**==Marked==**) + code preserveWhitespace
  const nestedDoc = schema.nodes.doc.create(null, parseHTMLToNodes('<p><strong><mark>Marked</mark></strong></p><p><code>A<br>  <br>B</code></p>', { schema, ownerDocument: document }));
  assert.equal(serializeBlockNode(nestedDoc.child(0), {}), '**==Marked==**');
  const codeBlankMd = serializeBlockNode(nestedDoc.child(1), {});
  assert.ok(codeBlankMd.includes('`A`  \n`  `  \n`B`'), `Expected blank code span preserved: ${codeBlankMd}`);
});

test('DOM range selection syncs highlight and copy events, and taskList marks newly wrapped items', async t => {
  const { window, document, root } = createDOMEnv(t, '<div data-md-block="0"><p>Textmarker Punkt</p></div>');
  document.documentElement.setAttribute('data-fastra-enhanced', 'true');
  const copied = [];
  window.webkit = {
    messageHandlers: {
      visualMarkdown: { postMessage: () => {} },
      markdownCopy: { postMessage: m => copied.push(m) }
    }
  };
  const api = installFastraVisualBridge();
  await api.start({
    session: 'sel-test',
    markdown: 'Textmarker Punkt\n',
    blocks: [{ id: 0, hidden: false, source: 'Textmarker Punkt\n' }],
    opaqueSources: {}
  });

  const textNode = root.querySelector('p').firstChild;
  const r = document.createRange();
  r.setStart(textNode, 0);
  r.setEnd(textNode, 10);
  window.getSelection().removeAllRanges();
  window.getSelection().addRange(r);
  assert.equal(api.command('highlight'), true);
  assert.equal(root.querySelector('mark')?.textContent, 'Textmarker');

  const markText = root.querySelector('mark').firstChild;
  const copyRange = document.createRange();
  copyRange.setStart(markText, 0);
  copyRange.setEnd(markText, 10);
  window.getSelection().removeAllRanges();
  window.getSelection().addRange(copyRange);
  root.dispatchEvent(new window.Event('copy', { bubbles: true, cancelable: true }));
  assert.equal(copied.length, 1);
  assert.equal(copied[0].markdown, '==Textmarker==');

  api.completeClipboard(copied[0].bookmark, false, true);
  assert.equal(api.command('taskList'), true);
  assert.ok(root.querySelector('li[data-task="unchecked"] input[type="checkbox"]'));
});

test('Astra #7, #8 & Sol #12, #13, #14: Enter split without merge, trailing hard break blank lines, list numbering, input rules, checkbox state', t => {
  const { document, root } = createDOMEnv(t, '<div data-md-block="0"><p>abc</p></div>');
  const { doc, parsedGroups } = parseDocumentContainer(root, [{ id: 0, hidden: false, source: 'abc' }], { schema, ownerDocument: document });
  const originals = new Map([['0', { source: 'abc', ...parsedGroups.get('0') }]]);
  while (root.firstChild) root.firstChild.remove();
  const view = makeView(root, doc);

  // Enter mitten in `abc` nach `a` -> zwei getrennte Absätze (`a\n\nbc...`), nie wieder zu `abc` verklebt!
  view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, 2)));
  executeVisualCommand(view, 'insertParagraph', null, { schema });
  const splitMd = serializeDocument(view.state.doc, { originals });
  assert.ok(splitMd.startsWith('a\n\nbc'), `Expected split paragraphs, got: ${splitMd}`);

  // Harter Umbruch am Absatzende -> `Alpha\n\n  `
  const pNode = schema.nodes.paragraph.create(null, [schema.text('Alpha')]);
  const hbView = makeView(document.createElement('div'), schema.nodes.doc.create(null, [pNode]));
  hbView.dispatch(hbView.state.tr.setSelection(TextSelection.create(hbView.state.doc, 6)));
  executeVisualCommand(hbView, 'hardBreak', null, { schema });
  assert.equal(serializeDocument(hbView.state.doc, {}), 'Alpha\n\n  \n\n');
  hbView.destroy();

  // Ordered list start preservation (`4. First`, `5. Second`, `6. Third` -> lift `5.` -> `6. Third`)
  const olNodes = parseHTMLToNodes('<ol start="4"><li>First</li><li>Second</li><li>Third</li></ol>', { schema, ownerDocument: document });
  const olView = makeView(document.createElement('div'), schema.nodes.doc.create(null, olNodes));
  let secondPos = null;
  olView.state.doc.descendants((n, pos) => {
    if (n.isText && n.text === 'Second') { secondPos = pos + 1; return false; }
    return true;
  });
  olView.dispatch(olView.state.tr.setSelection(TextSelection.create(olView.state.doc, secondPos)));
  executeVisualCommand(olView, 'plainParagraph', null, { schema });
  const olMd = serializeDocument(olView.state.doc, {});
  assert.ok(olMd.includes('4. First'), olMd);
  assert.ok(olMd.includes('6. Third'), `Expected 6. Third preserved after middle lift: ${olMd}`);
  olView.destroy();
  view.destroy();
});

test('Regression: blank_line delete collapses to empty markdown and table cells preserve outer spaces', t => {
  const { document } = createDOMEnv(t, '');
  const boldAndBlank = [
    schema.nodes.paragraph.create(null, [schema.text('Bold', [schema.marks.strong.create()])]),
    schema.nodes.blank_line.create()
  ];
  const delView = makeView(document.createElement('div'), schema.nodes.doc.create(null, boldAndBlank));
  const textNodePos = 1;
  const blankEndPos = boldAndBlank[0].nodeSize + boldAndBlank[1].nodeSize - 1;
  delView.dispatch(delView.state.tr.setSelection(TextSelection.create(delView.state.doc, textNodePos, blankEndPos)));
  executeVisualCommand(delView, 'delete', null, { schema });
  assert.equal(serializeDocument(delView.state.doc, { lastInputType: 'deleteContentBackward' }), '');
  delView.destroy();

  const tableNodes = parseHTMLToNodes(
    '<table data-md-table="gfm"><thead><tr><th>  A  B  </th><th>C</th></tr></thead><tbody><tr><td> </td><td>  D  </td></tr></tbody></table>',
    { schema, ownerDocument: document }
  );
  const cells = [];
  tableNodes[0].descendants(n => {
    if (n.type.name === 'table_header' || n.type.name === 'table_cell') cells.push(n.textContent);
    return true;
  });
  assert.deepEqual(cells, ['  A  B  ', 'C', ' ', '  D  ']);

  // 1) Gelöschtes Dokument mit trailing verstecktem Whitespace-Block (`"\n\n"`) -> `""`
  const boldCtxBlocks = [
    { id: 0, hidden: false, source: '**Bold**\n\n' },
    { id: 1, hidden: true, source: '\n\n' }
  ];
  const { document: d2, root: r2 } = createDOMEnv(t, '<div data-md-block="0"><p><strong>Bold</strong></p></div>');
  const { doc: d2Doc, parsedGroups: d2Groups } = parseDocumentContainer(r2, boldCtxBlocks, { schema, ownerDocument: d2 });
  const d2Contexts = new Map([['', { blocks: boldCtxBlocks, hiddenPrefixes: new Map(), trailingHidden: new Set([1]), trailingOwner: '0' }]]);
  const d2View = makeView(d2.createElement('div'), d2Doc);
  d2View.dispatch(d2View.state.tr.setSelection(TextSelection.create(d2View.state.doc, 1, d2View.state.doc.content.size - 1)));
  executeVisualCommand(d2View, 'delete', null, { schema });
  assert.equal(serializeDocument(d2View.state.doc, { contexts: d2Contexts, originals: new Map([['0', { source: '**Bold**\n\n', ...d2Groups.get('0') }]]), lastInputType: '' }), '');
  d2View.destroy();

  // 2) `blank_line` (`"  \n"`) + versteckte Trennzeile `"\n"` vor Folgeblock -> nach H2 genau `"\n\n"`
  const t1Blocks = [
    { id: 0, hidden: false, source: '# Titel\n\n' },
    { id: 1, hidden: false, source: '  \n' },
    { id: 2, hidden: true, source: '\n' },
    { id: 3, hidden: false, source: 'Absatz danach\n' }
  ];
  const { document: d3, root: r3 } = createDOMEnv(t, '<div data-md-block="0"><h1>Titel</h1></div><div data-md-block="1"><div class="fastra-visible-blank-line"><br></div></div><div data-md-block="3"><p>Absatz danach</p></div>');
  const { doc: d3Doc, parsedGroups: d3Groups } = parseDocumentContainer(r3, t1Blocks, { schema, ownerDocument: d3 });
  const d3Origins = new Map();
  for (const b of t1Blocks) {
    if (!b.hidden) d3Origins.set(String(b.id), { source: b.source, ...d3Groups.get(String(b.id)) });
  }
  const d3Contexts = new Map([['', { blocks: t1Blocks, hiddenPrefixes: new Map([['3', [t1Blocks[2]]]]), trailingHidden: new Set(), trailingOwner: '3' }]]);
  const d3View = makeView(d3.createElement('div'), d3Doc);
  const blankStart = d3Doc.firstChild.nodeSize + 1;
  d3View.dispatch(d3View.state.tr.setSelection(TextSelection.create(d3Doc, blankStart)));
  executeVisualCommand(d3View, 'heading2', null, { schema });
  executeVisualCommand(d3View, 'insertText', 'Zwischen', { schema });
  assert.equal(serializeDocument(d3View.state.doc, { contexts: d3Contexts, originals: d3Origins }), '# Titel\n\n## Zwischen\n\nAbsatz danach\n');
  d3View.destroy();

  // 3) Tabellenzellen mit Rand- und Mehrfachleerzeichen erhalten `&#32;`
  const tNode = parseHTMLToNodes('<table data-md-table="gfm"><thead><tr><th>  A  B  </th><th>C</th></tr></thead><tbody><tr><td> </td><td>  D  </td></tr></tbody></table>', { schema, ownerDocument: d3 })[0];
  const tMd = serializeBlockNode(tNode, {});
  assert.ok(tMd.includes('&#32;&#32;A&#32;&#32;B&#32;&#32;'), tMd);
  assert.ok(tMd.includes('| &#32; | &#32;&#32;D&#32;&#32; |'), tMd);
});

test('Selection preservation on fence unlock and table selectionchange context update', async t => {
  const { document, window, root } = createDOMEnv(t,
    '<div data-md-block="0"><p>Hello world</p></div>' +
    '<div data-md-block="1"><table data-md-table="gfm"><thead><tr><th>A</th><th>B</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr></tbody></table></div>'
  );
  globalThis.Node = window.Node;
  globalThis.Element = window.Element;
  globalThis.HTMLElement = window.HTMLElement;
  globalThis.Text = window.Text;
  globalThis.Range = window.Range;
  globalThis.MutationObserver = window.MutationObserver;
  globalThis.getSelection = () => window.getSelection();
  document.documentElement.setAttribute('data-fastra-enhanced', 'true');
  const messages = [];
  window.webkit = { messageHandlers: { visualMarkdown: { postMessage: m => messages.push(m) }, markdownCopy: { postMessage() {} } } };
  const api = installFastraVisualBridge();
  await api.start({
    session: 's-sel',
    markdown: 'Hello world\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n',
    blocks: [
      { id: 0, hidden: false, source: 'Hello world\n\n' },
      { id: 1, hidden: false, source: '| A | B |\n| --- | --- |\n| 1 | 2 |\n' }
    ],
    opaqueSources: {},
    imageTransactions: {}
  });
  const snap = api.prepareAction('s-sel', 'act-1');
  assert.ok(snap);
  const p = root.querySelector('p');
  const r = document.createRange();
  r.selectNodeContents(p);
  window.getSelection().removeAllRanges();
  window.getSelection().addRange(r);
  api.completeAction('s-sel', 'act-1');
  assert.equal(api.command('bold'), true);
  assert.ok(api.markdown().startsWith('**Hello world**'));

  const cells = root.querySelectorAll('td');
  const rCross = document.createRange();
  rCross.setStart(cells[0].firstChild, 0);
  rCross.setEnd(cells[1].firstChild, 1);
  window.getSelection().removeAllRanges();
  window.getSelection().addRange(rCross);
  document.dispatchEvent(new window.Event('selectionchange'));
  const tableCtxMsgs = messages.filter(m => m.kind === 'tableContext');
  assert.equal(tableCtxMsgs.at(-1)?.context?.reason, 'selection');
});

test('NodeSelection on image survives selectionchange event', async t => {
  const { document, window, root } = createDOMEnv(t,
    '<div data-md-block="0"><p><img src="img.png" alt="alt"></p></div>'
  );
  globalThis.Node = window.Node;
  globalThis.Element = window.Element;
  globalThis.HTMLElement = window.HTMLElement;
  globalThis.Text = window.Text;
  globalThis.Range = window.Range;
  globalThis.MutationObserver = window.MutationObserver;
  globalThis.getSelection = () => window.getSelection();
  document.documentElement.setAttribute('data-fastra-enhanced', 'true');
  window.webkit = { messageHandlers: { visualMarkdown: { postMessage() {} }, markdownCopy: { postMessage() {} } } };
  const api = installFastraVisualBridge();
  await api.start({
    session: 's-img',
    markdown: '![alt](img.png)\n',
    blocks: [{ id: 0, hidden: false, source: '![alt](img.png)\n' }],
    opaqueSources: {},
    imageTransactions: {}
  });
  const img = root.querySelector('img[src="img.png"]');
  assert.ok(img);
  const p = img.parentNode;
  document.elementFromPoint = () => img;
  img.dispatchEvent(new window.MouseEvent('click', { bubbles: true, cancelable: true }));
  assert.equal(img.hasAttribute('data-md-selected-image'), true);

  // WebKit fires a collapsed selectionchange right after img selection; NodeSelection must remain intact.
  const rCollapsed = document.createRange();
  rCollapsed.setStart(p, 0);
  rCollapsed.collapse(true);
  window.getSelection().removeAllRanges();
  window.getSelection().addRange(rCollapsed);
  document.dispatchEvent(new window.Event('selectionchange'));
  assert.equal(img.hasAttribute('data-md-selected-image'), true);
});



async function mountBridge(t, html, markdown, blocks, extra = {}) {
  const environment = createDOMEnv(t, html);
  const { window, document } = environment;
  document.documentElement.setAttribute('data-fastra-enhanced', 'true');
  const messages = [];
  const copies = [];
  window.webkit = { messageHandlers: {
    visualMarkdown: { postMessage: message => messages.push(message) },
    markdownCopy: { postMessage: message => copies.push(message) }
  } };
  const api = installFastraVisualBridge();
  const started = await api.start({ session: 'fixture', markdown, blocks, opaqueSources: {}, ...extra });
  return { ...environment, api, started, messages, copies };
}

test('first save resolves image paths for this document only', async t => {
  const html = '<div data-md-block="0"><p><img src="" data-md-src="sample.png" alt="A"></p></div>';
  const markdown = '![A](sample.png)\n';
  const blocks = [{ id: 0, hidden: false, source: markdown }];
  const { api, document, root, started, messages } = await mountBridge(t, html, markdown, blocks, { trackUnresolvedImages: true });
  assert.ok(started);
  const before = api.prepareAction('fixture', 'before');
  assert.deepEqual(before.unresolvedImageSources, ['sample.png']);
  api.completeAction('fixture', 'before');
  const url = 'fastra-preview://image/first';
  api.adoptDocumentURL({ 'sample.png': url }, 'fixture');
  assert.equal(root.querySelector('img[data-md-src]').getAttribute('src'), url);
  const after = api.prepareAction('fixture', 'after');
  assert.equal(after.unresolvedImageSources, undefined);
  // Reine Vorschau-Token-Aktualisierungen dürfen weder mutationVersion erhöhen
  // noch ein change-Event auslösen, damit compareSaveAppearance nicht scheitert.
  assert.equal(after.mutationVersion, before.mutationVersion);
  const refreshed = 'fastra-preview://image/second';
  api.refreshImageSources({ [url]: refreshed }, ['different-image'], 'fixture');
  assert.equal(root.querySelector('img[data-md-src]').getAttribute('src'), url);
  assert.equal(api.compareSaveAppearance('fixture', 'after', after.revision, html, after.mutationVersion)?.outcome, 'ok');
  api.refreshImageSources({ [url]: refreshed }, null, 'fixture');
  assert.equal(root.querySelector('img[data-md-src]').getAttribute('src'), refreshed);
  const comparison = api.compareSaveAppearance('fixture', 'after', after.revision, html, after.mutationVersion);
  assert.equal(comparison?.outcome, 'ok');
  assert.equal(comparison?.mutationVersion, after.mutationVersion);
  api.updateLocalImages({ second: { uri: 'fastra-preview://image/third', raw: 'sample.png' } });
  assert.equal(root.querySelector('img[data-md-src]').getAttribute('src'), 'fastra-preview://image/third');
  assert.equal(api.compareSaveAppearance('fixture', 'after', after.revision, html, after.mutationVersion)?.outcome, 'ok');
  assert.equal(messages.some(message => message.kind === 'change'), false);
  api.completeAction('fixture', 'after');

  const next = document.createElement('div');
  next.id = 'fastra-visual';
  next.innerHTML = html;
  root.replaceWith(next);
  assert.ok(await api.start({ session: 'next', markdown, blocks, trackUnresolvedImages: true }));
  api.adoptDocumentURL({ 'sample.png': url }, 'fixture');
  assert.equal(next.querySelector('img[data-md-src]').getAttribute('src'), '');
  assert.deepEqual(api.prepareAction('next', 'next-save').unresolvedImageSources, ['sample.png']);
});

function selectContents(environment, element, collapse = false) {
  const range = environment.document.createRange();
  range.selectNodeContents(element);
  if (collapse) range.collapse(true);
  const selection = environment.window.getSelection();
  selection.removeAllRanges();
  selection.addRange(range);
}

test('a failed start leaves the document read-only and emits no changes', async t => {
  const { root, api, started, messages } = await mountBridge(t, '<p>Mismatch</p>', 'Source', []);
  assert.equal(started, false);
  assert.equal(root.contentEditable, 'false');
  assert.equal(api.command('insertText', 'Edit'), false);
  assert.equal(api.prepareAction(), null);
  api.flush();
  assert.equal(messages.some(message => message.kind === 'change'), false);
});

test('a full table cell accepts an owned local image and rolls back to its exact previous state', async t => {
  const markdown = '| Header |\n| --- |\n| Old |\n';
  const html = '<div data-md-block="0"><table data-md-table="gfm"><tr><th>Header</th></tr><tr><td>Old</td></tr></table></div>';
  const env = await mountBridge(t, html, markdown, [{ id: 0, source: markdown }]);
  assert.equal(env.started, true);
  const { api, root, messages } = env;
  selectContents(env, root.querySelector('td'));
  const uri = 'fastra-preview://image/preview';
  assert.equal(api.insertBookmarked(api.bookmark(), '<p><img src="' + uri + '" data-md-src="images/photo.png" alt="Photo"></p>',
                                    {}, 'photo-transaction', [uri], true), true);
  assert.equal(root.querySelector('td img[data-md-src]').getAttribute('src'), uri);
  assert.equal(root.querySelector('td').textContent, '');
  assert.match(api.markdown(), /!\[Photo\]\(<images\/photo\.png>\)/);
  const change = messages.findLast(message => message.kind === 'change');
  assert.deepEqual(change.imageTransactions, ['photo-transaction']);
  const snapshot = api.prepareAction();
  assert.equal(snapshot.revision, change.revision);
  assert.equal(snapshot.imageFenceRevision, change.revision);
  assert.equal(snapshot.inputType, 'insertFromPaste');
  assert.equal(api.rollbackImageChange(change.revision - 1, markdown), false);
  assert.equal(api.rollbackImageChange(change.revision, markdown), true);
  api.completeAction('fixture');
  api.completeImageAction('fixture', change.revision);
  const position = messages.findLast(message => message.kind === 'tableContext');
  assert.equal(position.revision, change.revision);
  assert.equal(position.context.reason, '');
  assert.equal(position.context.canAddRowAfter, true);
  assert.equal(api.markdown(), markdown);
  assert.equal(root.querySelector('td').textContent, 'Old');
  assert.equal(api.canUndo(), false);
  assert.equal(root.contentEditable, 'true');
});

test('Linux clipboard TSV expands a table and rich HTML in a code block becomes plain text', async t => {
  const text = '| First |\n| --- |\n| Old |\n\n' + '~~~\ncode\n~~~\n';
  const blocks = [{ id: 0, source: text.split('~~~')[0] }, { id: 1, source: '~~~\ncode\n~~~\n' }];
  const html = '<div data-md-block="0"><table data-md-table="gfm"><tr><th>First</th></tr><tr><td>Old</td></tr></table></div>' +
    '<div data-md-block="1"><pre><code>code\n</code></pre></div>';
  const env = await mountBridge(t, html, text, blocks);
  const { api, root } = env;
  assert.equal(env.started, true);
  selectContents(env, root.querySelector('td'));
  assert.equal(api.insertClipboardText(api.bookmarkClipboard(), 'new\tsecond\nnext\tlast'), true);
  assert.deepEqual([...root.querySelectorAll('td')].map(cell => cell.textContent), ['new', 'second', 'next', 'last']);
  selectContents(env, root.querySelector('pre code'));
  assert.equal(api.insertClipboardHTML(api.bookmarkClipboard(), '<p><b>alpha</b></p><p>beta</p>').ok, true);
  assert.equal(root.querySelector('pre code').textContent, 'alpha\nbeta');
  assert.equal(root.querySelector('pre b'), null);
});

test('reference definitions survive deletion of their first visible block and atom boundaries match on save', async t => {
  const definitions = '[ref]: /path\n\n';
  const markdown = definitions + 'First\n\nLast';
  const blocks = [{ id: 0, hidden: true, source: definitions }, { id: 1, source: 'First\n\n' }, { id: 2, source: 'Last' }];
  const html = '<div data-md-block="1"><p>First</p></div><div data-md-block="2"><p>Last</p></div>';
  const env = await mountBridge(t, html, markdown, blocks);
  assert.equal(env.started, true);
  const { document, root, window, api } = env;
  const end = root.querySelectorAll('p')[1].firstChild;
  const range = document.createRange();
  range.setStart(root.querySelector('p').firstChild, 0);
  range.setEnd(end, 0);
  window.getSelection().removeAllRanges();
  window.getSelection().addRange(range);
  assert.equal(api.command('delete'), true);
  assert.equal(api.markdown(), definitions + 'Last');

  const live = document.createElement('div');
  const saved = document.createElement('div');
  live.innerHTML = '<div data-tex="a"></div><section data-md-opaque="x"></section>';
  saved.innerHTML = '<div data-md-block="0"><div data-tex="a"></div></div>' +
    '<div data-md-block="1"><section data-md-opaque="x"></section></div>';
  assert.equal(diffAppearance(saveAppearance(live), saveAppearance(saved), { includeContent: false }).outcome, 'ok');
});

test('Linux source replacement renders Mermaid before adopting the source', async t => {
  const env = await mountBridge(t, '<div data-md-block="0"><p>Before</p></div>', 'Before',
                                [{ id: 0, source: 'Before' }], { sourceReplacements: true });
  assert.equal(env.started, true);
  const { api, document, root, window } = env;
  const diagram = '~~~mermaid\nflowchart LR; A-->B\n~~~\n';
  window.fastraEnhanceMarkdown = async holder => {
    assert.equal(holder.isConnected, true);
    holder.querySelector('pre').replaceWith(document.createElementNS('http://www.w3.org/2000/svg', 'svg'));
  };
  const html = '<div data-md-block="0"><section data-md-opaque="chart"><pre><code class="language-mermaid">flowchart LR; A--&gt;B</code></pre></section></div>';
  assert.equal(await api.replaceSource('Before', html, { markdown: diagram, blocks: [{ id: 0, source: diagram }],
                                                        opaqueSources: { chart: diagram } }, 'next:'), true);
  assert.ok(root.querySelector('section svg'));
  assert.equal(document.body.children.length, 1);
  assert.equal(api.undo(), true);
  assert.equal(api.markdown(), 'Before');
});

test('the native insert-table command selects the first empty cell', async t => {
  const env = await mountBridge(t, '<div data-md-block="0"><p>Keep</p></div>', 'Keep', [{ id: 0, source: 'Keep' }]);
  const { api, root, window } = env;
  assert.equal(api.command('insertTable', { rows: 2, columns: 2 }), true);
  assert.equal(root.querySelectorAll('th,td').length, 4);
  assert.ok([...root.querySelectorAll('th,td')].every(cell => cell.textContent === ''));
  assert.equal(root.querySelector('th').contains(window.getSelection().anchorNode), true);
  assert.doesNotMatch(api.markdown(), /<br>/);
});

test('edited Markdown preserves literal break markers, HTML attributes and table pipes', t => {
  const { document } = createDOMEnv(t);
  const html = '<p>one<br>---</p><h2>Literal ###</h2>' +
    '<p><abbr title="one">first</abbr><abbr title="two">second</abbr></p>' +
    '<table data-md-table="gfm"><tr><th><a href="https://example.test/a|b" title="a|b">link</a></th>' +
    '<th><img src="a|b.png" alt="a|b" title="&amp;copy;"></th></tr><tr><td>X</td><td>Y</td></tr></table>';
  const blocks = parseHTMLToNodes(html, { schema, ownerDocument: document });
  assert.equal(serializeBlockNode(blocks[0]), 'one  \n\\---');
  assert.equal(serializeBlockNode(blocks[1]), '## Literal \\###');
  assert.equal(serializeBlockNode(blocks[2]), '<abbr title="one">first</abbr><abbr title="two">second</abbr>');
  const header = serializeBlockNode(blocks[3]).split('\n')[0];
  assert.match(header, /\[link\]\(https:\/\/example\.test\/a\\\|b "a\\\|b"\)/);
  assert.match(header, /!\[a\\\|b\]\(<a\\\|b\.png> "&amp;copy;"\)/);
});

test(' a final paragraph converted to a heading retains its file ending', async t => {
  for (const ending of ['', '\n', '\r\n', '\r']) {
    const newline = ending || '\n';
    const prefix = '[ref]: <https://example.test/> "Label"' + newline + newline + '# Title' + newline + newline;
    const source = prefix + 'Heading target' + ending;
    const { api, root, ...env } = await mountBridge(t,
      '<div data-md-block="1"><h1>Title</h1></div><div data-md-block="2"><p>Heading target</p></div>',
      source, [
        { id: 0, hidden: true, source: '[ref]: <https://example.test/> "Label"' + newline + newline },
        { id: 1, source: '# Title' + newline + newline },
        { id: 2, source: 'Heading target' + ending }
      ]);
    selectContents({ ...env, root }, root.querySelector('p'));
    assert.equal(api.command('heading2'), true);
    assert.equal(api.markdown(), prefix + '## Heading target' + ending);
    assert.equal(api.undo(), true);
    assert.equal(api.markdown(), source);
  }
});

test('list conversion preserves the source separator before a link definition', async t => {
  for (const ending of ['\n', '\r\n', '\r']) {
    const preamble = 'Preamble' + ending.repeat(2);
    const list = '+ First' + ending.repeat(3);
    const definitions = '[ref]: <https://example.test/> "Label"' + ending.repeat(2);
    const after = '[Read][ref]' + ending;
    const source = preamble + list + definitions + after;
    const { api, root, ...env } = await mountBridge(t,
      '<div data-md-block="1"><p>Preamble</p></div>'
      + '<div data-md-block="2"><ul><li>First</li></ul></div>'
      + '<div data-md-block="4"><p><a href="https://example.test/" title="Label">Read</a></p></div>',
      source, [
        { id: 1, source: preamble },
        { id: 2, source: list },
        { id: 3, hidden: true, source: definitions },
        { id: 4, source: after }
      ]);
    selectContents({ ...env, root }, root.querySelector('li'));
    assert.equal(api.command('orderedList'), true);
    assert.equal(api.markdown(), preamble + '1. First' + ending.repeat(3) + definitions + after);
    assert.equal(api.undo(), true);
    assert.equal(api.markdown(), source);
  }
});

test('editing one ordered list preserves its delimiter before the next list', async t => {
  const source = '3) First\r\n\r\n1. Second\r\n';
  const { api, root, ...env } = await mountBridge(t,
    '<div data-md-block="0"><ol start="3"><li>First</li></ol></div>' +
    '<div data-md-block="1"><ol><li>Second</li></ol></div>', source, [
      { id: 0, source: '3) First\r\n\r\n', orderedDelimiters: [')'] },
      { id: 1, source: '1. Second\r\n', orderedDelimiters: ['.'] }
    ]);
  selectContents({ ...env, root }, root.querySelector('li'));
  assert.equal(api.command('bold'), true);
  assert.equal(api.markdown(), source.replace('First', '**First**'));
  assert.equal(api.undo(), true);
  assert.equal(api.markdown(), source);
});

test('editing a quoted diagram keeps all quote prefixes and CRLF line endings', async t => {
  const diagram = '````mermaid\r\n```\r\ngraph LR; A-->B\r\n````';
  const source = '> First\r\n>\r\n' + diagram.split('\r\n').map(line => '> ' + line).join('\r\n') + '\r\n';
  const { api, root, ...env } = await mountBridge(t,
    '<div data-md-block="0"><blockquote><p>First</p><section data-md-opaque="diagram">' +
    '<pre><code>graph LR; A--&gt;B</code></pre></section></blockquote></div>', source,
    [{ id: 0, source }], { opaqueSources: { diagram } });
  selectContents({ ...env, root }, root.querySelector('p'));
  assert.equal(api.command('bold'), true);
  assert.equal(api.markdown(), source.replace('First', '**First**'));
  assert.equal(api.undo(), true);
  assert.equal(api.markdown(), source);
});

test('editing a list item keeps a multiline formula inside the item', async t => {
  const formula = '$$\r\n  x+y\r\n  $$';
  const source = '- First\r\n\r\n  ' + formula + '\r\n';
  const { api, root, ...env } = await mountBridge(t,
    '<div data-md-block="0"><ul><li><p>First</p><div class="math-block" ' +
    'data-tex="x+y" data-md-math-source="formula"></div></li></ul></div>', source,
    [{ id: 0, source, bulletMarkers: ['-'] }], { opaqueSources: { formula } });
  selectContents({ ...env, root }, root.querySelector('p'));
  assert.equal(api.command('bold'), true);
  assert.equal(api.markdown(), source.replace('First', '**First**'));
});

test('editing a list paragraph keeps protected formulas and their adjacent line breaks', async t => {
  for (const { type, tex, html } of [
    { type: 'math', tex: '  x+y', html: '<span class="math-block" data-tex="x+y" data-md-math-source="formula"></span>' },
    { type: 'opaque', tex: '  x+`literal`', html: '<span class="math-source" data-md-opaque="formula" data-md-math-source="formula">formula</span>' },
  ]) {
    await t.test(type, async sub => {
      const formula = ['','    $$', '    ' + tex, '    $$',''].join('\r\n');
      const source = `10. First${formula}    After\r\n`;
      const { api, root, ...env } = await mountBridge(sub,
        `<div data-md-block="0"><ol start="10"><li><p>First${html}After</p></li></ol></div>`,
        source, [{ id: 0, source }], { opaqueSources: { formula } });
      const paragraph = root.querySelector('p');
      const selection = env.document.defaultView.getSelection();
      selection.setBaseAndExtent(paragraph.firstChild, 0, paragraph.firstChild, 5);
      assert.equal(api.command('bold'), true);
      assert.equal(api.markdown(), source.replace('First', '**First**'));
      assert.equal(api.undo(), true);
      assert.equal(api.markdown(), source);
    });
  }
});

test('a hidden link definition separates lists without changing either marker', async t => {
  for (const { tag, marker, metadata } of [
    { tag: 'ul', marker: '-', metadata: { bulletMarkers: ['-'] } },
    { tag: 'ol', marker: '1.', metadata: { orderedDelimiters: ['.'] } },
  ]) {
    await t.test(tag, async sub => {
      const first = `${marker} First\n\n`;
      const definition = '[ref]: https://example.test/\n\n';
      const last = `${marker} Second\n`;
      const source = first + definition + last;
      const { api, root, ...env } = await mountBridge(sub,
        `<div data-md-block="0"><${tag}><li>First</li></${tag}></div>` +
        `<div data-md-block="2"><${tag}><li>Second</li></${tag}></div>`,
        source, [
          { id: 0, source: first, ...metadata },
          { id: 1, source: definition, hidden: true },
          { id: 2, source: last, ...metadata },
        ]);
      selectContents({ ...env, root }, root.querySelector('li'));
      assert.equal(api.command('bold'), true);
      assert.equal(api.markdown(), source.replace('First', '**First**'));
    });
  }
});

test('numbering one nested item preserves existing bullet markers and table source', async t => {
  const list = '+ Outer\r\n  + First\r\n  + Target\r\n+ Last\r\n\r\n\r\n';
  const table = '|  Name | Value |\r\n| :--- | ---: |\r\n| A &amp; B | [link][ref] |\r\n\r\n';
  const definition = '[ref]: <https://example.test/> "Label"\r\n';
  const source = list + table + definition;
  const { api, root, ...env } = await mountBridge(t,
    '<div data-md-block="1"><ul><li>Outer<ul><li>First</li><li>Target</li></ul></li><li>Last</li></ul></div>'
    + '<div data-md-block="2"><table data-md-table="gfm"><tr><th>Name</th><th>Value</th></tr>'
    + '<tr><td>A &amp; B</td><td><a href="https://example.test/">link</a></td></tr></table></div>',
    source, [
      { id: 1, source: list, bulletMarkers: ['+', '+'] },
      { id: 2, source: table },
      { id: 3, source: definition, hidden: true }
    ]);
  selectContents({ ...env, root }, root.querySelector('ul ul li:nth-child(2)'));
  assert.equal(api.command('orderedList'), true);
  assert.equal(api.markdown(), source.replace('  + Target', '  1. Target'));
  assert.equal(api.undo(), true);
  assert.equal(api.markdown(), source);
});

test('Shift-Tab moves the last ordered subitem without rewriting its CRLF neighbors', async t => {
  const heading = '# List regression\r\n\r\n';
  const list = '+ Parent marker\r\n\r\n    7) Nested seven\r\n    8) Target lift this line\r\n+ Tail marker\r\n\r\n';
  const table = '| A | B |\r\n| - | - |\r\n| C | D |\r\n\r\n';
  const definition = '[tail]: https://example.org/tail\r\n\r\n';
  const tail = 'Final sentinel\r\n\r\n';
  const source = heading + list + table + definition + tail;
  const { api, root, ...env } = await mountBridge(t,
    '<div data-md-block="1"><h1>List regression</h1></div>'
    + '<div data-md-block="2"><ul><li><p>Parent marker</p><ol start="7"><li>Nested seven</li><li>Target lift this line</li></ol></li><li><p>Tail marker</p></li></ul></div>'
    + '<div data-md-block="3"><table data-md-table="gfm"><tr><th>A</th><th>B</th></tr><tr><td>C</td><td>D</td></tr></table></div>'
    + '<div data-md-block="5"><p>Final sentinel</p></div>', source, [
      { id: 1, source: heading },
      { id: 2, source: list, bulletMarkers: ['+'] },
      { id: 3, source: table },
      { id: 4, source: definition, hidden: true },
      { id: 5, source: tail }
    ]);
  const target = root.querySelector('ol li:nth-child(2)');
  selectContents({ ...env, root }, target);
  target.dispatchEvent(new env.window.KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true }));
  assert.equal(root.querySelector('ol').children.length, 1);
  assert.equal(api.markdown(), source.replace('    8) Target', '+ Target'));
  assert.equal(api.undo(), true);
  assert.equal(api.markdown(), source);
});

test('horizontal rule in bullet list uses ___ so CommonMark never splits the list', async t => {
  const source = '- Alpha\n- * * *\n- Beta\n';
  const html = '<div data-md-block="1"><ul><li>Alpha</li><li><hr></li><li>Beta</li></ul></div>';
  const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source, bulletMarkers: ['-'] }]);
  selectContents({ ...env, root }, root.querySelector('li'));
  assert.equal(api.command('bold'), true);
  const md = api.markdown();
  assert.ok(md.includes('- ___'), `Expected - ___ inside bullet list, got:\n${md}`);
  assert.ok(!md.includes('- ---'), `Must never emit - --- which splits list:\n${md}`);
});

test('tight list items with blockquote+paragraph, ordered list != 1, table, or HR serialize unambiguously', t => {
  const { document } = createDOMEnv(t, '');
  const listWithQuoteAndPara = schema.nodes.bullet_list.create({ tight: true }, [
    schema.nodes.list_item.create(null, [
      schema.nodes.blockquote.create(null, [schema.nodes.paragraph.create(null, [schema.text('Quote')])]),
      schema.nodes.paragraph.create(null, [schema.text('After')])
    ])
  ]);
  const quoteMd = serializeBlockNode(listWithQuoteAndPara);
  assert.ok(quoteMd.includes('> Quote\n\n  After'), `Expected blank line after blockquote to avoid lazy continuation:\n${quoteMd}`);

  const listWithOrderedStart2 = schema.nodes.bullet_list.create({ tight: true }, [
    schema.nodes.list_item.create(null, [
      schema.nodes.paragraph.create(null, [schema.text('Lead')]),
      schema.nodes.ordered_list.create({ order: 2, tight: true }, [
        schema.nodes.list_item.create(null, [schema.nodes.paragraph.create(null, [schema.text('Second')])])
      ])
    ])
  ]);
  const ordMd = serializeBlockNode(listWithOrderedStart2);
  assert.ok(ordMd.includes('Lead\n\n  2. Second'), `Expected blank line before ordered list starting at 2:\n${ordMd}`);

  const listWithParaAndHR = schema.nodes.bullet_list.create({ tight: true }, [
    schema.nodes.list_item.create(null, [
      schema.nodes.paragraph.create(null, [schema.text('Above')]),
      schema.nodes.horizontal_rule.create()
    ])
  ]);
  const hrMd = serializeBlockNode(listWithParaAndHR);
  assert.ok(hrMd.includes('___') && !hrMd.includes('---'), `Expected ___ instead of Setext ---: ${hrMd}`);

  const paraTableLike = schema.nodes.paragraph.create(null, [
    schema.text('| A | B |'),
    schema.nodes.hard_break.create(),
    schema.text('| --- | --- |')
  ]);
  const paraMd = serializeBlockNode(paraTableLike);
  assert.ok(paraMd.includes('\\| --- | --- |'), `Expected escaped leading pipe on delimiter row:\n${paraMd}`);

  const emptyCode = schema.nodes.code_block.create({ language: 'txt' });
  assert.equal(serializeBlockNode(emptyCode), '```txt\n```');
  const singleBlankCode = schema.nodes.code_block.create({ language: 'txt' }, schema.text('\n'));
  assert.equal(serializeBlockNode(singleBlankCode), '```txt\n\n```');

  const sublistThenPara = schema.nodes.bullet_list.create({ tight: true }, [
    schema.nodes.list_item.create({ task: null }, [
      schema.nodes.paragraph.create(null, schema.text('Item')),
      schema.nodes.bullet_list.create({ tight: true }, [
        schema.nodes.list_item.create({ task: null }, [schema.nodes.paragraph.create(null, schema.text('Sub'))])
      ]),
      schema.nodes.paragraph.create(null, schema.text('After sub'))
    ])
  ]);
  assert.ok(serializeBlockNode(sublistThenPara).includes('  - Sub\n\n  After sub'), serializeBlockNode(sublistThenPara));
  assert.ok(document);
});

test('plainParagraph with collapsed cursor clears typing marks without wiping earlier formatting in paragraph', async t => {
  const source = 'Vor **fett** und ==hervor==\n';
  const html = '<div data-md-block="1"><p>Vor <strong>fett</strong> und <mark>hervor</mark></p></div>';
  const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);
  const mark = root.querySelector('mark');
  const r = env.document.createRange();
  r.setStart(mark.firstChild, mark.firstChild.data.length);
  r.collapse(true);
  const sel = env.window.getSelection();
  sel.removeAllRanges();
  sel.addRange(r);
  assert.equal(api.command('plainParagraph'), true);
  assert.equal(api.command('insertText', ' normal'), true);
  const md = api.markdown();
  assert.ok(md.includes('**fett**'), `Bold must survive collapsed plainParagraph: ${md}`);
  assert.ok(md.includes('==hervor=='), `Highlight must survive collapsed plainParagraph: ${md}`);
  assert.ok(md.includes('==hervor== normal'), `Typed text after plainParagraph must be unformatted: ${md}`);
});

test('link command with empty selection inserts visible linked URL text', async t => {
  const source = 'Vorher\n';
  const html = '<div data-md-block="1"><p>Vorher</p></div>';
  const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);
  const p = root.querySelector('p');
  const r = env.document.createRange();
  r.setStart(p.firstChild, p.firstChild.data.length);
  r.collapse(true);
  const sel = env.window.getSelection();
  sel.removeAllRanges();
  sel.addRange(r);
  assert.equal(api.command('link', 'https://example.invalid/test'), true);
  assert.equal(root.querySelector('a')?.textContent, 'https://example.invalid/test');
  assert.ok(api.markdown().includes('[https\\://example.invalid/test](https://example.invalid/test)'), api.markdown());
});

test('Backspace deletes a selection encompassing an entire table while still protecting cross-cell edits', async t => {
  const source = 'Vor\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\nNach\n';
  const html = '<div data-md-block="1"><p>Vor</p></div><div data-md-block="2"><table data-md-table="gfm"><thead><tr><th>A</th><th>B</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr></tbody></table></div><div data-md-block="3"><p>Nach</p></div>';
  const { api, root, ...env } = await mountBridge(t, html, source, [
    { id: 1, source: 'Vor\n\n' },
    { id: 2, source: '| A | B |\n| --- | --- |\n| 1 | 2 |\n\n' },
    { id: 3, source: 'Nach\n' }
  ]);
  const ps = root.querySelectorAll('p');
  const r = env.document.createRange();
  r.setStart(ps[0].firstChild, 0);
  r.setEnd(ps[1].firstChild, ps[1].firstChild.data.length);
  const sel = env.window.getSelection();
  sel.removeAllRanges();
  sel.addRange(r);
  root.dispatchEvent(new env.window.KeyboardEvent('keydown', { key: 'Backspace', bubbles: true }));
  assert.equal(root.querySelector('table'), null, 'Whole-table selection must be deletable with Backspace');
  assert.equal(api.markdown(), '');
});

test('checkbox click does not preventDefault when unblocked and keeps DOM checked in sync', async t => {
  const source = '- [ ] Eins\n- [x] Zwei\n';
  const html = '<div data-md-block="1"><ul><li><input type="checkbox" disabled> Eins</li><li><input type="checkbox" checked disabled> Zwei</li></ul></div>';
  const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source, bulletMarkers: ['-'] }]);
  const cb = root.querySelector('input[type="checkbox"]');
  const clickEv = new env.window.MouseEvent('click', { bubbles: true, cancelable: true });
  cb.dispatchEvent(clickEv);
  assert.equal(clickEv.defaultPrevented, false, 'Unblocked checkbox click must not preventDefault (WebKit would revert checked)');
  assert.equal(cb.checked, true);
  assert.ok(api.markdown().startsWith('- [x] Eins'), api.markdown());
});

test('review regressions: untouched heading task survives unrelated edit, Mod shortcuts respect protected blocks, and link rejects code blocks', async t => {
  // 1. Setext-Überschrift mit Aufgabenkästchen bleibt bei fremder Änderung erhalten.
  {
    const source = '- [x] Erledigt\n  ====\n\nAbsatz\n';
    const html = '<div data-md-block="1"><ul><li><input type="checkbox" checked disabled><h1>Erledigt</h1></li></ul></div><div data-md-block="2"><p>Absatz</p></div>';
    const { api, root, ...env } = await mountBridge(t, html, source, [
      { id: 1, source: '- [x] Erledigt\n  ====\n\n', bulletMarkers: ['-'] },
      { id: 2, source: 'Absatz\n' }
    ]);
    const p = root.querySelector('p');
    const r = env.document.createRange();
    r.setStart(p.firstChild, p.firstChild.data.length);
    r.collapse(true);
    env.window.getSelection().removeAllRanges();
    env.window.getSelection().addRange(r);
    assert.equal(api.command('insertText', ' neu'), true);
    assert.ok(api.markdown().startsWith('- [x] Erledigt\n  ===='), api.markdown());
    assert.equal(root.querySelector('input[type="checkbox"]')?.checked, true);
  }

  // 2. Mod-Alt-Enter, Mod-b und Mod-i greifen geschützte Blöcke nicht an.
  {
    const source = 'Vor\n\n<div>roh</div>\n\nNach\n';
    const html = '<div data-md-block="1"><p>Vor</p></div><div data-md-block="2"><section data-md-opaque="o1"><div>roh</div></section></div><div data-md-block="3"><p>Nach</p></div>';
    const { api, root, messages, ...env } = await mountBridge(t, html, source, [
      { id: 1, source: 'Vor\n\n' },
      { id: 2, source: '<div>roh</div>\n\n' },
      { id: 3, source: 'Nach\n' }
    ], { opaqueSources: { o1: '<div>roh</div>' } });
    const ps = root.querySelectorAll('p');
    const r = env.document.createRange();
    r.setStart(ps[0].firstChild, 0);
    r.setEnd(ps[1].firstChild, ps[1].firstChild.data.length);
    env.window.getSelection().removeAllRanges();
    env.window.getSelection().addRange(r);
    const modKey = typeof navigator !== 'undefined' && /Mac/.test(navigator.platform) ? 'metaKey' : 'ctrlKey';
    root.dispatchEvent(new env.window.KeyboardEvent('keydown', { key: 'Enter', [modKey]: true, altKey: true, bubbles: true }));
    root.dispatchEvent(new env.window.KeyboardEvent('keydown', { key: 'i', [modKey]: true, bubbles: true }));
    assert.ok(api.markdown().includes('<div>roh</div>'), api.markdown());
    assert.ok(messages.filter(m => m.kind === 'protectedFormat').length >= 2, `Expected >=2 protectedFormat messages, got ${JSON.stringify(messages)}`);
  }

  // 3. Link-Befehl im Codeblock lehnt sauber ab und fügt keinen Klartext ein.
  {
    const source = '```txt\ncode\n```\n';
    const html = '<div data-md-block="1"><pre><code class="language-txt">code\n</code></pre></div>';
    const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);
    const code = root.querySelector('code');
    const r = env.document.createRange();
    r.setStart(code.firstChild, 2);
    r.collapse(true);
    env.window.getSelection().removeAllRanges();
    env.window.getSelection().addRange(r);
    assert.equal(api.command('link', 'https://example.invalid/code'), false);
    assert.equal(api.markdown(), source);
  }
});

test('external HTML tables paste as GFM Markdown tables (or opaque_block when merged) with zero save mismatch', async t => {
  // 1. Standard HTML table (e.g. from ChatGPT/browser) -> clean editable GFM Markdown table
  {
    const source = 'Vorher\n';
    const html = '<div data-md-block="1"><p>Vorher</p></div>';
    const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);
    const p = root.querySelector('p');
    const r = env.document.createRange();
    r.setStart(p.firstChild, p.firstChild.data.length);
    r.collapse(true);
    env.window.getSelection().removeAllRanges();
    env.window.getSelection().addRange(r);
    const pastedHTML = '<p>Werte:</p><table><thead><tr><th>Analyt</th><th align="right">Result A</th></tr></thead><tbody><tr><td>Kreatinin</td><td align="right"><code>72.3</code></td></tr></tbody></table>';
    const pasteEv = new env.window.Event('paste', { bubbles: true, cancelable: true });
    pasteEv.clipboardData = {
      getData(type) {
        if (type === 'text/html') return pastedHTML;
        if (type === 'text/plain') return 'Werte:\nAnalyt\tResult A\nKreatinin\t72.3';
        return '';
      },
      files: []
    };
    root.dispatchEvent(pasteEv);
    const md = api.markdown();
    assert.ok(md.includes('| Analyt | Result A |'), md);
    assert.ok(md.includes('| --- | ---: |'), md);
    assert.ok(md.includes('| Kreatinin | `72.3` |'), md);
    assert.ok(!md.includes('<table>'), `Standard pasted table must not serialize as raw HTML: ${md}`);
    assert.equal(root.querySelector('table')?.getAttribute('data-md-table'), 'gfm');
  }

  // 2. Merged HTML table (colspan/rowspan) -> opaque_block immediately so live == saved
  {
    const source = 'Vorher\n';
    const html = '<div data-md-block="1"><p>Vorher</p></div>';
    const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);
    const p = root.querySelector('p');
    const r = env.document.createRange();
    r.setStart(p.firstChild, p.firstChild.data.length);
    r.collapse(true);
    env.window.getSelection().removeAllRanges();
    env.window.getSelection().addRange(r);
    const mergedHTML = '<table><tr><th colspan="2">Gruppe</th></tr><tr><td>A</td><td>B</td></tr></table>';
    const pasteEv = new env.window.Event('paste', { bubbles: true, cancelable: true });
    pasteEv.clipboardData = {
      getData(type) {
        if (type === 'text/html') return mergedHTML;
        return '';
      },
      files: []
    };
    root.dispatchEvent(pasteEv);
    const md = api.markdown();
    assert.ok(md.includes('colspan="2"'), md);
    assert.ok(root.querySelector('section[data-md-opaque] table'), 'Merged HTML table must mount as opaque_block');
  }

  // 3. Review regressions: <base href> stripped, <caption> preserved, rowspan="0" treated as merged
  {
    const source = 'Vorher\n';
    const html = '<div data-md-block="1"><p>Vorher</p></div>';
    const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);
    const p = root.querySelector('p');
    const r = env.document.createRange();
    r.setStart(p.firstChild, p.firstChild.data.length);
    r.collapse(true);
    env.window.getSelection().removeAllRanges();
    env.window.getSelection().addRange(r);
    const evilMerged = '<table><caption>Wichtiger Titel</caption><tr><th rowspan="0">A<base href="https://evil.invalid/"></th><td>1</td></tr><tr><td>2</td></tr></table>';
    const pasteEv = new env.window.Event('paste', { bubbles: true, cancelable: true });
    pasteEv.clipboardData = {
      getData(type) { return type === 'text/html' ? evilMerged : ''; },
      files: []
    };
    root.dispatchEvent(pasteEv);
    const md = api.markdown();
    assert.ok(!md.includes('<base'), `Disallowed <base> tag must be stripped: ${md}`);
    assert.equal(root.querySelector('base'), null);
    assert.ok(md.includes('<caption>Wichtiger Titel</caption>'), `Caption must be preserved: ${md}`);
    assert.ok(md.includes('rowspan="0"'), `rowspan="0" must stay merged in opaque_block: ${md}`);
  }
});

test('mouseleave with held mouse button does not abort drag selection and top-edge drag selects to doc start', async t => {
  const source = '# Titel\n\nAbsatz eins\n\nAbsatz zwei\n';
  const html = '<div data-md-block="1"><h1>Titel</h1></div><div data-md-block="2"><p>Absatz eins</p></div><div data-md-block="3"><p>Absatz zwei</p></div>';
  const { root, ...env } = await mountBridge(t, html, source, [
    { id: 1, source: '# Titel\n\n' },
    { id: 2, source: 'Absatz eins\n\n' },
    { id: 3, source: 'Absatz zwei\n' }
  ]);
  Object.defineProperty(env.window, 'innerHeight', { value: 400, configurable: true });
  Object.defineProperty(env.window, 'scrollY', { value: 0, configurable: true });
  env.window.scrollTo = () => {};

  const lastP = root.querySelectorAll('p')[1];
  env.document.elementFromPoint = () => lastP;
  env.window.getSelection().modify = () => {};
  const r = env.document.createRange();
  r.setStart(lastP.firstChild, lastP.firstChild.data.length);
  r.collapse(true);
  env.window.getSelection().removeAllRanges();
  env.window.getSelection().addRange(r);
  env.document.dispatchEvent(new env.window.Event('selectionchange'));

  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 200, clientY: 320, bubbles: true }));
  // Leaving document with mouse button still held must NOT end drag selection
  env.document.documentElement.dispatchEvent(new env.window.MouseEvent('mouseleave', { buttons: 1, clientX: 200, clientY: -20 }));
  env.window.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: 200, clientY: -20, bubbles: true }));
  env.window.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: 200, clientY: -20, bubbles: true }));

  const selText = env.window.getSelection().toString();
  assert.ok(selText.includes('Titel'), `Dragging past top edge must reach doc start, got: ${JSON.stringify(selText)}`);
  assert.ok(selText.includes('Absatz eins'), `Dragging from last block up must keep lower selection, got: ${JSON.stringify(selText)}`);
});

test('drag inside bottom/top 44px does not jump to line boundary, and outside-viewport drag extends, shrinks and reverses', async t => {
  const source = 'Erste Zeile oben\n\nMittlerer Absatz\n\n– ich habe **hier&nbsp;**\n';
  const html =
    '<div data-md-block="1"><p>Erste Zeile oben</p></div>' +
    '<div data-md-block="2"><p>Mittlerer Absatz</p></div>' +
    '<div data-md-block="3"><p>– ich habe <strong>hier\u00a0</strong></p></div>';
  const { root, ...env } = await mountBridge(t, html, source, [
    { id: 1, source: 'Erste Zeile oben\n\n' },
    { id: 2, source: 'Mittlerer Absatz\n\n' },
    { id: 3, source: '– ich habe **hier&nbsp;**\n' }
  ]);
  Object.defineProperty(env.window, 'innerWidth', { value: 700, configurable: true });
  Object.defineProperty(env.window, 'innerHeight', { value: 400, configurable: true });
  Object.defineProperty(env.document.documentElement, 'clientWidth', { value: 700, configurable: true });
  Object.defineProperty(env.document.documentElement, 'clientHeight', { value: 400, configurable: true });
  Object.defineProperty(env.document.documentElement, 'scrollHeight', { value: 400, configurable: true });
  Object.defineProperty(env.window, 'scrollY', { value: 0, configurable: true });
  let scrollCalls = 0;
  env.window.scrollTo = () => { scrollCalls++; };

  const paragraphs = root.querySelectorAll('p');
  env.window.getSelection().modify = () => {};
  const rect = (left, top, width, height) => ({
    left, top, width, height, right: left + width, bottom: top + height, x: left, y: top
  });
  root.getBoundingClientRect = () => rect(20, 20, 660, 360);
  paragraphs[0].getBoundingClientRect = () => rect(20, 20, 650, 20);
  paragraphs[1].getBoundingClientRect = () => rect(20, 180, 650, 20);
  let bottomMeasurements = 0;
  paragraphs[2].getBoundingClientRect = () => {
    bottomMeasurements++;
    return rect(20, 360, 650, 20);
  };

  // Stub caret/element hit-testing so ProseMirror posAtCoords resolves deterministic points inside root.
  const hitFor = (x, y) => {
    const pIdx = y < 100 ? 0 : y < 280 ? 1 : 2;
    const p = paragraphs[pIdx];
    if (pIdx === 2) {
      // "– ich habe " (len 11) + <strong>"hier\u00a0"</strong>
      if (x <= 40) return { node: p.firstChild, offset: 2 }; // before "ich"
      if (x <= 80) return { node: p.firstChild, offset: 5 }; // after "ich"
      return { node: p.lastChild.firstChild, offset: p.lastChild.firstChild.data.length };
    }
    const textNode = p.firstChild;
    if (x <= 40) return { node: textNode, offset: 0 };
    if (x <= 120) return { node: textNode, offset: Math.min(5, textNode.data.length) };
    return { node: textNode, offset: textNode.data.length };
  };
  env.document.elementFromPoint = (x, y) => {
    if (x < 20 || x > 680 || y < 20 || y > 380) return env.document.body;
    return y < 100 ? paragraphs[0] : y < 280 ? paragraphs[1] : paragraphs[2];
  };
  env.document.caretRangeFromPoint = (x, y) => {
    if (x < 20 || x > 680 || y < 20 || y > 380) return null;
    const h = hitFor(x, y);
    const range = env.document.createRange();
    range.setStart(h.node, h.offset);
    range.collapse(true);
    return range;
  };
  const rafQueue = [];
  const origGlobalRAF = globalThis.requestAnimationFrame;
  const origGlobalCAF = globalThis.cancelAnimationFrame;
  const stubRAF = cb => { rafQueue.push(cb); return rafQueue.length; };
  const stubCAF = () => {};
  env.window.requestAnimationFrame = stubRAF;
  env.window.cancelAnimationFrame = stubCAF;
  globalThis.requestAnimationFrame = stubRAF;
  globalThis.cancelAnimationFrame = stubCAF;
  t.after(() => {
    globalThis.requestAnimationFrame = origGlobalRAF;
    globalThis.cancelAnimationFrame = origGlobalCAF;
  });

  // 1. Fehler 1: Dragging horizontally inside bottom 44px (y=370) must NOT auto-scroll or jump to end of line.
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 35, clientY: 370, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: 70, clientY: 370, bubbles: true }));
  while (rafQueue.length) rafQueue.shift()(16);
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: 70, clientY: 370, bubbles: true }));
  assert.equal(scrollCalls, 0, 'Horizontal drag on bottom line must not trigger auto-scroll');
  const partialBottom = env.window.getSelection().toString();
  assert.equal(partialBottom, 'ich', `Bottom-line partial drag must not snap to whole line, got: ${JSON.stringify(partialBottom)}`);

  // 2. Fehler 2: Drag from middle paragraph out LEFT (x=-80), move UP (extend), move DOWN (shrink),
  // move further DOWN past anchor (reverse), move RIGHT outside (x=900 -> line end).
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 100, clientY: 190, bubbles: true }));
  bottomMeasurements = 0;
  // Move left outside window & up to first paragraph -> extends upward to start of line 1
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: -80, clientY: 30, bubbles: true }));
  assert.equal(bottomMeasurements, 0, 'Ein direkter Zeilentreffer vermisst keine entfernten Absätze');
  const extendedUp = env.window.getSelection().toString();
  assert.ok(extendedUp.includes('Erste Zeile oben'), `Outside-left drag UP must extend to top line, got: ${JSON.stringify(extendedUp)}`);

  // Still outside left, move back down to middle paragraph -> shrinks selection!
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: -80, clientY: 190, bubbles: true }));
  const shrunk = env.window.getSelection().toString();
  assert.ok(!shrunk.includes('Erste'), `Outside-left drag DOWN must shrink selection, got: ${JSON.stringify(shrunk)}`);
  assert.ok(shrunk.includes('Mittl'), `Shrunk selection must still cover start of middle line, got: ${JSON.stringify(shrunk)}`);

  // Still outside left, move further down to bottom paragraph -> reverses across anchor!
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: -80, clientY: 370, bubbles: true }));
  const reversedDown = env.window.getSelection().toString();
  assert.ok(reversedDown.includes('erer Absatz'), `Outside-left drag below anchor must reverse downward, got: ${JSON.stringify(reversedDown)}`);
  assert.ok(!reversedDown.includes('hier'), `Outside-left drag to start of bottom line must not jump to end of bottom line, got: ${JSON.stringify(reversedDown)}`);

  // Move outside right on bottom paragraph -> extends to end of bottom line ("hier")
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: 900, clientY: 370, bubbles: true }));
  const outsideRight = env.window.getSelection().toString();
  assert.ok(outsideRight.includes('hier'), `Outside-right drag must reach end of bottom line, got: ${JSON.stringify(outsideRight)}`);

  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: 900, clientY: 370, bubbles: true }));

  // 3. Shift+Click preserves existing anchor when dragging outside left
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 100, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: 100, clientY: 190, bubbles: true }));
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, shiftKey: true, clientX: 35, clientY: 30, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, shiftKey: true, clientX: -80, clientY: 370, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, shiftKey: true, clientX: -80, clientY: 370, bubbles: true }));
  const shiftSel = env.window.getSelection().toString();
  assert.ok(shiftSel.includes('erer Absatz'), `Shift+drag outside must keep original anchor from middle paragraph, got: ${JSON.stringify(shiftSel)}`);

  // 4. dragstart cancels active mouse selection cleanly so subsequent mousemove outside does not alter selection
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 100, clientY: 190, bubbles: true }));
  const selAtStart = env.window.getSelection().toString();
  root.dispatchEvent(new env.window.Event('dragstart', { bubbles: true, cancelable: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: -80, clientY: 30, bubbles: true }));
  assert.equal(env.window.getSelection().toString(), selAtStart, 'dragstart must cancel bridge drag selection');

  // 5. Clicking inside an existing selection and jumping directly outside editor must NOT overwrite selection before dragstart
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 35, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: 100, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: 100, clientY: 190, bubbles: true }));
  assert.equal(env.window.getSelection().toString(), 'Mittl');
  // Stub getClientRects on active range so ProseMirror's isInSelection recognizes click inside existing selection
  const activeRange = env.window.getSelection().getRangeAt(0);
  activeRange.getClientRects = () => [rect(20, 180, 100, 20)];
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 60, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: -80, clientY: 30, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 0, clientX: -80, clientY: 30, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 0, clientX: -90, clientY: 31, bubbles: true }));
  assert.equal(env.window.getSelection().toString(), 'Mittl', 'Dragging existing selection out of editor must preserve selection for dragstart');
  root.dispatchEvent(new env.window.Event('dragstart', { bubbles: true, cancelable: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: -80, clientY: 30, bubbles: true }));

  // 6. Synthetic drag (buttons: 0 moves, including after mousedown buttons: 1) preserves gesture and double-click word anchor
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 100, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: 100, clientY: 190, bubbles: true }));
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 100, clientY: 190, bubbles: true }));
  assert.equal(env.window.getSelection().toString(), 'Mittlerer');
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 0, clientX: -80, clientY: 30, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 0, clientX: -80, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: -80, clientY: 190, bubbles: true }));
  assert.equal(env.window.getSelection().toString(), 'Mittlerer', 'Synthetic buttons:0 drag must preserve double-click word anchor');

  // Nach einer echten Innenbewegung gibt ProseMirror die native Geste frei.
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 35, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: 100, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, clientX: 100, clientY: 190, bubbles: true }));
  env.window.getSelection().getRangeAt(0).getClientRects = () => [rect(20, 180, 100, 20)];
  Object.defineProperty(env.document.documentElement, 'scrollHeight', { value: 800, configurable: true });
  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 60, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: 72, clientY: 190, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: 72, clientY: 410, bubbles: true }));
  const firstFrame = rafQueue.splice(0);
  for (const callback of firstFrame) callback(16);
  assert.equal(scrollCalls, 1, 'Nach dem Wechsel zur Textauswahl scrollt der Zug außerhalb weiter');
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, clientX: 72, clientY: 410, bubbles: true }));

});

test('a clipped indented list item wins over a wider paragraph below', async t => {
  const blocks = [
    { id: 1, source: '- Liste\n\n' },
    { id: 2, source: 'Absatz danach\n' }
  ];
  const html = '<div data-md-block="1"><ul><li><p>Liste</p></li></ul></div>'
    + '<div data-md-block="2"><p>Absatz danach</p></div>';
  const { root, ...env } = await mountBridge(t, html, blocks.map(block => block.source).join(''), blocks);
  Object.defineProperty(env.window, 'innerWidth', { value: 320, configurable: true });
  Object.defineProperty(env.window, 'innerHeight', { value: 400, configurable: true });
  Object.defineProperty(env.window, 'scrollY', { value: 100, configurable: true });
  env.window.getSelection().modify = () => {};

  const [list, paragraph] = root.querySelectorAll('p');
  const rect = (left, top, right, bottom) => ({
    left, top, right, bottom, width: right - left, height: bottom - top
  });
  root.getBoundingClientRect = () => rect(20, -100, 300, 360);
  for (const node of root.querySelectorAll('ul, li, p')) {
    node.getBoundingClientRect = () => node === paragraph ? rect(20, 14, 300, 35) : rect(180, -17, 290, 3);
  }
  env.document.elementFromPoint = (x, y) => y <= 3 && x >= 180 ? list : y >= 14 ? paragraph : root;
  env.document.caretRangeFromPoint = (x, y) => {
    const target = env.document.elementFromPoint(x, y);
    if (target === root) return null;
    const range = env.document.createRange();
    range.setStart(target.firstChild, target === paragraph ? 6 : 0);
    range.collapse(true);
    return range;
  };

  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 100, clientY: 25, bubbles: true }));
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: -50, clientY: -10, bubbles: true }));
  assert.match(env.window.getSelection().toString(), /Liste/);
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, clientX: -50, clientY: -10, bubbles: true }));
});

test('drag projection through a paragraph gap measures only nearby blocks', async t => {
  const count = 128;
  const blocks = Array.from({ length: count }, (_, i) => ({ id: i + 1, source: `Absatz ${i}\n\n` }));
  const html = blocks.map(({ id }, i) => `<div data-md-block="${id}"><p>Absatz ${i}</p></div>`).join('');
  const { root, ...env } = await mountBridge(t, html, blocks.map(block => block.source).join(''), blocks);
  Object.defineProperty(env.window, 'innerWidth', { value: 700, configurable: true });
  Object.defineProperty(env.window, 'innerHeight', { value: 400, configurable: true });
  env.window.getSelection().modify = () => {};

  const rect = (left, top, width, height) => ({
    left, top, width, height, right: left + width, bottom: top + height, x: left, y: top
  });
  const paragraphs = root.querySelectorAll('p');
  let measured = 0;
  root.getBoundingClientRect = () => rect(20, 0, 660, count * 30);
  paragraphs.forEach((paragraph, i) => {
    paragraph.getBoundingClientRect = () => {
      measured++;
      return rect(20, i * 30, 650, 14);
    };
  });

  env.document.elementFromPoint = (_x, y) => y % 30 < 14 ? paragraphs[Math.floor(y / 30)] : root;
  env.document.caretRangeFromPoint = (x, y) => {
    const node = paragraphs[Math.floor(y / 30)]?.firstChild;
    if (!node) return null;
    const range = env.document.createRange();
    range.setStart(node, x > 50 ? 3 : 0);
    range.collapse(true);
    return range;
  };

  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 100, clientY: 123, bubbles: true }));
  measured = 0;
  // y=286 liegt zwischen Absatz 9 und 10, x liegt außerhalb des Fensters.
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: -80, clientY: 286, bubbles: true }));
  assert.match(env.window.getSelection().toString(), /Absatz 8/);
  assert.ok(measured < 32, `${measured} Geometrieabfragen für ${count} Absätze`);
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: -80, clientY: 286, bubbles: true }));
});

test('drag projection before a nested list visits only its closest edge', async t => {
  const count = 10;
  const blocks = Array.from({ length: count }, (_, i) => ({ id: i + 1, source: `Absatz ${i}\n\n` }));
  const paragraphsHTML = blocks.map(({ id }, i) => `<div data-md-block="${id}"><p>Absatz ${i}</p></div>`).join('');
  // Die Lücke grenzt an eine tief verschachtelte Liste. Bei zwei Kindern je
  // Ebene würde die Suche nach beiden Nachbarn sonst den ganzen Baum lesen.
  function list(depth) {
    if (!depth) return '';
    return '<ul>' + ('<li><p>Eintrag</p>' + list(depth - 1) + '</li>').repeat(2) + '</ul>';
  }
  blocks.push({ id: 11, source: '- Eintrag\n'.repeat(254) });
  const html = paragraphsHTML + '<div data-md-block="11">' + list(7) + '</div>';
  const { root, ...env } = await mountBridge(t, html, blocks.map(block => block.source).join(''), blocks);
  Object.defineProperty(env.window, 'innerWidth', { value: 700, configurable: true });
  Object.defineProperty(env.window, 'innerHeight', { value: 400, configurable: true });
  env.window.getSelection().modify = () => {};

  const rect = (left, top, width, height) => ({
    left, top, width, height, right: left + width, bottom: top + height, x: left, y: top
  });
  const paragraphs = root.querySelectorAll('p');
  let measured = 0;
  root.getBoundingClientRect = () => rect(20, 0, 660, paragraphs.length * 30);
  for (const element of root.querySelectorAll('ul,li')) {
    const start = Array.prototype.indexOf.call(paragraphs, element.querySelector('p'));
    const height = element.querySelectorAll('p').length * 30;
    element.getBoundingClientRect = () => {
      measured++;
      return rect(20, start * 30, 650, height);
    };
  }
  paragraphs.forEach((paragraph, i) => {
    paragraph.getBoundingClientRect = () => {
      measured++;
      return rect(20, i * 30, 650, 14);
    };
  });

  env.document.elementFromPoint = (_x, y) => y % 30 < 14 ? paragraphs[Math.floor(y / 30)] : root;
  env.document.caretRangeFromPoint = (x, y) => {
    const node = paragraphs[Math.floor(y / 30)]?.firstChild;
    if (!node) return null;
    const range = env.document.createRange();
    range.setStart(node, x > 50 ? 3 : 0);
    range.collapse(true);
    return range;
  };

  root.dispatchEvent(new env.window.MouseEvent('mousedown', { button: 0, buttons: 1, clientX: 100, clientY: 123, bubbles: true }));
  measured = 0;
  // y=286 liegt zwischen Absatz 9 und der Liste, x liegt außerhalb des Fensters.
  env.document.dispatchEvent(new env.window.MouseEvent('mousemove', { buttons: 1, clientX: -80, clientY: 286, bubbles: true }));
  assert.match(env.window.getSelection().toString(), /Absatz 8/);
  assert.ok(measured < 48, `${measured} Geometrieabfragen für ${paragraphs.length} Absätze`);
  env.document.dispatchEvent(new env.window.MouseEvent('mouseup', { button: 0, buttons: 0, clientX: -80, clientY: 286, bubbles: true }));
});

test('review regressions (2026-12-12): opaque tables preserve safe tags, collapse blank lines, strip data-md-src, and reject Linux data-URL images in opaque tables', async t => {
  const source = 'Vorher\n';
  const html = '<div data-md-block="1"><p>Vorher</p></div>';
  const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);

  // 1. Safe tags (abbr/time/h3/pre/font) preserved/unwrapped, blank lines collapsed, data-md-src stripped
  const p = root.querySelector('p');
  const r = env.document.createRange();
  r.setStart(p.firstChild, p.firstChild.data.length);
  r.collapse(true);
  env.window.getSelection().removeAllRanges();
  env.window.getSelection().addRange(r);
  const complexTable = [
    '<table>',
    '<caption>Übersicht</caption>',
    '',
    '<tr><th colspan="2"><h3>Abschnitt</h3></th></tr>',
    '',
    '<tr><td><abbr>API</abbr> <time>2026-05-01</time> <font color="red">Text</font></td>',
    '<td><pre>zeile1\n\nzeile2</pre><img src="https://example.com/a.png" alt="A"></td></tr>',
    '</table>'
  ].join('\n');
  const pasteEv = new env.window.Event('paste', { bubbles: true, cancelable: true });
  pasteEv.clipboardData = {
    getData(type) { return type === 'text/html' ? complexTable : ''; },
    files: []
  };
  root.dispatchEvent(pasteEv);
  const md = api.markdown();
  assert.ok(md.includes('<h3>Abschnitt</h3>'), `Heading in opaque table must survive: ${md}`);
  assert.ok(md.includes('<abbr>API</abbr>'), `<abbr> in opaque table must survive: ${md}`);
  assert.ok(md.includes('<time>2026-05-01</time>'), `<time> in opaque table must survive: ${md}`);
  assert.ok(md.includes('Text') && !md.includes('<font'), `Harmless wrapper <font> must unwrap keeping text: ${md}`);
  assert.ok(md.includes('<pre>zeile1&#10;&#10;zeile2</pre>'), `<pre> newlines must stay encoded without physical blank lines: ${md}`);
  assert.ok(!md.includes('data-md-src'), `Internal data-md-src must not leak into opaque table HTML: ${md}`);
  const tableStart = md.indexOf('<table>');
  const tableEnd = md.indexOf('</table>');
  assert.ok(tableStart >= 0 && tableEnd > tableStart);
  assert.ok(!/\n[ \t]*\n/.test(md.slice(tableStart, tableEnd)), `Opaque table must not contain physical blank lines: ${md.slice(tableStart, tableEnd)}`);

  // 2. Linux clipboard inspection accepts caption/colgroup/abbr/time and rejects data-URL image inside opaque table or caption
  const captionRes = api.inspectClipboardHTML('<table><caption>Titel</caption><colgroup><col span="2"></colgroup><tr><th><abbr>A</abbr></th><th><time>2026-05-01</time></th></tr></table>');
  assert.equal(captionRes.ok, true, `Linux clipboard must accept caption/colgroup/abbr/time: ${JSON.stringify(captionRes)}`);
  assert.ok(captionRes.html.includes('span="2"'), `Valid numeric span must be kept: ${captionRes.html}`);

  const tinyPng = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=';
  const opaqueImgRes = api.inspectClipboardHTML(`<table><tr><td colspan="2"><img src="data:image/png;base64,${tinyPng}" alt="x"></td></tr></table>`);
  assert.equal(opaqueImgRes.ok, false);
  assert.equal(opaqueImgRes.reason, 'images');

  const captionImgRes = api.inspectClipboardHTML(`<table><caption><img src="data:image/png;base64,${tinyPng}" alt="x"></caption><tr><th>A</th></tr><tr><td>1</td></tr></table>`);
  assert.equal(captionImgRes.ok, false);
  assert.equal(captionImgRes.reason, 'images');
});

test('review regressions (2026-12-12): tight list after table/opaque_block, taskList eligibility, hardBreak table guard, link/Mod-b/i in code block', async t => {
  // 1. Tight list with table + paragraph and opaque_block + paragraph must serialize loose (\n\n)
  {
    const doc = schema.nodes.doc.create(null, [
      schema.nodes.bullet_list.create({ tight: true }, [
        schema.nodes.list_item.create({ task: null }, [
          schema.nodes.table.create({ gfm: true }, [
            schema.nodes.table_row.create(null, [schema.nodes.table_header.create(null, schema.text('A'))]),
            schema.nodes.table_row.create(null, [schema.nodes.table_cell.create(null, schema.text('1'))])
          ]),
          schema.nodes.paragraph.create(null, schema.text('Nach Tabelle'))
        ])
      ])
    ]);
    const out = serializeDocument(doc, { contexts: new Map(), originals: new Map(), opaqueSources: {} });
    assert.ok(out.includes('\n\n  Nach Tabelle'), `Paragraph after table in tight list needs blank line: ${JSON.stringify(out)}`);
  }
  {
    const doc = schema.nodes.doc.create(null, [
      schema.nodes.bullet_list.create({ tight: true }, [
        schema.nodes.list_item.create({ task: null }, [
          schema.nodes.opaque_block.create({ opaqueKey: 't1', rawHTML: '<table><tr><td>1</td></tr></table>' }),
          schema.nodes.heading.create({ level: 2 }, schema.text('Nach HTML'))
        ])
      ])
    ]);
    const out = serializeDocument(doc, { contexts: new Map(), originals: new Map(), opaqueSources: { t1: '<table><tr><td>1</td></tr></table>' } });
    assert.ok(out.includes('\n\n  ## Nach HTML'), `Heading after opaque_block in tight list needs blank line: ${JSON.stringify(out)}`);
  }

  // 2. taskList on heading must not create ghost checkbox; # / > input rule clears task on direct first child
  {
    const source = '## Kopf\n';
    const html = '<div data-md-block="1"><h2>Kopf</h2></div>';
    const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);
    const h2 = root.querySelector('h2');
    const r = env.document.createRange();
    r.setStart(h2.firstChild, 1);
    r.collapse(true);
    env.window.getSelection().removeAllRanges();
    env.window.getSelection().addRange(r);
    env.document.dispatchEvent(new env.window.Event('selectionchange'));
    api.command('taskList');
    assert.equal(root.querySelector('input[type="checkbox"]'), null, 'Heading wrapped via taskList must not render a ghost checkbox');
  }

  for (const [prefix, block] of [['#', 'heading'], ['>', 'blockquote']]) {
    const { root } = createDOMEnv(t);
    const item = schema.nodes.list_item.create({ task: true }, schema.nodes.paragraph.create(null, schema.text(prefix)));
    const view = makeView(root, schema.nodes.doc.create(null, schema.nodes.bullet_list.create(null, item)));
    view.dispatch(view.state.tr.setSelection(TextSelection.atEnd(view.state.doc)));
    const pos = view.state.selection.from;
    assert.ok(view.someProp('handleTextInput', handler => handler(view, pos, pos, ' ')));
    const changed = view.state.doc.firstChild.firstChild;
    assert.equal(changed.firstChild.type.name, block);
    assert.equal(changed.attrs.task, null);
    assert.equal(root.querySelector('input[type="checkbox"]'), null);
    view.destroy();
  }

  // 3. Befehl und Tastenkürzel müssen dieselben Tabellengrenzen respektieren.
  const modKey = typeof navigator !== 'undefined' && /Mac/.test(navigator.platform) ? 'metaKey' : 'ctrlKey';
  function checkBreakKey(root, window, api, before) {
    const event = new window.KeyboardEvent('keydown', {
      key: 'Enter', [modKey]: true, altKey: true, bubbles: true, cancelable: true
    });
    root.dispatchEvent(event);
    assert.ok(event.defaultPrevented);
    assert.equal(api.markdown(), before);
  }
  {
    const source = '<table><tr><td colspan="2">Verbunden</td></tr></table>\n';
    const html = '<div data-md-block="1"><table><tr><td colspan="2">Verbunden</td></tr></table></div>';
    const { api, root, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);
    const td = root.querySelector('td');
    const r = env.document.createRange();
    r.setStart(td.firstChild, 3);
    r.collapse(true);
    env.window.getSelection().removeAllRanges();
    env.window.getSelection().addRange(r);
    env.document.dispatchEvent(new env.window.Event('selectionchange'));
    const before = api.markdown();
    const ok = api.command('hardBreak');
    assert.equal(ok, false, 'hardBreak inside protected HTML table must be rejected');
    assert.equal(api.markdown(), before, 'Protected HTML table must remain unmodified');
    checkBreakKey(root, env.window, api, before);
  }
  {
    const source = '| A | B |\n| --- | --- |\n| links | rechts |\n';
    const html = '<div data-md-block="1"><table data-md-table="gfm"><thead><tr><th>A</th><th>B</th></tr></thead><tbody><tr><td>links</td><td>rechts</td></tr></tbody></table></div>';
    const { api, root, document, window } = await mountBridge(t, html, source, [{ id: 1, source }]);
    const [left, right] = root.querySelectorAll('td');
    const range = document.createRange();
    range.setStart(left.firstChild, 1);
    range.setEnd(right.firstChild, 2);
    window.getSelection().removeAllRanges();
    window.getSelection().addRange(range);
    document.dispatchEvent(new window.Event('selectionchange'));
    const before = api.markdown();
    assert.equal(api.command('hardBreak'), false);
    assert.equal(api.markdown(), before);
    checkBreakKey(root, window, api, before);
  }

  // 4. link in code block must not emit command-noop anomaly; Mod-b/Mod-i in code block must be consumed
  {
    const source = '```js\nconst x = 1;\n```\n';
    const html = '<div data-md-block="1"><pre><code class="language-js">const x = 1;\n</code></pre></div>';
    const { api, root, messages, ...env } = await mountBridge(t, html, source, [{ id: 1, source }]);
    const code = root.querySelector('code');
    const r = env.document.createRange();
    r.setStart(code.firstChild, 2);
    r.collapse(true);
    env.window.getSelection().removeAllRanges();
    env.window.getSelection().addRange(r);
    env.document.dispatchEvent(new env.window.Event('selectionchange'));
    const beforeAnomalies = api.diagnosticReport(false).anomalies.length;
    assert.equal(api.command('link', 'https://example.com'), false);
    const afterAnomalies = api.diagnosticReport(false).anomalies;
    assert.equal(afterAnomalies.length, beforeAnomalies, `link in code block must not log command-noop anomaly: ${JSON.stringify(afterAnomalies)}`);
    const before = api.markdown();
    for (const command of ['bold', 'italic', 'code', 'highlight', 'strike']) {
      const count = messages.filter(m => m.kind === 'protectedFormat').length;
      assert.equal(api.command(command), false, command);
      assert.equal(messages.filter(m => m.kind === 'protectedFormat').length, count + 1, command);
      assert.equal(api.diagnosticReport(false).anomalies.length, beforeAnomalies, command);
      assert.equal(api.markdown(), before);
    }
    for (const key of ['b', 'i']) {
      const event = new env.window.KeyboardEvent('keydown', { key, [modKey]: true, bubbles: true, cancelable: true });
      root.dispatchEvent(event);
      assert.ok(event.defaultPrevented);
      assert.equal(messages.at(-1).kind, 'protectedFormat');
    }
  }
});

test('contextmenu on linked images in opaque blocks opens linkMenu and suppresses native menu when fenced', async t => {
  // 1. Verlinktes Bild im opaken Block hat keine ProseMirror-Bildposition, löst aber linkMenu aus.
  {
    const source = '<a href="https://example.org/doc.md"><img src="a.png" alt="A"></a>\n';
    const html = '<div data-md-block="1"><div data-md-opaque="atom-1" contenteditable="false"><a href="https://example.org/doc.md"><img src="a.png" alt="A"></a></div></div>';
    const { started, root, messages, window } = await mountBridge(t, html, source, [{ id: 1, hidden: false, source }], { opaqueSources: { 'atom-1': source } });
    assert.ok(started);
    const img = root.querySelector('a img');
    const event = new window.MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 12, clientY: 24 });
    img.dispatchEvent(event);
    assert.ok(event.defaultPrevented);
    assert.deepEqual(messages.at(-1), { kind: 'linkMenu', session: 'fixture', href: 'https://example.org/doc.md', x: 12, y: 24 });
  }
  // 2. Verlinktes editierbares Bild unterdrückt auch bei aktivem Fence das native WebKit-Menü.
  {
    const source = '[![A](a.png)](https://example.org/img)\n';
    const html = '<div data-md-block="1"><p><a href="https://example.org/img"><img data-md-src="a.png" src="a.png" alt="A"></a></p></div>';
    const { started, api, root, messages, window } = await mountBridge(t, html, source, [{ id: 1, hidden: false, source }]);
    assert.ok(started);
    const img = root.querySelector('a img[data-md-src]');
    const normal = new window.MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 5, clientY: 6 });
    img.dispatchEvent(normal);
    assert.ok(normal.defaultPrevented);
    assert.equal(messages.at(-1)?.kind, 'imageMenu');
    const before = messages.length;
    api.setFailed();
    const fencedEvent = new window.MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 7, clientY: 8 });
    img.dispatchEvent(fencedEvent);
    assert.ok(fencedEvent.defaultPrevented);
    assert.equal(messages.length, before);
  }
});

test('Teilauswahlen aus einer Liste werden im laufenden Absatz mit Markierung und Umbruch eingefügt', async t => {
  const listSource = '- Eins\n- Anfang ==???==  \n  Fortsetzung\n';
  const paragraphSource = 'Ziel<br>\n**Danach**\n';
  const source = listSource + '\n' + paragraphSource;
  const { root, api, document, window, copies } = await mountBridge(t,
    '<div data-md-block="1"><ul><li><p>Eins</p></li><li><p>Anfang <mark>???</mark><br>Fortsetzung</p></li></ul></div>' +
    '<div data-md-block="2"><p>Ziel<br><strong>Danach</strong></p></div>',
    source, [{ id: 1, source: listSource + '\n' }, { id: 2, source: paragraphSource }]);

  function setRange(from, fromOffset, to, toOffset) {
    const range = document.createRange();
    range.setStart(from, fromOffset);
    range.setEnd(to, toOffset);
    window.getSelection().removeAllRanges();
    window.getSelection().addRange(range);
  }

  const item = root.querySelector('li:nth-child(2) p');
  const marker = item.querySelector('mark').firstChild;
  setRange(marker, marker.length, item.lastChild, 0);
  root.dispatchEvent(new window.Event('copy', { bubbles: true, cancelable: true }));
  const onlyBreak = copies.at(-1);
  assert.equal(onlyBreak.markdown, '- <br>');
  api.completeClipboard(onlyBreak.bookmark, false, true);
  setRange(marker, marker.length, item.lastChild, item.lastChild.length);
  root.dispatchEvent(new window.Event('copy', { bubbles: true, cancelable: true }));
  const leading = copies.at(-1);
  assert.equal(leading.markdown, '<br>Fortsetzung');
  api.completeClipboard(leading.bookmark, false, true);
  setRange(marker, 0, marker, marker.length);
  root.dispatchEvent(new window.Event('copy', { bubbles: true, cancelable: true }));
  const marked = copies.at(-1);
  assert.equal(marked.markdown, '==???==');
  api.completeClipboard(marked.bookmark, false, true);

  const end = item.lastChild;
  setRange(end, end.length, end, end.length);
  assert.equal(api.insertClipboardHTML(api.bookmarkClipboard(), marked.html).ok, true);
  assert.equal(root.querySelectorAll('li').length, 2);
  assert.equal(item.lastElementChild.localName, 'mark');
  assert.equal(item.lastElementChild.textContent, '???');
  assert.equal(item.textContent, 'Anfang ???Fortsetzung???');
  assert.equal(api.undo(), true);
  assert.equal(api.markdown(), source);

  const restored = root.querySelector('li:nth-child(2) p');
  setRange(restored.querySelector('mark').firstChild, 0, restored.lastChild, 0);
  root.dispatchEvent(new window.Event('copy', { bubbles: true, cancelable: true }));
  const withBreak = copies.at(-1);
  assert.equal(withBreak.markdown, '==???==<br>');
  api.completeClipboard(withBreak.bookmark, false, true);

  const target = root.lastElementChild.firstChild;
  setRange(target, target.length, target, target.length);
  assert.equal(api.insertClipboardHTML(api.bookmarkClipboard(), withBreak.html).ok, true);
  assert.equal(root.children.length, 2);
  assert.equal(root.querySelectorAll('li').length, 2);
  assert.equal(root.lastElementChild.querySelector('mark').textContent, '???');
  assert.equal(root.lastElementChild.querySelectorAll('br').length, 2);
  assert.equal(root.lastElementChild.querySelector('strong').textContent, 'Danach');
  assert.equal(api.undo(), true);
  assert.equal(api.markdown(), source);
});

test('Ein vollständig ausgewählter Listenabsatz behält Nummer oder Aufgabenstatus', async t => {
  const source = '7. Vorne\n8. Zweitens\n\n- [x] Fertig\n';
  const { root, api, document, window, copies } = await mountBridge(t,
    '<div data-md-block="1"><ol start="7"><li><p>Vorne</p></li><li><p>Zweitens</p></li></ol></div>' +
    '<div data-md-block="2"><ul><li data-task="checked"><p>Fertig</p></li></ul></div>',
    source, [{ id: 1, source: '7. Vorne\n8. Zweitens\n\n' }, { id: 2, source: '- [x] Fertig\n' }]);
  for (const [selector, expected] of [['ol li:nth-child(2) p', '8. Zweitens'], ['ul li p', '- [x] Fertig']]) {
    const range = document.createRange();
    range.selectNodeContents(root.querySelector(selector));
    window.getSelection().removeAllRanges();
    window.getSelection().addRange(range);
    root.dispatchEvent(new window.Event('copy', { bubbles: true, cancelable: true }));
    const copied = copies.at(-1);
    assert.equal(copied.markdown, expected);
    api.completeClipboard(copied.bookmark, false, true);
  }
});
