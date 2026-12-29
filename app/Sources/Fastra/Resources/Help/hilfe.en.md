# Fastra Help

Fastra is an open-source text editor for macOS, Linux, and Windows 11. Edit Markdown in
source with a preview or directly in the formatted document, open folders as
projects, and review changes in file diffs and Git history. In 4D projects,
jump to methods and classes and run supported macros. Saved code explanations
play prepared steps with local source snapshots.

Before applying changes across multiple files, Fastra shows the complete
preview and checks the file versions on which it was based.

## Linux: Folding Code Regions

The arrows beside line numbers collapse and expand recognized code regions.
**View and editing** offers **Collapse/expand region**, **Collapse all regions**
and **Expand all regions** for the active source pane. Expanding a parent keeps
its collapsed children; Alt-clicking its arrow includes the children. The two
panes of a split view keep independent folding states.

Double-clicking a placeholder expands and selects its complete body. Jumping
inside expands its ancestors. Backspace or Delete at a collapsed boundary first
expands it; the next keypress edits the text. Copy and Cut include hidden parts
of the selection. Folding changes neither source text nor Undo. The closing
code line remains separate, with its original line number.

Detection uses the same grammar revisions and region rules as the Mac,
including its dedicated 4D provider. Markdown headings remain available in the
outline. Analysis limits: 32 MiB of source, 10,000 regions and 512 nesting levels.
Time, memory or analysis limits leave all source visible and produce a notice.

## Linux: Source Outline

The source view offers Back, Forward and the list button for Markdown and 4D.
The popup follows the caret and refreshes automatically after edits. Markdown
lists headings; 4D lists class functions or the method name. Clicking an entry
navigates and closes the popup. The arrows revisit up to 100 outline jumps across
still-open documents. After edits, a heading is found again only when its title,
kind and level are unique; closed documents and ambiguous destinations are
refused. Limits: 10 MiB, 200,000 lines and 10,000 entries. Rich uses the same popup
and history: headings stay in Rich; stored source positions switch to source
after checked synchronization. The current entry follows the visible Rich
selection. Alt-double-click in source mode jumps to ordinary 4D functions,
project methods and classes or to Markdown link targets. Local files open in
the editor; external addresses open in the configured browser. A fragment after
a file path opens that file at its beginning. The context-menu entry “Go to
target at caret” provides the same entry point if the desktop reserves Alt-mouse
gestures. Local jumps and text files use the shared history. Unknown 4D names
open a literal project or folder search while retaining the other options;
choose “All files” there for 4D source files. The read-only Markdown reference check is available under **Tools → Check local Markdown references …**; document/project scope, the problem filter and source jumps use the same rules.

## Linux: Visible Markdown Blank Lines

An otherwise empty line containing at least two ordinary spaces remains visible,
including in lists and quotes. Tabs and non-breaking spaces do not activate this
extension. Code and unchanged source blocks retain their original bytes.
Typing into such a line supports Undo; Copy and Paste retain the spacing and
typed text without internal source-position attributes.

## Linux: Saving and Quitting

“Save as …” (Ctrl+Shift+S) shows the complete source and target text, every new
image copy and any existing target before approval. When changing folders,
reviewed local raster images used by the document are copied with it; original
files are retained. Changing the image origin starts a fresh Undo history after
a visible explanation. Ambiguous references and preview limits are explicitly
reported.

“Quit Fastra” (Ctrl+Shift+Q) collects the save decisions for all windows.
Cancel or a changed document basis keeps the windows open. Active save and
image file operations must finish, including their final checks. Ctrl+Q closes
the current main window.

The separate Force Push mode starts disabled. Its new preview lists outgoing
commits and commits removed from the target branch; a separate confirmation
allows only the exact server lease held by that preview.

## Windows 11: Platform Details and Helpers

Fastra runs on Windows 11 (x64 and ARM64) either as a portable ZIP folder or as a per-user installation under `%LOCALAPPDATA%\Fastra` (registering `App Paths\Fastra.exe` and providing a clean uninstaller that leaves user documents untouched).

Run `Fastra.exe "C:\Texts\My notes.txt"` to open a file directly. Fastra opens `.txt` files and files without an extension without waiting for the import tool.

- **Markdown Preview, WYSIWYG, and Printing:** Use the Microsoft Edge WebView2 Runtime strictly offline via local virtual origins with zero outbound network traffic. PDF export and printing guard the source document and referenced images against accidental overwrite. If WebView2 is unavailable, the source editor stays fully usable and shows a clear diagnostic notice. Replacing an existing PDF requires both the destination and the export to be at most 32 MiB. Choose a new filename for larger PDFs.
- **NTFS Safety and Multi-File Changes:** Every multi-file write still requires a complete preview, verifies file identity and locks on open handles, and preserves originals across cancellation or crashes.
- **Keyboard and Accessibility:** German `AltGr` characters (`@ € { [ ] } \ ~ |`) remain free of shortcut conflicts. The interface supports Windows DPI scaling (100–200%), light/dark Windows themes, and Windows UI Automation / Narrator.
- **Local Helpers:** When `md-clip.exe` is installed locally, **Smart Paste** converts HTML/RTF clipboard content to Markdown in a single Undo step. When **Poor Man’s Text** (`poormans-text.exe`) is installed, Fastra converts supported documents and collections locally with progress, cooperative cancel, and loss diagnostics; conversely, Poor Man’s Text can open results directly in Fastra.
- **Upgrading from 1.244.7 or earlier.** Launch Fastra once after updating before you uninstall it. Fastra refreshes the uninstall scripts on first launch. If an installation is still in progress, Fastra waits up to two minutes in the background. If you see a warning, restart Fastra after installation finishes. Until then, the old uninstaller may leave a partial installation if the session bus is running. Locally modified scripts are preserved.
- **Updates:** The installed app automatically checks the signed update feed (Ed25519) at launch. Choose **Menu → Updates … → Check now** to check again. The dialog also reports the status of the check and installation through Windows UI Automation. Select **Download and install update** to confirm installation. The new version takes effect the next time you start Fastra. The portable edition does not receive automatic updates.

## Documents and Saving

⌘T opens a new tab. On its first save, Fastra suggests the folder of the file
that was active immediately beforehand — whether you pasted text first or save
the new tab while it is still empty. A folder deliberately selected in the
sidebar takes priority; without document context, the project folder is the
fallback.

⌘⇧← and ⌘⇧→ extend the selection from the cursor to the start or end of the visible
line. This works in the text editor, Markdown source and WYSIWYG. ⌥⇧← and ⌥⇧→ continue
to select by word.

**Select Enclosing Brackets (macOS):** Place the cursor, for example, directly
before `}` and choose **Edit → Select Enclosing Brackets** or press **⌘B**.
Fastra selects the smallest enclosing `{…}`, `[…]` or `(…)` block,
**including the brackets**. Repeat to expand to the next outer block. A cursor
inside the block or immediately after its closing bracket also works.
Strings and comments are skipped using the active syntax grammar so their
brackets do not count. Executable code inside JavaScript template interpolations
remains selectable. Without a grammar, double-quoted strings and their
backslash escapes are recognized. Text and Undo stay unchanged. If no matching block
exists, a beep sounds. In Markdown, ⌘B remains **Bold**; use the menu for bracket
selection in source mode.

“Save As…” adds `.txt` or `.md` to new text and Markdown documents. Its format
menu offers every bundled syntax language plus CSV and XML and changes the
extension when you choose one. You can still type any custom extension directly
in the name field.
When the sidebar shows the folder of the only open file, saving it under a new
path also switches the sidebar to the new document folder.

When you return to Fastra, externally renamed files and project folders on the
same volume are located by their identity if its filesystem supports persistent
file IDs, for example APFS and HFS+. ExFAT does not use automatic relocation.
Names, paths and the sidebar update
while unsaved text is preserved. Deleted files and targets that cannot be
identified reliably are not rebound automatically. Replaced or externally edited
contents remain protected by the usual reload and save confirmations.
A multi-file preview keeps its original paths. If its files or folders are
renamed, run the search again before applying replacements.
Support for safe atomic file replacement is checked separately. If it is
unavailable, Fastra explains why the operation was stopped and preserves the
affected original file; it does not use an unsafe write fallback.

Drag a tab along the tab bar to reorder it. The insertion marker shows where
it will land. Drag a document tab to another window's tab bar to move it there.
It becomes active and carries its unsaved changes. If the file is already open
in the destination, both tabs stay where they are.

The visual Markdown editor starts a new undo history after a window move.
Fastra transfers visual edits only when Markdown can preserve their appearance.

Drag a saved document from its tab into Finder or another app. If it has
unsaved changes, the drag passes on the **saved version**, as explained by the
tooltip. The editor is not saved by dragging. New notes and comparison tabs
cannot be dragged as files.

## Printing

⌘P prints **what you currently see**. Which version that is depends on the
active view:

- The editor prints the source text with line numbers and syntax colors. The
  colors come from the same analysis as in the editor, cover the whole
  document, and always use the language's light color set with black body
  text — regardless of whether the screen is light or dark. Plain text stays
  monochrome. Two limits: from two million characters on, Fastra prints
  without colors, and if the analysis does not finish within ten seconds the
  print job also starts monochrome — in both cases the color option is
  missing from the print dialog. Overlong lines wrap and the continuation is
  indented under the text; nothing is cut off.
- If the Markdown preview sits next to the editor or you use the visual
  Markdown editor, ⌘P prints the **rendered**
  version with tables, formulas and diagrams — in content exactly what the
  preview shows; the print font size comes from **Settings → Printing**, not
  from the window zoom.
- The hex view prints the visible section as a dump. Unsaved byte changes are
  included, because they are on screen as well.
- Images and SVGs are fitted onto one page; a PDF document prints page by page,
  unchanged.
- A very large text file is shown section by section and therefore printed that
  way too. The header then says which section it is.

For Markdown the choice is explicitly yours: next to “Print…”, the File menu
offers **Print Markdown Preview…** and **Print Source Text…**; ⌥⌘P always
prints the source text. As soon as a document offers more than one version, the
menu item names the one ⌘P will take.

The header carries document name and date, the footer the file path and
“Page n of m”. A page break always falls between two lines, never inside one.
Line numbers, the header/footer, and syntax colors can be toggled right in
the print dialog (the “Fastra” section); the preview follows immediately, and
the choice is remembered for the next print job. The same switches plus the print font size
live in **Settings → Printing**; **File → Page Setup…** (⇧⌘P) sets paper size
and orientation.

There is no separate command for printing to a PDF file: the system print dialog
handles that through “PDF” in its bottom-left corner.

## Search and Replace

In Markdown WYSIWYG mode, ⌘F opens text search directly above the document;
⌥⌘F opens source search with replacement. In source mode,
⌘F opens the search panel in file scope, ⇧⌘F in project scope (or folder
scope when no project is open); ⌘E uses the current selection as the search
term. If the panel is already open and its search field is populated, ⌘F and
⇧⌘F only bring it forward — the selected scope and results stay intact; the
menu item “Search in Project or Folders…” always switches to project or folder
scope. Close the panel with Escape or the red button; the results list is the
only area that grows with the window. Search runs **live while you type**. The results list
shows the remainder of the line after every match for context; on very long
lines it ends after about 400 characters with “…”. The first 2,000 matches in
the currently visible document are highlighted immediately — in folder and
project scope only while the open tab still matches the searched file version.

**Scopes** (top of the panel):

- **File** — the active tab.
- **Open** — all open tabs (including unsaved ones).
- **Folder** — the enabled folders on disk. Live search starts at
  3 characters; “Find” or Return starts it immediately.
- **Project** — the project folder, narrowed down by file sets and
  exclude patterns.

On Linux, **Project** search remains available when the file tree reaches
its limit of 4,000 loaded entries. The tree loads folders when you expand
them. If the root or an expanded folder exceeds the tree limit, Files shows
the folder in pages. Project search scans the bound root up to its own limit
of 20,000 checked files.

After a complete Project search, use **Save matching files as a file set**
next to the file-set controls. Review the project-relative paths and give
the set a name. Saving selects the new set. Pick it again to search the same
paths with a different term. Project filters and exclusions still apply.

You can search for **one or two characters** in folders and projects:
click **Find** or press Return in the search field. While a manual start is
pending, Fastra highlights the existing button and shows the instruction
right above it. A completed search without matches reports “No matches in
the searched folders.” A separate notice identifies results that need to be
refreshed after files change.

**Project exclusions:** Separate multiple patterns with commas. A simple dot
suffix such as `.json` is shorthand for `*.json`; explicit globs such as
`userPreferences.*`, `foo?.txt`, and `**` remain unchanged. Matching
directories exclude their complete subtree, while patterns containing a slash
are relative to the project root. Case is respected as entered. `DerivedData`
is always excluded from project searches at any depth; the tooltip of the
exclusions field says so. When you change the search term, file type, or
exclusions, Fastra removes the old results immediately; navigation and approvals become available again only for the new result.

Folder and project searches skip files larger than 32 MiB to bound the shared
search and change preview. Individual files up to 128 MiB can open fully in the
editor. If a
result file changed after the search, Fastra does not activate it: the old
result list is discarded and a notice asks you to search again. If the result
file is open with unsaved edits instead, the result list stays — a notice
explains the two valid paths. Close the tab without saving, then jump again. If
you save the edits, the file no longer matches the visible result basis; search
again afterward.

**Wildcards:** With regex mode off, `*` matches any text **within a
line**, `**` also matches **across line breaks**. Every wildcard
automatically becomes a capture group: the pills (`$1`, `$2` …) to the
right of the replace field can be **clicked or dragged** into the replace
field; with many groups the row of pills scrolls sideways.
Example: search `*, the`, replace `The *` turns “ring, The” into
“The ring”. The always-visible “∗ literal” switch treats `*` as a normal
character. It is enabled only while regex is off and the search expression
contains at least one `*`.
Consecutive asterisks count as one wildcard. If Replace contains more
wildcards than Find, the extras expand to empty text. A notice below
Replace explains this case. Since 1.242.48, this
also applies from the tenth position onward. Saved replacements use the
corrected behavior the next time you build a preview.

**Regex:** The regex switch enables regular expressions (ICU syntax, as
in `NSRegularExpression`). It is off when the app starts — new searches
run as plain-text or wildcard searches until you deliberately enable
regex; regex patterns and the element picker turn the mode on
automatically. Capture groups appear as pills as well.
“From example…” derives a pattern from a before/after example; examples with a
literal `*` are ambiguous and are not accepted. Under “Manage Patterns…” you
can save custom regex patterns and import or export them as JSON. Import files
are limited to 1 MB; invalid entries are skipped.

**Options:** case sensitivity, “Whole word”, “Wrap-around”, and
“Selection only” (searches exclusively within the frozen selection).
“Whole word” constrains the entire expression, including each alternative in
a regex such as `foo|bar`. Existing capture group numbers stay the same.

**Replacing and approving matches:**

