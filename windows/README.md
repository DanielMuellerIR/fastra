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
AccessKit-Import, GTK-Version, die Eingabeschnittstellen und Wiederholen nach
einer leeren Benutzeraktion. Der SDK-Cache prüft auch Paketbeschreibungen,
Importbibliotheken, zentrale Header und die Schemas für Sprachen und Stile.
GtkSourceView 5.22.1 bindet die Sprachen und Farbschemata selbst in die DLL
ein. Die externen Schemas stammen aus demselben SDK. Bei Wiederverwendung
der DLL kommen GTK-Header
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

Nach einem In-App-Update von 1.244.7 oder älter Fastra vor der
Deinstallation einmal starten. Der alte Updater übernimmt nur die
Programmdateien. Beim ersten Start prüft der neue Editor den aktiven
Installationspfad und die bisherigen Prüfsummen und erneuert die Skripte
aus den eingebetteten Vorlagen. Ein eigener Prozess wartet bei laufender Installation
bis zu zwei Minuten auf die Freigabe, auch wenn eine ältere Instanz die
Dateiübergabe übernimmt. Bei einer Warnung Fastra nach Abschluss der Installation
erneut starten. Das funktioniert offline. Bis dahin kann
der alte Deinstaller bei laufendem Sitzungsbus die Installation nur
teilweise entfernen. Das vollständige Setup aktualisiert die unveränderten
Skripte direkt. Lokal geänderte Skripte bleiben in beiden Fällen erhalten.

Für eine Installation das Setup-ZIP vollständig entpacken und `install.cmd`
öffnen. Auch beim Aufruf aus PowerShell 7 verwenden `install.cmd` und
`uninstall.cmd` Windows PowerShell 5.1 mit deren eigenen Systemmodulen.
Die Modulpfade der aufrufenden Sitzung bleiben unverändert.
Dasselbe Setup-Verfahren installiert ein Update in ein neues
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

Mit zwei entpackten Setup-Archiven prüft der folgende Test den Wechsel
von einer älteren Installation. Während ein GDBus-Monitor läuft, muss die
Deinstallation vor dem Entfernen des Editors abbrechen. Nach Ende des
Monitors muss sich die isolierte Installation entfernen lassen.
Mit `-LegacyUpdate` stellt der Test den Zustand nach einem alten In-App-Update
mit den bisherigen Skripten her und startet in einer interaktiven Sitzung
beide Versionen mit derselben isolierten Instanzkennung. Der neue Editor
muss den Auftrag sofort weiterreichen. Die Reparatur muss nach Freigabe
der zwölf Sekunden belegten Installationssperre abschließen.

```powershell
.\windows\test-setup-upgrade.ps1 -PreviousSetup .\old -NewSetup .\new
.\windows\test-setup-upgrade.ps1 -PreviousSetup .\old -NewSetup .\new -LegacyUpdate
```

In einer normalen interaktiven Windows-Sitzung prüft
`windows/test-file-start.ps1 -Bundle windows/out/smoke/portable` zusätzlich
beim ersten Einblenden den aktiven Tab. Das Fenster meldet den erwarteten
Dateinamen über ein eigenes Ereignis im Testnamensraum. Zusätzlich prüft
der Test den sichtbaren Namen über Windows UI Automation. Der Test startet
Launcher und Editor jeweils mit einer eigenen Textdatei und getrennten
Einstellungen. Auch mit installiertem Poor Man’s Text muss der Dateiname
direkt erscheinen.

Für den Test der Bedienungshilfen die aktuelle installierte Version starten
und **Menü → Updates …** öffnen. Der folgende PowerShell-Aufruf erwartet
genau einen laufenden Editor in derselben Sitzung.

```powershell
.\windows\test-update-status.ps1 -EditorProcessId (Get-Process fastra-app).Id
```

Der Test liest den Dialog vor dem ersten Klick über Windows UI Automation,
wählt **Jetzt prüfen** und erwartet die Meldung für eine aktuelle Version.
Er benötigt den erreichbaren Update-Kanal und installiert nichts.

Das Smoke-Skript prüft die PE-Maschine, den Importgraphen samt Delay-Imports
und startet App und Launcher mit bereinigtem PATH für `--version`. Der
Bundle-Collector ist auch separat nutzbar. `collect-runtime.py --help` listet
die Quellen und `--verify-only --arch <arch> --output <bundle>` prüft ein
vorhandenes Bundle ohne Zugriff auf MSYS2. Die Prüfung erwartet das
Runtime-Manifest und dessen DLL-Prüfsummen.

Der Windows-Updater in `crates/fastra-linux/src/updates/windows.rs` prüft den
signierten `windows-feed.json` (Ed25519) und den SHA-256-Hash des Setup-ZIPs
sowie Version, Datum und Architektur in `bundle.json`. Bei einem Setup-ZIP
prüft er die bisherigen Hashes von `install-common.ps1`, `uninstall.ps1` und
`uninstall.cmd` gegen den Installationsnachweis, bevor er sie ersetzt.
Fehlende oder lokal geänderte Skripte verhindern die Aktivierung.
Nach expliziter Nutzerfreigabe installiert er das Update über dasselbe
atomare `versions/<version>`- und `current-version.txt`-Verfahren. Im
portablen Modus (`FASTRA_DISABLE_UPDATES=1`) bleiben Updates deaktiviert.

### Gegenproben für Start, Update und Deinstallation

