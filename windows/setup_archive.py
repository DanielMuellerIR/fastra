"""Den Inhalt der Windows-Setup-Archive vor jeder Feed-Signatur prüfen."""

import hashlib
from pathlib import Path
import re
import sys
import tempfile
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools/windows-native"))
from package_json import SETUP_SCRIPTS, read_json
from runtime_provenance import ACCESSKIT, WEBVIEW, runtime_dlls

MAX_ARCHIVE = 512 * 1024 * 1024
MAX_UNPACKED = 2 * 1024 * 1024 * 1024
MAX_ENTRIES = 8192
MAX_SCRIPT = 1024 * 1024
DEVICE = re.compile(r"(?:CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|(?:COM|LPT)[0-9¹²³])", re.ASCII)


def read_member(archive, name, limit):
    entry = archive.getinfo(name)
    if entry.is_dir() or not 0 < entry.file_size <= limit:
        raise ValueError(f"Ungültige Dateigröße: {name}")
    data = archive.read(entry)
    if len(data) != entry.file_size:
        raise ValueError(f"Unvollständige Datei: {name}")
    return data


def metadata(archive, name):
    return read_json(read_member(archive, name, 16384), name)


def check_names(archive):
    names = archive.namelist()
    if len({name.rstrip("/").casefold() for name in names}) != len(names):
        raise ValueError("Doppelte Einträge im Windows-Archiv.")


def safe_name(name):
    parts = name.removesuffix("/").split("/")
    return len(parts) <= 64 and len(name.encode("utf-8")) <= 4096 and all(
        part and not part.endswith((".", " "))
        and not re.search(r'[\x00-\x1f\x7f-\x9f<>:"|?*~\\]', part)
        and not DEVICE.fullmatch(part.split(".", 1)[0].rstrip().upper())
        for part in parts
    )


def check_setup_entries(archive, size_limit):
    check_names(archive)
    entries = archive.infolist()
    if not 0 < len(entries) <= MAX_ENTRIES:
        raise ValueError("Ungültige Anzahl Einträge im Windows-Archiv.")
    if any(not safe_name(entry.orig_filename)
           or entry.compress_type not in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED)
           or entry.flag_bits & 1
           or entry.external_attr >> 28 not in (0, 4, 8)
           or entry.file_size > size_limit
           or (entry.is_dir() and entry.file_size)
           for entry in entries):
        raise ValueError("Ungültiger Eintrag im Windows-Archiv.")


def check_payload(inner):
    check_setup_entries(inner, MAX_UNPACKED)
    if sum(entry.file_size for entry in inner.infolist()) > MAX_UNPACKED:
        raise ValueError("Entpacktes Windows-Bundle überschreitet die Größengrenze.")
    files = {entry.filename.lower() for entry in inner.infolist() if not entry.is_dir()}
    for name in inner.namelist():
        relative = name.removeprefix("version/")
        # Das PowerShell-Setup erwartet Dateieinträge und legt Ordner selbst an.
        if name.endswith("/") or (name != "Fastra.exe" and (
            relative == name or relative.split("/")[0].lower() == ".fastra-files.json"
        )):
            raise ValueError(f"Unerwarteter Eintrag im Windows-Bundle: {name}")
        parts = name.removesuffix("/").lower().split("/")
        if any("/".join(parts[:index]) in files for index in range(1, len(parts))):
            raise ValueError(f"Datei als Verzeichnis im Windows-Bundle: {name}")


def check_program(inner, name, arch):
    # Dieselben PE-Felder wie validate_binary im Windows-Updater.
    with inner.open(name) as stream:
        header = stream.read(64)
        offset = int.from_bytes(header[60:64], "little")
        if (len(header) != 64 or not header.startswith(b"MZ")
                or offset + 6 > inner.getinfo(name).file_size):
            raise ValueError(f"Ungültige Programmdatei: {name}")
        stream.seek(offset)
        machine = {"arm64": b"\x64\xaa", "x64": b"\x64\x86"}[arch]
        if stream.read(6) != b"PE\0\0" + machine:
            raise ValueError(f"Programmarchitektur passt nicht zum Release: {name}")


def check_runtime(inner):
    name = "version/runtime-manifest.json"
    raw = read_member(inner, name, 1024 * 1024)
    dlls = runtime_dlls(read_json(raw, name))
    if not {ACCESSKIT, WEBVIEW}.issubset(dlls):
        raise ValueError("Unvollständige Windows-Laufzeit.")
    for dll, expected in dlls.items():
        with inner.open(f"version/{dll}") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
                raise ValueError(f"Falsche Prüfsumme der Runtime-DLL: {dll}")
    return raw


def verify_setup(path, version, date, arch, require_runtime=False):
    release = {"version": version, "date": date, "arch": arch}
    with zipfile.ZipFile(path) as archive, tempfile.TemporaryFile() as nested:
        check_setup_entries(archive, MAX_ARCHIVE)
        for script in SETUP_SCRIPTS:
            read_member(archive, script, MAX_SCRIPT)
        payload = archive.getinfo("payload.zip")
        if not 0 < payload.file_size <= MAX_ARCHIVE:
            raise ValueError(f"Ungültige Paketgröße: {path.name}")
        digest = hashlib.sha256()
        with archive.open(payload) as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(block)
                nested.write(block)
        if nested.tell() != payload.file_size:
            raise ValueError(f"Unvollständiges Paket: {path.name}")
        expected = {**release, "size": nested.tell(), "sha256": digest.hexdigest()}
        if metadata(archive, "setup.json") != expected:
            raise ValueError(f"Installationsdaten passen nicht zum Release: {path.name}")
        with zipfile.ZipFile(nested) as inner:
            check_payload(inner)
            if metadata(inner, "version/bundle.json") != release:
                raise ValueError(f"Bundle-Daten passen nicht zum Release: {path.name}")
            for name in ("Fastra.exe", "version/fastra-app.exe"):
                check_program(inner, name, arch)
            if require_runtime:
                return check_runtime(inner)