- “Replace” replaces only the active match in memory and moves on. This single edit is independent of the approval checkboxes.
- For multiple changes, select individual matches or whole files. A dash in a file checkbox means that some of its matches are approved. Every new search starts without approvals.
- “All” approves all editable matches in a complete search; “None” clears approvals. The counters show total, approved and editable matches. Non-editable matches remain visible for navigation and cannot be selected.
- “Review Approvals · N” (⌘Return) opens the complete before/after preview of the approved changes only. Choose a file from the menu to inspect its changes. Unchanged context may be folded; every change remains accessible. Annotations in ⟦…⟧ explain exact Unicode characters and line endings and are not inserted.
- Only “Apply Approved Changes” executes the reviewed operation. Search options, sources, document revisions and the originating window must still match the preview. Changes invalidate old approvals. Closing or cancelling during preparation prevents a delayed Apply from that preview.
- In **File** and **Open**, Apply changes memory only. Save the documents explicitly afterwards. Each document change is one native Undo step: **⌘Z** undoes it and **⇧⌘Z** redoes it. Earlier edits remain available after switching tabs and in the split Markdown view.
- “Restore Memory Changes” undoes the last approval operation together; “Reapply Together” reapplies it. The documents actually changed must still be on their exact expected basis. Later edits in unrelated documents are preserved. After editing an affected document again, use its individual Undo history.
- In **Folder** and **Project**, Apply writes to disk. On macOS, Fastra rechecks all text files in scope when creating the preview and before the first write, including files without matches. If an eligible text file is added, removed, or changed, run the search again and approve the changes. File type filters and folder exclusions still apply. External changes and unsaved edits in affected open files block the operation. Replacements without an actual change do not write a file.
- On macOS, matches in read-only files remain visible and cannot be approved. On Linux, Fastra can atomically replace an approved, readable file without write permission on the file when its directory allows the replacement. The file permissions are preserved. If you change file permissions after the preview, review the approvals again.
- On Linux, Folder and Project search check up to 20,000 files and 10,000 matches per run. Other limits are 8 MiB per source and proposed text, 64 KiB per line, 10,000 folders, 100,000 directory entries, 128 folder levels, 128 MiB of match and verification data together, and 30 seconds. Checked files without matches count and are rechecked before Apply writes. If a limit is reached, narrow the scope and search again. If a proposed text for one file exceeds the 8 MiB limit, the entire approval leaves files unchanged. The match list stays available. Clear some approvals and review the smaller preview again, or use a shorter replacement.
- On macOS, the displayed before and after text shares a 64 MiB budget. If the preview exceeds that budget, narrow the scope or approve fewer matches.
- On Linux, a size limit message from the file write check requires a fresh search and approval. If Fastra reports a partially completed operation with recovery data, the error message retains the path to that data.
- When a file changes, Fastra clears approvals for the affected search. Search again, review the current matches, and approve them before applying a new preview.
- On Linux, an earlier external-change notice clears when Apply, Undo or file recovery updates an open editor without unsaved changes to the verified disk version. Fastra reports subsequent external changes as they occur.
- Planning, backups and writes run in the background with progress feedback. “Cancel Apply” stops before the write phase without changing targets. A write phase that has already started finishes safely. Writes are **atomic per file** and create backups automatically. A failed operation across several files may have partially completed. “Undo” restores files actually changed byte for byte and stops on later changes or missing permissions for the restore.
- On macOS, Undo waits for the latest edits from open visual editors. Unsaved changes or ongoing loads in affected documents block the operation. File verification runs in the background. Affected editors remain protected until their contents have been reloaded and verified.
- If the backup location changes during a file operation on macOS, Fastra stops and reports confirmed file changes and reachable backups. Undo or Clean Up is available for that operation only when Fastra can verify the recovery data. This also applies to text workflows that operate on files.
- Undo also protects a file that has since been replaced, even when its text is identical. If a backup is missing, read access is denied or its contents differ from the original, Fastra reports the affected file, the cause and the full backup path. Keep the listed files until any backup or cleanup error is resolved.
- Before the first file replacement, Fastra verifies and synchronizes the original backups. If Fastra detects that the backup directory was replaced when you cancel during preparation, it reports the error and leaves the directories in place. Saved session progress is also verified and synchronized.
- If a failed Apply has not changed any target files and Fastra can safely identify its remaining temporary files, “Clean Up” becomes available. Resolve the reported cause and use the action in the running app before starting another Apply. Fastra verifies its temporary files before removing them; target files remain unchanged. Paths that cannot be safely identified are preserved for inspection.
- Capped match lists, missing search sources, read errors and incomplete diffs never enable Apply. A cap within a single file also reports the actual visible and counted matches. Unreadable, oversized, or undecodable files are explained with counts and reasons; the tooltip lists up to eight paths and the number of further files. Deliberately skipped binary files do not block approvals. Refine the search or fix the cause and search again. On macOS, the approval preview supports up to 1,000 matching files in folder or project scope and 500 inputs in open tabs. The limits are 64 MiB each of original, output and preview text, 32 MiB of text per file, 100,000 total preview rows and 60 seconds. The diff handles at most 200,000 lines per side and 30,000 differing lines in the remaining comparison range. Encoding, BOM and unchanged line endings are preserved; unrepresentable replacements are rejected.

On macOS, Fastra checks whether the volumes holding the affected files
support safe atomic replacement before replacing any file. If a volume
reports that it cannot perform the swap, Fastra stops the entire operation
and names the affected file.

**Navigation:** Return or ⌘G jumps to the next match, ⇧⌘G to the
previous one; the arrow keys walk the results list, which scrolls to the
active match. The editor centers the target line as far as the document edges
allow and gives it a stronger colored highlight while the search panel is
open. That line highlight remains visible with a selected match and with
ordinary multiline or rectangular selections; only one active selection line
is emphasized. Escape hides the panel.

On macOS, “File recovery…” in the Folder or Project scope opens earlier sessions from Fastra’s protected backup storage. Explicitly select a session and review every affected path, the differences between current file contents and the backed-up original, and the remaining cleanup resources. Only “Restore displayed files” or “Complete displayed session” starts the approved action. All targets in the complete session must be contained in the selected sources; add multiple related roots in the Folder scope if needed. No files are restored automatically at app launch.

Cancellation or changed sources revoke approval. Before writing, Fastra rechecks backups, targets, open documents and session storage. Unsaved affected documents, other running Fastra copies, changed files and previews that cannot be displayed completely block the action. Text comparisons allow up to 4 MiB per file and 32 MiB of preview text in total. Larger and binary versions appear as hex pages with a selectable byte offset. A partially completed restoration remains recorded in the journal. Resolve the reported issue and use “Review session again” before confirming the remaining restoration or cleanup. The current Undo session is retained independently. Backups remain subject to the existing 30-day cleanup; a session that has since been removed or replaced requires a new review. This cannot exclude a noncooperating app that starts after the final process check.

### Reusing folder selections

Check the folders in **Current Folder Selection** and choose **Save Folder Selection…**. The name appears under **Saved Search Scope**. Choose a saved scope to see and search its folders together. The selected scope persists across restarts. Missing and replaced folders remain in the list and block the search. Select the folders again and save a search scope to use the new locations. **Remove Search Scope** deletes the saved selection. An approved replacement and its undo stay bound to the reviewed files.

After a complete folder search, **Save matching files as a search scope** saves the matching files under a name. This works without an open project. The scope shows the original query and the saved paths. Each new search reads the current contents of those exact files. Missing files and directories in their place block the search. Approve replacements again for the new search.

## Comparing Files

In an open project, choose **Review external changes…** from **Find** on
macOS or **Tools** on Linux. Before running the external tool, select one to
eight saved text files of up to 4 MiB each. **Review Changes** reads the
same files again. **Open diff** shows the baseline and the checked saved
version of each changed file in a read-only comparison. Changed line endings
and Unicode representations are marked in the view and the exported
difference list. If the decoded text is the same and only the stored bytes
differ, for example after an encoding change, Fastra explains the text
comparison limit. Annotated text is limited to 32 MiB per column. Select a difference
and choose **Open Reviewed Line in Editor**. For a deletion, Fastra jumps to
the next remaining line, or to the preceding line at the end of the file.
The saved version and the editor buffer must match the reviewed file. You
can compare against the same baseline again while that project is open.

For a single block in the Git project root, choose **Review Selected Block
for Git**. For two blocks, select the first and choose **Mark Block for Joint
Git Review**. For three blocks, mark the first two and select the third.
Select a marked block and choose **Clear Mark** to remove it. The list shows
the path and block number for each mark. Choose **Review Both Blocks for Git**
or **Review Three Blocks for Git** to open the joint preview. Blocks can come
from up to three files in the same external changes review. Use the file
tabs to open the index diff for each file. Confirm the full
difference between the current and proposed index once. **Stage Both Blocks**
or **Stage Three Blocks** writes the selection together. **Undo Staging**
restores the previous index state of the selection. Other changes keep their
previous index or working-tree state.

The repository index and its Git objects stay unchanged until you confirm.

Joint approval supports up to three blocks across up to three tracked regular UTF-8 files
with LF. Each version of each file is limited to 256 KiB and 8,192 logical lines,
including the empty line after a final LF. If a version exceeds either
limit, Fastra names the path, version, measured count and limit.
The Git index allows up to 32 MiB.
It requires an active branch without index conflicts or a Git operation in
progress. A split index, `skip-worktree`, `assume-unchanged`, active conversion
attributes on the file, an executable `post-index-change` hook or ambiguous
block context prevents approval. Review changes to the final newline
separately. Review the selection again if the file, branch or index changes.
On Linux, you can retry the same reviewed selection once a temporary Git index lock clears.

**Find → Compare Files…** (⌃⌘D) shows two files side by side — no Git
required. Fill the left and right side via the file chooser, drag and
drop, or from open tabs and recently opened files; the active tab
pre-fills the left side.

- **Preselect two open tabs:** First choose the current document tab, then
  Shift-click a second normal text tab. The current tab stays unmistakably
  active with the stronger gray fill; its comparison companion uses a
  softer gray. “Compare Files…” in either selected tab's context menu opens
  the dialog with both documents already selected on the left and right.
  Another Shift-click replaces or removes the companion; a normal tab click
  clears the pair.
- **Options:** trailing whitespace, all whitespace differences, blank
  lines, and letter case can be ignored while comparing. Active options
  are shown in the header of the view.
- **Differences list:** Below the diff, Fastra lists every difference
  (“Lines 12–14 changed”, “Line 30 only on the left”). Clicking jumps
  there; ⌥↑/⌥↓ move to the previous/next difference.
- **Long identical sections** are folded and can be expanded per section.
- **Copy text:** Drag within either column to select text across multiple
  lines, then press ⌘C. Line numbers and the other column are excluded.
  Click to place the cursor, then Shift-click to extend the selection from it.
  Expand folded sections first if their text should be included.
- **Column width:** the divider between the two sides can be dragged—the
  pointer turns into a resize arrow there. The left side gains room without
  widening the window, and the right side gives up exactly that room. The
  split applies to every comparison and survives restarts. A **double-click on
  the divider** restores the default half-and-half split. With VoiceOver the
  divider can also be moved without a mouse, in five-percent steps.
- **Soft wrap:** the footer switch works here too and keeps a separate
  setting for the comparison view, independent of the language of the files
  being compared. Switched on, long text wraps inside its column (the
  factory default). Wrapped lines receive their full required height, including
  after window or column widths change. Switched off, every real line stays
  on one line; whatever
  does not fit is cut off at the column edge and never reaches into the other
  side. Together with the divider that lets you read more of one side.
- **Compare Against Saved Version** compares the unsaved editor content
  of the active tab directly with the state on disk — handy before
  saving.
- Identical files are reported explicitly; binary, missing, or extremely
  large files explain themselves with a clear message instead of a
  misleading diff.

Large file comparisons can use unique shared lines as anchors to align
changes scattered throughout the files. Fastra processes up to 200,000
lines per side. The remaining sections and their total computation stay
bounded; without enough suitable anchors, the comparison may still stop
with an explained limit.

Use **“Export Differences List…”** (the export button in the header) to save
a UTF-8 report with sources, options, line ranges and the original changed
lines. It includes all differences, even when sections are folded. The finished
comparison captured when the save dialog opens remains the report’s basis.
Git limitations are stated explicitly. Choose a separate report file; comparison
sources cannot be overwritten.

**Transfer individual blocks:** Select a difference in the list, then choose
“To Left” or “To Right” above the columns. The destination must be an associated,
still-open editable document. Fastra presents an exact before/after preview.
Annotations in ⟦…⟧ explain transferred line endings and exact Unicode characters;
they are not inserted. A block found only on the destination side is removed;
a block found only on the other side is inserted. Ignored differences outside
the selected block remain unchanged.

“Transfer Block” changes only the destination document in memory and supports
native Undo/Redo. Save separately as usual using the selected encoding and line
ending convention. The comparison refreshes after transfer and when returning
after document changes. “Recalculate” reads the sources again. Changed, closed or
replaced documents and changed files on disk invalidate an old preview. Preparation
can be cancelled; incomplete previews, inputs/outputs exceeding 32 MiB or preview
text exceeding 64 MiB cannot be applied. File-only sides and external comparison
windows remain read-only. Open a document as a tab before comparing if you want
to use it as the destination.

The comparison does not write files itself. Closing the
comparison tab or the window while it is still computing stops the
computation immediately; comparing the same files again replaces a
computation that is still running instead of running alongside it.

## Compare Folders

**Find → Compare Folders…** compares two local folders without writing.
Choose the left and right folders, file type filter and optional exclusion
patterns as in folder search. Hidden entries remain excluded. The list shows
relative paths as **Only on Left**, **Only on Right**, **Identical**, **Different**
or **Cannot Verify**. Binary files are compared byte for byte. Symbolic links
and special files are shown as unverifiable and are not followed. Filters and
exclusions apply to both sides.
Exclusion patterns treat composed and decomposed Unicode spellings of the same
filename equally.

**Identical** means equal file bytes, including encoding, BOM and line endings.
The file comparison shows differences in decoded text lines. Encoding, BOM or
line-ending style may therefore differ even when that text comparison reports
no differences.

Select a file pair and choose **Open File Pair**. The existing file comparison
reads both files afresh; its text, binary and size restrictions still apply.
These external file sides remain read-only. There is no automatic synchronization
and no change to open documents.

A folder comparison is a timestamped snapshot. **Compare Again** rereads the
folders. Progress and **Cancel** accompany the operation. Read errors, changes
during comparison and reached limits explicitly mark results as incomplete.
An absent entry is confirmed as one-sided only when the other side was read
completely.

Comparison is limited to 20,000 entries and 100,000 visited entries per folder,
64 folder levels, 256 MiB per file and a 2 GiB read budget. Files are streamed
in small blocks; complete file contents are not retained in memory. Cancelled
results do not claim a complete comparison. Closing the tab or window cancels
its background work.

## Text Transformations

All transformations act on the selection — without a selection, on the
whole document. Available from the **Text** menu and the editor’s
right-click menu.

- **Letters:** UPPERCASE, lowercase, Title Case.
- **Whitespace:** remove trailing spaces, tabs → spaces,
  spaces → tabs, indent, outdent, hard-wrap lines…
- **Lines:** sort alphabetically in ascending/descending order, reverse
  lines, remove blank lines, join lines (with/without separator), add
  prefix/suffix to lines…, add/remove line numbers, keep only matching
  lines…, delete matching lines…, keep only duplicate lines, remove
  duplicated lines.
- **Characters:** zap control characters, straighten quotes, educate
  quotes (English), resolve escape sequences, exchange characters,
  exchange words.
- **Unicode:** normalize spaces, strip diacritics, compose Unicode
  (NFC), decompose Unicode (NFD), force or undo emoji presentation
  (U+FE0F).

**Force emoji presentation** appends the variation selector U+FE0F to
characters that only appear in color with it — `⏸` becomes `⏸️`. Afterwards not
just Fastra's editor but also the preview, browsers, GitHub, or Keynote show
the colored symbol. Left untouched: characters that are colored already (🎶),
the textual signs `©`, `®`, `™`, `‼`, and `⁉`, plus `#`, `*`, and digits —
those would turn into symbols. Applying it twice changes nothing further;
**Undo emoji presentation** is the way back.

The visible **Format** control in the footer, **Format Document** (⌥⇧F) in the
**Text** menu, and the editor's right-click menu pretty-print JSON/XML. When
the search window is active, the shortcut formats its document. The
footer control remains visible in text mode and explains that JSON or XML must
be selected first. Also in the menu: **Validate Document** (syntax check with
error position), and **Minify Document**. Formatting and minifying follow the
**effective document format**: automatic mode supports `json`, `xml`, `xsd`,
`xsl`, `xslt`, and `plist`; after manually choosing **JSON** or **XML** in the
language chip, the commands also work in a `.txt` file or an unsaved tab.
Large formatting and minification jobs run in the background and are applied
only while the document and selection remain unchanged. After two seconds,
the document shows an activity indicator. If you switch tabs during the operation, the original window shows the cancellation and names the affected document. Text files up to 128 MiB open fully
for editing; larger files use the section view. **Validate Document**
also follows the effective format: **JSON** enables validation in a `.txt`
file, while **Plain Text** disables it even in a `.json` file. XML detected
in a document without an extension and SVG are checked as XML. Read-only
special views do not offer validation. XML containing `xml:space="preserve"`
or a DTD remains unchanged when minified, preserving significant whitespace
and entity content.

With **JSON** as the effective format, a `.4dform` file retains its additional
form-schema validation, including after manually selecting JSON. A different
selected format takes precedence over the extension. **4D** enables local
structure hints even without a `.4dm` extension; only saved `.4dm` methods in
an open 4D project can additionally use tool4d. Switching away from 4D discards
pending tool4d results.

## Go to Target

**Option-double-click** a name to jump to its definition — modeled on
the 4D method editor:

- **4D (`.4dm`):** A method name opens the project method
  (`Project/Sources/Methods/…`), a class name opens the class file;
  `Function` definitions in the current class file jump locally. If
  none of that can be found, Fastra opens the project search with the
  name — never a silent failure.
- **Markdown:** Relative file paths in links/images open in the editor,
  `http(s)`/`mailto` addresses open in the browser, `#anchors` jump to
  the heading in the file.

Option-drag column selection is unaffected (it starts with a single
click). Unresolvable targets respond with a brief flash and a note in
the sidebar.

## Views: Text, Preview, Hex

The switcher on the right side of the footer appears whenever a file
offers more than one view:

- **Text** — the regular editor.
- **Preview** — rendered Markdown, images, PDFs, and SVGs.
- **Hex** — the saved on-disk state of the file as a hex dump; unsaved
  changes of the text tab are not included there. Binary files open
  directly in the hex view, very large text files in a chunked view. When you
  move quickly between sections, Fastra stops every superseded read; only the
  most recently selected section continues loading.

To classify a very large file automatically, Fastra reads at most the first
1 MiB plus up to three boundary bytes that complete a UTF-8 character started
there. Startup time therefore does not grow with the complete file size. If a
later section does not match the detected encoding, the view reports the error
instead of inserting replacement characters. The switcher still exposes the
saved bytes in Hex; choose a known text encoding explicitly with
**encoding chip → Reopen with Encoding**.

If another program changes the file while Fastra is reading a section, Fastra
discards the complete section instead of mixing old metadata with new bytes.
Use **File → Reload from Disk** to adopt the new on-disk version, including a
changed file size. If there are unsaved changes, the confirmation applies to
the named tab and its state when the prompt opened. In the automatic prompt
after an external change, Keep applies to the checked file. Reload preserves
a draft that changed while the prompt was open. If you save while a check
for external changes is in progress, Fastra checks the new file version.

