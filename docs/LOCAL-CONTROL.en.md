# Local Snapshot Control

**🌐 Sprache / Language:** [English](LOCAL-CONTROL.en.md) · [Deutsch](LOCAL-CONTROL.md)

Available from Fastra 1.128.0. Protocol version 1, independent of the product
version. The baseline probe displays bounded text files in dedicated read-only
sessions without altering normal documents or global preferences. From 1.129.0,
`explanation` adds saved code explanations with locally bound UTF-8 snapshots
and a dedicated player. From 1.243.29, `commitReview` walks fixed parent→commit
comparisons with verified Git file snapshots
([package format and full invocation (German)](COMMIT-REVIEW.md)).

CLI and AppleEvent adapters share `LocalControlController`. The real scripting
dictionary `Contents/Resources/Fastra.sdef` and native object bindings are
bundled. External AppleScript and PID-addressed JXA runs against the notarized
installed app have passed functional verification. The historical cause of an
earlier timeout remains diagnostically open; the current passing functional
acceptance is the basis for the saved explanation player. Source inspection,
dictionary extraction, and direct handler calls do not replace external
functional testing.

## CLI

```sh
/Applications/Fastra.app/Contents/Helpers/fastra-control --capabilities --json
/Applications/Fastra.app/Contents/Helpers/fastra-control --request /path/request.json
/Applications/Fastra.app/Contents/Helpers/fastra-control --request - < /path/request.json
/Applications/Fastra.app/Contents/Helpers/fastra-control --no-launch --request /path/request.json
```

Capabilities work offline without launching the app. Otherwise, the helper may
launch its containing app without activating it. `--no-launch` restricts it to
an already running instance. A request file must be a regular file; FIFOs are
rejected. Standard input is read until EOF.

Exit 0 means a valid protocol reply; exit 1 indicates an invocation, transport,
or controller error returned as JSON in `error`. A `status` reply with
`job.state = failed` is still a successful status query: clients must inspect
the job state and `job.error`. The helper does not wait for readiness or for the
window to close.

## Requests and Replies

Every request carries `version: 1`, a UUID `id`, an `operation`, and an absolute
Unix `deadline` in seconds (typically current time + 10). Unknown fields and
`null` are invalid. The optional `runtimeID` binds a new request to the
previously queried app instance; a mismatching runtime is rejected with
`invalidID` before any operation runs.

| Operation | Additional required fields | Result |
| --- | --- | --- |
| `capabilities` | none | capabilities, limits, running product version |
| `objects` | none | windows, documents, sessions, and all retained jobs |
| `snapshot` | `path`, `sha256`, `location`, `length` | accepted job for a new session |
| `sourceSnapshot` | `path`, `sha256`, `location`, `length`, `provenance` (optional `textEncoding`) | accepted job for a provenance-bound session copy |
| `explanation` | `path` to local explanation manifest | accepted job for a saved code explanation |
| `commitReview` | `path` to local review manifest | accepted job for a read-only Git comparison |
| `navigate` | `sessionID`, `documentID`, `sha256`, `location`, `length` | accepted navigation job in an existing snapshot |
| `status` | `jobID` | current job state |
| `cancel` | `jobID` | cancel a running job; terminal jobs are retained |
| `close` | `sessionID` | close only the owned snapshot session |

`path` is absolute. `sha256` contains 64 lowercase hex characters and covers the
unchanged file bytes including any BOM. File loading and hashing run in the
background via `FileLoader`; source, content, and byte hash come from the same
open file object. Binary, partial, device, and oversized sources are rejected.

`location` and `length` count **zero-based UTF-16 code units** in the decoded
text. Start is inclusive, end is exclusive; length zero denotes a caret,
including at EOF. Both bounds must align with complete Swift `Character`
boundaries, excluding mid-surrogate, mid-CRLF, and mid-grapheme positions.
Line/column coordinates and syntax analysis are not part of this contract.

Replies include `protocolVersion` and, in a running process, `runtimeID`. Jobs
return their own `id`, `requestID`, `sessionID`, `windowID`, and `documentID`.
Possible states are `accepted`, `loading`, `presenting`, `ready`, `failed`, and
`cancelled` (the last three are terminal).

