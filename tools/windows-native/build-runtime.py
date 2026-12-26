#!/usr/bin/env python3
"""Baut die geprüften GTK-, GtkSourceView- und Pango-Varianten in einem eigenen SDK-Präfix."""

import argparse
import json
import os
import re
import shlex
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request
from pathlib import Path

from common import (
    ACCESSKIT, ENVIRONMENTS, GTK, PANGO, PANGO_PATCHES, ROOT, msys_environment, output, run_cli,
    GTK_PATCHES, SOURCEVIEW, SOURCEVIEW_PATCHES, RUNTIME_PATCHES, sha256, tool, write_json,
)
from pe import inspect

HERE = Path(__file__).parent
SOURCES = {
    "pango": ("1.59.0", "83e24a8cb7fa42c7a679789bd9793179c9f1777524f25e301b77efd7d1f2bbc0"),
    "gtksourceview": ("5.22.1", "b06b636c44e6bd6381ba7f9f737953492b1ef493ab2b18985426192001bcc2b3"),
    "gtk": ("4.24.2", "05561abc25d1b1400136bf79ab68830cb4b053d1922ae97e551b3f19755bf3cb"),
}
GTK_OPTIONS = [
    "-Daccesskit=enabled", "-Dbuild-tests=false", "-Dbuild-examples=false",
    "-Dbuild-testsuite=false", "-Dbuild-demos=false", "-Dmedia-gstreamer=disabled",
    "-Dprint-cpdb=disabled", "-Dvulkan=disabled", "-Dintrospection=disabled",
    "-Dwin32-backend=true", "-Dwayland-backend=false", "-Dx11-backend=false",
]


def source(name, cache, work, offline):
    version, digest = SOURCES[name]
    release = f"{name}-{version}"
    filename = f"{release}.tar.xz"
    archive = cache / filename
    if not archive.is_file():
        if offline:
            raise ValueError(f"Archiv fehlt im Offline-Cache: {archive}")
        branch = version.rsplit(".", 1)[0]
        url = f"https://download.gnome.org/sources/{name}/{branch}/{filename}"
        with tempfile.TemporaryDirectory(prefix=".download-", dir=cache) as temp:
            partial = Path(temp) / filename
            with urllib.request.urlopen(url, timeout=120) as response, partial.open("wb") as stream:
                shutil.copyfileobj(response, stream)
            if sha256(partial) != digest:
                raise ValueError(f"SHA-256 stimmt nicht: {url}")
            try:
                partial.rename(archive)
            except FileExistsError:
                # Die andere Architektur kann denselben Tarball bereits publiziert haben.
                pass
    if sha256(archive) != digest:
        raise ValueError(f"SHA-256 stimmt nicht: {archive}")
    with tarfile.open(archive, "r:xz") as tar:
        tar.extractall(work, filter="data")
    return work / release


def patch_pango(tree, work, env):
    patch = PANGO_PATCHES[0].read_text(encoding="utf-8")
    # Pango 1.59 verwendet hier gint64. Nur der Kontext ändert sich,
    # der eingefügte Umbruchcode bleibt bytegleich zum Linux-Patch.
    context = "   int width;\n"
    if patch.count(context) != 1:
        raise ValueError("Der Kontext des gemeinsamen Pango-Patches hat sich geändert.")
    adapted = work / PANGO_PATCHES[0].name
    adapted.write_text(patch.replace(context, "   gint64 width;\n"), encoding="utf-8", newline="\n")
    for path in (adapted, PANGO_PATCHES[1]):
        apply_patch(tree, path.name, path.read_text(encoding="utf-8"), env)


def apply_patch(tree, name, text, env):
    proc = subprocess.run(
        [tool("patch", env), "--batch", "--forward", "--fuzz=0", "-p1"],
        input=text.encode("utf-8"), cwd=tree, env=env, capture_output=True,
    )
    if proc.returncode != 0:
        detail = (proc.stdout + proc.stderr).decode("utf-8", errors="replace")
        raise RuntimeError(f"Patch {name} fehlgeschlagen:\n{detail}")


