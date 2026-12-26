#!/usr/bin/env python3
"""Windows-Update aus den beiden veröffentlichten, geprüften Setup-Archiven."""
import argparse
import hashlib
import json
from pathlib import Path
import plistlib
import re
import subprocess
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools/linux-package"))
from feed import MAX_PACKAGE, PUBLIC_KEY, REPOSITORY, verify_signature, version
from verify import digest


def prepare(directory, candidate):
    version(candidate)
    info = plistlib.loads((ROOT / "app/Info.plist").read_bytes())
    if candidate != info["CFBundleShortVersionString"] or info["SUPublicEDKey"] != PUBLIC_KEY:
        raise ValueError("Version oder öffentlicher Schlüssel stimmt nicht überein.")
    date = info["FastraVersionDate"]
    sums = {}
    for line in (directory / "SHA256SUMS.txt").read_text(encoding="ascii").splitlines():
        match = re.fullmatch(r"([a-f0-9]{64})  ([^/\\]+)", line)
        if not match or match[2] in sums:
            raise ValueError("Ungültige oder doppelte Windows-Prüfsumme.")
        sums[match[2]] = match[1]
    packages = {}
    for arch in ("arm64", "x64"):
        name = f"Fastra-{candidate}-windows-{arch}-setup.zip"
        path = directory / name
        size = path.stat().st_size
        if not 0 < size <= MAX_PACKAGE or digest(path) != sums.get(name):
            raise ValueError(f"Größe oder Prüfsumme falsch: {name}")
        with zipfile.ZipFile(path) as archive:
            if len(set(archive.namelist())) != len(archive.namelist()):
                raise ValueError(f"Doppelte Einträge: {name}")
            manifest = archive.getinfo("setup.json")
            payload = archive.getinfo("payload.zip")
            if manifest.file_size > 16384 or not 0 < payload.file_size <= MAX_PACKAGE:
                raise ValueError(f"Ungültige Installationsdaten: {name}")
            expected = {"version": candidate, "date": date, "arch": arch,
                        "size": payload.file_size, "sha256": hashlib.sha256(archive.read(payload)).hexdigest()}
            if json.loads(archive.read(manifest)) != expected:
                raise ValueError(f"Installationsdaten passen nicht zum Release: {name}")
        packages[arch] = {"url": f"https://github.com/{REPOSITORY}/releases/download/v{candidate}/{name}",
                          "sha256": sums[name], "size": size}
    # Das Windows-Format signiert kompaktes JSON ohne abschließenden Zeilenumbruch.
    return json.dumps({"version": candidate, "date": date, "packages": packages},
                      sort_keys=True, separators=(",", ":")).encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("version")
    parser.add_argument("--signer", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    message = args.directory / "manifest.json"
    if not args.signer and not args.output:
        message.write_bytes(prepare(args.directory, args.version))
        return
    if not args.signer or not args.output:
        parser.error("--signer und --output gehören zusammen")
    raw = message.read_bytes()
    if raw != prepare(args.directory, args.version):
        raise ValueError("Das Windows-Manifest stimmt nicht mit den Paketen überein.")
    data = json.loads(raw)
    try:
        result = subprocess.run([str(args.signer), "--ed-key-file", "-", "-p", str(message)],
                                check=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                timeout=30, text=True)
    except subprocess.SubprocessError:
        raise SystemExit("Windows-Manifest konnte nicht signiert werden.") from None
    signature = result.stdout.strip()
    verify_signature(raw, signature, PUBLIC_KEY)
    data["signature"] = signature
    with args.output.open("x", encoding="utf-8") as output:
        json.dump(data, output, sort_keys=True, indent=2)


if __name__ == "__main__":
    main()
