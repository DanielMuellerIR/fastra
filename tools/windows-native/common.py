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
POPPLER = "libpoppler-glib-8.dll"
ACCESSKIT = "libaccesskit-c-0.18.dll"
WEBVIEW = "WebView2Loader.dll"
ICU = ("libicudt78.dll", "libicuuc78.dll", "libicuin78.dll")
VERSION = r"[0-9]+\.[0-9]+\.[0-9]+"


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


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