**Acceptance is not readiness.** `ready` arrives only once the real text view
holds the loaded content and exact requested selection and its target geometry
intersects the visible viewport. This is observed across subsequent layout
passes without re-applying the selection. Large ranges do not need to fit inside
one window. The job reports `sha256`, `textSHA256` (SHA-256 of the decoded text
as UTF-8), and the actual `selection`; snapshot jobs add `byteCount`, `encoding`
as Foundation's `String.Encoding.rawValue`, and `bomBytes`.

The snapshot stays frozen even if the source file changes later. Navigation
requires the unchanged content binding. User selection, keyboard/mouse input,
live scrolling, newer navigation, cancellation, or window closure invalidate
pending replies so a late load never applies content or jumps.

Each new operation uses a fresh request ID. After a lost reply for a
state-changing request (`snapshot`, `sourceSnapshot`, `explanation`,
`commitReview`, `navigate`, `cancel`, `close`), repeat the exact JSON request
unchanged: reusing a retained request ID with different content within its
retention window is rejected (read-only queries `capabilities`, `objects`, and
`status` do not undergo replay deduplication). Known presentation requests
remain idempotently queryable throughout the retention window even after their
request deadline. A new expired request is rejected. A known job ID can be
polled separately with a fresh `status` request.

Window IDs are UUIDs, not titles or list positions. Normal tab identity uses
`documentID` rather than a reused tab index. Normal windows are read-only in the
inventory; `navigate` and `close` accept only owned sessions. Window, document,
and session IDs expire on restart or close, whereas retained job IDs (including
`ready`, `failed`, and `cancelled`) remain queryable after a session closes
until the 300-second retention window expires or the app restarts. Sessions are
not restored.

### Minimal Example

An external client constructs the JSON request from data without embedding
source text in `argv` or shell interpolation. Example selecting the first five
UTF-16 units of a text file (shorter text or invalid character boundaries fail
the job with `invalidRange`):

```python
import hashlib, json, pathlib, subprocess, time, uuid

helper = "/Applications/Fastra.app/Contents/Helpers/fastra-control"
source = pathlib.Path("/path/source.txt")
with source.open("rb") as stream:
    raw = stream.read(262_145)
if len(raw) > 262_144:
    raise ValueError("source exceeds snapshot limit")
request = dict(version=1, id=str(uuid.uuid4()), deadline=time.time() + 10,
               operation="snapshot", path=str(source),
               sha256=hashlib.sha256(raw).hexdigest(),
               location=0, length=5)
result = subprocess.run([helper, "--request", "-"],
                        input=json.dumps(request).encode(), capture_output=True)
reply = json.loads(result.stdout)
# Poll reply.job.id afterwards with fresh status requests until terminal state.
```

## AppleScript and Object Model

The commands are `control capabilities`, `control inventory`, and
`control request`. The first two return JSON text; the last takes the same JSON
request as the CLI and returns the same semantic job. The inventory command is
deliberately named differently from the object collection.

```applescript
tell application "Fastra"
    control capabilities
    control inventory
    get id of every control window
    -- control request jsonText
end tell
```

`control window`, `control document`, `control session`, and `control job`
expose read-only `id` and `details` properties, where `details` is JSON. An
explicit reference is `control window id "UUID"`. Object references re-resolve
their ID and never keep closed windows alive. Writable document properties and
standard save commands are not exported. macOS may prompt for Automation
permission for external senders.

| Error code | AppleScript number |
| --- | --- |
| `invalidRequest`, `invalidReview` | -1700 |
| `unsupported` | -1708 |
| `invalidID` | -1728 |
| `stale`, `reviewRepository`, `reviewParent`, `reviewSource`, `reviewLimit`, `invalidRange`, `sourceUnavailable`, `capacity`, `expired`, `interrupted`, `delivery` | -2700 |

Direct invocation failures return these native numbers; errors of an accepted
job appear in its status JSON. Read-only property setters are rejected with
`-10006` by Cocoa Scripting; JXA reports `-10003` at ScriptingBridge entry.
Acceptance tests also verify that `id` and `details` remain unchanged after both
rejected setters.

## Limits and Acceptance

| Limit | Value |
| --- | --- |
| Source file | 262,144 bytes (256 KiB) |
| JSON request | 65,536 bytes |
| Concurrent sessions | 16 |
| Retained jobs | 128 |
| Replay records for new work requests | 256 |
| Separate replay records for cancel/close | 256 (oldest evicted) |
| Request / job timeout | 10 / 30 seconds |
| Job and replay retention | 300 seconds from acceptance |

