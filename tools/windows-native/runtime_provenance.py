"""Erzeugt öffentliche Herkunftsdaten aus dem geprüften Runtime-Build."""

import re
from pathlib import Path

from common import ACCESSKIT, GTK, PANGO, RUNTIME_PATCHES, RUNTIME_RECIPE, RUNTIME_SOURCES
from common import SOURCEVIEW, WEBVIEW, runtime_source, sha256

SHA256 = re.compile(r"[0-9a-f]{64}")
PACKAGE_NAME = re.compile(r"[a-z0-9][a-z0-9@._+-]*")
PACKAGE_VERSION = re.compile(r"[A-Za-z0-9][A-Za-z0-9.:_+~-]*")
DLL_NAME = re.compile(r"[a-zA-Z0-9][a-zA-Z0-9_.+-]*\.dll", re.IGNORECASE)


def valid_digest(value):
    return isinstance(value, str) and SHA256.fullmatch(value) is not None


def valid_packages(packages):
    return isinstance(packages, dict) and bool(packages) and all(
        PACKAGE_NAME.fullmatch(name) and isinstance(version, str) and PACKAGE_VERSION.fullmatch(version)
        for name, version in packages.items()
    )


def recipe_hashes():
    return {name: sha256(Path(__file__).with_name(name)) for name in RUNTIME_RECIPE}


def verify_runtime_inputs(inputs, arch, require_current_recipe=False):
    if inputs.get("arch") != arch:
        raise ValueError("Runtime-Manifest und Zielarchitektur stimmen nicht überein.")
    sources = {
        name: {"version": version, "sha256": digest}
        for name, (version, digest) in RUNTIME_SOURCES.items()
    }
    if inputs.get("sources") != sources:
        raise ValueError("Quellen im Runtime-Manifest stimmen nicht mit den festgelegten Quellen überein.")
    patches = {path.name: sha256(path) for path in RUNTIME_PATCHES}
    if inputs.get("patches") != patches:
        raise ValueError("Runtime-Patch-SHA-256 stimmt nicht mit dem Checkout überein.")
    recipe = inputs.get("recipe", {})
    if (set(recipe) != set(RUNTIME_RECIPE) or not all(map(valid_digest, recipe.values()))
            or recipe["probe-runtime.c"] != sha256(Path(__file__).with_name("probe-runtime.c"))
            or (require_current_recipe and recipe != recipe_hashes())):
        raise ValueError("Runtime-Baurezept stimmt nicht mit dem Checkout überein.")
    if (not valid_digest(inputs.get("accesskit_sha256"))
            or (inputs.get("gtk_reuse_sha256") is not None
                and not valid_digest(inputs["gtk_reuse_sha256"]))):
        raise ValueError("Die Runtime-Bibliotheken im Manifest haben ungültige Prüfsummen.")


def runtime_dlls(manifest):
    dlls = manifest["dlls"]
    if (not {GTK, PANGO, SOURCEVIEW}.issubset(dlls)
            or len(dlls) != len({name.casefold() for name in dlls})
            or not all(DLL_NAME.fullmatch(name) and valid_digest(digest) for name, digest in dlls.items())):
        raise ValueError("Die Liste der Runtime-DLLs im Manifest ist ungültig.")
    return dlls


def public_manifest(manifest, packages, bundle, arch, version, date):
    inputs = manifest["inputs"]
    verify_runtime_inputs(inputs, arch)
    if not valid_packages(packages):
        raise ValueError("Ungültige MSYS2-Paketdaten im Bundle.")
    # Nur die tatsächlich kopierten DLLs und MSYS2-Pakete veröffentlichen.
    # Das SDK-Inventar, die Pfade und der vollständige lokale Paketstand
    # werden für die Prüfung des Builds verwendet.
    dlls = {
        name: digest for name, digest in runtime_dlls(manifest).items() if (bundle / name).is_file()
    }
    dlls[ACCESSKIT] = inputs["accesskit_sha256"]
    dlls[WEBVIEW] = sha256(bundle / WEBVIEW)
    result = {
        "schema": 1, "arch": arch, "version": version, "date": date,
        "sources": {name: runtime_source(name) for name in RUNTIME_SOURCES},
        "patches": inputs["patches"], "recipe": inputs["recipe"],
        "gtk_reuse_sha256": inputs["gtk_reuse_sha256"],
        "msys2_packages": packages, "dlls": dlls,
    }
    verify_public_dlls(result, bundle, arch)
    return result


def verify_public_dlls(manifest, bundle, arch):
    if manifest.get("schema") != 1 or manifest.get("arch") != arch:
        raise ValueError("Öffentliches Runtime-Manifest passt nicht zur Zielarchitektur.")
    dlls = runtime_dlls(manifest)
    if not {ACCESSKIT, WEBVIEW}.issubset(dlls) or not valid_packages(manifest.get("msys2_packages")):
        raise ValueError("Öffentliches Runtime-Manifest ist unvollständig.")
    for name, digest in dlls.items():
        if sha256(bundle / name) != digest:
            raise ValueError(f"Runtime-Manifest passt nicht zur mitgelieferten DLL: {name}")
