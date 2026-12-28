#!/usr/bin/env python3
"""Windows-Update aus den beiden veröffentlichten, geprüften Setup-Archiven."""
import argparse
import hashlib
import json
from pathlib import Path
from pathlib import PurePosixPath
import plistlib
import re
import subprocess
import sys
from zipfile import ZipFile
from setup_archive import MAX_ARCHIVE, check_names, read_json, read_member, verify_setup
from common import ROOT, RUNTIME_PATCHES, RUNTIME_RECIPE, RUNTIME_SOURCES, runtime_source
from runtime_provenance import valid_digest, valid_packages
from source_bundle import MSYS_RECIPE, SOURCE_FILENAME, verify_msys_archive

sys.path.insert(0, str(ROOT / "tools/linux-package"))
from feed import PUBLIC_KEY, REPOSITORY, verify_signature, version
from verify import digest


def verify_source_contents(archive, report, release, runtime_raw):
    runtime_name = "runtime-manifest.json"
    if read_member(archive, runtime_name, 1024 * 1024) != runtime_raw:
        raise ValueError("Das Quellarchiv enthält ein anderes Runtime-Manifest als das Setup.")
    runtime = read_json(runtime_raw, runtime_name)
    sources = {name: runtime_source(name) for name in RUNTIME_SOURCES}
    patches = {path.name: digest(path) for path in RUNTIME_PATCHES}
    recipe = runtime.get("recipe", {})
    packages = runtime.get("msys2_packages")
    if (runtime.get("schema") != 1
            or any(runtime.get(key) != value for key, value in release.items())
            or runtime.get("sources") != sources or runtime.get("patches") != patches
            or set(recipe) != set(RUNTIME_RECIPE) or not all(map(valid_digest, recipe.values()))
            or runtime.get("gtk_reuse_sha256") is not None
            or not valid_packages(packages)):
        raise ValueError("Das Runtime-Manifest enthält keine vollständigen Angaben zum Quellstand.")
    files = report["files"]
    required = {f"upstream/gnome/{source['file']}": source["sha256"]
                for source in sources.values()}
    required.update({path.relative_to(ROOT).as_posix(): patches[path.name]
                     for path in RUNTIME_PATCHES})
    required.update({f"tools/windows-native/{name}": recipe[name] for name in RUNTIME_RECIPE})
    supporting = {"README.md", "Cargo.lock", "LICENSE", "windows/build.ps1",
                  "THIRD-PARTY-NOTICES.md", "msys2-toolchain.json", "licenses/WebView2-SDK.txt",
                  *(f"licenses/{name}/COPYING" for name in sources)}
    if (any(files.get(name) != expected for name, expected in required.items())
            or not supporting.issubset(files)
            or any(not archive.getinfo(name).file_size for name in supporting)):
        raise ValueError("GNOME-Quellen, Build-Skripte oder Patches fehlen oder passen nicht zum Release.")
    msys = report.get("msys2")
    if not isinstance(msys, dict) or msys.keys() != packages.keys():
        raise ValueError("MSYS2-Quellzuordnung ist unvollständig.")
    archives = set()
    for package, version in packages.items():
        row = msys[package]
        name = row.get("archive", "")
        if (row.get("version") != version or not MSYS_RECIPE.fullmatch(row.get("recipe", ""))
                or not name.startswith("upstream/msys2/")
                or not SOURCE_FILENAME.fullmatch(name.removeprefix("upstream/msys2/"))
                or name not in files):
            raise ValueError(f"MSYS2-Quellen fehlen für {package} {version}.")
        archives.add(name)
    for name in sorted(archives):
        with archive.open(name) as stream:
            verify_msys_archive(stream, name)


def verify_sources(directory, name, release, sums, runtime_raw):
    source_name = f"{name}-sources.zip"
    path = directory / source_name
    if digest(path) != sums.get(source_name):
        raise ValueError(f"Prüfsumme falsch: {source_name}")
    portable = f"{name}-portable.zip"
    if digest(directory / portable) != sums.get(portable):
        raise ValueError(f"Prüfsumme falsch: {portable}")
    setup = f"{name}-setup.zip"
    programs = {portable: sums[portable], setup: sums[setup]}
    with ZipFile(path) as archive:
        check_names(archive)
        name = "source-manifest.json"
        report = read_json(read_member(archive, name, 1024 * 1024), name)
        if (report.get("schema") != 1
                or any(report.get(key) != value for key, value in release.items())
                or report.get("packages") != programs
                or set(report.get("files", {})) != set(archive.namelist()) - {name}):
            raise ValueError(f"Quellarchiv passt nicht zum Programm: {source_name}")
        verify_source_contents(archive, report, release, runtime_raw)
        for name, expected in report["files"].items():
            member = PurePosixPath(name)
            if member.is_absolute() or "\\" in name or ":" in name or ".." in member.parts:
                raise ValueError(f"Ungültiger Eintrag im Quellarchiv: {source_name}")
            with archive.open(name) as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
                    raise ValueError(f"Dateiprüfsumme im Quellarchiv stimmt nicht: {name}")


def prepare(directory, candidate, require_sources=False):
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
        stem = f"Fastra-{candidate}-windows-{arch}"
        name = f"{stem}-setup.zip"
        path = directory / name
        size = path.stat().st_size
        if not 0 < size <= MAX_ARCHIVE or digest(path) != sums.get(name):
            raise ValueError(f"Größe oder Prüfsumme falsch: {name}")
        runtime = verify_setup(path, candidate, date, arch, require_runtime=require_sources)
        if require_sources:
            release = {"arch": arch, "version": candidate, "date": date}
            verify_sources(directory, stem, release, sums, runtime)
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
    parser.add_argument("--verify-source-archives", action="store_true")
    args = parser.parse_args()
    message = args.directory / "manifest.json"
    if not args.signer and not args.output:
        message.write_bytes(prepare(args.directory, args.version, args.verify_source_archives))
        return
    if not args.signer or not args.output:
        parser.error("--signer und --output gehören zusammen")
    raw = message.read_bytes()
    if raw != prepare(args.directory, args.version, args.verify_source_archives):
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