Baseline acceptance covers real CLI transport, hash/selection binding,
Unicode/CRLF/EOF, delayed and stale replies, and untouched unsaved work windows.
A separate heartbeat probe tests two text shapes near 256 KiB targeting EOF; its
timings are not latency guarantees for arbitrary data or system load. AppleEvent
commands, unique-ID object references, and native errors must additionally be
proven from an external sender. Test commands are listed in
[BUILD-AND-TEST.md (German)](BUILD-AND-TEST.md).

## Saved Code Explanations (from 1.129.0)

`explanation` accepts only an absolute `path` to a local JSON manifest. The
request uses the same job contract as `snapshot`; `ready` confirms the loaded
first step. The package is fully validated in the background before any player
appears. CLI and AppleScript use the same request:

```json
{
  "version": 1, "id": "<new UUID>", "deadline": 0,
  "operation": "explanation", "path": "/path/to/package/explanation.json"
}
```

Replace `deadline` with the current Unix timestamp plus at most 10 seconds.
Normal work windows are never used as source or target. The dedicated session
assigns changing document IDs for frozen sources; a request targeting a
previously displayed source is rejected. The player initiates every further
navigation through the existing controller and waits for the confirmed
selection.

Manifest schema 1 requires these exact fields:

- `schemaVersion: 1`, `id` (UUID), `title`, `question`, `language` (`de` or `en`),
  `createdAt` (ISO-8601 with timezone and whole seconds, e.g.
  `2026-12-13T10:30:00Z`; fractional seconds are rejected), `projectID` (UUID),
  and `projectName`;
- `sources`: one to five sources with unique UUID `id`, relative `path`,
  `encoding: "utf8"`, and lowercase SHA-256 of the original bytes in `sha256`;
