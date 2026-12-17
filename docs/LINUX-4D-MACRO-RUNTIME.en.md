# 4D Runtime Macros on Linux

**🌐 Sprache / Language:** [English](LINUX-4D-MACRO-RUNTIME.en.md) · [Deutsch](LINUX-4D-MACRO-RUNTIME.md)

Text macros and the four recognized variants of `MAO_MethodeKomplettierenNeu`
share the existing macro catalog. Text macros do not require a runtime. Runtime
macros require a user-provided Linux build of `tool4d` with its adjacent
`Resources` directory and an engine project containing
`Sources/Methods/MacroRun.4dm`. Fastra never downloads a runtime. Selecting a
runtime and engine project does not execute third-party code; a macro run starts
only when explicitly preparing a preview via **Prepare preview**, a macro
shortcut, or Ctrl+Return. Selections are stored together
with macro sources in the XDG configuration. All four selection fields and reset
share a serialized write queue: each job reads the current disk state, modifies
only its assigned field, and writes atomically. An exclusive Linux file lock on
the held parent directory additionally protects read–merge–rename across
independent app processes. Late UI responses remain bound to window, owner, and
generation; a rejected write never updates the UI state.

GTK can receive callbacks from serialized settings writes out of order.
`settings_pending` counts all outstanding callbacks. `prepare()` keeps the
preview blocked until the last callback, including calls made with Ctrl+Return.

## Contract with MacroRun

Arguments match the existing macOS engine, with options and values passed as
separate `argv` entries:

```text
--project <private-engine-project.4DProject>
--dataless --skip-onstartup --opening-mode interpreted
--startup-method MacroRun
--user-param <input>|<output>|<variant>|<method-name>
```

Supported variants are `komplettieren`, `komplettieren-ohne-nv`,
`komplettieren-ohne-var`, and `komplettieren-ohne-nv-var`. `00_DM_Info` and
`Compiler_*` remain deliberately excluded. A `|` inside the input/output path or
method name is rejected so it cannot introduce an extra parameter boundary.

Only `<output>.status` determines the logical outcome: `OK` requires non-empty
result text, `UNVERAENDERT` means no change, and `FEHLER …` supplies the error
explanation. Exit code 0 alone does not prove success; a regular non-zero exit
code does not invalidate a completely written status file. Missing, empty, or
unknown status values are rejected. Result and status files must be regular,
valid UTF-8 files within their byte limits; symlinks, FIFOs, oversized files,
and files where the number of bytes read differs from the initially observed
file size are rejected. A leading UTF-8 BOM
is stripped to match Foundation's file reader, and result text is normalized to
LF. Timeouts, cancellations, signal terminations, or exceeded process output
limits never produce an adoptable preview even if an `OK` status file was
written earlier.

Text from `FEHLER <detail>` remains an external diagnostic
(`Failure::External`) from parsing through display. Keywords inside the text
do not change its classification. If the status file is missing, `MissingStatus`
carries the exit code, signal, and `stderr` separately. A null byte in an
external diagnostic is replaced with the visible sequence `\0` just before
`set_text`. The runtime status retains the original diagnostic.

Before the run, the existing token core strips 4D suffixes from the visible
editor buffer. Afterwards, the same scanner restores learned command and
constant suffixes, including unknown and multi-word names. Newly introduced
known commands receive their catalog number; constants without a learned suffix
remain unchanged. Strings, comments, local/interprocess variables, object
members, and declaration types never receive spurious suffixes.

## Isolation and Original Protection

Runtime macros use a separate worker mode. The existing read-only LSP worker
keeps its read-only project/home/temp mounts and previous restrictions. Both
modes share runtime binding and proof verification: the application holds open
file descriptors for the runtime, resources, and optional libraries. The worker
initially loads only Fastra's own libraries via `LD_LIBRARY_PATH=/app/lib`; only
after mount identity is verified may it launch `tool4d` with its own libraries.
Proof verification runs before executing third-party code; a swapped runtime
does not start.

The macro worker runs inside Bubblewrap with fresh PID, network, mount, and
other namespaces, dropped capabilities, and its own session. It sees system
libraries, the read-only runtime, a private project copy, private input/output
files, and a clean home/temp directory. For `MacroRun` `SystemWorker` calls,
only the existing system shell binary is exposed read-only at `/bin/sh`; no
other system tools are opened up. Neither the user's home directory nor the
original project is mounted. There is no network access and no unprotected
fallback launch. Exiting the namespace also terminates descendants that called
`setsid()`.

A read-only engine project with a single private cache overlay is not generally
usable: if `Project/DerivedData` is absent, Bubblewrap cannot create the mount
target inside the read-only project. Fastra therefore copies the selected engine
under strict budgets into the private working directory before launch. Copying
opens every component relative to held directory descriptors using `O_NOFOLLOW`,
rejecting symlinks, special files, modified sources, and exceeded budgets rather
than starting a partial engine. Regular component, resource, and settings files
are copied; `.git` and `userPreferences.*` at the project root are omitted. This
notably keeps the known crash trigger `debuggerWatches.json` out of the run.
Original watch files are never renamed or modified, making backup/restore
transactions unnecessary in this isolated mode (without replacing recovery of
older backups created by other tools).

