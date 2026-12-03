import base64
import hashlib
import io
import json
import multiprocessing
import os
import plistlib
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import feed
import update
import verify


def release(current="2.0.0", data=b"package"):
    return {"schema": 1, "product": "fastra", "arch": "x86_64", "package": "tar.gz",
            "version": current, "size": len(data), "sha256": hashlib.sha256(data).hexdigest(),
            "url": feed.package_url(current)}


def paused_check(connection):
    def wait_for_parent(stage):
        connection.send(stage)
        if not connection.poll(10):
            raise TimeoutError("Parent did not resume update check")
        connection.recv()

    def installed_runtime():
        wait_for_parent("runtime")
        return None, None, "2.0.0"

    def fetch(url, limit):
        wait_for_parent("network")
        return json.dumps(release()).encode()

    try:
        with patch.object(update, "installed_runtime", side_effect=installed_runtime), \
             patch.object(update, "fetch", side_effect=fetch), \
             patch.object(update, "read_feed", side_effect=json.loads), \
             patch.object(sys, "argv", ["update.py", "check"]):
            connection.send(update.main())
    finally:
        connection.close()


class Updates(unittest.TestCase):
    def test_only_new_stable_linux_release_with_bound_digest(self):
        self.assertEqual(update.select_release(release(), "1.189.0")["status"], "available")
        self.assertEqual(update.select_release(release(), "2.0.0")["status"], "current")
        self.assertEqual(update.select_release(release(), "3.0.0")["status"], "current")

    def test_linux_feed_uses_the_project_publisher_key(self):
        plist = Path(__file__).resolve().parents[3] / "app" / "Info.plist"
        self.assertEqual(feed.PUBLIC_KEY, plistlib.loads(plist.read_bytes())["SUPublicEDKey"])

    def test_signed_manifest_verifies_exact_bytes_and_identity(self):
        with tempfile.TemporaryDirectory() as temporary:
            work = Path(temporary)
            key, payload, signature = (work / name for name in ("key", "payload", "signature"))
            subprocess.run(["openssl", "genpkey", "-algorithm", "Ed25519", "-out", key], check=True)
            public_der = subprocess.check_output(
                ["openssl", "pkey", "-in", key, "-pubout", "-outform", "DER"])
            public_key = base64.b64encode(public_der[-32:])

            def signed(value):
                payload.write_text(json.dumps(value))
                subprocess.run(["openssl", "pkeyutl", "-sign", "-rawin", "-inkey", key,
                                "-in", payload, "-out", signature], check=True)
                return {"payload": payload.read_text(),
                        "signature": base64.b64encode(signature.read_bytes()).decode()}

            def read(envelope):
                return feed.read_feed(json.dumps(envelope).encode(), public_key)

            value = release()
            self.assertEqual(read(signed(value)), value)
            tampered = signed(value)
            tampered["payload"] += " "
            with self.assertRaisesRegex(ValueError, "signature"):
                read(tampered)
            with self.assertRaises(ValueError):
                feed.read_feed(json.dumps(signed(value)).encode())  # Fremder Schlüssel.
            for field, bad in (("sha256", None), ("arch", "aarch64"), ("product", "other"),
                               ("package", "deb"), ("url", "https://example.org/evil.tar.gz"),
                               ("size", feed.MAX_PACKAGE + 1), ("size", True),
                               ("version", "v../../evil")):
                with self.subTest(field=field, bad=bad), self.assertRaises(ValueError):
                    read(signed({**value, field: bad}))

    def test_https_downgrade_refused(self):
        with self.assertRaises(ValueError):
            update.HTTPSRedirect().redirect_request(None, None, 302, "", {}, "http://example.org/pkg")

    def test_preferences_do_not_override_other_settings(self):
        with tempfile.TemporaryDirectory() as temporary, patch.dict(os.environ, XDG_CONFIG_HOME=temporary):
            self.assertTrue(update.preferences()["automatic"])
            update.save_preferences({"automatic": False, "checked_at": 123})
            self.assertEqual(update.preferences(), {"automatic": False, "checked_at": 123})

    def test_check_preserves_concurrent_disable_across_processes(self):
        with tempfile.TemporaryDirectory() as temporary, patch.dict(os.environ, XDG_CONFIG_HOME=temporary):
            update.save_preferences({"automatic": True, "checked_at": 0, "other": "preserved"})
            context = multiprocessing.get_context("spawn")
            parent, child = context.Pipe()
            process = context.Process(target=paused_check, args=(child,))
            process.start()
            child.close()

            def receive():
                self.assertTrue(parent.poll(10), "Update child did not reach the expected stage")
                return parent.recv()

            def set_automatic(action):
                result = subprocess.run([sys.executable, "-B", update.__file__, action],
                                        check=True, capture_output=True, text=True, timeout=10)
                return json.loads(result.stdout)

            try:
                # Die alte Implementierung hatte vor der Laufzeitprüfung bereits
                # gelesen; disable schreibt garantiert vor deren Fortsetzung.
                self.assertEqual(receive(), "runtime")
                self.assertFalse(set_automatic("disable")["automatic"])
                parent.send("continue")
                self.assertEqual(receive(), "network")
                prefs = update.preferences()
                self.assertFalse(prefs["automatic"])
                self.assertGreater(prefs["checked_at"], 0)
                # Während fetch wartet, müssen andere Prozesse weiter schreiben
                # können und dabei den gerade gespeicherten Zeitstempel erhalten.
                enabled = set_automatic("enable")
                self.assertTrue(enabled["automatic"])
                self.assertEqual(enabled["checked_at"], prefs["checked_at"])
                disabled = set_automatic("disable")
                self.assertFalse(disabled["automatic"])
                self.assertEqual(disabled["checked_at"], prefs["checked_at"])
                parent.send("continue")
                self.assertEqual(receive(), {"status": "current"})
                process.join(10)
                self.assertEqual(process.exitcode, 0)
                prefs = update.preferences()
                self.assertFalse(prefs["automatic"])
                self.assertEqual(prefs["other"], "preserved")
            finally:
                if process.is_alive():
                    process.terminate()
                process.join(10)
                parent.close()

    def test_disabled_or_recent_automatic_check_never_contacts_network(self):
        for prefs in ({"automatic": False, "checked_at": 0},
                      {"automatic": True, "checked_at": update.time.time()}):
            with tempfile.TemporaryDirectory() as temporary, \
                 patch.dict(os.environ, XDG_CONFIG_HOME=temporary), \
                 patch.object(update, "preferences", return_value=prefs), \
                 patch.object(update, "installed_runtime", return_value=(None, None, "1.189.0")), \
                 patch.object(update, "fetch", side_effect=AssertionError("Unexpected network")), \
                 patch.object(sys, "argv", ["update.py", "check", "--automatic"]):
                self.assertEqual(update.main(), {"status": "skipped"})

    def package(self, root, value):
        runtime = root / ("runtime-" + value)
        runtime.mkdir()
        hashes = {}
        for name in ("bin/fastra", "bin/fastra-control", "bin/fastra-diff", "libexec/fastra-linux",
                     "libexec/fastra-control", "libexec/fastra-diff", "share/licenses/fastra/LICENSE",
                     "libexec/fastra-update/update.py", "libexec/fastra-update/install.py", "libexec/fastra-update/verify.py",
                     "share/icons/hicolor/256x256/apps/fastra.png"):
            file = runtime / name; file.parent.mkdir(parents=True, exist_ok=True)
            file.write_bytes(b"#!/bin/sh\nexit 0\n"); file.chmod(0o755)
            hashes[name] = hashlib.sha256(file.read_bytes()).hexdigest()
        if tuple(map(int, value.split("."))) >= (1, 243, 14):
            name = "libexec/fastra-update/feed.py"
            (runtime / name).write_text("# Synthetic update helper\n")
            hashes[name] = hashlib.sha256((runtime / name).read_bytes()).hexdigest()
        if tuple(map(int, value.split("."))) >= (1, 198, 0):
            for name in ("runtime/LICENSE", "grammar/LICENSE", "runtime/src/unicode/LICENSE", "SOURCES.json"):
                name = "share/licenses/fastra/regex-syntax/" + name
                file = runtime / name; file.parent.mkdir(parents=True, exist_ok=True)
                file.write_text("Synthetic complete-license fixture\n")
                hashes[name] = hashlib.sha256(file.read_bytes()).hexdigest()
        folding_revision = None
        if tuple(map(int, value.split("."))) >= (1, 217, 0):
            source = Path(__file__).resolve().parents[3] / "crates/fastra-core/native/folding"
            catalog = json.loads((source / "catalog.json").read_text())
            folding_revision = catalog["mac_catalog_revision"]
            files = [(source / "catalog.json", "catalog.json")]
            for grammar in catalog["grammars"]:
                files += [(source / grammar["repository"] / name, grammar["repository"] + "/" + name) for name in grammar["license_files"]]
            for original, name in files:
                name = "share/licenses/fastra/folding/" + name
                file = runtime / name; file.parent.mkdir(parents=True, exist_ok=True)
                file.write_bytes(original.read_bytes())
                hashes[name] = hashlib.sha256(file.read_bytes()).hexdigest()
        manifest = {"format": 1, "version": value, "architecture": "x86_64",
                    "source_sha256": hashlib.sha256(value.encode()).hexdigest(), "sha256": hashes, "symlinks": {}}
        if tuple(map(int, value.split("."))) >= (1, 198, 0):
            manifest["regex_syntax_revisions"] = {"runtime": "da6fe9beb4f7f67beb75914ca8e0d48ae48d6406", "grammar": "b2ac15e27fce703d2f37a79ccd94a5c0cbe9720b"}
        if folding_revision is not None: manifest["folding_catalog_revision"] = folding_revision
        (runtime / "manifest.json").write_text(json.dumps(manifest))
        archive = root / f"fastra-{value}-linux-x86_64.tar.gz"
        with tarfile.open(archive, "w:gz") as output: output.add(runtime, arcname="fastra")
        (root / "SHA256SUMS").write_text(hashlib.sha256(archive.read_bytes()).hexdigest() + "  " + archive.name + "\n")
        return archive

    def test_new_syntax_runtime_requires_pins_and_all_license_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            self.package(root, "2.0.0")
            runtime = root / "runtime-2.0.0"
            verify.runtime(runtime)
            path = runtime / "manifest.json"
            original = json.loads(path.read_text())
            for change in ("pin", "license"):
                value = json.loads(json.dumps(original))
                if change == "pin": value["regex_syntax_revisions"]["grammar"] = "0" * 40
                else: del value["sha256"]["share/licenses/fastra/regex-syntax/runtime/src/unicode/LICENSE"]
                path.write_text(json.dumps(value))
                with self.assertRaises(ValueError): verify.runtime(runtime)

    def test_folding_catalog_requires_complete_original_licenses_and_regular_file(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            self.package(root, "2.0.0")
            runtime = root / "runtime-2.0.0"
            verify.runtime(runtime)
            path = runtime / "manifest.json"
            original = json.loads(path.read_text())
            bad = json.loads(json.dumps(original)); bad["folding_catalog_revision"] = "0" * 40
            path.write_text(json.dumps(bad))
            with self.assertRaises(ValueError): verify.runtime(runtime)
            bad = json.loads(json.dumps(original))
            name = next(name for name in bad["sha256"] if name.endswith("folding/tree-sitter-bash/LICENSE"))
            del bad["sha256"][name]
            path.write_text(json.dumps(bad))
            with self.assertRaises(ValueError): verify.runtime(runtime)
            path.write_text(json.dumps(original))
            catalog = runtime / "share/licenses/fastra/folding/catalog.json"
            moved = root / "outside-catalog.json"; catalog.rename(moved); catalog.symlink_to(moved)
            with self.assertRaisesRegex(ValueError, "Invalid folding license catalog file"):
                verify.runtime(runtime)

    def test_real_atomic_install_and_failed_download_preserve_current(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            prefix = root / "prefix with spaces"
            old = self.package(root, "1.189.0")
            subprocess.run([sys.executable, "-B", str(Path(update.__file__).with_name("install.py")),
                            "--prefix", str(prefix), "--package", str(old)], check=True, capture_output=True)
            link = prefix / "share/fastra/current"
            old_runtime = link.resolve()
            new = self.package(root, "2.0.0")
            data = new.read_bytes()
            ticket = update.select_release(feed.package_manifest(new, "2.0.0"), "1.189.0")
            opener = unittest.mock.Mock()
            opener.open.return_value = io.BytesIO(b"corrupted")
            with patch.object(update.urllib.request, "build_opener", return_value=opener):
                with self.assertRaises(ValueError): update.install(ticket, old_runtime, prefix, "1.189.0")
            self.assertEqual(link.resolve(), old_runtime)
            opener.open.return_value = io.BytesIO(data)
            with patch.object(update.urllib.request, "build_opener", return_value=opener):
                self.assertEqual(update.install(ticket, old_runtime, prefix, "1.189.0")["status"], "installed")
            self.assertNotEqual(link.resolve(), old_runtime)
            self.assertTrue(old_runtime.is_dir())
            self.assertEqual(json.loads((link / "manifest.json").read_text())["version"], "2.0.0")
            self.assertFalse(list(prefix.rglob("__pycache__")))
            rejected = subprocess.run([sys.executable, "-B", str(Path(update.__file__).with_name("install.py")),
                "--prefix", str(prefix), "--package", str(new), "--expected-current", str(old_runtime),
                "--expected-version", "2.0.0"], capture_output=True)
            self.assertNotEqual(rejected.returncode, 0)
            self.assertIn(b"Installed version changed", rejected.stderr)

    def test_wrong_package_version_does_not_switch(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            archive = self.package(root, "1.189.0")
            data = archive.read_bytes()
            ticket = update.select_release(release(data=data), "1.188.0")
            opener = unittest.mock.Mock(); opener.open.return_value = io.BytesIO(data)
            with patch.object(update.urllib.request, "build_opener", return_value=opener):
                with self.assertRaisesRegex(ValueError, "identity"):
                    update.install(ticket, root / "old", root / "prefix", "1.188.0")


if __name__ == "__main__": unittest.main()
