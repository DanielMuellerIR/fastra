"""Prüft Windows-Herkunftsdaten und Quellarchive vollständig offline."""

import importlib.util
import io
import json
import shutil
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools/windows-native"))
from common import ACCESSKIT, GTK, PANGO, RUNTIME_PATCHES, ROOT, SOURCEVIEW, WEBVIEW, sha256, write_json
from runtime_provenance import public_manifest, recipe_hashes, runtime_dlls, verify_public_dlls
import source_bundle


def load_script(name, path):
    spec = importlib.util.spec_from_file_location(name, ROOT / path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


package_release = load_script("package_release", "tools/windows-native/package-release.py")
release_feed = load_script("release_feed", "windows/release-feed.py")
collect_runtime = load_script("collect_runtime", "tools/windows-native/collect-runtime.py")


class SourceBundleTests(unittest.TestCase):
    arch = "x64"
    version = "1.244.8"
    date = "2026-12-27"
    packages = {"mingw-w64-clang-x86_64-poppler": "26.12.0-1"}

    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.work = Path(work.name)
        self.bundle = self.work / "bundle"
        self.licenses = self.bundle / "licenses"
        self.licenses.mkdir(parents=True)
        self.runtime = self.work / "runtime"
        (self.runtime / self.arch).mkdir(parents=True)
        self.cache = self.work / "cache"
        self.cache.mkdir()
        self.gnome = {}
        for component in ("gtk", "gtksourceview", "pango"):
            archive = self.cache / f"{component}-1.0.0.tar.xz"
            license = b"GNOME test license"
            self.write_tar(archive, {f"{component}-1.0.0/COPYING": license})
            folder = self.licenses / component
            folder.mkdir()
            (folder / "COPYING").write_bytes(license)
            self.gnome[component] = ("1.0.0", sha256(archive))
        runtime_sources = patch.dict("common.RUNTIME_SOURCES", self.gnome)
        runtime_sources.start()
        self.addCleanup(runtime_sources.stop)

        for name in (GTK, PANGO, SOURCEVIEW, ACCESSKIT, WEBVIEW):
            (self.bundle / name).write_bytes(name.encode())
        (self.licenses / "WebView2-SDK.txt").write_bytes(b"Example SDK terms")
        (self.bundle / "THIRD-PARTY-NOTICES.md").write_bytes(b"Example notices")
        self.manifest = {
            "inputs": {
                "arch": self.arch,
                "sources": {name: {"version": version, "sha256": digest}
                            for name, (version, digest) in self.gnome.items()},
                "patches": {path.name: sha256(path) for path in RUNTIME_PATCHES},
                "recipe": recipe_hashes(),
                "accesskit_sha256": sha256(self.bundle / ACCESSKIT),
                "gtk_reuse_sha256": None,
                "packages": [f"{name} {version}" for name, version in self.packages.items()],
                "local_build": "C:/Users/example/private",
            },
            "dlls": {name: sha256(self.bundle / name) for name in (GTK, PANGO, SOURCEVIEW)},
            "sdk": {"C:/Users/example/private": "omitted"},
        }
        write_json(self.runtime / self.arch / "runtime-manifest.json", self.manifest)
        self.public = public_manifest(self.manifest, self.packages, self.bundle, self.arch, self.version, self.date)
        write_json(self.bundle / "runtime-manifest.json", self.public)
        self.msys = self.cache / "poppler-26.12.0-1.src.tar.gz"
        self.write_tar(self.msys, {"fixture/PKGBUILD": b"recipe", "fixture/poppler.tar.xz": b"source"})
        self.lock = {
            "file": self.msys.name, "sha256": sha256(self.msys), "packages": self.packages,
            "recipe": f"https://github.com/msys2/MINGW-packages/blob/{'1' * 40}/mingw-w64-poppler/PKGBUILD",
        }
        self.sdk = self.work / "sdk.nupkg"
        with ZipFile(self.sdk, "w") as archive:
            archive.writestr("Microsoft.Web.WebView2.nuspec", (
                '<package xmlns="urn:fixture"><metadata><id>Microsoft.Web.WebView2</id>'
                '<version>1.0.2</version></metadata></package>'
            ))
            archive.write(self.bundle / WEBVIEW, f"runtimes/win-{self.arch}/native/{WEBVIEW}")
            archive.write(self.licenses / "WebView2-SDK.txt", "LICENSE.txt")
        self.lock_file = self.work / "msys2.json"
        write_json(self.lock_file, [self.lock])
        self.enterContext(patch.object(release_feed, "MSYS_LOCK", self.lock_file))
        self.args = SimpleNamespace(runtime=self.runtime, source_cache=self.cache,
                                    msys_source_lock=self.lock_file, webview2_package=self.sdk)

    @staticmethod
    def write_tar(path, files):
        mode = "w:xz" if path.suffix == ".xz" else "w:gz"
        with tarfile.open(path, mode) as archive:
            for name, content in files.items():
                member = tarfile.TarInfo(name)
                member.size = len(content)
                archive.addfile(member, io.BytesIO(content))

    def test_public_manifest_omits_local_data_and_checks_dlls(self):
        self.assertNotIn("private", json.dumps(self.public))
        self.assertEqual(self.packages, self.public["msys2_packages"])
        verify_public_dlls(self.public, self.bundle, self.arch)
        (self.bundle / GTK).write_bytes(b"changed")
        with self.assertRaisesRegex(ValueError, "mitgelieferten DLL"):
            verify_public_dlls(self.public, self.bundle, self.arch)
        self.manifest["dlls"]["../stray.dll"] = "0" * 64
        with self.assertRaisesRegex(ValueError, "Runtime-DLLs"):
            runtime_dlls(self.manifest)

    def test_archive_has_sources_recipes_licenses_and_package_binding(self):
        stem = f"Fastra-{self.version}-windows-{self.arch}"
        files = [self.work / f"{stem}-{suffix}.zip" for suffix in ("portable", "setup")]
        for item in files:
            item.write_bytes(item.name.encode())
        entries = source_bundle.source_entries(
            self.args, self.bundle, self.arch, self.version, self.date, files, self.work,
        )
        archive_path = self.work / f"{stem}-sources.zip"
        package_release.write_zip(archive_path, self.date, entries)
        with ZipFile(archive_path) as archive:
            manifest = json.loads(archive.read("source-manifest.json"))
            self.assertEqual(manifest["webview2"]["version"], "1.0.2")
            for name in ("README.md", "licenses/WebView2-SDK.txt", "runtime-manifest.json",
                         "tools/windows-native/build-runtime.py",
                         "upstream/gnome/gtk-1.0.0.tar.xz", f"upstream/msys2/{self.msys.name}"):
                self.assertEqual(archive.read(name), entries[name].read_bytes())
                self.assertEqual(manifest["files"][name], sha256(entries[name]))
        release = {"arch": self.arch, "version": self.version, "date": self.date}
        sums = {path.name: sha256(path) for path in [*files, archive_path]}
        runtime = entries["runtime-manifest.json"].read_bytes()
        release_feed.verify_sources(self.work, stem, release, sums, runtime)
        with self.assertRaisesRegex(ValueError, "passt nicht"):
            release_feed.verify_sources(self.work, stem, {**release, "arch": "arm64"}, sums, runtime)
        with self.assertRaisesRegex(ValueError, "anderes Runtime-Manifest"):
            release_feed.verify_sources(self.work, stem, release, sums, b"{}")
        for change in ({"recipe": self.lock["recipe"].replace("1" * 40, "2" * 40)},
                       {"sha256": "0" * 64}):
            write_json(self.lock_file, [{**self.lock, **change}])
            with self.subTest(change=change), self.assertRaisesRegex(ValueError, "MSYS2"):
                release_feed.verify_sources(self.work, stem, release, sums, runtime)
        write_json(self.lock_file, [self.lock])
        with patch.object(release_feed, "recipe_hashes", return_value={}):
            with self.assertRaisesRegex(ValueError, "Runtime-Manifest"):
                release_feed.verify_sources(self.work, stem, release, sums, runtime)
        portable, setup = files
        original = portable.read_bytes()
        portable.unlink()
        with self.assertRaises(FileNotFoundError):
            release_feed.verify_sources(self.work, stem, release, sums, runtime)
        portable.write_bytes(b"other package")
        with self.assertRaisesRegex(ValueError, "Prüfsumme falsch"):
            release_feed.verify_sources(self.work, stem, release, sums, runtime)
        portable.write_bytes(original)

        # Selbstauskunft und alle äußeren Hashes sind konsistent, Quellen fehlen aber.
        required = ("README.md", "runtime-manifest.json")
        manifest["files"] = {name: manifest["files"][name] for name in required}
        write_json(entries["source-manifest.json"], manifest)
        package_release.write_zip(archive_path, self.date, {
            name: entries[name] for name in (*required, "source-manifest.json")
        })
        sums[archive_path.name] = sha256(archive_path)
        with self.assertRaisesRegex(ValueError, "GNOME-Quellen"):
            release_feed.verify_sources(self.work, stem, release, sums, runtime)
        sums[setup.name] = "0" * 64
        with self.assertRaisesRegex(ValueError, "passt nicht"):
            release_feed.verify_sources(self.work, stem, release, sums, runtime)

    def test_msys_lock_requires_exact_and_unique_package_coverage(self):
        for lock, message in (
            ([{**self.lock, "packages": dict.fromkeys(self.packages, "26.12.0-2")}], "Quellen fehlen"),
            ([self.lock, self.lock], "Doppelte"),
            ([{**self.lock, "file": "../escape.src.tar.gz"}], "Ungültiger Eintrag"),
            ([{**self.lock, "sha256": "0" * 64}], "SHA-256"),
        ):
            with self.subTest(message=message), self.assertRaisesRegex(ValueError, message):
                source_bundle.msys_sources(lock, self.cache, self.packages)

    def test_package_builder_adds_manifest_to_both_binary_packages(self):
        release = {"arch": self.arch, "version": self.version, "date": self.date}
        write_json(self.bundle / "bundle.json", release)
        program = b"MZ" + bytes(58) + (64).to_bytes(4, "little") + b"PE\0\0\x64\x86"
        for name in ("Fastra.exe", "fastra-app.exe"):
            (self.bundle / name).write_bytes(program)
        self.args.binaries = self.work / "binaries"
        (self.args.binaries / self.arch).mkdir(parents=True)
        write_json(self.args.binaries / self.arch / "build.json", release)
        self.args.msys_root = self.work / "msys"
        self.args.webview2_root = self.work / "webview2"
        self.args.webview2_license = self.licenses / "WebView2-SDK.txt"
        self.args.license_overrides = None
        temp = self.work / "package"
        temp.mkdir()

        def copy_bundle(arguments, check):
            self.assertTrue(check)
            shutil.copytree(self.bundle, Path(arguments[arguments.index("--output") + 1]))

        with patch.object(package_release.subprocess, "run", side_effect=copy_bundle):
            portable, setup, sources = package_release.create_packages(
                self.args, self.arch, self.version, self.date, temp,
            )
        with ZipFile(portable) as archive:
            self.assertEqual(self.public, json.loads(archive.read("runtime-manifest.json")))
        with ZipFile(setup) as archive, ZipFile(io.BytesIO(archive.read("payload.zip"))) as payload:
            self.assertEqual(self.public, json.loads(payload.read("version/runtime-manifest.json")))
        runtime = release_feed.verify_setup(setup, **release, require_runtime=True)
        sums = {path.name: sha256(path) for path in (portable, setup, sources)}
        release_feed.verify_sources(temp, f"Fastra-{self.version}-windows-{self.arch}", release, sums, runtime)

        for replacement in (None, b"wrong bytes"):
            with ZipFile(setup) as outer:
                stream = io.BytesIO(outer.read("payload.zip"))
            with ZipFile(stream) as before:
                entries = {name: before.read(name) for name in before.namelist()}
            dll = "version/" + GTK
            if replacement is None:
                del entries[dll]
            else:
                entries[dll] = replacement
            with ZipFile(stream := io.BytesIO(), "w") as archive:
                for name, value in entries.items():
                    archive.writestr(name, value)
            with ZipFile(stream) as inner, self.assertRaises((KeyError, ValueError)):
                import setup_archive
                setup_archive.check_runtime(inner)

    def test_bundle_verification_requires_runtime_manifest(self):
        (self.bundle / "runtime-manifest.json").unlink()
        with self.assertRaisesRegex(ValueError, "Runtime-Manifest fehlt"):
            collect_runtime.verify_bundle(self.bundle, self.arch, self.work, self.work)

    def test_source_lock_reports_duplicate_fields(self):
        self.lock_file.write_text('[{"file":"first","file":"second"}]', encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "msys2.json: Doppeltes JSON-Feld: file"):
            source_bundle.read_source_lock(self.lock_file)

    def test_mismatched_sdk_license_is_rejected(self):
        (self.licenses / "WebView2-SDK.txt").write_bytes(b"Different terms")
        with self.assertRaisesRegex(ValueError, "WebView2-Lizenz"):
            source_bundle.webview_source(self.sdk, self.arch, self.bundle)

    def test_mismatched_runtime_license_is_rejected(self):
        (self.licenses / "pango/COPYING").write_bytes(b"Different terms")
        with self.assertRaisesRegex(ValueError, "Lizenztext stimmt nicht"):
            source_bundle.source_entries(
                self.args, self.bundle, self.arch, self.version, self.date, [], self.work,
            )


if __name__ == "__main__":
    unittest.main()
