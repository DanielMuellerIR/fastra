<p align="center">
  <img src="screenshots/app-icon.png" width="128" alt="Fastra app icon">
</p>

# Fastra · Native text editor for macOS, Linux, and Windows 11

**🌐 Sprache / Language:** [English](README.md) · [Deutsch](README.de.md)

Fastra is an open-source text editor for macOS and Linux for editing
Markdown and source code and reviewing changes in Git projects.

Edit Markdown in its formatted view or in source with a preview. Open folders
as projects, compare file versions side by side, and use your installed Git
to see what changed. For replacements across multiple files, review the
complete preview before Fastra writes.

[Markdown](#markdown-that-stays-local) · [Projects and Git](#projects-and-git-in-the-editor) ·
[4D](#4d-projects) · [Saved code explanations](docs/LOCAL-CONTROL.en.md#saved-code-explanations-from-11290) ·
[Technical data and benchmarks (German)](docs/TECHNICAL-DATA.md)

![Fastra in light mode with the visible Home button](screenshots/editor-light.en.png)

## Download and installation

Ready-made builds are available as DMGs on the
[releases page](https://github.com/DanielMuellerIR/fastra/releases):
download the DMG, open it, and drag Fastra into your Applications folder.
The DMG is signed with a Developer ID and notarized by Apple, so Gatekeeper
opens it without warnings. Fastra must first be installed from a DMG; signed
in-app updates are available from version 1.19.1 onward under **Fastra → Check
for Updates…**. Requires macOS 14+ (Apple Silicon).

For Linux x86-64, get the DEB or a portable archive from the same releases page. The [Linux packaging guide (German)](docs/linux-port/F16-PACKAGING.md) lists the requirements.

## Features

- **Text snippets:** Manage local named templates with fillable placeholders, preview the complete result, and insert into source or formatted Markdown with one Undo step. Bounded JSON import and export preserve existing snippets.
- **Split source editor:** Edit two independent views of the same text with a shared document undo history.
- **Local snapshot control**: The bundled [`fastra-control` helper](docs/LOCAL-CONTROL.en.md)
  opens bounded read-only text in a separate session and reports confirmed
  content and selection through jobs. AppleScript uses the same controller. Handoffs with
  provenance adopt an owned session copy and show the archive chain and binding limits.
- **Diff report**: Export finished file and Git comparisons as a UTF-8 differences list.
- **Drag tabs to reorder them or move them between windows.** Drag a saved file to another app to share its last saved version.
- **Saved code explanations**: Replay prepared explanations alongside syntax-coloured
  source snapshots, with resizable panes, step navigation and soft wrap.
- **Code folding**: Collapse methods and control blocks, including 4D `.4dm` files.
- **Preview before apply**: Side-by-side before/after for multiple changes;
  apply uses the reviewed match basis.
- **Match approvals**: Select individual matches or files, review only those changes in full, then apply them in memory or to disk. Changed sources or search options invalidate old approvals.
- **`*` wildcard search** with capture semantics, no regex knowledge needed.
- **Full RegEx mode** with colored token highlighting and a curated pattern library.
- **Drag & drop capture groups** from the find field into the replace field.
- **Scopes**: Current file, all open tabs, folders, or a configured file set in
  the current project.
- **Immediate search context**: Results include the remainder of their line
  (shortened on very long lines); the first 2,000 matches in the visible
  document are highlighted — in folder and project scope only while the open
  tab still matches the searched file version — and the active target is
  centered on a clearly emphasized line.
- **Fast project filters**: `.json` is shorthand for `*.json`, directory globs
  prune complete trees early, and `DerivedData` is transparently always
  excluded.
- **Projects and Git**: A live file tree, Git changes, and file diffs in the
  editor. macOS also has a multi-lane commit graph.
- **4D project support**: Familiar `.4dm` coloring, completion with signatures,
  checks, a method outline, and Option-double-click navigation to methods and classes.
  A shared jump history covers outlines, local targets and Markdown findings.
- **Markdown**: Visual editing or source with local previews of images,
  formulas, and Mermaid diagrams.
  Check local file, image and anchor references in the document or a bounded
  project scan, with a native findings list and source jumps.
- **Compare files side by side**: Choose any two saved files or open tabs, or
  compare an edited tab with its version on disk. Shift-clicking a companion
  tab preselects both documents for the quick path.
  Transfer individual blocks into either associated editable tab after an exact
  preview, with native Undo/Redo; save the changed document separately.
  Other programs can open a read-only comparison with custom labels through
  the bundled [`fastra-diff` helper](docs/EXTERNAL-DIFF.md).
- **Compare local folders** without writing: filter relative paths, inspect
  one-sided, identical, different or unverifiable entries, and open file pairs
  in the existing comparison. Progress, cancellation and visible limits keep
  incomplete results clear.
- **Column selection under Soft Wrap** stays on logical text lines; column
  copy/paste, typing, deletion, transformations, and Paste Column are each
  undoable as one action.
- **A visible Home button** safely returns the current window to the welcome
  screen. Unsaved work is confirmed first and then gets its normal save dialogs.
- **Printing (⌘P)**: source text with line numbers, header/footer and page
  numbers — or, for Markdown, the rendered preview with tables, formulas and
  diagrams. Hex dumps, images and PDFs print as well.
- **Light & dark mode** in both native apps. The Mac app uses SwiftUI/AppKit,
  and the Linux app uses GTK 4.
- **Local & private**: No accounts, telemetry, document uploads, or subscription.
  macOS and Linux check their own signed Fastra update feeds. The Mac update
  check sends no hardware or system profile.

## Projects and Git, in the editor

With Git installed, both apps can show, stage, and commit changes. The Linux
history view lets you explore commits, parents, and file diffs. The text
search in Git history (`git log -S`) and the graph and remote details below
describe the Mac app.

Open a folder and Fastra gives it a live, hierarchical file sidebar with an
always-visible file-name filter. Git repositories are recognised automatically,
remembered on the welcome screen, and remain ordinary local folders: Fastra is
a text editor first, not a replacement for a full Git client.

- The **Changes** view separates staged and unstaged files. Stage, unstage or
  discard individual files, inspect their diff, write a commit message and
  commit from the sidebar. During merge, rebase, cherry-pick and revert
  conflicts, a compact bar in the normal editor navigates conflict blocks,
  accepts either or both sides with native Undo, and marks only the verified,
  saved file version as resolved. Binary files, including text-decodable files
  that Git classifies as binary through attributes, and partially loaded files
  get an honest limitation instead of a text-only resolver.
- The **Graph** view renders branches and merges as a native multi-lane history,
  with branch and tag labels. Expand a commit to see its files; double-click a
  commit or file to open its diff in an editor tab. Text patches can use a
  read-only side-by-side view with aligned lines, intraline emphasis, folds,
  an overview ruler and keyboard navigation between hunks; binary and combined
  patches remain available through explicit metadata or the selectable unified
  fallback.
- The project sidebar and graph show ahead/behind counts for every remote.
  Local and remote branches remain distinct, and each remote keeps its own
  colour. Fetch can be manual or scheduled while Fastra is active; its age and
  errors stay visible. Manual fetch chooses one remote or all; pull chooses an
  explicit remote and branch without changing the configured upstream. “All”
  fetches every remote first, then asks for one pull source. “?” marks a remote
  not yet fetched in the session, and “!” a failed fetch. Pull uses a selected strategy
  (rebase, merge or fast-forward-only), checks the repository again immediately
  before running, and never hides an automatic stash or push.
- Before pushing, Fastra fetches the target remote and shows a bound preview
  with its address, target ref, commit, and ahead/behind counts. If any of
  these values changes before execution, nothing is transferred. Divergence
  and rejected non-fast-forward pushes are explained; force-with-lease remains
  a separately confirmed follow-up action. Every configured remote gets its
  own clickable push surface; two targets sit side by side at regular widths
  and can be pushed independently. Upstream configuration always remains
  unchanged, including when the branch has no upstream yet.
- Curated actions cover creating a branch, stash/pop, cherry-pick, revert and
  continuing or aborting an active Git operation. Destructive or history-
  changing paths use a fresh preflight and confirmation. Force push is exposed
  only as an exact **force-with-lease** operation. Git identity can be configured
  locally for the repository or, after a separate confirmation, globally.
- **Open in Terminal** hands the project directory to Terminal.app without
  constructing or running a shell command inside Fastra.

Git support is a thin, asynchronous front end to the installed `git` command.
If Git is unavailable, these controls stay out of the way; when Git reports an
error, Fastra shows its actual message rather than hiding it. Repository
operations are coordinated across Fastra windows so conflicting commands do
not run over one another.

## Search and replace with a preview

Use `*` to capture text within a line and `**` to capture across line breaks.
You can reuse the captured text in the replacement. Select the matches and
review the complete preview before Fastra changes files.

> Turn `ring, The` into `The ring` by searching for `*, The` and replacing it with `The *`.

The asterisk is part of the name Fastra, from *facillime ad astra*,
“with the greatest ease to the stars”.

<p align="center">
  <img src="screenshots/search-wildcards.en.png" width="84.2%" alt="Search dialog with wildcards">
</p>

- Drag the numbered capture pills into the replacement field to rearrange
  the captured text.

The regex mode includes token highlighting, templates, and draggable capture
groups.

<p align="center">
  <img src="screenshots/search-regex.en.png" width="84.2%" alt="Search dialog in RegEx mode">
</p>

## 4D projects

Fastra treats 4D source as more than plain text. `.4dm` methods use a dedicated,
familiar color scheme for commands, keywords, variables, tables and comments.
In an open project, Fastra indexes `Project/Sources/Methods` case-insensitively
and highlights project methods separately from process variables. Shared
methods from project components remain a distinct orange, bold category after
accepting a typeahead suggestion, separate from project methods and commands.

Especially useful when exploring a larger codebase: **Option-double-click** a
method name to open the corresponding project method, or a class name to open
its class file. `Function` definitions in the current class jump locally. If no
target can be found, Fastra opens project search with the name instead of
failing silently.

- Completion suggests commands with syntax signatures, project methods, shared
  component methods labeled with their component name, and constants after two
  typed characters.
- **Validate Document** provides local structure checks, validates `.4DForm`
  files against their schema, and can optionally use an already installed
  tool4d for authoritative syntax diagnostics. Fastra neither bundles nor
  downloads tool4d.
- `.4DProject` and `.4DForm` open as JSON; `.4DCatalog` and `.4DSettings` as
  XML. Text-menu transformations can strip token suffixes from canonical 4D
  exports or add command tokens again.

On both platforms, Fastra can run supported text macros from existing 4D
Macros v2 files in user and component locations. Simple text macros insert
directly on macOS and show a diff before adoption on Linux. Supported
method-completion macros require `tool4d` and a compatible MacroRun project,
and show a diff before adoption on both platforms.
[Linux macro sources](docs/FOUR-D-MACROS.en.md) · [Runtime macros](docs/LINUX-4D-MACRO-RUNTIME.en.md)

## Saved text workflows

**Text → Saved Text Workflows…** combines existing transformations and find/replace
into named, ordered workflows. Preview each step and the final result for the
active document, an exact selection or all open editable documents in this
window. Memory changes are saved explicitly and support joint restoration.
Folder and project scopes use file types, file sets and exclusions; disk changes
recheck every snapshot and open window and support protected restoration.
Errors or incomplete previews block the entire plan. Definitions stay local
and support bounded JSON import/export.

## Markdown that stays local

In visual editing mode, headings, text and tables share the same left edge. Wide tables scroll horizontally when needed. The separate preview keeps its centered reading column. Each code block has a Copy Code button that copies plain code without Markdown fences; the buttons are omitted when printing.

Markdown can also be edited in a WYSIWYG view with no visible source. Choose your default on first opening; change it in Settings or switch the current document with the button beside Text/Hex (⌃⇧⌘M). Save As copies only referenced local images; newly added images receive short filenames.

Tab and Shift-Tab nest and unnest list items. Task lists have clickable checkboxes, and copying preserves empty list items used as placeholders. In tables, Tab and Shift-Tab move between cells; Tab at the end adds a data row. A context bar inserts, removes and moves rows or columns, aligns columns, and pastes tab-separated text. Outside lists and tables, Tab inserts four nonbreaking spaces.

Markdown files can show an optional live preview on the right, separated from
the editor by a persistent splitter. The renderer supports GitHub-flavoured
Markdown including tables, task lists, strikethrough, syntax-highlighted code
blocks and links. It also displays local images, TeX formulas written as `$…$`
or `$$…$$`, and diagrams from fenced `mermaid` blocks. Selecting and copying
from the preview preserves plain text, HTML and rich text where the receiving
app supports it.

A source-formatting toolbar plus menu and context-menu commands cover emphasis,
headings, lists, quotes, links and tables as normal undoable Markdown edits.
Pasting an image saves it beside the document. Dropped image files receive
short filenames and are copied into `images/`. Fastra inserts a
relative link in both cases, so text and images remain portable together.

Fastra's preview adds one deliberately narrow extension to GFM for visible
blank lines: a source line containing only two or more ordinary ASCII spaces
renders as exactly one completely empty text line. An empty line or exactly
one space keeps its CommonMark meaning. Two spaces at the end of a non-empty
line and a trailing backslash remain ordinary hard breaks; the extension does
not apply inside code blocks.

Text between pairs of two equals signs, such as `==important==`, is rendered
with a fixed, appearance-aware marker background. This is a Fastra extension,
not standard GFM; it composes with nested Markdown while code stays literal.
The Markdown toolbar, menu and context menu can add the marker. A separate
**Hard Line Break** helper inserts exactly two trailing spaces plus an ordinary
line break, keeping this otherwise easy-to-forget Markdown notation visible.

Clicking a passage in the preview scrolls the editor to the matching source
line and places the cursor there — including inside a long paragraph, where the
line is resolved from the line breaks before the click. The column is an
approximation, because the rendered text no longer contains the Markdown
syntax. Links still open in your browser, and dragging out a selection does not
jump.

The preview does render a little HTML: paragraphs, text emphasis, lists, tables,
links, images, and `<details>`/`<summary>` — enough for the common README layout
with a centered image. Anything beyond that is dropped, including `<script>`,
`<style>`, `<iframe>`, and `<svg>`, as well as all event attributes and the
`style`, `class`, and `id` attributes. If any detail of an HTML section does not
fit that narrow grammar, the whole section is dropped.

The preview and all of its rendering libraries stay local. Image paths are
resolved relative to the Markdown file; remote images are deliberately not
loaded, so opening a file does not quietly contact the network. A link opens
only when you choose it.

**Smart Paste** converts formatted clipboard content from browsers or office
apps into clean Markdown at the cursor. It uses the separately installed
[md-clip](https://github.com/DanielMuellerIR/md-clip) command-line tool, and
explains how to install it when it is not available.

**Converting whole documents to Markdown** works when
[Poor Man's Text](https://github.com/DanielMuellerIR/poormans_text) is
installed. Every recognized format — including DOCX, ODT, RTF, PDF, spreadsheets,
presentations, images and email — offers **Convert to Markdown** before opening.
This works from the Open dialog, Finder, drag and drop, the welcome screen,
recent files and the project sidebar, including opening current files from Git
views. Choose **Open as Source Text** to inspect the original, or **Cancel** to open
nothing. Document packages such as RTFD and MBOX offer **Open as Folder** instead.
The conversion command also remains available in the File menu and context menu.

Fastra asks Poor Man's Text which file types and containers it supports; formats
added there need no Fastra update. If the tool is missing, files open normally.
If a required helper such as Pandoc is missing, the dialog explains what is needed.

The result lands next to the original: as `Name.md` when only text was produced,
or as a folder `Name` containing `Name.md` and `images/` when images were
extracted. If that name is taken, Fastra falls back to `Name-2` — nothing
existing is ever overwritten, and the source document stays unchanged. Any
reported format loss appears in the bar above the editor afterwards.

### What the preview does not do

A preview window renders a document somebody else wrote. That is worth a
thought, because a rendered preview is easy to mistake for a passive picture of
a file.

Fastra's preview never reaches the network. Its content security policy is
`default-src 'none'`, remote images are neutralised, and local ones are served
through internal tokens. Scripts do not run: no `<script>`, no `<style>`, no
`<iframe>`, no `<svg>` or `<math>`, no event attributes such as `onerror`, and
no `style`, `class` or `id`. Link schemes that execute rather than navigate —
`javascript:`, `vbscript:`, `file:`, `data:` — are checked and dropped. The
sanitiser rebuilds the output instead of passing input bytes through, so the
renderer only ever sees text Fastra produced. TeX and diagram support ship with
the app; nothing is fetched from a CDN.

The trade-off is deliberate rather than absolute. Suppressing HTML entirely
would break the most common README layout there is — a centred logo written as
`<p align="center"><img …></p>`. Fastra renders a small, fixed set of elements,
`<img>` among them, and pays for it with the strict rules above.

This is not a given for tools that render Markdown quickly. Two patterns are
common enough to be worth knowing about, in previews as well as in editors and
viewers: remote images get loaded as written, which tells whoever sent you the
file that you opened it and roughly when; and formula or diagram libraries are
pulled from a public CDN at display time, which is a third party watching the
same moment. Neither is malicious, and both are usually configurable — but they
are rarely visible, and few people expect a preview to talk to the internet at
all. You can check any tool yourself: open a document containing a remote image
while watching outbound connections, or look at whether the generated HTML
carries `<script src="https://…">`.

## Editor details

The Text menu bundles transformations that otherwise require heavyweight
editors. The more advanced ones:

- **Case transformations inside the replacement pattern** (`\U \L \u \l \E`):
  Reshape capitalization while replacing.
- **Process lines containing…**: Apply a search & replace only to lines
  matching a filter.
- **Process duplicate lines**: Detect duplicates and transform or collect them.
- **Extract matches**: Pull every hit into a new document.
- **Zap gremlins**: Hunt down invisible and invalid characters.
- **Unicode normalization** (NFC/NFD), strip diacriticals, straight ⇄ typographic
  quotes, escape sequences, plus forcing or undoing emoji presentation
  (variation selector U+FE0F).
- Sort lines explicitly in ascending or descending alphabetical order, join
  and deduplicate them, hard wrap, add/remove line numbers, exchange words,
  and format JSON or XML.
- **Transform from an example** derives a wildcard pattern from before/after
  text; save, import and export reusable search patterns.
- Large and binary files have guarded views, including a read-only hex view
  with an explicit edit mode.

Fastra deliberately stays approachable: There are editors with even more
machinery, and a matching learning curve to go with it. Fastra covers the
everyday cases without a manual.

By default, Fastra reopens the last project windows and saved documents on
the next launch. You can turn this off under **Settings → Startup**. Contents
of unsaved or untitled documents are deliberately never stored or restored. If
a Finder file-open action launches Fastra, the saved session is restored and
the explicitly opened file is added. With session restoration disabled, only
the Finder file opens.

### XPath navigation for XML

`⇧⌘X` opens a floating XPath bar for XML-like documents (`.xml`, `.xsd`,
`.xsl`, `.xslt`, `.plist`, `.svg` source, `.4DCatalog`, `.4DSettings`):
typing jumps live to the first match, Enter/arrows step through further
matches, and child elements and attributes are suggested from the document.
A deliberately compact subset is supported:

- absolute (`/root/child`) and relative paths (treated like `//…`),
- `//` (any depth) and `*` (any element name),
- predicates `[n]`, `[@attr]`, `[@attr='value']`,
- targets `@attr` and `text()`.

Anything else (axes, functions, `..`) is reported clearly as unsupported.
With broken XML the last valid index stays active; the error appears
unobtrusively in the bar.

### Views, previews and language detection

- The view switcher in the footer (also in the View menu, `⌃⌘1–3`)
  toggles each file between Text, Preview and Hex — making the hex view
  reachable for every saved file.
- Images (PNG, JPEG, GIF, HEIC, TIFF, WebP) and PDFs open in a read-only
  preview (large images are downsampled to stay memory-safe); SVG renders
  by default and can be edited as XML source.
- Unsaved tabs without a file extension detect their language conservatively
  from content (JSON, XML, HTML, Markdown, CSS, JavaScript, shebang
  scripts); the format chip in the footer doubles as a manual language
  switcher whose choice always wins.
- The visible Soft Wrap control next to it stores its on/off state per effective
  format and synchronizes every open document of that format. Plain text,
  JSON, Markdown, HTML, and XML start wrapped; other code and configuration
  formats start unwrapped with horizontal scrolling. Wrap targets can be the window width,
  an app-wide page guide, or a fixed column; the guide can be shown
  independently.
- Option-drag selects a rectangle across logical text lines even while they
  wrap visually. **Edit → Paste Column** (`⌃⌘V`) pastes clipboard lines
  vertically and pads short target lines to the chosen column.

### Syntax highlighting

Tree-sitter-based highlighting for 26 languages and file formats: Bash, C, C++,
C#, CSS, Dart, Dockerfile, Go (incl. go.mod), HTML, Java, JavaScript/JSX, JSON,
Kotlin, Lua, Markdown, Objective-C, Perl, PHP, Python, Ruby, Rust, SQL, Swift,
TOML, TypeScript/TSX and YAML. Everything else opens as plain text.

## Linux

DEB packages and portable archives are available for Linux x86-64. The native Rust/GTK app supports visual Markdown, projects, Git, diffs, and replacement previews. See the [Linux implementation notes (German)](docs/linux-port/F07-LINUX.md) and [acceptance matrix (German)](docs/linux-port/F00-MATRIX.md) for platform-specific details.

Linux builds also have convenience scripts. `./build.sh` builds the native GTK
application and the GTK-free `fastra-control` helper; use `--release` for an
optimized build and `./linux/run.sh` to start it. Required distribution development
headers must already be installed. The script downloads the official ICU 78.3
source, verifies its pinned SHA256 and builds it in a private user cache.
`--icu-prefix DIRECTORY` reuses a prefix created by `tools/linux-package/build-icu.sh`.

`./release.sh --unsigned` builds local DEB, portable tar.gz and ZIP packages in the
pinned Ubuntu 24.04 x86_64 Docker builder. For an OpenPGP-signed local release use
`./release.sh --key FULL_SIGNING_FINGERPRINT`. It signs and verifies relative
`SHA256SUMS`; it does not publish artifacts. `./linux/sign.sh --key FINGERPRINT
PACKAGE_DIRECTORY` signs an existing package set.

`./install.sh --package PATH_TO_PORTABLE_ARCHIVE` checks the package and its
manifest and installs it under `~/.local`, retaining previous versions. Keep
`SHA256SUMS` beside the archive; add `--key FINGERPRINT` to require its OpenPGP
signature. All entry scripts provide `--help`. See the
[Linux build and packaging instructions (German)](docs/linux-port/F16-PACKAGING.md).

Linux user installations include **Updates …**: automatic daily GitHub checks can be disabled there. New stable Linux packages are downloaded only after approval and verified against the publisher-signed Linux manifest and the runtime manifest before an atomic version switch. Quit and reopen Fastra to use the new version; the running session is preserved. Source builds, system packages and the optional toolkit channel retain their original update method.

## Windows 11 (x64 and ARM64)

Portable ZIP archives and per-user installers (`%LOCALAPPDATA%\Fastra`) are available for Windows 11 on both **x64** and **ARM64**. The Windows build shares the Rust core and GTK4/GtkSourceView5 interface with Linux, pairs it with an embedded **WebView2** surface (strictly locked to local virtual origins with zero outbound network traffic) for Markdown preview, WYSIWYG editing, and PDF/system printing, bundles private fonts (`Sora`, `Geist`, `Geist Mono`), pinned ICU 78.3, patched Pango soft-wrap, and AccessKit-enabled GTK4 for Windows UI Automation and Narrator.

- **Local helpers:** Integrates with locally installed `md-clip.exe` (Smart Paste HTML/RTF → Markdown with atomic Undo) and `poormans-text.exe` (document and collection import with progress, cooperative cancel, and `App Paths\Fastra.exe` round-trip) without duplicating converter logic.
- **Updates:** Per-user installations support Ed25519-signed side-by-side updates (`Updates …`) only after explicit confirmation, keeping active sessions and unsaved tabs open until the next regular restart. Portable and source builds do not initiate update network requests.
- **Build & package from source:** See [windows/README.md](windows/README.md) (`tools/windows-native/build-runtime.py`, `windows/build.ps1`, `windows/package.ps1`, `windows/test-smoke.ps1`, and `windows/test-hardware-x64.ps1`).

## Requirements & installation

- macOS 14+ (Apple Silicon)
- Download the DMG from [Releases](../../releases), drag Fastra into
  `/Applications`, done.
- Starting with 1.19.1, future signed releases are available through
  **Fastra → Check for Updates…** and are installed only after confirmation.

### Build from source

```bash
cd app
./build.sh release   # bundle lands in the project root as Fastra.app
./test.sh            # unit tests in an isolated disposable sandbox
./selftest.sh        # in-app self-tests
```

Details (German): [Build and test](docs/BUILD-AND-TEST.md) ·
[dependency lessons](app/LESSONS-LEARNED.md) ·
[AGENTS.md](AGENTS.md) (architecture & product principles) ·
[ROADMAP.md](ROADMAP.md) · [CHANGELOG.md](CHANGELOG.md)

## License

[MIT](LICENSE), © 2026 Daniel Müller

Fastra bundles and links third-party software (Sparkle, ripgrep, PCRE2, the CodeEdit and
tree-sitter components, cmark-gfm, and the Markdown-preview assets). Their
licenses and copyright notices are collected in
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
