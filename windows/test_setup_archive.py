"""Regressionstests für die Prüfung vor dem Signieren des Windows-Feeds."""

import hashlib
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from zipfile import BadZipFile, ZipFile, ZIP_BZIP2, ZIP_DEFLATED

from setup_archive import MAX_ARCHIVE, SETUP_SCRIPTS, verify_setup

spec = importlib.util.spec_from_file_location("sign_feed", Path(__file__).with_name("sign-feed.py"))
sign_feed = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sign_feed)

RELEASE = {"version": "1.244.8", "date": "2026-12-27", "arch": "x64"}


def program(machine=0x8664):
    return b"MZ" + bytes(58) + (64).to_bytes(4, "little") + b"PE\0\0" + machine.to_bytes(2, "little")


class SetupArchiveTests(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.setup = Path(work.name) / "setup.zip"

    def write_setup(self, bundle=None, extra=(), scripts=SETUP_SCRIPTS, inner_method=0, outer_method=0, app=program()):
        payload = io.BytesIO()
        with ZipFile(payload, "w", compression=inner_method) as inner:
            inner.writestr("Fastra.exe", program())
            inner.writestr("version/fastra-app.exe", app)
            inner.writestr("version/bundle.json", json.dumps(bundle or RELEASE))
            for name in extra:
                inner.writestr(name, b"unexpected")
        data = payload.getvalue()
        manifest = {**RELEASE, "sha256": hashlib.sha256(data).hexdigest(), "size": len(data)}
        with ZipFile(self.setup, "w", compression=outer_method) as outer:
            outer.writestr("payload.zip", data)
            outer.writestr("setup.json", json.dumps(manifest))
            for script in scripts:
                outer.writestr(script, f"script for {script}".encode())

    def test_client_formats_and_machine(self):
        self.write_setup(inner_method=ZIP_DEFLATED, outer_method=ZIP_DEFLATED)
        verify_setup(self.setup, **RELEASE)
        for args in ({"inner_method": ZIP_BZIP2}, {"outer_method": ZIP_BZIP2},
                     {"app": program(0xaa64)}, {"app": b"text"}):
            self.write_setup(**args)
            with self.subTest(args=args), self.assertRaises(ValueError):
                verify_setup(self.setup, **RELEASE)

    def test_inner_release_must_match_even_with_valid_outer_hashes(self):
        self.write_setup()
        verify_setup(self.setup, **RELEASE)
        for change in ({"version": "1.244.7"}, {"date": "2026-12-26"}, {"arch": "arm64"}):
            with self.subTest(change=change):
                self.write_setup(bundle={**RELEASE, **change})
                with self.assertRaisesRegex(ValueError, "Bundle-Daten"):
                    verify_setup(self.setup, **RELEASE)

    def test_scripts_are_required_and_checked_for_read_errors(self):
        for script in SETUP_SCRIPTS:
            with self.subTest(script=script):
                self.write_setup(scripts=[name for name in SETUP_SCRIPTS if name != script])
                with self.assertRaisesRegex(KeyError, script):
                    verify_setup(self.setup, **RELEASE)
                self.write_setup()
                raw = self.setup.read_bytes()
                valid = f"script for {script}".encode()
                self.setup.write_bytes(raw.replace(valid, b"!" * len(valid), 1))
                with self.assertRaises(BadZipFile):
                    verify_setup(self.setup, **RELEASE)

    def test_payload_structure_and_unpacked_limit(self):
        for name in ("README.txt", "version/../outside.txt", "version/.fastra-files.json"):
            with self.subTest(name=name):
                self.write_setup(extra=[name])
                with self.assertRaisesRegex(ValueError, "Eintrag"):
                    verify_setup(self.setup, **RELEASE)
        self.write_setup(extra=[f"version/{index}.txt" for index in range(10)])
        limit = max(len(program()), len(json.dumps(RELEASE))) + 1
        with patch("setup_archive.MAX_UNPACKED", limit):
            with self.assertRaisesRegex(ValueError, "Größengrenze"):
                verify_setup(self.setup, **RELEASE)

    def test_feed_uses_the_setup_filename_and_client_size_limit(self):
        version = RELEASE["version"]
        feed = {
            "version": version, "date": RELEASE["date"],
            "packages": {arch: {
                "url": f"https://example.invalid/Fastra-{version}-windows-{arch}-setup.zip",
                "sha256": "0" * 64, "size": MAX_ARCHIVE,
            } for arch in ("arm64", "x64")},
        }
        sign_feed.validate(feed)
        arm, x64 = feed["packages"]["arm64"], feed["packages"]["x64"]
        original = arm["url"]
        for url in (x64["url"], "https://example.invalid/payload.zip"):
            with self.subTest(url=url):
                arm["url"] = url
                with self.assertRaisesRegex(ValueError, "Paket-URL"):
                    sign_feed.validate(feed)
        arm["url"] = original.replace("Fastra", "%46astra")
        sign_feed.validate(feed)
        arm["size"] += 1
        with self.assertRaisesRegex(ValueError, "Paketgröße"):
            sign_feed.validate(feed)


if __name__ == "__main__":
    unittest.main()
