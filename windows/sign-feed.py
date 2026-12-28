#!/usr/bin/env python3
"""Signiert und prüft Windows-Feeds mit OpenSSL und Ed25519."""

import argparse
import base64
import hashlib
import json
import re
import subprocess
import tempfile
from datetime import date
from pathlib import Path
from urllib.parse import unquote, urlsplit

from setup_archive import MAX_ARCHIVE, read_json, safe_name, verify_setup

# ASN.1 SubjectPublicKeyInfo: Ed25519-OID und 32 Byte öffentlicher Schlüssel.
ED25519_SPKI = bytes.fromhex("302a300506032b6570032100")


def canonical(feed):
    return json.dumps(feed, ensure_ascii=False, sort_keys=True, separators=(",", ":"),
                      allow_nan=False).encode("utf-8")


def validate_package_url(value, offline_test, setup_name, allow_payload):
    url = urlsplit(value)
    decoded_path = unquote(url.path, errors="strict")
    if (re.search(r"[\x00-\x20\x7f\\]", value)
            or re.search(r"[\x00-\x1f\x7f\\]", decoded_path)
            or "?" in value or "#" in value or url.username is not None):
        return False
    name = decoded_path.rsplit("/", 1)[-1]
    if url.scheme == "https":
        return bool(url.hostname and url.path.startswith("/") and name == setup_name)
    return (offline_test and (name == setup_name or allow_payload and name == "payload.zip") and value.lower().startswith("file:///") and not url.netloc
            and re.fullmatch(r"/[A-Za-z]:/[^:]+", decoded_path) is not None
            and re.match(r"^/[A-Za-z]:/", url.path) is not None
            and safe_name(decoded_path[4:]))


def validate(feed, offline_test=False, allow_payload=False):
    if set(feed) != {"version", "date", "packages"}:
        raise ValueError("Feed-Felder müssen version, date und packages sein.")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", feed["version"]) or len(feed["version"]) > 64:
        raise ValueError("Ungültige Produktversion.")
    if date.fromisoformat(feed["date"]).isoformat() != feed["date"]:
        raise ValueError("Ungültiges Versionsdatum.")
    if set(feed["packages"]) != {"arm64", "x64"}:
        raise ValueError("Der Feed muss ARM64 und x64 enthalten.")
    for arch, package in feed["packages"].items():
        if set(package) != {"url", "sha256", "size"}:
            raise ValueError(f"Ungültige Paketfelder für {arch}.")
        name = f"Fastra-{feed['version']}-windows-{arch}-setup.zip"
        if not validate_package_url(package["url"], offline_test, name, allow_payload):
            raise ValueError(f"Ungültige Paket-URL für {arch}.")
        if not re.fullmatch(r"[0-9a-f]{64}", package["sha256"]):
            raise ValueError(f"Ungültiger SHA-256 für {arch}.")
        if type(package["size"]) is not int or not 0 < package["size"] <= MAX_ARCHIVE:
            raise ValueError(f"Ungültige Paketgröße für {arch}.")


def openssl(program, *arguments, **kwargs):
    return subprocess.run([program, *arguments], check=True, **kwargs)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("sign", "verify"))
    parser.add_argument("feed", type=Path)
    parser.add_argument("--key", type=Path, required=True, help="PEM: privater Schlüssel für sign, öffentlicher für verify")
    parser.add_argument("--openssl", default="openssl")
    parser.add_argument("--offline-test", action="store_true", help="Lokale Windows-Dateipfade für Offline-Tests erlauben")
    args = parser.parse_args()
    feed = read_json(args.feed.read_text(encoding="utf-8"), args.feed)
    signature = feed.pop("signature", None)
    validate(feed, args.offline_test, allow_payload=args.action == "verify")
    if args.action == "sign":
        for arch, package in feed["packages"].items():
            name = f"Fastra-{feed['version']}-windows-{arch}-setup.zip"
            path = args.feed.parent / name
            with path.open("rb") as stream:
                digest = hashlib.file_digest(stream, "sha256").hexdigest()
            if path.stat().st_size != package["size"] or digest != package["sha256"]:
                raise ValueError(f"Paket passt nicht zum Feed: {name}")
            verify_setup(path, feed["version"], feed["date"], arch)
    with tempfile.TemporaryDirectory(prefix=".sign-feed-", dir=args.feed.parent) as temp:
        directory = Path(temp)
        message = directory / "message"
        raw_signature = directory / "signature"
        public = directory / "public.der"
        message.write_bytes(canonical(feed))
        input_mode = ["-pubin"] if args.action == "verify" else []
        openssl(args.openssl, "pkey", *input_mode, "-in", str(args.key), "-pubout",
                "-outform", "DER", "-out", str(public))
        key = public.read_bytes()
        if len(key) != len(ED25519_SPKI) + 32 or not key.startswith(ED25519_SPKI):
            raise ValueError("OpenSSL-Schlüssel ist kein Ed25519-Schlüssel.")
        if args.action == "sign":
            openssl(args.openssl, "pkeyutl", "-sign", "-rawin", "-inkey", str(args.key),
                    "-in", str(message), "-out", str(raw_signature))
        else:
            if signature is None:
                raise ValueError("Feed enthält keine Signatur.")
            raw_signature.write_bytes(base64.b64decode(signature, validate=True))
        value = raw_signature.read_bytes()
        if len(value) != 64:
            raise ValueError("Ungültige Ed25519-Signaturlänge.")
        openssl(args.openssl, "pkeyutl", "-verify", "-rawin", "-pubin", "-keyform", "DER",
                "-inkey", str(public), "-in", str(message), "-sigfile", str(raw_signature))
        if args.action == "sign":
            feed["signature"] = base64.b64encode(value).decode("ascii")
            result = directory / "feed"
            result.write_text(json.dumps(feed, indent=2, sort_keys=True) + "\n",
                              encoding="utf-8", newline="\n")
            result.replace(args.feed)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
