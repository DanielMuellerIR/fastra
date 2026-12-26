# Fastra für Windows 11 bauen und paketieren

Die Befehle laufen vom Repo-Root in PowerShell. ARM64 verwendet MSYS2
`clangarm64` und Rust `aarch64-pc-windows-gnullvm`. x64 verwendet `clang64` und
`x86_64-pc-windows-gnullvm`. PowerShell 5.1 genügt für Build, Setup und
Deinstallation. Build und Packaging benötigen außerdem natives Python 3.12+,
Cargo, Clang/LLD, Meson 1.8+, Ninja, pkgconf und GNU patch. Zum Signieren ist
OpenSSL 3 mit Ed25519-Unterstützung nötig.

## Runtime und Cargo

Je Architektur einen zusammenpassenden MSYS2-Paketstand bereitstellen. Dazu
gehören die GTK-/Pango-Buildabhängigkeiten, AccessKit C 0.18, GtkSourceView 5,
GLib, GdkPixbuf samt Loadern, Adwaita und hicolor sowie ICU **78.3**. Auch
transitive ICU-Abhängigkeiten müssen zur ABI 78 passen. Meson lädt keine
Fallback-Abhängigkeiten. Die gewählte MSYS2-Installation lässt sich mit
`--msys-root` beziehungsweise `-MsysRoot` setzen.

```powershell
python tools/windows-native/build-runtime.py --arch arm64 --skip-if-valid
python tools/windows-native/build-runtime.py --arch x64 --skip-if-valid
.\windows\build.ps1 -Arch arm64
.\windows\build.ps1 -Arch x64
```

Der Runtime-Build prüft die Tarball-SHA-256, baut in einem eigenen Präfix und
verändert das MSYS2-SDK nicht. Der Probeprozess lädt die DLLs, prüft die
Bibliotheksversionen, ruft die Pango-Fähigkeitsfunktion auf und prüft das
Verhalten bei einem überbreiten Tab. GTK 4.24.2 und GtkSourceView 5.22.1
werden mit den Eingabeprüfungen aus `tools/linux-native/` gebaut. Der
Probeprozess prüft deren Signale und Eigenschaften. Der Selbsttest im Paket
prüft zusätzlich, dass ein Veto vor dem Ersetzen und Löschen greift und ein
anschließender erlaubter Vorgang den Text tatsächlich ändert. Der PE-Import von `libaccesskit-c-0.18.dll`
belegt die GTK-Anbindung. `runtime-manifest.json` enthält DLL-Prüfsummen,
Quellversionen, Paketstand und Patch-Prüfsummen.

`--offline` nutzt die vorab bereitgestellten Tarballs in `windows/out/sources`
oder in `--source-cache`. Für einen Wiederholungsbuild kann man
`inputs.packages` aus dem Runtime-Manifest als JSON-Array speichern und über
`--toolchain-lock` gegen den installierten Paketstand prüfen. Für bytegleiche
ZIPs dieselben Eingabedateien, dieselbe Python-/zlib-Version und denselben
Checkout-Zeilenendenmodus verwenden. Buildpfade, SDK, Rust-Toolchain und
MSYS2-Paketstand für Wiederholungsbuilds festhalten.

Eine vorhandene GTK-DLL lässt sich über `--reuse-gtk-dll` übernehmen, wenn sie
dieselben Eingabepatches enthält. Der Build prüft Maschinenkennung,
AccessKit-Import, GTK-Version und die Eingabeschnittstellen. In diesem Fall kommen GTK-Header
und Importbibliotheken aus dem MSYS2-GTK-SDK in Version 4.24.2. Die DLL wird
mit ihrer eigenen Prüfsumme im Runtime-Manifest erfasst.

## Pakete und Feed

GLib verwendet unter Windows `gdbus.exe` aus dem Paket für den lokalen
Sitzungsbus. Die Einzelinstanz von Fastra nutzt weiterhin Named Pipes.
Der Paketbau prüft die Architektur und Abhängigkeiten des Helfers und die
Prüfsummen der angepassten Editorbibliotheken.

`-WebView2Root` zeigt auf `runtimes` des entpackten
Microsoft.Web.WebView2-NuGet-Pakets mit den Unterpfaden
`win-arm64/native/WebView2Loader.dll` und `win-x64/native/WebView2Loader.dll`.
`-WebView2License` erwartet den dazugehörigen SDK-Lizenztext. Für die
Webansicht muss der Microsoft WebView2 Runtime auf dem Zielsystem vorhanden
sein. Fehlen einem verwendeten MSYS2-Paket mitgelieferte Lizenztexte, erwartet
der Collector dessen Upstream-Lizenztexte in einem Unterordner mit dem vollen
MSYS2-Paketnamen unter `-LicenseOverrides`.

```powershell
.\windows\package.ps1 -WebView2Root inputs/webview2/runtimes `
    -WebView2License inputs/webview2/LICENSE.txt `
    -BaseUrl https://example.org/fastra/releases/1.243.89
```

Das standardmäßig leere Ziel `windows/out/release` erhält pro Architektur
ein `*-portable.zip` und ein `*-setup.zip` sowie `SHA256SUMS.txt`. Ein Durchlauf
mit beiden Architekturen erstellt außerdem `windows-feed.json`. `-Arch arm64`
oder `-Arch x64` erzeugt Einzelpakete für lokale Prüfungen. Die Feed-URLs
verweisen auf die Setup-ZIPs, deren Bytegröße und SHA-256 im Feed stehen.
Für Offline-Tests `-OfflineTest` und beispielsweise
`-BaseUrl file:///C:/FastraTest/release` angeben. Im Release verweist die
Basis auf das HTTPS-Verzeichnis der veröffentlichten Pakete.

