# Quellarchive zu Fastra für Windows

Für jede veröffentlichte Architektur gehört ein
`Fastra-<Version>-windows-<Architektur>-sources.zip` zu den Portable- und
Setup-ZIPs derselben Version. `SHA256SUMS.txt` enthält die Prüfsummen aller
drei Dateien. `source-manifest.json` ordnet das Archiv den Programmdateien
anhand ihrer SHA-256-Werte zu und verzeichnet die enthaltenen Dateien. Unter
`upstream/gnome/` liegen die Originalarchive von GTK, GtkSourceView und
Pango. Unter `upstream/msys2/` liegen die Quellpakete mit den MSYS2-Rezepten,
Upstream-Quellen und Patches der mitgelieferten Pakete. Das Manifest nennt
das genaue MSYS2-Paket mit Version und verweist auf den verwendeten Stand
des jeweiligen PKGBUILD. Die zum Programm gehörende Fassung von
`runtime-manifest.json` liegt im Quellarchiv und im Programmverzeichnis.

## Laufzeitbibliotheken nachbauen

Den im Manifest verlinkten Fastra-Tag auschecken. Die beigefügten Skripte und
Patches verwenden dieselben Verzeichnisse wie der Checkout. Die [Windows-Bauanleitung
des Projekts](https://github.com/DanielMuellerIR/fastra/blob/main/windows/README.md)
beschreibt die benötigten Werkzeuge und den Cargo-Build. Für eine bestimmte
Version die Anleitung aus dem Checkout verwenden.

Den MSYS2-Paketstand aus `msys2-toolchain.json` für die gewählte Architektur
bereitstellen. Für gebündelte MSYS2-Pakete enthält das zugeordnete Archiv das
`PKGBUILD` und dessen Quellen. In der passenden CLANG64- oder CLANGARM64-Shell
kann das jeweilige Paket mit `makepkg-mingw` nach Anleitung des PKGBUILD
gebaut werden. Die GNOME-Archive unverändert in den Quellen-Cache kopieren.
Den x64-Build aus dem Projektverzeichnis in PowerShell starten.

```powershell
python tools/windows-native/build-runtime.py --arch x64 --offline `
    --source-cache path/to/sources/upstream/gnome `
    --toolchain-lock path/to/sources/msys2-toolchain.json
.\windows\build.ps1 -Arch x64
```

Das Skript passt die Kontextzeilen der gemeinsam mit Linux gepflegten Patches
an die Windows-Quellversionen an, wendet die Patches an und ruft Meson mit
den im Skript verzeichneten Optionen auf. Der anschließende Laufzeittest
prüft Versionen und das Zusammenspiel der Bibliotheken. Für ARM64 jeweils
`--arch arm64` und `-Arch arm64` verwenden. Das Quellarchiv setzt einen
GTK-Build aus den angegebenen Quellen voraus.

Microsoft stellt den WebView2-Loader als Teil des im Manifest genannten
SDK-NuGet-Pakets bereit. Der Eintrag dokumentiert SDK-Version und
Prüfsummen für Paket, Loader und Lizenz. Die WebView2-Laufzeit kommt vom
Zielsystem. Die `Cargo.lock` und die Quellen des Projekt-Tags gehören zum
Nachbau der Rust-Programme. Die Liste der MSYS2-Werkzeugpakete im Archiv
dokumentiert die Build-Umgebung. Der Archivbau überprüft die Zuordnung und
Integrität der Eingaben. Ein bytegleicher Neubau hängt zusätzlich von
Toolchain, Checkout-Zeilenenden und weiteren Buildbedingungen ab.
