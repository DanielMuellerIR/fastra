#!/usr/bin/env python3
"""Sammelt und überprüft das Windows-Bundle einschließlich Delay-Load-DLLs."""

import argparse
import json
import re
import shutil
import subprocess
import tempfile
from collections import defaultdict, deque
from pathlib import Path

from common import (
    ACCESSKIT, ENVIRONMENTS, EXECUTABLES, GTK, ICU, LAUNCHER, PANGO, SOURCE_DATA, sdk_hashes,
    POPPLER, SOURCEVIEW, ROOT, WEBVIEW, metadata, msys_environment, output, run_cli, sha256, write_json,
)
from pe import inspect, system_dll
from runtime_provenance import public_manifest, runtime_dlls, verify_public_dlls, verify_runtime_inputs

MSYS_PATH = re.compile(r"(?i)(?:[a-z][:|]/+|/)[^\r\n<>\x00]*?msys64/")
# Der PDF-Viewer lädt Poppler dynamisch. Die Importtabelle der App nennt es daher nicht.
RUNTIME_DLLS = (GTK, SOURCEVIEW, PANGO, ACCESSKIT, WEBVIEW, POPPLER, *ICU)
MODULE_PATH = re.compile(r'^"([^"]*\.dll)"\s*$', re.IGNORECASE)
WEBVIEW_TERMS = "https://developer.microsoft.com/microsoft-edge/webview2/"


def files(directory):
    if not directory.is_dir():
        raise ValueError(f"Verzeichnis fehlt: {directory}")
    return sorted(path for path in directory.rglob("*") if path.is_file())


def dependency_closure(seeds, supplied, arch, add_dependency):
    queue = deque(seeds)
    visited = set()
    while queue:
        path = queue.popleft()
        if path in visited:
            continue
        visited.add(path)
        for name in sorted(inspect(path, arch)):
            if system_dll(name):
                continue
            dependency = supplied.get(name)
            if dependency is None:
                dependency = add_dependency(name)
            if dependency is None:
                raise ValueError(f"{path.name}: Nicht-System-DLL fehlt: {name}")
            supplied[name] = dependency
            queue.append(dependency)


def relocate_cache(text, module_directory, names):
    paths = {}
    lines = []
    for line in text.splitlines():
        if line.startswith("#"):
            continue
        match = MODULE_PATH.fullmatch(line)
        if match:
            name = match[1].replace("\\", "/").rsplit("/", 1)[-1].lower()
            if name not in names or name in paths:
                raise ValueError(f"Unerwarteter Loader im Cache: {match[1]}")
            paths[name] = module_directory / names[name]
            line = f'"{paths[name].as_posix()}"'
        lines.append(line)
    if paths.keys() != names.keys():
        raise ValueError(f"Loader fehlen im Cache: {', '.join(sorted(names.keys() - paths.keys()))}")
    return "\n".join(lines).strip() + "\n"


def has_msys_path(content, msys_root, prefix):
    if content.startswith((b"\xff\xfe", b"\xfe\xff")):
        text = content.decode("utf-16")
    elif b"\x00" in content[:4096]:
        # Windows-Textdateien können UTF-16LE auch ohne BOM enthalten.
        text = content.decode("utf-16-le", errors="replace")
    else:
        text = content.decode("utf-8", errors="replace")
    text = re.sub(r"/+", "/", text.replace("\\", "/")).casefold()
    if MSYS_PATH.search(text):
        return True
    paths = {"/" + prefix.name.casefold()}
    for path in (msys_root, prefix):
        native = path.as_posix().rstrip("/").casefold()
        paths.update((native, re.sub(r"^([a-z]):/", r"/\1/", native)))
    return any(re.search(r"(?<!\w)" + re.escape(path) + r"(?=/|[\s\"'<>;,]|$)", text)
               for path in paths if path)