# Dieselben Eingabeprüfungen wie unter Linux. Die neueren Windows-Versionen
# haben andere Kontextzeilen, einen Zeitstempel und direkte GParamFlags.
CONTEXT = {
    "gtk-commit-preflight.patch": [
        ("gtk_text_view_obscure_mouse_cursor (text_view);",
         "gtk_text_view_obscure_mouse_cursor (text_view, timestamp);"),
    ],
    "gtk-native-edits-v1.patch": [
        ("GtkTextHistory *history;", "guint last_commit_handler;"),
        ("GTK_PARAM_READABLE", "G_PARAM_READABLE | G_PARAM_STATIC_NAME"),
        ("GTK_PARAM_READWRITE", "G_PARAM_READWRITE | G_PARAM_STATIC_NAME"),
        (r'strcmp ("\r\n", cluster_text))', r'strcmp ("\r\n", cluster_text) != 0)'),
    ],
    "gtk-iter-metadata-v1.patch": [
        ("GTK_PARAM_READWRITE", "G_PARAM_READWRITE | G_PARAM_STATIC_NAME"),
        ("GTK_PARAM_READABLE", "G_PARAM_READABLE | G_PARAM_STATIC_NAME"),
    ],
    "gtksourceview-native-edits-v1.patch": [
        ("@@ -3175,3 +3309,10 @@", "@@ -3254,6 +3388,13 @@"),
        ("+  return priv->fastra_mutation_epoch;\n+}\n---",
         "+  return priv->fastra_mutation_epoch;\n+}\n \n enum {\n \tFLAGS_0,\n---"),
        (" GTK_SOURCE_INTERNAL\n void                      _gtk_source_buffer_end_loading                 ",
         " GTK_SOURCE_INTERNAL void                       _gtk_source_buffer_begin_loading             (GtkSourceBuffer        *buffer);\n GTK_SOURCE_INTERNAL void                       _gtk_source_buffer_end_loading               "),
    ],
    "sourceview-default-return-v1.patch": [
        ("\tPROP_SMART_HOME_END,\n \tPROP_SPACE_DRAWER,", "\tPROP_SPACE_DRAWER,\n \tPROP_ANNOTATIONS,"),
    ],
}


def patch_editor(tree, patches, env):
    for path in patches:
        text = path.read_text(encoding="utf-8")
        for before, after in CONTEXT.get(path.name, ()):
            if before not in text:
                raise ValueError(f"Geänderter Patchkontext in {path.name}: {before!r}")
            text = text.replace(before, after)
        apply_patch(tree, path.name, text, env)


def meson_build(tree, work, sdk, options, env, jobs):
    build = work / f"{tree.name}-build"
    meson = tool("meson", env)
    subprocess.run(
        [meson, "setup", str(build), str(tree), "--prefix", str(sdk),
         "--bindir=bin", "--libdir=lib", "--buildtype=release", "--wrap-mode=nofallback",
         "-Db_ndebug=true", *options],
        env=env, check=True,
    )
    subprocess.run([meson, "compile", "-C", str(build), "-j", str(jobs)], env=env, check=True)
    subprocess.run([meson, "install", "-C", str(build), "--no-rebuild"], env=env, check=True)


def dll_hashes(sdk, arch):
    paths = sorted(sdk.glob("bin/libpango*.dll")) + [sdk / "bin" / GTK, sdk / "bin" / SOURCEVIEW]
    if not (sdk / "bin" / PANGO).is_file():
        raise ValueError(f"{PANGO} fehlt.")
    for path in paths:
        imports = inspect(path, arch)
        if path.name == GTK and ACCESSKIT.lower() not in imports:
            raise ValueError(f"{GTK} importiert {ACCESSKIT} nicht.")
    return {path.name: sha256(path) for path in paths}