- `steps`: two to five steps with unique UUID `id`, `title`, `text`, `sourceID`
  (UUID referencing one of the manifest's sources), `location`, and `length` as
  zero-based UTF-16 ranges on complete characters;
- `codeFontSize` and `explanationFontSize`: 8 to 32 pt each.

Maximum sizes: manifest 64 KiB, each source 256 KiB, all sources combined 1 MiB;
non-empty text limits: `title` 200 characters, `question` 2,000, `projectName`
200, each step `title` 200, and each step `text` 4,096. Unknown fields, invalid
IDs/ranges, missing sources, binary data, foreign BOMs, null bytes (sources
must be valid UTF-8 with at most an optional UTF-8 BOM), symlinks inside the
package, and absolute, escaping, or malformed relative source paths (including
`.`, `..`, or empty path components) are rejected. Sources are read
component-by-component through open descriptors so hash and content come from
the same bytes; limits also apply to files growing while read.

On macOS, **File → Open code explanation…** starts the same controller job (on
Linux: **Tools → Open saved code question …**). Step list, **Back**, **Next**,
**Pause**, **End**, and **Return** remain visible. User selection
or scrolling pauses playback and invalidates pending navigation. Code and
explanation font sizes stay separate and local. Reopening starts at step one
with fresh runtime IDs and needs only the package—no AI, no checkout, and no
working-copy edits. Saved explanation content keeps the package language while
the player UI follows the app language.

From 1.243.20, an explanation opened via the application menu of a loaded
project (**File → Open code explanation…** on macOS, **Tools → Open saved code
question …** on Linux) offers an explicit jump to the current project file. The relative package path
is only a snapshot name; the jump binds to the original project, identical
original bytes, and matching editor buffer. When bytes differ, Fastra opens a
read-only comparison against the current saved version. The local API continues
to address the frozen session.

An explanation is prepared text: hash binding and accurate highlighting do not
prove technical correctness. Commit reviews, Git OIDs, audio, and mutating
automation are outside this player's scope.

## Provenance-Bound Handoff

Automatic Linux jump selections do not claim `PRIMARY`; native text selection
stays visible and copyable via Ctrl+C. User input in the window re-enables
normal `PRIMARY` updates and continues to interrupt pending jumps. Unchanged GTK
mark notifications do not count as exploration.

From 1.137.0, `sourceSnapshot` extends the existing `snapshot` request. Clients
check `sourceSnapshotSchemaVersion: 1` in capabilities. Transport version stays
1 and existing requests remain unchanged.

`sourceSnapshotTextEncodings` lists the explicitly supported decoders: `utf-8`,
`utf-16-le`, `utf-16-be`, `windows-1252`, `iso-8859-1`, and `mac-roman`. Only
`sourceSnapshot` may pass optional `textEncoding` with one of these values.
When omitted, existing `FileLoader` detection applies; `auto` is not a decoder
name in the receiver protocol. Older receivers without the capability reject new
request keys. Any detected file BOM must match an explicitly selected encoding.
Raw bytes stay unchanged, and confirmation reports raw-byte SHA, SHA-256 of the
actually decoded text, and verified UTF-16 selection. A second in-content BOM
and original line separators remain part of the text. File size, provenance, and
cancellation limits remain unchanged.

In addition to `path`, `sha256`, `location`, and `length`, `provenance` is
required. `path` names the original or materialized leaf file to adopt; its hash
binds exact bytes including BOM (leaf limit stays 262,144 bytes). All nested
objects reject unknown fields and `null`:

| Field in `provenance` | Contract |
| --- | --- |
| `schemaVersion` | integer `1` |
| `runID` | search run UUID |
| `kind` | `original` or `archiveMaterialization` |
| `hitIdentity` | `filesystemPath`, `archiveMembers`, `archiveMemberBytes` |
| `sourceGeneration` | `device`, `inode`, `size`, `modificationSeconds`, `modificationNanoseconds`, `changeSeconds`, `changeNanoseconds` |
| `archiveBinding` | original: `notApplicable`; archive: `sha256` or explicit `generation` |
| `outerSHA256` | only for archive binding `sha256`: 64 lowercase hex characters |
| `positionBinding` | `exactUTF16` or `unboundHit` |
| `searchEvidence` | optional sender evidence, at most 4,096 UTF-8 bytes |

`filesystemPath` is the absolute path of the original file or outer archive.
Original files require the same standardized path as `path` and two empty member
lists. Archives require non-empty member lists of equal length: up to 32 levels,
at most 4,096 bytes per name or byte identity. `archiveMemberBytes` holds
canonical Base64 of lossless member name bytes. Valid UTF-8 names must match
display names; for invalid bytes, byte identity is authoritative. `!/` is not a
delimiter rule; the member chain is transmitted as individual elements rather
than parsed from a display path.

`sourceGeneration` describes the outer file object. `device`, `inode`, and
`size` are non-negative integers; timestamps split into Unix seconds and
nanoseconds (`0..999999999`). Python senders can split `st_mtime_ns` and
`st_ctime_ns` via `divmod(value, 1000000000)`. Numbers must round-trip losslessly
through JSON. Fastra verifies generation before and after leaf adoption against
both the open regular file object and the re-resolved source path; a swapped
source yields `stale`.

With `sha256`, Fastra additionally verifies the outer archive hash before and
after adoption (`maximumOuterArchiveBytes` is 67,108,864 bytes). Verification
reads in bounded chunks and is cancellable; larger, missing, or inaccessible
strong sources yield `sourceUnavailable`. Fastra never silently downgrades to
`generation`. A sender may explicitly select `generation` for an accessible
larger archive, and the view displays the weaker binding; generation alone does
not prove historical byte identity.

Even a verified outer hash does not prove that the leaf file came from the
stated archive member. Member mapping and cache freshness remain the sender's
responsibility; Fastra never re-extracts archives. The leaf content itself is
always hashed byte-for-byte. Line numbers from another decoder are not UTF-16
coordinates: `exactUTF16` requires a position confirmed by the sender on the
identically decoded leaf. Without that position binding, senders must pass
`unboundHit` with `location: 0, length: 0`; the view explains that it starts at
the beginning and search evidence never triggers a guessed jump.

Fastra copies raw bytes asynchronously into its own private, marked session
directory, loads and verifies that copy, and observes the real text view. Only
`state: ready` **and** `adopted: true` confirm independent adoption; afterwards
the sender may delete its temporary file. Job status and session/document
inventory include `provenance`; the visible provenance banner shows read-only
state, full member chain, and binding strength.

Errors and cancellation delete unconfirmed copies; closing the session or app
removes confirmed copies. Orphaned roots after a crash are cleaned up only when
their naming scheme, marker, and exited owner PID all match. Symlink roots,
unmarked directories, and live instances are never touched. Adopted sessions are
not restored; durable explanation artifacts must store their required sources
explicitly.

> Historical release verification logs and bundle-size measurements are recorded
> in [LOCAL-CONTROL.md (German)](LOCAL-CONTROL.md).
