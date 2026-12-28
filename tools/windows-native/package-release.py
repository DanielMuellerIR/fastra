#!/usr/bin/env python3
"""Erzeugt Programm- und Quell-ZIPs, Prüfsummen und den Update-Feed."""

import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from urllib.parse import unquote, urlsplit
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from common import ENVIRONMENTS, LAUNCHER, ROOT, WEBVIEW, metadata, run_cli, sha256, write_json
from source_bundle import source_entries

SCRIPTS = ("install.ps1", "install.cmd", "uninstall.ps1", "uninstall.cmd", "install-common.ps1")


def write_zip(path, date, entries):
    timestamp = (*map(int, date.split("-")), 0, 0, 0)
    with ZipFile(path, "w", compression=ZIP_DEFLATED, compresslevel=9) as archive:
        for name, source in sorted(entries.items()):
            if source is None:
                archive.writestr(ZipInfo(name, timestamp), b"")
                continue
            info = ZipInfo(name, timestamp)
            info.create_system = 0
            info.compress_type = ZIP_DEFLATED
            info.file_size = source.stat().st_size
            with source.open("rb") as stream, archive.open(info, "w") as member:
                shutil.copyfileobj(stream, member)


def create_packages(args, arch, version, date, temp):
    binaries = args.binaries / arch
    stamp = json.loads((binaries / "build.json").read_text(encoding="utf-8-sig"))
    if stamp != {"version": version, "date": date, "arch": arch}:
        raise ValueError(f"Build-Metadaten stimmen nicht: {binaries / 'build.json'}")
    bundle = temp / "bundle"
    arguments = [
        sys.executable, str(Path(__file__).with_name("collect-runtime.py")),
        "--arch", arch, "--output", str(bundle), "--binaries", str(binaries),
        "--runtime", str(args.runtime / arch), "--msys-root", str(args.msys_root),
        "--webview2", str(args.webview2_root / f"win-{arch}" / "native" / WEBVIEW),
        "--webview2-license", str(args.webview2_license),
    ]
    overrides = args.license_overrides
    if overrides is None:
        default_overrides = Path(__file__).with_name("license-overrides")
        if default_overrides.is_dir():
            overrides = default_overrides
    if overrides:
        arguments.extend(("--license-overrides", str(overrides)))
    subprocess.run(arguments, check=True)

    entries = {path.relative_to(bundle).as_posix(): path
               for path in bundle.rglob("*") if path.is_file()}
    name = f"Fastra-{version}-windows-{arch}"
    portable = temp / f"{name}-portable.zip"
    write_zip(portable, date, {**entries, ".portable": None})
    launcher = entries.pop(LAUNCHER)
    payload = temp / "payload.zip"
    write_zip(payload, date, {
        LAUNCHER: launcher,
        **{f"version/{name}": path for name, path in entries.items()},
    })
    manifest = temp / "setup.json"
    write_json(manifest, {"version": version, "date": date, "arch": arch,
                          "sha256": sha256(payload), "size": payload.stat().st_size})
    setup = temp / f"{name}-setup.zip"
    write_zip(setup, date, {
        "payload.zip": payload, "setup.json": manifest,
        **{script: ROOT / "windows" / script for script in SCRIPTS},
    })
    result = [portable, setup]
    if args.msys_source_lock:
        sources = temp / f"{name}-sources.zip"
        write_zip(sources, date, source_entries(args, bundle, arch, version, date, result, temp))
        result.append(sources)
    shutil.rmtree(bundle)
    return result


def valid_base_url(value, offline_test):
    url = urlsplit(value)
    decoded_path = unquote(url.path)
    if (re.search(r"[\x00-\x20\x7f\\]", value)
            or re.search(r"[\x00-\x1f\x7f\\]", decoded_path)
            or "?" in value or "#" in value or url.username is not None):
        return False
    if url.scheme == "https":
        return bool(url.hostname)
    return (offline_test and value.lower().startswith("file:///") and not url.netloc
            and re.fullmatch(r"/[A-Za-z]:/[^:]*", decoded_path) is not None
            and re.match(r"^/[A-Za-z]:/", url.path) is not None)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--arch", choices=ENVIRONMENTS, action="append", required=True)
    for name in ("binaries", "runtime", "msys-root", "webview2-root", "webview2-license", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--base-url", required=True)
    parser.add_argument("--license-overrides", type=Path)
    parser.add_argument("--source-cache", type=Path, default=ROOT / "windows/out/sources")
    parser.add_argument("--msys-source-lock", type=Path)
    parser.add_argument("--webview2-package", type=Path)
    parser.add_argument("--signing-key", type=Path)
    parser.add_argument("--openssl", default="openssl")
    parser.add_argument("--offline-test", action="store_true", help="Lokale Windows-Dateipfade für Offline-Tests erlauben")
    args = parser.parse_args()
    if not valid_base_url(args.base_url, args.offline_test):
        parser.error("--base-url erwartet HTTPS oder mit --offline-test einen lokalen Windows-Laufwerkspfad")
    if args.signing_key and set(args.arch) != set(ENVIRONMENTS):
        parser.error("Zum Signieren müssen beide Architekturen vorliegen.")
    if bool(args.msys_source_lock) != bool(args.webview2_package):
        parser.error("--msys-source-lock und --webview2-package gehören zusammen.")
    version, date = metadata()
    if args.output.exists() and (not args.output.is_dir() or any(args.output.iterdir())):
        raise ValueError(f"Release-Ziel muss leer sein: {args.output}")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".release-", dir=args.output.parent) as temporary:
        temp = Path(temporary)
        release = temp / "release"
        release.mkdir()
        files = []
        packages = {}
        for arch in sorted(set(args.arch)):
            portable, setup, *sources = create_packages(args, arch, version, date, temp)
            files.extend([portable, setup, *sources])
            packages[arch] = {"url": f"{args.base_url.rstrip('/')}/{setup.name}",
                              "sha256": sha256(setup), "size": setup.stat().st_size}
        # Einzelarchitektur-Builds dienen VM-Checks. Ein Release-Feed enthält beide.
        if set(packages) == set(ENVIRONMENTS):
            feed = temp / "windows-feed.json"
            write_json(feed, {"version": version, "date": date, "packages": packages})
            if args.signing_key:
                signing = [sys.executable, str(ROOT / "windows/sign-feed.py"), "sign",
                           str(feed), "--key", str(args.signing_key), "--openssl", args.openssl]
                if args.offline_test:
                    signing.append("--offline-test")
                subprocess.run(signing, check=True)
            files.append(feed)
        sums = temp / "SHA256SUMS.txt"
        sums.write_text("".join(f"{sha256(path)}  {path.name}\n"
                                for path in sorted(files)), encoding="ascii", newline="\n")
        for path in [*files, sums]:
            path.rename(release / path.name)
        # Feed, Prüfsummen und Pakete werden gemeinsam sichtbar. rmdir
        # schlägt fehl, falls inzwischen ein anderer Build publiziert hat.
        if args.output.exists():
            args.output.rmdir()
        release.rename(args.output)
    print(args.output)


if __name__ == "__main__":
    run_cli(main)