The hex view starts read-only. **Allow Editing** enables input only after a
warning; **Preview & Save…** then shows every planned byte change and asks a
second time. Before the atomic save, Fastra checks the displayed old values
again. If another program has changed any of those bytes in the meantime,
Fastra stops and leaves both the file and the visible change list untouched.
Even very large binary files are processed in bounded chunks in the
background. Fastra keeps the version actually displaced by the atomic exchange
reachable until the final verification. If a volume does not support this safe
exchange, the file is not changed.

Pending byte changes belong to the document: they survive tab switches, make a
temporary preview tab permanent, and support **⌘Z** and **⇧⌘Z** for undo and
redo. The document stays in Hex view until those changes are saved or discarded,
preventing separate unsaved text and byte versions of the same file. Closing,
quitting, and **Save** first return to the change preview. Fastra does not
automatically reload an external on-disk version over pending byte changes.
**Save As…** is not currently available in Hex view; the preview saves only to
the open file. A file or folder path with pending byte changes can only be moved
to the Trash through Fastra's file tree after those changes are saved or
discarded.

## Text snippets with placeholders

**Text → Text Snippets…** or the editor button opens local, named templates.
Markdown also offers the button in the formatted editor. Snippets complement
the existing 4D macros and do not execute scripts.

On Linux, text snippets are also available under **Menu → Tools → Text snippets …**. The library and insertion preview use the source or Rich selection captured when opening. Rich image references require a saved target document.

Choose **New**, enter a name and template, then save it. **Duplicate** creates an
independent copy. You can edit, delete and search templates by name. Switching or
closing asks about unsaved template changes. **Reload** reads collection changes
made in other windows. Saving refuses to overwrite a template changed elsewhere.

Write placeholders as `{{Name}}`, for example:

```text
Hello {{Name}},

let us meet in {{Place}}.
Best wishes to {{Name}}!
```

Each distinct name gets one field in order of first appearance. Repeated names
share the same value. Leading and trailing spaces are removed from names; empty
names, braces, control characters and line breaks are not allowed. Single braces
remain literal. Values may be empty or span multiple lines. Return adds a line
break, Tab moves to the next field, and Shift-Tab to the previous one. Unicode is
preserved. A value such as `{{Place}}` is inserted literally and is not evaluated
again as a placeholder.

The **Insertion Preview** shows the complete result. **Insert Snippet** replaces exactly
the selection captured when the sheet opened, or inserts at the captured caret.
Save the template first. A changed document or insertion point invalidates the
target: close the picker and reopen it at the intended position. **Close** leaves
the document unchanged. Insertion is one Undo step and reaches disk only when
you save the document. Split source views use the pane you were editing. In
formatted Markdown, the generated Markdown goes through the existing safe
renderer; unrelated source blocks are preserved.

**Import…** reads a local JSON collection. The proposed names appear before
importing. Conflicting names are numbered; existing snippets are preserved.
If the collection changes during confirmation, nothing is imported; open the
import again. Invalid files are rejected in full. **Export Collection…** writes saved templates
as JSON; filled-in values are neither stored nor exported. Limits: 50 snippets,
80 characters per snippet name, 16 KiB per template and field value, 32 distinct
placeholders with at most 64 characters per name, 256 KiB output and a 1 MiB
collection file.

## Saved text workflows

**Text → Saved Text Workflows…** opens reusable, named workflows for an ordinary
editable document in source view. Rectangular and multiple selections are not
supported. Switch Markdown WYSIWYG to source view first using the mode switch.

A workflow contains up to 32 ordered steps: existing text operations, sorting,
deduplication and find/replace with regex, wildcards, capture groups and case
operators. Enable or disable steps, add or remove them, and reorder them with
the arrow buttons. Parameters stay in the definition. Each step processes the
result of its predecessor.

Choose **Active Document**, **Open Documents in This Window**, **Files in Folders**
or **Files in Project** in **Scope**. For the active document, choose
**Entire Document** or **Selection (exact range)**. The selection is
processed as one text fragment; neighboring content remains unchanged. Even
line operations cannot change characters outside it. **Calculate Preview**
shows the final result. Use the preview picker to inspect each enabled step.
**Apply in Memory** requires a saved definition and the visible, complete final result;
it creates one undo step and does not save the document to disk. When the sheet
closes, keyboard focus returns to the editor. Press Command-Z to undo. If the
document snapshot changes, close the dialog and start again.

**Open Documents in This Window** lists every fully loaded editable text document
in this window, including unsaved documents. Other windows are outside this scope.
Select any input and its final or individual step comparison. Every document is
checked before the first mutation, then all changes are published together in
memory. Save the documents explicitly afterwards. **Restore Memory Changes**
restores the entire set; **Reapply Together** reapplies it. This action survives
reopening the dialog while every document still matches the exact applied version.
Closing, reusing or editing a tab, or native undo in one document, invalidates
joint restoration. Each document retains its own undo history.

Folder and project scopes explicitly read **files on disk**. The folder scope
starts with the enabled saved search folders and lets you add or remove folders.
Project uses existing file sets and exclusions; both scopes offer the existing
file type filter. Choices in the workflow dialog apply to this preview. Every
matching input remains listed, including unchanged inputs and errors. Errors or
incomplete comparisons block the entire plan; no input is silently skipped and
no partial list can be applied.

**Apply to Disk** rechecks every snapshot, including unchanged inputs. Unsaved
text or hex changes, loading documents and concurrent file operations are checked
across all windows. The last WYSIWYG input is synchronized first. File changes are
briefly locked across the app during preflight and writing. Clean open files are
then refreshed through the normal workspace loading paths.

Long conflict lists can be scrolled in full within the error area while the
dialog actions remain visible.

The original encoding and BOM are retained; characters that cannot be represented
produce an error. The exact preview result bytes are written, with no additional
line ending normalization when saving. Line operations that keep the same number
of lines preserve mixed endings too; explicitly inserted or removed lines and
endings remain visible in the comparison. Aliases and hard links cannot name the
same input more than once.

Disk writes are **atomic per file**, not one transaction covering every file.
A preflight failure changes no input. A later write failure can leave a protected
partial session, explained in the dialog. **Restore Disk Changes** checks the
applied file version before writing each original back. External or unsaved
changes prevent overwriting. After closing the dialog, the last disk session also
remains available through the existing folder undo action. After the first write,
cancellation completes the prepared file set with its recovery journal; it no
longer stops the write phase between files.

Visually identical Unicode changes, control characters and different line endings
receive annotations in ⟦…⟧. These are preview details only and are never inserted
into the actual text. Search expressions and text parameters are limited to
4 KiB each. After a save conflict, **Reload** loads the current definition once
you have saved or discarded your local edits.

**New**, **Duplicate**, **Save** and confirmed **Delete** manage local definitions.
Leaving a modified definition prompts to save or discard it. **Import… / Export…**
use bounded JSON files; importing adds copies and never overwrites existing
workflows. Saving detects changes made in another window.

Limits: 50 saved workflows, 32 steps each, 4 MiB of document and result text,
100,000 replacements per step, five seconds of computation and 1 MiB per JSON
file. Oversized intermediate results, invalid expressions and cancellation
never yield an applicable partial preview. As with the individual command,
line filters preserve text if they would remove every line. Multi-document
workflows allow up to 500 inputs and 64 MiB each for original data, output data and
retained preview text across the entire set; the 4 MiB limit still applies to each
input. Enumeration and the combined preview share a 60-second limit; the complete file list is also
limited to 8 MiB of path output. Enumeration, decoding, previews and disk preflight
run in the background. Progress and cancellation are visible; canceled or
superseded calculations never enable Apply.

## Markdown

### Export Markdown as HTML

The command is in the **Markdown** menu on Mac and the **Tools** menu on
Linux. Fastra exports the current source or the current draft from the visual
editor. The HTML includes tables, links, and embedded local PNG, JPEG, GIF,
and WebP images. Relative links retain their paths, which the browser resolves
from the location of the HTML file. Equations and diagrams are represented as
text or code.

The export accepts up to 4 MiB of Markdown and produces up to 32 MiB of HTML.
Fastra reports missing or unreadable images. Export leaves the Markdown file
and its images unchanged.

### Check Local Markdown References

**Markdown → Check Local References…** opens the findings list (Linux: **Tools → Check local Markdown references …**). Choose **Document**
or, with an open project, **Project**, then **Check**. **Show Problems Only** hides
existing targets. Select a finding and **Go to Source** to reveal its source line;
WYSIWYG switches to source view. Changed or closed sources need another check.
**Cancel** stops the run.

The check reads locally and never writes files. Network addresses (including
`https:`, `mailto:` and remote `file:` hosts) are counted and skipped. Relative paths
need a saved source document; own anchors also work in unsaved documents. Paths
and literal `#` fragments are split before decoding: `%23` remains in the filename.
Reference links follow CommonMark; undefined references are literal text. Code
and comments are not references.

Heading anchors follow Fastra’s existing convention: lowercase letters and digits,
with other characters replaced by collapsed hyphens. Setext headings and inline
formatting are considered. Duplicate headings or HTML IDs are **ambiguous**;
automatically numbered anchors are not assumed. Quoted HTML `href`/`src` and
`id` are supported; `name` defines an anchor only on an `a` element.
Unquoted attributes, CSS, `srcset`, scripts, styles and
anchors in other file formats remain visibly unchecked.

Project scope includes only files under the checked root; an active document
outside that root is excluded. Open files explicitly set to Markdown are also
included. Changing scope discards the old report. The list names its checked root. On Linux, unknown filesystem types and network mounts remain unchecked; symlinks are resolved one component at a time before further access.

Project exclusions apply; hidden files, package contents and symbolic-link sources
are excluded. Local symbolic-link targets are allowed. Limits: 200 Markdown files,
10 MiB and 200,000 CR/LF characters per source, 64 MiB of source text, and 10,000
references and anchors each in total. Read errors, undecodable sources, limits and
cancellation produce an incomplete list. Open project files in this window use
their current contents. Reports are dated snapshots; **Check Again** reads external
changes anew.


In visual editing mode, headings, text and tables share the same left edge. Wide tables scroll horizontally when needed. The separate preview keeps its centered reading column.

Right-click a link in visual editing mode. **Open in Default Browser** opens a web address. **Open in Mail App** starts your default email app. **Open as Separate File** opens a linked Markdown file in its own tab in the same window or selects its existing tab. Relative paths start in the saved document’s folder. Opening a file does not jump to the section after `#`. **Copy Link** copies the address including any section fragment.

A Copy Code button appears above each code block. It copies the displayed code as plain text, including spaces and line breaks, without Markdown fences or syntax colors. Press Space when the button has keyboard focus; a checkmark confirms the copy. The source and undo history stay unchanged. The buttons are omitted when printing.

For Markdown documents the split view renders a live preview on the right —
automatically for a `.md` file, otherwise as soon as you set the format to
Markdown in the footer's language chip:
tables, code blocks with syntax colors, formulas (KaTeX), and Mermaid
diagrams — fully local, no network access. **Clicking in the preview**
jumps the editor to the matching source line. In the other direction,
**clicking in the source** aligns the preview as closely as possible to the
same place. While you edit, Fastra updates the changed preview blocks. Unchanged
blocks retain their selection, visible position and code-copy buttons. Changes
to reference definitions appear in every affected block.
Copying from the preview yields real rich text (headings, lists,
and bold survive). Copying from the
editor always yields plain text instead: no font, no color, and nothing a
target application can alter while converting.

**Symbols that look narrow in the preview:** Unicode treats some characters as
text characters that only turn into a colored emoji with a trailing variation
selector (U+FE0F) — `⏸`, `⏹`, or `▶`, for example. The editor still shows them
in color because macOS only ships the emoji font for them; the preview follows
the Unicode rule and shows the narrow text form, exactly like browsers, GitHub,
or Keynote. Fastra does not alter the file here. For the symbol to appear in
color everywhere, the variation selector has to be in the text — use
**Text → Force emoji presentation (U+FE0F)** for that.

### Special Preview Syntax

Fastra uses GitHub-Flavoured Markdown and adds the following local renderings
to its preview.

**Visible blank lines:** A source line containing only two or more ordinary
ASCII spaces (`U+0020 U+0020`) appears as exactly one completely empty text
line. In the example below, `␠` represents an ordinary space for clarity; do
not type the `␠` characters themselves:

```text
First paragraph
␠␠
Second paragraph
```

An empty line or exactly one space still follows CommonMark. Two spaces at the
end of a **non-empty** line and a trailing backslash remain ordinary hard
breaks. The extension does not apply inside indented code blocks or code
fences made from backticks or tildes. Copying carries the visible blank line
over as a normal newline.

In blockquotes, the spaces follow the quote marker (`>   `). Repeated hard
breaks in body prose or in an empty WYSIWYG paragraph are stored as clean
two-space (`  `) visible blank lines without inserting HTML `<br>` tags;
`<br>` stays limited to headings, table cells, and repeated breaks inside
list items.

**Text marker:** Text between pairs of two equals signs is highlighted with a
fixed background that adapts to the light or dark appearance, for example
`==important==`. Other Markdown formatting may be nested inside it; the equals
signs remain literal in inline code and code blocks. This syntax is a Fastra
extension and is not part of standard GFM.

A single equals sign in ordinary text needs no backslash, for example
`Export as CSV = OK`. Copying and editing in WYSIWYG mode also keeps this
character unchanged.

**Formulas (KaTeX):** Put an inline formula between single dollar signs, for
example `$E = mc^2$`. A formula block starts and ends with two dollar signs:

```text
$$
\int_0^1 x^2\,dx = \frac{1}{3}
$$
```

**Mermaid diagrams:** A code fence whose language is `mermaid` renders as a
diagram. Other code fences remain ordinary syntax-highlighted code:

````markdown
```mermaid
flowchart LR
  Start --> Check
  Check --> Result
```
````

KaTeX and Mermaid are loaded from the app and run entirely locally; the
preview does not need network access for either feature.

### What the preview does not do

The preview renders a document somebody else wrote — it looks like a harmless
picture of the file, and it is not one. So it never reaches the network:
`default-src 'none'`, remote images are neutralised, local ones are served
through internal tokens. Scripts do not run, and link schemes that execute
rather than navigate (`javascript:`, `vbscript:`, `file:`, `data:`) are
dropped.

Suppressing HTML entirely was not an option: the most common README layout
there is happens to be a centred logo written as
`<p align="center"><img …></p>`. Fastra therefore renders a small, fixed set of
elements — paragraphs, emphasis, lists, tables, `<a>`, `<img>`,
`<details>`/`<summary>` — and rebuilds the output instead of passing input
bytes through.

This is not a given for tools that render Markdown quickly. Two patterns are
common: remote images get loaded as written, which tells whoever sent you the
file that you opened it and roughly when; and formula or diagram libraries are
fetched from a public CDN at display time. Neither is malicious and both are
usually configurable, but they are rarely visible. You can check any tool
yourself: open a document containing a remote image and watch the outbound
connections.

## Two views of the same file

Use **Split source editor** above the source or in the **View** menu to show
two parts of the same document, one above the other. Drag the divider to resize
them. Each view keeps its selection, folding and scroll position. Click a view
to make it the target for editor commands, search jumps and the status display.

Both views edit the same text and share the document undo history. Changes
appear in both immediately; Undo and Redo apply to the shared document. Save
continues to save that document. **Close split** returns to a single source
view. Splitting is local to this window; switching tabs remembers both views
for each document.

Splitting is available for ordinary editable source documents. WYSIWYG,
preview, hex, large section views and read-only special views keep their existing
presentations. Return to source to use the split again, or close it in View.

## Document outline and jump history

**View → Show document outline** or the list button opens the native outline.
Markdown lists headings; 4D lists constructors and class functions with line numbers,
including `get`/`set` accessors and supported modifiers. A 4D project method without
class functions appears under its filename. Comments, strings and SQL do not become
functions. This is not a full syntax check: incomplete or unrecognized headers are
omitted. Other code formats do not claim function analysis.

The arrows and **View → Previous Jump / Next Jump** move through outline jumps,
**Option-double-click → Go to Target**, and source jumps from local Markdown findings.
History belongs to the window and covers its open documents; other windows retain
their own histories. It holds up to 100 points. Ordinary scrolling and typing do not
create extra jump points.

After source edits, Fastra finds definitions or bounded line anchors again and only
jumps to a unique target. Changed, ambiguous, closed or replaced documents produce an
explanation; a failed jump does not move the history position. Closed documents are
not reopened automatically. Navigation does not edit or save document contents.
The existing target command opens network addresses externally only after your
explicit click; they do not become internal jump points.

New analyses and target resolution run in the background and discard superseded
results. Limits: 10 MiB of source, 200,000 lines and 10,000 outline entries. Re-finding
line anchors also uses at most 10 MiB / 200,000 lines; very long or ambiguous lines
cannot safely be found again after changes. Unchanged open documents do not need
this extra search.

## Writing Markdown

When you paste a recognizable Markdown table into an empty untitled tab with
automatic format selection, Fastra keeps the pasted text in source mode and
suggests `.md` when you save. Content copied from Fastra's WYSIWYG view retains
its real Markdown when pasted into an empty untitled tab or a Markdown source
tab; an empty tab detects Markdown immediately and uses your configured default
mode. Simple lists, isolated pipe characters and
tab-separated tables leave the format as plain text. You can choose `.md` in the
save dialog yourself. Fastra preserves the source text, and you can switch to
visual editing afterward. On Linux, Fastra also recognizes tables pasted with a
middle click. Saving a source document under a new Markdown name keeps it open
in source mode.