def probe(work, sdk, env):
    # Der Probeprozess hat dieselbe Maschine wie die DLLs, auch wenn
    # PowerShell/Python auf Windows ARM64 gerade unter Emulation laufen.
    binary = sdk / "bin" / "fastra-runtime-probe.exe"
    cflags = output("pkg-config", "--cflags", "pangocairo", "gtksourceview-5", env=env)
    libs = output("pkg-config", "--libs", "pangocairo", "gtksourceview-5", env=env)
    # pkgconf liefert MSYS2-Pfade mit Schrägstrichen. shlex behandelt
    # Leerzeichen in maskierten oder quotierten Include-Pfaden.
    subprocess.run([tool("clang", env), str(HERE.resolve() / "probe-runtime.c"),
                    *shlex.split(cflags), *shlex.split(libs), "-o", str(binary)],
                   cwd=work, env=env, check=True)
    try:
        subprocess.run([str(binary)], cwd=work, env=env, timeout=45, check=True)
    finally:
        import time
        for _ in range(20):
            try:
                binary.unlink(missing_ok=True)
                break
            except PermissionError:
                time.sleep(0.15)


def copy_license(tree, sdk, name):
    license_dir = sdk / "licenses" / name
    license_dir.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(tree / "COPYING", license_dir / "COPYING")


