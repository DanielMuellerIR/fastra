#!/usr/bin/env python3
"""Erzeugt ein lokales Commit-Review-Paket aus eindeutigen Textankern."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

MANIFEST_BYTES = 65_536
BLOB_BYTES = 262_144
TOTAL_BYTES = 2 * 1024 * 1024


def git(root, *arguments, limit=1024 * 1024):
    environment = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    environment.update(GIT_OPTIONAL_LOCKS="0", GIT_NO_LAZY_FETCH="1", GIT_ALLOW_PROTOCOL="",
                       GIT_TERMINAL_PROMPT="0", GIT_LITERAL_PATHSPECS="1")
    with tempfile.TemporaryFile() as output:
        subprocess.run(["git", "--no-pager", "--no-replace-objects", "-c", "core.fsmonitor=false",
                        "-C", str(root), *arguments], stdin=subprocess.DEVNULL,
                       stdout=output, stderr=subprocess.PIPE, timeout=5, check=True, env=environment)
        output.seek(0)
        data = output.read(limit + 1)
    if len(data) > limit:
        raise ValueError("Git output exceeds the review limit")
    return data


def single_line(data):
    if not data.endswith(b"\n"):
        raise ValueError("Git did not return the expected value")
    return data[:-1].decode("utf-8")


def change_sources(raw, oid_length):
    if not raw:
        return []
    if not raw.endswith(b"\0"):
        raise ValueError("Incomplete Git change list")
    fields = iter(raw[:-1].split(b"\0"))
    changes = []
    for header in fields:
        if len(changes) >= 128:
            raise ValueError("More than 128 changed files")
        old_mode, new_mode, old_id, new_id, status = header[1:].split()
        before_path = next(fields)
        after_path = next(fields) if status.startswith((b"R", b"C")) else before_path
        def source(mode, oid, path):
            if mode != b"000000" and len(oid) == oid_length:
                return mode, oid.decode("ascii"), path
            if mode == b"000000":
                return None
            raise ValueError("Git returned an unexpected object ID")
        changes.append((source(old_mode, old_id, before_path), source(new_mode, new_id, after_path)))
    return changes


def read_source(root, source):
    if source is None:
        return None, "", 0
    mode, oid, path = source
    if mode not in (b"100644", b"100755"):
        raise ValueError("Review sources must be regular Git files")
    size = int(single_line(git(root, "cat-file", "-s", oid)))
    if not 0 <= size <= BLOB_BYTES:
        raise ValueError("A Git file version exceeds 256 KiB")
    data = git(root, "cat-file", "blob", oid, limit=BLOB_BYTES)
    if len(data) != size or b"\0" in data:
        raise ValueError("A Git file version is not supported UTF-8 text")
    return {"path": path.decode("utf-8"), "blobOID": oid, "sha256": hashlib.sha256(data).hexdigest()}, \
        data.decode("utf-8-sig"), size


def read_findings(path):
    with path.open("rb") as stream:
        raw = stream.read(MANIFEST_BYTES + 1)
    if len(raw) > MANIFEST_BYTES:
        raise ValueError("Findings file exceeds 64 KiB")
    findings = json.loads(raw)
    if not isinstance(findings, list) or not 1 <= len(findings) <= 12:
        raise ValueError("Specify one to twelve findings")
    for item in findings:
        if not isinstance(item, dict) or set(item) != {"path", "side", "needle", "title", "text"}:
            raise ValueError("Each finding needs path, side, needle, title and text")
        if not all(isinstance(value, str) and value.strip() and "\0" not in value for value in item.values()):
            raise ValueError("Finding values must be nonempty text")
        if item["side"] not in ("old", "new"):
            raise ValueError("Finding side must be old or new")
        if len(item["title"].encode()) > 800 or len(item["text"].encode()) > 16_384:
            raise ValueError("Finding title or text exceeds the review limit")
    return findings


def build(root, commit, parent, title, notes):
    root = root.resolve(strict=True)
    if single_line(git(root, "rev-parse", "--show-toplevel")) != str(root):
        raise ValueError("Use the checkout root as --repository")
    git_directory = Path(single_line(git(root, "rev-parse", "--path-format=absolute", "--git-common-dir"))).resolve(strict=True)
    identity = git_directory.stat()
    object_format = single_line(git(root, "rev-parse", "--show-object-format"))
    width = {"sha1": 40, "sha256": 64}[object_format]
    if not all(re.fullmatch(r"[a-f0-9]{%d}" % width, oid) for oid in [commit] + ([parent] if parent else [])):
        raise ValueError("Use complete lowercase commit and parent IDs")
    if single_line(git(root, "cat-file", "-t", commit)) != "commit":
        raise ValueError("The exact object must be a commit")
    parents = []
    for line in git(root, "cat-file", "commit", commit).split(b"\n")[1:]:
        if not line.startswith(b"parent "):
            break
        parents.append(line[7:].decode("ascii"))
    if not ((parent is None and not parents) or parent in parents):
        raise ValueError("--parent must name an actual parent or empty for a root commit")
    changes = change_sources(git(root, "diff-tree", "--no-commit-id", "--raw", "--no-abbrev", "--no-ext-diff",
                                 "--no-textconv", "-r", "-z", "-M", parent or "--root", commit, "--"), width)
    files, bindings, findings = [], {}, []
    total = 0
    for note in notes:
        side = 0 if note["side"] == "old" else 1
        path = note["path"].encode()
        matches = [index for index, pair in enumerate(changes) if pair[side] and pair[side][2] == path]
        if len(matches) != 1:
            raise ValueError(f"No unique changed source for {note['path']!r} on the {note['side']} side")
        index = matches[0]
        if index not in bindings:
            if len(files) >= 8:
                raise ValueError("More than eight bound file pairs")
            old, new = (read_source(root, source) for source in changes[index])
            total += old[2] + new[2]
            if total > TOTAL_BYTES:
                raise ValueError("Bound versions exceed 2 MiB in total")
            bindings[index] = (len(files), [old[1], new[1]])
            files.append({"old": old[0], "new": new[0]})
        file_number, texts = bindings[index]
        text = texts[side]
        start = text.find(note["needle"])
        if start < 0 or text.find(note["needle"], start + 1) >= 0:
            raise ValueError(f"The text anchor in {note['path']!r} is missing or ambiguous")
        findings.append(dict(file=file_number, side=note["side"], title=note["title"], text=note["text"],
                             location=len(text[:start].encode("utf-16-le")) // 2,
                             length=len(note["needle"].encode("utf-16-le")) // 2))
    if not title.strip() or "\0" in title or len(title.encode()) > 800:
        raise ValueError("Specify a nonempty review title of at most 800 bytes")
    return dict(schemaVersion=1, title=title, repository=dict(
        workTree=str(root), gitDirectory=str(git_directory), device=str(identity.st_dev),
        inode=str(identity.st_ino), objectFormat=object_format),
        commitOID=commit, parentOID=parent, files=files, findings=findings)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repository", type=Path, required=True)
    parser.add_argument("--commit", required=True, help="complete commit ID")
    parser.add_argument("--parent", required=True, help="complete parent ID, or empty for a root commit")
    parser.add_argument("--title", required=True)
    parser.add_argument("--findings", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        notes = read_findings(args.findings)
        parent = None if args.parent == "empty" else args.parent
        value = build(args.repository, args.commit, parent, args.title, notes)
        data = (json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode()
        if len(data) > MANIFEST_BYTES:
            raise ValueError("Review manifest exceeds 64 KiB")
        with tempfile.NamedTemporaryFile(dir=args.output.parent) as output:
            output.write(data)
            output.flush()
            os.link(output.name, args.output)
    except (OSError, ValueError, KeyError, StopIteration, subprocess.SubprocessError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
