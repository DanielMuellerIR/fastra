#!/usr/bin/env python3
"""Erstellt und prüft das signierte Manifest des Linux-Updatekanals."""
import argparse
import base64
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

REPOSITORY = "DanielMuellerIR/fastra"
FEED = f"https://github.com/{REPOSITORY}/releases/download/linux-stable/linux-feed.json"
MAX_FEED = 32 * 1024
MAX_PACKAGE = 512 * 1024 * 1024
PUBLIC_KEY = "Yo814iJMK/ZhDswOUNHuY+fW7ZxD3fRz9jFJRxnPeYY="


def version(value):
    if not isinstance(value, str) or not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", value):
        raise ValueError("Invalid release version")
    return tuple(map(int, value.split(".")))


def package_name(value):
    version(value)
    return f"fastra-{value}-linux-x86_64.tar.gz"


def package_url(value):
    return f"https://github.com/{REPOSITORY}/releases/download/v{value}/{package_name(value)}"


def verify_signature(payload, signature, public_key):
    key = base64.b64decode(public_key, validate=True)
    proof = base64.b64decode(signature, validate=True)
    if len(key) != 32 or len(proof) != 64:
        raise ValueError("Invalid update signature")
    with tempfile.TemporaryDirectory(prefix="fastra-feed-") as directory:
        path = Path(directory)
        # DER SubjectPublicKeyInfo (Ed25519) mit dem im Paket verankerten Schlüssel.
        (path / "key").write_bytes(bytes.fromhex("302a300506032b6570032100") + key)
        (path / "message").write_bytes(payload)
        (path / "signature").write_bytes(proof)
        result = subprocess.run(
            ["openssl", "pkeyutl", "-verify", "-pubin", "-keyform", "DER",
             "-inkey", str(path / "key"), "-rawin", "-in", str(path / "message"),
             "-sigfile", str(path / "signature")],
            capture_output=True, timeout=10,
        )
        if result.returncode:
            raise ValueError("Invalid update signature")


def read_feed(raw, public_key=PUBLIC_KEY):
    if len(raw) > MAX_FEED:
        raise ValueError("Update manifest exceeds size limit")
    envelope = json.loads(raw)
    if (not isinstance(envelope, dict) or set(envelope) != {"payload", "signature"}
            or not isinstance(envelope["payload"], str) or not isinstance(envelope["signature"], str)):
        raise ValueError("Invalid update envelope")
    payload = envelope["payload"].encode()
    verify_signature(payload, envelope["signature"], public_key)
    data = json.loads(payload)
    if (not isinstance(data, dict) or type(data.get("schema")) is not int or data["schema"] != 1
            or data.get("product") != "fastra" or data.get("arch") != "x86_64"
            or data.get("package") != "tar.gz"):
        raise ValueError("Invalid Linux update identity")
    candidate = data.get("version")
    if (data.get("url") != package_url(candidate)
            or type(data.get("size")) is not int or not 0 < data["size"] <= MAX_PACKAGE
            or not isinstance(data.get("sha256"), str) or not re.fullmatch(r"[0-9a-f]{64}", data["sha256"])):
        raise ValueError("Invalid signed update package")
    return data


def package_manifest(archive, candidate):
    original = archive.stat()
    if archive.name != package_name(candidate) or not 0 < original.st_size <= MAX_PACKAGE:
        raise ValueError("Invalid Linux release archive")
    import install
    import verify
    with tempfile.TemporaryDirectory(prefix="fastra-release-feed-") as directory:
        runtime = install.unpack(archive, Path(directory))
        built = verify.runtime(runtime)
        if built.get("version") != candidate or built.get("architecture") != "x86_64" or built.get("native_runtime"):
            raise ValueError("Linux archive does not match the release")
    with archive.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    latest = archive.stat()
    if (original.st_ino, original.st_size, original.st_mtime_ns) != (latest.st_ino, latest.st_size, latest.st_mtime_ns):
        raise ValueError("Linux archive changed during verification")
    return {"schema": 1, "product": "fastra", "arch": "x86_64", "package": "tar.gz",
            "version": candidate, "url": package_url(candidate), "size": original.st_size,
            "sha256": digest}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("version")
    parser.add_argument("output", type=Path)
    parser.add_argument("--signer", type=Path, required=True, help="Sparkles sign_update")
    key = parser.add_mutually_exclusive_group(required=True)
    key.add_argument("--account", help="Sparkle-Konto im Login-Schlüsselbund")
    key.add_argument("--key-stdin", action="store_true", help="Sparkle-Schlüssel über eine geschützte Pipe")
    args = parser.parse_args()
    payload = json.dumps(package_manifest(args.archive, args.version), sort_keys=True) + "\n"
    with tempfile.TemporaryDirectory(prefix="fastra-sign-feed-") as directory:
        manifest = Path(directory) / "manifest.json"
        manifest.write_text(payload, encoding="utf-8")
        key_source = ["--ed-key-file", "-"] if args.key_stdin else ["--account", args.account]
        try:
            result = subprocess.run(
                [str(args.signer.resolve()), *key_source, "-p", str(manifest)],
                stdin=sys.stdin if args.key_stdin else subprocess.DEVNULL,
                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, check=True, text=True, timeout=30,
            )
        except subprocess.SubprocessError:
            # Der Signierer kann bei einem ungültigen Schlüssel dessen Rohtext melden.
            raise SystemExit("Das Linux-Update-Manifest konnte nicht signiert werden.") from None
        signature = result.stdout.strip()
    raw = json.dumps({"payload": payload, "signature": signature}) + "\n"
    read_feed(raw.encode())
    with args.output.open("x", encoding="utf-8") as output:
        output.write(raw)


if __name__ == "__main__":
    main()