The boundary of isolation is the deliberate execution of third-party engine code
inside this private file tree. Compiled components must match the Linux runtime.
A passing synthetic startup probe validates the protocol and isolation path, not
compatibility with every external engine.

## Binding and Preview

Macro runs share a process-wide FIFO queue. Cancelled queued jobs leave the
queue. Upon acquiring a slot and immediately before process launch, the
background job requests a fresh check on the GTK thread: window, document
object, path, content revision, selection, and project generation must still
match the start state (including A → B → A project switches). Changing owner,
hiding the window, or clicking **Cancel** terminates the job and its process.
Late replies can never alter a newer job or its Apply approval.

A changed result passes through the same full diff view as a native text macro.
Adoption stays bound to the original visible basis; a stale selection, revision,
or project choice blocks Apply. Only **Apply** updates the editor as a single
Undo step while leaving the file unsaved. Full previews are never silently
truncated. Before diff computation and GTK handoff, central text-editor
validation checks both source and changed result: U+0000 and logical lines
exceeding 64 KiB are rejected in addition to the macro byte budgets. Even a
valid `OK` status cannot bypass this editor limit.

## Limits and Targeted Tests

- Editor source: 4 MiB UTF-8 (matching the token scanner's 4 MiB source limit).
  Result file: at most 8 MiB; larger results are rejected before retokenization,
  and results above the token source limit are likewise explained.
- Status: 16 KiB; `tool4d` stdout/stderr: 32 KiB each; worker JSON: up to 8 MiB
  for the request sent to the worker, up to 32 MiB for the response. The request
  limit applies to serialized JSON including escaping. An editor buffer within
  its 4 MiB limit can exceed it. Check the encoded length before calling the
  worker so an oversized request is reported as a size error.
- Engine copy: 32 MiB per file, 256 MiB total, 16,384 entries, depth 32.
- `tool4d`: 60 seconds plus 5 seconds outer worker reserve; 60 CPU seconds,
  3 GiB virtual memory, 8 MiB maximum written file size, 128 file descriptors.
- Complete rendered diff view: 4 MiB for both sides combined.

Targeted unit tests are `cargo test -p fastra-core --test four_d_macro_tokens
--test four_d_transform` and `cargo test -p fastra-four-d-runtime --lib
macro_run::tests`. For the native debug self-test (`FASTRA_4D_MACRO_RUNTIME_SELFTEST=1`),
use the dedicated runner `linux/test.sh macro-runtime`, which creates temporary
isolated `HOME` and XDG directories and sets the synthetic fixture directory
(`FASTRA_MACRO_FIXTURE`). The caller must already provide an isolated display
(`DISPLAY`, `FASTRA_ISOLATED_DISPLAY=1`), `FASTRA_UI_TEST_ROOT`, and the
synthetic test tool (`FASTRA_MACRO_TEST_TOOL`). In addition, the ICU 78.3 runtime libraries (`libicuuc.so.78.3`,
`libicui18n.so.78.3`, `libicudata.so.78.3`) together with their SONAME symlinks
(`libicuuc.so.78`, `libicui18n.so.78`, `libicudata.so.78`) must be staged in the
sibling `lib/` directory next to `debug/` (that is, `${CARGO_TARGET_DIR:-target}/lib`),
because `linux/test.sh` runs the debug binary, the worker expects the ICU
libraries there, and `linux/common.sh` only sets `PKG_CONFIG_PATH` and
`LD_LIBRARY_PATH`. Do not invoke
`FASTRA_4D_MACRO_RUNTIME_SELFTEST=1` against a real user XDG profile because the
test writes `Runtime.xml` and overwrites the stored runtime and engine selection
in `4d-macros.json` without restoring the original user configuration. It verifies
missing configuration, real isolated runtime launch, learned retokenization,
visible diff, stale-Apply blocking, single-step Undo, and cancellation on
project A → B → A. `FASTRA_TOOL_SCREENSHOTS` and `FASTRA_TOOL_WIDTH` capture
native DE/EN screenshots. The LSP regression suite remains separately required
whenever its execution path changes.

## Caller Identity

The macro sandbox maps only the caller's actual POSIX login, resolved outside
the sandbox from UID and the system user database; `USER` and `LOGNAME` match
it. Private home stays `/home/fastra`; other accounts and real home directories
are not mounted. An unreliable or non-UTF-8 identity fails the run so an
invented sandbox user can never leak into method header author fields. The
synthetic shell engine under `crates/fastra-linux/tests/tool4d/macro-shell`
verifies `Current system user` end-to-end across `tool4d`, preview, Apply, and
Undo.
