# 4D Text Macros on Linux

**🌐 Sprache / Language:** [English](FOUR-D-MACROS.en.md) · [Deutsch](FOUR-D-MACROS.md)

**Tools → 4D macros …** opens the local Macros v2 catalog for the active editable
`.4dm` tab. Plain text macros do not require `tool4d`. The catalog can be
filtered by source and name. **Refresh** explicitly re-reads changed sources;
typing does not trigger filesystem scans.

## Sources

Discovery uses the document's 4D project root, or otherwise the selected project
folder. Project and component folders may contain `Macros v2` or
`Contents/Macros v2`. Components are discovered from `Components`/`components`
and local path entries in `Project/Sources/dependencies.json`. Built `.4DZ`
archives are not opened as macro XML; this matches the macOS macro lookup.

User macros default to `$XDG_DATA_HOME/fastra/4d/Macros v2`, or
`$HOME/.local/share/fastra/4d/Macros v2`. **User macros …** selects a different
folder. **4D directory …** explicitly adds an existing installation or resources
folder. Within it, both macro directories as well as
`Resources/*.lproj/Macros.xml` and `Contents/Resources/*.lproj/Macros.xml` are
considered. Language fallback proceeds from region and script variant to the
base language, then German, English, and the first available language folder.
Linux does not search macOS Library directories.

Selections are saved atomically to `$XDG_CONFIG_HOME/fastra/4d-macros.json` or
`$HOME/.config/fastra/4d-macros.json`. **XDG defaults** resets all four stored
settings (user macros, 4D directory, `tool4d` runtime, and engine project).
Explicit component paths from `dependencies.json` are canonicalized first; when
opening macro files and directories during reading, symbolic links and special
files are not followed. Missing optional search directories are skipped, while
unresolvable explicit component paths from `dependencies.json` and read errors
in accessible locations are reported while remaining readable sources stay
available. When XML file fingerprints are unchanged, the catalog cache reuses
previous entries and diagnostics; click **Refresh** to guarantee up-to-date
source diagnostics after editing `dependencies.json`. Exhausting the overall budget rejects the catalog instead of offering a silently
truncated list.

## Preview and Adoption

**Prepare preview** expands the selected text macro in the background and shows
the complete before/after diff. **Apply** replaces only the associated editor
content without saving the file. The change is a single Undo step. The first
`<caret/>` marker sets the insertion point; additional markers do not move it.
Without a marker, the caret is placed after the inserted text.

The preview is bound to document identity, file path, text revision, complete
source text, project generation, and selection. Changing the document, path,
text, selection, or project requires a fresh preview. Even switching project
A → B → A invalidates an earlier preview. Adoption requires both visible diff
sides; incompletely displayed results remain blocked.

Supported constructs are mixed XML text with whitespace/CDATA, `<selection/>`,
`<text/>` for the entire source text, `<method_name/>`, `<user_os/>`,
`<date format="0"/>` through `8`, and `<time format="0"/>` through `6`. The
method name comes from the filename without `.4dm` and is normalized to NFC.
Actual and XML-escaped `<method_name/>` in method calls remain distinguishable
from plain text macros. BOM/XML signatures and explicit XML encoding
declarations determine decoding; invalid UTF-8 is never guessed as another
encoding.

A name suffix ` /#` offers Ctrl+#. The first entry wins on duplicate macro
shortcuts. Core application and editor commands remain reserved, including
Ctrl+O/L/S/P/Q/W/N/F/G/H and standard editing keys (such as Ctrl+X/C/V/Z). Alt, Super, and Meta
combinations are not claimed by macros. A macro shortcut opens the same complete
preview as mouse invocation.

## Limits and Runtime Macros

Unknown placeholders, invalid format numbers, clipboard placeholders, and
unsupported methods remain visibly explained and are never inserted as partial
text. Multiple `<method>` calls stay blocked so a later empty call cannot hide
an earlier call. Separators and display-only entries are likewise not
executable.

Four recognized completion macro variants run using a user-supplied Linux
`tool4d` runtime and a compatible engine project containing `MacroRun.4dm`. The
result appears as a complete diff before adoption. Details on setup, isolation,
and the execution contract are documented in
[4D Runtime Macros on Linux](LINUX-4D-MACRO-RUNTIME.en.md). Plain text macros
run without a runtime.

Working limits: 4,096 directory entries per scan, 256 XML sources, 8 MiB per
XML, 4,096 macros / 131,072 parts / 4 Mi UTF-16 units per XML, and 8,192 macros
/ 262,144 parts / 8 Mi UTF-16 units in total. Document input is capped at 4 MiB,
expanded output at 8 MiB, and the complete diff view at 4 MiB combined. Exceeding
a limit prevents adoption.

## Verification

`cargo test -p fastra-core four_d_macros` tests the pure parser and renderer.
The checked-in macOS goldens come from the original Swift sources with Apple
Swift 6.3.3/Foundation on macOS 26.0: 240 date/time values for `en_US_POSIX`,
`de_DE`, `fr_FR`, five timestamps and all formats in UTC, plus seven parser
cases including namespaces and two byte-bound encoding cases (UTF-16 and
Latin-1). The JSON file remains byte-identical to the macOS oracle; both XML
files are decoded from its Base64 blocks.

`cargo test -p fastra-linux four_d_macros` verifies source discovery, broken and
unsafe sources, budgets, and cache identities. `cargo test -p fastra-linux
editor_shortcuts` guards reserved commands. The debug window self-test
`FASTRA_4D_MACROS_SELFTEST=1` requires an isolated display
(`FASTRA_ISOLATED_DISPLAY=1`) and dedicated fixture, XDG, and screenshot
directories. It checks real source/macro selection, preview and adoption,
single-step Undo, Unicode caret placement, Ctrl+#, stale selection, and project
A→B→A transitions. Run both German and English at 680 and 1,100 px width and
visually inspect catalog and diff views.