def verify_bundle(bundle, arch, msys_root, prefix):
    # Dieses Prüfwerkzeug gehört zum Paketformat mit Herkunftsnachweis.
    # Für ältere Pakete gilt der Prüfer ihres ursprünglichen Release-Stands.
    runtime_manifest = bundle / "runtime-manifest.json"
    if not runtime_manifest.is_file():
        raise ValueError("Runtime-Manifest fehlt: runtime-manifest.json")
    provenance = json.loads(runtime_manifest.read_text(encoding="utf-8"))
    stamp = json.loads((bundle / "bundle.json").read_text(encoding="utf-8"))
    if any(provenance.get(key) != stamp.get(key) for key in ("version", "date")):
        raise ValueError("Runtime-Manifest und Paketversion stimmen nicht überein.")
    verify_public_dlls(provenance, bundle, arch)
    for name in (*EXECUTABLES, "gdbus.exe", *RUNTIME_DLLS):
        if not (bundle / name).is_file():
            raise ValueError(f"Datei fehlt im Bundle: {name}")
    root_dlls = {path.name.lower(): path for path in bundle.iterdir()
                 if path.is_file() and path.suffix.lower() == ".dll"}
    executables = []
    for path in files(bundle):
        if path.suffix.lower() in (".dll", ".exe"):
            executables.append(path)
            continue
        if path.suffix.lower() in (".compiled", ".png", ".ico", ".ttf", ".otf", ".woff2", ".dat"):
            continue
        if has_msys_path(path.read_bytes(), msys_root, prefix):
            raise ValueError(f"Absoluter MSYS2-Pfad im Bundle: {path}")
    dependency_closure(executables, root_dlls, arch, lambda _: None)
    if ACCESSKIT not in inspect(bundle / GTK, arch):
        raise ValueError(f"{GTK} bindet AccessKit nicht ein.")
    for path in (
        "share/glib-2.0/schemas/gschemas.compiled", "share/icons/Adwaita/index.theme",
        "share/icons/hicolor/index.theme", "THIRD-PARTY-NOTICES.md",
    ):
        if not (bundle / path).is_file():
            raise ValueError(f"Runtime-Datei fehlt: {path}")
    for path in SOURCE_DATA:
        if not (bundle / path).is_file() or not (bundle / path).stat().st_size:
            raise ValueError(f"GtkSourceView-Datei fehlt oder ist leer: {path}")
    if not files(bundle / "licenses"):
        raise ValueError("Runtime-Verzeichnis ist leer: licenses")
    if not files(bundle / "share/icu/78.3"):
        raise ValueError("ICU-78.3-Daten fehlen.")
    caches = sorted(bundle.glob("lib/gdk-pixbuf-2.0/*/loaders.cache"))
    if len(caches) != 1:
        raise ValueError("Genau ein GdkPixbuf-Loader-Cache wird benötigt.")
    cache = caches[0]
    modules = sorted((cache.parent / "loaders").glob("*.dll"))
    names = {path.name.lower(): path.name for path in modules}
    if not names:
        raise ValueError("Keine GdkPixbuf-Loader im Bundle.")
    original = cache.read_text(encoding="utf-8")
    relative = cache.parent.relative_to(bundle) / "loaders"
    if original != relocate_cache(original, relative, names):
        raise ValueError(f"GdkPixbuf-Cache muss bündelrelative Pfade verwenden: {cache}")


class PackageInventory:
    def __init__(self, prefix, env):
        self.prefix = prefix
        self.owners = {}
        self.licenses = defaultdict(list)
        self.versions = dict(line.split(maxsplit=1) for line in output("pacman", "-Q", env=env).splitlines())
        start = f"/{prefix.name}/"
        for line in output("pacman", "-Ql", env=env).splitlines():
            package, path = line.split(maxsplit=1)
            if not path.startswith(start) or path.endswith("/"):
                continue
            relative = path[len(start):]
            self.owners[relative.lower()] = package
            if relative.startswith("share/licenses/"):
                self.licenses[package].append(prefix / relative)
        self.used = set()

    def record(self, path):
        relative = path.relative_to(self.prefix)
        package = self.owners.get(relative.as_posix().lower())
        if package is None:
            raise ValueError(f"Kein MSYS2-Paketeigentümer für {path}")
        self.used.add(package)
        return package

    def export(self, licenses, overrides):
        for package in sorted(self.used):
            owned = [path for path in self.licenses[package] if path.is_file() and path.stat().st_size]
            if not owned and package.endswith("-icu"):
                icu_license = self.prefix / "share/icu/78.3/LICENSE"
                if icu_license.is_file() and icu_license.stat().st_size:
                    owned = [icu_license]
            supplied = None
            if overrides:
                stem = re.sub(r"^mingw-w64-[^-]+-[^-]+-", "", package)
                for candidate in (overrides / package, overrides / stem):
                    if candidate.is_dir():
                        supplied = candidate
                        break
            if owned:
                for path in owned:
                    target = licenses / package / path.relative_to(self.prefix / "share")
                    target.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(path, target)
            elif supplied:
                shutil.copytree(supplied, licenses / package, dirs_exist_ok=True)
            else:
                raise ValueError(f"Lizenztexte für {package} {self.versions[package]} fehlen. "
                                 f"Upstream-Texte unter --license-overrides/{package} bereitstellen.")
            if not any(path.stat().st_size for path in files(licenses / package)):
                raise ValueError(f"Leeres Lizenzverzeichnis für {package}")
        return {package: self.versions[package] for package in sorted(self.used)}