The **document outline** lists Markdown headings and jumps in the current editing
mode. A checkmark marks the current section. Code blocks and protected HTML do not
count as headings. The shared history is described under **Document outline and jump history**.

When you copy part of a list item, the formatted text stays inline when pasted.
Select the entire list paragraph to include the bullet or number.

**Editing tables:** In WYSIWYG mode, **Insert table…** creates empty cells and
places the cursor in the first cell. Click a cell and turn on **Table tools**.
Fastra remembers your choice and shows the tools in the existing toolbar while
the cursor is in a table. **Row** and **Column** offer insertion,
deletion and moving; alignment applies to the whole column. The header row and
last column are protected. **Tab / Shift-Tab** select the next or previous cell.
Tab in the last cell appends a data row. At the row or cell limit, a message
explains why no row can be added. Shift-Tab in the first cell leaves the table.

Cells support bold, italic, highlighting, code, links and line breaks.
“Plain Text” removes formatting within the selected cell.
Headings, lists, quotes and nested tables cannot be stored inside a Markdown
table cell; those buttons are disabled there, with a tooltip explaining the limit.

**Paste TSV…** opens an editable dialog prefilled with tab-separated clipboard
text. Pasting starts at the current cell, replaces destination cells and expands
the table as needed. Directly pasting multiline or tab-separated plain text into
a cell uses the same operation. Formatting syntax and formulas remain plain
text. Leading, repeated and trailing spaces survive saving and reopening.
Limits: 1,000 rows, 100 columns, 10,000 cells and 1 MiB of pasted text.
Exceeding a limit changes nothing. Use ⌘Z/⇧⌘Z to undo/redo structural changes.
Merged HTML cells and selections across multiple cells cannot be restructured;
Fastra explains the reason. The toolbar stays stable while you drag a selection.
Pasting a single line over the entire cell text does not add a line break.

**WYSIWYG:** On first opening a Markdown document, Fastra asks whether you want
to edit directly in the formatted view or use source text with a preview.
WYSIWYG hides Markdown syntax. The format toolbar works in both modes.
Formatting an existing block preserves its separating blank lines, for
example when numbering a list before a link definition. Formatting the last
block also preserves any line endings at the end of the document.
Typing, formatting and Undo happen directly in the document.
The blank area below a short text is part of the editor too: click there to
continue typing. Intentionally visible blank lines can also be converted directly into a heading, list or quote via keyboard shortcut or the toolbar.
When Markdown delimiters cannot express the selected formatting unambiguously,
Fastra uses allowed HTML tags in the source so that saving and reopening preserve
its appearance.
On Mac, Fastra checks the visible text, block types (headings, lists, quotes), inline formatting, and intentional
line breaks in the generated Markdown both one second after your last edit and
before saving from WYSIWYG. If a difference, no-op command, or editor issue occurs, your edits
stay in the open editor. Use the stethoscope button in the toolbar, the warning
banner, or **Markdown → WYSIWYG Diagnostic Log…** at any time to copy an
anonymized diagnostic without document content or save a full log for reporting.
Both reports count save warnings by cause since launch. A warning that stays
visible counts once. The counters stay on your device and reset at launch.
Use **Save Log…** on the banner to capture the state when the warning appeared.
The banner leaves your text visible. Close it to see the toolbar buttons again.
A save warning exports the diagnostic for the document you were saving.
**Save Anyway** writes the checked Markdown. The formatted view may look
different when you reopen it. You can then close the unchanged tab without another
prompt. If you make another visual edit, Fastra asks again when you close the tab.
**Cancel** keeps the edits in the editor.
Protected HTML and math content cannot be formatted in WYSIWYG mode. Fastra
explains this before making changes; edit these parts in the Markdown source.

On Linux, ordinary code blocks can also be edited with syntax colors in WYSIWYG mode. Mermaid remains protected and appears as a diagram. Invalid diagrams retain their code and show a message; edit their source in source mode.

**Return** starts a new paragraph with a small gap. **Shift-Return (⇧↩)** starts
a new line within the same paragraph, without extra paragraph spacing.
The **↵ button** beside the Bold and Italic formatting buttons inserts the same
line break; its tooltip also shows the keyboard shortcut.

A minus followed by a space starts a bulleted list. Return continues the list;
Return in an empty item ends it. Bold and italic inside headings are preserved
as Markdown formatting.

In WYSIWYG mode, **Tab** nests a list item one level deeper; **⇧Tab** moves it
back out. This also works with numbered lists and task lists. Outside lists and tables,
Tab inserts four nonbreaking spaces that retain their visible width after
saving; in code blocks, it inserts a tab character. **Markdown → Task list**
or the checkbox button in the format toolbar creates tasks with checkboxes.
Click a checkbox to change its state; ⌘Z undoes the change. Intentionally empty
list items survive copying and pasting.
Selected text also retains its formatting and links when copied or cut,
including its heading, quote, list or code-block context. Underline, superscript
and subscript remain as permitted HTML. Neighboring text is excluded; selected
cell text can be pasted with its inline formatting without an additional table.
Formatting containing nonbreaking spaces may appear as inline HTML in the source
so that its appearance survives saving and switching editing modes.
Cut (⌘X) also carries the sources of protected formulas and diagrams;
⌘Z restores the cut selection. Copied and cut images carry their own image
data and can be pasted after closing the source. A pending copy export also
remains available after switching tabs or closing the source. If a document
action such as Save or Close starts during the export, a pending Cut completes
as Copy; the selection remains in the document. In source mode, list commands preserve the
existing indentation and document line endings. Converting task lists to
bulleted or numbered lists removes the checkboxes.

The button to the right of the **Text/Hex switch** (⌃⇧⌘M) changes the view only
for the current document. Under **Settings → Markdown**,
“Edit Markdown in WYSIWYG mode” changes the default for further documents.

**Find in formatted text:** ⌘F or the magnifying glass in the Markdown toolbar
opens text search directly above the document. Return/⌘G and ⇧Return/⇧⌘G move to
the next or previous match; the arrow buttons do the same. “Aa” matches case.
Search finds visible text across bold/italic boundaries without changing Markdown
or undo history. Escape or × closes the bar. Search terms are kept separately for
each open document, only in memory.

**Source…** in this bar or **Find → Find and replace Markdown source…** (⌥⌘F)
opens the complete search for Markdown syntax, RegEx and replacements.
Jumping to a match in that search or a multi-file search first commits your latest
input and switches that document to source mode. This selects the exact match, including Markdown syntax.
The default for other documents stays the same.

Unchanged blocks retain their original source. Edited paragraphs are converted
back to valid Markdown, with literal special characters escaped. Formulas,
diagrams and HTML blocks remain protected elements: you can copy them or remove
them as a whole, while their internal structure is not visually editable.
Incomplete Markdown can also be opened and edited.

**Save As:** When moving to a different folder, Fastra copies only local images
actually used by this document into the destination's `images` folder. Other
images, unused reference definitions and code examples are left out. A missing
required image cancels the save with an explanation. Existing destination images
are never overwritten.

For Markdown tabs, a **format toolbar** appears above the editor; the
same commands live in the “Markdown” menu and the right-click menu. They
act as normal, ⌘Z-undoable text edits on the selection or the cursor
line: bold (⌘B), italic (⌘I), highlight (⇧⌘H), code (⇧⌘K), heading 1–3
(⌘⌥1–3), back to
plain text (⌘⌥0), bulleted list (⇧⌘8), numbered list (⇧⌘7), quote
(⇧⌘9), link (⌘K), and “Insert table…” (⌥⇧⌘T; a small dialog: columns, header
yes/no). In WYSIWYG mode, **Plain Text** (⌘⌥0) with no selection converts the
current block back to a paragraph and ends active typing formatting without
clearing earlier formatting in the paragraph; with a selection, it removes inline
formatting only on the selected range. **Link** (⌘K) without a selection inserts
the entered URL directly as visible link text.

The toolbar's **Hard Line Break** (⌥⌘↩, and in WYSIWYG mode also ⇧↩, ⌥↩ or
⌥⇧↩) command inserts two ordinary spaces followed by a line break — in source
mode at the end of the selection, and in WYSIWYG at the caret or replacing an
active selection. Repeating a hard break in WYSIWYG body prose inserts a clean
two-space visible blank line (`  `) instead of `<br><br>`. In source mode, the
underlying Markdown stays clean, HTML-free, and undoable with ⌘Z.

**Paste Formatted as Markdown** (⇧⌘V) converts HTML or RTF content from
browsers and office apps through the separately installed `md-clip` tool.
Fastra binds the window, tab, editor and selection when conversion starts. If
you switch targets or edit the content while it runs, Fastra stops safely and
does not insert into another document.

Raster images with a resolution above 72 dpi use their logical size in preview
and WYSIWYG; a 144 dpi Retina image appears at half its pixel width. The image
file and Markdown source remain unchanged. Explicit HTML image sizes take precedence.

**Copy images:** Copying from the preview or WYSIWYG supplies local images
to other apps as embedded HTML data and RTFD image attachments. Image data
is added in the background, with limits of 32 MiB per image and 64 MiB for
the entire copy. Unreadable or oversized images retain their alt text.
A clipboard change prevents the delayed export from overwriting new content.
Within Fastra, the Markdown copy with its image references remains available.

**Inserting images:** Pasting an image (⌘V) or dragging an image file stores
it in the `images` subfolder and links it in the document. Copies receive short
names (`1.png` through `9.png`, then `a.png`, and so on). Original files remain
unchanged; their names are not retained for new copies. Clipboard PNG/JPEG/GIF
retain their format; other formats become PNG. Files are copied unchanged.
Every insertion creates its own copy with a free number, even for identical
image data. Save new documents before
inserting images (⌘S).

When you paste Fastra Markdown, Fastra uses only the local image data included
in the clipboard package. If that data is missing or invalid, Fastra cancels
the paste without reading the original image files.

Each file extension has 9,999 available image names. If all are in use or
reserved for Undo, Fastra explains the limit and inserts no link. Existing
images are preserved.
On Linux, a failed insertion may show a recovery location. Inspect that path
and keep any files found there.

Click an image in WYSIWYG mode to select it. Use the Delete key or
**Right-click → Delete** to remove it; ⌘Z restores it. For previously saved
images, the file is removed only on the next save so the saved document remains
valid. Images used by other Markdown files in the same folder or other open
documents are preserved. Files outside the immediate `images` folder are not
removed automatically.

On Linux, Fastra reports denied write access when an image file stays in the `images` folder after Undo. Fix the permissions and open Image Recovery Files from the image menu to retry.

On macOS, Rename in the Files sidebar waits for image actions to finish.
Renaming a Markdown file in the same folder with the same extension keeps
Undo and Redo available in the visual editor.

Removed Undo images are held in memory.
Image bytes and metadata such as Finder tags, access permissions including
macOS access control lists (ACLs), owner and group share
a 512 MiB limit across all windows. When space runs out, the oldest
affected document history is discarded completely. An image action larger than
the limit loses its history immediately. Closing or quitting releases the
retained Undo images.
If the metadata cannot be restored, the image file is preserved.
If Fastra cannot create a file in the images folder to check whether it can
restore the image, Undo reports the reason, such as denied write access.

⌘Z after an unsaved insertion also removes the newly created image file; Redo
restores both while the history is available.
If a required image stayed on disk, Redo uses the current file at the same path. If the file is missing, Fastra shows its path and waits for the file before redoing the change. The original source file is no
longer needed. The number stays reserved until the undo step is discarded. Save As copies only images still
used. Save As to a different folder starts a new Markdown Undo history so old
relative image paths cannot enter the new document. Markdown and `images` can be
copied, renamed and moved together.

**Markdown → Clean up images folder…** previews unused files in the immediate
`images` folder before deleting them. Save the document first. Other Markdown
files in the same folder, open documents and active image undo steps protect
their files. Subfolders and symbolic links are left untouched. Fastra checks
the preview again after confirmation. If the candidate files have changed, Fastra
deletes nothing and asks you to open “Clean up images folder” again.
Image and download references count even
when the preview does not display them. Unsupported file formats are preserved.
CSS, alternative HTML image sources and templates conservatively protect all
files in the affected images folder.
On a partial failure, Fastra reports paths already removed, restored to their
original location or preserved, together with the cause. Files may remain in a
private working folder. After an incomplete Undo, Fastra retains the required
image data for Redo during the session. Restarting does not rebuild an Undo
history from preserved files.
Error messages retain the cause and paths recorded when the image operation
finished, even if another cleanup runs afterward.
A later confirmed image reference ends cleanup that was rejected solely because
open references changed without an outdated cancellation warning. Earlier real
file failures and partial progress remain visible until their resolution is
verified. Paths reported as preserved earlier have not been checked again;
Fastra does not automatically search for or clean up such detached remnants.

If the check of open documents cannot reach a stable completion, Undo still
finishes in source-text and WYSIWYG modes. Target images already restored remain
with their matching text. Fastra warns that remaining image files were not
cleaned up further. Image data needed for Redo remains available during the session.

After such a completed visual Undo, a successful Redo does not repeat the
resolved reference-check cancellation. Real file failures and unresolved
remaining paths continue to be reported.

Fastra publishes an image file only after the copy is complete and never
overwrites a file created concurrently. If the real `images` folder is
replaced with a symbolic link while copying, the operation stops and writes
nothing to the link target.

The operation reports success only after synchronizing the file and the
required directory entries. If completion fails after publication, a complete
image copy may remain. The error message lists its path; no new image link is
inserted. A failed Redo leaves the text unchanged and can be retried. Empty
`images` folders remain after Undo or an error.

### HTML in the Preview

Markdown files often contain some HTML — most commonly a centered image at the
top of a README. The preview shows a deliberately small selection of it:
paragraphs, text emphasis, lists, tables, links, images, and
`<details>`/`<summary>`.

Everything else is silently left out, including `<script>`, `<style>`,
`<iframe>`, and `<svg>`, as well as all event attributes and the `style`,
`class`, and `id` attributes. A foreign file therefore cannot execute anything
in the preview, cannot load anything, and cannot lay itself over the display.
If any detail of an HTML section does not fit this narrow grammar, the whole
section is dropped — visibly too little beats unnoticed too much.

Images from such HTML sections are treated like Markdown images: local files
appear, remote addresses are not loaded. Opening a Markdown file still produces
no network traffic.

## Converting Documents to Markdown

When the separately installed **Poor Man's Text** tool is present, Fastra can
convert whole documents to Markdown. Every recognized format — such as DOCX,
ODT, RTF, PDF, spreadsheets, presentations, images and email — prompts before
opening: **Convert to Markdown**, **Open as Source Text**, or **Cancel**. This works
from the Open dialog, Finder, drag and drop, the welcome screen, recent files,
the project sidebar and opening current files from Git views. **Cancel** opens
and changes nothing. The conversion command remains available in the **File**
menu, the project sidebar's context menu and above the opened original.

For the prompt to appear, `poormans-text --formats --json` must provide the
format catalog. RTF and RTFD conversion requires Pandoc with support for
`--sandbox`.

Only one conversion runs across the app at a time. A second window keeps its
own offer visible, explains that another conversion is active, and disables
the action until that conversion finishes.

During conversion, the bar shows the current phase and, when the tool knows
them, page, sheet or other counts. **Cancel** stops the current conversion.
Fastra waits for the tool to exit, removes its working folder and imports no
output. The source remains unchanged. Older tool versions without progress
reports still show the ongoing conversion and can also be cancelled.

Document packages such as `.rtfd` and MBOX are folders on disk. When opening
them, including from the project sidebar, Fastra offers conversion or **Open as
Folder**. A format may support both files and packages; the installed tool's
catalog determines which are recognized.

**Where the result goes:** usually right next to the original. If Fastra can’t
save there, for example with an Apple Mail attachment, **Save Markdown As …**
prompts you to choose a folder for the Markdown and images. **Cancel** saves
nothing. A text-only result is saved as `Name.md`. If images were extracted as
well, the result is a folder `Name` containing `Name.md` and an `images`
subfolder. If that name is already taken —
for example because `Report.rtf` and `Report.docx` sit side by side — Fastra
falls back to `Report-2`. Existing files are never overwritten, and the original
document stays unchanged.

Collections such as MBOX and ENEX keep their complete output folder, including
the index, individual documents and attachments. Fastra opens the index reported
by the tool (such as `index.md`), preserving its relative links.

The conversion is deliberately lossy: Markdown can keep structure, links, simple
emphasis, lists, and images, but not every font and no layout. When the tool
reports such losses, they appear in the bar above the editor afterwards.

**Which formats are offered** is something Fastra asks Poor Man's Text at
launch, remembering the answer for five minutes. If the tool later supports more
formats, Fastra uses them without an update of its own — if you just updated it
and do not want to wait, restart Fastra. When the tool itself is missing,
nothing is offered. When it is installed but a helper it needs (usually Pandoc)
is missing, Fastra says so: the bar above the editor — or the opening
prompt — explains what is missing. You can install Pandoc in Terminal with
`brew install pandoc`, then restart Fastra.

## Languages and Syntax Colors

Fastra detects the language from the file extension, and for files
without one, from the content. Content detection reads no more than the first
64 KiB of UTF-8. The language chip in the footer opens the language menu: a
manual choice always beats the automatics; “Automatic” returns to them.

Fastra remembers a manual choice **per file**. The next time you open that
file it comes back in the same format — which matters most for files without
an extension, where the automatics have nothing to go on. “Automatic” drops
the remembered entry again. Renaming and “Save As” carry the entry over to
the new path.