def build_and_publish(args, env, inputs, reuse, destination):
    work = destination / "_build"
    sdk = work / "sdk"
    published = destination / "sdk"
    manifest = destination / "runtime-manifest.json"
    backup = work / "previous-sdk"
    if backup.exists() and not published.exists():
        backup.rename(published)
    if args.skip_if_valid and manifest.is_file():
        try:
            previous = json.loads(manifest.read_text(encoding="utf-8"))
            expected = dict(inputs)
            if reuse is None:
                expected["gtk_reuse_sha256"] = previous.get("inputs", {}).get("gtk_reuse_sha256")
            if (previous == {"inputs": expected, "dlls": dll_hashes(published, args.arch)}
                    and all((published / "licenses" / name / "COPYING").is_file() for name in SOURCES)
                    and (published / "lib/pkgconfig/pango.pc").is_file()):
                print(f"Gültiger Runtime-Build vorhanden: {manifest}")
                return
        except (OSError, ValueError):
            pass

    if work.exists():
        if not (work / ".fastra-runtime-build").is_file():
            raise ValueError(f"Unbekanntes Build-Verzeichnis: {work}")
        shutil.rmtree(work)
    work.mkdir(parents=True)
    (work / ".fastra-runtime-build").touch()
    cache = args.source_cache.resolve()
    cache.mkdir(parents=True, exist_ok=True)
    pango_tree = source("pango", cache, work, args.offline)
    gtk_tree = source("gtk", cache, work, args.offline)
    source_tree = source("gtksourceview", cache, work, args.offline)
    patch_pango(pango_tree, work, env)
    patch_editor(gtk_tree, GTK_PATCHES, env)
    patch_editor(source_tree, SOURCEVIEW_PATCHES, env)
    # GTK findet pangoft2 im MSYS2-SDK. Auch der vorrangige eigene
    # Pango-Präfix muss dessen Header und Bibliothek bereitstellen.
    meson_build(pango_tree, work, sdk, ["-Dintrospection=disabled", "-Dfontconfig=enabled"],
                env, args.jobs)
    env["PKG_CONFIG_PATH"] = str(sdk / "lib/pkgconfig")
    env["PATH"] = str(sdk / "bin") + os.pathsep + env["PATH"]
    if reuse:
        shutil.copyfile(reuse, sdk / "bin" / GTK)
    else:
        meson_build(gtk_tree, work, sdk, GTK_OPTIONS, env, args.jobs)
    meson_build(source_tree, work, sdk, ["-Dintrospection=disabled", "-Dvapi=false",
                                         "-Dbuild-testsuite=false"], env, args.jobs)
    copy_license(source_tree, sdk, "gtksourceview")
    copy_license(pango_tree, sdk, "pango")
    copy_license(gtk_tree, sdk, "gtk")
    hashes = dll_hashes(sdk, args.arch)
    probe(work, sdk, env)
    for pc in (sdk / "lib/pkgconfig").glob("*.pc"):
        value = pc.read_text(encoding="utf-8")
        value, count = re.subn(r"^prefix=.*$", r"prefix=${pcfiledir}/../..", value, flags=re.M)
        if count:
            pc.write_text(value, encoding="utf-8", newline="\n")

    if published.exists():
        if not manifest.is_file():
            raise ValueError(f"SDK ohne Runtime-Manifest: {published}")
        published.rename(backup)
    try:
        sdk.rename(published)
        staged_manifest = work / manifest.name
        write_json(staged_manifest, {"inputs": inputs, "dlls": hashes})
        staged_manifest.replace(manifest)
    except OSError:
        if published.exists():
            published.rename(sdk)
        if backup.exists():
            backup.rename(published)
        raise
    shutil.rmtree(work)
    print(manifest)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--arch", choices=ENVIRONMENTS, required=True)
    parser.add_argument("--msys-root", type=Path, default=Path("C:/msys64"))
    parser.add_argument("--output", type=Path)
    parser.add_argument("--source-cache", type=Path, default=ROOT / "windows/out/sources")
    parser.add_argument("--reuse-gtk-dll", type=Path)
    parser.add_argument("--skip-if-valid", action="store_true")
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--toolchain-lock", type=Path, help="Vorhandener MSYS2-Paketstand zum Abgleich")
    parser.add_argument("--jobs", type=int, default=max(os.cpu_count() or 1, 1))
    args = parser.parse_args()
    if os.name != "nt":
        raise ValueError("Der native Runtime-Build benötigt Windows 11.")
    import msvcrt

    if args.jobs < 1:
        parser.error("--jobs muss positiv sein")
    prefix, env = msys_environment(args.msys_root.resolve(), args.arch)
    env["SOURCE_DATE_EPOCH"] = "1796688000"
    env["CFLAGS"] = f'-ffile-prefix-map="{ROOT.resolve()}"=.'
    env["LDFLAGS"] = "-Wl,--no-insert-timestamp"
    if ACCESSKIT.lower() not in {p.name.lower() for p in (prefix / "bin").glob("*.dll")}:
        raise ValueError(f"{ACCESSKIT} fehlt im MSYS2-Präfix {prefix}.")
    inspect(prefix / "bin" / ACCESSKIT, args.arch)
    destination = (args.output or ROOT / "windows/out/runtime" / args.arch).resolve()
    package_prefix = {"arm64": "mingw-w64-clang-aarch64-", "x64": "mingw-w64-clang-x86_64-"}[args.arch]
    packages = sorted(
        line for line in output("pacman", "-Q", env=env).splitlines()
        if not line.startswith("mingw-w64-") or line.startswith(package_prefix)
    )
    if args.toolchain_lock and json.loads(args.toolchain_lock.read_text(encoding="utf-8")) != packages:
        raise ValueError("Installierter MSYS2-Paketstand weicht von --toolchain-lock ab.")

    reuse = args.reuse_gtk_dll.resolve() if args.reuse_gtk_dll else None
    inputs = {
        "arch": args.arch,
        "sources": {name: {"version": version, "sha256": digest}
                    for name, (version, digest) in SOURCES.items()},
        "patches": {path.name: sha256(path) for path in RUNTIME_PATCHES},
        "recipe": {name: sha256(HERE / name) for name in
                   ("build-runtime.py", "common.py", "pe.py", "probe-runtime.c")},
        "accesskit_sha256": sha256(prefix / "bin" / ACCESSKIT),
        "gtk_reuse_sha256": sha256(reuse) if reuse else None,
        "packages": packages,
    }
    if reuse and (ACCESSKIT not in inspect(reuse, args.arch)
                  or output("pkg-config", "--modversion", "gtk4", env=env) != SOURCES["gtk"][0]):
        raise ValueError("GTK-Reuse benötigt eine AccessKit-DLL und das MSYS2-GTK4-SDK in Version 4.24.2.")
    destination.mkdir(parents=True, exist_ok=True)
    with (destination / ".runtime.lock").open("a+b") as lock:
        lock.seek(0)
        try:
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        except OSError as error:
            raise ValueError(f"Runtime-Build läuft bereits oder Ziel ist gesperrt: {destination}") from error
        build_and_publish(args, env, inputs, reuse, destination)


if __name__ == "__main__":
    run_cli(main)