def collect(args, bundle):
    prefix, env = msys_environment(args.msys_root.resolve(), args.arch)
    runtime = args.runtime.resolve()
    sdk = runtime / "sdk"
    manifest = json.loads((runtime / "runtime-manifest.json").read_text(encoding="utf-8"))
    verify_runtime_inputs(manifest["inputs"], args.arch)
    if manifest.get("sdk") != sdk_hashes(sdk, manifest["inputs"]["gtk_reuse_sha256"]):
        raise ValueError("SDK-Dateien stimmen nicht mit dem Runtime-Manifest überein.")
    inventory = PackageInventory(prefix, env)
    expected_packages = dict(line.split(maxsplit=1) for line in manifest["inputs"]["packages"])
    changes = [name for name, version in expected_packages.items() if inventory.versions.get(name) != version]
    if changes:
        raise ValueError(f"MSYS2-Paketstand seit dem Runtime-Build geändert: {', '.join(changes)}")
    dlls = runtime_dlls(manifest)
    sdk_dlls = {name.lower(): sdk / "bin" / name for name in dlls}
    for name, digest in dlls.items():
        if digest != sha256(sdk / "bin" / name):
            raise ValueError(f"Runtime-SHA-256 stimmt nicht: {name}")
    msys_dlls = {path.name.lower(): path for path in (prefix / "bin").glob("*.dll")}

    def copy(source, relative):
        target = bundle / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
        if source.is_relative_to(prefix):
            inventory.record(source)
        return target

    def add_dependency(name):
        if re.fullmatch(r"libicu[a-z]+[0-9]+\.dll", name) and not name.endswith("78.dll"):
            raise ValueError(f"Nicht kompatible ICU-ABI: {name}. MSYS2-Paketstand für ICU 78.3 verwenden.")
        source = sdk_dlls.get(name) or msys_dlls.get(name)
        return copy(source, source.name) if source else None

    seeds = [copy(args.binaries / name, name) for name in (*EXECUTABLES, LAUNCHER)]
    # GLib sucht den Windows-Sitzungsbus beim Start auch bei NON_UNIQUE
    # neben libgio. Der dynamisch gestartete Helfer fehlt in der PE-Importliste.
    seeds.append(copy(prefix / "bin/gdbus.exe", "gdbus.exe"))
    dependency_closure([bundle / LAUNCHER], {}, args.arch, lambda _: None)
    roots = {}
    for name in RUNTIME_DLLS:
        if name == WEBVIEW:
            roots[name.lower()] = copy(args.webview2, name)
        else:
            roots[name.lower()] = add_dependency(name.lower())
        if roots[name.lower()] is None:
            raise ValueError(f"Vorgeschriebene DLL fehlt: {name}")
    for name in ICU:
        package = inventory.record(msys_dlls[name.lower()])
        if not re.match(r"^(?:\d+:)?78\.3(?:[-.]|$)", inventory.versions[package]):
            raise ValueError(f"ICU 78.3 erforderlich, installiert: {inventory.versions[package]}")
    if sha256(prefix / "bin" / ACCESSKIT) != manifest["inputs"]["accesskit_sha256"]:
        raise ValueError("AccessKit-DLL stimmt nicht mit dem Runtime-Build überein.")

    modules = sorted(prefix.glob("lib/gdk-pixbuf-2.0/*/loaders/*.dll"))
    if not modules or len({module.parent for module in modules}) != 1:
        raise ValueError("Genau ein Modulverzeichnis mit GdkPixbuf-Loadern erwartet.")
    relative = modules[0].parent.relative_to(prefix)
    seeds.extend(copy(module, module.relative_to(prefix)) for module in modules)
    dependency_closure([*seeds, *roots.values()], roots, args.arch, add_dependency)

    query = prefix / "bin/gdk-pixbuf-query-loaders.exe"
    # Ein frischer Cache beschreibt genau die ausgelieferten Module.
    reported = subprocess.run(
        [str(query), *map(str, modules)], env=env, encoding="utf-8",
        stdout=subprocess.PIPE, check=True,
    ).stdout
    names = {path.name.lower(): path.name for path in modules}
    cache = bundle / relative.parent / "loaders.cache"
    cache.write_text(relocate_cache(reported, relative, names), encoding="utf-8", newline="\n")

    schemas = Path("share/glib-2.0/schemas")
    selected_schemas = {}
    for base in (prefix, sdk):
        for schema in sorted((base / schemas).glob("*")):
            if schema.is_file() and schema.name.endswith((".gschema.xml", ".gschema.override")):
                selected_schemas[schema.name] = schema
    for name, schema in sorted(selected_schemas.items()):
        copy(schema, schemas / name)
    subprocess.run([str(prefix / "bin/glib-compile-schemas.exe"), "--strict", str(bundle / schemas)],
                   env=env, check=True)

    # GtkSourceView 5.22 bindet Sprachen und Stile in die DLL ein. Die
    # externen Schemas müssen aus genau demselben Build stammen.
    for entry in SOURCE_DATA:
        copy(sdk / entry, entry)
    for entry in ("share/icons/Adwaita", "share/icons/hicolor", "share/icu/78.3"):
        directory = prefix / entry
        for path in files(directory):
            if path.name == "icon-theme.cache":
                continue
            if entry.startswith("share/icu/") and path.name in ("install-sh", "mkinstalldirs", "mh-mingw64"):
                continue
            copy(path, path.relative_to(prefix))

    licenses = bundle / "licenses"
    for name in ("gtk", "gtksourceview", "pango"):
        if not (sdk / "licenses" / name / "COPYING").stat().st_size:
            raise ValueError(f"Lizenztext im Runtime-SDK fehlt: {name}")
    if not args.webview2_license.stat().st_size:
        raise ValueError("WebView2-SDK-Lizenztext ist leer.")
    shutil.copytree(sdk / "licenses", licenses)
    shutil.copyfile(args.webview2_license, licenses / "WebView2-SDK.txt")
    shutil.copyfile(ROOT / "LICENSE", bundle / "LICENSE")
    packages = inventory.export(licenses, args.license_overrides)
    notices = (ROOT / "THIRD-PARTY-NOTICES.md").read_text(encoding="utf-8").rstrip()
    rows = "\n".join(f"- {name} {version}" for name, version in packages.items())
    additions = (
        "\n\n## Windows runtime\n\n"
        "Patched GTK 4.24.2, GtkSourceView 5.22.1 and Pango 1.59.0 are distributed under their respective "
        "upstream licenses in `licenses/`. See `runtime-manifest.json` for "
        "source versions and checksums. The versioned Windows source archive "
        "contains the corresponding sources and build recipes.\n\n"
        f"MSYS2 packages present in this bundle:\n\n{rows}\n\n"
        f"`WebView2Loader.dll` is redistributed under the Microsoft WebView2 SDK terms "
        f"in `licenses/WebView2-SDK.txt`. The app uses the WebView2 Runtime "
        f"provided by Windows or installed separately. {WEBVIEW_TERMS}\n"
    )
    (bundle / "THIRD-PARTY-NOTICES.md").write_text(notices + additions, encoding="utf-8", newline="\n")
    version, version_date = metadata()
    write_json(bundle / "bundle.json", {"arch": args.arch, "version": version, "date": version_date})
    write_json(bundle / "runtime-manifest.json", public_manifest(
        manifest, packages, bundle, args.arch, version, version_date,
    ))
    verify_bundle(bundle, args.arch, prefix.parent, prefix)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--arch", choices=ENVIRONMENTS, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--verify-only", action="store_true")
    parser.add_argument("--launcher", type=Path, help="Launcher eines installierten Bundles separat prüfen")
    parser.add_argument("--msys-root", type=Path, default=Path("C:/msys64"))
    for name in ("binaries", "runtime", "webview2", "webview2-license", "license-overrides"):
        parser.add_argument("--" + name, type=Path)
    args = parser.parse_args()
    args.output = args.output.resolve()
    if args.verify_only:
        msys_root = args.msys_root.resolve()
        verify_bundle(args.output, args.arch, msys_root, msys_root / ENVIRONMENTS[args.arch])
        if args.launcher:
            dependency_closure([args.launcher], {}, args.arch, lambda _: None)
    else:
        for name in ("binaries", "runtime", "webview2", "webview2_license"):
            if getattr(args, name) is None:
                parser.error(f"--{name.replace('_', '-')} fehlt")
        if args.output.exists():
            raise ValueError(f"Bundle-Ziel existiert bereits: {args.output}")
        args.output.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix=".collect-", dir=args.output.parent) as temp:
            bundle = Path(temp) / "bundle"
            bundle.mkdir()
            collect(args, bundle)
            bundle.rename(args.output)
    print(f"Bundle verifiziert: {args.output} ({args.arch})")


if __name__ == "__main__":
    run_cli(main)
