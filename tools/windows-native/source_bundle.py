"""Stellt die passenden Windows-Quellen aus lokal geprüften Eingaben zusammen."""

import hashlib
import json
import re
import tarfile
from pathlib import Path
from xml.etree import ElementTree
from zipfile import ZipFile

from common import ROOT, RUNTIME_PATCHES, RUNTIME_RECIPE, WEBVIEW, sha256, write_json
from package_json import read_json
from runtime_provenance import valid_digest, valid_packages, verify_runtime_inputs

HERE = Path(__file__).parent
SOURCE_FILENAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._+-]*\.src\.tar\.(?:gz|xz)")
MSYS_RECIPE = re.compile(
    r"https://github\.com/msys2/(?:MINGW-packages|MSYS2-packages)/blob/[a-f0-9]{40}/"
    r"[A-Za-z0-9][A-Za-z0-9._+-]*/PKGBUILD"
)


def checked_archive(cache, name, digest):
    path = cache / name
    if not valid_digest(digest) or not path.is_file() or path.is_symlink() or sha256(path) != digest:
        raise ValueError(f"Quellarchiv fehlt oder SHA-256 stimmt nicht: {name}")
    return path


def read_source_lock(path):
    return read_json(path.read_text(encoding="utf-8-sig"), path)


def verify_msys_archive(stream, name):
    try:
        with tarfile.open(fileobj=stream, mode="r|*") as archive:
            members = {member.name for member in archive if member.isfile()}
    except tarfile.TarError as error:
        raise ValueError(f"MSYS2-Quellarchiv lässt sich nicht lesen: {name}") from error
    recipes = {member for member in members if member.endswith("/PKGBUILD")}
    if len(recipes) != 1 or not any(not path.endswith(("/PKGBUILD", "/.SRCINFO")) for path in members):
        raise ValueError(f"MSYS2-Archiv ohne Buildrezept oder Quellen: {name}")


def msys_plan(lock, packages):
    if not isinstance(lock, list):
        raise ValueError("Die MSYS2-Quellliste muss ein JSON-Array sein.")
    used = {}
    entries = {}
    expected = set(packages.items())
    for row in lock:
        if (not isinstance(row, dict) or set(row) != {"file", "sha256", "recipe", "packages"}
                or not isinstance(row["file"], str) or not isinstance(row["recipe"], str)
                or not SOURCE_FILENAME.fullmatch(row["file"])
                or not MSYS_RECIPE.fullmatch(row["recipe"])
                or not valid_packages(row["packages"])):
            raise ValueError("Ungültiger Eintrag in der MSYS2-Quellliste.")
        matches = expected.intersection(row["packages"].items())
        if not matches:
            continue
        name = f"upstream/msys2/{row['file']}"
        if name in entries or matches.intersection(used):
            raise ValueError(f"Doppelte MSYS2-Quellzuordnung: {row['file']}")
        if not valid_digest(row["sha256"]):
            raise ValueError(f"Ungültige SHA-256 für {name}")
        entries[name] = row["sha256"]
        used.update({match: (name, row["recipe"]) for match in matches})
    missing = expected.difference(used)
    if missing:
        raise ValueError("MSYS2-Quellen fehlen für: " + ", ".join(
            f"{name} {version}" for name, version in sorted(missing)
        ))
    return entries, {
        name: {"version": version, "archive": record[0], "recipe": record[1]}
        for (name, version), record in used.items()
    }


def msys_sources(lock, cache, packages):
    planned, assignments = msys_plan(lock, packages)
    entries = {}
    for name, digest in planned.items():
        source = checked_archive(cache, Path(name).name, digest)
        with source.open("rb") as stream:
            verify_msys_archive(stream, name)
        entries[name] = source
    return entries, assignments