The choice also drives the Markdown features: set a file to **Markdown** and
the preview opens along with the format toolbar; switch to another format and
the preview closes again.

## Editor options and invisible characters

The **gear at the top left** opens the editor options, bringing together Soft
Wrap, wrapping target, indentation, tab width, line numbers, minimap and page
guide. Labels identify the scope: wrapping and indentation still apply per
format; minimap and page guide apply across all windows.

**Show invisibles** is also available in **View**. Spaces appear as dots, tabs
as arrows, and line endings as break symbols. Each category can be selected
independently in the popover. Switching the main toggle off and on preserves
that selection. Invisibles and line numbers apply to the current open document;
they change neither its content nor its modified state. For Markdown, these
options are available in source mode rather than the formatted view.
Editor options are disabled in Git views and read-only previous versions.
Numbering a single nested list item in WYSIWYG preserves the original
Markdown markers of the remaining bullet points.
Markdown lists use compact line spacing in preview and WYSIWYG; ordinary
paragraphs and deliberately visible blank lines remain separated.

## Soft Wrap

The compact **Soft Wrap control** sits in the footer next to the language
chip. It visibly shows **On** or **Off**; clicking the main control toggles
it immediately. The separate arrow and a right-click open the same options.
**View → Soft Wrap** (⇧⌘L) toggles the same value. This document command is unavailable while Help or Settings is in front.

Soft Wrap is stored **per effective document format** and applies
application-wide to every open and later-opened document of that format.
A manual language choice therefore also selects the format profile. In the
options menu, “Reset … to Factory Default” removes only the custom override
for the current format.

The available **wrap targets** are the window width, the page guide, and a
fixed column. Fixed-width presets are 72, 80, 100, and 120; a custom value
can be entered from column 20 through 500. Choosing a target also turns
Soft Wrap on. If the window is narrower than the chosen target, wrapping
falls back to the window edge.

The **page guide** can be shown independently through the Soft Wrap options,
**View → Show Page Guide**, or **Settings → Editor**. Its app-wide column
is configured there as well and defaults to 80. Fastra prefers word
boundaries when wrapping. A single long word falls back to character
boundaries without splitting a Unicode character.

The factory default is on for **Plain Text, JSON, Markdown, HTML, and XML**. It
is off for **4D, CSV, and other code/configuration formats**. A `.txt` file
without a saved custom override therefore opens with Soft Wrap at the window
edge. This remains true when JSON is remembered as its format. Even a
multi-megabyte document containing one logical line can be opened, scrolled,
and edited with Soft Wrap; Fastra keeps editor views only for the visible
portion. There is no automatic suspension or lockout. With Soft Wrap off, long
lines remain reachable through the horizontal scroll bar.
Toggling it changes neither text nor selection, undo history, or the saved
file. The topmost displayed text line remains steadily anchored in place.

**Indent wrapped lines** aligns continuation lines **Flush left**,
**Match first line** (factory default), or **One level deeper**. The additional
level uses the tab width for a tab profile or the number of spaces defined in
the indentation profile. The choice is stored per format and does not enable Soft Wrap. It
changes neither the text nor saved line breaks. The minimap shows the same
wrapped fragments. Comparisons retain their own simple wrapping; these options
do not apply there.

## Indentation

The same options menu carries the format's **indentation profile**: the Tab
key inserts either a **tab** or **2, 3, 4, or 8 spaces**, and the **tab
width** controls how wide a tab character is displayed. The factory default
is four spaces with a tab width of four. Like Soft Wrap, this profile is
stored **per document format**, applies immediately to all open documents,
and survives restarts; “Reset … to factory default” removes it as well.

The same profile drives **Shift Right/Shift Left** (Text menu and right
click), **Detab/Entab**, and the automatic indentation after Return.
Changing the profile **never** reformats existing text automatically — it
takes effect with the next keystroke or command.

**Edit → Paste and Match Indentation** (⌥⇧⌘V) inserts the clipboard text so
it sits on the target line's indentation: the block's common base
indentation is removed, the relative nesting is preserved, and the result
is expressed in the active profile's tabs or spaces. If the target line is
empty, the most recent non-empty line above it counts. Blank lines in the
block stay blank, the document's line-ending style is preserved, and the
whole insertion is a single undo action. With an active column or
multi-range selection the command visibly explains that it does not apply
there.

## Column Selection

**Option-drag** selects the same column range across multiple **logical text
lines**. This also works with Soft Wrap: a long line remains exactly one
rectangle row even when it is displayed as several wrapped fragments. Short
and empty lines, tabs, CRLF, and composed Unicode characters are not split
artificially.

**Copy, cut, delete, typing, and normal paste** operate on every part. One
clipboard line fills every rectangle row; multiple clipboard lines are
distributed in order. If the clipboard has fewer lines, the remaining
rectangle parts are cleared. Extra lines continue below the rectangle. Each
multi-part edit is fully undone with one ⌘Z.

**Edit → Paste Column** (`⌃⌘V`) is also available in the right-click menu.
It pastes clipboard lines vertically at the rectangle's left edge or, without
a rectangle, at the cursor. Short target lines are padded to the target
column; whole tab stops use tabs when the active indentation profile uses
tabs, with any remainder kept as spaces.

**Select Column Up/Down** (`⌃⇧↑/↓`) grows or shrinks a rectangle by one
logical line. Character operations such as case, quote, and Unicode
transformations process every rectangle part independently. Commands that
operate on whole lines or may create line breaks are disabled during a
column selection and explain why, so nothing outside the visible rectangle
is changed.

## 4D Support

`.4dm` methods are rendered with a dedicated 4D color scheme (commands,
keywords, variables, comments like in the 4D editor). In an open project,
Fastra also recognizes methods in `Project/Sources/Methods` case-insensitively
and highlights them distinctly from process variables. Shared component
methods are orange and bold, so they remain distinct from project methods and
ordinary commands after accepting a typeahead suggestion; `[Table:1]` remains
a table. Via the language menu, 4D can also be enabled manually for other files.
`.4DProject`/`.4DForm` are real JSON files, `.4DCatalog`/`.4DSettings`
real XML — they open with JSON or XML rendering.

**Completion:** In `.4dm` methods, Fastra suggests commands (with their
syntax signature), the open project's methods, shared methods of the
project's components (labeled with the component name), and constants
after two typed characters — Esc or ⌃Space also opens
the list manually, ↑/↓ select, Return/Tab accepts, Esc closes. The
names, signatures, and command numbers come from the official 4D
documentation (CC BY 4.0, © 4D SAS — see the third-party notices).

On Linux, **Fastra menu → Tools → 4D completion …** also opens the list in
the active 4D source editor.

**Parameter help:** When the cursor is inside the parentheses of a project
method call, a small panel below the line shows the method's signature —
the parameter the cursor is currently in is highlighted, and the method's
header comment appears underneath. The opening parenthesis is enough; with
a closing parenthesis the help applies anywhere in between. Fastra reads
the method's `.4dm` file directly: both
`#DECLARE($name : Type; …)->$result : Type` and classic
`C_TEXT($1;$2;…)` declarations (only `$N` are parameters, `$0` is the
return value). For built-in 4D commands the signature comes from the
bundled command list. Nested calls follow the cursor: inside the inner
method's parentheses its signature applies, behind them the outer one again.
In the split source editor, parameter help follows the active pane.

**Components:** Fastra also knows the shared methods of the components
under `Components/` — from unpacked `.4dbase` folders as well as from
`.4DZ` archives, which do not need to be extracted for this. For compiled
components without source code, Fastra uses the bundled method
documentation as the signature source; if that is missing too, the method
only appears in the typeahead, without invented parameters (the panel then
shows `(…)`). If a project method has the same name as a component
method, the project method wins in both typeahead and highlighting.

**Checking `.4DForm`:** “Text → Check Document” additionally validates
form files against the bundled form schema (MIT-licensed, by Mathieu
Ferry) and jumps to the offending spot including its JSON path.

**Export transformation:** The **Text** menu strips token suffixes of
canonical 4D exports (`ALERT:C41` → `ALERT`, also `:Knn:mm`) or re-adds
command tokens. No public source lists constant numbers — “Add command
tokens” therefore honestly leaves constants unchanged.

**Structure hints:** “Text → Check Document” inspects `.4dm` methods
heuristically for block balance (`If/End if`, `For each/End for each`,
`Case of/End case`, `Repeat/Until`, `While/End while`, `Function`
blocks) plus bracket, string, and comment balance, and jumps to the
spot. Honestly put: a heuristic, not a compiler replacement — tool4d
checks authoritatively (next section).

## 4D and tool4d

**Format 4D code.** On macOS, choose **Text → Format 4D Code…**. On Linux,
choose **Tools → 4D tools (tool4d)… → Format 4D code …**. The method must
be saved and belong to the open 4D project. If only the method is open,
use **Choose project …** in the Linux tool and select the folder containing
`Project`. The method stays open. Start the query once the project tree
is ready. The buffer and the proposal can
each be up to 1 MiB in UTF-8. Fastra adopts indentation and spacing at
unambiguous code boundaries such as assignments. It preserves tokens,
strings, comment text, SQL blocks, and line endings. **Apply** changes
the checked buffer as one undo step. Create a fresh preview if the buffer
or the saved file changes. If tool4d returns no proposal on Linux, check
the extracted project for AppleDouble companion files (`._…`).

Fastra can check 4D code for syntax diagnostics with **tool4d**, 4D’s
lightweight headless runtime. According to 4D it is free and requires no
license. Fastra deliberately does not bundle it, downloads nothing, and
starts no installation.

**Getting tool4d** — one source is enough:

- **4D download page:** <https://product-download.4d.com> — download and
  unpack the “tool4d” package matching your 4D version.
- **VS Code extension “4D-Analyzer”** (publisher “4D”): downloads tool4d
  automatically; on the Mac it lives under
  `~/Library/Application Support/Code/User/globalStorage/4D.4d-analyzer/tool4d/…/tool4d.app`.

**Help → Find tool4d…** checks these known locations (plus PATH and the
Applications folders), shows the location and version, and remembers the
path. In the Applications folders any bundle whose name starts with
"tool4d" counts — versioned downloads such as `tool4d_v21_nightly_….app`
do not need to be renamed. If several are present, Fastra picks the
highest version.

**Your own tool4d path:** Settings under “4D” lets you enter the executable
directly; `~` is allowed. Only an empty field means “Fastra searches by
itself”. If an entered path points nowhere, at a folder, or at something not
executable, the field says so right away — Fastra does not silently fall back
to some other installation it happens to find.

**Check Document:** When a saved `.4dm` method belongs to an open 4D project
and tool4d is available, **Text → Check Document** starts a short local LSP
check. Fastra listens only on `127.0.0.1`, tool4d connects to it, and both
connection and process are closed after the result. When tool4d supplies a
non-`null` diagnostic report, errors include line and column and you can jump
to the first one. Connection setup and initialization also have a timeout;
if tool4d does not respond in time, Fastra ends the check with an explanation.
A `null` report is an explicit "no usable result", never a
clean check. A safe-project probe with tool4d 21.1 verified a full diagnostic
report and shutdown; an earlier `null` was the macOS `/tmp` alias, so Fastra
canonicalizes document and workspace URIs. Without tool4d or a matching
project, the explicitly heuristic structure hints remain available; they are
not a compiler replacement.

**Check Saved 4D Project** is in the **Text** menu on Mac and under
**Tools → 4D tools (tool4d)** on Linux. It checks saved methods and queries
with components installed inside the project. Findings are grouped by file
and open the checked source location. If the file changed or its editor has
unsaved changes, Fastra asks you to run the check again. The limits are 2,000
sources, 1 MiB per file, 64 MiB of inputs, and 200 findings. Missing
reports and reached limits are shown explicitly.

**Manual headless check:** tool4d works per project (always the
`.4DProject` file, never a single method). The most reliable full check
runs in compiled mode:

```
…/tool4d.app/Contents/MacOS/tool4d \
  --project "Path/to/Project/Project/MyProject.4DProject" \
  --opening-mode=compiled --dataless --skip-onstartup
```

Errors appear on the console; a non-zero exit code means problems.

## 4D Macros

For `.4dm` files, Fastra offers the macros of the 4D method editor (the
“Macros” menu). It finds every “Macros v2” XML file that 4D itself would
load, relative to the 4D project of the open file:

- in the project's components (`Components/….4dbase/Macros v2`, from 4D v21
  `….4dbase/Contents/Macros v2`, plus packages linked via
  `Project/Sources/dependencies.json`; Fastra reads at most 8 MiB from this
  dependency list),
- per user under `~/Library/Application Support/4D/Macros v2`,
- in the installed 4D.app itself (language-specific `Macros.xml`; with
  several versions the highest wins).

**Text macros** (such as `If`/`While` or your own insertion macros) are
applied by Fastra directly: placeholders like `<method_name/>`,
`<selection/>`, date/time and user are substituted, `<caret/>` positions the
cursor. The insertion is a normal, undoable step. Fastra supports date formats
0–8 and time formats 0–6 from the 4D macro definition; an unknown format
number or placeholder tag is explained instead of being silently substituted
differently. A menu item's tooltip identifies its source (component, user
macro folder, or 4D version), so identically named macros remain distinguishable.

Fastra reads at most 8 MiB from each macro XML file and examines at most 4,096
directory entries per catalog pass. It accepts at most 4,096
macros, 4 Mi (4,194,304) UTF-16 text units, and 131,072 stored parts such as literals
or placeholders per source. The complete catalog is limited to 256 sources,
8,192 macros, 8 Mi (8,388,608) UTF-16 text units, and 262,144 parts; a source outside
those limits is not added to the menu. When switching between method folders
in the same project, Fastra reuses unchanged sources from a file-fingerprint
cache instead of parsing their XML again. The cache retains at most eight
catalogs and 16 Mi (16,777,216) weighted units in total; every macro and part counts in
addition to its text. Standalone files share the same global macro sources
within it.

**The completion family** (`MAO_MethodeKomplettierenNeu` and its variants)
runs headless through tool4d against an engine project providing the
`MacroRun` startup method; its folder is set in Settings under “4D”. The
result always appears as a diff preview first; “Apply” is a single undo step
and only takes effect while the document still matches the previewed state
exactly. Editing the content or closing the tab or window cancels retokenizing
and diff construction; the macro command becomes available again immediately.
Token suffixes (`:C41`, `:K5:70`) are preserved: Fastra detokenizes
before the run and restores the suffixes from the original. `00_DM_Info` and
`Compiler_*` methods are deliberately excluded from completion.

