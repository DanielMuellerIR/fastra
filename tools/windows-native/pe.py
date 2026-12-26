"""PE32+-Importe für die beiden unterstützten Windows-Architekturen."""

import mmap
import struct
from pathlib import Path

MACHINES = {"arm64": 0xAA64, "x64": 0x8664}

# Windows-11-Inbox-DLLs. Keine Suche auf dem Build-PATH und keine
# Klassifizierung anhand eines zufällig installierten System32-Verzeichnisses.
SYSTEM_DLLS = frozenset("""
advapi32 avrt bcrypt bcryptprimitives cabinet cfgmgr32 clbcatq combase comctl32
comdlg32 coremessaging crypt32 cryptbase cryptnet cryptsp cryptui d2d1 d3d9 d3d11
d3d12 d3dcompiler_47 dbgcore dbghelp dcomp dhcpcsvc dnsapi dwrite dwmapi dxcore
dxgi dxva2 gdi32 gdi32full gdiplus glu32 hid imm32 iphlpapi kernel32 kernelbase ksuser
mf mfplat mfreadwrite mfuuid mmdevapi mpr msacm32 msasn1 msctf msimg32 msvcrt
mswsock ncrypt netapi32 normaliz ntdll ntmarta ole32 oleacc oleaut32 opengl32
powrprof profapi propsys psapi rasapi32 rpcrt4 secur32 sechost setupapi shcore
shell32 shlwapi sspicli textinputframework ucrtbase uiautomationcore urlmon user32
userenv usp10 uxtheme version wevtapi windowscodecs winhttp wininet winmm
winscard winspool wintrust wldap32 ws2_32 wtsapi32
""".split())


def system_dll(name):
    return name.endswith((".dll", ".drv")) and (
        name.rsplit(".", 1)[0] in SYSTEM_DLLS
        or name.startswith(("api-ms-win-", "ext-ms-win-"))
    )


def inspect(path: Path, arch: str):
    """Prüft die Maschine und erfasst normale und Delay-Load-Importe."""
    with path.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        try:
            return imports(data, MACHINES[arch])
        except (ValueError, struct.error, UnicodeError) as error:
            raise ValueError(f"{path}: {error}") from error


def imports(data, machine):
    def fields(fmt, offset):
        return struct.unpack_from("<" + fmt, data, offset)

    if data[:2] != b"MZ":
        raise ValueError("kein MZ-Header")
    (header,) = fields("I", 0x3C)
    if data[header:header + 4] != b"PE\0\0":
        raise ValueError("kein PE-Header")
    actual, count, _, _, _, optional_size, _ = fields("HHIIIHH", header + 4)
    if actual != machine:
        raise ValueError(f"PE-Maschine 0x{actual:04X}, erwartet 0x{machine:04X}")
    optional = header + 24
    if optional_size < 112 or fields("H", optional)[0] != 0x20B:
        raise ValueError("kein PE32+-Header")
    (image_base,) = fields("Q", optional + 24)
    (header_size,) = fields("I", optional + 60)
    (directories,) = fields("I", optional + 108)
    if 112 + directories * 8 > optional_size:
        raise ValueError("Datentabellen außerhalb des PE-Headers")
    sections = [
        fields("IIII", optional + optional_size + index * 40 + 8)
        for index in range(count)
    ]

    def locate(rva):
        if 0 < rva < header_size:
            return rva, min(header_size, len(data))
        for virtual_size, address, raw_size, pointer in sections:
            if address <= rva < address + max(virtual_size, raw_size):
                offset = pointer + rva - address
                limit = min(pointer + raw_size, len(data))
                if offset < limit:
                    return offset, limit
                break
        raise ValueError(f"ungültige PE-Adresse 0x{rva:X}")

    def pe_string(rva):
        offset, limit = locate(rva)
        end = data.find(b"\0", offset, min(offset + 512, limit))
        if end == -1:
            raise ValueError("unvollständiger PE-String")
        return data[offset:end].decode("ascii")

    def dll_name(name):
        name = name.lower()
        if not name or any(char in name for char in "\\/:"):
            raise ValueError(f"ungültiger DLL-Name {name!r}")
        return name

    names = set()
    for index, columns, name_index in ((1, 5, 3), (13, 8, 1)):
        if index >= directories:
            continue
        rva, size = fields("II", optional + 112 + index * 8)
        if not rva:
            continue
        cursor, limit = locate(rva)
        stride = columns * 4
        for offset in range(cursor, min(cursor + size, limit) - stride + 1, stride):
            entry = fields("I" * columns, offset)
            if not any(entry):
                break
            address = entry[name_index]
            if index == 13 and not entry[0] & 1:
                address -= image_base
            names.add(dll_name(pe_string(address)))
        else:
            raise ValueError("Importtabelle ohne Abschluss")
    if directories:
        rva, size = fields("II", optional + 112)
        if rva:
            offset, limit = locate(rva)
            if size < 40 or offset + 40 > limit:
                raise ValueError("unvollständige Exporttabelle")
            count, _, functions = fields("III", offset + 20)
            if count:
                start, limit = locate(functions)
                if start + 4 * count > limit:
                    raise ValueError("unvollständige Liste exportierter Funktionen")
                for (target,) in struct.iter_unpack("<I", data[start:start + 4 * count]):
                    # RVAs im Exportverzeichnis bezeichnen weitergeleitete
                    # Funktionen mit der Schreibweise DLL.Funktion.
                    if rva <= target < rva + size:
                        module, separator, _ = pe_string(target).rpartition(".")
                        if not separator:
                            raise ValueError("ungültige Exportweiterleitung")
                        names.add(dll_name(module if module.lower().endswith(".dll") else module + ".dll"))
    return names