- Pro Prozess den ersten sichtbaren Tab prüfen. Ein später korrekt geöffnetes
  zweites Fenster kann einen leeren ersten Tab verdecken. Den Update-Status
  nach dem Wechsel der Meldung auch über UI Automation lesen. GTK konnte
  sichtbar den neuen Text zeigen, während der alte Knoten noch den vorherigen
  Namen meldete. Deshalb wird das Textelement in der Statuszeile ersetzt.
- Installation und Deinstallation auch aus PowerShell 7 aufrufen. Die beiden
  CMD-Starter setzen für Windows PowerShell den Systemmodulpfad lokal, damit
  `Get-FileHash` verfügbar bleibt. Danach die Registrierung kontrollieren.
  Für den namenlosen Standardwert unter Windows PowerShell 5.1
  `RegistryKey.DeleteValue` mit leerem Namen verwenden. Vor dem Löschen des
  Schlüssels die verbleibenden Werte prüfen und das Handle freigeben.

## Stabile Updates veröffentlichen

Zum Versionsrelease gehören die Portable-, Setup- und Quell-ZIPs beider
Architekturen samt gemeinsamem `SHA256SUMS.txt`. Der Appcast-Workflow prüft
beide Setup-Archive samt Installationsskripten und eingebettetem
Installationsmanifest, die Metadaten in `version/bundle.json` und die Hashes
der veröffentlichten Portable-ZIPs. Er vergleicht das Runtime-Manifest im
Quellarchiv mit dem Setup und prüft die zugehörigen Quellen und Baurezepte. Danach
signiert er das daraus erzeugte Windows-Manifest. Die lokale Prüfung per
`sign-feed.py sign` verwendet beide Setup-ZIPs neben dem Feed.
`python windows/test_setup_archive.py` prüft auch den Fall eines veralteten
inneren Pakets mit korrekten äußeren Prüfsummen.
Die signierte Datei liegt anschließend neben dem Appcast auf GitHub Pages.
Vor der Bereitstellung im Kanal-Release `windows-stable` Signatur,
Version und beide Paket-Hashes prüfen. Die bisherige Adresse
`windows-feed.json` bleibt auch für ältere Updater gültig. Im Releasehinweis
auf den notwendigen ersten Start vor der Deinstallation hinweisen.
Das Versionsrelease bleibt dabei als neueste Version markiert.

### Quellarchive erstellen

Der Paketbau legt die geprüften Herkunftsdaten in `runtime-manifest.json`
im Programmverzeichnis ab. Im zusätzlichen Quellarchiv stehen die
Quellpakete, Lizenzen und Bauanleitungen für dieselbe Version und Architektur.
[Archivinhalt und Nachbau](SOURCES.md)

Für den Release-Bau die drei vom Runtime-Build geprüften GNOME-Tarballs
im Quellen-Cache bereithalten. Für jedes im Bundle verwendete MSYS2-Paket
einschließlich Schriften, Icons und Daten das Quellpaket des exakten
Paketstands bereitstellen. Die Liste steht in
`runtime-manifest.json` unter `msys2_packages`, sobald ein lokales
Paket erstellt wurde. Dafür ein eigenes `-Output windows/out/inspection`
verwenden. Je Quellpaket den zugehörigen MSYS2-Commit bestimmen,
dessen `PKGBUILD` samt Patches auschecken und ein vollständiges Quellpaket mit
`makepkg-mingw --allsource` erstellen. Bei MSYS2-Basispaketen `makepkg --allsource`
verwenden. Als Archivendung `.src.tar.gz` oder `.src.tar.xz` einstellen.
Vor Übernahme Herkunft und Paketversion mit dem installierten Binärpaket
abgleichen. Die vier Felder für jedes Quellarchiv als Eintrag in einem
gemeinsamen JSON-Array speichern.

| Feld | Inhalt |
|---|---|
| `file` | Dateiname des Quellarchivs im Cache |
| `sha256` | SHA-256 des nach dem Herkunftsabgleich bereitgestellten Quellarchivs, 64 Kleinbuchstaben/Ziffern |
| `recipe` | GitHub-URL zum MSYS2-PKGBUILD mit vollständiger Commit-ID |
| `packages` | Objekt aus MSYS2-Binärpaketnamen und den exakten Versionsangaben aus dem Bundle, einschließlich Paket-Release und ggf. Epoch |

Ein MSYS2-Split-Paket kann mehrere Binärpakete im selben Eintrag abdecken.
Das Paketieren prüft je Architektur die vollständige Zuordnung. Der
Cache kann dieselbe Quellliste für beide Architekturen enthalten.
Vor dem Release-Tag die geprüfte gemeinsame Liste als
`windows/msys2-sources.json` einchecken. Der Appcast gleicht unabhängig vom
Quellarchiv Paketversionen, Rezepte und Prüfsummen mit dieser Liste ab.
Zusätzlich das originale `Microsoft.Web.WebView2`-NuGet-Paket angeben.
Der Paketbau gleicht daraus Version, Loader je Architektur und Lizenz
mit den verwendeten Dateien ab.
Falls der bisherige Runtime-Build eine GTK-DLL übernommen hat, die Runtime
vorher ohne `--reuse-gtk-dll` und `--skip-if-valid` neu bauen.

```powershell
.\windows\package.ps1 -WebView2Root inputs/webview2/runtimes `
    -WebView2License inputs/webview2/LICENSE.txt `
    -WebView2Package inputs/webview2.nupkg `
    -SourceCache windows/out/sources -MsysSourceLock windows/msys2-sources.json `
    -BaseUrl https://example.org/fastra/releases/1.244.8
```

Ein lokaler Paketbau ohne Quellarchiv ist weiterhin möglich.