`-SigningKey` signiert den Feed beim Paketieren. Signieren und Prüfen gehen
auch separat mit einem privaten beziehungsweise öffentlichen Ed25519-PEM:

```powershell
python windows/sign-feed.py sign windows/out/release/windows-feed.json --key keys/feed-private.pem
python windows/sign-feed.py verify windows/out/release/windows-feed.json --key keys/feed-public.pem
```

Die optionale Eigenschaft `signature` enthält die 64 Signaturbytes als
Standard-Base64. Signiert wird UTF-8-JSON ohne `signature`, mit lexikografisch
sortierten Objektschlüsseln, ohne Trennzeichen-Leerraum und ohne abschließenden
Zeilenumbruch. Beim nachträglichen Signieren ändert sich die Feed-SHA-256,
daher muss der Eintrag in `SHA256SUMS.txt` anschließend den signierten Feed
referenzieren. `package.ps1 -SigningKey` erzeugt die Liste in dieser Reihenfolge.

## Installation und Smoke-Test

Das portable ZIP vollständig entpacken und `Fastra.exe` starten. `.portable`
markiert das Bundle. Der Launcher übergibt zusätzlich `FASTRA_PORTABLE=1`
und `FASTRA_DISABLE_UPDATES=1` an den App-Prozess.

Für eine Installation das Setup-ZIP vollständig entpacken und `install.cmd`
öffnen. Dasselbe Setup-Verfahren installiert ein Update in ein neues
`versions/<version>` und aktiviert es erst mit dem atomaren Austausch von
`current-version.txt`. Laufende App-Sitzungen behalten ihre Version. Der
stabile Launcher ist im Startmenü und über HKCU App Paths erreichbar.
`uninstall.cmd` und der Windows-Eintrag „Installierte Apps“ entfernen die
Installation. `uninstall.cmd -CloseRunning` bittet laufende Fastra-Fenster
regulär zu schließen. Offene Speicherdialoge oder weiterlaufende Prozesse
blockieren die Deinstallation. Benutzerdokumente, Konfiguration außerhalb
des Installationsbestands und zusätzliche Dateien im Installationsordner
bleiben erhalten.

Für isolierte Setup- und Deinstallationstests akzeptieren `install.ps1` und
`uninstall.ps1 -TestRoot` mit einem eigenen Ordner namens `FastraTest-<id>`.
Im installierten Testordner erkennen `uninstall.cmd` und `uninstall.ps1`
das Ziel auch ohne `-TestRoot`. Beide Skripte verwenden den Testordner
und die zugehörigen Schlüssel
`HKCU:\Software\FastraTest-<id>-AppPaths` und
`HKCU:\Software\FastraTest-<id>-Uninstall`.

Für parallele IPC-Tests denselben Wert in `FASTRA_WINDOWS_TEST_NAMESPACE`
für Fastra, `fastra-control` und `fastra-diff` setzen. Der Wert darf 1 bis
64 ASCII-Buchstaben, Ziffern, Bindestriche oder Unterstriche enthalten.

```powershell
.\windows\test-smoke.ps1 -Bundle windows/out/smoke/portable -Arch arm64
.\windows\test-smoke.ps1 -Bundle "$env:LOCALAPPDATA/Fastra" -Arch x64
```

In einer normalen interaktiven Windows-Sitzung prüft
`windows/test-file-start.ps1 -Bundle windows/out/smoke/portable` zusätzlich
den ersten sichtbaren Tab über Windows UI Automation. Der Test startet
Launcher und Editor jeweils mit einer eigenen Textdatei und getrennten
Einstellungen. Auch mit installiertem Poor Man’s Text muss der Dateiname
direkt erscheinen.

Das Smoke-Skript prüft die PE-Maschine, den Importgraphen samt Delay-Imports
und startet App und Launcher mit bereinigtem PATH für `--version`. Der
Bundle-Collector ist auch separat nutzbar. `collect-runtime.py --help` listet
die Quellen und `--verify-only --arch <arch> --output <bundle>` prüft ein
vorhandenes Bundle ohne Zugriff auf MSYS2.

Der Windows-Updater in `crates/fastra-linux/src/updates/windows.rs` prüft den
signierten `windows-feed.json` (Ed25519) und den SHA-256-Hash des Setup-ZIPs
und installiert das Update nach expliziter Nutzerfreigabe über dasselbe
atomare `versions/<version>`- und `current-version.txt`-Verfahren. Im
portablen Modus (`FASTRA_DISABLE_UPDATES=1`) bleiben Updates deaktiviert.

## Stabile Updates veröffentlichen

Zum Versionsrelease gehören die vier ZIPs und `SHA256SUMS.txt` mit deren
Prüfsummen. Der Appcast-Workflow prüft beide Setup-Archive samt eingebettetem
Installationsmanifest und signiert das daraus erzeugte Windows-Manifest.
Die signierte Datei liegt anschließend neben dem Appcast auf GitHub Pages.
Erst nach Prüfung von Signatur, Version und beiden Paket-Hashes die Datei
als `windows-feed.json` im Kanal-Release `windows-stable` bereitstellen.
Das Versionsrelease bleibt dabei als neueste Version markiert.