def webview_source(package, arch, bundle):
    with ZipFile(package) as archive:
        nuspecs = [entry for entry in archive.infolist()
                   if entry.filename.lower() == "microsoft.web.webview2.nuspec"]
        if len(nuspecs) != 1 or not 0 < nuspecs[0].file_size <= 65536:
            raise ValueError("Ungültige Microsoft.Web.WebView2-NuGet-Metadaten.")
        try:
            metadata = ElementTree.fromstring(archive.read(nuspecs[0])).find("./{*}metadata")
        except ElementTree.ParseError as error:
            raise ValueError("Ungültige Microsoft.Web.WebView2-NuGet-Metadaten.") from error
        version = metadata.findtext("./{*}version") if metadata is not None else None
        if (not version or not re.fullmatch(r"[0-9]+(?:\.[0-9]+){2,3}(?:-[a-zA-Z0-9.-]+)?", version)
                or metadata.findtext("./{*}id") != "Microsoft.Web.WebView2"):
            raise ValueError("NuGet-Paket ist kein versioniertes Microsoft.Web.WebView2-SDK.")
        name = f"runtimes/win-{arch}/native/{WEBVIEW}"
        if archive.namelist().count(name) != 1:
            raise ValueError(f"WebView2-Loader fehlt oder ist doppelt im SDK: {arch}")
        with archive.open(name) as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        if digest != sha256(bundle / WEBVIEW):
            raise ValueError("Mitgelieferter WebView2-Loader stammt nicht aus dem angegebenen SDK.")
        license_bytes = (bundle / "licenses/WebView2-SDK.txt").read_bytes()
        license_metadata = metadata.find("./{*}license")
        declared_file = (license_metadata.text if license_metadata is not None
                         and license_metadata.get("type") == "file" else None)
        licenses = [
            entry for entry in archive.infolist() if entry.file_size == len(license_bytes)
            and (entry.filename == declared_file
                 or re.fullmatch(r"(?:licen[cs]e|microsoft\.web\.webview2\.license)\.(?:txt|md)",
                                 entry.filename, re.IGNORECASE))
        ]
        if not any(archive.read(entry) == license_bytes for entry in licenses):
            raise ValueError("Mitgelieferte WebView2-Lizenz stammt nicht aus dem angegebenen SDK.")
    return {
        "version": version, "package_sha256": sha256(package), "loader_sha256": digest,
        "license_sha256": sha256(bundle / "licenses/WebView2-SDK.txt"),
        "url": f"https://www.nuget.org/packages/Microsoft.Web.WebView2/{version}",
    }


def source_entries(args, bundle, arch, version, date, packages, temp):
    report = json.loads((bundle / "runtime-manifest.json").read_text(encoding="utf-8"))
    inputs = json.loads((args.runtime / arch / "runtime-manifest.json").read_text(encoding="utf-8"))["inputs"]
    verify_runtime_inputs(inputs, arch, require_current_recipe=True)
    if inputs["gtk_reuse_sha256"] is not None:
        raise ValueError("Für das Quellarchiv GTK aus den gepinnten Quellen bauen, ohne --reuse-gtk-dll.")
    installed = dict(line.split(maxsplit=1) for line in inputs["packages"])
    if not valid_packages(installed):
        raise ValueError("Ungültige MSYS2-Werkzeugliste im Runtime-Build.")
    entries, msys = msys_sources(
        read_source_lock(args.msys_source_lock),
        args.source_cache, report["msys2_packages"],
    )
    webview = webview_source(args.webview2_package, arch, bundle)
    for name, component in report["sources"].items():
        source = checked_archive(args.source_cache, component["file"], component["sha256"])
        with tarfile.open(source, "r:xz") as archive:
            license_path = f"{name}-{component['version']}/COPYING"
            notice = archive.extractfile(license_path)
            if notice is None:
                raise ValueError(f"Lizenztext fehlt im Quellarchiv: {name}")
            with notice:
                digest = hashlib.file_digest(notice, "sha256").hexdigest()
        if digest != sha256(bundle / "licenses" / name / "COPYING"):
            raise ValueError(f"Mitgelieferter Lizenztext stimmt nicht mit der Quelle überein: {name}")
        entries[f"upstream/gnome/{source.name}"] = source

    entries.update({path.relative_to(ROOT).as_posix(): path for path in RUNTIME_PATCHES})
    entries.update({f"tools/windows-native/{name}": HERE / name for name in RUNTIME_RECIPE})
    entries.update({name: ROOT / name for name in ("Cargo.lock", "LICENSE", "windows/build.ps1")})
    entries["README.md"] = ROOT / "windows/SOURCES.md"
    entries["runtime-manifest.json"] = bundle / "runtime-manifest.json"
    entries["THIRD-PARTY-NOTICES.md"] = bundle / "THIRD-PARTY-NOTICES.md"
    entries.update({path.relative_to(bundle).as_posix(): path
                    for path in (bundle / "licenses").rglob("*") if path.is_file()})
    toolchain = temp / "msys2-toolchain.json"
    write_json(toolchain, inputs["packages"])
    entries["msys2-toolchain.json"] = toolchain

    manifest = temp / "source-manifest.json"
    write_json(manifest, {
        "schema": 1, "arch": arch, "version": version, "date": date,
        "project_source": f"https://github.com/DanielMuellerIR/fastra/tree/v{version}",
        "packages": {path.name: sha256(path) for path in packages},
        "msys2": msys, "webview2": webview,
        "files": {name: sha256(path) for name, path in entries.items()},
    })
    entries["source-manifest.json"] = manifest
    return entries
