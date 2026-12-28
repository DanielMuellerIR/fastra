"""Gemeinsame Pfade und Metadaten der Windows-Buildwerkzeuge."""

import hashlib
import json
import os
import plistlib
import re
import shutil
import subprocess
from datetime import date
from pathlib import Path

ROOT = Path(__file__).parent.parent.parent
ENVIRONMENTS = {"arm64": "clangarm64", "x64": "clang64"}
APP = "fastra-app.exe"
LAUNCHER = "Fastra.exe"
EXECUTABLES = (
    APP, "fastra-control.exe", "fastra-diff.exe", "fastra-4d-worker.exe",
    "fastra-git-commit-hook.exe",
)
GTK = "libgtk-4-1.dll"
SOURCEVIEW = "libgtksourceview-5-0.dll"
GTK_PATCHES = tuple(ROOT / "tools/linux-native" / name for name in (
    "gtk-commit-preflight.patch", "gtk-native-edits-v1.patch",
    "gtk-history-v2.patch", "gtk-iter-metadata-v1.patch",
))
SOURCEVIEW_PATCHES = tuple(ROOT / "tools/linux-native" / name for name in (
    "gtksourceview-native-edits-v1.patch", "sourceview-default-return-v1.patch",
))
PANGO = "libpango-1.0-0.dll"
PANGO_PATCHES = (
    ROOT / "tools/linux-native/pango-tab-wrap-v2.patch",
    ROOT / "tools/windows-native/pango-capability-1.59.patch",
)
RUNTIME_PATCHES = PANGO_PATCHES + GTK_PATCHES + SOURCEVIEW_PATCHES
RUNTIME_SOURCES = {
    "pango": ("1.59.0", "83e24a8cb7fa42c7a679789bd9793179c9f1777524f25e301b77efd7d1f2bbc0"),
    "gtksourceview": ("5.22.1", "b06b636c44e6bd6381ba7f9f737953492b1ef493ab2b18985426192001bcc2b3"),
    "gtk": ("4.24.2", "05561abc25d1b1400136bf79ab68830cb4b053d1922ae97e551b3f19755bf3cb"),
}
RUNTIME_RECIPE = ("build-runtime.py", "common.py", "pe.py", "probe-runtime.c")
POPPLER = "libpoppler-glib-8.dll"
ACCESSKIT = "libaccesskit-c-0.18.dll"
WEBVIEW = "WebView2Loader.dll"
ICU = ("libicudt78.dll", "libicuuc78.dll", "libicuin78.dll")
VERSION = r"[0-9]+\.[0-9]+\.[0-9]+"


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def runtime_source(name):
    version, digest = RUNTIME_SOURCES[name]
    filename = f"{name}-{version}.tar.xz"
    branch = version.rsplit(".", 1)[0]
    return {
        "version": version, "sha256": digest, "file": filename,
        "url": f"https://download.gnome.org/sources/{name}/{branch}/{filename}",
    }


SOURCE_DATA = (
    "share/gtksourceview-5/language-specs/language.dtd",
    "share/gtksourceview-5/language-specs/language.rng",
    "share/gtksourceview-5/language-specs/language2.rng",
    "share/gtksourceview-5/styles/styles.rng",
)


def sdk_hashes(sdk, reuse):
    # Nur bei explizit übernommener GTK-DLL liefert MSYS2 das GTK-SDK.
    packages = ["pango", "pangocairo", "pangoft2", "pangofc", "pangowin32", "gtksourceview-5"]
    libraries = ["pango-1.0", "pangocairo-1.0", "pangoft2-1.0", "pangowin32-1.0", "gtksourceview-5"]
    paths = ["include/pango-1.0/pango/pango.h", "include/gtksourceview-5/gtksourceview/gtksource.h"]
    if not reuse:
        packages.extend(("gtk4", "gtk4-win32", "gtk4-accesskit"))
        libraries.append("gtk-4")
        paths.append("include/gtk-4.0/gtk/gtk.h")
    paths.extend(f"lib/pkgconfig/{name}.pc" for name in packages)
    paths.extend(f"lib/lib{name}.dll.a" for name in libraries)
    paths.extend(SOURCE_DATA)
    # Der Collector überlagert die MSYS2-Schemas mit diesen SDK-Dateien.
    # Bei GTK-Reuse kann das Verzeichnis vollständig fehlen.
    schemas = sdk / "share/glib-2.0/schemas"
    paths.extend(path.relative_to(sdk).as_posix() for path in schemas.glob("*")
                 if path.name.endswith((".gschema.xml", ".gschema.override")))
    for name in paths:
        if not (sdk / name).is_file() or not (sdk / name).stat().st_size:
            raise ValueError(f"SDK-Datei fehlt oder ist leer: {name}")
    return {name: sha256(sdk / name) for name in paths}


def metadata():
    with (ROOT / "app/Info.plist").open("rb") as stream:
        plist = plistlib.load(stream)
    version = plist["CFBundleShortVersionString"]
    version_date = plist["FastraVersionDate"]
    if not re.fullmatch(VERSION, version) or len(version) > 64:
        raise ValueError(f"Ungültige Produktversion: {version}")
    if date.fromisoformat(version_date).isoformat() != version_date:
        raise ValueError(f"Ungültiges Versionsdatum: {version_date}")
    return version, version_date


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8", newline="\n")


def output(*args, env=None):
    program, *arguments = args
    return subprocess.check_output(
        [tool(program, env), *arguments], text=True, encoding="utf-8", env=env,
    ).strip()


def tool(name, env):
    # CreateProcess sucht das Programm im PATH des Aufrufers, bevor
    # der Kindprozess seine eigene Umgebung erhält.
    program = shutil.which(name, path=env["PATH"] if env is not None else None)
    if program is None:
        raise ValueError(f"Werkzeug fehlt: {name}")
    return program


def msys_environment(msys, arch):
    prefix = msys / ENVIRONMENTS[arch]
    if not (prefix / "bin/clang.exe").is_file():
        raise ValueError(f"MSYS2-Toolchain fehlt: {prefix}")
    system = Path(os.environ["SystemRoot"])
    env = os.environ.copy()
    for name in (
        "PKG_CONFIG_PATH", "PKG_CONFIG_SYSROOT_DIR", "CFLAGS", "CPPFLAGS", "CXXFLAGS",
        "LDFLAGS", "CPATH", "LIBRARY_PATH", "C_INCLUDE_PATH", "CPLUS_INCLUDE_PATH",
    ):
        env.pop(name, None)
    env.update(
        PATH=os.pathsep.join(map(str, (prefix / "bin", msys / "usr/bin", system / "System32", system))),
        PKG_CONFIG_LIBDIR=str(prefix / "lib/pkgconfig"),
        PKG_CONFIG=str(prefix / "bin/pkg-config.exe"),
        CC="clang",
        CXX="clang++",
        LC_ALL="C",
        TZ="UTC",
    )
    return prefix, env


def run_cli(main):
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