**Shortcuts:** A `/x` suffix in a macro name (such as “… /#”) becomes ⌘#.
An existing application menu command always wins — including commands on ⇧⌘,
because Fastra also accepts a macro shortcut while Shift is held. Among the
reserved keys are therefore ⇧⌘L (“Soft Wrap”) and ⇧⌘M (“Show Markdown Preview
on the Right”); a macro using `/l` or `/m` shows no shortcut and remains
available through the menu, and so does any other macro whose key a menu
command already holds. The same rule applies after the first macro when
several sources assign the same key;
only the first one loaded keeps it. A macro shortcut also counts as handled
only when the macro actually starts or inserts text.

**Limits:** Macros that need the clipboard, editor selection through 4D
methods, or the host project (such as the FileMerge and sort macros) only
run inside the real 4D method editor. Fastra lists them in the menu and
explains on invocation why they cannot run here. The same applies to a macro
containing a placeholder tag Fastra does not know: it would otherwise
silently insert incomplete text.

## XPath Bar

For XML-like documents, ⇧⌘X shows the XPath bar: type an XPath query,
Fastra counts the matches and jumps to them in the document as you
navigate. With incomplete or invalid XML, navigation waits for the document to
become valid again so stale source positions cannot trigger a jump.

## Project and Sidebar

Without an open folder or repository there is no sidebar — not on the
welcome screen and not with further tabs. It appears as soon as a project is
open; the toggle in the window chrome and “Show Sidebar” then hide or show
it per window without rebuilding the file tree. Newly opened windows inherit
the setting of the last used window.

When you open a single file, the sidebar automatically shows the
matching folder — if the file lives in a Git repository, its root
folder. With tabs from different Git repositories, this context always follows the
active file tab, including after closing the previously active tab; deeply
nested and untracked files do not change that rule. The sidebar header shows
the project name (tooltip: full path);
**⌘-click the name** for a menu of neighboring folders to switch
projects quickly, and the right-click menu offers “Show in Finder” and
“Copy Path”. The latter copies the complete POSIX path, including the file name,
to the clipboard. **⌘-click a document tab** shows the file’s macOS path menu. The
file tree can create, rename, and trash files and folders.
It can also duplicate an item. The copy gets “copy” and, when needed, a running
number before its extension. Fastra opens a copied file automatically while the
original window is open and you stay in the same tab and project. After switching
tabs or projects, the copy is available in the original folder. A saved tab's
right-click menu contains the same file actions; options that need a file
stay disabled on an unsaved tab. On wide windows, the sidebar can be expanded
to 760 points so long paths remain readable.

**Filtering files:** The compact filter field in the project sidebar
filters live by file name (substring, case-insensitive — deliberately
no fuzzy matching); a wider sidebar gives it more room. Matches appear
with their parent folders expanded; everything else is hidden, and the
counter above the tree shows “N of M files”. Escape or the X
clears the filter and restores the previous expansion state. The filter
only searches names — for contents, use “Search in Project or Folders…” (⇧⌘F, also
offered as a link when the filter finds nothing).

**Show Hidden Files** includes files such as `.gitignore` and hidden folders
such as `.git` in the current window. The file filter follows the setting.
The shortcut is Shift-Command-period on Mac and Ctrl+H on Linux.

**Git colors in the file tree:** In Git repositories, unmodified tracked files
and folders use primary text color, while files and folders matched by
`.gitignore` (including expanded subfolders and `.git`) appear in muted gray.
Modified, untracked, added, deleted, and conflicted files keep Fastra’s Git
colors with their badge on the right; containing folders adopt the highest-priority
Git color of their descendants with a matching dot on the right. In projects
without Git, all entries stay in primary text color.

On Linux, if the full tree exceeds its loading limit, Fastra shows the
root level and loads more folders as you expand them. The filter covers
loaded paths. If the root or opening a folder exceeds the tree limit,
Fastra shows up to 250 entries per page. Use the arrows to change pages or go to the
parent folder. The filter covers all names in the folder being shown,
including later pages. Project search remains bound to the project root.
The paged view can check up to 20,000 entries, 4 MiB of file names and
two seconds per folder. Fastra reports an incomplete scan.

On Linux, the project sidebar counts regular files in the scanned tree when
the filter is active. If the scan is incomplete, the counter labels them as
scanned files. Clearing the filter hides the count.

Switching between the sidebar tabs is not a fresh start: the filter text
and its match list, the expanded commits in the graph and each list's
scroll position are all back in place when you switch back.

## Commit Review

An agent can create a local JSON package with findings tied to a specific
commit. Open it from **File → Open Commit Review…** on Mac or
**Tools → Open Commit Review …** on Linux. **Back** and **Next** highlight
each finding on its recorded old or new side. Use the file picker to examine
the other changes in the same commit comparison. The selected parent and
commit still define the comparison after the branch advances.

Version 1 uses the specified local checkout and already available Git objects.
Fastra checks up to 12 findings, eight bound file pairs and 128 changed files
per commit comparison. Each version may contain up to 256 KiB of UTF-8 and
8,192 logical lines, with up to 2 MiB across the bound versions. Missing
objects, mismatched checksums and invalid highlights are shown as errors.
Reopen the package after restarting to start at the first finding.

## Git

In the **Git** menu, **Show History** and **Show Changes (Diff)** become
available when Fastra recognises a Git repository in the active window.
This includes a newly initialised repository before its first commit.

If the project is a Git repository (and `git` is installed), the sidebar
additionally shows the **Changes** and **Graph** tabs. The Changes tab carries
a small number: the count of files with changes (each file counted once,
staged or not). That keeps it visible even while the Files or Graph tab is
open. In detail:

- Branch area in two rows: branch switching and the separate ahead/behind
  counts for every remote on top, the action buttons below (history, diff,
  Git actions, fetch, pull, refresh). Every button explains itself with a
  tooltip — even while it is disabled during a running Git operation. In
  the graph, shape and colour distinguish local branches from remote
  branches, and each remote keeps its colour. When a second working tree of the
  same repository (`git worktree`) already has a branch checked out, the picker
  says so next to its name: Git allows the same branch in only one place at a
  time. Fastra then offers to open that working tree as a project — the state
  you are looking for is already there. If the folder has been deleted in the
  meantime and Git does not know yet, Fastra says so as well and names the way
  forward: deregister the stale entry with `git worktree prune`, and the branch
  is free again.
- **Fetch and pull:** The buttons open a remote chooser. Fetch retrieves one
  selected remote or every configured remote. Pull also shows the remote branch
  to integrate into the current local branch; upstream configuration stays
  unchanged. “Fetch all, then choose a pull source” first refreshes every remote,
  then lets you select one source. The pull strategy (rebase, merge,
  fast-forward-only) still follows the settings. “?” in a remote comparison means
  it has not been fetched successfully in this session; “!” marks a failed fetch.
  Arrows then still show the last locally known state. The tooltip gives the age
  of the last success, and fetch feedback names the retrieved remotes.
- **Changes:** stage/unstage files, discard, and commit right from the
  sidebar. Enter a message above **Commit**. If the field is empty or contains
  only whitespace, Fastra displays a reminder and moves the cursor to the
  field. The staged files stay unchanged.
  After a local commit, the Commit button becomes a Push button:
  every locally configured remote gets its own fully clickable surface with
  its name and effective push address; two targets sit side by side at regular
  widths. While the push runs, a spinning indicator turns inside the card;
  after success it shows a green checkmark for two seconds, and errors appear
  as a dialog with the real Git message.
  Fastra explicitly pushes only to the clicked target and always leaves
  upstream configuration unchanged, including when the branch has no upstream.
  Push and pull run asynchronously.
  Before pushing, Fastra fetches the remote state and shows the address, target
  ref, source commit, and the local and missing commits. If that basis changes
  before execution, nothing is transferred. Divergence and rejected
  non-fast-forward pushes get an explanation; force-with-lease remains a
  separately confirmed follow-up. The standalone force-push command in the
  graph also shows the effective address and binds execution to that confirmed
  state. Multiple effective push addresses for the
  same remote or Git
  rules that rewrite addresses through `insteadOf`/`pushInsteadOf` are
  ambiguous and stop with an explanation. If only one remote cannot be read,
  the other push targets remain available and the actual Git message appears
  as a warning.
- **Several files at once:** in the file list, a click selects one row and
  shows its diff as a temporary preview, ⇧-click selects the range up to
  it, and ⌘-click adds or removes
  individual rows. Selected rows have a colored background. An action on a
  selected row — discard, stage, or unstage, via button or context menu —
  then applies to the whole selection; the context menu states the count.
  Discarding asks once for all affected files, and the prompt explicitly
  says how many of them are untracked files (those get deleted). When Git
  reports a whole untracked folder as one row, Fastra does not delete it
  recursively, so ignored files inside remain untouched.
- **Add File to .gitignore:** Right-click an untracked file in the
  **Changes** tab. The command adds its exact path to the repository
  root’s `.gitignore`. It applies to the clicked file even when several
  rows are selected.
- **List or folder tree:** the folder button in the first section header
  switches between the compact flat list and an expandable tree. The tree uses
  the same folder symbols and disclosure controls as the Files tab. Fastra
  remembers the choice for the next launch.
- **Quick change review:** a single click shows the row’s diff in an italic
  temporary preview tab; the next single click replaces it. A double click
  opens the file itself as a permanent tab, taking the place of the diff
  preview. The first edit also makes a preview tab permanent. “Open File” and
  “Show Changes (Diff)” in the context menu each open a permanent tab. Deleted
  files are struck through in the list; a double click opens their previous
  Git version in a read-only editor. A red tab title and lock show the state,
  and an edit attempt explains it right at the insertion point. Closing or
  switching the project ends an ongoing Git preview with a notice. Completed
  previews remain readable when the project is closed.
- **Bulk buttons in the “CHANGES” section header:** open a combined diff of
  all open changes in the two-column view, discard all changes, stage
  everything. The “STAGED” header has the button that unstages everything.
  Section headers stay pinned while you scroll, so the title and the buttons
  remain reachable with many files; in a narrow sidebar the title is
  truncated first, never a button.
- **Graph:** the commit graph with branches and merges. Click a commit to
  expand it. Its author, relative time, date and time, full subject,
  change statistics and short hash appear directly below the commit row,
  followed by its files. Double-click to open the commit diff.
- **History of a single file:** right-click a file in the Files tab (or
  its document tab) → “Show Git History”. Fastra switches to the Graph
  tab and shows only that file's commits, listed vertically instead of as
  a branch picture — a history filtered to one file leaves out the
  commits in between, so branches drawn there would be invented. Renames
  are followed (`git log --follow`), so the history reaches back past the
  old file name. The header names the file and the commit count; “Full
  History” returns to the whole project. Click and double-click on a
  commit row behave as in the full graph.
- History (`git log`) and diffs open as read-only tabs; clicking a
  commit hash shows its details.
- **Open the current file from history:** right-click a file row under an
  expanded commit → “Open File”. This opens today's file in the normal editor.
  The menu also provides the file tree actions and appears only for files
  that still exist. A normal click continues to open the historical diff.
- Git diffs use the same two-column view as **Compare Files** —
  including the differences list at the bottom and ⌥↑/⌥↓ navigation
  (⌥⌘[/⌥⌘] still work). Both columns always have the same width; lines
  longer than one column wrap inside their column so nothing is cut off.
- Merge conflicts get a dedicated bar with safe resolution steps.

Fastra remains a thin frontend over the installed `git` — destructive
operations require a visible confirmation.

## Encoding and Line Endings

Cursor position and statistics stay on one line. When space is limited,
the tooltip shows the complete values. Statistics count characters, words
and lines; with a selection they refer to the selected text.

In narrow windows, scroll horizontally through the file details on the left of the footer. The view controls stay visible on the right.

On Mac, Fastra hides the Markdown preview first and then the project sidebar when space is tight. Both return when the window is wide enough.

The footer shows the encoding and line ending of the active tab:

- **Encoding chip:** “Reopen with encoding” reloads the file from disk
  with a different encoding. If there are unsaved changes, the confirmation
  applies only to the file named in the dialog. Return and Escape cancel
  and keep the draft. Choose “Reload” to discard it.
- **Line-ending chip:** choose LF, CRLF, or CR — the change takes
  effect on the next save.

An ordinary save preserves mixed line endings unchanged. Only a changed
line-ending choice converts them on the next save. The converted text then
appears in both source views and has a shared undo step.

UTF-32 files with a BOM are recognized in both byte orders. If the contents
do not match the BOM or end with an incomplete UTF-16/UTF-32 code unit,
Fastra reports a read error. For older text
files without a BOM, Fastra distinguishes Windows-1252 characters such as
typographic quotes and the euro sign from Latin-1. If the format cannot be
handled safely, the file stays unchanged.

If an open file was changed outside Fastra, returning to the app prompts when
the tab has unsaved edits; a clean tab reloads the new on-disk version silently.
This also works when an external tool preserves the modification date or sets
it to an older value. Saving likewise asks for explicit confirmation. A
further change immediately before the write always cancels the save instead
of silently overwriting the on-disk version. The version actually displaced by
the atomic exchange remains available until the final verification and is
swapped back when Fastra can identify the conflict unambiguously. Fastra
refuses the write if the volume does not support a safe atomic exchange. If
another program changes one of the participating paths again during final
verification, Fastra keeps the reachable versions, deletes neither path, and
names them in the warning for manual resolution. A separate process that keeps
writing to an already open old file cannot be locked out by a macOS name
exchange.

Before every such name exchange, Fastra also synchronizes a small recovery
journal under `~/Library/Application Support/Fastra/atomic-commit-recovery/`.
It contains only identification data and checksums, no document contents or Undo
images. Opening a file checks only that file. If the process or Mac stops between
the exchange and final verification, Fastra checks the affected file's identity and content checksums when it is
opened. It shows the two paths only when both versions still belong to that
interrupted operation. Copied, moved or replaced files do not inherit recovery
warnings. Unclear old records and their files are preserved without blocking
other documents. A provably completed operation with no second version is
removed from the journal.

If a fully loaded text file disappears or becomes unreadable, Fastra
marks the remaining tab copy as unsaved so it cannot be closed without
confirmation.

## Windows and Tabs

⌘T opens a new tab, ⌘N a second, fully independent window (its own
tabs, its own search). A new window adopts the size of the frontmost one;
with no window open it starts tall enough to actually use the screen. You can
always drag it smaller — a size you choose yourself is kept. ⌘S saves, ⌘W
closes the tab in the window that has keyboard focus; a document window in the
background is never used as a substitute. Fastra asks first if there are
unsaved changes. While Help, Settings, or About Fastra is in front, Save,
Search, match navigation, text, and Git commands likewise leave background
documents untouched. After closing, the most recently used tab
becomes active; several freshly created empty tabs can thus be closed
again with repeated ⌘W in reverse order, without an older document
getting hit. ⌘J jumps to a line number.

Switching tabs keeps each tab's insertion point or selection **and** its visible section,
including selected search hits after repeated switches:
switching back shows the text exactly where you left it. A deliberate jump — a
search hit or ⌘J — takes precedence and scrolls to the target as usual.

To the right of the tab bar, a **counter button** shows how many tabs the
window has open; a click opens a menu with all tabs for jumping directly —
useful once the scrolling bar no longer shows all of them at once. The
**Window menu** additionally carries one submenu per document window with
all of its open tabs (the active one shows a checkmark, unsaved ones the dirty
dot). A click brings the window to the front and selects the tab — the
quickest way to a tab in another window. The former “OPEN” list in the sidebar
is gone in exchange: it kept growing with every tab and eventually crowded out
the file tree.

After opening or closing a document and on every tab switch, the tab bar scrolls
until the active tab is fully visible. Between those changes, a horizontal
position you chose manually is left untouched. The tab's right-click menu also
offers Save, Close This Tab, and Close Other Tabs. Tab titles always show the
full file name; with many or long names, the bar scrolls horizontally. Active
and inactive tabs use clearly different surfaces and borders.

A dot in the tab indicates unsaved changes. It disappears again as soon as
the content exactly matches the saved state — whether via Undo or by
manually reverting your edits. After saving, the new state becomes the
comparison baseline.

The Home button at the top left returns the current window to the welcome
screen. Clean tabs are closed. If unsaved content exists, an initial prompt
first confirms only the overall transition; cancelling leaves the workspace
completely untouched. Only after confirmation does Fastra ask to save each
affected file. Cancelling there keeps the project and tabs open.

The welcome screen is not a tab of its own but a starter overlay that sits on
top of every fresh, untouched empty tab — like a browser's new-tab page. The
cursor is already waiting in line 1; the first typed character dismisses the
overlay. A fresh ⌘T tab shows it again, as does a new tab in a window with a
loaded project. An untouched empty tab is cleaned up automatically when you
open a file.

Anything can be handed to Fastra from outside: “Open With → Fastra”, a drop on
the Dock icon, or `open -a Fastra …` in a terminal accept files of any kind and
folders as well — a folder is loaded as a project. Fastra offers itself for every
file type but never makes itself the default app, so double-click assignments
stay as they are.

When you open a file from the Finder, it lands in the window whose project
or repository contains it, and that window comes to the front. If no window
fits, Fastra uses an empty window (such as the welcome screen); if there is
none, it opens the file in a new one. If this action launches Fastra, the saved
session is restored first and the explicitly opened file is then added.

By default, Fastra restores the last project windows, saved documents, active
tabs, and window positions on the next launch. Windows without open files are
not restored: once you have closed every tab, the next launch greets you with
the welcome screen again. You can turn this off under
**Settings → Startup**. Contents of unsaved or untitled documents are never
stored or restored. With session restoration disabled, a Finder launch opens
only the explicitly requested file.

Shift-clicking a second normal text tab marks both for file comparison
without switching the current tab. The current tab keeps the stronger
highlight and the companion uses a softer one; a normal click clears the
pair.

## Open Fastra as a comparison tool from other programs

Since version 1.119.0, Fastra includes the helper
`/Applications/Fastra.app/Contents/Helpers/fastra-diff`. Example:

```sh
/Applications/Fastra.app/Contents/Helpers/fastra-diff --read-only --focus-diff --left-label "Original" --right-label "Modified" -- "/path/left.txt" "/path/right.txt"
```

The two file paths follow `--`. Each invocation opens a separate read-only
comparison window without a project sidebar. Normal windows and their sidebar
preference remain unchanged. `--focus-diff` activates the comparison. Without
labels, the filenames appear.

Exit code 0 confirms acceptance; the helper does not wait for the window to close.
The handoff ends with success or an error within ten seconds.
`--capabilities --json` reports supported capabilities without starting the app.
The full invocation and error contract is documented in the repository at
`docs/EXTERNAL-DIFF.md`.

## Control bounded text snapshots locally

Since version 1.128.0, Fastra also includes
`/Applications/Fastra.app/Contents/Helpers/fastra-control`.
`--capabilities --json` reports capabilities and limits without launching the app.
`--request /path/request.json` or `--request -` accepts a JSON request for a
separate read-only session. Place `--no-launch` before these options to restrict
handoff to an already running instance.

Text files up to 256 KiB are frozen against an expected SHA-256. Subsequent
file changes do not alter the displayed snapshot. Navigation and selection use
its session and document IDs and the same hash; positions count UTF-16 units
from zero and must fall on complete character boundaries. Normal work windows
and unsaved contents remain intact. Snapshots support selection, copying and
search, but cannot be edited or saved; they are not restored on the next launch.

On Linux, automatic navigation selections do not take over the PRIMARY mouse selection. Ctrl+C still copies the visible selection; your own input in the snapshot window restores normal selection handling.

A successful invocation initially confirms job acceptance. Only its `ready`
status confirms content, the applied selection and a visible target location.
Exploring, cancellation or closing the window prevents late jumps.
The complete contract and examples are in `docs/LOCAL-CONTROL.md`.
AppleScript uses the same contract: `control capabilities` reports
capabilities, `control inventory` the inventory, and `control request` accepts
the JSON request. Windows, documents, sessions and jobs expose read-only
`id` and `details` properties. These commands cannot modify normal work
windows. External functional probes pass; the incomplete diagnosis of an
earlier delivery timeout is documented in `docs/LOCAL-CONTROL.md`.

For handoffs with provenance, Fastra adopts its own session copy. The sender
may remove its temporary file only after `ready` and `adopted: true`. For archive
members, a provenance area shows the outer archive, every member level and its
byte identity. The copy is read-only and is never written back into the archive.
The area explicitly explains when only the source generation has been checked,
rather than the outer content identity. An unconfirmed hit position is not shown
as an exact jump. Closing the session and quitting the app remove the owned copy;
cancelled and failed handoffs do not confirm adoption.

The sender can explicitly specify the text encoding for these handoffs:
UTF-8, UTF-16 LE/BE, Windows-1252, ISO-8859-1 or MacRoman. Capabilities list
the supported encodings. Without a hint, existing detection remains in use.
A conflicting file BOM prevents adoption; original bytes, decoded text and
selection are checked separately.

## Saved code explanations

When you open an explanation from a loaded project's menu, use
**Open Current Project File for Explanation** to select the corresponding
file. Fastra jumps to the explained location only when the original bytes and
the editor version agree. If the bytes differ, Fastra opens a read-only
comparison between the snapshot and the saved project file. The selected
file must be inside the same project and no larger than 256 KiB.

Use **File → Open code explanation…** to open a locally saved JSON manifest.
Fastra verifies the included UTF-8 sources and their SHA-256 hashes, then shows
them read-only with a separate explanation area. Back and Next select a step;
Pause stops the guidance. Selecting or scrolling through the code also pauses
it. **Return** deliberately returns to the current
step. End closes only this session. **File → Close** or **⌘W** also closes
the front snapshot window while preserving working windows. Cancel and End
remain available when the job list is full.

Code and explanation font sizes can be changed independently; global settings
remain unchanged. Reopen the package after restarting without AI, a checkout,
or changes to working files. Missing or modified sources produce an error.
The project documentation describes the package format and `fastra-control`
launch command.

Sources use the same syntax colors as the editor. The header shows the filename
on the left and the read-only notice on the right. Drag the divider between
code and explanation; extra window height grows the explanation area.
**Soft Wrap** toggles visual line wrapping without changing the source.
Narrow windows offer font sizes in the **Font** menu instead of individual buttons.

## Fold code regions

Triangles beside line numbers collapse and expand recognized regions.
Placeholders only hide text on screen; copying, saving and searching still
use the complete content. Nested regions retain their own state when their
parent is expanded. **Option-click** a triangle to toggle its children too.
Double-click a placeholder to expand its region and keep the region selected.
Search navigation expands regions that hide the target.

**View → Collapse/expand region** toggles the region at the caret. The adjacent
commands **Collapse all regions** and **Expand all regions** affect the whole
document. Detection uses the language grammar; 4D methods have their own
recognizer for methods, control blocks and If/Else, Case and Try/Catch branches.
Indentation is not required. Incomplete blocks without matching ends are not folded.

The shared project header beside the brand shows the name and path. Its icon
distinguishes Git repositories from ordinary folders. The graph reports all
commits reachable through Git refs; the displayed list remains limited to 2,000.

When copying or editing formatting, WYSIWYG uses Markdown notation wherever
the surrounding characters allow it. Nonbreaking spaces are preserved.
Return after bold or highlighted text creates an empty paragraph without visible
formatting characters; deleting all content leaves one empty editor line.
Unchanged source blocks retain their original notation. The visual viewport is
remembered per document when returning to that editing mode. Copied highlights
also provide their color to HTML and RTF destinations.

Local raster images in Linux Rich view refresh automatically in the background after external file changes. Text, selection and Undo are retained. Missing or invalid images retain their source references without displaying stale image bytes. Images retained only for Redo do not trigger a missing-image warning once Fastra has checked the current references. Refresh waits during image and clipboard actions.

In the Linux “Git · Read” window, **Status** checks whether the folder is
inside a Git repository. If Git finds that the folder is outside a repository,
**History**, **Staged diff**, and **Working diff** become unavailable. Use
**Choose folder …** to switch to a repository. Both diffs work before the
first commit.

History text search shows up to 2,000 matching commits and indicates when more matches exist. The Git command has 15 seconds, up to 2 MiB of output, and up to 64 KiB of diagnostics. Fastra shows the reason when a time or output budget is exceeded. Narrow the search to get a complete match list.

Open **Explore history …**, enter literal text, then choose **Search history**.
Git searches commits reachable from HEAD and counts added or removed
occurrences in each file. Moving the same text within a file leaves its count
unchanged. Select a matching commit and a changed path, then choose
**Read selected file pair** to compare the historical versions. The Linux
viewer reads up to 1 MiB per file version. For a larger version it shows the
actual size and the limit. A text difference can reach the processing budget
within this size. Fastra shows a message if the comparison cannot finish. **Newer matches**
and **Older matches** switch between groups of up to 200 from the same
search. The list shows up to 2,000 matches and indicates when more matches
exist. **Reload history** clears the search and shows the regular graph again.

In Linux Git tools, “Create commit …” opens the complete index preview. Review the tree, parent commits, author/committer, message and diff, then approve that state. Fastra uses a normal Git commit with active hooks and native signing. Later staging and unsaved editor buffers are retained. Hook changes, signing failures or a stale basis stop the commit; actual output and the resulting Git state remain visible. Git 2.43 or newer with files refs is required.

## Linux: Update checks

In active user installations, **Updates …** opens the update settings.
You can turn off the daily automatic check for stable GitHub releases there.
A manual check running at the same time preserves this choice. Source builds
do not start automatic network checks.

## Linux: Markdown

Upper/lower case and system text locale
Text-menu commands and saved single-, multi-tab and file workflows use the captured system text locale. Its ID appears in the menu and stage/final previews; UI language does not control these text rules. Locale changes invalidate old previews. An unavailable locale visibly blocks the operation. The entire selected substring is transformed together, without taking context from outside the selection. Existing size/line limits and one shared Undo remain. Replacement templates retain their previous Root semantics.

Split source view
Both source views have independent selections, carets and scroll positions. Text operations, navigation, options and paste use the last-used source view even after menu/dialog focus. Turning split off makes the primary view the target. Text and native Undo remain shared. Focus alone does not change PRIMARY; collapsing an own selection releases only its corresponding current own offer. When typing over a multi-character selection, GTK separates deletion and insertion into two native Undo steps; the second restores the deleted text. Fastra paste and text operations retain one shared Undo each.

HTML and external links
The preview uses the strict Mac allowlist for HTML tags and attributes. Tables, local raster images and expandable details are rendered; scripts, network images and foreign internal position/copy attributes remain excluded. Rejected HTML appears as text. Unmapped raw HTML has no source jump or dedicated code-copy button. Explicitly activating an HTTP, HTTPS or mailto link opens the system browser or mail application. The preview itself stays local; automatic navigation and other protocols are blocked.

Click between source and Markdown preview
Drag the divider between source and preview to adjust the split. Switching to Rich and back retains that split for the open document.

Clicking source text scrolls the corresponding preview block into view. Clicking ordinary preview text places the caret in the last-used source view, expands folded target regions and focuses the editor. Links, text selection and copy buttons retain their own actions. Columns are approximate where Markdown markup has been removed; scrolling is not continuously coupled.

Copy code blocks
Each code block's copy button copies the complete displayed code as plain text, including tabs, spaces and its final newline. It supports mouse and keyboard input. Previous HTML/RTF formats are replaced; source text and Undo remain unchanged. Copies are limited to 2 MiB each; stale or oversized requests report an error without partial copying. Printing and ordinary selection copying omit copy controls and internal position attributes. LF, CRLF and CR-only sources use the same parser view while preserving original line endings.

Rectangle selection and column paste use the configured tab width. Changing it ends the existing rectangle selection; text and Undo remain unchanged.

Copy and cut rectangles
“Text → Rectangle selection” offers Copy, Cut, Column paste and extension up/down. Ctrl+C/Ctrl+X copy plain text with the original line endings; multiline copies include a final newline. Ctrl+Shift+↑/↓ extends or shrinks across logical lines regardless of soft wrapping. Ctrl+V replaces without padding short lines; “Column paste” pads using the active tabs/spaces profile and also works from a single caret. Extra clipboard rows continue in following lines; missing rows clear only selected characters. Each change has one Undo. Stale requests and exceeded limits (4 MiB, 2001 rows, 64 KiB per resulting line) make no changes.

Close other tabs
Each tab header's menu offers “Close other tabs”. That tab stays open; all other unsaved tabs are asked about before any tab closes. A late Cancel retains every tab and the previous activation. Earlier explicit saves remain saved. Pending changes and stale document or tab states hold the operation.

Formulas in Markdown preview
Inline and display formulas use bundled KaTeX rendering. Incomplete, nested or unsupported formulas retain their original source with a readable explanation. Code, HTML regions and literal image/link destinations are not interpreted as formulas. Preview, code copying, image references and Save As retain original source ranges, including CR-only line endings.

Format profiles on Linux
Tab and indentation widths are independent choices from 1 to 16. Tabs/spaces and window wrapping are saved per syntax format and restored for new tabs and process restarts. Factory settings use four spaces and width four. Plain text, HTML, JSON, Markdown, XML and Diff wrap to the window by default; code formats do not. Line numbers and automatic indentation remain document settings. Profile changes are visibly disabled while the saved syntax choice loads; an explicit syntax choice takes precedence. Pending or failed profile writes visibly hold normal Close and Quit. After successful saving, request Close again; if the store is busy, explicitly retry the choice or Close.

Line endings on Linux
Choosing LF, CRLF or CR beside the encoding records a pending change. Save performs the conversion; until then, the original characters and undo history remain intact. A pending choice counts as unsaved and survives cancellation, failed saving and session restoration. Choosing the previously saved style clears the pending change. Without an explicit choice, ordinary Save preserves mixed line endings.

Save As shows the complete converted target text before approval. Encoding and BOM are retained. When saving to the existing location, one Undo reverses the conversion. If you continue editing the source during saving, the newer text stays unsaved; review it and save again. Rich view waits for saving to finish before accepting further input.

Closing Editor Options restores focus and selection to the previous source pane while the document and user interaction remain unchanged.

Formulas in Linux Rich view
Inline and block formulas are rendered. The formula itself is protected; edit TeX and delimiters in source mode. Surrounding paragraphs, lists and tables remain editable. Unsupported or nested formulas show a source notice. Copy and paste between Rich views retain original formula syntax through Fastra's Markdown format; ordinary HTML copy contains MathML and plain text follows the visible text. Rendering works locally without a network connection.

Git Pull on Linux
“Git Pull …” offers FF-only, Merge or Rebase. “Fetch source and prepare preview” first performs an explicit fetch, which may change refs and FETCH_HEAD. Review the complete commit patches, status, index and working diff, then approve the operation explicitly. Native Git fetches again during pull; the remote, external Git and hooks may cause additional or partial changes. The final report shows actual HEAD and file state even after cancellation or failure. There is no automatic rollback or continuation. File publication and normal Close visibly wait during pull and its post-check; explicitly retry refused actions afterwards.

Application-wide page guide
“Show page guide” and “Page guide: column” apply to all windows and both source panes, independently of syntax format and line wrapping. Choose a column from 20 to 500; factory settings use 80 with the guide off. Settings survive restarts. Controls are visibly disabled during the initial load. Pending or failed writes hold Close; request Close again after success. The “Wrap target” and “Continuation lines” options are enabled by the matching optional text runtime. Choose window width, page guide or a fixed column from 20 to 500; the viewport remains the upper bound. Continuation lines stay flush left, match the first line or add one indentation level. These settings do not change file characters. With system libraries, Fastra shows the optional-runtime notice and keeps window wrapping.

Source paste
Normal paste through Ctrl+V, Shift+Insert and the context menu checks clipboard text and the complete result before the first edit: at most 32 MiB and 64 KiB per resulting line, valid UTF-8 and no NUL characters. A refused request preserves source, selection and Undo. New selections or stale replies cannot overwrite later text. Ordinary middle-click paste uses the same checks at the clicked text position, including the built-in line-number gutter, without artificially moving an existing selection. Active rectangle selection retains its separate paste path and 4-MiB limit; this does not claim verification of every other insertion path.

### Linux: external comparison

`fastra-diff` provides the existing read-only invocation contract on Linux. Packages include the helper; `--focus-diff` explicitly requests focus. Its separate comparison window has no editor save action. “Quit Fastra” respects ordinary unsaved windows. Long normal paste keeps the caret visible while its selection and pane remain current.

The external window uses the same two-column display with line numbers, highlights, expandable unchanged sections, difference list and overview. The lock banner marks the read-only comparison. Copying omits line numbers, fold controls and alignment gaps. Export saves the complete finished comparison as a local report and protects renamed or linked source files against being overwritten. “Quit Fastra” is available in the window menu.

The comparison supports up to 32 MiB of text and 200,000 logical lines per side. The complete report can be up to 64 MiB. A section changed on both sides with no shared lines can contain up to 30,000 lines in total. Very dissimilar inputs can reach the computation or memory limit sooner. The window identifies the limit. Closing it cancels the comparison in progress.

### Linux: stable sorting and file manager

Sorting uses the text locale shown in the menu and workflow previews, with numeric, normalized ICU collation. Case and punctuation matter; lowercase precedes uppercase for otherwise equal words. Equal keys retain their original order in both directions, including leading-zero variants and canonically equivalent Unicode spellings. Source bytes are not normalized. Locale changes invalidate old calculations. Saved workflows retain their JSON format. The order can differ from Mac/Finder.

“Show in file manager” in the project window selects the chosen project folder in its parent folder. The same command in a saved document tab’s context menu selects the file. An unavailable desktop service is visibly explained; documents remain unchanged.

### Automatic links on Linux

Markdown preview and Rich Markdown recognize automatic HTTP(S), www and email addresses. Entities, backslash escapes, tables and footnotes retain their original source ranges. A link such as `https://example.com/$x$` keeps the formula syntax as literal URL content. Rich Markdown also allows Mailto in its link dialog and rejects control characters in link destinations. External links stay blocked in Rich; normal preview opens allowed schemes only after explicit activation. Cancellation or a complexity limit never adopts a partial link calculation.

The optional Linux runtime candidate opens external web and mail links through the desktop portal. If that portal is unavailable, Fastra reports an error. System libraries retain the existing desktop launch behavior.

### Native input preflight on Linux

The matching optional Linux runtime candidate checks final GTK text commits and the connected native Delete, Backspace, SmartBackspace and Join actions before mutation against 32 MiB overall and 64 KiB per logical line. A rejected action preserves the text, selection and undo state immediately preceding that action. Delete and Join checks apply without active composition. Preedit, combined surrounding deletion and commit, other indentation actions, Tab/snippet transactions and other native multi-step actions remain separate limitations; a complete IME contract is not promised.

Ordinary Return with automatic indentation in a linear source view is also checked before changing the text and undone as one action. This applies to the built-in indenter and unconsumed input. Keys already handled by an input method remain outside this contract; rectangle Return keeps its previous behavior. Newly inserted Return characters remain LF internally, while existing CRLF bytes are preserved.

## Linux: interface fonts

The Linux interface, Rich Markdown, Markdown preview and source editor include Geist Sans and Geist Mono (Geist 1.10.0) with regular, semibold, bold and italic rendering (static OTF files for the native UI, WOFF2 for WebKit). The fonts work offline without being installed on the desktop, and Fastra does not change system fonts. The Sora wordmark is retained, and custom document or reading fonts can still be chosen in Settings. Linux packages include the license (`OFL.txt`) and source record.

## Linux: file comparison

Shift-click a second text tab to mark it as a comparison partner without switching the active editor. The active tab retains its stronger grey fill; the partner has a weaker grey fill. Shift-click either selected tab again, or click normally, to clear the pair. “Compare Files…” in a selected tab’s context menu fills both sides in visible tab order. This pair action does not appear on an unrelated tab. Closed or ineligible tabs lose their association.

Ctrl+Alt+Shift+D opens the ordinary comparison picker from the main or search window, with the active document on the left; it does not use a marked pair. “Compare Against Saved Version” under “Tools” is available for a text file with unsaved changes. It opens the saved version on the left and the editor content on the right directly, including Rich mode. This direct comparison uses default options and leaves remembered ignore options unchanged. Comparing or transferring still does not save any files.

“Compare files …” opens the compact source picker. Each side accepts a file or an explicitly selected open tab; the active editable tab is selected on the left. The four ignore options persist across restarts. The result is a separate read-only tab. Long unchanged sections can be expanded; copying includes only text from expanded rows in the selected column, without line numbers, alignment gaps or fold labels. Soft Wrap in the status bar affects both columns. Its setting belongs to file comparisons independently of ordinary text documents. With wrapping off, long lines remain within their column without an extra horizontal scrollbar.

Drag the column divider within its nine-pixel handle. The ratio is shared by comparison tabs and transfer previews and survives restarts. Double-click restores equal columns. F8 focuses the divider; arrow keys adjust the split by five percentage points, and Home resets it. Alt+↑/↓ selects the previous or next difference with wraparound. The difference list follows the selection. Both columns share one vertical scrollbar and a common horizontal scroll area. Narrow windows retain at least 919 pixels of content width. Click the overview on the right to jump to a difference; large comparisons show at most 160 markers, including the current difference. While scrolling, the selection follows the block at the top of the viewport.

“To left” and “To right” transfer the selected difference exclusively into the associated open tab. A side selected by file path remains read-only even when that file is also open. The complete preview explains exact Unicode characters and line endings. Rich documents retain their mode and native Undo/Redo. Unchanged image versions are reused. Including images retained for Undo, the limits are 256 images, 64 MiB of image data and 64 million decoded pixels; exceeding a limit stops the transfer before it changes the document. Cancelling preparation retains the completed comparison. Changed or closed sources require recalculation; reopening the same path does not replace the original tab association.

The export button saves a complete UTF-8 text report. Choose a separate file; comparison sources and their aliases remain protected after renaming. Comparisons are limited to 32 MiB and 200,000 logical lines per side; additional computation and memory budgets may report an earlier limit. Transfers also follow the destination editor’s limits: 64 KiB per logical source line, or 2 MiB and 10,000 Rich blocks. Comparisons are never silently truncated.

## Linux: windows and controls

The main window has tabs at the top, a collapsible project tree on the left and a status bar at the bottom. An empty tab shows file and folder actions and recent projects. Opening a file replaces only a completely untouched empty tab; other documents are retained.

Activating a text tab focuses its editor. Press Ctrl+C to copy its current selection. “Reopen in tab” in the encoding menu focuses the new text editor. Unsaved edits and the selection in the original tab are retained.

“Find” in the status bar or Ctrl+F opens a separate search window. The File, Open, Folder and Project scopes offer search, a complete preview and match approvals. Escape or Ctrl+W closes the search window. Applying changes still requires the approved, verified source state.

When Fastra rejects a file operation because its source state changed, it discards the preview and its approvals. Create a new preview and approve the changes again. This also applies to saved text workflows that operate on files.

If the project folder was replaced at the same path, close the old search or workflow dialog on Linux. Select the folder again in the project window, then create a new preview.

File and open-document searches update matches 120 ms after typing or changing options; folder and project searches wait 420 ms. Previous previews and approvals become invalid immediately. Folder and project searches start automatically with at least three visible characters; use Find or Return for shorter patterns. Ctrl+F focuses the existing window for the active scope and selects the search field. Reopening in the same editor retains the folder path, exclusions and text-format choice; project settings belong to that project. Closing cancels searches and removes source highlights.

Sources remain usable during a read-only folder or project search. Changing them invalidates the old preview, cancels the old scan and then calculates current matches. Closing the search or editor window cancels a read-only scan. Writes, restoration, text workflows and unsaved settings must finish or be cancelled first.

The folder list contains previously added folders. Check the sources to search; removing a row changes only the list. Add folders accepts multiple sources. The list scrolls from eight entries; up to 64 folders can be searched together. File types selects known text formats or all files; binary files remain skipped. Additional folder exclusions are inside the File types menu.

After applying in the Folder or Project scope, Fastra closes the completed review. If a file changed, Undo is available in the search window.

The template menu beside Find contains the bundled categories and user templates. It reloads the collection when opened. Selecting a template sets the search expression and RegEx, and adopts a replacement suggestion only when one is supplied. Scope and other options are retained. “— None —” clears the template association while keeping both fields. The sliders button opens the manager for saving, importing and exporting. Empty results distinguish missing input, the minimum length for automatic folder search, and completed searches with no matches. Clicking the already selected Open scope shows its coverage and limits.

In Project, File set selects saved project-relative files or folders. “+” creates a set; “−” removes the active set while another remains. Separate paths by commas or line breaks; “.” includes the entire project. Absolute paths and “..” are refused. Exclusions and file types belong to each project. DerivedData remains excluded even when absent from the field. Folder and project choices survive restarts. Close waits for pending settings writes; close again afterwards.

Opening a fresh search with Ctrl+F or the editor’s Find button freezes a multiline selection as its search range. A visible populated search keeps its range. Selection only appears in File and is disabled without a nonempty linear selection. Switching to Open and back to File preserves a frozen range still bound to the active document. Removing the star resets Literal ∗; adding a star later does not enable it again.

The footer offers Previous/Next, From example, Replace and Review approvals. In File/Open, Return moves to the next match; Ctrl+G and Shift+Ctrl+G navigate matches, and Ctrl+Return opens approvals. In Folder/Project, Return starts the search. Replace changes only the active match in an editable open document and recalculates successor matches. It needs no batch approval. Each effective replacement has its own Undo step; a no-op changes neither history nor modified state. Stale sources, changed inputs and an intervening foreign window prevent applying a delayed calculation.

The arrow button beside Replacement swaps Find and Replace. It only changes the inputs and recalculates matches.

Capture pills in every search scope come directly from the pattern, including without matches. Scroll them horizontally beside Replacement. Click to insert a capture at the cursor, or drag it using the field’s native text drop. Captures beyond number 30 remain accessible. The regex element picker and history sit beside Find; the picker enables regex and inserts at the caret. History fills both fields and focuses the visible search field. Alt+H opens it in the search window.

Select text in the detail box. Define group snaps to complete regex elements and inserts a capture into the pattern, renumbering existing replacement references without changing their meaning. Delete group ungroups the selected capture, or the last pattern capture when there are no matches. Referenced replacement groups, backreferences, quantifiers, risky alternatives and changed inline-flag boundaries block the action with an explanation. These commands change only search fields and invalidate old approvals. Analysis is limited to a 64 KiB pattern, 65,536 syntax nodes, 256 tree levels and 200 ms parser time; reaching a limit disables group editing with an explanation.

Each new search starts without approvals. Select matches individually or with All; without a selection, review and apply remain disabled. The match list groups files, shows the active match in detail and offers individual approvals and All/None. “Review approvals” opens the complete comparison preview with colored changes; approved changes are applied there. If line alignment exceeds its comparison budget, the preview explicitly shows both complete texts without that alignment. When you switch files, Apply becomes available once both versions of the selected file are ready in full. “Extract matches” creates a new unsaved document or copies to the clipboard. Separator, quoting, duplicate removal and replacement are selectable; output is limited to 16 MiB. New documents also enforce the editor limit of 64 KiB per logical line; clipboard output can contain longer lines.

An incomplete folder or project search keeps discovered matches visible and
selectable. Unreadable files or folders, text that cannot be decoded losslessly
and individual inputs over the displayed limits block approval and Apply.
Blocking paths appear first in the list of skipped inputs. Resolve the listed
issues or narrow the scope, then search again. File types, file sets and
exclusions define the scope. Fully read binary files are listed
as skipped and rechecked at Apply. Links and special files are excluded.

Click a match or use Previous/Next to jump to its verified source; Up and Down also work in the match list. The source marks up to 2,000 matches plus the active match; zero-length matches appear as marked insertion positions. The source editor selects the actual match; text and Undo remain unchanged. Selection only freezes the range chosen when enabled, bound to that document. Match navigation preserves this range; text edits move its boundaries. Disable and re-enable the option to choose a different range. Empty or rectangle selections are refused without searching the whole document. Open tabs are identified independently of their names. Folder and project matches open files only on an explicit jump and reuse matching open sources. Changed disk data or conflicting open buffers block the jump with an explanation. A late loading reply after a search or window change creates no new document.

In Rich Markdown, Ctrl+F searches the visible formatted text, including across formatting boundaries. Ctrl+G and Ctrl+Shift+G navigate matches; Escape closes the find bar. “Source …” switches to the complete source search. The Rich footer counts the entire synchronized Markdown source.

Home and opening another project ask whether to save or discard unsaved tabs. Cancel retains all existing documents and the project. Only after every decision does Fastra close the old tabs and start with a focused empty tab.

In source mode, the status counts show characters, words and lines. Combined emoji and combining sequences each count as one visible character; CRLF counts as one line ending. When text is selected, the counts refer to the selection and show “Sel”.

Ctrl+T opens a new tab; Ctrl+Shift+O opens the folder chooser.

The Fastra menu at the top right contains the existing file, tool, help and update actions and session backups. The gear on the left opens editor options. The view menu next to “Split source editor” contains further editor and Markdown commands. Formatting, Soft Wrap, line endings and search are available in the status bar. “Hex” opens saved file bytes in a separate tab; unsaved source text stays in the previous tab.

## Linux: file dragging and Markdown source

Reorder tabs and share saved files

Drag a tab along the tab bar to reorder it. The insertion marker shows where
it will land. Drag a document tab to another window's tab bar to move it there.
It becomes active and carries its unsaved changes. If the file is already open
in the destination, both tabs stay where they are.

Drag the tab name or the file handle beside a saved tab into the file manager or another application. This passes the last saved version. Hex and section views pass the whole saved file. Fastra explains when the source was removed or is no longer available as a file.

Markdown formatting in source text

The compact Markdown source toolbar contains the same 15 commands in Mac order and scrolls horizontally when space is limited. Bold, Italic, Highlight and Inline code wrap the selection or remove existing markers. Without a selection, they insert an empty marker pair with the caret between the markers. Headings, lists, tasks, quotes and hard line breaks preserve document line endings. Link places the caret at the input position; tables offer 1 to 50 columns, initially three with a header row. Each command has a single undo step. The commands appear only for the selected Markdown format in source mode and are unavailable for rectangular selections and locked sources. The Rich editor keeps additional editing, clipboard, image and table actions in the More menu.
File and Open show up to three approved changed lines from the active document below the inputs. Additional lines are counted; Review approvals shows all changes. The compact preview stays hidden without approvals, for an empty replacement or for no-op replacements. New search inputs remove the old display immediately.

## Linux: read-only access

File comparisons, including external calls and folder pairs, local Markdown reference checks and image, PDF and SVG previews can read regular hardlinked files and files whose extended attributes cannot be queried. Size and analysis limits still apply. A changed file or path invalidates the previous read basis. These tools do not modify their inputs; report export also protects renamed and linked source files.

Saving and replacing retain their stricter checks. A read basis grants no write permission. Fully readable text files without a safe write basis open in a read-only source tab marked by a lock and notice. Copy, Find, Go to Line/Column, outline, preview and text printing remain available. Reference jumps recheck the read basis before opening and remain in the shared navigation history.

“Edit a copy” creates a new, unsaved document from the displayed version with the same encoding and BOM. This grants no write permission to the source file. Relative references remain text; choose the appropriate destination folder when saving. External changes or missing sources produce a notice; the displayed version is retained. “Reopen file” loads the current version into a new tab. With optional session backup enabled, full read-only source tabs save only their file path, encoding and tab order. After explicit approval, recovery reads the current file contents again and keeps them read-only, even if the file could now be edited safely. Missing or unreadable sources do not block recovery of unsaved drafts; the original backups are retained for another review. Editable copies use normal content recovery. Section, hex and other preview tabs remain excluded. Decoded UTF-8 text exceeding 32 MiB uses the bounded section view.


## Linux: document font

Editor options include an app-wide choice of the bundled and installed fixed-pitch fonts and their faces. Both source panes, other windows and read-only source text share the choice. Font size and existing document contents remain unchanged. “Default (Geist Mono)” uses Fastra’s bundled fixed-pitch font; no additional system fonts are installed.

The choice is saved locally in the background. If a previously selected font is missing, Fastra marks it as unavailable and temporarily uses Geist Mono. The saved choice is retained until an explicit new selection. A save error preserves the previous setting on disk; “Retry” repeats the save. Source files are not changed.

## Linux: view and editing menu

Open “View and editing” next to the source editor and choose “Editor options …”. Turn on “Show invisible characters” to display spaces, tabs, and line endings separately. The setting applies to both source panes in the open tab. Text, selection, and the file stay unchanged.

Command buttons in “View and editing”, such as “Column paste”, close the menu after running. You can then continue typing in the source. Toggles remain usable in the open menu.


### Linux: independent interface and document sizes

“Settings …” in the Fastra menu or Ctrl+, opens “Font and size”, including from the welcome page. The installed monospace font and its styles still apply to every source view. “Entire interface” and “Document text” can be changed independently: Ctrl +/−/0 for the interface, Ctrl Shift +/−/0 for documents. The −, + and “100 %” buttons provide the same commands with the mouse. Interface levels match the Mac range of −3 to +5; document levels range from −4 to +8. “View” also contains all six commands.

Document text size applies to both source panes, additional windows, read-only source documents, Markdown preview and Rich Markdown. Text-only zoom in the formatted views retains image sizes. Comparisons and tool interfaces follow interface size. Text, selection, Undo, encoding and line endings are not edited.

Fastra saves both sizes together locally in the background and restores them on the next launch. Loading or saving errors appear in Settings; “Retry” repeats the operation. Corrupt or linked preference files are not overwritten with new values. An active save can briefly hold quitting; a failed preference save does not permanently prevent closing a document.


### Linux: snapshot and explanation windows

Snapshot windows show the filename and status above the read-only text. Close is available in the title bar and with Ctrl+W. The code explanation player places source and explanation vertically; below them are step selection, progress and font controls, followed by Back, Next, Pause, Return, Soft Wrap and End. Narrow windows put the four font commands in “Font” and shorten navigation to icons with accessibility labels and tooltips. Wide windows show code and explanation font sizes with direct minus/plus buttons. Saved sizes match logical Mac sizes.

Click the filename to open the question and source chooser. Full source details and hashes remain available in tooltips. Choosing another source, navigating manually, or changing wrap or font sizes still pauses the player. “Return” deliberately returns to the verified explained selection. Working files are neither edited nor saved.


### Linux: settings and appearance

The gear and Ctrl+, open global Settings, including from the welcome page. Under “Appearance”, use “Automatic” to follow GTK’s desktop preference, or choose “Light” or “Dark” for Fastra. Windows, source views, popovers, existing Markdown preview and Rich Markdown switch together. This also updates the text and paragraph colors of open comparisons and transfer previews without rebuilding their selection or comparison basis. Previously rendered preview diagrams are recolored for the selected mode. Text, selection, unsaved changes and Undo history are retained. Font sizes are controlled independently.

Fastra saves the choice locally in the background. Errors offer “Retry”; existing preferences are not silently overwritten. Desktop settings remain unchanged. System file dialogs provided by a desktop portal continue to follow the desktop. Document-specific editor options remain available through their own controls.

Linux settings group Appearance, Font and size, and Editor like the Mac version. The page guide under **Editor** applies to all source views without changing text or format-specific wrapping. Small settings windows scroll. Close the window using its title bar, Ctrl+W or Escape.

Under **Markdown → Preview Font**, choose the shared reading font for Markdown preview and the Rich editor. Both start at 14 px like the Mac version and follow document zoom; images retain their size. The choice takes effect in open views without changing source text, selection or undo. The default font is Geist. If a saved font is missing, Fastra temporarily uses Geist and retains your choice. Loading and saving errors offer a retry.

**Markdown → Show on the Right for Markdown** controls the side preview throughout the app and is on by default. The preview button uses the same choice. Existing and new Markdown tabs follow it; inactive tabs load their preview when shown. Rich Markdown has no additional side preview. Returning to source follows the current global choice. Switching to another file format closes the preview without changing the preference. Loading and saving errors remain visible in Settings and offer a retry.

Under **Markdown → Edit Markdown in WYSIWYG mode**, choose the app-wide default for existing and new Markdown documents. The button beside Text/Hex and **Ctrl+Shift+Alt+M** override it only for the current document. A document choice survives later changes to the default. The first editable Markdown document asks for the default: **Alt+Return** selects source and preview, **Return** WYSIWYG. The choice is saved locally. Read-only and unsupported text stays in source mode. Before a global change, Fastra synchronizes Rich views; pending actions or changed documents hold the switch. Settings explain the reason and offer a retry without discarding contents.

### Linux: Startup and saved windows

Under **Settings → Startup**, “Restore Previously Open Windows and Documents” is enabled by default. The next normal launch reopens saved files and project windows with their tab order, active file tab, size and maximization. Under X11, positions return as well; windows outside the current screens are brought back into view. Under Wayland, the desktop determines their positions.

Fastra loads the current disk contents. Unsaved changes, untitled documents and generated comparisons are not stored here. Windows without saved files and missing sources are skipped. Optional session backup for unsaved drafts remains separate. Your input, new tabs and file or project changes take precedence over an ongoing restore. If you launch Fastra with a file that startup already restores, Fastra shows the existing tab. Additional files and requests that include a project folder open in their own window after restoration.

Turning the option off clears the remembered window list. An error offers “Retry” and retains existing data. If Fastra cannot save the startup state when quitting, you can cancel, retry or explicitly choose “Quit without updating”. The next launch may then reopen older windows and paths.

### Linux: Print preferences

**Settings → Printing** contains “Print line numbers”, “Print header and footer”, “Print syntax colors” and “Print font size”. All three options are on by default; the size starts at 10 pt and ranges from 6 to 18 pt. Source text uses the chosen monospaced face and its language's light color set, including under dark appearance. Line numbers are gray and right-aligned. Hex dumps have no additional number column and fit their font to the paper down to 6 pt when needed. Markdown and Rich use the print size. Images can carry header and footer; PDF pages receive no additional decoration.

Checkboxes in the native “Fastra” print tab change the same saved preferences, including after Cancel. An already open print job retains its own dialog values. Paper size and orientation are in the print dialog. Preferences save locally in the background. An error retains the previous file and offers Retry. Preferences that are still loading or saving hold printing. Preparing a print job does not change source text, selection or undo.

In Markdown/Rich PDFs, some font glyphs can yield different Unicode characters when copied despite looking correct; this is observed with Greek text. The print style preserves ASCII hyphens between capitals. When copyable PDF text is essential, **Print source …** is the verified route. The formatted output does not yet have complete Mac parity in this respect.
