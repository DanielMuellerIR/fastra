const root = document.getElementById('fastra-visual');
if (!root) {{
    CSS.highlights.delete('fastra-find');
    CSS.highlights.delete('fastra-find-current');
    delete window.fastraFindIndex;
    return 0;
}}
const query = {text};
const insensitive = {insensitive};
const backwards = {backwards};
const repeat = {repeat};
const pattern = new RegExp(
    Array.from(query, ch => '\\^$.*+?()[]{{}}|'.includes(ch) ? '\\' + ch : ch).join(''),
    insensitive ? 'giu' : 'gu'
);
const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
const ranges = [];
let groups = new Map();
for (let node = walker.nextNode(); node; node = walker.nextNode()) {{
    if (!node.length || !node.parentElement?.getClientRects().length) continue;
    const block = node.parentElement.closest('p,li,td,th,pre,h1,h2,h3,h4,h5,h6,div') || root;
    // Eine Inline-Formatierung unterbricht einen Treffer innerhalb des Absatzes nicht.
    let group = groups.get(block);
    if (!group) groups.set(block, group = {{ starts: [], nodes: [], text: '' }});
    group.starts.push(group.text.length);
    group.nodes.push(node);
    group.text += node.data;
}}
for (const group of groups.values()) {{
    let from = 0, to = 0;
    for (const match of group.text.matchAll(pattern)) {{
        const start = match.index, end = start + match[0].length;
        while (from + 1 < group.starts.length && group.starts[from + 1] <= start) from++;
        to = Math.max(to, from);
        while (to + 1 < group.starts.length && group.starts[to + 1] < end) to++;
        const range = new Range();
        range.setStart(group.nodes[from], start - group.starts[from]);
        range.setEnd(group.nodes[to], end - group.starts[to]);
        ranges.push(range);
        if (ranges.length > 10000) break;
    }}
    if (ranges.length > 10000) break;
}}
CSS.highlights.set('fastra-find', new Highlight(...ranges));
if (!ranges.length) {{
    CSS.highlights.delete('fastra-find-current');
    delete window.fastraFindIndex;
    return 0;
}}
let style = document.getElementById('fastra-find-style');
if (!style) {{
    style = document.createElement('style');
    style.id = 'fastra-find-style';
    style.textContent = '::highlight(fastra-find){{background:#ffee9a;color:#111}}::highlight(fastra-find-current){{background:#ef9c36;color:#111}}';
    document.head.append(style);
}}
const previous = window.fastraFindIndex;
const index = repeat && previous !== undefined
    ? (previous + (backwards ? -1 : 1) + ranges.length) % ranges.length
    : (backwards ? ranges.length - 1 : 0);
window.fastraFindIndex = index;
CSS.highlights.set('fastra-find-current', new Highlight(ranges[index]));
const area = ranges[index].getBoundingClientRect();
if (area.top < 0 || area.bottom > innerHeight) window.scrollBy(0, area.top - innerHeight / 3);
return ranges.length;
