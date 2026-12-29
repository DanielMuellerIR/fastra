# Changelog

Alle nennenswerten Änderungen an Fastra werden hier dokumentiert.

Format orientiert sich an [Keep a Changelog](https://keepachangelog.com/de/1.1.0/).
Versionsschema: `v0.x` bis zum produktiven Funktionsumfang, `v1.0` beim Release.

---

## [v1.244.11] — 2026-12-29

### Behoben

- **Speichern unter macOS.** Fastra erhält die Dokument-ID beim Speichern bestehender Dateien. Der Tab zeigt den gesicherten Stand korrekt an. Beim Zurückwechseln entfällt die falsche Warnung vor einer externen Änderung.

## [v1.244.10] — 2026-12-29

### Behoben

- **Linux und Windows.** Dateien einer Auswahl öffnen sich in der gewählten Reihenfolge. Während der Entscheidung über das Beenden warten auch ausstehende Tabs und Fenster.
- **Windows.** Die Prüfung vor der Veröffentlichung gleicht Programme, Laufzeitbibliotheken und Quellen mit dem Release ab. Die Erneuerung der Deinstallationsskripte bleibt bei einer Übergabe an eine ältere Instanz aktiv.

## [v1.244.9] — 2026-12-28

### Behoben

- **Dateiübergaben beim Beenden unter Linux und Windows.** Ein fertiger Lesevorgang wartet auf die Schließentscheidung. Nach Abbrechen öffnet Fastra die bereits angenommenen Dateien in ihrer Reihenfolge. Nach erfolgreichem Beenden verwirft Fastra diese Aufträge.
- **Windows-Start.** Eine zweite Instanz kann Dateien unverzüglich an den geöffneten Editor übergeben. Bei laufender Installation verschiebt der Editor die Erneuerung älterer Deinstallationsskripte in den Hintergrund.
- **Windows-Paketprüfung.** Die Feed-Werkzeuge prüfen die benötigten Setup-Skripte, Paketnamen, Größen und Archivstruktur. Der Appcast-Abgleich erfasst die veröffentlichten Portable-ZIPs und prüft das Quellarchiv gegen die Runtime-Herkunftsdaten aus dem Setup.

## [v1.244.8] — 2026-12-27

### Behoben

- **Dateien öffnen unter Linux und Windows.** Fastra verarbeitet Dateiübergaben auch dann in der richtigen Reihenfolge, wenn ein älterer Lesevorgang nach einem abgebrochenen Beenden fertig wird. Eine beim Schließen des letzten Fensters angenommene Datei öffnet sich anschließend. Nach dem Start enthält eine gemeinsame Auswahl auch bereits geöffnete Dateien. Für reine Textdateien entfällt die Suche nach dem Importwerkzeug.
- **Windows-Updates.** Fastra vergleicht Version, Datum und Architektur des enthaltenen Programms mit dem signierten Update und erneuert die verwalteten Deinstallationsskripte nach Prüfung ihrer bisherigen Prüfsummen. Nach einem Update von 1.244.7 oder älter erneuert Fastra diese Skripte beim ersten Start. Bis dahin bleibt die alte Deinstallation bei laufendem Sitzungsbus anfällig.
- **Windows-Pakete.** Der Build prüft die Wiederholen-Funktion von GTK und die benötigten SDK-Dateien. Die mitgelieferten GtkSourceView-Schemadateien stammen aus demselben Build wie die Bibliothek.

## [v1.244.7] — 2026-12-26

### Behoben

- **Windows-Setup.** Installation und Deinstallation finden auch beim Aufruf aus PowerShell 7 die benötigten Module von Windows PowerShell. Nach erfolgreicher Deinstallation meldet `uninstall.cmd` keinen falschen Pfadfehler mehr.
- **Windows-Bedienungshilfen.** Der Update-Dialog übermittelt Änderungen der Statuszeile an Windows UI Automation.

## [v1.244.6] — 2026-12-26

### Behoben

- **Textdateien öffnen.** Fastra öffnet Dateien mit der Endung `.txt` und Dateien ohne Endung direkt, ohne auf das Importwerkzeug zu warten. Unter Windows und Linux zeigt das Startfenster bei einer einzelnen solchen Datei gleich das Dokument. Damit entfällt der Wechsel vom leeren Starttab, der unter Windows mit aktiven Bedienungshilfen zum Absturz führen konnte. Auch beim Direktstart von `fastra-app.exe` lädt Fastra die mitgelieferten GTK-Ressourcen wie beim Start über `Fastra.exe`.
- **Linux-Import.** Bei wiederholter Prüfung eines Importordners zählt Fastra alle Einträge erneut. So gilt die Obergrenze auch nach einem vorherigen Durchlauf.

## [v1.244.5] — 2026-12-26

### Behoben

- **Windows-Editor:** GTK und GtkSourceView prüfen native Einfügungen, Löschungen und Zeilenumbrüche vor der Textänderung. Die Pakete enthalten jetzt die dafür erforderlichen Anpassungen und den GLib-Helfer für den lokalen Sitzungsbus. Fastra verwendet die aktuelle GTK-Einstellung für das helle und dunkle Farbschema.

## [v1.244.4] — 2026-12-26

### Behoben

- **4D-Sprachserver unter Windows:** Fastra prüft vor der Profilabfrage, ob es mit erhöhten Rechten läuft, und bricht in diesem Fall ab. Es öffnet oder erstellt den Ordner `%APPDATA%\tool4d` nur auf einem lokalen NTFS-Festlaufwerk. Bei umgeleiteten Profilen entfällt die vorherige Suche nach dem Ordner auf einem Netzwerkserver.

## [v1.244.3] — 2026-12-26

### Behoben

- **4D-Sprachserver unter Windows:** Belegt ein anderes Programm die Window Station der Anmeldung, erstellt Fastra eine eigene Station für den isolierten Worker. Die vorhandene Station bleibt unverändert. Fehlt beim ersten Start der Profilordner `%APPDATA%\tool4d`, legt Fastra ihn mit normalen Benutzerrechten an. Damit können `tool4d.exe` 20.9 und 21.3 starten, ohne Schreibrechte auf das Benutzerprofil zu erhalten.

## [v1.244.2] — 2026-12-26

### Behoben

- **4D-Sprachserver unter Windows:** `tool4d.exe` 20.9 und 21.3 können ihre GUI-Bibliotheken jetzt im isolierten Prozess laden. Zuvor brach der Start mit `0xC0000142` ab. Fastra erstellt dafür einen zufällig benannten Desktop auf einer nicht interaktiven Window Station. Eine bestehende Station wird nur mit passendem Besitzer, passenden Zugriffsrechten und niedriger Integritätsstufe verwendet. Bei erhöhten Rechten bricht Fastra den Start des Sprachservers ab. Fastra prüft die niedrige Integritätsstufe und die eingeschränkten Berechtigungen von Worker und Sprachserver. Nur der temporäre Arbeitsordner erhält dafür eine vererbbare Freigabe für Schreibzugriffe mit niedriger Integritätsstufe.

## [v1.244.1] — 2026-12-26

### Behoben

- **Windows-Dateisicherheit & Export:** PDF-, Diff- und HTML-Exporte binden Elternverzeichnis sowie den ursprünglichen Zielzustand (frei vs. vorhanden) und überschreiben keine inzwischen angelegte Datei. Beim Ersetzen einer PDF-Datei gilt für beide Dateien eine Grenze von je 32 MiB; private Sitzungs- und Sperrdateien werden über denselben geprüften Handle gelöscht (`FileDispositionInfo`) statt mit Sharing-Violation abzubrechen.
- **Windows-Pfade, Suche, Vergleich & 4D:** Einheitliche lokale Pfadnormalisierung für Projektbaum, Git-Status, Hunk-Staging, Ordner-Workflows (inkl. Identitätsabgleich bei abweichender Groß-/Kleinschreibung), Ordnervergleich (inkl. Erhalt der rechten Schreibweise), Viewer, Hex-Editor, „Speichern unter“, Sitzungs-Startwiederherstellung und relative `..`-Bildpfade in Markdown. 4D-Laufzeit verwendet durchgängig 64-Bit-`FILE_ID_INFO` und kopiert für LSP-Abfragen selektiv die Diagnose-Eingabebasis ohne fremde Datendateien.
- **Windows-Dienste, Recovery & Vorlagen:** `fastra-control`- und `fastra-diff`-Named-Pipes bleiben nach frühen Client-Abbrüchen (`ERROR_NO_DATA`) aktiv; externe Diff-Validierung blockiert den Accept-Thread nicht mehr. Der Wiederherstellungsdialog unterstützt abgebrochene Einzeldokument-Bereinigungen (`finish_document_save`) ohne fehlende Originalkopie leer darzustellen. Die Suchvorlagenliste schützt ungesicherte Entwürfe vor Auswahlwechseln und zeigt Hinweise für geschützte oder erweiterte Vorlagen im rechten Bereich.
- **Windows-UI, Gebietsschema, Instanzen & Setup:** Titel-Großschreibung liest das Windows-Benutzergebietsschema (`GetUserDefaultLocaleName`) unabhängig von der Oberflächensprache; WebView2-Vorschau, visueller Markdown-Editor und Titelleiste synchronisieren den Dunkelmodus auch bei erzwungenem dunklem GTK-Theme; eine SID-/Sitzungs-gebundene Einzelinstanz-Pipe leitet Aufrufe und Dienst-Flags sauber an die laufende Fastra-Instanz weiter. Installation, Deinstallation und In-App-Updater prüfen Registry-Eigentum, halten `DisplayVersion` synchron, verhindern das Wiederherstellen halb gelöschter Versionen und unterstützen `windows/package.ps1 -OfflineTest`.
- **Ordneränderungen:** Übernehmen und Rückgängig prüfen offene Dateien fensterübergreifend und aktualisieren saubere Tabs am bisherigen Dateipfad.

## [v1.244.0] — 2026-12-26

### Hinzugefügt

- **Windows 11 (x64 & ARM64):** Vollständige native Portierung von Fastra für Windows 11 auf x64 und ARM64 mit portablen ZIP-Paketen (`Fastra-*-windows-{arm64,x64}-portable.zip`) sowie Per-User-Setup-Paketen (`*-setup.zip`, `install.cmd`/`uninstall.cmd`, HKCU `App Paths\Fastra.exe`, atomarer Versionswechsel über `current-version.txt`) ohne Entwickler-PATH.
- **Laufzeit & Barrierefreiheit (Windows):** Selbstgebaute `libgtk-4-1.dll` mit AccessKit (Windows UI Automation / Narrator), gepatchtes Pango 1.59 für den Soft-Wrap-Vertrag, gepinnte ICU 78.3, gebündelte Schriften (Geist, Geist Mono, Sora) und `Fastra.exe`-Launcher mit ausschließlichen Windows-Inbox-DLLs (`+crt-static`).
- **Dateizugriff & Transaktionen (Windows):** NTFS-Handle- und Identitätsbindung (`NtCreateFile`, `FileIdInfo`, `NtSetInformationFile(FileRenameInformationEx)`), Schutz vor Reparse-Points/Junctions/ADS/Gerätenamen, Sharing-Violation-Erkennung, atomare Journale, Undo und Crash-Recovery.
- **Markdown, WebView2 & Helfer (Windows):** Lokale Markdown-Vorschau, visueller ProseMirror-Editor und PDF-Druck über WebView2 mit strikter Netzwerksperre; Smart-Paste samt Undo über `md-clip.exe`; Dokumentimport über `poormans-text.exe` samt Rückweg „In Fastra öffnen“.
- **Steuerung, Git, 4D & Updates (Windows):** SID-gebundene Named Pipes für `fastra-control.exe` und `fastra-diff.exe`, Git-Workflows mit racy-git-sicherem Temp-Index, isolierte 4D-/tool4d-Worker (Restricted Token & AppContainer) sowie Ed25519-signierter Windows-Update-Kanal (`windows-feed.json`, `windows/sign-feed.py`) mit ausdrücklicher Nutzerfreigabe.
- **Doku & Tests (Windows):** Windows-Abschnitte in `README.md`, `README.de.md`, `docs/BUILD-AND-TEST.md`, `THIRD-PARTY-NOTICES.md`, Hilfe DE/EN sowie eigenständiges x64-Hardware-Abnahmeskript (`windows/test-hardware-x64.ps1`).

## [v1.243.89] — 2026-12-22

### Behoben

- VoiceOver erklärt bei schmalen Projektfenstern, dass die Seitenleiste mehr Platz braucht.

## [v1.243.88] — 2026-12-20

### Behoben

- Auf dem Mac bleibt der Quelltext in schmalen Projektfenstern sichtbar.
  Die Markdown-Vorschau und die Seitenleiste kehren bei genügend Platz zurück.
- „Alles committen“ behält die Nachricht bei laufenden Git-Vorgängen zur
  erneuten Bestätigung und erklärt den Abbruch bei einem Projektwechsel.
  Unter Linux respektiert der Commitdialog den gewählten Tastaturfokus.
- Unter Linux lässt sich das Dokumentfenster ohne Seitenleiste auf 380 Pixel
  verkleinern. Neue Sicherungen bleiben mit Version 1.243.86 lesbar.

## [v1.243.87] — 2026-12-19

### Behoben

- In schmalen Dokumentfenstern bleibt der linke Rand des Markdown-Editors
  sichtbar, auch bei eingeblendeten Tabellenwerkzeugen.

## [v1.243.86] — 2026-12-17

### Behoben

- **Git.** Fehlt die Commit-Nachricht, zeigt Fastra einen Hinweis. Auf dem Mac setzt die Seitenleiste den Cursor ins Eingabefeld. Unter Linux bleibt nach dem Leeren des Feldes sichtbar, weshalb die Vorschau gesperrt ist.

## [v1.243.85] — 2026-12-17

### Behoben

- **Visueller Markdown-Editor.** Beim Einfügen eines Listenausschnitts bleibt ein führender Zeilenumbruch im Zielabsatz. Beim Ziehen der Maus vor einer verschachtelten Liste prüft Fastra nur noch den nächstgelegenen Listenrand.
- **Hinweise und Tabellen.** Warnungen erscheinen in der Werkzeugleiste und lassen die erste Textzeile frei. Nach Bildaktionen sind die Tabellenbefehle ohne erneuten Zellwechsel verfügbar.
- **macOS.** Auch kopierte Diagnoseberichte zählen die gerade erschienene Speicherwarnung mit.
- **Linux.** Fastra erklärt erreichte Tabellengrenzen. Bei einer fehlgeschlagenen Bildwiederherstellung bleibt der Sperrgrund sichtbar.

## [v1.243.84] — 2026-12-17

### Behoben

- **Visueller Markdown-Editor (macOS und Linux).** Beim Kopieren eines Textausschnitts aus einem Listenpunkt bleibt die Hervorhebung erhalten, ohne beim Einfügen eine neue Liste zu erzeugen. Ganze Listenabsätze behalten ihre Aufzählung.
- **Tabellen und Hinweise.** Die zuschaltbaren Tabellenwerkzeuge und vorübergehende Hinweise verschieben den Text nicht mehr. Fastra merkt sich, ob die Werkzeuge in Tabellen erscheinen sollen.
- **WYSIWYG-Diagnose auf dem Mac.** Die Berichte zählen neue Speicherwarnungen seit dem Start nach Ursache. Das Protokoll im Warnhinweis hält den betroffenen Stand fest. Bei abweichenden Umbrüchen zeigt die Diagnose die erste betroffene Stelle.

## [v1.243.83] — 2026-12-17

### Behoben

- **Visueller Markdown-Editor (macOS und Linux).** Nachdem ProseMirror von Drag-and-drop zur Textauswahl gewechselt hat, setzt sich die Auswahl beim Ziehen über den Fensterrand fort. Tief eingerückte, teilweise sichtbare Listenzeilen werden am Fensterrand korrekt erfasst.

## [v1.243.82] — 2026-12-16

### Behoben

- **Visueller Markdown-Editor (macOS und Linux).** Markierter Text bleibt beim Ziehen für Drag-and-drop erhalten. Beim Ziehen außerhalb des Editors bestimmt ein direkter Zeilentreffer die Auswahlgrenze ohne Geometrieabfragen im ganzen Dokument.
- **Markdown-Dateilinks (Linux).** Relative Ziele mit einer Ziffer am Anfang und einem Doppelpunkt im Namen bleiben im visuellen Editor bearbeitbar.

## [v1.243.81] — 2026-12-15

### Behoben

- **Visueller Markdown-Editor (macOS und Linux).** Teilauswahlen per Maus auf der ersten und letzten Zeile eines Dokuments springen nicht mehr unerwartet an den Zeilenanfang oder das Zeilenende und lösen kein vorzeitiges Auto-Scrollen mehr aus. Beim Ziehen einer Textauswahl über beliebige Fenster- oder Inhaltsränder hinaus (links, rechts, oben, unten und diagonal) wird die Auswahl kontinuierlich in alle Richtungen erweitert, verkleinert und über den Anker hinweg umgekehrt; vertikales Auto-Scrollen greift gezielt außerhalb des sichtbaren Fensterbereichs. Bestehende Doppel-/Dreifachklick- und Shift-Anker sowie das Ziehen markierter Texte und Bilder per Drag-and-drop bleiben erhalten.

## [v1.243.80] — 2026-12-15

### Behoben

- **Visueller Markdown-Editor & Linkmenü (macOS und Linux).** Linux lehnt leere Ziele, führende Leerzeichen vor Schemata (`javascript:`, `file:`, `//`) sowie pfadlose `mailto:`-URIs bei Markdown-Zielprüfung und externen Links ab; das Link-Popover wird über `RichEditor` verwaltet und beim Ausblenden bzw. Abbauen zusammen mit offenen Portalanfragen aufgeräumt. macOS trimmt Link-Ziele beim Einfügen und im Linkmenü konsistent, verhindert den Rückfall von Schema-URIs in den lokalen `.md`-Dateizweig und prüft die aktuelle Coordinator-Instanz. Rechtsklicks auf verlinkte Bilder in opaken Blöcken öffnen das Linkmenü, und bei verlinkten Bildern im gesperrten Zustand wird das native WebKit-Menü unterdrückt.
- **Markdown speichern unter (macOS).** `MarkdownImageStore.StoredImage` führt den bereits berechneten relativen Bildpfad mit, den `MarkdownSaveAs` nach Zielordner-Prüfung direkt übernimmt.
- **4D-Makro-Dialog & -Laufzeit (Linux).** Einstellungs-Saves aktualisieren stets die aktuell offene Dialoginstanz, brechen nach erfolgreichem Speichern bei geschlossenem Dialog laufende Refreshes sauber ab und halten die „Vorschau vorbereiten“-Schaltfläche bei fehlendem Katalog inaktiv. Ein ungenutzter Parameter in `private_project::open_at` entfällt.

## [v1.243.79] — 2026-12-14

### Behoben

- **Visueller Markdown-Editor (macOS und Linux).** Tabellen beginnen am linken Textrand. Spaltenköpfe ohne eigene Ausrichtung stehen links. Breite Tabellen nutzen weiterhin den verfügbaren Platz und scrollen bei Bedarf horizontal.
- **Linkmenü im visuellen Editor.** Per Rechtsklick lassen sich Webadressen im Standardbrowser, E-Mail-Adressen im Mailprogramm und lokale Markdown-Dateien in einem eigenen Tab öffnen. „Link kopieren“ kopiert das Ziel. Der wirkungslose Download-Befehl entfällt.

## [v1.243.78] — 2026-12-14

### Behoben

- **Markdown speichern & einfügen (macOS).** `MarkdownSaveAs` löst Symlinks im Zielordner auf, damit Bildlinks bei symbolisch verknüpften Zielen zuverlässig umgeschrieben (oder bei Fehler zurückgerollt) werden statt verwaiste Bilddateien zu hinterlassen. Verschachtelte `<img src="…">`-Tags innerhalb von Markdown-Bildern erzeugen keine überlappenden Ersetzungsbereiche mehr. Textbausteine mit lokalen Bildverweisen werden in ungespeicherten visuellen Dokumenten ohne doppelten Renderdurchlauf sauber abgewiesen, und Zwischenablage-Pakete kodieren eingebettete Bilder ohne Slash-Escaping.
- **Git-Dateibaum (macOS).** `FileTreeGitIgnoreCache.prune` aktualisiert `@Published ignoredByDirectory` einmalig statt je entferntem Ordner.
- **4D-Makrolaufzeit & -Dialog (Linux).** Die private Projektkopie hält ihren 64-KiB-Puffer auf dem Heap (verhindert Stack-Overflows bei Verzeichnistiefe 30–32) und öffnet Unterverzeichnisse nur einmal. Der Worker leert `stdout` vor `exit()`, `Failure::Display` erhält den Kanalpräfix für `ProcessCapture`, und `Failure::ResultFileLimit` unterscheidet Status- und Ergebnisdatei typisiert. Einstellungs-Saves im Makro-Dialog sind von Cursor- und Vorschaugeneration entkoppelt, überleben das Schließen des Dialogs und halten die „Vorschau vorbereiten“-Schaltfläche samt `Strg+Enter` konsistent.

## [v1.243.77] — 2026-12-13

### Behoben

- **Markdown einfügen (macOS und Linux).** Ändert sich das Ziel während der Bildübernahme, bricht Fastra das Einfügen ab und räumt neu angelegte Dateien auf. Auf dem Mac prüfen beide Editoren eingebettete Bilder und die Gesamtgröße der Bilddaten. Fehlende Bilder werden nicht über Pfade aus der Zwischenablage nachgeladen. Die Prüfung der Bildverweise läuft im Hintergrund.
- **Visueller Editor (macOS und Linux).** Formatierungsbefehle lassen Text in Codeblöcken unverändert. Tastenkürzel beachten geschützte Tabellen und Zellgrenzen.
- **Git-Dateibaum (macOS).** Wenn Fastra Ordner nachlädt oder der Filter wechselt, entfernt es veraltete Git-Markierungen. Nach einem Git-Fehler wiederholt Fastra die Prüfung erst bei einer Aktualisierung oder geänderten Pfaden. Beim Schließen vieler Ordner bereinigt Fastra die Warteschlange in einem Durchgang.
- **Schriften (Linux).** Die Suchvorschau verwendet Geist, der Quelltextdruck standardmäßig Geist Mono. Bei einer fehlenden Leseschrift nennt Fastra die Ersatzschrift Geist und behält die gespeicherte Auswahl.
- **4D-Makros (Linux).** Fehler beim Speichern der Einstellungen und beim Makrolauf erscheinen in der gewählten Sprache. Bei vorzeitigem Ende der Sandbox bleiben Exitcode oder Signal und die Fehlerausgabe erhalten.

## [v1.243.76] — 2026-12-13

### Behoben

- **WYSIWYG-HTML-Tabellenimport und Editor-Robustheit (macOS und Linux):** Beim Einfügen verbundener, betitelter oder spaltengruppierter HTML-Tabellen (`<caption>`, `<colgroup>`, `<col>`) bleiben harmlose Inhalts-Tags (`<h1>`–`<h6>`, `<abbr>`, `<dfn>`, `<pre>`, `<blockquote>`, `<time>`, `<dl>`/`<dt>`/`<dd>`, `<figure>`/`<figcaption>`) erhalten und unbekannte Wrapper-Tags wie `<font>` werden entpackt statt samt Zelltext gelöscht. Physische Leerzeilen in opaken HTML-Tabellen werden CommonMark-konform verdichtet (Zeilenumbrüche in `<pre>` als `&#10;`), interne `data-md-*`-Attribute gelangen nicht mehr ins Markdown, und Data-URL-Bilder in opaken Tabellen werden unter Linux sauber abgewiesen.
- **WYSIWYG-Markdown-Roundtrip, Aufgabenlisten und Kürzel (macOS und Linux):** Enge Listen trennen Absätze nach Tabellen oder HTML-Blöcken jetzt zuverlässig mit Leerzeile. Aufgabenlisten setzen keine Geister-Checkboxen mehr auf Nicht-Absatz-Blöcken (inkl. `# `-/`> `-Eingaberegeln); harte Zeilenumbrüche (`⌥⌘↩` / Befehl `hardBreak`) achten geschützte HTML-Tabellen und Zellgrenzen; `⌘B`/`⌘I` und `link` in Codeblöcken werden sauber konsumiert bzw. ohne falsche Diagnoseanomalie abgelehnt; Drag-Auto-Scroll wertet `clientHeight` und realen Scroll-Fortschritt aus und behält beim schnellen Rand-Drag das Tastenbit.
- **Markdown-Einfügen mit lokalen Bildern und relativen Links (macOS und Linux):** Beim Einfügen von `application/x-fastra-markdown` in gespeicherte Markdown-Quelltext-Tabs werden lokale/eingebettete Bilddaten (auch nach Ausschneiden oder ordnerübergreifend) jetzt in den Zielordner übernommen und Pfade umgeschrieben; ungespeicherte Tabs lehnen lokale Bilder mit Hinweis ab statt defekte Links zu erzeugen. Unter Linux akzeptiert das Quelltext-Einfügen zudem relative Links ohne unnötige Vorab-Base64-Dekodierung, meldet Timeouts/Fehler sichtbar im Statusbalken, vermeidet Vollpuffer-Kopien bei leerer Zielprüfung und wertet die effektive Puffersprache aus.
- **Dateibaum-Git- und `.gitignore`-Abfragen (macOS und Linux):** Auf macOS räumt `FileTreeGitIgnoreCache` eingeklappte und gelöschte Ordner ab, begrenzt gleichzeitige `git check-ignore`-Aufrufe, bricht überholte Läufe aktiv ab und behält bei transienten Fehlern den letzten gültigen Stand. Auf Linux teilt `Repository::check_ignored` pfadbezogene Exit-128-Abbrüche (einschließlich abgebrochenem Stdin/`Error::Capture`) begrenzt binär, `read_tree_git` nutzt ein geteiltes Abbruchflag, überspringt leere Bäume, spart redundante `rev-parse`-Verifikationen und behält bei transienten Fehlern den letzten gültigen Git-Stand derselben Wurzel.

## [v1.243.75] — 2026-12-13

### Behoben

- macOS: Verbleibende englische Lokalisierungslücken geschlossen — `NSLocalNetworkUsageDescription` in `en.lproj/InfoPlist.strings`, Fehlermeldungen für JSON-/XML-Formatierung (`DocumentFormatterError`), `tool4d`-JSON-RPC-Framing (`FramingError`), Git-Fehlerdialog-Labels (`Branchname`, `Fetch-Ziel`, `Git-Identität`, `Git-Vorgang`, `Push-Ziel`), `rev-list`-/`ripgrep`-Diagnosen sowie neutralisierte englische Demo-Kontakte (`demo.contacts`).
- Linux: Verbleibende englische Fehlerdetails bei 4D-Makro-Vorschauen (Ergebnis-/Diff-Grenzen, Dateinamen-, Benutzer- und Caret-Fehler) auf Deutsch und Englisch lokalisiert.
- Dokumentation: Zweisprachige Nutzerdokumentation für `fastra-diff` (`docs/EXTERNAL-DIFF.de.md`), `fastra-control` (`docs/LOCAL-CONTROL.en.md`) und Linux-4D-Makros (`docs/FOUR-D-MACROS.en.md`, `docs/LINUX-4D-MACRO-RUNTIME.en.md`) ergänzt und in `README.md` bzw. `README.de.md` verlinkt.

## [v1.243.74] — 2026-12-12

### Geändert

- Linux: Oberfläche, Markdown-Vorschau, visueller Markdown-Editor und Quelltext-Editor verwenden jetzt gebündeltes Geist Sans und Geist Mono (Geist 1.10.0, SIL OFL 1.1; statische OTF-Schnitte für GTK/Pango und WOFF2 für WebKit) statt Inter Variable und DejaVu Sans Mono. Der Dateibaum der Seitenleiste nutzt unter Linux nun 12 px Schriftgröße für ruhigere Laufweite auf Standard- und HiDPI-Displays; Lizenz und Herkunftsnachweis liegen den Paketen bei.

## [v1.243.73] — 2026-12-11

### Geändert

- macOS und Linux: Im Dateibaum der Seitenleiste erscheinen unveränderte getrackte Dateien und Ordner jetzt in Primärtextfarbe, während von `.gitignore` erfasste Dateien und Ordner (einschließlich aufgeklappter Unterordner sowie `.git`) gedämpft grau dargestellt werden. Geänderte, unversionierte, hinzugefügte, gelöschte und im Konflikt stehende Einträge nutzen weiterhin Fastras Git-Farben; Ordner übernehmen die wichtigste Git-Farbe ihrer Untereinträge samt farbigem Punkt rechts, und auch komplett unversionierte Ordner samt ihren nicht ignorierten Inhalten werden zuverlässig als unversioniert markiert.

## [v1.243.72] — 2026-12-10

### Behoben

- Aus Fremdanwendungen (etwa Browsern oder Chat-Apps) in den visuellen Markdown-Editor eingefügte HTML-Tabellen werden automatisch als bearbeitbare GFM-Markdown-Tabellen inklusive Spaltenausrichtung übernommen; komplexe Tabellen mit verbundenen oder verschachtelten Zellen werden direkt als geschützter Block gekapselt. Damit stimmen Live-Ansicht und gespeichertes Markdown von Beginn an ohne Fehlwarnung überein.
- Beim Ziehen einer Mausauswahl über den oberen oder unteren Rand des visuellen Markdown-Editors bricht das Verlassen des Fensterbereichs bei gedrückter Maustaste die Auswahl nicht mehr ab; ein gleichmäßiges Auto-Scrollen führt die Auswahl ruckelfrei bis ganz an den Dokumentanfang oder das Dokumentende (ohne Hängenbleiben an Codeblöcken oder halb abgeschnittener erster Zeile).
- macOS und Linux: Inhalte, die aus Fastras visuellem Markdown-Editor kopiert wurden, bleiben beim Einfügen in einen leeren unbenannten Tab oder einen Markdown-Quelltext-Tab als echtes Markdown erhalten; ein leerer unbenannter Tab erkennt Markdown sofort und übernimmt den eingestellten Standardmodus (bei WYSIWYG-Vorgabe also direkt wieder WYSIWYG).

## [v1.243.71] — 2026-12-10

### Behoben

- Im visuellen Markdown-Editor werden Trennlinien innerhalb von Listenpunkten als `___` statt `---` serialisiert, damit CommonMark die Liste beim Speichern nicht mehr an der Trennlinie aufspaltet. Auch verschachtelte Mehrblock-Listen (Zitat gefolgt von Absatz, nummerierte Unterlisten mit Startnummer ungleich 1, Tabellen in Listenpunkten), Tabellen-Trennzeilen nach harten Umbrüchen und leere Codeblöcke werden ohne Abweichung zwischen Anzeige und gespeichertem Markdown ausgegeben.
- Aufgabenlisten im visuellen Markdown-Editor lassen sich wieder direkt per Mausklick auf das Kontrollkästchen abhaken.
- Im visuellen Markdown-Editor wandelt „Normaler Text“ (`⌥⌘0` / `Strg+Alt+0`) ohne Auswahl den Block um und beendet die aktive Tipp-Formatierung, ohne bestehende Formatierungen im Absatz zu löschen; bei einer Auswahl wird nur der markierte Bereich bereinigt.
- Ein Leerzeichen unmittelbar vor dem Aktivieren einer Inline-Formatierung (etwa Hervorhebung oder Inline-Code) wird beim Weitertippen nicht mehr in die Formatierung hineingezogen.
- Klicks auf bereits sichtbaren Text im visuellen Markdown-Editor lassen den Bildausschnitt nicht mehr unerwartet springen.
- macOS und Linux: Kursiv (`⌘I` / `Strg+I`) und harter Zeilenumbruch (`⌥⌘⏎` / `Strg+Alt+Eingabe`) funktionieren im visuellen Markdown-Editor wieder direkt per Tastatur; unter macOS sind reine Quelltext-Befehle im Menü „Text“ im WYSIWYG-Modus sichtbar deaktiviert.
- „Link einfügen“ (`⌘K` / `Strg+K`) ohne markierten Text fügt die eingegebene Adresse im visuellen Markdown-Editor direkt als sichtbaren Link ein.
- Auswahlen, die eine oder mehrere Tabellen vollständig einschließen, lassen sich im visuellen Markdown-Editor wieder mit Rücktaste oder Entfernen löschen; Teilauswahlen über Zellgrenzen bleiben geschützt.

## [v1.243.70] — 2026-12-09

### Behoben

- macOS: Der Seitenleisten-Schalter oben links und der Menüpunkt „Seitenleiste anzeigen“ gelten pro Fenster statt für alle offenen Fenster zugleich. Neue Fenster erben den Zustand des zuletzt benutzten Fensters, und die Sitzungswiederherstellung behält die Einstellung je Fenster bei.

## [v1.243.69] — 2026-12-08

### Behoben

- Markdown-Tabellen mit Code in den Zellen werden beim Einfügen erkannt. Unter Linux gilt die Erkennung auch für die Zwischenablage des Mittelklicks.
- Beim Speichern unter einem neuen Markdown-Namen bleibt unter Linux der Quelltexteditor aktiv. Unter macOS erscheint die erste Moduswahl auch beim Wechsel von automatisch erkanntem Markdown zu einem vorhandenen Markdown-Tab.

## [v1.243.68] — 2026-12-08

### Behoben

- Beim Einfügen in einen leeren unbenannten Tab erkennt Fastra eindeutige Markdown-Tabellen, behält den Quelltext bei und schlägt `.md` vor. Beim ersten Speichern als Markdown bleibt der Quelltexteditor auch dann aktiv, wenn Rich Markdown als Standard eingestellt ist.

## [v1.243.67] — 2026-12-08

### Behoben

- Linux: Eingebettete unversionierte Git-Repositories blockieren die Git-Ansicht und die Auswahl anderer Dateien nicht mehr. macOS zeigt Fehler von Git bei der Indexprüfung mit der ursprünglichen Diagnose.
- Linux: Nach einer zu großen Ersetzungsvorschau lassen sich Freigaben ändern. Fehlgeschlagene Startbedingungen werden direkt im Prüfdialog angezeigt. Gleiche Fassungen ohne Zeilenzuordnung bleiben ohne Diff-Markierung.
- macOS: Die Ersetzungsvorschau nennt bei offenen Dokumenten die erreichte Einzeldatei- oder Gesamtgrenze.
- Im visuellen Markdown-Editor behalten durch Linkdefinitionen getrennte Listen ihre Marker. Linux erhält auch eingerückte Listenmarker, geschützte Formeln im Listenabsatz und verschachtelte Mermaid-Blöcke mit Backticks in der Info-Zeile.

## [v1.243.66] — 2026-12-07

### Behoben

- macOS: Scheitert beim Abbruch einer Ersetzung zusätzlich das Schließen der Sicherungsablage, zeigt Fastra beide Ursachen. Die Zieldateien bleiben unverändert.

## [v1.243.65] — 2026-12-04

### Behoben

- Linux: Nach einem behebbaren Fehler lässt sich eine geprüfte Ersetzung erneut anwenden. Die Ursache bleibt im Freigabedialog sichtbar.

## [v1.243.64] — 2026-12-04

### Behoben

- Git-Vorschauen halten neue Objekte bis zur Freigabe privat. Linux behält die geprüfte Auswahl bei einer vorübergehenden Indexsperre.
- Im visuellen Markdown-Editor behalten nummerierte Listen ihren Trenner. Verschachtelte Diagramme behalten beim Bearbeiten des umgebenden Texts ihre Zeileneinrückung und bleiben renderbar.
- Linux zeigt Fehler beim Anwenden direkt im Freigabedialog. Die Trefferliste bleibt beim Auswählen mit geschlossenem Dialog bedienbar.
- Die Git-Historie öffnet auch neue Repositories ohne Commits. Such- und Vergleichsansichten nennen die jeweils erreichte Grenze.
- Die Linux-4D-Werkzeuge behandeln einen geleerten Runtimepfad als fehlende Auswahl und lösen geschlossene Ansichten von den übrigen Fenstern.

## [v1.243.63] — 2026-12-03

### Behoben

- macOS: Über symbolische Links geöffnete Projekte verwenden für Git und Dateiprüfungen den Zielordner.
- macOS: Der Markdown-HTML-Export erklärt fehlende, nicht lesbare oder zu große lokale Bilder.
- Linux: Die Commit-Review-Ansicht meldet zu große Git-Dateifassungen als Ladegrenze.
- Linux: Ein nicht geschlossener 4D-String hindert die nächste unabhängige Zeile nicht mehr am Einrücken.

## [v1.243.62] — 2026-12-03

### Geändert

- Linux: Große Ersetzungsvorschauen ohne Zeilenzuordnung wechseln schneller zwischen ähnlichen Dateien. Die vollständigen Textfassungen verwenden das vorhandene Layout weiter, wenn nur kleine Bereiche ausgetauscht werden müssen.

## [v1.243.61] — 2026-12-03

### Behoben

- macOS: Die Prüfung eines gespeicherten 4D-Projekts ordnet Dateien auch unter macOS-Pfadaliasen wie `/tmp` dem geöffneten Projekt korrekt zu.

## [v1.243.60] — 2026-12-03

### Behoben

- Visuelles Markdown: Beim Ausrücken des letzten einzeiligen Eintrags einer nummerierten Unterliste in eine Aufzählung bleiben die ursprünglichen Marker, Einrückungen und Leerzeilen der übrigen Einträge erhalten, wenn alle Zeilen eindeutig zugeordnet sind.

### Geändert

- Linux: Die vollständige Vorschau freigegebener Suchtreffer baut große Vergleichsseiten in weniger Main-Loop-Durchläufen auf.

## [v1.243.59] — 2026-12-03

### Geändert

- macOS: Bei der Rücknahme vieler Dateiersetzungen schreibt Fastra den vollständigen Journalstand nach bis zu 64 erfolgreich wiederhergestellten Dateien und bei einem Teilfehler. Bereits wiederhergestellte Originale werden nach einem Neustart erkannt.

## [v1.243.58] — 2026-12-03

### Geändert

- macOS: Dateiersetzungen schreiben dasselbe Wiederherstellungsjournal kompakter. Bei vielen kleinen Dateien sinkt die zwischen den Prüfpunkten geschriebene Datenmenge.

## [v1.243.57] — 2026-12-03

### Behoben

- Linux: Die gemeinsame Git-Freigabe erzeugt ihre Vorschau mit einem privaten Objektbestand. Fastra übernimmt die geprüften Blobs beim bestätigten Bereitstellen.

## [v1.243.56] — 2026-12-03

### Behoben

- macOS und Linux: Bei zu vielen logischen Zeilen benennt die gemeinsame Git-Freigabe die betroffene geprüfte, aktuelle oder vorgesehene Indexfassung und ihre Zeilenzahl.

## [v1.243.55] — 2026-12-03

### Behoben

- macOS und Linux: Beim Nummerieren eines einzelnen Eintrags in einer verschachtelten Markdown-Liste bleiben die Aufzählungszeichen der übrigen Einträge erhalten.

## [v1.243.54] — 2026-12-03

### Behoben

- macOS und Linux: Bei einer zu großen gemeinsamen Suchvorschau benennt Fastra das betroffene Vorschau-Budget. Unter Linux nennt die Meldung auch die Zahl der vorher vollständig geprüften Dateien.

## [v1.243.53] — 2026-12-03

### Behoben

- Linux: Wenn eine Ordner- oder Projektersetzung einen vorgeschlagenen Text über 8 MiB erzeugen würde, benennt Fastra die Datei und erklärt die Grenze. Der Vorgang schreibt keine der freigegebenen Änderungen.

## [v1.243.52] — 2026-12-03

### Behoben

- macOS und Linux: Bei der gemeinsamen Git-Freigabe benennt Fastra zu große geprüfte Fassungen und Indexfassungen mit Dateipfad, Größe und Grenze.

## [v1.243.51] — 2026-12-03

### Geändert

- Linux: Ordner- und Projektsuche unterstützen Dateien bis 8 MiB. Bei einer zu großen Datei nennt die Suche die Grenze und den betroffenen Pfad.

## [v1.243.50] — 2026-12-03

### Behoben

- Linux: Die 4D-Werkzeuge öffnen einen Ordnerdialog für das Projekt. Das geöffnete Dokument und der gewählte tool4d-Pfad bleiben für die folgende Abfrage verfügbar.

## [v1.243.49] — 2026-12-03

### Hinzugefügt

- macOS und Linux: Drei extern geprüfte Blöcke können aus drei getrennten Git-Dateien stammen. Eine Bestätigung setzt voraus, dass alle drei Index-Diffs geöffnet wurden.

## [v1.243.48] — 2026-12-03

### Hinzugefügt

- macOS und Linux: Drei extern geprüfte Git-Blöcke aus höchstens zwei Dateien lassen sich nach einer gemeinsamen Vorschau bereitstellen und gemeinsam zurücknehmen.

## [v1.243.47] — 2026-12-03

### Behoben

- macOS: Die Rücknahme vieler Dateiersetzungen prüft Datei-Aliasse nur, wenn offene Tabs einen Konflikt verursachen können. Das verkürzt die Rücknahme in Projekten ohne ungespeicherte oder ladende Tabs.

## [v1.243.46] — 2026-12-03

### Behoben

- macOS und Linux: Der Markdown-Schreibmodus erhält vorhandene Leerzeilen zwischen Blöcken, wenn sich die Formatierung eines Blocks ändert.

## [v1.243.45] — 2026-12-03

### Behoben

- Linux: Der historische Git-Dateivergleich erklärt, ob eine Dateifassung zu groß ist oder die Textdifferenz das Rechenbudget überschreitet.

## [v1.243.44] — 2026-12-03

### Behoben

- macOS und Linux: Git-Blöcke am Dateiende ohne abschließenden Zeilenumbruch werden nur übernommen, wenn die Zeilengrenzen eindeutig bleiben.
- macOS und Linux: Umfangreiche 4D-Projektprüfungen haben dieselben Transportgrenzen. Unter macOS wird die Befundgrenze verständlich gemeldet und der Prüfprozess beim Abbrechen aufgeräumt.
- Linux: Die Commit-Übersicht öffnet auch eine Datei ohne einzelnen Änderungsblock. Scheitert die Rücknahme einer Git-Freigabe, bleibt sie erneut aufrufbar.

## [v1.243.43] — 2026-12-03

### Behoben

- macOS und Linux: Der Markdown-Schreibmodus erhält beim Formatieren des letzten vorhandenen Blocks die ursprünglichen Zeilenenden am Dateischluss.

## [v1.243.42] — 2026-12-03

### Geändert

- macOS: Die Freigabevorschau für Ordner- und Projektsuchen unterstützt bis zu 1.000 Trefferdateien. Beim Überschreiten zeigt sie die Dateigrenze an.
- macOS: Große Dateiersetzungen und ihre Rücknahme geben temporären Arbeitsspeicher nach jedem Dateischritt frei.

## [v1.243.41] — 2026-12-03

### Hinzugefügt

- macOS und Linux: Je einen extern geprüften Block aus zwei Dateien zur gemeinsamen Git-Freigabe auswählen. Die Vorschau zeigt beide vollständigen Index-Diffs. Eine Freigabe und eine Rücknahme wirken jeweils auf beide Dateien.

## [v1.243.40] — 2026-12-03

### Hinzugefügt

- macOS und Linux: Vollständige Ordnersuchen lassen sich unabhängig vom Projekt als benannte Trefferdatei-Auswahl speichern. Beim Wiederöffnen zeigt Fastra die ursprüngliche Suche und die Dateien. Eine neue Suche prüft diese Dateiauswahl erneut.

## [v1.243.39] — 2026-12-03

### Geändert

- macOS und Linux: Die Textsuche im Git-Verlauf benennt ihre Treffer-, Ausgabe- und Zeitgrenzen. Zulässige Treffer verweisen auf vollständige Commit-IDs. Überschrittene Ausgabe- oder Zeitgrenzen sperren die unvollständige Trefferliste.

## [v1.243.38] — 2026-12-03

### Hinzugefügt

- macOS und Linux: Ordnerauswahlen als benannte Suchbereiche speichern und beim Neustart mit sichtbaren Mitgliedern wieder öffnen. Fehlende oder ausgetauschte Ordner sperren den gemeinsamen Suchauftrag.

## [v1.243.37] — 2026-12-03

### Hinzugefügt

- macOS und Linux: Zwei extern geprüfte Blöcke derselben Datei in einem vollständigen Index-Diff freigeben, gemeinsam bereitstellen und mit einer Aktion zurücknehmen.

## [v1.243.36] — 2026-12-02

### Geändert

- Linux: Ein großer Unterordner lässt sich direkt aus dem Dateibaum in der abschnittsweisen Ordneransicht öffnen. Die Projektauswahl bleibt beim Blättern und beim Wechsel zum übergeordneten Ordner erhalten.

## [v1.243.35] — 2026-12-02

### Geändert

- Linux: Große Projektwurzeln im Dateien-Tab abschnittsweise anzeigen. Der Dateifilter erfasst alle geprüften Einträge des gezeigten Ordners. Unterordner öffnen sich innerhalb desselben Projekts.

## [v1.243.34] — 2026-12-02

### Geändert

- Linux: In der Git-Verlaufssuche zwischen Blöcken zu 200 Treffern wechseln. Bis zu 2.000 Treffer bleiben an die Commit-IDs der abgeschlossenen Suche gebunden.

## [v1.243.33] — 2026-12-02

### Behoben

- macOS und Linux: Der Diff für externe Änderungen zeigt geänderte Zeilenenden und Unicode-Schreibweisen auch bei gleich aussehendem Text. Der Export enthält dieselben Blöcke. Reine Dateikodierungsänderungen werden als veränderte Dateibytes erklärt.

## [v1.243.32] — 2026-12-02

### Behoben

- Linux: Die Projektsuche läuft in der gewählten Projektwurzel auch dann weiter, wenn der Dateibaum seine Grenze erreicht. In größeren Projekten lädt der Baum Ordner bedarfsgerecht und zeigt seine Anzeigegrenze an.

## [v1.243.31] — 2026-12-02

### Hinzugefügt

- macOS und Linux: Einen ausgewählten Block aus externen Änderungen nach vollständiger Indexvorschau bereitstellen. Die Prüfung schützt bestehenden Index und Arbeitsdatei. Dieselbe Vorschau bietet eine gebundene Rücknahme an.

## [v1.243.30] — 2026-12-02

### Behoben

- macOS: In der flachen Git-Änderungsliste erscheint ein Pfad in beiden Abschnitten, wenn er bereits bereitgestellt wurde und danach erneut bearbeitet oder gelöscht wurde.

## [v1.243.29] — 2026-12-02

### Hinzugefügt

- macOS und Linux: Gespeicherte Commit-Reviews aus `fastra-control` oder dem Menü öffnen. Fastra bindet Befunde an den ausgewählten Parent, den Commit und die geprüften Git-Dateifassungen und zeigt sie im schreibgeschützten Diff.

## [v1.243.28] — 2026-12-02

### Geändert

- macOS und Linux: Die 4D-Formatierung prüft im Diff jetzt auch Abstände innerhalb einer Zeile, etwa bei Zuweisungen und Aufrufen. Tokens, Literal- und Kommentartext, SQL-Blöcke und Zeilenenden bleiben erhalten.

## [v1.243.27] — 2026-12-02

### Behoben

- Linux: Beim Einblenden unsichtbarer Dateien bleibt der Projektbaum auch dann benutzbar, wenn ein großer Ordner wie `.git` die Grenze des vollständigen Baums überschreitet. Fastra lädt weitere Ordner beim Öffnen.

## [v1.243.26] — 2026-12-02

### Hinzugefügt

- macOS und Linux: Der Markdown-Editor exportiert den aktuellen Stand als eigenständige HTML-Datei mit Tabellen, Verweisen und eingebetteten lokalen Rasterbildern.

## [v1.243.25] — 2026-12-02

### Hinzugefügt

- macOS und Linux: Gespeicherte Quellen eines 4D-Projekts mit lokalem tool4d prüfen. Die nach Datei gruppierten Befunde öffnen die geprüfte Quellstelle. Lokal im Projekt installierte Komponenten fließen in die Prüfung ein.

## [v1.243.24] — 2026-12-02

### Hinzugefügt

- macOS und Linux: Der Dateien-Tab hat direkt unter dem Filter einen Schalter für versteckte Dateien und Ordner. Der Filter folgt der Einstellung. Das Kürzel lautet ⇧⌘. auf dem Mac und Strg+H unter Linux.

## [v1.243.23] — 2026-12-02

### Hinzugefügt

- macOS und Linux: tool4d schlägt die Einrückung einer geöffneten 4D-Methode vor. Fastra zeigt einen vollständigen Diff mit den ursprünglichen Tokens und Zeilenenden. Übernehmen ändert den geprüften Puffer in einem Rücknahmeschritt.

## [v1.243.22] — 2026-12-02

### Hinzugefügt

- Ein ausgewählter Block im Diff für externe Änderungen öffnet seine geprüfte Quellzeile im Editor. Fastra verwirft den Sprung, wenn die Datei oder der Editorpuffer inzwischen abweicht.

## [v1.243.21] — 2026-12-02

### Hinzugefügt

- Ein Projekt kann den gespeicherten Stand ausgewählter Dateien erfassen und später genau die seitdem geänderten Dateien im schreibgeschützten Diff zeigen.

## [v1.243.20] — 2026-12-02

### Hinzugefügt

- Gespeicherte Code-Erklärungen, die über das Dateimenü eines Projekts geöffnet wurden, können die ausdrücklich gewählte aktuelle Projektdatei prüfen. Bei identischen Originalbytes springt Fastra zur erklärten Stelle. Bei abweichenden Bytes öffnet es einen Vergleich mit der gespeicherten Fassung.

## [v1.243.19] — 2026-12-02

### Geändert

- Linux: Die Ordner- und Projektsuche prüft bis zu 20.000 Dateien. Fastra hält für Dateien ohne Treffer Pfad, Identität, Metadaten und Inhaltshash fest und prüft sie vor der Übernahme erneut. Die Suchmaske zeigt die Zahl der geprüften Dateien.

## [v1.243.18] — 2026-12-02

### Hinzugefügt

- macOS und Linux: Die Dateien einer vollständigen Projektsuche lassen sich als Datei-Set speichern. Der Dialog zeigt die übernommenen Projektpfade vor dem Sichern.

## [v1.243.17] — 2026-12-02

### Hinzugefügt

- Linux: Die Git-Historie sucht ab HEAD nach Änderungen der Anzahl eines wörtlichen Textes je Datei. Treffer öffnen die vorhandene Ansicht für Commit, Elternstand und Dateidiff. Mehr als 200 Treffer werden sichtbar gemeldet.

## [v1.243.16] — 2026-12-02

### Behoben

- Linux: Der externe schreibgeschützte Vergleich nutzt die Größen-, Rechen- und Speichergrenzen des normalen Dateivergleichs. Die vollständige Differenzenliste kann exportiert werden. Schließen bricht auch einen noch laufenden Berichtsaufbau ab.

## [v1.243.15] — 2026-12-02

### Behoben

- Linux: Die Ordnersuche und Dateiübernahme halten keine Verzeichnisdeskriptoren je geprüfter Datei offen. Wird eine Suchgrenze erreicht, bleibt die Meldung sichtbar.

## [v1.243.14] — 2026-12-02

### Sicherheit

- Linux-Benutzerinstallationen prüfen einen eigenen signierten Updatekanal und binden den Download an die freigegebene Paketgröße und Prüfsumme.

## [v1.243.13] — 2026-12-02

### Behoben

- Linux: Nach dem Verschieben eines Tabs verwenden das erneute Öffnen, das Bearbeiten als Kopie, die Überwachung schreibgeschützter Dateien und die zuletzt benutzten Projekte das Zielfenster. Wiederholte Drag-Eintrittssignale beschleunigen das automatische Scrollen der Tab-Leiste nicht mehr.
- macOS: Markdown-Editoren nehmen gezogene Fastra-Tabs nicht als externe Dateien an. Die Tab-Leiste zeigt einen Fensterwechsel nur an, wenn weder Quell- noch Zielfenster ein modales Blatt geöffnet hat.

## [v1.243.12] — 2026-12-01

### Hinzugefügt

- Dokument-Tabs lassen sich per Ziehen in die Tab-Leiste eines anderen Fastra-Fensters verschieben. Ungespeicherte Inhalte ziehen mit. Ist dieselbe Datei im Zielfenster bereits offen, bleiben beide Tabs erhalten.

## [v1.243.11] — 2026-12-01

### Hinzugefügt

- Dateitabs lassen sich unter macOS und Linux innerhalb ihres Fensters umsortieren. Eine Einfügemarke zeigt die Zielposition an. Die geöffnete Datei und ihre ungespeicherten Änderungen bleiben im selben Tab.

## [v1.243.10] — 2026-12-01

### Behoben

- Beim Wiederherstellen von Markdown-Bildern aktualisiert auch der Ausweichpfad nur die beteiligten Bilder. Reine Vorschau-Aktualisierungen unterbrechen die Speicherprüfung nicht.

## [v1.243.9] — 2026-12-01

### Behoben

- Der macOS-Editor korrigiert negative Rundungsreste in den Zeilenhöhen, die nach dem Einklappen eines Codeblocks zur falschen sichtbaren Zeile führen konnten.
- Im visuellen Markdown-Editor verhindern interne Bild-Token-Aktualisierungen nach Bild-Undo oder dem ersten Speichern keinen stillen Abbruch beim Speichern oder Schließen mehr.
- Der visuelle Markdown-Editor und die macOS-Vorschau behandeln IPv6-Linkziele samt optionaler RFC-6874-Zone-IDs, mehrfachem `@` in der Userinfo, ungültigen Klammer-Hosts und Schrägstrichen in Linktiteln einheitlich.
- Nach dem Ausrücken eines Listenpunkts mit Umschalt-Tab bleibt direktes Weitertippen in einem unberührten Listenpunkt eine eigene Rückgängig-Gruppe.
- Die Linux-Paketversion in `crates/fastra-linux/Cargo.toml` und `Cargo.lock` ist wieder synchron zur App-Version.

## [v1.243.8] — 2026-11-30

### Hinzugefügt

- Im macOS-Tab „Änderungen“ ergänzt das Kontextmenü einer unversionierten Datei deren Pfad in der `.gitignore`.

## [v1.243.7] — 2026-11-30

### Behoben

- Im macOS-Editor bleiben Text und Zeilennummern sichtbar, wenn nach Ausschneiden und Einfügen mehrere Leerzeilen am Dokumentanfang gelöscht werden.

## [v1.243.6] — 2026-11-30

### Behoben

- Nach „Trotzdem speichern“ fragt macOS beim Schließen erneut nach, wenn sich die visuelle Formatierung seit der Bestätigung geändert hat.
- Der Markdown-Editor und die macOS-Vorschau erhalten gültige IPv6-Linkziele.
- Beim Ausrücken von Listenpunkten bleiben ausgewählte Inline-Bilder ausgewählt. Das Ausrücken lässt sich unabhängig von vorherigen Eingaben in anderen Listenpunkten rückgängig machen.

## [v1.243.5] — 2026-11-28

### Behoben

- Der Markdown-Editor erhält Links und Textformatierungen beim Ausschalten mehrerer Aufgabenlisten. Beim Ausrücken mit Umschalt-Tab behalten nachfolgende Listenpunkte ihre Nummern.
- Eingefügte FTP- und Webadressen bleiben Klartext. Die Speicherprüfung erkennt auch Linkziele mit eckigen Klammern oder geschweiften Klammern in ihrer kodierten Form.
- macOS schließt einen unveränderten Tab nach „Trotzdem speichern“ ohne erneute Rückfrage. Relative Bildpfade aus dem ersten Speichern bleiben auf das jeweilige Dokument beschränkt.

## [v1.243.4] — 2026-11-27

### Behoben

- WYSIWYG erhält benannte und numerische HTML-Entitäten in Link- und Bildzielen sowie Titeln. Die Speicherprüfung akzeptiert UTF-8-kodierte Darstellungen desselben Ziels und automatisch erkannte Mailadressen.

## [v1.243.3] — 2026-11-27

### Behoben

- WYSIWYG speichert eingefügte HTTP-Adressen als Text mit unveränderten Zeichen und vergleicht formatierte Links anhand ihres Ziels und Textbereichs.
- macOS bietet bei einer WYSIWYG-Speicherwarnung „Trotzdem speichern“ für den geprüften Markdown-Stand an. Die Schaltflächen im Diagnoseprotokoll sind vollständig lesbar.
- Beim Umwandeln und Ausrücken bleiben Listenpunkte, Startnummern und Inline-Formatierungen erhalten. Das erneute Umschalten eines Zitats stellt eine enthaltene Liste wieder her.
- Shift+Return vor einem Umbruch setzt die Einfügemarke auf die neue Zeile. Mehrzeiliger Klartext behält geschützte Leerzeichen und die Formatierung an der Einfügestelle.
- macOS löst relative Bilder aus dem Undo-Verlauf nach dem ersten Speichern am neuen Dokumentpfad auf.

## [v1.243.2] — 2026-11-27

### Behoben

- WYSIWYG: Leere und nur aus Leerzeichen bestehende Absätze in mehrblockigen Dokumenten sowie beim Enter am Absatzanfang, per `Shift+Return` vor Umbrüchen, beim Klartext-Einfügen und innerhalb von Zitaten oder Listeneinträgen bleiben nun als sichtbare Leerzeilen erhalten und werden beim ersten Speichern und erneuten Öffnen nicht mehr still entfernt; die Speicherprüfung erkennt zudem fehlende leere Absätze, abweichende Links, Checkbox-Zustände und Startnummern geordneter Listen.
- macOS: Das kurzzeitige Aufblitzen des Speicherwarnbanners während schnellen Tippens ist behoben — `inspectAppearance` prüft nun nicht mehr gegen veraltete DOM-/Debounce-Stände zwischen zwei Revisionen.
- macOS: Beim ersten Speichern einer neuen unbenannten Markdown-Datei ohne lokale Bilder übernimmt der Editor die Ziel-URL direkt in die laufende Sitzung, sodass der bisherige Undo-/Redo-Verlauf erhalten bleibt.
- WYSIWYG (Brücke & Befehle): Auswahl-Synchronisation am Blockende vor `<br>`/`<img>`/Atomen, gemischte Liste+Absatz-Umwandlung und Mehrfachauswahl-Lift in Listen, Zitat-Umwandlung ganzer Listen, geschützte Inline-Code-Spans um Atome, Blockanfangs- und Link-Entity-Escaping, stabile Referenzdefinitionsreihenfolge, Viewport-Wiederherstellung nach initialem Fokus, Codeblock-Einfügen ohne Bilder, Cut-vor-Save-Synchronisation sowie Speicherprüfungen für Hintergrundtabs stabilisiert; Langzeit- und WebKit-Sitzungstests ergänzt.

## [v1.243.1] — 2026-11-27

### Behoben

- WYSIWYG bleibt nach einer fehlgeschlagenen Startprüfung schreibgeschützt. Speicherdiagnosen sind an das betroffene Dokument gebunden, auch beim Sichern eines Hintergrundtabs.
- Neue Markdown-Tabellen beginnen mit leeren Zellen und dem Cursor in der ersten Zelle. Das Einfügen lokaler Bilder und geschützter Inhalte erhält ihre Metadaten. Klartext und TSV werden passend zur Zellauswahl eingefügt.
- Bildänderungen und ihre Rücknahme bleiben bei abgelehnter Synchronisierung mit dem Dokumentverlauf konsistent. Linux stellt beim Kopieren eines einzelnen lokalen Bildes zusätzlich das Bildformat bereit.
- Bearbeitetes Markdown erhält führende Referenzdefinitionen, Blockgrenzen, Listen ab null, Aufgabenstatus, Inline-Attribute und wörtliche Markdown-Zeichen. Geschützte Blockformeln und Diagramme lösen beim Speichern keine falsche Textverlustwarnung aus.
- Einfügen in Codeblöcke erhält die Textzeilen. Die unter Linux aus der Quelle übernommene Rich-Ansicht rendert Mermaid-Diagramme.

## [v1.243.0] — 2026-11-26

### Geändert

- WYSIWYG (macOS & Linux): Visueller Markdown-Editor von freiem `contenteditable`/Turndown auf lokal gebündeltes, schema- und transaktionsbasiertes ProseMirror umgestellt; geschützte Atome, GFM-Tabellen, Capture-/Originalschutz, Bild-Undo und Linux-`replaceSource` laufen nun über deterministische ProseMirror-Dokumentmodelle und -Schritte.

### Behoben

- WYSIWYG: Sichtbare `  `-Leerzeilen in ungesicherten Dokumenten und im Split-Modus lassen sich per Auswahl oder Kürzel (H1–H6, Listen, Zitat) direkt formatieren, ohne beim erneuten Speichern zusätzliche Leerzeilen zu erzeugen.
- WYSIWYG: Lockere und verschachtelte Aufgaben-/Listenpunkte, Tabellenzellen mit Rand- oder Mehrfachleerzeichen sowie vollständige Löschvorgänge nach Reload bleiben beim Speichern und Rückgängigmachen konsistent.
- macOS & Linux: Live- und Speicherdiagnose erkennen jetzt auch Blocktyp-Abweichungen (Überschriften, Listen, Zitate) und wirkungslose Befehle; Diagnoseberichte und Speicherprüfungen sind strikt tab- und generationsgebunden und schwärzen Dokumentinhalte in anonymisierten Berichten vollständig.

## [v1.242.90] — 2026-11-26

### Behoben

- macOS: Ordner-Undo liefert bei einem Konflikt während der Vorprüfung keine unpersistierte Teilsitzung mehr zurück und prüft Tempdateinamen sowie Eltern-Symlinks bei Wiederherstellung und Altersbereinigung strenger.
- macOS: Der Markdown-Import setzt den Zustandsindikator vor der Zielordnerwahl zurück, sodass ein anderes Fenster keinen früheren Abschluss anzeigt.
- Linux: `Ctrl+Alt+Shift+D` zum Dateivergleich bleibt während jeder aktiven Schließrückfrage über alle Fenster gesperrt.

## [v1.242.89] — 2026-11-25

### Behoben

- WYSIWYG: Zeilenumbrüche auf genau zwei konsistente Arten vereinheitlicht (`Return` für Absätze bzw. sichtbare `  `-Leerzeilen, `Shift+Return` / `Alt+Return` / `Alt+Shift+Return` sowie Menü „Harter Zeilenumbruch“ für einfache harte Umbrüche mit zwei Leerzeichen). Wiederholte harte Umbrüche im Fließtext erzeugen im Markdown nun ebenfalls saubere `  `-Leerzeilen statt `<br><br>`-HTML (`<br>` bleibt auf Überschriften, Tabellenzellen und Listenpunkte beschränkt).

## [v1.242.88] — 2026-11-25

### Hinzugefügt

- macOS: Der WYSIWYG-Modus protokolliert Bearbeitungsschritte lokal im Arbeitsspeicher und prüft 1 Sekunde nach der letzten Eingabe automatisch ohne Eingabesperre, ob die Darstellung beim Speichern erhalten bleibt. Ein Werkzeugleisten-Button, ein Menüpunkt und ein nicht-modales Warnbanner erlauben jederzeit den Export eines anonymisierten oder vollständigen Diagnoseprotokolls.

### Behoben

- WYSIWYG: Überschriften- und Listenbefehle teilen mehrzeilige Absätze an harten Umbrüchen (`Shift+Return`) sauber auf, statt Block-Elemente illegal zu verschachteln; damit gehen bei nachfolgenden Formatierungen (`⌘B`) und beim Rückgängigmachen (`⌘Z`) keine Zeilen mehr verloren.
- WYSIWYG: Geschützte Edit-Grenzen ziehen keine sichtbaren Inhalte mehr ein und werden vor jedem Serialisieren auf unerwarteten Inhalt geprüft; leere Hüllen und WebKit-Inline-Stil-Spans werden konsistent normalisiert.
- macOS: Verständlichere deutsche und englische Meldungen im WYSIWYG-Speicherwarndialog mit direkter Möglichkeit, das Diagnoseprotokoll zu sichern oder zu kopieren.

## [v1.242.87] — 2026-11-24

### Behoben

- WYSIWYG erhält angrenzende oder überlappende Inline-Auszeichnungen, harte Umbrüche am Absatzende und führende Leerzeilen beim Speichern und Wiederöffnen.
- macOS: Vor dem Speichern aus WYSIWYG prüft Fastra den erzeugten Markdown-Text. Bei sichtbaren Abweichungen bleiben die Eingaben im Editor und eine Diagnose ohne Dokumentinhalt lässt sich kopieren.

## [v1.242.86] — 2026-11-24

### Behoben

- macOS: Beim Umwandeln von Dokumenten aus einem nicht beschreibbaren Ordner, etwa Anhängen aus Apple Mail, lässt sich ein Zielordner für Markdown und Bilder wählen.

## [v1.242.85] — 2026-11-23

### Behoben

- macOS: Ordner-Rückgängig prüft ungesicherte Änderungen in offenen Editoren und lässt die Oberfläche während der Dateiprüfung bedienbar. Betroffene Tabs bleiben bis zum geprüften Neuladen geschützt.
- macOS: Die Dateiwiederherstellung berücksichtigt unterbrochene Ersetzungen in Einzeldatei-Sets und lädt offene Tabs auch bei gleichwertigen Pfadformen neu. Die Altersbereinigung lässt ungewöhnliche oder beschädigte Manifeste liegen.
- macOS: Ein wiederholtes Einfügen hebt die vorgemerkte Bildlöschung auf. Bei großen Ordnerersetzungen zählt die Bestätigung nur freigegebene Dateien.
- Linux: Eine offene Schließrückfrage sperrt bereits sichtbare Werkzeugfenster. Startanfragen für dieselbe noch ladende Datei teilen sich den Ladeauftrag.
- Linux: Die Bildrücknahme bewahrt bei abgebrochenen Aktionen den bisherigen Zustand und entfernt überholte Berechtigungswarnungen. C- und POSIX-Locale zeigen die englische Oberfläche.

## [v1.242.84] — 2026-11-23

### Behoben

- Linux: Rückgängig und Wiederholen funktionieren nach dem Einfügen eines WYSIWYG-Bildes nacheinander per Tastatur. Wiederhergestellte Bilder sind sofort wieder sichtbar und kopierbar.
- Linux: Ein beim Start ausdrücklich geöffneter Dateipfad verwendet den bereits wiederhergestellten Tab und erzeugt dafür kein zweites Fenster.

## [v1.242.83] — 2026-11-23

### Behoben

- macOS: In einer leeren Textbausteinsammlung öffnet „Importieren…“ direkt die Dateiauswahl, solange die Startvorlage unverändert ist. Bearbeitete Entwürfe lösen weiterhin eine Rückfrage aus.

## [v1.242.82] — 2026-11-23

### Behoben

- Linux: Eine leere `LANGUAGE`-Variable lässt die Sprache der Desktop-Sitzung gelten. Das Hauptfenster und seine Dialoge verwenden dieselbe Sprachauswahl.
- Linux: Die Fenstersteuerung sitzt am rechten Rand der Titelleiste. Das Fastra-Menü ist direkt daneben durch Symbol und Beschriftung erkennbar. „Baustein einfügen“ bleibt auch deaktiviert lesbar.

## [v1.242.81] — 2026-11-21

### Behoben

- macOS: Return und Escape im Kodierungsdialog erhalten ungesicherte Änderungen. „Neu laden“ bleibt eine ausdrückliche Wahl.
- macOS: Eine Dateiersetzung stoppt vor dem ersten Tausch, wenn ein beteiligter Datenträger den sicheren atomaren Austausch nicht unterstützt. Fastra nennt die betroffene Datei.
- Linux: Quellfenster öffnen und schließen auch auf neueren GTK-Versionen ohne Hänger. Geöffnete 4D-Vorschläge werden beim Schließen sauber entfernt.
- Linux: Beim appweiten Beenden bleibt die Rückfrage im betroffenen Fenster. Abbrechen über Bedienungshilfen erhält beide Entwürfe auch bei einer sofortigen Folgeabfrage.

## [v1.242.80] — 2026-11-20

### Hinzugefügt

- Linux: Der Projektfilter zeigt unter dem Eingabefeld, wie viele Dateien von der erfassten Gesamtzahl zum Filter passen.

## [v1.242.79] — 2026-11-20

### Behoben

- Linux: Das Git-Fenster erklärt nach der Statusprüfung eines Ordners ohne Git-Repository, warum Verlauf und beide Diffs deaktiviert sind. Nach dem Ordnerwechsel sind die Befehle wieder verfügbar.

## [v1.242.78] — 2026-11-20

### Behoben

- Linux: Beim Einfügen lokaler Bilder im visuellen Markdown-Editor behalten neue Absatzumbrüche das Zeilenformat des Dokuments.

## [v1.242.77] — 2026-11-20

### Hinzugefügt

- Linux: Die Editoroptionen markieren Leerzeichen, Tabulatoren und Zeilenenden einzeln. Die Anzeige gilt für beide Quellansichten des aktiven Tabs.

## [v1.242.76] — 2026-11-20

### Behoben

- Linux: Nach dem Austausch eines Projektordners erklärt die leere Trefferliste, wie das Projekt erneut ausgewählt wird.

## [v1.242.75] — 2026-11-20

### Behoben

- Linux: Bei einem ausgetauschten Projektordner erklärt Fastra, wie du das Projekt erneut auswählst und eine neue Vorschau erstellst.

## [v1.242.74] — 2026-11-20

### Behoben

- Linux: Sobald eine Vorschau ungültig wird, verschwinden die alten Trefferzeilen und Freigabehaken.

## [v1.242.73] — 2026-11-20

### Behoben

- Linux: Die Felder „Suchen“ und „Ersetzen“ haben in allen Suchbereichen einen lokalisierten Namen für Bildschirmleser.

## [v1.242.72] — 2026-11-20

### Behoben

- macOS: Das Git-Menü erklärt, wann Verlauf und Diff verfügbar sind. Die Befehle sind erst aktiv, wenn das aktuelle Fenster ein Git-Repository zeigt.

## [v1.242.71] — 2026-11-19

### Behoben

- Linux: Beim Speichern aus einer schreibgeschützten Ansicht meldet Fastra den tatsächlichen Zustand. Das gilt auch für PDF-, Bild- und SVG-Vorschauen.

## [v1.242.70] — 2026-11-19

### Behoben

- macOS: Auch bei verzögerter Zustellung des Duplizieren-Befehls aus dem Kontextmenü bleibt ein später gewählter Tab aktiv.

## [v1.242.69] — 2026-11-19

### Behoben

- macOS: Beim Duplizieren im Projektbaum wird die Kopie im ursprünglichen Ordner fertiggestellt. Nach einem Tab- oder Projektwechsel bleibt die zuletzt gewählte Ansicht aktiv.

## [v1.242.68] — 2026-11-19

### Behoben

- macOS: Nach einem Tabwechsel zeigt das ursprüngliche Fenster, welche Formatierung oder Minifizierung abgebrochen wurde. Der aktive Tab behält seinen Text und Fokus.

## [v1.242.67] — 2026-11-19

### Behoben

- Linux: Nach erfolgreicher Bildrücknahme warnt Fastra bei geprüfter Referenzliste nur für Bilder, die der aktuelle Rich-Text noch verwendet.

## [v1.242.66] — 2026-11-19

### Behoben

- Linux: Wenn Schreibrechte die Bildrücknahme verhindern, zeigt der Rich-Editor den Grund. Unter Rücknahmedaten kannst du die betroffenen Pfade prüfen und die Rücknahme nach Freigabe erneut versuchen.

## [v1.242.65] — 2026-11-19

### Behoben

- macOS: Bricht Wiederholen einer Markdown-Bildaktion ab, bleiben bereits vorhandene Bilder erhalten. Eine fehlende Bilddatei wird mit ihrem Pfad gemeldet. Wurde das Bild am selben Pfad korrigiert, zeigt der visuelle Editor die aktualisierte Datei.

## [v1.242.64] — 2026-11-19

### Neu

- macOS: In der Ordner- und Projektsuche lässt sich eine frühere Apply-Sitzung nach einem Neustart auswählen und prüfen. Die Dateiwiederherstellung zeigt betroffene Pfade, Änderungen und Aufräumreste. Erst die eigene Bestätigung startet die Rücknahme.

## [v1.242.63] — 2026-11-19

### Behoben

- macOS: Die Ordner- und Projektfreigabe prüft vor dem ersten Schreiben auch passende Textdateien ohne Treffer. Ändert sich die Suchbasis oder kommt eine passende Textdatei hinzu, verlangt Fastra eine neue Suche und Freigabe.

## [v1.242.62] — 2026-11-19

### Behoben

- macOS: Ordner-Apply und Textabläufe prüfen ihre ursprünglichen Sicherungsordner bis zum Abschluss. Wird die Ablage ausgetauscht, bleiben fremde Dateien erhalten. Fastra zeigt bestätigte Änderungen sowie erreichbare Sicherungen und bietet Rückgängig oder Aufräumen nur bei bestätigter Wiederherstellungsbasis an.

## [v1.242.61] — 2026-11-19

### Behoben

- Linux: Nach einem Größenfehler beim Anwenden musst du neu suchen und die Änderungen erneut freigeben. Wenn Fastra einen teilweise ausgeführten Auftrag wiederherstellen muss, bleibt der Sicherungspfad sichtbar.

## [v1.242.60] — 2026-11-19

### Behoben

- macOS: Beim Umbenennen einer Markdown-Datei in der Seitenleiste wartet Fastra auf laufende Bildaktionen im visuellen Editor. Bei gleicher Dateiendung bleibt der Verlauf für Rückgängig und Wiederholen erhalten.

## [v1.242.59] — 2026-11-19

### Behoben

- macOS: Hat sich die gespeicherte oder bereits geprüfte Dateifassung während einer Fremdprüfung geändert, prüft Fastra erneut. Ein eigener Speichervorgang löst keine Rückfrage aus einer alten Prüfung mehr aus.

## [v1.242.58] — 2026-11-19

### Behoben

- macOS: Die automatische Rückfrage bei Fremdänderungen bleibt bei „Behalten“ und „Neu laden“ an die geprüfte Datei gebunden. Neuere ungesicherte Entwürfe bleiben erhalten.

## [v1.242.57] — 2026-11-19

### Behoben

- macOS: „Von Festplatte neu laden“ bindet die Rückfrage an den bestätigten Tab und dessen Entwurf. Ein verschobener Nachbartab und neuere Änderungen bleiben erhalten.

## [v1.242.56] — 2026-11-19

### Behoben

- macOS: Wird ein Projektfenster vor der Rückfrage zum automatischen Git-Abruf geschlossen, bleibt die Rückfrage für andere Fenster verfügbar. Beim Schließen vor der Rückfrage beginnt keine Wartezeit.

## [v1.242.55] — 2026-11-19

### Behoben

- macOS: Rückgängig nennt bei einer beschädigten Originalsicherung die betroffene Datei und den vollständigen Sicherungspfad.

## [v1.242.54] — 2026-11-19

### Behoben

- Der visuelle Markdown-Editor nimmt erst Eingaben an, wenn er den Quelltext vollständig übernommen hat.

## [v1.242.53] — 2026-11-19

### Behoben

- Linux: Bei unvollständiger Ordner- und Projektsuche stehen die blockierenden Dateien oben in der Liste übersprungener Eingaben.

## [v1.242.52] — 2026-11-19

### Behoben

- macOS: Die Rückfrage beim Neuöffnen mit anderer Kodierung bleibt an das bestätigte Dokument gebunden, auch wenn währenddessen ein anderer Tab verschwindet.

## [v1.242.51] — 2026-11-19

### Behoben

- Linux: Ordner- und Projektsuchen mit unvollständiger Textgrundlage lassen Treffer anzeigen und sperren ihre Freigabe. Bei vollständiger Suche prüft Anwenden auch die gelesenen Binärdateien erneut.

## [v1.242.50] — 2026-11-19

### Behoben

- macOS: Nach einer veralteten Vorschau zur Markdown-Bildbereinigung erklärt Fastra die Änderung und fordert zum erneuten Öffnen der Vorschau auf.

## [v1.242.49] — 2026-11-19

### Behoben

- Linux: Die Suchmaske erklärt unter dem Ersetzen-Feld, wann überzählige Ersetzungssterne leer bleiben.

## [v1.242.48] — 2026-11-19

### Behoben

- macOS und Linux: Überzählige Sternläufe in Platzhalter-Ersetzungen bleiben auch ab der zehnten Position leer. Literale Ziffern neben gültigen Gruppenverweisen bleiben erhalten.

## [v1.242.47] — 2026-11-19

### Behoben

- Linux: Fehlermeldungen, Hinweise zu Suchgrenzen und Meldungen beim Sprung zum Treffer verwenden die lesbare Textfarbe der Suchmaske.

## [v1.242.46] — 2026-11-19

### Behoben

- macOS: Suchhinweise und Fehlermeldungen sind in der hellen Suchmaske leichter zu lesen. Farbige Symbole und Flächen kennzeichnen die Hinweise weiterhin.

## [v1.242.45] — 2026-11-19

### Behoben

- macOS: Der Treffertext im Suchdetail ist im dunklen Erscheinungsbild lesbar. Die farbigen Capture-Markierungen bleiben sichtbar.

## [v1.242.44] — 2026-11-19

### Behoben

- Linux: Bei einem Speicherkonflikt beschreibt die Meldung den geänderten Dateistand. Das gilt auch nach dem Speichern in einem zweiten Fastra-Fenster.

## [v1.242.43] — 2026-11-19

### Behoben

- Linux: Wenn sich Dateien nach der Wiederherstellungsvorschau ändern, leert Fastra die veraltete Ansicht und sperrt die Freigabe bis zur erneuten Prüfung. Die Sicherung bleibt erhalten.

## [v1.242.42] — 2026-11-18

### Behoben

- macOS: Nach „Im Speicher anwenden“ in einem gespeicherten Textablauf erhält der Editor die Tastatur zurück, sobald das Blatt geschlossen ist. ⌘Z funktioniert dann ohne zusätzlichen Klick in den Editor.

## [v1.242.41] — 2026-11-18

### Behoben

- Linux: Kann der visuelle Markdown-Editor eine Bildeinfügung nach einem Schreibfehler nicht abschließen, nennt die Meldung den verfügbaren Wiederherstellungsort.

## [v1.242.40] — 2026-11-18

### Behoben

- macOS: Scheitert Rückgängig am Lesen einer Sicherung, nennt Fastra die betroffene Datei, die Ursache und den Sicherungspfad.

## [v1.242.39] — 2026-11-18

### Behoben

- macOS: ⌥⇧F formatiert das zum aktiven Dokument- oder Suchfenster gehörende JSON- oder XML-Dokument. In einem Dokument ohne Formatierfunktion bleibt die Tastenkombination für die normale Zeicheneingabe verfügbar.

## [v1.242.38] — 2026-11-18

### Behoben

- macOS: Beim Rückgängigmachen einer Markdown-Bildeinfügung meldet Fastra den Grund, wenn sich im Bilderordner keine Prüfdatei für die Wiederherstellung anlegen lässt. Die Bilddatei bleibt erhalten.

## [v1.242.37] — 2026-11-18

### Behoben

- macOS: Erkennt Fastra in der Ordner- oder Projektsuche eine geänderte Dateibasis, verwirft es die Treffer und Freigaben des betroffenen Suchlaufs. Erneutes Suchen ist erforderlich, bevor Änderungen angewendet werden können.

## [v1.242.36] — 2026-11-18

### Behoben

- Linux: Wird eine Dateiübernahme wegen einer geänderten Dateibasis abgelehnt, verwirft Fastra die alte Vorschau und ihre Freigaben. Eine neue Vorschau ist vor der nächsten Übernahme erforderlich.

## [v1.242.35] — 2026-11-18

### Behoben

- macOS: Zitate und Tabellenköpfe im visuellen Markdown-Editor behalten beim Wechsel des Erscheinungsbilds dieselbe Hintergrunddarstellung wie beim Öffnen einer Datei.

## [v1.242.34] — 2026-11-18

### Behoben

- Linux: Übernimmt ein offener Editor nach Apply, Undo oder Dateiwiederherstellung den bestätigten Plattenstand, verschwindet die alte Fremdänderungswarnung. Spätere externe Änderungen werden weiterhin angezeigt.

## [v1.242.33] — 2026-11-18

### Behoben

- macOS: Beim mehrfachen Neuladen derselben Datei kann eine verspätete Antwort den aktuellen Ladevorgang nicht mehr beenden. Der Tab übernimmt den aktuellen Text und den dazugehörigen Plattenstand.

## [v1.242.32] — 2026-11-18

### Behoben

- macOS: Erkennt ein Apply-Abbruch in der Vorbereitung eine ausgetauschte Sicherungsablage, zeigt Fastra den Sicherungsfehler an und lässt die vorhandenen Ordner stehen.

## [v1.242.31] — 2026-11-18

### Behoben

- macOS: Beim Öffnen einer Datei beginnt der Undo-Verlauf mit dem geladenen Text. „Rückgängig“ kann den Editor nach dem Laden und Speichern ohne Bearbeitung nicht mehr leeren.

## [v1.242.30] — 2026-11-18

### Behoben

- Linux: Nach „Neu öffnen in Tab“ ist der Texteditor sofort per Tastatur erreichbar. Beim Rückwechsel lässt sich die erhaltene Auswahl des ursprünglichen Tabs direkt kopieren.

## [v1.242.29] — 2026-11-18

### Behoben

- Linux: Beim Aktivieren eines Texttabs erhält der Editor den Tastaturfokus. Die vorhandene Auswahl kann direkt kopiert werden.

## [v1.242.28] — 2026-11-18

### Behoben

- Linux: Nach dem Anwenden einer Ordner- oder Projektvorschau schließt Fastra die erledigte Freigabe und macht „Rückgängig“ im Suchfenster wieder erreichbar.

## [v1.242.27] — 2026-11-18

### Behoben

- Linux: „4D-Vervollständigung …“ öffnet die Vorschläge auch aus dem verschachtelten Werkzeugmenü, sobald das Editorfenster wieder aktiv ist.

## [v1.242.26] — 2026-11-17

### Behoben

- Linux: Beim Wechsel von der Markdown-Quelle zu Rich und zurück bleibt die gewählte Teilung zwischen Quelle und Vorschau im offenen Dokument erhalten.

## [v1.242.25] — 2026-11-17

### Behoben

- macOS: Überlappende Dokumentaktionen im visuellen Markdown-Editor halten die Eingabe bis zum Ende jeder eigenen Aktion gesperrt. Ein älterer Abschluss entsperrt weder laufende Aktionen noch die nach „Speichern unter“ noch nicht ersetzte Ansicht.

## [v1.242.24] — 2026-11-17

### Behoben

- macOS: Das Versionsdatum im Fenstertitel stimmt wieder mit dem Versionsverlauf überein.

## [v1.242.23] — 2026-11-17

### Behoben

- macOS: Nach kontrolliert abgeschlossenem visuellem Bild-Undo zeigt ein erfolgreiches Redo keine erledigte Abbruchursache wegen wechselnder Bildverweise erneut. Echte Dateifehler und ungelöste Restpfade bleiben sichtbar. Wartende Speicher- und Tabaktionen bleiben bis zum zugehörigen Abschluss gebunden.

## [v1.242.22] — 2026-11-16

### Behoben

- macOS: Zusammengeführte Ladeanfragen aus Ordnersuchen melden ihren Abschluss auch dann genau einmal, wenn ihr Workspace während des Lesens freigegeben wird. Erneutes Lesen nach Dateiänderung oder Umbenennung erhält die Rückmeldung des aktuellen Auftrags.

## [v1.242.21] — 2026-11-16

### Behoben

- Linux: Auch ein Klick in die freie Fläche unter einem kurzen Markdown-Dokument aktiviert die Texteingabe im visuellen Editor.

## [v1.242.20] — 2026-11-16

### Behoben

- macOS: Ein später bestätigter Bildverweis beendet eine zuvor nur wegen geänderter Referenzen abgewiesene Bereinigung ohne überholte Abbruchwarnung. Echte frühere Dateifehler behalten ihre Ursachen, Teilfortschritte und ungelösten Restpfade auch nach weiteren Versuchen. Frühere Restpfade werden als solche ausgewiesen und nur nach belegter Auflösung aus der Meldung entfernt.

## [v1.242.19] — 2026-11-16

### Behoben

- macOS: Auch im visuellen Markdown-Editor endet Bild-Undo bei fortgesetzt wechselnden offenen Dokumenten. Bereits wiederhergestellte Zielbilder und der zugehörige Text werden bestätigt; Fastra warnt, wenn verbliebene Bilddateien nicht weiter bereinigt wurden. Benötigte Bilddaten bleiben für Redo erhalten.

## [v1.242.18] — 2026-11-15

### Behoben

- macOS: Fehlermeldungen beim Entfernen und Wiederherstellen von Markdown-Bildern behalten die Ursache und Pfadangaben des abgeschlossenen Vorgangs. Eine anschließende Bildaktion kann diesen Befund vor der Anzeige nicht mehr verdrängen.

## [v1.242.17] — 2026-11-15

### Behoben

- macOS: Die Referenzprüfung beim Quelltext-Undo für eingefügte Bilder und bei ihrer Bereinigung beim Speichern oder Verwerfen endet auch bei fortgesetzt wechselnden offenen Dokumenten. Fastra schließt das Text-Undo ab und warnt, wenn verbliebene Bilddateien nicht weiter bereinigt wurden. Vorhandene Referenzen und benötigte Bilddaten für Redo bleiben geschützt.

## [v1.242.16] — 2026-11-15

### Geändert

- macOS: Vor dem ersten Dateitausch prüft und synchronisiert Apply die Original-Sicherungen samt ihren Verzeichnissen. Auch gespeicherte Sitzungsfortschritte werden geprüft und synchronisiert. Schlägt eine zusätzliche Prüfung oder Synchronisierung fehl, bleiben die benötigten Sicherungen und Aufräumdaten erhalten.

## [v1.242.15] — 2026-11-15

### Geändert

- macOS: Die aufgeklappten Git-Commitdetails zeigen den zusätzlichen erklärenden HEAD-Absatz nicht mehr.

## [v1.242.14] — 2026-11-15

### Behoben

- macOS: Scheitern die Vorbereitung einer Ersetzung und das anschließende Aufräumen, bleiben die tatsächlichen Ursachen und Restpfade sichtbar. Ordner- und Textabläufe behalten die nötigen Aufräumdaten. Wurde keine Zieldatei geändert, entfernt die Aktion „Aufräumen“ ausschließlich die geprüften eigenen temporären Dateien; fremde Ersatzdateien bleiben geschützt.

## [v1.242.13] — 2026-11-15

### Neu

- macOS: Aufgeklappte Commits im Git-Graph zeigen Autor, Zeitpunkt mit Datum und Uhrzeit, vollständigen Betreff, Änderungsstatistik und Kurz-Hash direkt über ihren Dateien. Auch Commits ohne Dateien lassen sich aufklappen; ein Doppelklick öffnet weiterhin den Commit-Diff.

## [v1.242.12] — 2026-11-15

### Behoben

- macOS: Bild-Undo, Aufräumen und fehlgeschlagene Einfügungen prüfen und entfernen eigene Bilder in einem privaten Arbeitsordner. Teilfehler nennen entfernte, zurückgestellte und erhaltene Pfade sowie die Ursache. Fremde Ersatzdateien bleiben erhalten. Nach einem unvollständigen Undo bleiben die benötigten Bilddaten für Redo verfügbar. Auch der visuelle Editor und „Speichern unter“ zeigen Rückbaufehler vor ihrem Abschluss.

## [v1.242.11] — 2026-11-15

### Behoben

- macOS: Die Clipboard-Sicherung automatisierter Kurz- und Dauertests bricht vor einer eigenen Änderung ab, wenn während des ersten Einlesens jemand kopiert. Alte Inhalte werden dadurch nicht mit dem Zähler der neueren Kopie verbunden und später zurückgeschrieben.

## [v1.242.10] — 2026-11-15

### Behoben

- macOS: Dokumentbefehle aus einer Suchmaske bleiben an deren Dokumentfenster gebunden, auch wenn ein anderes Dokument davor liegt. Bei vorderer Hilfe oder Einstellungen ändert Soft Wrap kein Hintergrunddokument.

## [v1.242.9] — 2026-11-15

### Behoben

- macOS: Apply, Undo und atomare Dateiaustausche nennen bei Lesefehlern die betroffene Datei und die tatsächliche Ursache.

## [v1.242.8] — 2026-11-14

### Behoben

- macOS: Nach dem Anwenden eines Textablaufs kehrt der Tastaturfokus in den ursprünglichen Editor zurück. Undo ist dadurch ohne zusätzlichen Editorklick erreichbar.

## [v1.242.7] — 2026-11-14

### Behoben

- macOS: Nach einem Teilabbruch von Dateiänderungen stimmen die zurückgegebene Rücknahmesitzung und das gespeicherte Journal auch nach erfolgreicher Bereinigung überein. Ein zusätzlicher Journalfehler erhält die sichere Rücknahmebasis und nennt die Ursache.

## [v1.242.6] — 2026-11-14

### Behoben

- macOS: Die Markdown-Bildablage und Bild-Redo bestätigen Erfolg erst nach Datei- und Verzeichnissynchronisierung. Fehler nach Veröffentlichung erhalten vollständige Kopien und erklären verbleibende Pfade; fremde Ersatzdateien bleiben unangetastet. Redo behält bei Fehlern Text und Rücknahmepuffer für einen erneuten Versuch. Leere `images`-Ordner bleiben erhalten.

## [v1.242.5] — 2026-11-14

### Behoben

- macOS: Ordner-Apply bindet einen offenen Sicherungseintrag vor dem Dateiaustausch an die tatsächlich vorbereitete Ersatzdatei. Eine fremde Datei mit gleichen Ersatzbytes wird bei der Wiederaufnahme nicht überschrieben. Manifest- und Bereinigungsfehler erhalten die nötigen Sicherungen und nennen verbleibende Pfade.

## [v1.242.4] — 2026-11-14

### Verbessert

- macOS: Fenster, Einstellungsansichten und Hintergrunddienste verwenden einen gemeinsamen Einstellungsspeicher. Isolierte Prüfsitzungen übernehmen keine Einstellungen des normalen Profils und starten keine automatische Updateprüfung. Ein ungültiger Isolationsauftrag endet vor dem Fensteraufbau mit einem auswertbaren Umgebungsfehler.

## [v1.242.3] — 2026-11-14

### Behoben

- macOS: Ein Schreibvorgang ohne Fortschritt meldet bei Wiederherstellungsdaten und Markdown-Bildern einen E/A-Schreibfehler. Eine frühere Systemfehlernummer oder die Meldung für unlesbare Bilddaten wird dafür nicht mehr verwendet.

## [v1.242.2] — 2026-11-14

### Behoben

- macOS: Sind alle Bildnamen einer Dateiendung belegt oder für Rückgängig reserviert, erklärt die Markdown-Bildablage diese Grenze statt eines Lesefehlers. Vorhandene Bilder bleiben erhalten; es wird kein Link eingefügt.

## [v1.242.1] — 2026-11-14

### Behoben

- Nach dem Schließen oder Wechseln eines Dokuments erscheinen keine verspäteten Formatier- oder Minifizierungswarnungen mehr. Beide Befehle teilen denselben Lebenszyklusschutz.
- Die Minimap-Patches stellen frische Abhängigkeiten direkt auf den bestehenden Höhenabgleich um; der frühere öffentliche Hilfsinitializer entfällt.

## [v1.242.0] — 2026-11-13

### Behoben

- macOS: Der gemeinsame Quelltextspeicher erhält beim Anlegen die konfigurierte Schrift und Zeichenmetrik. Dadurch nutzen auch neu geöffnete große JSON-Dokumente und wiederholte Einfügungen den bedarfsgesteuerten Glyphenaufbau.
- macOS: Die Minimap gleicht ihre Zeilenhöhen im vorhandenen Baum ab und vermeidet einen zweiten vollständigen Aufbau derselben Zeilenstruktur.
- macOS: Syntaxfarben in großen JSON-Zeilen lösen keine wiederholte automatische Absatzkorrektur mehr aus. Der Editor verwaltet seine vollständigen Attribute selbst; CoreText übernimmt weiterhin Umbruch und Schriftfallback.
- macOS: Ein Umbruchwechsel meldet alte ungebrochene Fragmente nicht mehr als vollständig sichtbar. So entstehen für eine Megazeile keine zehntausenden unnötigen Syntaxaufträge.
- macOS: Dokumenttransformationen melden ausschließlich ihre endgültige Auswahl. Die dekorative Klammermarkierung bleibt bei Cursorsprüngen in der Nähe des Cursors, statt vor dem Scrollen ein riesiges Dokument zu durchsuchen.
- macOS: Der verzögerte Aktivitätshinweis besitzt von Anfang an eine feste Ansicht und erscheint bei längerer Formatierung zuverlässig.

## [v1.241.0] — 2026-11-13

### Behoben

- macOS: Programmatische Blockauswahlen zeichnen ihre Markierung sofort neu.
- macOS: Asynchrone Syntaxänderungen kehren vor dem Ändern von Highlight-Bereichen auf den UI-Thread zurück; große wiederholte Einfügungen verändern diesen Zustand nicht mehr nebenläufig.
- macOS: Dokumente bis 128 MiB werden vollständig im Texteditor geladen. Die getrennten Grenzen für Suche, Ersetzung und Vergleiche bleiben erhalten.
- macOS: Große Festbreitenzeilen berechnen Glyphen bei Bedarf. Minimap und Syntaxfarben berücksichtigen sichtbare Ausschnitte; Umbruchwechsel verwenden dieselbe aktuelle Layoutbreite.

### Verbessert

- macOS: Formatieren ist zusätzlich über ⌥⇧F erreichbar. Formatieren und Minifizieren zeigen bei längerer Berechnung einen Aktivitätshinweis im betroffenen Dokument.

## [v1.240.0] — 2026-11-12

### Behoben

- macOS: Klammerauswahl erkennt ausführbaren Code innerhalb von JavaScript-Template-Interpolationen und erweitert die Auswahl wieder schrittweise.

## [v1.239.0] — 2026-11-10

### Behoben

- macOS: Klammerauswahl berücksichtigt Strings und Kommentare der aktiven Syntaxgrammatik, einschließlich einfach angeführter JavaScript-Strings.
- Ganzwortsuche erhält gültige Regex-Ausdrücke mit abschließendem Extended-Modus-Kommentar und unveränderte Capture-Nummern.
- Linux: X11-Fensterpositionen werden für HiDPI in logischen Koordinaten gespeichert und begrenzt; ältere physische Positionen werden beim Laden mit dem aktuellen Maßstab umgerechnet.

## [v1.238.0] — 2026-11-09

### Hinzugefügt

- macOS: „Bearbeiten → Klammerblock auswählen“ wählt den umgebenden `{…}`-, `[…]`- oder `(…)`-Block samt Klammern. In Textdokumenten außer Markdown gilt ⌘B; in Markdown bleibt ⌘B dem Fettdruck zugeordnet. Wiederholen erweitert die Auswahl nach außen. JSON-Zeichenketten und ihre Escapes werden bei der Klammersuche übersprungen; Text, Datei und Undo bleiben unverändert.

## [v1.237.0] — 2026-11-09

### Behoben

- „Ganzes Wort“ begrenzt bei regulären Ausdrücken alle Alternativen vollständig. Suche und Ersetzung erhalten dabei die bisherigen Capture-Nummern unter macOS und Linux.
- Die lokale tool4d-Prüfung beendet und bereinigt auch eine bereits verbundene Sitzung, deren Initialisierungsantwort ausbleibt, nach Ablauf der Wartezeit.
- Parallele Linux-Updateprüfungen erhalten die aktuelle Einstellung für automatische Prüfungen. Eine bestätigte Abschaltung wird nicht mehr durch einen älteren Einstellungsstand zurückgesetzt.

## [v1.236.0] — 2026-11-09

### Behoben

- Zusätzliche und wiederhergestellte Mac-Dokumentfenster blenden den nativen Dateititel auch dann aus, wenn der spätere Fensteraufbau ihn erneut sichtbar setzt. Beim gemeinsamen Öffnen mehrerer Finder-Dateien überlagert dadurch kein zweiter Titel mehr die eigene Tab-Leiste. Dateiname, Dokument-URL und Bearbeitungszustand bleiben als Fenstermetadaten erhalten.

## [v1.235.0] — 2026-11-09

### Hinzugefügt

- Die Linux-Einstellungen besitzen den Mac-Bereich „Drucken“ mit gemeinsamen Vorgaben für Zeilennummern, Kopf-/Fußzeilen, Syntaxfarben und 6 bis 18 Punkt Schriftgröße. Einstellungen und nativer Druckdialog speichern dieselben Werte atomar im Hintergrund; ein geöffneter Auftrag behält seine eigenen Optionen. Lade- und Speicherfehler erhalten vorhandene Daten und bieten einen erneuten Versuch.
- Quelltext druckt mit der gewählten Festbreitenschrift und den hellen Syntaxfarben der Sprache, unabhängig vom Erscheinungsbild. Eine getrennte Druckkopie bewahrt Editor, Auswahl und Undo. Zeilennummern stehen rechtsbündig in einer passenden grauen Spalte. Hex-Abzüge verwenden die Druckgröße und passen bei Bedarf bis zur Untergrenze auf das Papier; Markdown und Rich übernehmen die gemeinsame Punktgröße.

### Behoben

- Die Erscheinungsbild-Auswahl unterscheidet ihre Wunschbreite von der tatsächlichen Mindestbreite. Dadurch lässt sich das Einstellungsfenster auch bei der kleinsten Oberflächenskalierung auf das vorgesehene Mindestmaß verkleinern.
- WebKit-Ausdrucke vermeiden optionale Ligaturen und kontextabhängige Alternativglyphen. Damit bleiben unter anderem ASCII-Bindestriche zwischen Großbuchstaben beim Kopieren aus einer PDF erhalten. Weitere Unicode-Zuordnungen des Skia-PDF-Backends bleiben eine dokumentierte Grenze.

## [v1.234.0] — 2026-11-09

### Hinzugefügt

- Unter Linux stellt „Start → Zuletzt geöffnete Fenster und Dokumente wiederherstellen“ standardmäßig gespeicherte Dateipfade, Projektfenster, Tab-Reihenfolge, aktiven Tab, Größe und Maximierung wieder her. Unter X11 kommen auch die Fensterpositionen zurück; außerhalb der aktuellen Bildschirme liegende Fenster werden sichtbar platziert. Ungesicherte Inhalte, unbenannte Dokumente und erzeugte Vergleiche gehören nicht zu diesem Startzustand. Die freiwillige Sicherung ungesicherter Entwürfe bleibt getrennt.
- Die Wiederherstellung liest den aktuellen Plattenstand im Hintergrund und verwendet dieselben schreibgeschützten, Abschnitts-, Hex- und Bildansichten wie normales Öffnen. Fehlende Dateien und leere Projektfenster werden übersprungen. Eigene Eingaben und Öffnungswünsche behalten Vorrang vor verspäteten Ladeergebnissen.
- Ausschalten löscht die gemerkte Fensterliste. Beschädigte Einstellungen bleiben erhalten und bieten einen erneuten Versuch. Schlägt das Speichern beim Beenden fehl, stehen Abbrechen, Wiederholen und ausdrücklich „Ohne Aktualisierung beenden“ zur Wahl.

### Behoben

- Neue und vollständig wiederhergestellte Linux-Tabs erhalten den Tastaturfokus im Quelltext. Direktes Tippen nach Ctrl+T und nach dem Neustart funktioniert auch von der Startseite aus.

## [v1.233.0] — 2026-11-09

### Behoben

- Unter Linux lesen bestätigte Diff-Übernahmen ihre Dateibasis vollständig im Hintergrund. Vor der Änderung im Editor werden Dateibindung und Dokumentrevision nochmals geprüft, ohne die Dateien im UI-Thread erneut einzulesen.
- Bereits geöffnete Vergleiche und Übernahmevorschauen wechseln ihre Text- und Absatzfarben mit dem appweiten Erscheinungsbild. Eine ausdrücklich gewählte helle Darstellung gilt auch unter einer dunklen GTK-Desktopvorgabe; Vergleichsbasis und Auswahl bleiben erhalten.
- Rich-Übernahmen berücksichtigen gemeinsam die Grenzen für Bildanzahl, komprimierte Bytes und dekodierte Pixel einschließlich der für Undo gehaltenen Bilder. Unveränderte Bildversionen verwenden vorhandene Adressen wieder, statt bei jeder Textübernahme weitere Cache-Einträge anzulegen.

### Geändert

- Quell- und Leseschrift teilen ihren internen Wahl-, Speicher- und Wiederholungsablauf sowie den Listenabgleich. Schriftfilter, Darstellung und Anwendungshalter bleiben ausdrücklich getrennt. Ein unerreichbarer zweiter Baustein-Exportpfad wurde entfernt.

## [v1.232.0] — 2026-11-09

### Hinzugefügt

- Unter Linux bestimmt „Markdown im WYSIWYG-Modus bearbeiten“ den appweiten Standard. Bereits geöffnete und neue Markdown-Dokumente übernehmen ihn; eine ausdrücklich im Dokument gewählte Quelltext- oder Rich-Ansicht behält Vorrang. Ctrl+Shift+Alt+M und der Modusknopf ändern nur das aktuelle Dokument.
- Beim ersten bearbeitbaren Markdown-Dokument fragt Fastra wie am Mac nach Quelltext und Vorschau oder WYSIWYG. Alt+Return bzw. Return wählen den Standard; die lokale Wahl bleibt beim Neustart erhalten. Dialogtexte, Maße, Schriften und Aktionsknöpfe folgen der Mac-Referenz.

### Behoben

- Ein globaler Moduswechsel synchronisiert Rich-Ansichten mit gehaltener Eingabe und prüft alle betroffenen Dokumente, bevor die erste Ansicht verschwindet. Noch laufende Aktionen, Speichern oder inzwischen geschlossene Tabs halten den Wechsel an. Dokumentinhalte, Undo und ausdrückliche Moduswahlen bleiben geschützt; schreibgeschützte und nicht unterstützte Texte bleiben im Quelltext.
- Fehlgeschlagene Änderungen und Speichervorgänge zeigen passende Wiederholungsaktionen. Verzögerte GTK-Schaltermeldungen überschreiben die letzte Nutzerwahl nicht mehr. Die Einstellungen lassen sich auch dann erneut öffnen, wenn eine Referenz auf das bereits geschlossene Fenster noch existiert.

## [v1.231.0] — 2026-11-09

### Geändert

- Die seitliche Markdown-Vorschau folgt unter Linux wie am Mac einer appweiten, standardmäßig eingeschalteten Vorgabe. Einstellungen und Vorschauknopf verwenden dieselbe Wahl; vorhandene und neue Markdown-Tabs übernehmen sie. Inaktive Tabs erzeugen ihre Vorschau erst beim Anzeigen. Andere Dateiformate und Rich-Markdown behalten ihre eigene Ansicht.
- Beim Wechsel von Rich-Markdown zurück zum Quelltext gilt die aktuelle Vorschauvorgabe. Das vor dem Rich-Wechsel gespeicherte Anzeigeflag überschreibt spätere globale Änderungen nicht mehr. Textsynchronisierung, Auswahl, Undo sowie bestehende Bild- und Revisionsprüfungen bleiben erhalten.
- Die Vorgabe wird lokal atomar im Hintergrund gespeichert. Fehler erhalten die vorhandene Datei und erlauben einen erneuten Versuch.

## [v1.230.0] — 2026-11-09

### Geändert

- Die Linux-Einstellungen bieten eine gemeinsame Leseschrift für Markdown-Vorschau und Rich-Editor. Installierte proportionale Schriften samt Varianten stehen neben der Systemschrift zur Wahl; beide Ansichten verwenden wie am Mac 14 px Grundgröße und den unabhängigen Dokument-Zoom. Bilder behalten ihre Größe.
- Geöffnete Ansichten übernehmen die Schrift ohne Neuladen. Quelltext, Auswahl und Undo bleiben erhalten. Die Wahl wird atomar im Hintergrund gespeichert; fehlende Schriften zeigen einen vorläufigen Systemersatz, ohne die gespeicherte Wahl zu überschreiben. Lade- und Speicherfehler erlauben einen erneuten Versuch.

## [v1.229.0] — 2026-11-09

### Geändert

- Die ersten drei Bereiche der Linux-Einstellungen folgen der gruppierten Mac-Aufteilung: Erscheinungsbild, Schrift und Größe sowie Editor. Fenstermaße, Beschriftungen, Abstände, kompakte Schriftwahl und vertikale Regler skalieren gemeinsam mit der Oberfläche; kleine Fenster scrollen. Schließen ist wie auf dem Mac über die Titelleiste und das Tastenkürzel erreichbar.
- Die appweite Seitenlinie ist auch in den globalen Einstellungen verfügbar. Sichtbarkeit und Spalte verwenden denselben atomaren Profilspeicher wie die Editoroptionen und aktualisieren alle Quellansichten. Fehler zeigen einen erneuten Versuch; andere Formatfelder, Text und Undo bleiben erhalten.

## [v1.228.0] — 2026-11-09

### Geändert

- Linux-Rich-Markdown zeigt normale Codeblöcke als bearbeitbaren Code mit Syntaxfarben statt als geschützten Markdown-Quelltext. Mermaid-Blöcke erscheinen wie auf dem Mac als geschützte Diagramme, auch innerhalb von Listen. Dieselben gebündelten Bibliotheken arbeiten vollständig lokal; unbekanntes HTML bleibt geschützt.
- Geöffnete Rich-Diagramme übernehmen Hell/Dunkel ohne Dokumentwechsel. Fehlerhafte Diagramme behalten ihren Code und zeigen eine verständliche Meldung. Unveränderte Blöcke bewahren ihre Quellbytes; Code-Eingaben, Rückgängig, Wiederholen und Speichern laufen über den bestehenden Rich-Vertrag.

## [v1.227.0] — 2026-11-09

### Hinzugefügt

- Linux bietet wie die Mac-Einstellungen die appweite Auswahl „Automatisch“, „Hell“ und „Dunkel“. Native Fenster, Quellansichten, Popover, Markdown-Vorschau und Rich-Markdown übernehmen die Wahl gemeinsam. Bereits geöffnete formatierte Ansichten und vorhandene Vorschau-Diagramme wechseln ihre Farben ohne Neuladen des Dokumenttexts; Auswahl, Dirty-Zustand und Undo-Verlauf bleiben erhalten.
- Die Wahl wird lokal im Hintergrund atomar gespeichert. Beschädigte, fremde oder gesperrte Einstellungen bleiben erhalten; Fehler erlauben einen erneuten Versuch. „Automatisch“ kehrt zur GTK-Desktopvorgabe zurück.

### Geändert

- Das Zahnrad öffnet auf Startseite und Dokumenten die globalen Einstellungen wie auf dem Mac. Ctrl+, und der Menüeintrag verwenden dasselbe Fenster. Dokumentbezogene Editoroptionen bleiben über ihre eigenen Bedienelemente erreichbar.

## [v1.226.0] — 2026-11-09

### Geändert

- Linux-Snapshots und der Code-Erklärplayer übernehmen die Mac-Aufteilung: kompakter Dateiname und Status oben, Quelltext ohne zusätzliche Zeilennummern sowie Erklärung und zwei Bedienzeilen unten. Die Quellauswahl ist über den Dateinamen erreichbar; Frage und Herkunft bleiben zugänglich. Schmale Fenster zeigen ein Schriftmenü und beschriftete Symbole mit Hilfetext, breite Fenster die Schriftregler direkt. Die native Titelleiste bietet Schließen und Fensteraktionen.

### Behoben

- Schriftgrößen gespeicherter Code-Erklärungen entsprechen den logischen Mac-Größen. Pango vergrößert sie unter Linux nicht mehr durch eine zusätzliche Punkt-zu-Pixel-Umrechnung. Code und Erklärung behalten ihre unabhängigen Größenregler und werden nur dargestellt, nicht verändert.
- Schriftknöpfe pausieren die Navigation auch am Größenlimit; ein unveränderter GTK-Wert lässt keinen verspäteten Sprung mehr durch.
- Die kompakte Player-Bedienung hält schmale Fenster nicht mehr an der Mindestbreite der breiten Beschriftungen fest. Die anfängliche Teilung wird nach stabiler Fensterzuweisung gesetzt; eine spätere Benutzerteilung bleibt erhalten. Eigene Werkzeugtitelleisten übernehmen Titelwechsel.

## [v1.225.0] — 2026-11-09

### Hinzugefügt

- Linux bietet appweite Einstellungen für Schrift und Größe, auch ohne geöffnetes Dokument. Oberfläche und Dokumenttext lassen sich unabhängig mit den Mac-Zoomstufen vergrößern, verkleinern und auf Originalgröße zurücksetzen. Sichtbare Einstellungen, das Menü „Darstellung“ sowie Ctrl +/−/0 und Ctrl Shift +/−/0 verwenden dieselbe gespeicherte Wahl. Markdown-Vorschau und Rich-Markdown vergrößern ausschließlich Text; Bilder behalten ihre Größe.
- Größen werden atomar im Hintergrund gespeichert. Mehrere Fenster übernehmen die Wahl gemeinsam; beschädigte oder gesperrte Einstellungsdateien bleiben erhalten und Fehler sind erneut versuchbar.

### Behoben

- Linux berechnet die Ausrichtung umbrochener Vergleichszeilen auch nach Änderungen der Schriftmetriken neu. Quelltextflächen kontrollierter Snapshots und des Code-Erklärplayers verwenden das gemeinsame helle oder dunkle Farbschema; die Größenbeschriftungen des Players bleiben einzeilig.

## [v1.224.0] — 2026-11-09

### Behoben

- Linux bricht das Laden schreibgeschützter Snapshots nicht mehr ab, wenn GTK unveränderte Auswahlmarken erneut meldet. Automatische Sprünge erhalten den Quelltextfokus und übernehmen PRIMARY nicht mehr; damit löscht ein Verlust der Maus-Zwischenablage unter Wayland die Zielauswahl nicht. Strg+C bleibt verfügbar, eigene Eingaben aktivieren die normale Auswahlanbindung wieder. Echte Auswahländerungen und Fenstereingaben verhindern weiterhin verspätete Sprünge; Inhalte, Herkunft und sichtbare Zielauswahl werden vor der Übernahme unverändert geprüft.

## [v1.223.0] — 2026-11-08

### Behoben

- macOS berechnet die Höhe umbrochener Zeilen in Git- und Dateivergleichen aus der tatsächlich verfügbaren Spaltenbreite. Nach Breitenwechseln werden zusätzliche Textzeilen nicht mehr in eine einzeilige Zelle gequetscht und abgeschnitten. Die gemeinsame Korrektur gilt auch für eingebettete Vergleichsvorschauen.

## [v1.222.0] — 2026-11-08

### Behoben

- Befehlsknöpfe im Linux-Menü „Darstellung und Bearbeitung“ schließen nach ihrer Ausführung das Popover. „Spaltenpaste“ lässt dadurch keinen Menügriff zurück, der die nächsten Tastatureingaben vom Quelltext fernhält. Umschalter bleiben im Menü bedienbar.

## [v1.221.0] — 2026-11-08

### Hinzugefügt

- Linux bietet in den Editoroptionen die appweite Wahl einer installierten Festbreitenschrift einschließlich ihrer Schnitte. Beide Quellausschnitte, weitere Fenster und schreibgeschützte Quelltexte übernehmen die Wahl gemeinsam, ohne Text, Auswahl, Kodierung oder Zeilenenden zu ändern.
- Die Schriftwahl wird getrennt von Dokumentinhalten atomar im Hintergrund gespeichert. Fehlende Schriften bleiben als nicht verfügbar sichtbar; die gemerkte Wahl wird bis zu einer ausdrücklichen neuen Auswahl erhalten. Fehler lassen die vorherige Einstellung auf der Platte unverändert und erlauben einen erneuten Versuch.

## [v1.220.0] — 2026-11-08

### Hinzugefügt

- Die freiwillige Linux-Sitzungssicherung merkt vollständige schreibgeschützte Quelltext-Tabs als getrennte Dateiverweise mit Kodierung, Reihenfolge und aktivem Tab. Nach ausdrücklicher Freigabe wird der aktuelle Dateiinhalt erneut schreibgeschützt gelesen. Der gespeicherte Verweis erteilt auch dann keine Schreibfreigabe, wenn die Datei inzwischen sicher bearbeitbar wäre.
- Fehlende oder nicht mehr als vollständiger Text lesbare Quellen blockieren die Wiederherstellung ungesicherter Entwürfe nicht. Fastra meldet die ausgelassenen Quellen und behält die ursprünglichen Sicherungen zur erneuten Prüfung. Bestehende Editor-Sicherungen bleiben lesbar; Abschnitte, Hex- und andere reine Vorschau-Tabs bleiben ausgenommen.

## [v1.219.0] — 2026-11-08

### Hinzugefügt

- Linux öffnet vollständig lesbare Textdateien ohne sichere Schreibgrundlage in einem eigenen schreibgeschützten Quelltext-Tab. Kopieren, Suche und Navigation bleiben verfügbar; Bearbeitung, Ersetzen und Speichern in die Quelle sind gesperrt. „Als Kopie bearbeiten“ übernimmt den sichtbaren Text samt Kodierung in eine neue, ungespeicherte Datei.
- Lokale Markdown-Referenzsprünge können solche Quelltexte auf der zuvor geprüften Lesebasis öffnen. Der gemeinsame Sprungverlauf und die getrennten Quellausschnitte bleiben erhalten.
- Das Darstellungsmenü schließt vor dem Öffnen der Editoroptionen und fängt keine Dialogklicks mehr ab. Beim Schließen kehren Fokus und Auswahl auch in schreibgeschützte Quelltexte zurück.
- Ein Hintergrundhinweis meldet extern geänderte oder nicht mehr lesbare Quellen. Die angezeigte Fassung bleibt erhalten; erneutes Öffnen lädt einen neuen Tab.
- Überschreitet der dekodierte UTF-8-Text trotz kleinerer Quelldatei die Grenze von 32 MiB, verwendet Linux die begrenzte Abschnittsansicht.

## [v1.218.0] — 2026-11-08

### Behoben

- Linux liest Dateivergleiche, externe Vergleichsaufrufe, lokale Markdown-Verweise und Bild-/PDF-/SVG-Vorschauen unabhängig von den Voraussetzungen für sichere Schreibtransaktionen. Lesbare Hardlinks und Dateien mit nicht abfragbaren erweiterten Attributen sind in diesen Werkzeugen zulässig.
- Die eigene Lesebasis prüft weiterhin Dateityp, Größenlimit, Abbruch, Pfadbindung und Dateiänderungen. Speichern und Ersetzen behalten ihre unveränderten Metadaten- und Hardlink-Prüfungen; aus einer Lesebasis kann keine Schreibtransaktion entstehen.

## [v1.217.0] — 2026-11-08

### Hinzugefügt

- Linux erkennt verschachtelte Codebereiche mit denselben gepinnten Grammatik- und 4D-Regeln wie die Mac-Version. Gutter-Pfeile, Platzhalter und die drei Faltbefehle arbeiten pro Quellausschnitt; das Öffnen eines Elternbereichs erhält eingeklappte Kinder.
- Vollständiges Kopieren und Ausschneiden berücksichtigen versteckte Quellteile. Sprünge öffnen ihre umschließenden Bereiche; Rückschritt und Entf am gefalteten Rand öffnen zuerst. Quellbytes und natives Undo bleiben erhalten.
- Die Analyse läuft in einem eigenen, abbrechbaren Parserprozess mit begrenztem Adressraum und Zeitbudget. Sprachwechsel, neuere Textstände und geschlossene Dokumente verwerfen verspätete Ergebnisse. Linux-Pakete enthalten den gebundenen Grammatik-Katalog und sämtliche ursprünglichen Lizenztexte.

### Grenzen

- Die schließende Codezeile behält unter Linux ihre eigene ursprüngliche Zeile. Die Analyse ist auf 32 MiB, 10.000 Bereiche und 512 Ebenen begrenzt; ein Ressourcenfehler lässt den vollständigen Quelltext sichtbar.

## [v1.216.0] — 2026-11-08

### Hinzugefügt

- Linux prüft lokale Markdown-Verweise im Dokument oder Projekt: Datei- und Bildziele, Referenzlinks, Markdown- und gequotete HTML-Anker. Die Befundliste unterscheidet fehlende, mehrdeutige und ungeprüfte Ziele und bietet einen Problemfilter sowie Sprünge zur geprüften Quellzeile im gemeinsamen Verlauf.
- Die Prüfung arbeitet schreibgeschützt mit den sichtbaren offenen Fassungen und begrenzten lokalen Dateiaufnahmen. Netzadressen werden übersprungen; Netzwerk-Mounts, nicht unterstütztes HTML und Analysegrenzen bleiben ausdrücklich ungeprüft. Geänderte oder geschlossene Quellen können keine veralteten Sprünge auslösen.

## [v1.215.0] — 2026-11-08

### Geändert

- Die Linux-Oberfläche verwendet die lokal mitgelieferte Inter 4.1 statt einer unbemerkten Ersatzschrift. Normale, halbfette und kursive Schnitte werden innerhalb der Anwendung registriert; Desktop-Schriften und Fontcache bleiben unverändert. Die Sora-Wortmarke bleibt erhalten.
- Rich-Markdown und Markdown-Vorschau laden dieselbe Schrift über ihre abgeschlossenen lokalen Ressourcenrouten. Normale und kursive WOFF2-Dateien sind eingebettet; es gibt keine Schriftanfragen ins Netz. Die Ansicht wartet vor ihrer Bereitschaft auf das Laden der Schrift.
- Linux-Pakete enthalten die originale OFL-Lizenz und einen Herkunftsnachweis mit Prüfsummen der unveränderten Schriftdateien. Die Quelltextschrift bleibt separat eingestellt.

## [v1.214.0] — 2026-11-08

### Geändert

- Externe Linux-Vergleiche verwenden dieselbe Darstellung wie Vergleichs-Tabs: echte Zeilennummern, Hervorhebungen, aufklappbare gleiche Abschnitte, Differenzenliste, Übersicht und gemeinsame Scrollfläche. Der Fensterkopf zeigt die Quellen; das Schloss kennzeichnet den rein lesenden Vergleich. Die alte Bericht-Registerkarte und die breite Fußleiste entfallen.
- Der Export verwendet die vollständige abgeschlossene Vergleichsbasis und denselben atomaren, gegen Quellen und Dateialiasse geschützten Speicherdialog. Externe Eingaben werden weiterhin keinem editierbaren Dokument zugeordnet. Das Helferprotokoll, seine Grenzen, Fokusentscheidung und Abbruchbehandlung bleiben erhalten.
- „Fastra beenden“ ist im Fenstermenü erreichbar und verwendet weiterhin die gemeinsamen Schließentscheidungen aller Editorfenster.

## [v1.213.0] — 2026-11-08

### Hinzugefügt

- Shift-Klick in der Linux-Tab-Leiste wählt einen zweiten Text-Tab als Vergleichspartner, ohne den aktiven Editor zu wechseln. Der aktive Tab bleibt kräftiger, der Partner schwächer grau markiert. Erneuter Shift-Klick auf einen der beiden Tabs oder ein normaler Klick hebt die Paarwahl auf. Das Kontextmenü eines markierten Tabs öffnet den Vergleich mit beiden Quellen in ihrer sichtbaren Reihenfolge.
- „Mit gespeicherter Fassung vergleichen“ öffnet für eine geänderte Textdatei direkt den Vergleich: gespeichert links, ungespeicherter Editor rechts. Es gelten die Standard-Vergleichsregeln; gemerkte Ignore-Optionen bleiben erhalten. Eine Übernahme verlangt weiterhin die vollständige Vorschau und verändert nur den zugeordneten Editor mit nativem Undo.
- Ctrl+Alt+Shift+D öffnet den normalen Vergleichsdialog im Haupt- und Suchfenster mit dem aktiven Dokument links. Das zusätzliche Shift lässt Ctrl+Alt+D für Desktop-Befehle frei. Die normale Dialogaktion übernimmt keine zuvor markierte Tabpaar-Auswahl.

### Geändert

- Aktive Befehle im Tab-Kontextmenü verwenden die normale Textfarbe statt der gedämpften Tab-Symbole.
- Geschlossene oder nicht mehr vergleichbare Tabs verlieren ihre Paarzuordnung. Ein erneut geöffneter gleicher Pfad ersetzt keine alte Dokumentidentität. Ergebnisnamen kennzeichnen geänderte dateigebundene Editorquellen als ungespeichert. Hex-Ansichten bleiben von der Text-Tabauswahl ausgeschlossen.

## [v1.212.0] — 2026-11-08

### Geändert

- Linux-Dateivergleiche und Übernahmevorschauen verwenden eine gemeinsame horizontal scrollbare Fläche mit mindestens 919 Pixel Inhaltsbreite und einer vertikalen Scrollleiste. Die Spaltenteilung liegt im gescrollten Inhalt. Rechts zeigt die 20 Pixel breite Übersicht höchstens 160 anklickbare Markierungen; der aktuelle Unterschied bleibt auch bei großen Vergleichen enthalten.
- Beim Scrollen folgt der aktuelle Unterschied dem Block an der oberen Sichtkante. Explizite Sprünge behalten ihre Auswahl während der kurzen Scrollbewegung. Die Differenzenliste verwendet einen 22 Pixel hohen Kopf, 24 Pixel hohe Zeilen, getrennte farbige Symbole und eine an die verfügbare Höhe angepasste Listenfläche.
- Gezielte Sprünge bleiben auch während späterer Layoutkorrekturen sichtbar, bis eine tatsächliche Scroll- oder Navigationseingabe das Nachführen übernimmt.

## [v1.211.0] — 2026-11-08

### Behoben

- Der Linux-Vergleichsexport schützt Quelldateien auch nach einer Umbenennung anhand ihrer beim Vergleich erfassten Dateiidentität. Das gilt für Dateiquellen und offene Dokumente einschließlich Symlink- und Hardlink-Aliasen. Ein inzwischen entfernter Quellordner verhindert keinen Bericht an ein unabhängiges Ziel.

## [v1.210.0] — 2026-11-08

### Geändert

- Vergleichsspalten merken ihre gemeinsame Teilung über Tabs, Vorschauen und Neustarts. Ein neun Pixel breiter Griff erlaubt Ziehen; Doppelklick oder Pos1 stellt die Halbierung wieder her. Nach F8 ändern die Pfeiltasten die Teilung um fünf Prozentpunkte. Größenwechsel erhalten das Verhältnis und beide Seiten bleiben erreichbar.
- Alt+↑/↓ wechselt Unterschiede einschließlich Umlauf. Quellspalten und Differenzenliste folgen dem gewählten Eintrag, ohne den Tastaturfokus zu versetzen.
- Soft Wrap besitzt für Dateivergleiche ein eigenes Formatprofil. Normale Textdokumente behalten ihre Einstellung. Ausgeschalteter Umbruch zeigt lange Zeilen innerhalb ihrer Spalte ohne zusätzliche horizontale Scrollleiste oder ein verbreitertes Fenster.
- Die Einstellungsablage übernimmt bestehende Vergleichsoptionen und zuletzt geöffnete Dateien unverändert. Veraltete Rückmeldungen laufender Lesevorgänge setzen eine frisch gezogene Teilung nicht zurück; gleichzeitige Feldänderungen bleiben erhalten.

## [v1.209.0] — 2026-11-08

### Geändert

- Linux-Dateivergleiche verwenden den kompakten Quelldialog mit zwei Dateifeldern, offenen Tabs, zuletzt geöffneten Dateien und vier gemerkten Vergleichsoptionen. Das Ergebnis erscheint in einem eigenen schreibgeschützten Tab mit ausgerichteten Spalten, echten Zeilennummern, Intraline-Markierung, Kontextfaltung, Differenzenliste und gemeinsamer Fußzeile.
- Blockübernahmen in beide Richtungen verlangen ein ausdrücklich zugeordnetes offenes Dokument und eine vollständige Vorher-/Nachher-Vorschau mit exakten Unicode- und Zeilenendenmarkierungen. Geänderte oder geschlossene Quellen sperren die Übernahme. Quelltext und Rich behalten natives Undo/Redo; Dateien werden erst durch den normalen Speicherbefehl geschrieben.
- Der Export speichert einen vollständigen lokalisierten UTF-8-Textbericht der fertigen Vergleichsbasis. Vergleichsquellen sowie ihre Symlink- und Hardlink-Aliase sind als Exportziel gesperrt. Berechnung, Vorbereitung und Bericht laufen im Hintergrund; die Darstellung wird in kleinen Schritten aufgebaut.

## [v1.208.0] — 2026-11-08

### Behoben

- Dateidrops in der Linux-Rich-Ansicht werden ausschließlich vom eigenen Vorschauweg verarbeitet. WebKits paralleler Drop-Controller wird entfernt, damit er nach dem bereits abgeschlossenen Dateidrop keinen verspäteten Status mehr meldet.

## [v1.207.0] — 2026-11-08

### Behoben

- Die auf der Linux-Startseite angezeigten Tastenkürzel Ctrl+T und Ctrl+Shift+O öffnen einen neuen Tab beziehungsweise die Ordnerauswahl. Der Ordnerdialog bleibt bis zur Auswahl oder zum Abbrechen geöffnet.
- Ctrl+Shift+G springt auch im Rich-Editor zum vorigen Treffer.
- Trefferextraktion in ein neues Dokument prüft vor dem Anlegen des Tabs die gemeinsame Editorgrenze von 64 KiB je logischer Zeile. Das Zwischenablageziel behält seine eigene Ausgabegrenze.
- Die Suchfreigabe baut ausschließlich ihre sichtbare virtuelle Trefferliste und Vergleichsansicht auf. Unsichtbare Checkboxen und abgetrennte Vorschaupuffer werden nicht mehr gefüllt.
- Native Prüfungen verwenden den dokumentgebundenen Rich-Schalter und die sichtbare Vergleichsansicht. Zusätzliche Tastatur- und Extraktionsgegenfälle sichern die Korrekturen ab.

## [v1.206.0] — 2026-11-08

### Geändert

- Linux-Textbausteine folgen der Mac-Maske mit durchsuchbarer Bibliothek, Vorlage, mehrzeiligen Platzhalterfeldern und vollständiger Einfügevorschau. Die Vorschau aktualisiert sich direkt; die separate Ablaufvorschau mit zwei Dokumentspalten entfällt für Bausteine. Mindestgröße und Idealgröße sind 760 × 650 und 960 × 740 Pixel.
- Das Ziel wird beim Öffnen festgehalten. Quelle, aktive Teilansicht, Auswahl, Revision und Dateipfad werden vor der Übernahme erneut geprüft. Bausteine verwenden die Texteditorgrenze von 32 MiB; die Ausgabeprüfung läuft im Hintergrund. Eine Einfügung verändert nur die festgehaltene Auswahl und ist ein nativer Undo-Schritt.
- Der Rich-Editor bietet den Bausteinknopf neben Gliederung und Suche. Die tatsächliche WebKit-Auswahl wird nach sicherer Synchronisation als Lesezeichen festgehalten. Markdown und vorhandene lokale Bildverweise werden relativ zum Zieldokument gerendert; neue Bilddateien oder Dokumentdateien entstehen dabei nicht. Nach dem Schließen erhält der Rich-Inhalt seinen Tastaturfokus zurück.
- Ungespeicherte Vorlagen bieten Speichern, Verwerfen und Zurück. Speichern erhält bereits ausgefüllte Werte. Bibliotheksfilter und neue Namen verwenden den vorhandenen ICU-Vergleich. Die Importbestätigung zeigt die vorgeschlagenen Namen; der Export liest den aktuellen gespeicherten Stand.

### Behoben

- Eine GTK-Rückfrage wird vollständig abgeräumt, bevor ihr Elternfenster geschlossen oder eine Folgeaktion gestartet wird. Dadurch greift ihre Bereinigung nicht auf ein bereits freigegebenes Elternfenster zu.

## [v1.205.0] — 2026-11-08

### Hinzugefügt

- Alt-Doppelklick in der Linux-Quellansicht löst dieselben 4D- und Markdown-Ziele wie auf dem Mac auf: lokale normale Funktionen, Projektmethoden und Klassen, Markdown-Anker, lokale Dateien sowie externe Adressen im gewählten Browser. Ein sichtbarer Kontextmenü-Eintrag bietet den Sprung an der Einfügemarke auch bei vom Desktop belegten Alt-Mausgesten.
- Lokale Sprünge und geöffnete Textziele gehören zum gemeinsamen Verlauf. Dateiöffnen behält die normale Import-/Quellenauswahl. Neue Eingaben, ein geänderter Ausgangstab oder ein geschlossenes Dokument verhindern verspätete Übernahmen. Bekannte 4D-Befehle erhalten kein erfundenes Projektziel; unbekannte Namen öffnen die literale Projekt- beziehungsweise Ordnersuche und erhalten die übrigen Suchoptionen.
- Die Auflösung läuft begrenzt im Hintergrund. 620 tatsächlich ausgeführte Mac-Providerfälle prüfen Phrasen, Linkarten, Pfade und Ziele; die Unicode-Zuordnung berücksichtigt auch ß/SS, finales Sigma und Ligaturen.

### Behoben

- Gliederung, aktuelle Zeile und Sprungursprung verwenden in geteilten Linux-Quellansichten den aktiven Editor. Rücksprünge erhalten dessen Auswahl und verändern die unabhängige Auswahl der anderen Teilansicht nicht.
- Die Zielsprungerkennung liest native Mausereignisse vor den Kindgesten mit den eingestellten GTK-Zeit- und Abstandsgrenzen. Dadurch bleibt sie unabhängig vom durch die Ziehauswahl zurückgesetzten Gestenzähler; normales Alt-Ziehen funktioniert weiter.

## [v1.204.0] — 2026-11-08

### Geändert

- Die Linux-Rich-Gliederung verwendet dasselbe kompakte Popup und dieselben drei Verlaufsknöpfe wie die Quellansicht. Überschriften aktualisieren sich automatisch aus dem angenommenen Markdown; der aktuelle Eintrag folgt der tatsächlichen Rich-Auswahl. Filter, Seitenwechsel und separates Gliederungsfenster entfallen.
- Quell- und Rich-Gliederung teilen den Sprungverlauf. Überschriften werden direkt im Rich-Inhalt ausgewählt und sichtbar gescrollt. Ein gespeichertes Ziel mitten im Quelltext wechselt über die reguläre, geprüfte Synchronisation zurück zur Quellansicht. Texteingaben, ein anderer Tab oder eine ersetzte Rich-Sitzung sperren veraltete Antworten; Navigation erzeugt keine Textänderung.

## [v1.203.0] — 2026-11-08

### Geändert

- Die Linux-Quellansicht zeigt die kompakte Dokumentgliederung mit Zurück, Vorwärts und Listenknopf. Das 320 × 340 Pixel große Popup folgt dem Mac mit eingerückten Markdown-Überschriften, 4D-Funktionen, Methodeneintrag und aktueller Position. Änderungen aktualisieren die Liste automatisch; Filter, Seitenwechsel und separate Sprungknöpfe entfallen.
- Gliederungssprünge teilen einen auf 100 Positionen begrenzten Verlauf über offene Dokumente. Unveränderte Ziele behalten ihre Auswahl, verschobene Überschriften werden nur eindeutig wiedergefunden. Geschlossene Dokumente, umbenannte oder mehrdeutige Ziele werden ausdrücklich abgewiesen. Sprünge erzeugen keine Textänderung und keinen Undo-Schritt.
- Die begrenzte Analyse und Sprungprüfung laufen abbrechbar im Hintergrund. Auch weitere Änderungen in einem bereits ungespeicherten Dokument aktualisieren die Gliederung mit der richtigen Revision.

## [v1.202.0] — 2026-11-08

### Behoben

- Während einer laufenden Linux-Ordner- oder Projektsuche bleiben Quellenliste, Datei-Set, Dateitypen und Ausschlüsse bedienbar. Eine neue Auswahl verwirft die alte Treffergrundlage und startet nach dem Abbruch mit aktuellen Eingaben; ein geöffnetes Quellenmenü wird vom Suchlauf nicht mehr deaktiviert.
- Reine Suchläufe lassen sich durch Schließen ihres Fensters oder des Besitzers abbrechen. Verspätete Antworten erreichen keine neue Suchansicht. Anwenden, Rücknahme, Textabläufe und ausstehende Einstellungsänderungen behalten ihre Schließsperren.

## [v1.201.0] — 2026-11-08

### Geändert

- Die Linux-Suche bietet die direkte Vorlagenauswahl des Macs mit Kategorien, frisch gelesenen eigenen Vorlagen, gekürztem Namen und separatem Verwaltungsknopf. Die Auswahl übernimmt einen vorhandenen Ersetzungsvorschlag und aktiviert RegEx; Bereich und übrige Optionen bleiben erhalten. Eine zwischenzeitliche Formularänderung sperrt die verzögerte Übernahme. „Keine“ löst nur die Zuordnung.
- Suchfelder und leere Trefferlisten erklären fehlende Eingaben, kurze Ordnersuchen und abgeschlossene Suchläufe ohne Treffer. Zusätzliche Ordnerausschlüsse stehen im Dateitypmenü. Hinweise für geöffnete Dokumente sind am bereits vorhandenen Bereichsknopf erreichbar.

## [v1.200.0] — 2026-11-08

### Hinzugefügt

- Die Linux-Ordnersuche bietet die Quellenliste der Mac-Version: mehrere Ordner hinzufügen, zum Durchsuchen ankreuzen und aus der Liste entfernen. Ab acht Einträgen scrollt die Liste in begrenzter Höhe. Ordner und Dateitypwahl bleiben über Neustarts erhalten; beide Filterzustände überspringen weiterhin Binärdateien.
- Die Projektsuche bietet gespeicherte Datei-Sets, Anlegen/Löschen, Dateitypwahl und projektbezogene Ausschlüsse. Sets enthalten projekt-relative Dateien oder Ordner; „.“ umfasst das Projekt. Leere, absolute oder nach außen führende Bereiche werden abgewiesen. Der Scanner begrenzt den Lauf vor dem Lesen auf diese Auswahl. DerivedData bleibt immer ausgeschlossen.
- Die private Ablage führt unabhängige Änderungen mehrerer Fenster zusammen. Lesefehler oder ungültige Daten überschreiben keinen vorhandenen Stand. Schließen wartet auch auf noch ausstehende Einstellungsänderungen.

### Geändert

- Suchoptionen und Projektkopf umbrechen anhand der tatsächlichen Breite vollständiger Bedienelementgruppen. Beschriftungen stehen in schmalen Projektfenstern in der Formularspalte; breite Fenster verwenden kompakte Beschriftungen. Der Datei-Set-Dialog folgt der 440-Pixel-Maske des Macs und erhält Eingaben bei ungültigen Pfaden oder fehlgeschlagenem Speichern.
- Strg+F und der sichtbare Sucheinstieg übernehmen beim frischen Öffnen eine mehrzeilige Auswahl. Eine bereits sichtbare befüllte Suche bleibt erhalten. „Nur in Auswahl“ erscheint im Datei-Bereich, ist ohne Auswahl deaktiviert und behält den eingefrorenen Bereich beim Wechsel zu Geöffnet und zurück. Entfernen des Sterns setzt „∗ wörtlich“ zurück.
- Ordner- und Projekttreffer nennen den Dateinamen in Kopf und Detail. Der vollständige Pfad bleibt im Tooltip und in der vollständigen Freigabeansicht erhalten; Sprünge und Übernahmen verwenden weiterhin die geprüfte Dateiidentität.

## [v1.199.0] — 2026-11-07

### Geändert

- Die Linux-Dateisuche friert beim Einschalten von „Nur in Auswahl“ den zusammenhängenden Bereich am konkreten Dokument ein. Trefferklicks und Navigation wählen den tatsächlichen Treffer im Quelltext aus, ohne die Suchgrundlage oder Freigaben zu verschieben. Native Textmarken führen die Bereichsgrenzen bei kürzeren und längeren Ersetzungen mit; ein anderer Tab erhält diesen Bereich nicht.
- Datei und Geöffnet zeigen unter den Eingaben dieselbe kompakte Vorschau freigegebener Zeilen wie auf dem Mac. Sichtbar sind höchstens drei geänderte Zeilen des aktiven Dokuments und die Anzahl weiterer Zeilen. Gleichnamige Tabs bleiben durch ihre Dokumentidentität getrennt. Neue Eingaben, fehlende Freigaben und wirkungslose Ersetzungen blenden die Vorschau aus; alle Änderungen stehen weiterhin in „Freigaben prüfen“.
- Die Zeilenberechnung läuft begrenzt und abbrechbar im Hintergrund. Eine veraltete Antwort kann keinen neueren Vorschauzustand überdecken. Die kompakte Ansicht erteilt keine zusätzliche Schreibfreigabe.

## [v1.198.0] — 2026-11-07

### Hinzugefügt

- Die Linux-Trefferzeile bietet „Gruppe definieren“ und „Gruppe löschen“. Markierter Text wird wie auf dem Mac an RegEx-Bausteingrenzen gruppiert; vorhandene Gruppen werden erkannt. Die Ersetzungsreferenzen werden gleichbedeutend umnummeriert. Rückverweise, verwendete Gruppen, Quantifizierer, riskante Alternativen und veränderliche Inline-Flag-Grenzen verhindern unsichere Änderungen.
- Die Gruppenbearbeitung verwendet dieselbe gepinnte Tree-sitter-Runtime und Regex-Grammatik wie die Mac-Version. Syntaxinformationen bleiben an das konkrete Muster gebunden; Analyse und Umschreibung laufen mit Abbruch und Budget im Hintergrund.
- Alle Suchbereiche bieten den RegEx-Element-Picker und den Suchverlauf am Suchfeld. Elementwahl verwendet die Einfügemarke und aktiviert den RegEx-Modus. Ein Verlaufseintrag füllt beide sichtbaren Felder und fokussiert das richtige Suchfenster.

### Geändert

- Capture-Pillen entstehen direkt aus dem Muster, auch ohne Treffer, und stehen in allen Suchbereichen am Ersetzungsfeld. Die horizontale Liste baut nur die sichtbaren Knöpfe auf; auch Gruppen nach Nummer 30 lassen sich anklicken und ziehen. Nummern und Gruppenbeiträge verwenden dieselbe Farbreihe wie auf dem Mac. Der Treffertext färbt verschachtelte Gruppen nach ihrer tatsächlichen Rangfolge, ohne pro Gruppe ein eigenes Darstellungsobjekt anzulegen.
- Optionsblöcke passen nebeneinander in breite Fenster und umbrechen gemeinsam bei wenig Platz. „Nur in Auswahl“ bleibt außerhalb der Dateisuche sichtbar deaktiviert. „∗ wörtlich“ ist nur bei einem Stern außerhalb des RegEx-Modus aktivierbar. Die RegEx-Eingabe färbt ihre Bausteine.
- Linux-Pakete binden die Syntaxquellen und deren vollständige Lizenztexte an das Laufzeitmanifest. Paketprüfung und Updateinstallation verlangen diese Angaben für neue Versionen.

### Behoben

- Ein nativer Pillenklick blockiert den folgenden Drag derselben Pille unter GTK nicht mehr. Die permanente Capture-Liste bleibt auch nach einer unmittelbar folgenden Suche mit kürzerer Ersetzung stabil.
- Alt+H gehört im Datei-Bereich zum sichtbaren Suchfenster. Der Verlauf anderer Bereiche gibt den Fokus an deren sichtbares Suchfeld zurück.

## [v1.197.0] — 2026-11-07

### Geändert

- Die Linux-Suchmaske bietet wie auf dem Mac Voriger/Nächster, „Aus Beispiel…“, Ersetzen und Freigaben prüfen. „Suchen“ erscheint im Ordner- und Projektbereich. Return navigiert in Datei/Geöffnet zum nächsten Treffer; Strg+G und Umschalt+Strg+G wechseln Treffer, Strg+Return öffnet die Freigaben.
- „Ersetzen“ ändert ausschließlich den aktiven Treffer in Datei oder geöffneten Dokumenten, ohne eine Sammelfreigabe zu benötigen. Danach wird die Suche neu berechnet und der nächste verbleibende Treffer gewählt. Jeder wirksame Ersatz hat einen eigenen nativen Rückgängig-Schritt; wirkungslose Ersetzungen erzeugen keinen.
- Einzelersetzungen prüfen vor der Übernahme Suchgrundlage, Dokumentidentität, Quelle, Revision, Auswahlbindung und Fensterzuordnung erneut. Geänderte Eingaben und zwischenzeitliche fremde Fenster verwerfen verspätete Antworten. Textgrenzen gelten auch für das einzelne Ergebnis.

### Behoben

- Strg+F erneuert eine durch einen fremden Fensterwechsel veraltete Dateisuche. Unverändert gültige Freigaben bleiben beim bloßen Fokussieren erhalten.

## [v1.196.0] — 2026-11-07

### Geändert

- Linux-Suchmasken verwenden kompaktere Eingabefelder, Optionszeilen, Trefferlisten und Detailabstände. Die Dateisuche behält die Mac-Ausgangsgröße von 520 × 485 logischen Pixeln; offene Dokumente, Ordner und Projekte verwenden ebenfalls die schmale gemeinsame Maske. Felder und Trefferliste wachsen mit breiteren Fenstern.
- „Suchen und Ersetzen vertauschen“ steht direkt am Ersetzungsfeld in allen Suchbereichen. Der Knopf vertauscht ausschließlich die Eingaben und lässt die Live-Suche eine neue Grundlage ermitteln.
- Doppelte normale Trefferzahlen und interne Vorbereitungshinweise beanspruchen keine zusätzliche Statuszeile. Fehler, ausgelassene Quellen und Hinweise zu übernommenen Änderungen bleiben sichtbar.
- Capture-Pillen der Dateisuche stehen direkt am Ersetzungsfeld und lassen sich anklicken oder ziehen. Das Feld verwendet den nativen GTK-Text-Drop. Treffertexte unterscheiden den eigentlichen Treffer von seinem schwächer dargestellten Zeilenkontext.

### Behoben

- Nach einem Capture-Drag bleibt auch eine unmittelbare Folgesuche mit kürzerer Ersetzung stabil. Ein von GTK zurückgelassener Drop-Einfügemarker wird beim Abschluss entfernt.
- Die erste Trefferansicht zeigt wieder den Dateikopf. Der Detailkasten behält eine einzelne kompakte Zeile; lange oder mehrzeilige Treffer bleiben vollständig enthalten und scrollbar.

## [v1.195.0] — 2026-11-07

### Geändert

- Linux-Suchfenster aktualisieren Treffer beim Tippen und bei Optionswechseln automatisch: Datei und geöffnete Dokumente nach 120 ms, Ordner und Projekte nach 420 ms. Alte Vorschauen und Freigaben werden sofort ungültig. Ordnersuchen starten ab drei sichtbaren Zeichen; kürzere Muster lassen sich mit „Suchen“ oder Return ausführen.
- Ctrl+F verwendet den aktiven Suchbereich und fokussiert dessen bestehendes Fenster. Ordnerpfad, Ausschlüsse und Textformatwahl bleiben beim Wiederöffnen im selben Editorfenster erhalten; Projektangaben gelten nur für das zugehörige Projekt. Schließen beendet Suchaufträge und entfernt deren Quellmarkierungen.

### Behoben

- Projektsprünge erhalten einen eigenen laufenden Prüfauftrag für die Projektwurzel. Die Prüfung bleibt dadurch auch nach Abschluss des vorherigen Suchauftrags vor und nach dem Dateilesen aktiv.

## [v1.194.0] — 2026-11-07

### Geändert

- Trefferklicks, Vor-/Zurück und Pfeiltasten in der Linux-Trefferliste springen zur geprüften Quelle. Die Quelldarstellung markiert bis zu 2.000 Treffer und zusätzlich den aktiven Treffer. Treffer mit Länge null erhalten eine sichtbare Markierung an der Einfügestelle.
- Eine Suche innerhalb der Auswahl behält ihre Grundlage: Suchsprünge scrollen die Quellansicht und ändern weder Auswahl noch Text, Änderungsstatus oder Undo. Neue Suchdaten entfernen alte Hervorhebungen.
- Geöffnete Tabs werden über ihre Dokumentidentität zugeordnet, auch bei gleichen Namen. Ordner- und Projekttreffer öffnen die tatsächlich durchsuchten Textdaten erst bei einem bewussten Sprung. Passende offene Dateien werden wiederverwendet; abweichende oder gesperrte Puffer bleiben erhalten. Die ursprüngliche Dateibindung und der vollständige Text werden vor dem Sprung erneut geprüft. Geänderte Eingaben, Dateiquellen und Fensterzuordnungen verwerfen verspätete Antworten.

### Behoben

- Die Darstellungsoptionen bleiben auch außerhalb des Markdownformats rechts in der Quelltextleiste ausgerichtet.

## [v1.193.0] — 2026-11-07

### Geändert

- Die Markdown-Quelltextleiste unter Linux bietet dieselben 15 Befehle in derselben Reihenfolge wie auf dem Mac: Inlineformatierung, harter Umbruch, drei Überschriftenstufen, normaler Absatz, drei Listenarten, Zitat, Link und Tabelle. Die Leiste scrollt bei wenig Platz horizontal. Die vorhandene Gliederung steht direkt links davon.
- Zeilenbefehle erhalten Einrückungen, bestehende Aufgabenhäkchen und Dokument-Zeilenenden. Berechnung und Ausgabeprüfung laufen im Hintergrund; geänderte Quelle, Auswahl oder Fensterzuordnung verwirft die Antwort. Jeder übernommene Befehl ist ein einzelner nativer Undo-Schritt.
- Quelltext-Tabellen erhalten eine wählbare Spaltenzahl von 1 bis 50 und eine optionale beschriftete Kopfzeile. Ohne Eingabe gelten drei Spalten und Kopfzeile wie auf dem Mac. Im Rich-Editor verwendet derselbe Dialog die dortige Mac-Tabellenstruktur.
- Die Rich-Leiste ordnet Link und Tabelle direkt nach dem Zitat an. Rückgängig, Wiederholen, Zwischenablage, Bilder, Tabellenbearbeitung und Verwerfen bleiben im Mehr-Menü erreichbar.

## [v1.192.0] — 2026-11-07

### Geändert

- Linux-Suchen in Dateien, offenen Tabs, Ordnern und Projekten beginnen wie auf dem Mac ohne freigegebene Treffer. Einzelne Checkboxen oder „Alle“ wählen die gewünschten Ersetzungen; ohne Auswahl bleiben Freigabevorschau und Anwenden gesperrt. Neue Suchen übernehmen keine früheren Freigaben. Textabläufe behalten ihre getrennte Vorschau.
- Die sichtbare Titelleiste und der Fenstertitel für Fenstermanager und Bedienungshilfen stimmen auch in den Suchbereichen überein.

### Behoben

- Das wiederholte Setzen einer unveränderten Trefferfreigabe baut die vollständige Vorschau nicht erneut auf.

## [v1.191.0] — 2026-11-07

### Geändert

- Linux-Suchfenster trennen die gruppierte Trefferliste mit einzelnen Freigaben, Trefferwechsel und Detailbereich von der vollständigen Freigabevorschau. Die Vorschau zeigt ausgerichtete Vorher-/Nachher-Zeilen mit farbigen Änderungen und Navigation zwischen Unterschieden. Unsichtbare Unicode- oder Zeilenendänderungen erhalten automatisch eine exakte Escape-Darstellung. Überschreitet nur die Zeilenzuordnung ihr Rechenbudget, bleiben beide vollständigen Texte mit sichtbarem Hinweis prüfbar. Berechnung und Darstellung sind abbrechbar; eine unvollständige Vorschau bleibt gesperrt.
- Treffer lassen sich wie auf dem Mac mit wählbarem Trennzeichen, Quoting, kanonischer Duplikatentfernung und optionaler Ersetzung in ein neues ungesichertes Dokument oder die Zwischenablage extrahieren. Die Ausgabe ist auf 16 MiB begrenzt.
- Rich-Markdown verwendet eine kompakte Symbolleiste. Die Fußzeile zählt den synchronisierten vollständigen Markdown-Quelltext; eine alte Quelltextauswahl beeinflusst sie nicht. Ctrl+F sucht im formatierten Text, Ctrl+G wechselt Treffer. Die vollständige Quelltextsuche bleibt über die Suchleiste erreichbar.
- Home und Projektwechsel prüfen alle bisherigen Tabs über den gemeinsamen Speichern-/Verwerfen-/Abbrechen-Ablauf. Abbrechen erhält sämtliche Dokumente und das Projekt; ein abgeschlossener Wechsel beginnt mit einem fokussierten leeren Tab und entwertet alte Projektaufträge.
- Suchvorlagen verwenden eine zweispaltige Bibliothek; die Beispieltransformation zeigt die kompakte Quell-/Zielmaske. Werkzeugfenster besitzen gemeinsame kompakte Titelleisten und Bedienelemente. Weitere optische Angleichung bleibt in der Roadmap erfasst.

### Behoben

- Verschachtelte Such-/Freigabefenster werden dem richtigen Editor zugeordnet. Ein Wechsel zu einem unabhängigen Fenster entwertet die ursprüngliche Übernahmefreigabe. Die GTK-Elternfenster bleiben bis zum vollständigen Aufräumen ihrer Kindfenster erhalten.
- Werkzeugbefehle schließen ihre übergeordneten Menüs; der erste Klick in einem neu geöffneten Dialog wird nicht mehr von einem alten Menü abgefangen.

## [v1.190.0] — 2026-11-07

### Geändert

- Das Linux-Hauptfenster folgt der Mac-Aufteilung mit kompakter Titelleiste und Tabs, integriertem Projektbaum, freier Editorfläche und unterer Statusleiste. Große Schaltflächenreihen und die dauerhaft eingebaute Suchfläche entfallen. Das Fastra-Menü, Editoroptionen und Sitzungssicherung bleiben erreichbar.
- Der leere Starttab zeigt die Wortmarke mit derselben gebündelten Sora-Schrift wie die Mac-Version, Datei-/Ordneraktionen und zuletzt benutzte Projekte. Beim Öffnen einer Datei wird ausschließlich ein unberührter leerer Tab wiederverwendet.
- Suche und Ersetzung öffnen sich in einem eigenen Fenster. Datei-, Tab-, Ordner- und Projektbereiche verwenden denselben kompakten Formularkopf; vollständige Vorschau, einzelne Freigaben und die bestehende Übernahmeprüfung bleiben erhalten.
- Die Statuszahlen verwenden sichtbare Unicode-Zeichen, Wörter und logische Zeilen wie die Mac-Version; bei markiertem Text gelten sie der Auswahl. Große Texte werden ohne blockierende Zählung auf dem UI-Thread verarbeitet.
- Helle und dunkle Editorfarben, Symbole und Abstände orientieren sich an der Mac-Version. Gespeicherte Dateien lassen sich weiterhin am Tab-Dateigriff ziehen. Die Hex-Aktion öffnet gespeicherte Bytes in einem eigenen Tab, damit ungesicherter Quelltext erhalten bleibt.

### Behoben

- Beim Wiederöffnen einer Suchvorschau wird deren Darstellung wieder aufgebaut. Die Fokusprüfung erkennt das tatsächlich aktive App-Fenster auch beim Wechsel ins eigene Suchfenster. Bestehende Bindungen an Quelltab, Revision, Editorbereich und Trefferfreigaben bleiben unverändert.

## [v1.189.0] — 2026-11-07

### Hinzugefügt

- Linux-Benutzerinstallationen können täglich automatisch oder über „Updates …“ nach stabilen GitHub-Releases suchen. Eine neue Linux-Fassung wird erst nach sichtbarer Freigabe heruntergeladen und installiert. GitHubs SHA256, Paketversion und das vollständige Laufzeitmanifest werden vor dem atomaren Versionswechsel geprüft; die vorherige Version bleibt erhalten.
- Die laufende Sitzung wird beim Update nicht neu gestartet. Ungesicherte Dokumente bleiben geöffnet; die neue Fassung gilt nach regulärem Beenden und erneutem Start. Automatische Prüfungen lassen sich im Updatefenster abschalten. Quellbuilds, Systempakete und der optionale Toolkitkanal behalten ihren eigenen Installationsweg.

## [v1.188.1] — 2026-11-07

### Behoben

- Die zweite Linux-Quellansicht registriert den Klickhandler zur Markdown-Vorschau nur einmal.
- Beim Ziehen gespeicherter Dateien entfällt eine doppelte Pfadprüfung.

## [v1.188.0] — 2026-11-06

### Hinzugefügt

- Gespeicherte Linux-Tabs bieten einen eigenen Dateigriff zum Ziehen in andere Anwendungen. Übergeben wird die vorhandene Datei mit ihrem letzten gespeicherten Stand; ungesicherte Puffer werden nicht exportiert. Das gilt auch für Bild-, PDF-, Hex- und Abschnittsansichten.
- Im Linux-Markdown-Quellmodus stehen Fett, Kursiv, Markierung und Inlinecode für die aktive Teilansicht bereit. Die Befehle entfernen vorhandene Marker oder ergänzen ein Paar; Unicode, Nachbartext und die unabhängige Auswahl der anderen Ansicht bleiben erhalten.
- Der passende optionale Laufzeitkandidat prüft die angebundenen nativen Delete-, Backspace-, SmartBackspace- und Join-Pläne vor History und Auswahländerung. Gewöhnlicher linearer Return mit eingebauter automatischer Einrückung wird ebenfalls vollständig vorgeprüft und als ein Rücknahmeschritt ausgeführt. Allgemeine IME-Komposition, eigene Indenter und weitere native Mehrschrittaktionen bleiben eigene offene Grenzen.

### Behoben

- Die private GTK-Laufzeit aktualisiert Zeilenmetadaten vor ihrer Byteberechnung. Dadurch bleibt die native Größenprüfung auch nach Auswahlersatz und Undo korrekt.
- Linux-Quellansichten verwenden auch unter Desktopthemes ohne Monospace-Regel eine gleich breite Schrift. Feste Umbruchspalten, Folgezeileneinzug und Seitenlinie richten sich dadurch nach den tatsächlichen Quellzeichen.
- Neue Markdown-Inlinebefehle bleiben nach Undo/Redo getrennte Rücknahmeschritte; eine abgewiesene Änderung erhält vorhandenes Redo. Der passende private GTK-Kandidat korrigiert zusätzlich die allgemeine After-Redo-Gruppengrenze und erhält echte Rücknahmeschritte bei begrenzter Historie.

## [v1.187.0] — 2026-11-06

- Ein gesonderter optionaler Linux-Laufzeitkandidat verbindet gepinnte GTK-/Pango-Bibliotheken mit getrennten Hostwerkzeugen und eigenen CLI-Zielen. Systempakete bleiben Standard.
- Der optionale Pfad prüft finale native Textcommits vor Auswahländerung und Rücknahmehistorie; allgemeine IME-Komposition und weitere native Mehrschrittaktionen bleiben ausdrücklich offen.

### Hinzugefügt

- Die Linux-Vorschau und Rich-Ansicht erkennen automatische HTTP(S)-, www- und Mail-Links mit dem bereits auf dem Mac verwendeten cmark-GFM. Geprüfte Quellmetadaten erhalten die ursprünglichen Bereiche bei Entities, Escapes, Tabellen und Fußnoten. Formelsyntax innerhalb einer URL bleibt wörtlicher URL-Inhalt.
- Linux-Formatprofile speichern Umbruchziel und Folgezeileneinzug. Feste Spalte, Seitenlinie und Einzug sind an einen ausdrücklich passenden nativen Laufzeitpfad gebunden; mit Systembibliotheken bleibt der bisherige Fensterumbruch aktiv.
- Externe Vorschau-Links verwenden im optionalen Laufzeitpfad das Desktopportal; veraltete oder abgebrochene Aufträge öffnen kein neues Ziel. Das verhindert die Weitergabe privater Toolkit-Umgebungswerte an den Browser.
- Rich-Markdown erlaubt Mailto-Links auch im vorhandenen Linkdialog. Externe Links werden dort weiterhin nicht geöffnet; Steuerzeichen in Linkzielen werden abgewiesen.

### Behoben

- Der neue GFM-Quellkartenpfad verarbeitet aufeinanderfolgende Mailadressen linear und berücksichtigt Kartenarbeit bei Budget und Abbruch. Eine abgebrochene Berechnung übernimmt keine Teilergebnisse.

## [v1.186.2] — 2026-11-06

### Behoben

- Linux stellt für beide Quellansichten, Such- und Ersetzungsfeld sowie Vorher-/Nachher-Vorschau eindeutige zugängliche Namen in Deutsch und Englisch bereit. Suchmodus und Suchbereich ergänzen den gewählten Wert um eine zugängliche Beschreibung.

## [v1.186.1] — 2026-11-06

### Behoben

- Linux-Quellansichten übernehmen beim Start und bei Themewechseln das tatsächliche helle oder dunkle Fensterprofil. Das gilt auch für dunkle Desktopthemen ohne gesetzte Dunkelpräferenz und für beide geteilten Ansichten; Text und Rücknahme bleiben erhalten.

## [v1.186.0] — 2026-11-06

### Hinzugefügt

- Das Linux-Projektfenster und das Kontextmenü gespeicherter Dokumenttabs bieten „Im Dateimanager zeigen“. Der asynchrone Desktopaufruf erhält rohe Dateipfade; Fehler werden sichtbar erklärt.

### Geändert

- Die sichtbaren Linux-Sortierbefehle und gespeicherten Abläufe verwenden eine stabile, numerische ICU-Sortierung nach der angezeigten Textlocale. Gleiche Schlüssel behalten ihre Reihenfolge, kanonisch gleiche Schreibweisen bleiben unverändert. Die Reihenfolge ist ausdrücklich kein Finder-Paritätsversprechen; die bisherigen deterministischen Root-APIs bleiben erhalten.
- Versionsdatum und Changelog stimmen wieder überein.

## [v1.185.0] — 2026-11-06

### Behoben

- Groß- und Kleinschreibung im Linux-Textmenü verwenden die ausdrücklich erfasste Text-Systemlocale. Türkische, aserbaidschanische, litauische und griechische Regeln gelten für den vollständig ausgewählten Teilstring.
- Einzel-, Mehrtab- und Dateiabläufe binden Groß-/Kleinschreibung an dieselbe sichtbare Locale in Schritt- und Endvorschau. Ein Localewechsel verhindert die Übernahme einer alten Berechnung; das bestehende JSON-Format bleibt erhalten.

## [v1.184.0] — 2026-11-06

### Hinzugefügt

- Geteilte Linux-Quellansichten besitzen unabhängige native Auswahlen und Carets. Textbefehle, Navigation, Optionen, Paste und Vorschau verwenden die tatsächlich zuletzt benutzte Quellansicht; Änderungen und native Rücknahme bleiben dokumentweit synchron.

### Behoben

- Reine Caretbewegungen erhalten eine gültige Ganzdatei-Suchvorschau. Die Suche in der Auswahl bleibt streng an ihre Auswahl gebunden.
- PRIMARY bleibt bei Fokuswechseln und fremden Anbietern unverändert. Das Aufheben einer eigenen Auswahl gibt ausschließlich deren noch aktuelles eigenes Angebot frei, wie im nativen GTK-Verhalten.

## [v1.183.0] — 2026-11-06

### Hinzugefügt

- Die Linux-Markdown-Vorschau übernimmt die enge HTML-Positivliste der Mac-Version einschließlich lokaler Rasterbilder, Tabellen und aufklappbarer Details. Interne Quellpositionen und Codekopierziele bleiben ausschließlich an vertrauenswürdige Renderabschnitte gebunden.
- Ausdrücklich aktivierte HTTP-, HTTPS- und Mailto-Links öffnen den jeweiligen Systemhandler. Automatische Navigation, andere Protokolle und Netzbilder bleiben gesperrt; die Vorschau selbst bleibt auf ihrer lokalen Seite.

## [v1.182.0] — 2026-11-06

### Hinzugefügt

- Linux liefert `fastra-diff` mit dem vorhandenen externen Vergleichsvertrag. Eigene schreibgeschützte Fenster, ausdrücklicher Fokuswunsch, Labels, Fristen und wiederholbare Auftragsannahme verwenden den lokalen Sitzungsbus. Build, DEB/TAR/ZIP und Benutzerinstallation enthalten den Helfer.
- Ein eigener Linux-Prüfeinstieg kontrolliert den realen Helfer in privaten Xvfb-/D-Bus-Sitzungen einschließlich gleichzeitiger Kaltstarts und unveränderter Eingaben.

### Behoben

- Lange normale Quelltextpaste scrollt den weiterhin gültigen tatsächlichen Editor zum Caret. Neuere Auswahl-, Tab- oder Fokusänderungen verhindern einen veralteten Scroll; Quelle und native Rücknahme bleiben erhalten.
- Die Benutzerinstallation erhält ältere Pakete ohne Vergleichshelfer. Upgrade, Rückwechsel und Fehler-Rollback behandeln ausschließlich eigene Launcher.

## [v1.181.0] — 2026-11-06

### Hinzugefügt

- Linux bietet Git-Pull mit ausdrücklichem Fetch, vollständiger Vorschau, eigener Freigabe und den nativen Strategien FF-only, Merge oder Rebase. Ein abschließender Bericht zeigt den tatsächlichen Git-Zustand auch nach Abbruch oder Fehlern; laufende Dateipublikationen und Schließen bleiben geschützt.
- Eine native Seitenlinie mit Spalte 20 bis 500 lässt sich in den Editoroptionen für alle Fenster und beide Teilansichten einstellen. Sichtbarkeit und Spalte bleiben nach Neustarts erhalten; ausstehende Speicherungen halten Schließen sichtbar an.

### Behoben

- Normale Quelltextpaste über Tastatur, Kontextmenü und Mittelklick einschließlich Zeilennummernleiste prüft das vollständige Ergebnis vor der ersten Änderung. Überlange Zeilen, nicht darstellbare NUL-Daten und überschrittene Gesamtgrenzen erhalten Quelle, Auswahl und Undo statt einer Teilübernahme.
- Fehler beim Lesen der Git-Konfiguration geben keine rohen Configwerte mehr aus. Der gemeinsame Schutz gilt für Commit, Branchwechsel und Pull und erhält die erfolgreichen Prüfbindungen.
- Die tatsächlich eingeblendete Linux-Hilfe beschreibt auch die Zeilenendenwahl, Optionsfokus und Rich-Formeln.

## [v1.180.0] — 2026-11-06

### Hinzugefügt

- Die Linux-Rich-Ansicht rendert Inline- und Blockformeln mit lokalem KaTeX. Der umgebende Absatz, Listen und Tabellen bleiben bearbeitbar; die geschützte Formel selbst wird im Quelltext geändert.
- Kopieren, Ausschneiden und Einfügen zwischen Rich-Ansichten erhalten die ursprüngliche Formelsyntax über das eigene Markdown-Clipboardformat. Allgemeine HTML-Kopie enthält MathML; Klartext folgt dem sichtbaren Text.

### Behoben

- Geschützte verschachtelte Formelquellen behalten Tabellen-Pipes sowie ihre ursprünglichen äußeren Display-Zeilenumbrüche auch nach Änderungen des Nachbartextes. LF, CRLF und CR sowie BOM bleiben beim Speichern erhalten.

## [v1.179.0] — 2026-11-06

### Hinzugefügt

- Linux bietet eine ausdrückliche Wahl zwischen LF, CRLF und CR. Die Wahl wird erst beim Speichern umgesetzt, bleibt bei Abbruch und Fehlern erhalten und wird in der Sitzungswiederherstellung berücksichtigt. Ohne ausdrückliche Wahl bleiben gemischte Zeilenenden unverändert.
- Speichern unter zeigt die gewählte Zeilenendenkonvertierung vollständig in der Zielvorschau. Kodierung und BOM bleiben erhalten; beim Speichern am bisherigen Ort ist die Textkonvertierung in einem Schritt rücknehmbar.

### Behoben

- Die Linux-Editoroptionen erhalten die vorherige Quelltextauswahl und ihren Fokus, solange das Dokument und die Benutzerinteraktion unverändert sind. Spätere Auswahländerungen werden nicht durch alte Dialogzustände überschrieben.
- Speichern und anschließendes Schließen binden die Zeilenendenkonvertierung an den tatsächlich gesicherten Stand. Ausstehende Formatwahlen bleiben auch nach Text-Undo ungesichert; Rich-Eingaben bleiben bis zur bestätigten Speicherung geschützt.

## [v1.178.0] — 2026-11-06

### Hinzugefügt

- Linux-Rechtecke lassen sich als Klartext kopieren und ausschneiden sowie per Ctrl+Shift+Pfeiltasten über logische Zeilen erweitern. Normales Einfügen und profilgerechte Spaltenpaste sind getrennte Aktionen; zusätzliche Clipboardzeilen setzen sich bis hinter das Dateiende fort.
- Linux speichert unabhängige Tab-/Einrückungsbreiten, Tabs/Leerzeichen und Fensterumbruch pro Syntaxformat. Neue Tabs und Prozessneustarts übernehmen die Profile; unvollständige Speicherungen halten normales Schließen und Beenden sichtbar an.
- „Andere Tabs schließen“ fragt alle betroffenen ungesicherten Dokumente ab, bevor gemeinsam geschlossen wird. Spätes Abbrechen erhält den vollständigen Tabbestand; laufende und überholte Änderungen bleiben geschützt.
- Die Linux-Markdown-Vorschau stellt Inline- und Blockformeln mit KaTeX dar. Nicht unterstützte Formeln erhalten einen sichtbaren Quellhinweis.

### Behoben

- Markdown-Vorschau, Rich-Quellbereiche, Codekopie und Bildreferenzen verwenden eine gemeinsame Parseransicht für LF, CRLF und CR, ohne originale Quellpositionen zu verlieren. Bildziele und globale Referenzen bleiben auch neben Formeln wörtlich erhalten.
- Neue Rechteck-Einfügeaufträge entwerten ältere Zwischenablageantworten. Vollständige Ergebniszeilen einschließlich bestehender Zeichen und Auffüllung werden vor jeder Änderung auf die Editorgrenzen geprüft.

## [v1.177.0] — 2026-11-05

### Behoben

- Linux-Rechteckauswahlen und Spaltenpaste verwenden die eingestellte Tabbreite statt stets vier Spalten. Eine geänderte Tabbreite beendet die alte Ziehgeste und entwertet die vorherige Rechteckbasis, ohne Text oder Rücknahme zu ändern.
- Die Stage-/Unstage- und Branch-Erstellen-Dialoge verweisen auf die vorhandenen Commit- und Branchwechselansichten. Ein veralteter deaktivierter Commit-Platzhalter entfällt.

## [v1.176.0] — 2026-11-05

### Hinzugefügt

- Linux verbindet Quelltext und Markdown-Vorschau per Klick in beide Richtungen. Quellpositionen bleiben an das aktuelle Dokument und dessen Revision gebunden; verdeckte Zielbereiche werden geöffnet.
- Codeblöcke der Linux-Markdown-Vorschau besitzen einen per Maus und Tastatur erreichbaren Kopierknopf. Er kopiert den vollständig dargestellten Code als Klartext und entfernt ältere HTML-/RTF-Clipboardformate.

### Behoben

- Die Linux-Fensterhöhe wächst beim Wechsel von schmaler zu breiter Darstellung nicht mehr durch die ungebundene Größenmessung der Sitzungsknöpfe.
- Allgemeines Kopieren aus der Markdown-Vorschau entfernt interne Positions-/Codeattribute und Kopiercontrols ohne Textverlust. Druck zeigt keine Codekopierknöpfe.

## [v1.175.0] — 2026-11-05

### Hinzugefügt

- Linux zeigt ansonsten leere Markdown-Zeilen mit mindestens zwei normalen Leerzeichen als sichtbare Zeilen, auch in Listen und Zitaten. Bestehende Parserstruktur, Originalzeilen und unveränderte Quellblöcke bleiben erhalten.

### Behoben

- Rich-Markdown erhält Link- und Bildreferenzen auf Definitionen außerhalb des bearbeiteten Blocks, auch zusammen mit Textmarkierungen.
- Kopieren sichtbarer Leerzeilen übernimmt normale Umbrüche ohne interne Quellpositionsattribute. Eingetippter Text bleibt beim Kopieren und Ausschneiden erhalten; ein Listenrundlauf erzeugt keine zusätzliche sichtbare Leerzeile.
- Der Linux-Fenstertestrunner isoliert das Home-Verzeichnis und entfernt auch geerbte Bild-/Ordner-Quit-Prüfflags vor der ausdrücklich gewählten Prüfung.

## [v1.174.0] — 2026-11-05

### Hinzugefügt

- Linux bietet „Speichern unter“ mit vollständigem Textvergleich, eigener Überschreibfreigabe und geprüften Kopien tatsächlich verwendeter Markdown-Bilder. Kodierung, Sprachwahl und Dateibeobachtung folgen dem übernommenen Ziel; Ursprungsdateien bleiben erhalten.
- „Fastra beenden“ und Ctrl+Shift+Q koordinieren alle Fenster einschließlich Rich-Abgleich, Speicherentscheidungen und dauerhafter Sitzungssicherung. Abbrechen und veraltete Freigaben halten den gemeinsamen Abschluss an.
- Ein eigener, standardmäßig ausgeschalteter Force-Push-Modus zeigt sämtliche ausgehenden und verdrängten Commits. Er benötigt eine neue ausdrückliche Zustimmung und verwendet die exakt bestätigte Server-Lease.

### Behoben

- Laufende Ordneränderungen und Rücknahmen schützen ihr Hauptfenster bis zur abschließenden Ergebnis- und Journalübernahme vor appweitem Beenden.
- Laufende Bildpublikationen und Rücknahmen schützen auch nach einem Moduswechsel bis zur letzten Zustandsprüfung vor vorzeitigem Beenden.
- „Speichern unter“ bindet Bildpfade mit Symlinks und Elternsegmenten an dieselbe tatsächliche Datei wie die Darstellung; ausgetauschte Aliasziele verhindern die Veröffentlichung.

## [v1.173.0] — 2026-11-05

### Hinzugefügt

- Die Linux-Gitansicht erstellt normale Commits aus dem vollständig geprüften Index. Vorschau und Zustimmung binden Tree, sämtliche Parents, Nachricht, Identitäten und Signierung; native Hooks bleiben aktiv. Der bestehende Arbeitsindex und ungesicherte Puffer bleiben erhalten.

### Behoben

- Fehlende interne Hookweiterleitungen verweigern den Commit vor der Veröffentlichung, anstatt einen vorhandenen Originalhook auszulassen.
- Rich-Bilder tragen bereits ab Anzeige und Einfügung eine feste Byteversion. Verspätete Kopiermeldungen übernehmen keine inzwischen ausgetauschten Bildbytes; reine Bildaktualisierungen verändern den ursprünglichen Markdown-Block nicht.

## [v1.172.0] — 2026-11-05

### Hinzugefügt

- Lokale Rasterbilder der Rich-Markdown-Ansicht werden bei externen Dateiänderungen automatisch im Hintergrund neu geprüft. Text, Auswahl, Scrollposition und Rücknahme bleiben erhalten; fehlende oder ungültige Dateien zeigen keine veralteten Bildbytes.
- Geänderte Symlinkziele und wiederhergestellte Bilddateien werden ebenfalls erkannt. Bildadressen sind an den geprüften Inhalt gebunden; das bestehende Speicher- und Pixelbudget gilt bereits vor weiteren Decoderläufen.

## [v1.171.0] — 2026-11-05

### Hinzugefügt

- Rich-Markdown übernimmt Rasterbilder aus der Zwischenablage, lokale Bilddateien, private Bildpakete und eingebettete HTML-Datenbilder über eine vollständige Dateivorschau. Gemischte Drops öffnen weitere Dateien erst nach der bestätigten Bildeinfügung.
- Eigene Bilddateien besitzen sicheres Rückgängig/Wiederholen mit erhaltenen Wiederherstellungsdaten. Gespeicherte und andere offene Dokumentverweise schützen vor einer unpassenden Bildrücknahme.
- Reines RTF aus der Zwischenablage führt mit sichtbarer Verlustwarnung in den bestehenden lokalen Importdialog. TIFF-/HEIC-Übernahme kündigt die Konvertierung nach PNG ausdrücklich an.

## [v1.170.0] — 2026-11-05

### Hinzugefügt

- Normaler lokaler Branchwechsel mit vollständiger Vorschau, ausdrücklicher Bestätigung, laufender Ausgabe und anschließender Zustandsprüfung. Ungespeicherte Puffer bleiben erhalten; externes Git und native Hook-Teiländerungen werden nicht als atomar gesperrt dargestellt.

### Behoben

- Weitere Linux-Starts und Dateiaufrufe öffnen native Fenster in derselben Anwendung. Die lokale Steuerung sieht damit sämtliche Fenster; relative und nicht UTF-8-kodierte Pfade bleiben an den tatsächlichen Aufrufer gebunden.
- Fehlgeschlagene Socketstarts melden einen Fehler statt eines dauerhaft gehaltenen unsichtbaren Dienstes. Optionsseparatoren bleiben auch in gemischten Dateilisten von tatsächlichen Bindestrich-Dateinamen getrennt.
- Ein reiner Steuerungsdienst kann später normale Fenster öffnen. Abgewiesenes Schließen ungesicherter Dokumente erhält deren Registrierung; tatsächlich geschlossene Fenster geben ihren Zustand frei.

## [v1.169.0] — 2026-11-05

### Hinzugefügt

- Lokale Git-Branchliste und ausdrückliches Erstellen eines Branches an einer bestätigten vollständigen Commit-ID, ohne Arbeitsbaum-, Index- oder Branchwechsel.
- Normale manuelle Git-Pushs mit vollständiger Vorschau, festem Quellcommit, unabhängigem Fast-Forward-Nachweis, exakter Server-Lease, laufender Ausgabe und Abbruch. Die geprüfte Zieladresse bleibt auch bei späteren Konfigurationsänderungen gebunden.
- Native Gliederung direkt in Rich-Markdown mit Filter, Seiteneinteilung und sichtbaren Überschriftensprüngen. Änderungen vor Annahme sperren alte Sprünge; bereits angenommene WebKit-Navigation bleibt an ihre ursprüngliche Ansicht gebunden.

### Behoben

- Die isolierte 4D-Makrolaufzeit stellt die vorhandene System-Shell ausdrücklich readonly bereit. Engines können damit lokale SystemWorker-Shellaufrufe innerhalb derselben Datei-, PID- und Netzwerkisolation ausführen.
- Linux-Paketierung weist die widersprüchliche gleichzeitige Wahl von Signierschlüssel und `--unsigned` vor jedem Build ausdrücklich ab.
- Makroläufe sehen den tatsächlichen POSIX-Aufrufer als Systemnutzer; ein künstlicher Sandboxname kann nicht mehr unbemerkt als Methodenautor erscheinen. Das private Home und die übrige Isolation bleiben erhalten.
- Die beiden Mac-Push-Prüfstellen erkennen direkte und eingebundene Git-URL-Umschreibregeln mit dem von Git tatsächlich verwendeten Regex- und Kleinschreibungsverhalten.

## [v1.168.0] — 2026-11-05

### Hinzugefügt

- Linux-Skripte für nativen Debug-/Release-Build, reproduzierbare lokale DEB-/TAR-/ZIP-Pakete, ausdrückliche OpenPGP-Signierung und geprüfte Benutzerinstallation mit atomarem Versionswechsel. Die vorhandenen Rootskripte wählen automatisch den passenden Plattformpfad.
- Ausführbare 4D-Makros über eine ausdrücklich gewählte Tool4D-Runtime und MacroRun-Engine: begrenzte private Projektkopie, isolierter Start, vollständige Diff-Vorschau und ein Undo bei Übernahme.
- Formatierte Linux-Zwischenablage für Rich-Markdown mit privaten Markdown-, HTML- und Klartextformaten, bearbeitbaren Textmarkern und dokumentgebundenem Ausschnitt beim Moduswechsel.
- Lokale Steuerung über `fastra-control` und einen benutzergebundenen Unixsocket: Fähigkeiten, Dokumentinventar, schreibgeschützte Snapshots, Codefragen und statusgebundene Navigation. GUI und CLI verwenden dieselben begrenzten Readonly-Sitzungen und prüfen Dokument-, Quellen- und Auftragsgenerationen.

### Behoben

- Die lokale Steuerung und Codefragepakete akzeptieren exakt darstellbare JSON-Ganzzahlformen auch mit Dezimalpunkt oder Exponent. Mathematisch gebrochene Werte werden ausdrücklich abgewiesen, ohne Quellen oder Markierungen still zu runden.

## [v1.167.0] — 2026-11-05

### Hinzugefügt

- Nativer Git-Fetch für einen oder alle konfigurierten Remotes, ausdrückliche Prune-Auswahl, laufende Ausgabe und Abbruch. Gemeinsame Git-Verzeichnisse koordinieren Fetch und Indexübernahme; offene Git-Ansichten laden danach neu.

### Behoben

- Leere Absätze nach formatiertem Einfügen und Return enthalten im WYSIWYG-Modus keine isolierten Fettzeichen mehr. Vollständiges Löschen entfernt verwaiste Leerblöcke; unveränderte Quellblöcke und Referenzdefinitionen bleiben erhalten.
- Bearbeitete und kopierte Inlineformate mit geschützten Leerzeichen verwenden Markdown, soweit die tatsächlichen Formatgrenzen dies erlauben. Notwendiges Inline-HTML bleibt erhalten; verschachtelte Fett-/Kursiv-/Textmarkerformate werden nicht pauschal in HTML umgewandelt.
- Kopierte Textmarker erhalten ihre sichtbare Hintergrundfarbe ausdrücklich im HTML-Fragment.
- Der Mac-WYSIWYG-Ausschnitt bleibt beim erneuten Moduswechsel an Dokumentidentität und Quellrevision gebunden erhalten; eigene Eingaben brechen eine verspätete Wiederherstellung ab.

## [v1.166.0] — 2026-11-05

### Hinzugefügt

- Native 4D-Vervollständigung mit Befehlen, Originalsignaturen, Konstanten sowie ausdrücklich aktualisierten Projekt- und Komponentenindizes. Maus, Pfeiltasten, Return, Tab, Escape und Ctrl+Leertaste bedienen dieselbe geprüfte Vorschlagsliste.
- Lokale 4D-Textmakros mit XML-Katalog, vollständiger Diff-Vorschau, geschützter Übernahme und einmaligem Rückgängigmachen. Platzhalter für Auswahl, Methode, Text, Benutzer, Datum, Zeit und Cursor benötigen keine 4D-Laufzeit; ausführbare Laufzeitmakros bleiben gesondert offen.
- Eigenes schreibgeschütztes Code-Erklärungsfenster für vorhandene lokale Snapshotpakete. Quellenhashes, UTF-16-Markierungen, sichtbare Navigation, Pause nach eigenem Erkunden, Schriftgrößen und Umbruch bleiben an den geladenen Quellenstand gebunden.

### Behoben

- Zweigeteilte Vorschauen warten vor der anfänglichen Aufteilung auf tatsächlich dargestellte Inhalte. Verborgene Notebookseiten können dadurch keine Seite auf Breite null festlegen.
- Das Werkzeuge-Menü bleibt auf kleinen Bildschirmen scrollbar erreichbar.
- PMT-Quellidentitäten bewahren zusätzliche Mitgliedspfade als Metadaten; das vorhandene Importprotokoll und der normale Werkzeugaufruf bleiben unverändert.

## [v1.165.1] — 2026-11-05

### Behoben

- Beispieltransformationen folgen auch bei Zeilenumbrüchen mit angrenzenden kombinierenden Zeichen dem tatsächlich auf macOS ausgeführten Swift-Verhalten. Der echte Mac-Referenzlauf ersetzt hierbei abweichende Linux-Foundation-Ergebnisse.

## [v1.165.0] — 2026-11-05

### Hinzugefügt

- Einzelne Linux-Tabs über sichtbare Schließen-Knöpfe und Ctrl+W schließen, mit Speichern/Verwerfen/Abbrechen, Schutz laufender Speichervorgänge und Erhalt von Rich- und Hex-Entwürfen.
- Persistenter Suchpaarverlauf mit 15 exakten Paaren, gemeinsamer Aktualisierung mehrerer Fenster, Auswahl ohne automatische Suche und sichtbarem Leeren.
- Native Transformation per Beispiel mit Original-Swift-Inferenz, echter Wildcard-Vorschau und gesonderter Übernahme in das Suchformular.
- PMT-Importangebote beim Öffnen von Dateien und Paketen, werkzeuggebundener Katalogcache, laufender Fortschritt und lokalisierte Diagnosen auf Grundlage des vorhandenen CLI-Vertrags.

### Behoben

- Veraltete Tab- und Fenster-Rückfragen dürfen zwischenzeitliche Eingaben nicht verwerfen. Der Dokumentbereich bewahrt die Mindesthöhe der vollständigen Tab-Leiste.
- Importvorschauen bleiben an die tatsächliche Projektauswahl gebunden; ein Wechsel zurück zum gleichen Projekt macht alte Freigaben nicht wieder gültig.
- Nicht als UTF-8 darstellbare Importpfade werden kontrolliert abgewiesen, ohne versehentlich eine ähnlich angezeigte andere Datei zu öffnen. Fortschritt und Konverter verwenden denselben aufgelösten Quellnamen.
- Bei hartem Verlust der Linux-Oberfläche erhält der direkte Importprozess ein Beendigungssignal; der bestehende PMT-Prozesswächter bereinigt seine Konvertierungsnachkommen.

## [v1.164.1] — 2026-11-05

### Behoben

- Regex-Zeilenfilter verwenden eine einzige kompilierte Suchregel für alle Zeilen und vermeiden wiederholte Kompilierung großer Eingaben.
- Interaktive Textoperationen verwenden ein gemeinsames, unverändert auf 4 MiB begrenztes Ein-/Ausgabeprofil.

## [v1.164.0] — 2026-11-05

### Hinzugefügt

- Gespeicherte Textabläufe für eine Datei, einen Ordner oder das aktuelle Projekt mit vollständigen Zwischenstufen, Ergebnisfreigaben, atomischer Übernahme und Datei-Rücknahme.
- Lesende Git-Historie mit Graph, ausdrücklicher Merge-Elternwahl und unveränderlichen Vorher-/Nachher-Blobpaaren; historische Lesezugriffe lösen keinen Lazy-Fetch aus.
- Native Datei-/Ordner-Drops und gemeinsamer Desktop-Öffnungspfad mit begrenzter lokaler Auswahlprüfung, Dublettenschutz und eindeutiger Anzeige roher Dateinamen.

### Behoben

- Gleichzeitiges Einklappen der Suche und Vergrößern des Fensters kann die Dokumentfläche nicht mehr durch eine überlaufende Splitterposition verstecken. Der native breite Splitter erhält die Mausklicks zum Wiederöffnen der Suche.
- Ordnerübernahmen und Rücknahmen prüfen das sichtbare Ursprungsfenster erneut und brechen beim Verbergen kontrolliert ab.
- Betroffene schreibgeschützte Ansichten verhindern Dateiablauf-Schreibzugriffe; ihr leerer Textpuffer wird nicht als neue Dateibasis aktualisiert.

## [v1.163.0] — 2026-11-05

### Hinzugefügt

- Nativer Sprung zu Zeile und UTF-16-Spalte mit geprüfter Bindung an Quelltext, Cursor und Auswahl.
- 4D-Tokenbereinigung und Befehlstokenisierung sowie Wortanfänge gemäß ausdrücklich angezeigter Text-Systemlocale; gespeicherte Abläufe unterstützen alle 39 vorhandenen Schrittarten.
- Textabläufe über alle editierbaren Tabs mit vollständigen Zwischenstufen, einzelnen Ergebnisfreigaben und gemeinsamer Rücknahme.
- Optionaler isolierter Adapter für eine separat bereitgestellte tool4d-Laufzeit: Dokumentdiagnosen und Parameterhilfe für ungesicherten Quelltext, ohne Änderungen oder Makroausführung.

### Behoben

- Mehrtab-Übernahmen berechnen den Ungesichert-Zustand gegen den zuletzt gespeicherten Text; geschlossene Hauptfenster verwerfen ausstehende Übernahmen.
- Der vertrauenswürdige 4D-Worker lädt keine Bibliotheken aus der ausgewählten Laufzeit. Ausgetauschte Laufzeit-Einstiege werden vor dem Start fremden Codes zurückgewiesen.

## [v1.162.0] — 2026-11-05

### Hinzugefügt

- Gespeicherte Texte und Dokumentvorschauen lassen sich als Dateibytes in einem neuen Hex-Tab öffnen; ungespeicherter Quelltext bleibt im bisherigen Tab erhalten.
- Sichtbare Liste der zwölf zuletzt ausdrücklich geöffneten Projekte mit bytegenauen Pfaden, frischer Zusammenführung sowie Öffnen, Entfernen und Leeren ohne Autostart.

### Behoben

- Der Rückabgleich nach Hex-Speichern erhält die ausdrücklich gewählte Zeichenkodierung sauberer Texttabs.

## [v1.161.0] — 2026-11-05

### Hinzugefügt

- Optionaler nativer Hexentwurf mit zeilenweiser Bearbeitung, eigenem Undo/Redo und vollständiger Bytevorschau vor atomischem Speichern.
- Gebündelte 4D-Syntaxfarben, statische Definitionen, begrenzter Projektmethodenindex und Parameterhilfe am Cursor.
- Weitere Textbefehle für Tabs und Einrückung, harten Umbruch, Anführungszeichen, Escapes, diakritische Zeichen, Emoji sowie Zeichen- und Worttausch; gespeicherte Abläufe unterstützen 36 der 39 bestehenden Schrittarten.

### Behoben

- Fehler nach einem bereits ausgeführten Dateischreibvorgang erhalten den Wiederherstellungspfad auch bei fehlender Zieldatei oder gescheiterter Anschlussprüfung.

## [v1.160.0] — 2026-11-05

### Hinzugefügt

- Native Syntaxwahl mit privater, dateibezogener Speicherung sowie gemeinsame Einrückungs- und Darstellungsoptionen für beide Ansichten eines Tabs.
- Auf die aktuelle Textauswahl gebundene Suche und Ersetzung ohne Ganzdatei-Rückfall.
- Lesender Ordnervergleich mit paginierten Statusfiltern und frischer Textpaaransicht.
- Git-Vormerken und Zurücknehmen mit vollständiger Indexvorschau; weitere Git-Aktionen bleiben offen.
- Begrenzte XPath-Quellnavigation mit Unicode-genauen Trefferbereichen, Vorschlägen und paginierten Ergebnissen.

### Behoben

- Eingeklappte Suche gibt ihre Fläche wieder vollständig an das Dokument zurück.
- Nicht darstellbare Ersetzungsergebnisse werden auch unmittelbar vor der Einzeldatei-Übernahme abgewiesen.
- Rohpfadanzeigen unterscheiden tatsächliche Backslashes von dargestellten Byte-Escapes.

## [v1.159.0] — 2026-11-05

### Hinzugefügt

- Vollständige Mehrtab-Suchvorschau mit einzelnen Trefferfreigaben und geprüfter gemeinsamer Rücknahme; alternative Escape-Darstellung für eindeutige Unicode- und Steuerzeichenprüfung.
- Sichtbare Wiederaufnahme und geprüfte Bereinigung von Dateitransaktionen sowie ausdrücklich aktivierbare lokale Textsitzungssicherung mit vollständiger Wiederherstellungsvorschau.
- Nativer Projektbaum, Vorschau externer Dateiänderungen und fortgesetzte Rechteckbearbeitung mit mehreren Cursorn.
- Isolierte Bild-, SVG- und PDF-Vorschau sowie formatierte Markdown-Bearbeitung mit synchronisiertem Speichern und Schließen.
- Markdown-Gliederung mit an die Dokumentrevision gebundenen Quelltext- und Vorschau-Sprüngen; Linux-Pakete berücksichtigen die zusätzlichen Decoder und vollständigen Skriptlizenzen.
- Gespeicherte mehrstufige Textabläufe und parametrisierte Textbausteine mit vollständigen Zwischenvorschauen, freigegebener Übernahme und kompatiblem Sammlungsimport/-export.

- Suchvorlagenverwaltung mit 38 mitgelieferten Mustern und kompatiblem JSON-Import/-Export sowie an die Projektwurzel gebundene Suche.
- Nativer Druck für Quelltext, Hex, Bilder und PDF-Seiten sowie WebKit-Druck für Markdown-Vorschau und Schreibmodus.

## [v1.158.0] — 2026-11-04

### Hinzugefügt

- Erster nativer Linux-Entwicklungsstand mit Tabs, geteilter Ansicht, logischer Rechteckauswahl, Suchvorschau, Trefferfreigaben und gemeinsamem Undo.
- Sicheres Speichern bestehender und neuer Dateien über geprüfte Snapshots und atomare Linux-Dateioperationen.
- Gemeinsamer Rust-Suchkern mit ICU 78.3, verlustfreien Dateicodecs, Textwerkzeugen und einer typisierten Swift-Anbindung. Die bisherigen Mac-Produktpfade bleiben erhalten.
- Native Linux-Markdown-Vorschau mit lokalen Bildern, Formeln und Diagrammen sowie eine freigabegesteuerte Ordnerersetzung mit Datei-Undo.
- Isoliert geprüfte Linux-Paketierung; weitere Suchbereiche und vollständige Funktionsgleichheit bleiben in Arbeit.

## [v1.157.2] — 2026-11-04

### Behoben

- Markdown-Sammlungen öffnen nach der Übernahme die vom Konverter gemeldete Übersichtsdatei, auch bei abweichendem Dateinamen, Unterordnern und belegtem Zielnamen.

## [v1.157.1] — 2026-10-28

### Behoben

- Verspätete Markdown-Umwandlungen aus Git-Ansichten öffnen nach Projektwechsel oder Projektschließen keine Datei im verlassenen Projekt mehr.
- Eine inzwischen wiederverwendete oder festgesteckte Diff-Vorschau bleibt nach Abschluss einer Umwandlung erhalten.

## [v1.157.0] — 2026-10-27

### Hinzugefügt

- Alle vom installierten Poor Man's Text gemeldeten Dokumentformate bieten vor dem Öffnen die Umwandlung in Markdown, das Öffnen des Originals oder Abbrechen an. Das gilt auch für DOCX, PDF, Tabellen, Präsentationen und E-Mails sowie für Öffnen-Dialog, Finder, Drag-and-drop, zuletzt benutzte Dateien, Projektbaum und aktuelle Dateien aus Git-Ansichten.
- Formate mit mehreren Containern, etwa MBOX als Datei oder Dokumentpaket, werden in beiden Varianten erkannt.

### Behoben

- Inline-Formatierungen über eine Teilauswahl mehrerer Markdown-Absätze erhalten die ursprünglichen Absatzgrenzen auch nach Speichern und erneutem Öffnen.

## [v1.156.6] — 2026-10-26

### Prüfungen

- Wiederholte Tastaturprüfungen im WYSIWYG-Modus verwenden getrennte JavaScript-Aufrufbereiche. Der native Bestandsdateitest kann dadurch beide Zeilengrenzen und die wortweise Auswahl nacheinander prüfen.
- Der Unicode-Anzeigetest liest die aktuell montierte Webansicht und verwirft Antworten einer inzwischen ersetzten Ansicht.

## [v1.156.5] — 2026-10-26

### Behoben

- ⌘⇧← und ⌘⇧→ erweitern die Auswahl im aktiven Texteditor und im Markdown-WYSIWYG-Modus ausdrücklich bis zur sichtbaren Zeilengrenze. Suchfelder behalten ihre normale Tastaturbedienung.
- Hinweise auf nicht speicherbare Tabellenformate bleiben auch erhalten, wenn der Tabellenkontext erst unmittelbar mit dem Formatbefehl bekannt wird.
- Die Markdown-Speichertests halten ihre neu geöffneten Workspaces am Leben und prüfen das Schließen eines Dokumenttabs unabhängig vom letzten Fenster-Tab.

## [v1.156.4] — 2026-10-26

### Behoben

- Der Standard-Selbsttest öffnet extern vorbereitete Bestandsdateien in allen drei Editormodi, bearbeitet und speichert sie per ⌘S und prüft nach frischem Öffnen zweimal sichtbaren Inhalt und Dateibytes. Der Runner kontrolliert den Plattenstand zusätzlich unabhängig.
- Wiederholte Text- und Inline-Änderungen in WYSIWYG hängen bestehenden Absätzen keine zusätzlichen Leerzeilen an. Ihre bisherigen Zeilenabschlüsse bleiben erhalten; neue Blockarten bleiben korrekt getrennt.
- Hervorhebungen bis zum Absatzende bleiben beim Speichern erhalten. WebKit konnte solche Markierungen als gelbe CSS-Spans statt als speicherbare Textmarker einfügen.
- Eine reine Statuszeitänderung während der Metadatenübernahme verhindert das Speichern bestehender Dateien nicht mehr sofort: Nach erneutem Inhaltsnachweis übernimmt Fastra die aktuellen Metadaten genau einmal neu. Inhaltsänderungen und erneut instabile Stände bleiben geschützt.
- Scheitert die Abschlussprüfung eines Dateiaustauschs nach der eigenen Metadatenübernahme, verwendet der sichere Rücktausch deren aktuellen Stand. Ein Lesefehler verlangt dadurch nicht mehr allein wegen Fastras eigener Statuszeitänderung eine manuelle Wiederherstellung; echte Fremdänderungen bleiben geschützt.

## [v1.156.3] — 2026-10-26

### Behoben

- WYSIWYG-Formatierungen bleiben auch an problematischen Satzzeichengrenzen nach Speichern und erneutem Öffnen erhalten. Hervorhebungen funktionieren ebenfalls in Markdown-Tabellen.
- Formatieren einer vollständigen Dokumentauswahl erhält Überschriften, Listen und Tabellen. Neu angelegte Listen und Zitate erzeugen keine abweichende Absatzstruktur beim Wiederöffnen.
- Tabellenzellen behalten Zeilenumbrüche; „Normaler Text“ verändert nur die gewählte Zelle. In Zellen nicht darstellbare Blockformate sind mit erklärendem Tooltip gesperrt.
- Formatbefehle innerhalb geschützter HTML- oder Formelbereiche werden vor der Änderung erklärt und abgewiesen. Dadurch entstehen dort keine Markierungen, die beim Speichern still verschwinden.
- Die Markdown-Regressionen prüfen alle Formatierungswerkzeuge über Speichern, Schließen und frisches Öffnen sowie Schrift, Farben und Zeichenpositionen in beiden Erscheinungsbildern.

## [v1.156.2] — 2026-10-25

### Behoben

- Unterschiedliche relative Verweise auf dieselbe Markdown-Bilddatei bleiben nach einem Ordnerumzug getrennt zugeordnet. Einzelne Bilder werden dadurch weiterhin mit ihren Daten in HTML und Rich Text kopiert.
- Ein fremder Zwischenablagezugriff während der Selbsttest-Nachkontrolle bleibt bis zum Prozessabschluss ein Umgebungsproblem; neuere fremde Inhalte behalten keinen veralteten Rettungsauftrag. Eigene unbestätigte Schreibfehler bleiben Fehler.

## [v1.156.1] — 2026-10-24

### Behoben

- Wird der ursprüngliche Dokumentpfad während einer externen Umbenennungsprüfung neu angelegt, bleibt der Tab an diesem Pfad und lädt die neue Fassung statt einer alten Backup-Datei.
- Nach einem externen Ordnerumzug bleiben Markdown-Bilder aus benachbarten Ordnern auch in HTML- und Rich-Text-Kopien erhalten. Der WYSIWYG-Undo-Verlauf bleibt bestehen.
- Der Markdown-Darstellungsselbsttest stuft fremde Zwischenablageänderungen und nicht lesbare fremde Clipboard-Daten als Umgebungsprobleme ein.

## [v1.156.0] — 2026-10-23

### Hinzugefügt

- Geöffnete Dateien und Projektordner werden nach externen Umbenennungen auf demselben Datenträger wiedererkannt, sofern dieser dauerhafte Datei-IDs unterstützt. Tabtitel, Dateipfad und Seitenleiste folgen der geprüften Dateiidentität; ungespeicherte Änderungen bleiben erhalten. Mehrdatei-Vorschauen behalten ihre ursprünglichen Ziele und der bestehende Schreibschutz gilt weiterhin. Auf ExFAT bleibt die automatische Wiedererkennung deaktiviert.

### Behoben

- Geschützte Leerzeichen in formatiertem Markdown erhalten Fettung, Kursivschrift, Durchstreichen und Textmarker auch nach erneutem Rendern und Moduswechseln.
- Beim Speichern einer einzelnen Datei unter einem neuen Pfad folgt die Seitenleiste dem neuen Ordner, wenn sie zuvor den Dokumentordner angezeigt hat.

## [v1.155.3] — 2026-10-23

### Behoben

- Kopierte und ausgeschnittene Textteile im Markdown-WYSIWYG-Modus behalten ihre umgebenden Auszeichnungen, Links, Überschriften, Zitate, Listen und Codeblöcke. Die Auswahl übernimmt keinen benachbarten Text; nummerierte Listen behalten die ausgewählte Nummer und Aufgabenlisten ihren Hakenstatus.
- Unterstreichung, Hoch-/Tiefstellung und weitere erlaubte HTML-Textauszeichnungen bleiben beim Einfügen und bei der Rückwandlung bearbeiteter Absätze erhalten.
- Beim Einfügen über das HTML-Format der Zwischenablage behalten Codeblöcke ihre Sprachangabe und Syntaxhervorhebung.

## [v1.155.2] — 2026-10-22

### Behoben

- Die Übernahme einer EOF-Löschung im Dateivergleich entfernt bei unterminierter Quelle auch den zugehörigen Zeilenabschluss. Ein durch Eintrags- oder Besuchslimits unvollständig gelesener Unterordner wird nicht mehr als identisch bestätigt.
- Die Markdown-Referenzprüfung erkennt benannte HTML-Anker ausschließlich an echten `a`-Elementen. Überschriften ohne erzeugbaren Anker können eine abgeschnittene Analyse nicht mehr als vollständig erscheinen lassen.
- Die 4D-Parameterhilfe folgt dem aktiven Editor-Ausschnitt und verwirft ausstehende Hilfe beim Wechsel. Die Gliederung zeigt umbenannte Projektmethoden auch ohne Textänderung korrekt an.
- Ein neuer Sprung entwertet eine noch laufende Rückauflösung im Sprungverlauf; Zielposition und Verlauf bleiben zusammengehörig.
- Pfad-, Tabellen- und Codekopierprüfungen sichern und restaurieren die Zwischenablage über das bestehende Besitzprotokoll. Der optionale Systemtastentreiber wartet auf die Antwort des aktuellen Auftrags, auch wenn eine alte Antwortdatei vorhanden ist.

## [v1.155.1] — 2026-10-19

### Behoben

- Nach dem Schließen der WYSIWYG-Textsuche bleibt der native Tastaturfokus zuverlässig im Editor, auch wenn das Suchfeld verzögert abgebaut wird. Erneutes Öffnen und Dokumentwechsel entwerten eine ausstehende Fokusrückgabe.
- Der TSV-Dialog berechnet Feldinhalt und Bestätigung aus derselben aktuellen Textbindung. Nach wiederholter Bearbeitung bleibt die Bestätigung dadurch nicht bei sichtbar eingefügtem Text deaktiviert.

## [v1.155.0] — 2026-10-19

### Hinzugefügt

- „Pfad kopieren“ ergänzt die Finder-Kontextmenüs im Dateibaum, Projektkopf und in gespeicherten Dokument-Tabs. Die Zwischenablage enthält den vollständigen POSIX-Pfad einschließlich Dateinamen.

### Behoben

- Die Tabellenwerkzeuge verändern während einer gezogenen Textauswahl nicht mehr die Höhe des WYSIWYG-Editors.
- Einzeiliger Clipboard-Inhalt ersetzt vollständig ausgewählten Tabellenzelltext ohne einen zusätzlichen Umbruch. Inline-Formatierung und Rückgängig bleiben erhalten.

## [v1.154.1] — 2026-10-19

### Behoben

- Unvollständige Code- und Formelmarker blockieren die Markdown-Referenzprüfung nicht mehr durch wiederholte Volltextsuchen. Auch viele Formeln werden ohne wiederholte Token-Volltextsuchen in die Vorschau eingesetzt. Die bisherige Formelsyntax und die Quellpositionen bleiben erhalten; abgebrochene Prüfungen beenden auch die Formelbereichsanalyse.

- Ein schneller Tabwechsel kann Befehle und Textbausteine nicht mehr auf eine noch montierte Editoransicht des vorherigen Dokuments richten, auch wenn beide Dokumente identischen Text enthalten.

- Verspätete WYSIWYG-Einfügungen und WebKit-Rückmeldungen dürfen keinen neuen Dokumentinhalt in einem wiederverwendeten Tabplatz verändern.

- Wiederholte SwiftUI-Aktualisierungen gleichen große gemeinsame Quelltextspeicher und deren Undo-Zustand mit einem exakten literalen Vergleich ab, ohne den gesamten NSString-Inhalt zeichenweise über UTF-8 zu durchlaufen.

## [v1.154.0] — 2026-10-19

### Hinzugefügt

- Lokale benannte Textbausteine lassen sich im sichtbaren Picker erstellen, bearbeiten, duplizieren, löschen und als begrenzte JSON-Sammlung importieren oder exportieren.
- Ausfüllbare Platzhalter bieten eine vollständige Einfügevorschau. Wiederholte Namen teilen einen Wert; mehrzeilige Unicode-Werte werden wörtlich und ohne Skriptausführung eingesetzt. Quelle und WYSIWYG ersetzen nur die festgehaltene Auswahl als einen Undo-Schritt; veraltete Ziele werden abgewiesen.
### Behoben

- Natives Undo entfernt neu eingefügte geschützte Markdown-Atome vollständig.

## [v1.153.2] — 2026-10-19

### Behoben

- Die WYSIWYG-Suchleiste erhält beim erneuten Öffnen den Fokus am neu erzeugten Suchfeld. Eingaben und Escape erreichen damit auch nach dem Schließen wieder die sichtbare Suche.

## [v1.153.1] — 2026-10-19

### Behoben

- Quellsprünge über einen Textbereich aktualisieren die Zeilen- und Spaltenanzeige des aktiven Ausschnitts sofort.
- Kopierknöpfe an Codeblöcken der eingebauten Hilfe kopieren den vollständigen Text und zeigen eine Rückmeldung.
- Die Minimap verwendet auch beim geteilten Editor von Anfang an den zugehörigen Textspeicher und die passenden Umbruchgrenzen.

## [v1.153.0] — 2026-10-19

### Hinzugefügt

- Die Quelltextansicht lässt sich in zwei übereinanderliegende Ausschnitte teilen. Beide bearbeiten denselben Textspeicher und Dokument-Undo-Verlauf, behalten eigene Auswahlen, Faltung und Scrollpositionen und lassen sich über sichtbare Befehle teilen oder schließen.
- Suche, Gliederung und Editorbefehle folgen dem aktiven Ausschnitt desselben Fensters. Tabwechsel, Zoom und Soft Wrap verwenden die vorhandenen Dokument- und Ansichtswege; Abschnitts- und Sonderansichten bleiben von der Teilung ausgenommen.

### Behoben

- Normales Speichern erhält gemischte Zeilenenden exakt. Eine ausdrücklich gewählte Konvertierung übernimmt nach erfolgreichem Speichern denselben Inhalt in Dokument, Ansichten und Undo-Verlauf.

## [v1.152.0] — 2026-10-19

### Hinzugefügt

- Die Dokumentgliederung zeigt 4D-Methoden, Konstruktoren und Klassenfunktionen einschließlich Accessoren. Die vorhandene Tokenanalyse schließt Kommentare, Strings und SQL aus.
- Gliederung, „Gehe zum Ziel“ und lokale Markdown-Befunde verwenden einen gemeinsamen, je Fenster getrennten Sprungverlauf. Sichtbare Pfeile und Menübefehle führen zurück und vorwärts; geschlossene oder nicht mehr eindeutig auffindbare Ziele werden erklärt.
- Zielauflösung und neue Quellanalysen laufen abbrechbar im Hintergrund. Dokumentidentität und Inhaltsgeneration schützen die Rückgabe; nach Quelländerungen werden begrenzte Anker erneut aufgelöst.

### Behoben

- Der lokale 4D-Zielsprung behandelt Function-Zeilen in Blockkommentaren nicht mehr als Definitionen.

## [v1.151.0] — 2026-10-18

### Hinzugefügt

- Lokale Markdown-Datei-, Bild- und Ankerverweise lassen sich im Dokument oder begrenzt im Projekt prüfen. Eine native Befundliste bietet Quellsprünge, Fortschritt, Abbruch und eine erneute Prüfung; Netzadressen werden ausschließlich übersprungen.
- Der vorhandene Markdown-Parser löst Referenzlinks auf. Codierte Pfade, lokale Symlinkziele und gequotete HTML-Verweise werden geprüft; gleiche Überschriften ergeben ausdrücklich mehrdeutige Anker. Fehler, nicht unterstütztes HTML und Ressourcenlimits kennzeichnen unvollständige Prüfungen.
- Quellsprünge schützen die geprüfte Dokument-/Dateibasis und wechseln bei Bedarf aus WYSIWYG in den Quelltext. Die Prüfung schreibt keine Dateien.

## [v1.150.0] — 2026-10-18

### Hinzugefügt

- Zwei lokale Ordner lassen sich schreibgeschützt vergleichen. Eine native Liste zeigt einseitige, identische, verschiedene und nicht prüfbare Einträge; Dateipaare öffnen den vorhandenen Dateivergleich.
- Dateityp- und Pfadfilter, Fortschritt und Abbruch begleiten die begrenzte Prüfung. Binärdateien werden bytegenau verglichen, Symlinks ausdrücklich gekennzeichnet. Lesefehler, Grenzen und externe Änderungen ergeben sichtbar unvollständige Ergebnisse.

### Behoben

- Streamende Dateivergleiche begrenzen auch bei während des Lesens wachsenden Dateien die gelesene Datenmenge. Pfadfilter berücksichtigen die Dateisystemwurzel und Unicode-äquivalente Dateinamenschreibweisen korrekt.

## [v1.149.0] — 2026-10-18

### Hinzugefügt

- Einzelne Änderungsblöcke eines Dateivergleichs lassen sich nach links oder rechts in zugeordnete offene editierbare Dokumente übernehmen. Eine genaue Bestätigungsvorschau zeigt auch übertragene Zeilenenden und Unicode-Zeichen.
- Die Übernahme ändert ausschließlich den Speicher, besitzt natives Dokument-Undo und berechnet anschließend den Vergleich neu. Externe Dateiseiten bleiben schreibgeschützte Quellen; Speichern erfolgt separat.
- Dokumentidentität, Revision, Ursprungsfenster und geladene Dateisnapshots schützen jede Übernahme. Veraltete Quellen, unvollständige Vorschauen und überschrittene Textgrenzen verhindern Änderungen; laufende Vorbereitungen sind abbrechbar.

## [v1.148.0] — 2026-10-18

### Hinzugefügt

- Treffer lassen sich einzeln oder pro Datei freigeben. „Alle“ und „Keine“ sowie Zähler für Gesamtzahl, Freigaben und editierbare Treffer unterstützen die Auswahl. Neue Suchläufe beginnen ohne Freigaben; nicht editierbare Treffer bleiben sichtbar.
- Eine vollständige Vorschau zeigt ausschließlich freigegebene Änderungen, einschließlich exakter Unicode- und Zeilenendenunterschiede. Die geprüfte Basis bleibt an Suche, Optionen, Dokumentrevisionen, Dateien und Ursprungsfenster gebunden. Unvollständige Ergebnisse oder überschrittene Grenzen sperren Apply.
- Freigegebene Änderungen wirken in offenen Dokumenten nur im Speicher und besitzen natives Undo sowie eine gemeinsame Rücknahme der tatsächlich geänderten Dokumente. Ordner- und Projekt-Apply verwenden weiter atomare Dateiaustausche, geschützte Backups und die bestehende Rücknahme.

### Behoben

- Schreibschutz am Ziel oder Elternordner verhindert Apply und Rückgängig auch unmittelbar vor dem atomaren Austausch.
- Fehlende Suchquellen werden als unvollständige Suche gemeldet; ihre übrigen Treffer können keine Mehrfachersetzung freigeben.

## [v1.147.0] — 2026-10-18

### Verbessert

- Die Markdown-Vorschau aktualisiert geänderte Blöcke gezielt. Unveränderte Absätze, Tabellen, Formeln, Diagramme und Codeblöcke behalten ihre Browserobjekte; Auswahl, sichtbarer Ausschnitt und Codekopierknöpfe bleiben erhalten. Geänderte Referenzdefinitionen aktualisieren alle abhängigen Blöcke, Quellpositionen folgen Einfügungen und Verschiebungen.
- Überholte Hintergrund-Renderarbeit wird vor weiteren Parser- und Bildschritten abgebrochen. Dokument- und Darstellungswechsel behalten den vollständigen Neuaufbau bei.

## [v1.146.0] — 2026-10-18

### Hinzugefügt

- Markdown-Vorschau und WYSIWYG begrenzen Fließtext auf eine zentrierte Lesespalte. Breite Tabellen nutzen den verfügbaren Platz und bleiben innerhalb ihrer eigenen horizontalen Scrollfläche vollständig erreichbar.
- Codeblöcke besitzen sichtbare Kopierknöpfe mit Tastaturbedienung und Rückmeldung. Sie kopieren ausschließlich den dargestellten Code als Klartext, ohne Markdown-Zäune oder Formatierungsreste; Dokumentquelle und Rückgängig-Verlauf bleiben erhalten. Im Ausdruck erscheinen die Knöpfe nicht.

### Behoben

- Die WYSIWYG-Quellzusammenstellung vermeidet wiederholte Präfixsuchen über alle Blöcke. Große Dokumente mit vielen Absätzen lassen sich dadurch flüssiger bearbeiten; unveränderte Originalblöcke und verdeckte Referenzdefinitionen bleiben erhalten.
- Wiederholte Inhaltswechsel der Markdown-Vorschau halten keine überholten Diagrammquellen mehr im Speicher. Diagrammquellen für den WYSIWYG-Rückgängig-Verlauf bleiben erhalten.

## [v1.145.1] — 2026-10-18

### Behoben

- Lange Konfliktlisten im Ablaufdialog bleiben vollständig scrollbar. Auch bei Mindestgröße bleiben Vorschau, Schließen und Anwenden erreichbar; abgewiesene Plattenänderungen verändern keine Datei.
- Eingaben im Ablaufdialog lassen sich auf der gesamten Zeilenfläche auswählen, einschließlich freier Flächen neben kurzen Dateinamen.
- Projektdatei-Sets erkennen die Projektwurzel auch bei gleichwertigen macOS-Pfadschreibweisen wie `/private/tmp` und `/tmp`.

## [v1.145.0] — 2026-10-17

### Hinzugefügt

- Textabläufe besitzen Bereiche für das aktive Dokument, offene editierbare Dokumente dieses Fensters sowie Ordner und Projekt mit vorhandenen Dateitypen, Datei-Sets und Ausschlüssen. Jede Eingabe zeigt ihren Zustand und vollständig erreichbare Schritt- und Endvergleiche; Fehler und Grenzen sperren den gesamten Plan.
- Mehrere offene Dokumente werden gemeinsam im Speicher geändert und geschützt zurückgenommen. Der einzelne Dokumentverlauf bleibt erhalten; Speichern erfolgt ausdrücklich.
- Plattenabläufe erhalten Kodierung, BOM und die exakten Ergebnisbytes. Sie verwenden den bestehenden Snapshot-, Journal-, atomaren Schreib- und Rücknahmekern. Auch wirkungslose Eingaben gehören zum Preflight; ungespeicherte Text-/Hex-Zustände anderer Fenster und konkurrierende Dateioperationen verhindern das Schreiben. Ein später Schreibfehler bleibt als geschützte Teilsitzung sichtbar.
- Dateiliste, Dekodierung, Vorschau und Plattenprüfung laufen im Hintergrund mit Fortschritt, Generation und Abbruch. Gemeinsame Grenzen schützen Originaldaten, Ausgaben und Vorschautexte.

### Behoben

- TSV-Tabellenzellen erhalten führende, mehrfache und nachgestellte ASCII-Leerzeichen auch nach Speichern und erneutem Öffnen. Tab am Tabellenlimit zeigt die vorhandene Größenmeldung, statt ohne Erklärung stehenzubleiben.
- Ablaufvergleiche kennzeichnen auch unsichtbare Zeichen und Zeilenenden einseitig hinzugefügter oder entfernter Zeilen.
- Harter Zeilenumbruch zählt Spalten fortlaufend und prüft Abbruch sowie Zeitgrenze innerhalb großer Eingaben.
- Wirkungslose Zeilenfilter und Umbruchschritte erhalten gemischte Zeilenenden bytegenau.
- Native Ablauf- und Tabellenprüfungen erhalten ihre angeforderten Aufnahmeziele auch beim LaunchServices-Start.

## [v1.144.2] — 2026-10-16

### Hinzugefügt

- Herkunftsgebundene Text-Snapshots können UTF-8, UTF-16 LE/BE, Windows-1252, ISO-8859-1 oder MacRoman ausdrücklich vorgeben. Die Fähigkeiten nennen die unterstützten Decoder; Rohbytes, dekodierter Text und UTF-16-Auswahl bleiben getrennt geprüft. Widersprüchliche BOM-Hinweise werden vor der Übernahme abgewiesen.

## [v1.144.0] — 2026-10-16

### Hinzugefügt

- Benannte Textabläufe kombinieren vorhandene Transformationen und Suchen/Ersetzen mit gespeicherten Parametern. Schritte lassen sich deaktivieren und umordnen; Dokument oder exakte Auswahl bilden den Wirkbereich.
- Jeder Ablauf zeigt Schrittvorschauen und ein vollständiges Gesamtergebnis. Anwenden prüft die Dokumentbasis erneut und erzeugt einen gemeinsamen Undo-Schritt, ohne ungefragt auf Platte zu speichern.
- Lokale Definitionen unterstützen begrenzten JSON-Import/-Export; Importe erzeugen Kopien. Gleichzeitige Bearbeitung in mehreren Fenstern wird beim Speichern erkannt.

### Behoben

- Die Differenzenliste lässt in kleinen Vorschauen ausreichend Platz für den eigentlichen Vergleich; Textabläufe bleiben bei Mindestgröße sichtbar prüfbar.
- Die Markdown-Gliederung erholt sich nach einem Tabwechsel während der Analyse. Der Sprungverlauf erhält Überschriftenanker und berücksichtigt den Wechsel zwischen Quelltext und WYSIWYG.
- Bearbeiten und Rückgängig in Inline-HTML stellen die exakte Markdown-Quelle wieder her. Reine Leerzeichenzeilen zwischen Inline-Code-Umbrüchen bleiben beim Speichern erhalten.

## [v1.143.0] — 2026-10-16

### Hinzugefügt

- Markdown-Tabellen lassen sich im WYSIWYG-Modus über eine Kontextleiste bearbeiten: Zeilen und Spalten einfügen, löschen oder verschieben sowie Spalten ausrichten. Die Kopfzeile und die letzte Spalte bleiben geschützt.
- Tab und Shift-Tab wechseln zwischen Tabellenzellen; Tab in der letzten Zelle legt eine neue Datenzeile an. Strukturänderungen gehören zur nativen Rückgängig-/Wiederholen-Historie.
- Tabulatorgetrennter Klartext lässt sich ab der aktuellen Zelle einfügen, auch über einen sichtbaren TSV-Dialog. Die Tabelle wächst bei Bedarf; Größenüberschreitungen und ungeeignete Tabellen werden ohne Teiländerung erklärt.

### Behoben

- Tabellenänderungen erhalten auch Pipe-Zeichen in Formeln und geschützte Kommentare. Der Austausch von Inline-Inhalten prüft, ob der Tabellenparser den Ersatz tatsächlich akzeptiert.

## [v1.142.0] — 2026-10-16

### Hinzugefügt

- Im Markdown-WYSIWYG-Modus öffnet ⌘F eine native Textsuche direkt über dem Dokument. Sichtbare Treffer lassen sich auch über Formatgrenzen hinweg finden und mit ⌘G/⇧⌘G anspringen. Eine Lupe in der Toolbar macht die Funktion sichtbar; Groß-/Kleinschreibung ist wählbar.
- Die vollständige Markdown-Quelltextsuche mit Ersetzen bleibt über „Quelltext…“, das Suchmenü und ⌥⌘F erreichbar. Suchbegriffe der formatierten Ansicht bleiben je Dokument getrennt im Arbeitsspeicher.

### Behoben

- Verspätete Syntaxfarben nach einer Textkürzung können keine Attribute mehr außerhalb des aktuellen Textspeichers schreiben und dadurch den Editor zum Absturz bringen.
- Zeichen-, Wort- und Zeilenzähler werden auch beim direkten Öffnen und Bearbeiten im WYSIWYG-Modus aktualisiert; eine frühere Quelltextauswahl bleibt dort nicht als Statistik-Auswahl stehen.
- Die Gliederung zeigt hervorgehobene und durchgestrichene Überschriften sowie Zeilenumbrüche ohne Markdown- oder HTML-Kürzel im Titel.
- Auch gleich aussehende Änderungen der Unicode-Schreibweise berechnen die Sprungpositionen der Gliederung neu.

## [v1.141.0] — 2026-10-16

### Hinzugefügt

- Eine native Markdown-Gliederung zeigt Überschriften und springt im Quelltext oder WYSIWYG-Modus direkt zur gewählten Stelle. Zurück und Vorwärts führen durch die Überschriftensprünge des jeweiligen Dokuments.

## [v1.140.1] — 2026-10-16

### Behoben

- Sichtbare Markdown-Leerzeilen folgen ebenfalls der kompakteren Textzeilenhöhe. Die bisherigen Leerzeilenabstände innerhalb von Listen bleiben erhalten.

## [v1.140.0] — 2026-10-16

### Verbessert

- Markdown-Text hat eine kompaktere Zeilenhöhe von 1,4 und Absatzabstände von 0,4 em. Die kompakten Listen bleiben unverändert.
- Shift-Return fügt im WYSIWYG-Editor einen Zeilenumbruch im selben Absatz ein. Der Umbruch-Button in der Format-Toolbar nennt das Tastenkürzel im Tooltip.

### Behoben

- Zeilenumbrüche innerhalb visuell bearbeiteter Überschriften und Inline-Code bleiben beim Speichern und erneuten Öffnen erhalten.

## [v1.139.21] — 2026-10-15

### Behoben

- „Images-Ordner aufräumen“ und Bild-Undo erhalten referenzierte Bilder auch bei einem nicht codierten Prozentzeichen im Dateinamen.
- HTML-Bildverweise über `object[data]` schützen Dateien auch in anderen Markdown-Dokumenten. Nicht sicher auflösbare HTML-Ressourcen schützen vorsichtshalber den Images-Ordner.
- Bild-Undo stellt macOS-Zugriffsregeln (ACLs), Eigentümer und Gruppe wieder her. Ist die Wiederherstellung der Metadaten nicht möglich, bleibt das Originalbild erhalten.

## [v1.139.20] — 2026-10-14

### Behoben

- Eine Such-Ersetzung während einer laufenden Bild-Undo-Aktion kann keinen veralteten Redo-Schritt mit falschen Textpositionen mehr erzeugen.
- „Images-Ordner aufräumen“ berücksichtigt Bild- und Downloadverweise unabhängig von den Sicherheitsfiltern der Vorschau. Nicht unterstützte Dateiformate und nicht sicher auflösbare HTML-Bildquellen bleiben erhalten.
- Bild-Undo erhält Finder-Tags, erweiterte Attribute, Zugriffsrechte und das Änderungsdatum. Diese Metadaten liegen zusammen mit den Bildbytes ausschließlich im begrenzten RAM-Puffer.

## [v1.139.19] — 2026-10-14

### Behoben

- Retina-Bilder mit DPI-Metadaten erscheinen in Markdown-WYSIWYG und Vorschau in ihrer logischen Größe statt doppelt so groß. Explizite HTML-Bildgrößen bleiben erhalten.

## [v1.139.18] — 2026-10-14

### Geändert

- Bild-Undo hält entfernte Bilder ausschließlich im Arbeitsspeicher. Das gemeinsame Limit beträgt 512 MiB für alle Fenster. Bei Platzmangel entfällt der älteste betroffene Dokumentverlauf; es gibt keine versteckten Bild-Undo-Ordner mehr.
- Lesen, Prüfen und Wiederherstellen der Undo-Bilder laufen im Hintergrund. Speichern, Ansichtswechsel und Beenden warten auf laufende Bildaktionen.

### Behoben

- Nach Einfügen, Speichern und Rückgängig bleiben Bilder erhalten, solange der gespeicherte Markdown-Stand oder ein anderes Dokument sie verwendet. „Speichern unter“ schützt auch die Ursprungsdatei nach einem Ordnerwechsel; der Markdown-Undo-Verlauf beginnt bei einem anderen Zielordner neu.
- Das Recovery-Journal prüft beim Öffnen nur die betroffene Datei und liest keine Bild- oder Dokumentinhalte anderer alter Vorgänge mehr ein.

## [v1.139.17] — 2026-10-13

### Behoben

- Bild-Undo bleibt nach dem Umbenennen oder Verschieben des Dokumentordners verwendbar. Reine Metadatenänderungen werden anhand der unveränderten Bildbytes geprüft; fremde Dateiobjekte und veränderte Bildinhalte bleiben geschützt.
- Getippte Aufzählungsanfänge werden im WYSIWYG-Editor zu echten Listen. Fettformatierung in Überschriften bleibt im Markdown erhalten.
- Alte Recovery-Einträge blockieren keine kopierten oder verschobenen Dokumente mehr. Hinweise betreffen nur einen nachgewiesenen, unterbrochenen Speichervorgang der geöffneten Datei.
- Geladene Bilder lassen sich per Klick auswählen und über das Kontextmenü löschen. Beim Speichern werden nicht mehr verwendete Bilddateien für Undo zurückgehalten; gemeinsam verwendete Bilder bleiben erhalten.

### Hinzugefügt

- „Images-Ordner aufräumen…“ im Markdown-Menü zeigt unbenutzte Dateien vor dem Löschen an und prüft gemeinsam verwendete Bilder sowie Änderungen seit der Vorschau.

## [v1.139.16] — 2026-10-13

### Behoben

- XPath-Navigation verwirft alte Quellpositionen, wenn ein Tabplatz ein anderes Dokument enthält, auch bei gleicher Inhaltsrevision. Abfragen mit überlappenden Nachfahrenpfaden durchlaufen jeden Elternkontext nur noch einmal statt dieselben Teilbäume wiederholt zu sammeln.

## [v1.139.15] — 2026-10-13

### Behoben

- Sortieren, Duplikataktionen und Zeilenverbinden berücksichtigen eine markierte letzte Leerzeile als Inhalt. Der bloße Abschlussumbruch des ganzen Dokuments bleibt von echten Leerzeilen unterschieden; das gilt für LF, CRLF und CR.

## [v1.139.14] — 2026-10-13

### Behoben

- Drucken bleibt nach dem Abholen visueller Markdown-Eingaben an das ursprünglich gewählte Fenster und Dokument gebunden. Ein zwischenzeitlicher Fensterwechsel druckt kein anderes Dokument; ein ausgetauschter aktiver Tab bricht den vorbereiteten Auftrag ab.

## [v1.139.13] — 2026-10-13

### Behoben

- Der Dateinamensfilter verwirft verspätete Ergebnisse nach einem Projektwechsel oder dem erneuten Öffnen desselben Projekts. Ein erneut eingegebener gleicher Suchtext kann dadurch keine Treffer des vorherigen Projektstands übernehmen.

## [v1.139.12] — 2026-10-13

### Behoben

- Markdown-Vorschau und WYSIWYG-Ansicht übernehmen auch Änderungen der Unicode-Zusammensetzung. Veraltete WebKit-Eingaben und Synchronisierungen dürfen einen inzwischen byteverschiedenen Dokumentstand nicht zurückschreiben.

## [v1.139.11] — 2026-10-13

### Behoben

- Ein laufender Speicherauftrag wird abgebrochen, wenn sein Tabplatz inzwischen ein anderes Dokument enthält. Gleiche Dateiadresse und Inhaltsrevision reichen nicht mehr aus, um den neuen Tab zu übernehmen oder das alte Speicherziel zu schreiben.

## [v1.139.10] — 2026-10-13

### Behoben

- Einzel- und Gesamtersetzungen in „Datei“ und „Geöffnet“ übernehmen auch Änderungen der Unicode-Zusammensetzung. Der dokumentgebundene Undo-Verlauf stellt die ursprünglichen und ersetzten Bytes vollständig wieder her.

## [v1.139.9] — 2026-10-13

### Behoben

- „Speichern unter“ aktualisiert bei umgeschriebenen Markdown-Bildpfaden auch den geöffneten Quelltexteditor. Weitere Eingaben bleiben mit dem dokumentgebundenen Rückgängig- und Wiederholen-Verlauf verbunden.

## [v1.139.8] — 2026-10-13

### Behoben

- Bei überlappenden Markdown-Kopieraufträgen gewinnt der zuletzt gestartete Auftrag, auch nach einem Tabwechsel. Ältere Bildexporte überschreiben weder die neuere Auswahl noch zwischenzeitlich geänderte Zwischenablageinhalte.

## [v1.139.7] — 2026-10-13

### Behoben

- Die Ersetzungsvorschau zählt auch Änderungen der Unicode-Normalisierung vollständig. Solche Zeilen werden bei begrenztem Platz vor unverändertem Kontext angezeigt; fehlen Änderungszeilen, bleibt „Alle ersetzen“ gesperrt.

## [v1.139.6] — 2026-10-13

### Behoben

- Unicode-Normalisierungen im Quelltexteditor werden vollständig ins Dokument übernommen und als ungespeichert erkannt, auch bei unveränderter Bytelänge. Rückgängig und Wiederholen stellen jeweils den exakten Zeichenstand wieder her; veraltete Hex-Verläufe werden verworfen.

## [v1.139.5] — 2026-10-13

### Behoben

- Suchen und Ersetzen verwirft veraltete Trefferpositionen auch dann sofort, wenn sich nur die Unicode-Zusammensetzung eines Dokuments ändert. Ersetzungen in „Datei“ und „Geöffnet“ warten auf die neu berechneten Treffer.

## [v1.139.4] — 2026-10-12

### Behoben

- RTF-Dokumente bieten beim Öffnen und in der Projekt-Seitenleiste direkt die Umwandlung in Markdown an. Alternativ lassen sie sich ausdrücklich als Quelltext öffnen; Abbrechen verändert und öffnet nichts.

## [v1.139.3] — 2026-10-12

### Behoben

- Suchen/Ersetzen im Dokument und in geöffneten Tabs erhält den Rückgängig-Verlauf. Jede Ersetzung lässt sich separat zurücknehmen; frühere Eingaben und Zwischenstände bleiben erreichbar.
- Tabwechsel und der Neuaufbau des Quelltexteditors bewahren Rückgängig und Wiederholen, auch in der geteilten Markdown-Ansicht. Verspätete Editor-Rückmeldungen können kein anderes Dokument überschreiben.

## [v1.139.2] — 2026-10-11

### Behoben

- Verzögertes Kopieren im Markdown-WYSIWYG-Editor bleibt nach Tabwechsel oder Schließen der Quelle verfügbar und überschreibt keine neuere Zwischenablage.
- Speichern, Schließen und Ansichtswechsel behalten ihre Eingabesperre während eines Clipboard-Exports. Ein noch ausstehender Ausschneidevorgang wird dabei als Kopie abgeschlossen, ohne den übernommenen Dokumentstand nachträglich zu verändern.
- Alle Zwischenablageformate verwenden dieselben einmal gesicherten Bilddaten, auch wenn eine Bilddatei während des Exports extern geändert wird.
- Darstellungsoptionen sind in Git-Verlauf und schreibgeschützten Vorversionen deaktiviert, da diese Ansichten sie nicht unterstützen.

## [v1.139.1] — 2026-10-10

### Behoben

- Der Build kann den Editor-Patch für unsichtbare Zeichen auch in einem frischen, schreibgeschützten SwiftPM-Checkout anwenden.

## [v1.139.0] — 2026-10-10

### Hinzugefügt

- Zahnrad oben links mit gemeinsamen Editoroptionen für Soft Wrap, Einrückung, Tabbreite, Zeilennummern, Minimap und Seitenlinie.
- Unsichtbare Zeichen im Texteditor anzeigen, auch über das Darstellungsmenü. Leerzeichen, Tabulatoren und Zeilenenden lassen sich pro geöffnetem Dokument einzeln einblenden; der Dokumentinhalt bleibt unverändert.

### Verbessert

- Kompakte Aufzählungs-, Nummerierungs- und Aufgabenlisten in Markdown-Vorschau und WYSIWYG, auch bei Leerzeilen zwischen den Einträgen. Absätze außerhalb der Listen behalten ihre Abstände.

## [v1.138.7] — 2026-10-10

### Behoben

- Ausgeschnittene WYSIWYG-Bilder lassen sich auch nach dem Schließen der Quelle wieder einfügen. Die Zwischenablage besitzt eigene Bilddaten; jede Einfügung erhält eine eigene Zieldatei.
- Bild-Alt-Texte und Titel mit wörtlichem `src=` bleiben in Vorschau und WYSIWYG unverändert.
- Mehrzeilige Formeln am Dokumentende bleiben ohne abschließenden Zeilenumbruch sichtbar; ihre Quelltexte und vorangehenden Leerzeilen bleiben erhalten.
- „Speichern unter“ und internes Einfügen übernehmen sichtbare Bilder bei LF, CRLF und CR gleich. Benannte Pipes als Bildquelle werden ohne Warten abgelehnt.

## [v1.138.6] — 2026-10-09

### Behoben

- Markdown-Formatbefehle erhalten Einrückungen und gemischte LF-/CRLF-/CR-Zeilenenden. Aufgabenlisten lassen sich ohne stehengebliebene Kästchen in andere Listenformen umwandeln.
- Ausrücken berücksichtigt die tatsächlich entfernten Leerzeichen. Mehrere Cursor auf derselben Zeile rücken sie nur einmal ein; Rückgängig stellt die ursprünglichen Auswahlen wieder her. Return übernimmt Einrückungen auch bei CR und CRLF.
- Formatiertes Einfügen erhält führende Einrückungen und nachlaufende Leerzeichen. Eine während der Umwandlung geänderte Zwischenablage verhindert ein verspätetes Einfügen.
- WYSIWYG-Bearbeitung erhält wörtliche HTML-Zeichen, Entities und Text wie `1) Ergebnis`. Ausschneiden transportiert auch Formeln und Diagrammquellen; Rückgängig erhält den ursprünglichen Quelltext.
- Kopierte Vorschaubilder besitzen in HTML eigene Bilddaten und in RTFD echte Bildattachments. Ein verzögerter Bildexport überschreibt keine neue Zwischenablage.
- HTML-Attribute werden genau einmal decodiert und vor der Ausgabe geprüft. „Speichern unter“ unterscheidet echte Bildquellen von `src=` im Alt-Text. Verbundene Tabellenzellen behalten ihre Zuordnung.
- Bild-Wiederholen setzt bei einem inzwischen belegten Bildpfad keinen falschen Link ein; nach Beheben des Konflikts lässt es sich erneut versuchen. Wörtliche interne Formel- und Codeplatzhalter werden nicht mehr als Inhalt ersetzt.

## [v1.138.5] — 2026-10-09

### Behoben

- Einzelne Gleichheitszeichen in Protokolllisten und gewöhnlichem Text erhalten beim Kopieren und Bearbeiten im WYSIWYG-Modus keine unnötigen Backslashes mehr. Der Schutz wörtlicher Textmarker-Kürzel bleibt erhalten.

## [v1.138.4] — 2026-10-09

### Behoben

- Mehrere harte Zeilenumbrüche in einem leeren visuellen Absatz behalten beim Speichern und erneuten Öffnen ihre sichtbare Höhe.

## [v1.138.3] — 2026-10-09

### Behoben

- Dateitabs besitzen getrennte Klick- und Ziehflächen. Die Eingabe einer Commit-Nachricht blockiert dadurch den Dokumentwechsel nicht mehr.
- Bild-Paste hält die Einfügestelle unmittelbar beim Einfügebefehl fest, auch am Listenanfang und bei anschließend bewegtem Cursor.
- Sichtbare Leerzeilen bleiben bei der Bearbeitung von Überschriften und Listen erhalten. Eingefügte Listen wachsen im Textfluss und überdecken nachfolgende Inhalte nicht mehr.
- Rückgängig und Wiederholen einer Bildeinfügung verwalten auch im WYSIWYG-Modus die zugehörige Bilddatei. Jede Einfügung erhält eine eigene freie Nummer; diese bleibt für Wiederholen reserviert.

## [v1.138.2] — 2026-10-09

### Behoben

- Der Wechsel vom visuellen Markdown-Editor zum Quelltext erhält die Suchtreffer und den laufenden Treffersprung. Reine Änderungen des Tab-Anzeigezustands lösen keine neue Suche mehr aus; Inhaltsänderungen entwerten veraltete Treffer weiterhin sofort.

## [v1.138.1] — 2026-10-09

### Behoben

- Suchsprünge aus dem WYSIWYG-Modus übernehmen letzte Eingaben und wechseln zum Quelltext, um den Treffer exakt auszuwählen. Treffer in anderen offenen Tabs und das Weitersuchen nach einer Ersetzung warten auf die abgeschlossene Synchronisierung.
- Nach einer noch laufenden Zeicheneingabe lassen sich abgewiesene Dateiöffnungen und Ordner-Treffer erneut aufrufen.
- Markdown-„Speichern unter“ erhält Bildpositionen nach Unicode-Zeilentrennern, lässt HTML-Bildschreibweisen in Formeln unangetastet und bewahrt Bildtitel, die dem internen Platzhalter gleichen.

## [v1.138.0] — 2026-10-08

### Neu

- Im WYSIWYG-Modus rücken Tab und Umschalt-Tab Listenpunkte ein und aus, auch in nummerierten Listen und Aufgabenlisten. Außerhalb von Listen fügt Tab vier geschützte Leerzeichen ein, in Codeblöcken ein Tabulatorzeichen.
- Aufgabenlisten lassen sich über die Markdown-Werkzeuge erstellen. Kästchen sind anklickbar; ihre Änderungen können rückgängig gemacht werden.

### Behoben

- Das Schließen eines Markdown-Dokuments nach dem bewussten Verwerfen seiner Änderungen löst keine nachträgliche Synchronisierung mit dem entfernten Tab mehr aus. Abgebrochenes Schließen erhält die Eingabe, echte Dokumentkonflikte bleiben geschützt.
- Kopieren und Einfügen im WYSIWYG-Modus erhält absichtlich leere Listenpunkte und Aufgaben-Platzhalter.

## [v1.137.1] — 2026-10-06

### Behoben

- Cursorposition und Dokument-/Auswahlstatistik bleiben auch bei schmalem Fenster einzeilig. Falls Werte gekürzt werden, zeigt ihr Tooltip die vollständigen Zahlen und die Bedeutung der Statistik.

## [v1.137.0] — 2026-10-06

### Neu

- Lokale Sender können Originaldateien und materialisierte Archivmitglieder mit Suchlauf, bytegenauer Herkunft und geprüfter Quellengeneration übergeben. Fastra übernimmt eine eigene schreibgeschützte Sitzungskopie; vollständige Herkunft und ausdrücklich schwächere Archivbindungen bleiben sichtbar. Bestehende Snapshot-Aufträge bleiben kompatibel.
- Datei- und Git-Vergleiche können ihre Differenzen-Liste als UTF-8-Bericht exportieren. Der Bericht verwendet die fertige Vergleichsbasis mit Originalzeilen, Zeilenbereichen und aktiven Optionen; Git-Grenzen bleiben sichtbar. Vergleichsquellen sind als Exportziel geschützt.
- Gespeicherte Dokumentdateien lassen sich direkt vom Tab in den Finder oder eine andere App ziehen. Bei ungespeicherten Änderungen erklärt der Tooltip, dass die gespeicherte Fassung weitergegeben wird. Neue Notizen, Lade- und Vergleichs-Tabs bleiben ausgenommen.

## [v1.134.0] — 2026-10-06

### Verbessert

- Dokumentumwandlungen zeigen die vom Werkzeug gemeldeten Phasen und bekannten Seiten-, Tabellen- oder Folienzähler. Ältere Werkzeuge bleiben ohne Fortschrittsmeldungen nutzbar.
- Die laufende Umwandlung lässt sich direkt über dem Editor abbrechen. Fastra wartet auf das Ende des Werkzeugs, räumt den Arbeitsordner auf und übernimmt nach einem Abbruch keine Ausgabe.
- Verlustwarnungen bleiben vollständig lesbar; Zeitüberschreitungen erhalten eine verständliche Erklärung.

## [v1.133.0] — 2026-10-06

### Verbessert

- Große Dateivergleiche mit über die Datei verteilten Änderungen nutzen eindeutige gemeinsame Zeilen als Anker. Zwischen den Ankern rechnet derselbe abbrechbare Myers-Kern; kleine Vergleiche behalten ihre bisherige Zuordnung.
- Das Rechenbudget gilt sowohl für jeden verbleibenden Teilbereich als auch für deren gesamte Arbeit. Eingaben ohne ausreichend passende Anker erklären weiterhin ihre Grenze, statt ein Teilergebnis anzuzeigen.

## [v1.132.1] — 2026-10-06

### Behoben

- Überschriften, Zitate und Diagramme im WYSIWYG-Modus übernehmen beim Wechsel zwischen heller und dunkler Darstellung die passenden Textfarben.

- Formatänderungen in Blöcken mit geschützten Formeln oder Diagrammen ersetzen den Inhalt vollständig, ohne ihn zu duplizieren.

## [v1.132.0] — 2026-10-06

### Neu

- Markdown direkt in einer formatierten WYSIWYG-Ansicht bearbeiten, mit denselben Formatierungswerkzeugen und ohne sichtbaren Quelltext.
- Beim ersten Markdown-Dokument den Standard wählen; die Einstellungen und ein dokumentbezogener Umschalter rechts von Text/Hex erlauben spätere Wechsel.
- Erklärende Tooltips mit Tastenkürzeln für sämtliche Markdown-Formatierungsbuttons.

### Verbessert

- „Speichern unter“ kopiert nur die vom aktuellen Markdown-Dokument verwendeten lokalen Bilder und passt seine Bildverweise an.
- Neue Bildkopien erhalten kurze Namen wie `1.png` oder `a.jpg`; bestehende Dateien werden geschützt.
- Unveränderte Markdown-Blöcke behalten ihren Originaltext. Formeln, Diagramme und HTML bleiben beim Bearbeiten benachbarter Inhalte erhalten.

## [v1.131.1] — 2026-10-06

### Behoben

- 4D-Faltung erkennt Zeilenkommentare auch bei CR-Zeilenenden korrekt.
- Remote-Vergleiche ordnen Remote-Namen mit Schrägstrichen richtig zu.
- Snapshot-Syntaxfarben behalten beim Darstellungswechsel die Grundschrift.
- Der Dateifilter berücksichtigt eigene Änderungen auch nach einem Seitenleistenwechsel.

### Verbessert

- Quellenwechsel im Erklärungsplayer starten nur eine Syntaxanalyse.
- Nicht mehr verwendete Attachment-Suche aus dem Faltungs-Patch entfernt.
- Release-Prüfung erkennt exakt geprüfte historische Fehlalarme; neue Treffer bleiben gesperrt.

## [v1.131.0] — 2026-10-05

### Ergänzt

- Fetch mit Auswahl eines Remotes oder aller konfigurierten Remotes. Pull zeigt
  Remote und Branch ausdrücklich; „Alle“ aktualisiert zuerst alle Remotes und
  lässt danach eine Pull-Quelle wählen. Der konfigurierte Upstream bleibt erhalten.
- Remote-Vergleiche zeigen „?“ statt Gleichstand, solange in der Sitzung kein
  erfolgreicher Fetch dieses Remotes belegt ist. Die Rückmeldung nennt die
  tatsächlich abgerufenen Quellen.

## [v1.130.0] — 2026-10-05

### Ergänzt

- Syntaxbasierte Faltbereiche mit Dreiecken und Platzhaltern, auch für
  unindentierte 4D-Methoden, Kontrollblöcke und Zweige. Option-Klick schaltet
  untergeordnete Bereiche gemeinsam; Suchsprünge öffnen versteckte Ziele.
- Der Projektkopf zeigt Name, Pfad und Git-/Ordnersymbol neben der Marke.
  Seitenleisten-Tabs behalten ihre Icons und ergänzen bei Platz den Text.
- Der Graph nennt die Gesamtzahl aller über Git-Refs erreichbaren Commits,
  unabhängig von der Begrenzung der sichtbaren Historie.

### Verbessert

- Erklärungssnapshots verwenden die Syntaxfarben des Editors, zeigen den
  Dateinamen links und den Schreibschutz rechts. Ein Splitter und ein mit dem
  Fenster wachsender Erklärbereich geben längeren Texten mehr Raum.
- Zwei kompakte Bedienzeilen mit Soft-Wrap-Schalter, getrennten Schriftgrößen
  und einem auch für zweistellige Schrittzahlen ausreichend breiten Zähler.

## [v1.129.1] — 2026-10-05

### Behoben

- Quellenwechsel entwerten auch externe Navigationsaufträge, bevor ein neuer
  Text erscheint. Bestätigungen prüfen Dokument-ID und Inhaltsbindung erneut.
- Erklärungspakete weisen fremde BOMs und Nullbytes auch bei gültigem Hash ab.
- Abbruch und Beenden bleiben bei voller Auftragsliste verfügbar; ⌘W und
  Datei → Schließen schließen ausschließlich das vordere Snapshot-Fenster.
- Sichtprüfungen bestätigen frische, zusammengehörige Aufnahmen bei beiden
  Fensterbreiten und melden fehlgeschlagene Aufnahmen ausdrücklich.

## [v1.129.0] — 2026-10-04

### Ergänzt

- Gespeicherte Codefragen als kleine lokale Erklärungspakete: eigener
  Erklärbereich im schreibgeschützten Snapshot-Fenster, zwei bis fünf Schritte
  mit Zurück, Weiter, Pause, Beenden und bewusster Rückkehr zur erklärten Stelle.
- Quellen sind begrenzte UTF-8-Dateien mit SHA-256-Bindung. Paketpfade,
  Dateitypen, Größen und Zeichenbereiche werden vor dem Anzeigen geprüft.
  Wiederöffnung braucht weder KI noch Checkout; Schriftgrößen gelten getrennt
  und nur innerhalb der Erklärung.
- CLI, native AppleEvents und Player benutzen denselben Steuerungscontroller.
  Eigenes Erkunden entwertet ausstehende Navigation. Arbeitsfenster bleiben
  erhalten. Commit-Reviews mit Parent→Commit sind eine spätere eigene Etappe.

## [v1.128.0] — 2026-10-04

### Ergänzt

- Lokale, schreibgeschützte Snapshot-Steuerung über den gebündelten Helfer
  `fastra-control`: Capabilities, Laufzeit-IDs, begrenzte Dateiquellen und
  abfragbare Jobs mit bestätigtem Inhalt und tatsächlicher Auswahl.
- Eigene Snapshot-Fenster erhalten normale Arbeitsfenster und ungespeicherte
  Inhalte. Neue Navigation, eigenes Erkunden, Abbruch und Fensterende
  entwerten ausstehende Antworten; die Textgrenze beträgt 256 KiB.

### Skriptanbindung

- Gebündeltes Scripting-Dictionary mit Befehlen und lesbaren Objektbezügen
  über denselben Controller. Externes AppleScript und JXA sind gegen die
  notarisiert installierte App funktional geprüft; die unvollständige Diagnose
  eines früheren Timeouts hält Etappe 0 weiterhin offen.

Der Vertrag und die Abnahmegrenzen stehen in [LOCAL-CONTROL.md](docs/LOCAL-CONTROL.md).

---

## [v1.127.4] — 2026-10-03

### Behoben

- Ein führendes Inhaltszeichen U+FEFF bleibt beim UTF-8-Laden, Speichern und
  Ordner-Ersetzen nach der Datei-BOM erhalten.
- Zeilenoperationen bearbeiten auch die letzte ausgewählte echte Leerzeile;
  Zeilennummern lassen abschließende echte Leerzeilen nicht mehr aus.
- XPath zählt Positionsprädikate bei `//` je Elternknoten und behält die
  Reihenfolge kombinierter Attribut- und Positionsprädikate bei.
- Shift-Klick erweitert in Datei- und Git-Diffs auch eine leere Cursor-Auswahl.
- Die 4D-Rücktokenisierung schützt Objektmember auch bei Blockkommentaren
  zwischen Punkt und Membername.
- Große einfache Git-Diffs erzeugen nur benötigte Textansichten und verwenden
  einen Zeilenindex für Auswahlbereiche. Reine Git-Logtabs bereiten keine
  ungenutzten Diff-Auswahlspalten mehr auf.

## [v1.127.3] — 2026-10-02

### Behoben

- Text lässt sich in Datei- und Git-Diffs über mehrere Zeilen hinweg markieren
  und ohne Zeilennummern kopieren. Die Auswahl bleibt in ihrer Ausgangsspalte.
- Dateizeilen im Git-Verlauf bieten ein Rechtsklickmenü mit dem Öffnen des
  aktuellen Dateistands und den Dateibaum-Aktionen, solange die Datei existiert.

---

## [v1.127.2] — 2026-10-02

### Behoben

- Mehrdatei-Ersetzungen prüfen temporäre Ausgaben gegen die Vorschau und
  lehnen Ergebnisse über 256 MiB vor dem Schreiben ab.
- Speichern erhält führende Zeichen, die einer Byte-Order-Mark ähneln;
  Ordnersuche und Ersetzung erkennen Binärdateien auch bei späteren NUL-Bytes.
- Wildcard-Ersetzungen behandeln direkt folgende Ziffern korrekt. XPath
  wertet Prädikate in ihrer Reihenfolge aus; Trefferenden nach Zeilenumbrüchen
  und Zeilenwerkzeuge mit CR-Zeilenenden werden richtig berechnet.
- Präfixe und andere Zeilenwerkzeuge bearbeiten keine zusätzliche Phantomzeile
  nach dem letzten Zeilentrenner.
- Leere Markdown-Linkziele und abgebrochene Bildanfragen bleiben absturzfrei.
- XML-Minifizierung erhält Dokumente mit `xml:space="preserve"` oder DTD
  unverändert. 4D-Objektmember werden nicht als globale Befehle tokenisiert.
- Git berücksichtigt bereitgestellte Dateitypänderungen und schützt normale
  Commits während einer Identitätsänderung. Die gesamte Bereitstellung lässt
  sich auch vor dem ersten Commit aufheben.
- Git-Diffs zeigen bei Umbenennungen beide Dateiseiten und entfernen den
  zusätzlichen Pfadtrenner hinter Dateinamen mit Leerzeichen.

---

## [v1.127.1] — 2026-10-01

### Behoben

- Die Minimap skaliert Laufbreiten am Fragmentende nur einmal und ordnet
  unterschiedlich hohe Umbruchfragmente beim Scrollen einzeln zu.

---

## [v1.127.0] — 2026-09-30

### Ergänzt

- Folgezeilen lassen sich pro Format bündig links, wie die erste Zeile
  oder eine Einrückungsstufe tiefer darstellen. Die Option im Soft-Wrap-Menü
  verändert den Text nicht und aktiviert den Umbruch nicht selbst.
- Die Minimap verwendet dieselben Umbruchgrenzen, gemessene Zeichenpositionen
  und Profilwerte. Ihre sichtbare Fläche wird über logische Zeilen abgebildet.

---

## [v1.126.9] — 2026-09-30

### Behoben

- Bereichsrechtecke und die Maskierung der Drag-Vorschau verwenden in
  umgebrochenen Zeilen die tatsächlichen Positionen innerhalb des Fragments.
- Zeichenweiser Umbruch bleibt auch bei extrem schmalem Platz absturzfrei.

### Vorbereitet

- Gemeinsamer Layoutkern für bündige, an der ersten Zeile ausgerichtete und
  umgekehrte Soft-Wrap-Folgezeilen. Ursprung und verbleibende Umbruchbreite
  werden gemeinsam berechnet; bestehende Formatprofile bleiben lesbar.
  Die Aktivierung und Bedienung im normalen Editor folgen separat. Dieser
  Stand ist noch kein fertig bedienbares Folgezeilen-Einrückungsfeature.

### Prüfung

- 2.521 Unit- und Integrationstests sowie 20 App-Selbsttests bestanden.
  Sechs echte Fensteraufnahmen prüfen alle drei Kernmodi bei schmaler und
  breiter Darstellung; Signatur, Notarisierung und Portabilität sind geprüft.

---

## [v1.126.8] — 2026-09-29

### Behoben

- Nach einem Wechsel von horizontal scrollbaren zu umgebrochenen Zeilen hält
  die Tab-Wiederherstellung keine unerreichbare horizontale Position mehr fest.
- Abgebrochene Tab-Selbsttests räumen ihre temporären Dateien zuverlässig auf.
- Wiederholte Builds übersetzen den unveränderten CodeEdit-Editor nicht erneut.

### Prüfung (2026-09-30)

- `sidebartoggle` ist nach dem Fixture-Aufräumumbau am signierten,
  notarisierten Bundle bestanden: 300 Umschaltzyklen ohne Neuaufbau,
  durchschnittlich 37,2 ms und kein Speicherwachstum nach der Aufwärmphase.
  Die Test-Fixture wurde während des Laufs beobachtet und war bereits vor
  dem Aufräumen der äußeren Runner-Sandbox entfernt; auch die Sandbox blieb
  nach dem Lauf nicht zurück.

---

## [v1.126.7] — 2026-09-28

### Behoben

- Wiederholte Tabwechsel erhalten auch nach Suchsprüngen die vollständige
  Auswahl und den sichtbaren Dokumentausschnitt. Bisher ging beim Merken einer
  nur durch Zeile und Spalte beschriebenen Suchauswahl deren Position verloren;
  beim Rückwechsel konnte der Cursor dadurch an den Dateianfang springen.
  Die Ausschnitt-Wiederherstellung wartet außerdem nachlaufende Layouts ab,
  die eine bereits gesetzte Scrollposition wieder zurücksetzen konnten.
- Die Positionsumrechnung des Editors bestimmt Anfang und Ende einer
  Suchauswahl korrekt. Treffer weit unten im Dokument konnten zuvor ohne
  Auswahl bleiben; erneute Oberflächenaktualisierungen konnten außerdem
  unnötig zum Treffer zurückscrollen.

---

## [v1.126.6] — 2026-09-17

### Behoben

- „Im Inhalt suchen…" im Dateibaum, die Projektsuche nach Alt-Doppelklick auf
  einen unbekannten 4D-Methodennamen und ⌘E („Auswahl als Suchbegriff") holen
  die Suchmaske jetzt nach vorn. Lag die Maske offen hinter dem
  Dokumentfenster, wurden Suchbegriff und Bereich bisher unsichtbar im
  Hintergrund gesetzt.
- Der Tooltip des Datei-Set-Menüs nennt jetzt den vollen Namen des aktiven
  Sets. Zwei lange Namen, die sich nur in der gekürzten Mitte unterscheiden,
  waren in der Liste sonst nicht auseinanderzuhalten.
- Die Vorlagenbibliothek lädt nur noch nach, wenn sich die gespeicherten
  Vorlagen wirklich geändert haben. Bisher dekodierte jedes Suchfenster bei
  jeder Einstellungsänderung (etwa pro Bild beim Ziehen der Seitenleiste) alle
  eigenen Vorlagen und kompilierte ihre Muster neu.

---

## [v1.126.5] — 2026-09-16

### Behoben

- „Suche im Projekt" nach Alt-Doppelklick auf einen unbekannten 4D-Methodennamen
  und der Link „Im Inhalt suchen…" im leeren Dateibaumfilter setzten den Bereich
  fest auf „Ordner". Bei offenem Projekt durchsuchten sie damit die gemerkten
  Ordner statt des Projekts. Beide Einstiege wählen jetzt wie ⇧⌘F mit Projekt
  den Projekt-Bereich, ohne Projekt die Ordner.
- Lange eigene Namen im Vorlagenmenü und im Datei-Set-Menü schoben das Suchen-
  Feld beziehungsweise die Projektzeile zusammen. Die Beschriftungen werden
  jetzt mittig auf 24 beziehungsweise 28 Zeichen gekürzt; Suchen- und
  Ersetzen-Feld behalten mindestens 120 pt Breite.
- Die Gruppen- und Platzhalter-Pillen neben dem Ersetzen-Feld wuchsen mit jeder
  Gruppe unbegrenzt und drückten das Feld auf null Breite. Die Pillenreihe ist
  jetzt auf 220 pt begrenzt und scrollt seitlich.
- Eigene Vorlagen, die ein anderes Fenster speichert, erscheinen jetzt sofort
  im Vorlagenmenü aller Fenster. Selbsttests schreiben Vorlagen nicht mehr in
  die echte Bibliothek, sondern in ihre isolierte Einstellungs-Suite.

### Intern

- Hilfe (DE/EN): DerivedData-Hinweis steht im Tooltip des Ausschlussfelds, die
  Pillen liegen rechts neben dem Ersetzen-Feld.
- Selbsttest `searchlayout` prüft zusätzlich acht RegEx-Gruppen, acht
  Platzhalter sowie 60 und 70 Zeichen lange Vorlagen- und Datei-Set-Namen je
  Bereich und Breite; Feld- und Pillenbreiten werden gemessen.
- Selbsttest-Poller in `projectinput` und `searchfocus` zählen ausgeführte
  Prüfläufe statt Wanduhrzeit und werden unter Fremdlast nicht mehr falsch rot.

---

## [v1.126.4] — 2026-09-15

### Geändert

- Mindestbreite der Suchmaske von 500 auf 520 pt. Bei 500 pt fehlten der
  Projekt-Zeile „Datei-Set … Dateitypen …" wenige Punkte, und sie brach in
  zwei Zeilen; jetzt bleibt sie auch bei kleinstmöglichem Fenster einzeilig.

---

## [v1.126.3] — 2026-09-15

### Behoben

- Projekt-Bereich bei schmalem Suchfenster: Datei-Set und Dateitypen hingen
  beim Umbruch eingerückt unter den Bereichs-Tabs, links davon blieb die
  Beschriftungsspalte leer, und die Elemente brauchten zwei Zeilen. Beim
  Umbruch stehen „Datei-Set" und „Dateitypen" jetzt als Zeilenbeschriftung
  in der linken Spalte, wie „Suchen" und „Optionen".

---

## [v1.126.2] — 2026-09-15

### Behoben

- Nach dem Schließen der Suchmaske stand der Cursor beim nächsten ⌘F oder
  ⇧⌘F im Feld „Ausschlüsse" oder nirgends. Das Fenster wird beim Schließen
  nur ausgeblendet, und AppKit vergab beim Wiederanzeigen den Fokus an das
  erste Feld der Tab-Reihenfolge. Die Maske setzt den Fokus jetzt bei jedem
  Öffnen und Nach-vorn-Holen ausdrücklich ins Suchfeld. Neuer Selbsttest
  `searchfocus`.

- Im Vorlagen-Editor („Vorlagen verwalten…") waren alle sechs Knöpfe auf „…"
  gekürzt: Die Knopfzeile stand innerhalb des Formulars und bekam nur dessen
  Wertespalte. Sie steht jetzt unter dem Formular in voller Breite und bricht
  bei Platzmangel in zwei Zeilen um (gefunden durch die Sichtprüfung des neuen
  Selbsttests `dialoglayout`).

### Intern

- Neuer Selbsttest `dialoglayout`: vermisst Einstellungen, Dateivergleich und
  die vier Blätter der Suchmaske (kein Bedienelement außerhalb des Inhalts,
  keines mit null Breite) und legt auf Wunsch PNGs ab.

---

## [v1.126.1] — 2026-09-15

### Behoben

- Im Projekt-Bereich bei schmalem Suchfenster (500 pt) brachen die
  Bereichs-Tabs auf mehrere Zeilen um, der Datei-Set-Picker schrumpfte auf
  null Breite und der Dateitypen-Picker ragte aus dem Fenster: Die neue
  Suchbereich-Zeile aus v1.126.0 hatte keine Umbruchstufe. Jetzt rücken
  Datei-Set und Dateitypen bei Platzmangel in eine eigene Zeile und bei
  Mindestbreite untereinander. Neuer Selbsttest `searchlayout` vermisst jeden
  Bereich bei Mindestbreite und 1000 pt und legt auf Wunsch PNGs ab.

---

## [v1.126.0] — 2026-09-15

### Geändert

- Die Suchmaske nutzt ihre Höhe für die Trefferliste. Vorher hatte der
  Detailkasten unter der Liste keine feste Höhe, und SwiftUI gab ihm die Hälfte
  jeder zusätzlichen Fensterhöhe; die Liste blieb bei rund vier Zeilen. Jetzt
  ist der Detailkasten eine feste Zeile (längere Treffer scrollen darin), die
  Knöpfe „Gruppe definieren" und „Gruppe löschen" stehen in seiner Kopfzeile,
  und allein die Trefferliste wächst mit dem Fenster.
- Kompakteres Formular: Datei-Set und Dateitypen stehen hinter den
  Bereichs-Tabs, die Vorlage am Ende der Suchen-Zeile, die Gruppen- und
  Platzhalter-Pillen am Ende der Ersetzen-Zeile. Alle Optionen inklusive
  „∗ wörtlich" stehen in einer Zeile und brechen nur um, wenn die Fensterbreite
  nicht reicht. Die Knöpfe unten bilden eine Zeile; „Abbrechen" ist entfallen
  (Escape und der rote Punkt schließen die Maske). Die reine Anzeige „Pfade"
  und der Hinweis „DerivedData wird immer ausgeschlossen" sind entfallen; die
  Pfade des Datei-Sets zeigt der Tooltip des Pickers.
- ⇧⌘F und der Menüpunkt „In Projekt oder Ordnern suchen…" (vorher „In
  Ordnern suchen…") öffnen den Projekt-Bereich, sobald das Fenster ein Projekt
  hat. Nur ohne Projekt wählen sie die gespeicherten Ordner.

---

## [v1.125.2] — 2026-09-10

### Behoben

- Die VoiceOver-Bedienung des Trenners in der Vergleichsansicht lief in eine
  Totzone: Sie rechnete vom gespeicherten Rohwert aus, und der steht nach einem
  Zug bis zum Anschlag auf 0, während sichtbar 96 pt stehen bleiben. Die ersten
  beiden Schritte „mehr Platz links" bewegten dadurch gar nichts. Der Schritt
  geht jetzt vom sichtbaren Stand aus und bleibt im sichtbaren Bereich.

---

## [v1.125.1] — 2026-09-10

### Behoben

- Wird die Ausgabe der Branch-Liste an der Byte-Grenze gekürzt, endet der
  letzte Datensatz unvollständig. Sein halber Branchname stand bis jetzt im
  Auswahlmenü, und ein Klick darauf startete `git switch` mit einem Namen, den
  es nicht gibt. Unvollständige Datensätze zählen nicht mehr mit.

---

## [v1.125.0] — 2026-09-10

### Behoben

- Ein Branch, der in einem anderen Arbeitsverzeichnis ausgecheckt ist, dessen
  Ordner aber gelöscht wurde, reagierte gar nicht mehr: kein Dialog, keine
  Meldung, kein Wechsel — beliebig oft wiederholbar. Der Rückgabewert des
  Dialogs lautete „Ordner vorhanden und Knopf geklickt", und die zweite Hälfte
  wurde nach einem „nein" gar nicht mehr ausgewertet. Jetzt erscheint die
  Erklärung auch dann, samt dem einzigen brauchbaren Rat: den verwaisten
  Eintrag mit `git worktree prune` abmelden.
- Scheiterte ein Branch-Wechsel aus einem anderen Grund — lokale Änderungen,
  Hook-Abbruch, ungültige Referenz —, zeigte Fastra trotzdem die Erklärung zur
  Worktree-Sperre und verschluckte die echte git-Meldung. Die Zuordnung hängt
  jetzt daran, dass git dieses Verzeichnis selbst nennt.
- Der Knopf „Git-Status neu einlesen" frischt jetzt auch die Branch-Liste auf.
  Das Etikett „(anderes Arbeitsverzeichnis)" blieb sonst stehen, nachdem der
  fremde Worktree entfernt war, und fehlte umgekehrt für einen frisch
  angelegten.
- Ein Worktree-Pfad mit Zeilenumbruch im Namen erzeugte einen erfundenen
  zweiten Eintrag im Branch-Menü; ein Klick darauf startete `git switch` mit
  dem Pfadrest als Branchnamen. Die Branch-Liste trennt ihre Datensätze jetzt
  am Nullbyte statt an Zeilenumbrüchen.
- „Gruppe definieren" und „Gruppe löschen" verweigern jetzt, wenn das
  Suchmuster einen Rückverweis (`\1`, `\k<name>`) enthält. Beide Aktionen
  verschieben die Gruppennummern, ließen den Rückverweis aber stehen: Aus
  `(a)b\1` (trifft „aba") wurde `((a)b)\1`, das „aba" nicht mehr trifft,
  dafür „abab"; aus `(a)(b)\1` wurde `a(b)\1` mit derselben Wirkung.
- Beide Aktionen prüfen jetzt am Ergebnis nach, dass die Ersetzung denselben
  Text erzeugt wie vorher. Eine Referenz auf eine nicht vorhandene Gruppe
  liefert leeren Text; sie muss das danach auch tun. Bei zwei Gruppen ergab
  `X$3Y` nichts — nach „Gruppe definieren" plötzlich den Inhalt der neuen
  dritten Gruppe. Umgekehrt beim Löschen: Mit zehn Gruppen zeigte `<$11>` ins
  Leere, mit neun las Foundation daraus Gruppe 1 plus das Literal „1". Wo sich
  das nicht gleichbedeutend umschreiben lässt, verweigert Fastra die Aktion,
  statt still einen anderen Text zu schreiben.
- Ein Klick auf den Trenner der Vergleichsansicht konnte das ganze Fenster
  verschieben, statt die Spalten zu verteilen: Dokumentfenster sind über ihren
  Hintergrund beweglich, und der Griff hatte das nicht abbestellt. Der Zug
  rechnet zudem in Bildschirm- statt Fensterkoordinaten — hätte AppKit das
  Fenster mitgezogen, wäre der Unterschied immer null gewesen.
- VoiceOver las beim Trenner den gespeicherten Rohwert vor („Linke Seite
  0 Prozent"), obwohl sichtbar rund 10 Prozent stehen blieben. Vorgelesen wird
  jetzt die tatsächlich sichtbare Teilung.

### Neu

- Ein Doppelklick auf den Trenner der Vergleichsansicht stellt die
  Werksteilung (halbe-halbe) wieder her. Bisher traf man sie nach dem ersten
  Zug nur noch zufällig — und zwar dauerhaft, weil die Teilung für alle
  Vergleiche gemerkt wird.

### Intern

- Der Bildpunkt-Vergleich des `diffnowrap`-Selbsttests nahm als Bezugsfarbe die
  Untergrenze des häufigsten Farbeimers. Ein Eimer ist mit 1/31 aber breiter
  als die Toleranz von 0,03: Bei bestimmten Hintergrundfarben galt jeder Punkt
  einer leeren Fläche als fremde Schrift, und der Selbsttest wäre mit
  „100 % Fremdtext" rot geworden, ohne dass am Produkt etwas defekt ist.
  Bezugsfarbe ist jetzt der Mittelwert des Eimers; ein neuer Unit-Test prüft
  die Rechnung an synthetischen Bitmaps.
- Aufräum-`defer` in Selbsttests entfernt: Jeder Ausgang geht über `finish`,
  und das endet in `exit()` — der Stack wird nicht abgewickelt, die Blöcke
  liefen nie. Aufgeräumt wird jetzt vor jedem `finish`.
- `diffwide` nutzt dieselbe Messbasis und dieselbe Fixture-Erzeugung wie
  `diffnowrap` und `diffsplit`.
- Neue Tests: Rückverweis- und Referenz-Verweigerungen an echten Ersetzungen,
  Zuordnung der Branch-Absage an echtem git, Dialog-Entscheidung der
  Worktree-Sperre, Git-Diff-Tab im Soft-Wrap-Profil, Randfälle der
  Spaltenrechnung. Der Lokalisierungstest der Branch-Absage prüfte auf der
  deutschen Seite sein eigenes Testliteral gegen sich selbst.

---

## [v1.124.0] — 2026-09-09

### Neu

- Zwischen den beiden Seiten der Vergleichsansicht sitzt jetzt ein ziehbarer
  Trenner. Wer links lange Zeilen liest, gibt der linken Seite mehr Platz,
  ohne das Fenster zu verbreitern — die rechte gibt genau denselben Platz ab,
  die Gesamtbreite bleibt. Der Mauszeiger wird über dem Trenner zum
  Verschiebe-Pfeil; die Aufteilung gilt für alle Vergleiche und bleibt über
  Neustarts erhalten. Keine Seite lässt sich unter 96 pt schieben, sonst wäre
  der Trenner nicht mehr zu greifen.
- Der Soft-Wrap-Schalter der Fußzeile wirkt jetzt auch auf die
  Vergleichsansicht. Sie hat dafür ein eigenes Profil, unabhängig von der
  Sprache der verglichenen Dateien: Ob man im Diff lieber umbricht oder die
  echten Zeilen sieht, hängt an der Ansicht, nicht an der Dateiendung.
  Werkstandard bleibt der bisherige Umbruch. Ausgeschaltet steht jede Zeile
  einzeilig da; was nicht in die Spalte passt, wird am Spaltenrand
  abgeschnitten und ragt nie in die andere Seite (belegt vom Selbsttest
  `diffnowrap` an echten Bildpunkten — ohne den Schnitt tragen dort 13 % der
  Bildpunkte der rechten Spalte fremde Schrift).

## [v1.123.0] — 2026-09-09

### Behoben

- Die Branch-Auswahl weiß jetzt, welche Branches ein anderes
  Arbeitsverzeichnis (`git worktree`) bereits ausgecheckt hat. Solche
  Einträge sind im Menü als „(anderes Arbeitsverzeichnis)" markiert, und
  scheitert der Wechsel daran, erklärt Fastra den Grund in Nutzersprache und
  bietet an, dieses Verzeichnis als Projekt zu öffnen — dort liegt der
  gesuchte Stand ja schon. Bisher zeigte der Dialog nur die git-Rohmeldung
  „Schwerwiegend: '<branch>' wird bereits von Arbeitsverzeichnis in '…'
  verwendet", die den Weg nach vorn verschweigt (im Arbeitsbetrieb gemeldet,
  2026-09-09).
- Info.plist und CHANGELOG nennen für 1.122.6 dasselbe Datum. Die Plist
  datierte die Version auf den 2026-09-08, der CHANGELOG auf den 2026-09-09;
  der mechanische Abgleich in `MainWindowTitleTests` war dadurch rot.

## [v1.122.6] — 2026-09-09

### Behoben

- „Gruppe definieren" und „Gruppe löschen" lesen `$N` im Ersetzen-Feld jetzt
  so, wie die Ersetzung sie später wirklich auswertet. Maßgeblich ist die
  Anzahl der Klammergruppen: Bei weniger als zehn Gruppen ist `$12` die
  Gruppe 1 gefolgt vom Literal „2", nicht die Gruppe 12. Bisher veränderte
  „Gruppe definieren" dadurch unbeteiligten Ersetzungstext (aus `abc` wurde
  `a3` statt `a2`), und „Gruppe löschen" gab eine tatsächlich referenzierte
  Gruppe zum Löschen frei.
- Eine Referenz, hinter der ein kombinierendes Zeichen oder eine
  nicht-lateinische Ziffer steht (etwa `$2` plus Akzent), wird wieder als
  Referenz erkannt. Sie wurde zuvor weder mitverschoben noch von der
  Löschsperre geschützt.

## [v1.122.5] — 2026-09-08

### Behoben

- Datei-Vergleiche beachten den Abbruch auch innerhalb eines großen
  zusammenhängenden Änderungsblocks. Beim Schließen oder Ersetzen eines
  Vergleichs wird dessen Zeilenhervorhebung nicht mehr bis zum Blockende
  weiterberechnet.

## [v1.122.4] — 2026-09-08

### Behoben

- Beschädigte Unicode-Dateien mit BOM werden beim Laden nicht mehr mit
  einem anderen Encoding geöffnet. Unvollständige UTF-16-/UTF-32-Einheiten
  am Dateiende werden beim Laden, Abschnittslesen und Planen von Ersetzungen
  abgelehnt, statt ihre letzten Bytes still zu verwerfen.

## [v1.122.3] — 2026-09-08

### Behoben

- Beim Definieren einer Capture-Gruppe bleiben Ersetzungsreferenzen nach
  einem literalen Backslash auf ihre bisherige Gruppe bezogen. Einfügen und
  Entfernen von Gruppen verwenden dafür dieselbe Referenzerkennung.
- Zu große Gruppennummern im Ersetzen-Feld bleiben beim Definieren einer
  Gruppe unverändert, statt einen Überlauf oder eine Ersetzung durch `$0`
  auszulösen.

## [v1.122.2] — 2026-09-08

### Behoben

- Die Syntaxanalyse für den 4D-Ausdruck gibt ihre Textquelle und ihren
  Abschluss nach der synchronen Antwort wieder frei. Wiederholtes Drucken
  hielt diese Objekte bisher dauerhaft im Speicher.

## [v1.122.1] — 2026-09-06

Abarbeitung des Code-Reviews zu 1.118.6–1.122.0 (16 Funde).

### Behoben

- „Home“/Willkommen bricht laufende Datei-Vergleiche jetzt wirklich ab, wie
  Tab- und Fensterschluss; vorher rechnete der Vergleich bis zum Ende weiter
  und verwarf erst dann das Ergebnis.
- Externer Dateivergleich: Läuft eine zweite Fastra-Instanz mit derselben
  Bundle-ID, behält die Instanz ohne Port kein totes Server-Objekt mehr,
  sondern protokolliert den Konflikt und übernimmt den Endpunkt beim nächsten
  Aktivieren. Der Helfer `fastra-diff` startet die App auch dann, wenn der
  Endpunkt erst während der Wartezeit verschwindet, statt zehn Sekunden ins
  Leere zu senden.
- Ein Datei-Vergleich, dessen Berechnung mit einem anderen Fehler als dem
  Abbruch endet, zeigt diesen Fehler im Tab und lässt den Spinner nicht
  stehen (intern und im externen Fenster).
- Eine durch Projektwechsel beendete Git-Vorschau trägt den Titel „Vorschau
  beendet“ statt „Diff konnte nicht gelesen werden“.
- Syntaxfarben im Druck: Das Übertragen der Farbbereiche auf die Druckzeilen
  ist bei einem langen Bereich mit vielen inneren Bereichen (Markdown-
  Codeblock, Doc-Kommentar) nicht mehr quadratisch; die Frist hält nach einer
  rechtzeitigen Antwort die Analyse (Textquelle, Syntaxbaum) nicht mehr zehn
  Sekunden im Speicher.
- Suchmaske: Der Hinweis „Auch 1–2 Zeichen sind suchbar“ leitet die Zahl aus
  derselben Konstante ab wie der Nachbarhinweis.
- Suchmessung ohne `FASTRA_SEARCH_PERF_INPUT`/`FASTRA_SEARCH_PERF_OUTPUT`
  nennt die fehlenden Variablen statt „Datei existiert nicht“.
- Hilfe (de/en): Grenze von zwei Millionen Zeichen und der Zehn-Sekunden-
  Rückfall auf einfarbigen Druck sind dokumentiert.

### Qualitätssicherung

- Neue Unit-Tests: Home bricht alle Vergleiche ab; ein fremder Fehler wird
  angezeigt; verschachtelte Farbbereiche im Druck (innen gewinnt, linear);
  Diff-Endpunkt headless (Feldmenge aus dem Protokoll, Idempotenz, Frist
  verstreicht bei belegtem Main-Thread, vergebener Portname); Fehlertext der
  Suchmessung.
- `external-diff-test.py` prüft die versprochene Aktivierung (`--focus-diff`)
  auch im Standardlauf, nicht nur mit Aufnahmen.

### Intern

- `DiffWireRequest.wireKeys` ersetzt die per Hand gespiegelte Feldliste in der
  App; `ExternalDiffService` bekommt Endpunkt und Öffnen-Schritt injiziert.
- `DocumentLintMode.forFileExtension` fragt den Format-Resolver statt eine
  zweite Endungstabelle zu pflegen. `FileDiff.blocks(for:)` behandelt den
  unerreichbaren Wurf wie `compare` mit `preconditionFailure` statt stiller
  leerer Liste. Kommentare zur Druck-Analyse sagen jetzt ehrlich, dass
  Textaufbau und 4D-Tokenizer synchron auf Main laufen.

## [v1.122.0] — 2026-09-06

### Geändert

- Ohne geöffneten Ordner oder Repo zeigt ein Fenster keine linke
  Seitenleiste mehr — weder auf dem Willkommensbildschirm, wo die Marke sonst
  zweimal nebeneinander stand, noch bei weiteren Tabs ohne Projekt. Der
  Umschalter im Fenster-Chrome erscheint erst mit Projekt; „Seitenleiste
  anzeigen“ gilt dann wie bisher.
- Ein-/Ausblenden der Seitenleiste baut den Dateibaum nicht mehr neu auf:
  Die Leiste bleibt eingehängt und wird nur auf Breite 0 gezogen.

### Qualitätssicherung

- Neuer Selbsttest `sidebartoggle`: Willkommen und mehrere Tabs ohne Projekt
  ohne Seitenleiste, mit Projekt sichtbar; 300 Umschaltzyklen mit Prüfung,
  dass der Projektkopf derselbe AppKit-Knoten bleibt, Messung von Dauer je
  Umschaltung und Speicherwachstum nach einer Aufwärmphase.

### Intern

- `EditorTab` bündelt die Felder eines Datei-Vergleichs (Auftrag, Ergebnis,
  Generation) in `FileDiffTabState` und die eines strukturierten Git-Diffs
  (Auftrag, Dokument) in `GitDiffTabState`. Ein Ergebnis ohne Auftrag ist
  damit beim Kompilieren ausgeschlossen; Ansichten, Wiederherstellung und
  Vorschauplatz-Wiederverwendung lesen weiter dieselben Nur-Lese-Sichten.
  Kein Verhaltens- und kein Versionssprung.

## [v1.121.0] — 2026-09-06

### Neu

- Der Quelltext-Ausdruck trägt Syntaxfarben. Fastra färbt dafür das ganze
  Dokument mit derselben Analyse wie der Editor ein (tree-sitter bzw. der
  4D-Tokenizer), nicht nur den sichtbaren Ausschnitt, und verwendet immer
  den hellen Farbsatz der Sprache mit schwarzem Grundtext — unabhängig vom
  Erscheinungsbild des Bildschirms und ohne Auswahl- oder Suchmarkierung.
  Text, Zeilennummern, Kopf-/Fußzeile und Seitenumbrüche bleiben gegenüber
  dem einfarbigen Ausdruck unverändert.
- „Syntaxfarben drucken“ lässt sich in den Einstellungen und direkt im
  Druckdialog umschalten; die Checkbox erscheint nur, wenn der Text Farben
  hat. Reiner Text, Hex-Abzüge und Dokumente über 2.000.000 Zeichen drucken
  weiter einfarbig; liefert die Analyse binnen 10 s keine Antwort, startet der
  Ausdruck ohne Farben statt zu warten.

### Qualitätssicherung

- Unit-Tests prüfen Farbsatz, Capture-Zuordnung, die Übertragung der
  Farbbereiche hinter die Zeilennummernspalte (CRLF, Blockkommentar über
  Zeilen, fett/kursiv), die Einfärbung bis zur letzten Zeile eines
  600-Zeilen-Dokuments, 4D-Tokenizer und Dialog-Option. Messung: ein
  1-MB-Swift-Dokument (18.000 Zeilen) ist im Debug-Build in 2,2–2,4 s
  analysiert.
- Der `print`-Selbsttest druckt einen 400-zeiligen Swift-Quelltext und prüft
  auf jeder PDF-Seite echte Tokenfarben; derselbe Ausdruck mit
  ausgeschalteter Einstellung ist auf jeder Seite farblos, bei gleichem Text
  und gleicher Seitenzahl.

## [v1.120.0] — 2026-09-05

### Geändert

- Ein Datei-, Makro- oder externer Vergleich endet jetzt wirklich, sobald
  sein Ergebnis niemanden mehr erreicht: Tab- oder Fensterschluss, eine neue
  Anfrage für denselben Vergleich und der Abbau eines Fensters brechen die
  laufende Berechnung ab. Vorher wurde nur das Ergebnis verworfen, der
  Vergleich rechnete zu Ende und belegte neben neuen Läufen Rechenzeit und
  Speicher. Das Abbruchsignal reicht durch Dateilesen, Zeilenzerlegung,
  Diff-Kern, Zeilen-Ausrichtung und Blockbildung; ein abgebrochener
  Vergleich liefert nie ein Teilergebnis.
- Der Diff-Kern ist jetzt eine eigene, abbrechbare Umsetzung desselben
  Linear-Space-Myers-Algorithmus, den Foundations `CollectionDifference`
  verwendet. Zeilen-Ausrichtung und Differenzen-Liste bleiben deshalb für
  identische Eingaben unverändert; die Grenze von 30.000 Zeilen
  Unterschiedsbereich bleibt bestehen.

### Qualitätssicherung

- Der eigene Kern wird gegen `CollectionDifference` mit 420 Zufallsfolgen
  und Randfällen auf identische Änderungen geprüft; eine Stichprobe aller
  Prüfpunkte belegt den Abbruch in jeder Phase ohne Teilergebnis.
- Workspace-, Makro- und Fenstertests belegen Abbruch bei Tab-Schluss,
  Fensterschluss, neuer Anfrage und Workspace-Abbau; die Verwaltung wächst
  über wiederholte Abbrüche nicht.
- Messung am Budget-Maximum (2 × 15.000 vollständig verschiedene Zeilen,
  Release-Build): vollständiger Vergleich 0,90 s, davon der Kern allein
  0,86 s gegenüber 2,50 s für `CollectionDifference` auf denselben Folgen;
  Rückkehr 0,8 ms nach dem Abbruch bei 10 %, 50 % und 90 % der Laufzeit;
  Spitzenspeicher des Prozesses stieg dabei um 6 MiB. Im Debug-Build
  braucht derselbe Vergleich 27 s (Kern 26,9 s, Foundation 2,5 s) — die
  Standardbibliothek ist auch dort optimiert übersetzt. Die Messung läuft
  nur mit `FASTRA_DIFF_MEASURE=1`.

## [v1.119.0] — 2026-09-05

### Neu

- Andere Programme können Fastra über `Contents/Helpers/fastra-diff` als
  Dateivergleich starten. Pro Aufruf entsteht ein eigenes Vergleichsfenster
  mit frei wählbaren Seitennamen und sichtbarem Schreibschutz.
- Der Helfer bestätigt die lokale Übergabe an eine laufende oder über
  LaunchServices gestartete Instanz. Request-IDs verhindern doppelte Fenster
  bei wiederholter Zustellung; eine feste Frist begrenzt das Warten.
- `--capabilities --json` beschreibt Protokollversion und Fähigkeiten ohne
  App-Start. Argumente, Dateifehler, unbekannte Optionen, Startfehler und
  Übergabefehler besitzen getrennte Exit-Codes. Der öffentliche Vertrag steht
  in `docs/EXTERNAL-DIFF.md`.

### Qualitätssicherung

- Parser- und Transporttests sowie echte Helfer- und Fensterprüfungen decken
  Kaltstart, laufende Instanzen, parallele und wiederholte Aufträge ab.
- Der reguläre Build verpackt und signiert den ausführbaren Helfer;
  die Portabilitätsprüfung führt seine Fähigkeitserkennung aus.

## [v1.118.9] — 2026-09-05

### Verbessert

- Die Textsuche bestimmt Zeilennummern fortlaufend bis zum jeweiligen
  angezeigten Treffer. Ohne Treffer und bei einer kleinen Auswahl am
  Dokumentanfang entfällt der bisherige vollständige Zeilenindex.
- Mehrere Treffer derselben Zeile verwenden die zuletzt bestimmten
  Zeilengrenzen für ihren Vorschaukontext. Eine Messreihe mit einer
  16,5-MiB-Einzelzeile sinkt dadurch von 39,12 auf 0,884 Sekunden Median.
  Eingaben, Messumfang und Grenzen stehen in `docs/SEARCH-PERFORMANCE.md`.

### Qualitätssicherung

- Regressionen vergleichen UTF-16-Positionen, CR/LF/CRLF und Unicode-Umbrüche,
  Nullbreitentreffer, Auswahlgrenzen und Vorschaukontext mit der bisherigen
  Zeilenberechnung. Trefferlimits und Apply-Verhalten bleiben unverändert.
- Ein optionaler fensterloser Messmodus trennt bei Ordnersuchen Enumeration,
  Dateisuche und Zeit bis zur ersten Datei. Er läuft nur auf ausdrücklich
  übergebenen lokalen Eingaben.

## [v1.118.8] — 2026-09-05

### Behoben

- Beim Schließen oder Wechseln eines Projekts beendet Fastra noch laufende
  Git-Vorschauen sofort mit einer Erklärung. Insbesondere die erste noch
  ungeladene Diff-Vorschau bleibt nicht mehr mit einer Ladeanzeige stehen,
  wenn ihr abgebrochener Prozess keine verwertbare Antwort mehr liefert.
- Blob- und Diff-Vorschauen verwenden einen gemeinsamen fensterlokalen
  Auftragshelfer. Jeder Lauf erhält eine eindeutige Identität, gebunden an
  Tab, Dokument, Anfrage und Projektstand. Ein alter Lauf kann dadurch auch
  nach A–B–A-Wechseln im selben Vorschauplatz kein Ergebnis mehr übernehmen.

### Qualitätssicherung

- Kontrollierte Git-Prozessantworten prüfen Schließen, Projektwechsel,
  wiederverwendete Vorschauplätze, wiederholte Anfragen, Fehler und Abbruch
  für Blob- und Diff-Vorschauen sowie die Unabhängigkeit zweier Fenster.

## [v1.118.7] — 2026-09-05

### Behoben

- „Dokument prüfen“ folgt wie Formatieren der effektiven Formatwahl:
  Manuelles JSON aktiviert die Prüfung auch in Textdateien; „Reiner Text“
  deaktiviert sie auf JSON-Dateien. Auch endungslos erkanntes XML und SVG
  werden als XML geprüft. Menüangebot und ausgeführter Prüfmodus verwenden
  dieselbe typisierte Auflösung; die Fähigkeitenabfrage führt keinen Parser aus.
- Bei JSON als effektivem Format behalten `.4dform`-Dateien ihre zusätzliche
  Schema-Prüfung. Gewähltes 4D aktiviert Strukturhinweise unabhängig von der
  Endung; tool4d bleibt gespeicherten `.4dm`-Methoden vorbehalten. Ein späteres
  tool4d-Ergebnis wird nach einem Wechsel zu einem anderen Format verworfen.

### Qualitätssicherung

- Die Formatmatrix prüft manuelle Wahl, Inhaltserkennung, SVG/XML-Sonderendungen,
  Formular-Schema, 4D-Strukturhinweise und schreibgeschützte Sonderansichten.
  Der bestehende tool4d-Test erfasst zusätzlich Format- und Schreibschutzwechsel.

## [v1.118.6] — 2026-09-05

### Behoben

- Die Ordner- und Projektsuche erklärt direkt beim hervorgehobenen
  Suchen-Knopf, dass auch ein oder zwei Zeichen per Klick oder Return gesucht
  werden können. Nach einem abgeschlossenen Lauf ohne Treffer meldet die
  Suchmaske den Abschluss; sie fordert nicht erneut zur Kurzsuche auf.
  Veraltete Ergebnisse erhalten einen eigenen Hinweis.
- Ein noch wartender Live-Auslöser verwirft keine unmittelbar zuvor per Klick
  oder Return gestartete Ordnersuche mehr. Neue Sucheingaben entwerten die
  vorherigen Ergebnisse weiterhin sofort.

### Qualitätssicherung

- Ein Regressionstest prüft manuelle Kurzsuchen mit einem und zwei Zeichen
  sowie ohne Treffer über die Live-Verzögerung hinweg. Der Fenster-Selbsttest
  `searchoptions` prüft Maus und Return bei Mindestbreite sowie die Hinweise
  für abgeschlossene Suchen, veraltete Ergebnisse, leere Eingaben und fehlende
  Suchordner.

## [v1.118.5] — 2026-09-04

Zwei Befunde aus dem Arbeitsbetrieb mit v1.117.2 (2026-09-04), beide auf
dieselbe Wurzel zurückgeführt und mit einem Selbsttest belegt.

### Behoben

- **Der rote Schließen-Knopf des Hauptfensters löst die Tabs jetzt wie ⌘W
  auf.** SwiftUI stellt für das Startfenster seinen eigenen Fenster-Delegate;
  der rote Knopf schloss das Fenster deshalb an Fastra vorbei — ohne Rückfrage
  bei ungesicherten Änderungen und ohne die Tabs zu entfernen. Der Workspace
  behielt alle Tabs, und sobald macOS dieselbe Szene wieder anzeigte
  (Finder-Doppelklick, Dock-Klick), standen sie wieder da. Das wieder
  angezeigte Fenster hatte zudem seinen Eintrag in der Fenster-Registry beim
  Schließen verloren und bekam ihn nicht zurück: Es zählte nicht mehr als
  Dokumentfenster, und eine per Doppelklick geöffnete Datei erschien in zwei
  Fenstern unterschiedlicher Größe — einmal im wieder angezeigten Hauptfenster
  mit dem alten Tab, einmal in einem neuen Fenster. Der Knopf fragt jetzt wie
  ⌘W nach, fährt den Workspace in den Willkommens-Zustand und schließt dann;
  ein wieder angezeigtes Fenster meldet sich beim Schlüsselfenster-Wechsel
  erneut in der Registry an.
- **⌘S ohne eindeutiges Zieldokument ist nicht mehr lautlos.** Fehlte dem
  Vorderfenster die Registry-Zuordnung (derselbe Verlust wie oben), verpuffte
  „Speichern" ohne Ton, Dialog oder Änderung am Punkt — die Datei blieb
  ungespeichert, und die Änderungen waren nach dem Neustart weg. Jetzt ertönt
  der Systemton wie bei ⌘W; die Wiederanmeldung oben beseitigt die Ursache,
  der Rückfall über die Titelbrücke aus v1.118.3 bleibt als zweites Netz.

### Qualitätssicherung

- Neuer Fenster-Selbsttest `finderreopen`: Datei im Hauptfenster öffnen,
  ungesichert per rotem Knopf schließen (Rückfrage muss kommen, „Abbrechen"
  lässt das Fenster stehen), dann ohne Sichern schließen, das Öffnen-Ereignis
  wie nach einem Finder-Doppelklick an SwiftUIs App-Delegate zustellen und die
  Fenster zählen; danach alle Fenster schließen und den Dock-Klick zustellen.
  Gegen v1.117.2 ausgeführt zeigte der Test die Datei in zwei Fenstern
  (1100×1308 und 1496×900) und das wieder angezeigte Hauptfenster ohne
  Registry-Eintrag; auf diesem Stand läuft er grün. Der Test braucht keine
  App-Aktivierung.

## [v1.118.4] — 2026-09-04

Code-Review vom 2026-09-04 abgearbeitet (ein Fund, behoben).

### Behoben

- **Ein Trefferklick auf eine Funddatei bekommt nach deren Umbenennung nicht
  mehr das Ergebnis der umbenannten Datei gemeldet.** Ein wartender
  Ordner-Sprung liegt unter dem Pfad seiner Funddatei. Benannte die
  Seitenleiste die Datei während des Ladens um, las derselbe Lesevorgang
  anschließend den neuen Pfad zu Ende — rechnete aber weiterhin den Wartenden
  des alten Pfads ab. Klickte man den noch sichtbaren Treffer des alten Pfads
  erneut, meldete Fastra diesem neuesten Auftrag „geöffnet", obwohl seine
  eigene Datei nie gelesen worden war; der Sprung fiel danach am
  URL-Abgleich aus, und der Cursor landete nirgends. Der Lesevorgang gibt
  seine Zuständigkeit für den alten Pfad jetzt ab, sobald ihn eine
  Umbenennung umhängt, und der wartende Sprung bekommt einen eigenen
  Lesevorgang auf seinem eigenen Pfad. Der umbenannte Tab lädt davon
  unberührt fertig.

## [v1.118.3] — 2026-09-03

### Behoben

- **Ein verbliebenes Dokumentfenster verliert nach Mehrfensterbetrieb weder
  `⌘W` noch seinen Eintrag im Fenster-Menü.** Ein sichtbares Fenster konnte
  ohne Eintrag in der zentralen Workspace-Zuordnung zurückbleiben. Dann fand
  der Tastaturweg kein sicheres Zieldokument und quittierte `⌘W` nur mit dem
  Systemton; die weiterhin montierte Titelbrücke wurde nicht zur Reparatur
  herangezogen. Die Registry stellt diese Zuordnung samt Schließen-Handler
  nun aus der Titelbrücke wieder her. Der Fenster-Menü-Abgleich baut außerdem
  vollständig verlorene Einträge neu auf und entfernt Einträge bereits
  ausgeblendeter Fenster, statt nur vorhandene Punkte in eine neue
  Menüinstanz zu verschieben. Der echte Mehrfenster-Selbsttest nimmt zuvor
  denselben Ablauf aus Bildablage, Texteingabe und wiederholtem Rückgängig:
  Die erzeugte Bilddatei verschwindet dabei weiterhin absichtlich, ohne die
  Fensterbindung zu beschädigen; anschließend schließen Fenster und `⌘W`
  korrekt.

## [v1.118.2] — 2026-09-03

Code-Review vom 2026-09-03 abgearbeitet (ein Fund, behoben).

### Behoben

- **Eine Datei, die während ihres ersten Ladens in der Seitenleiste
  umbenannt wird, bleibt nicht mehr dauerhaft im Ladezustand.** Die
  Umbenennung hängte den Lade-Platzhalter auf den neuen Pfad um; der
  laufende Read kam mit der alten URL zurück, `loadFile` verwarf ihn und
  ließ Spinner, Lade-Generation und Platzhalter stehen — ein erneutes Öffnen
  fand nur den ladenden Tab. Erkennt der Read jetzt seinen eigenen
  Platzhalter unter einer anderen URL, startet er sich für den neuen Pfad
  neu und meldet erst dessen Ergebnis. Regressionstest mit angehaltenem Read
  und Umbenennung dazwischen.

## [v1.118.1] — 2026-09-02

Code-Review vom 2026-09-02 abgearbeitet (vier Funde, alle behoben).

### Behoben

- **Ein verspäteter Vorschau-Read landet nicht mehr im recycelten Tabplatz
  einer anderen Datei.** Beim schnellen Durchsehen der Änderungen-Liste —
  Datei, dann Diff, dann wieder Datei — setzte die Diff-Vorschau die
  Lade-Generation des wiederverwendeten Platzes zurück; die nächste Datei
  bekam dieselbe Nummer wie der noch laufende Read der ersten, und dessen
  Inhalt konnte unter Titel und Pfad der neuen Datei erscheinen (oder deren
  Platzhalter verwerfen). Die Generation wird beim Recyceln jetzt
  hochgezählt, und `loadFile` bindet jede Übernahme zusätzlich an
  Dokument-ID und URL des eigenen Platzhalters. Regressionstest mit drei
  Klicks ohne Freigabe des Main-Threads.
- **Die Tab-Untermenüs im Fenster-Menü überleben einen Menü-Neuaufbau auch
  ohne späteres Titel-Update.** Der Umzug in die neue Menü-Instanz lief
  bisher nur beim nächsten Update der Fenster-Titelbrücke; bis dahin
  fehlte die Fenster- und Tab-Navigation. Der `AppDelegate` stößt den
  Abgleich jetzt bei jeder Menüänderung und App-Aktivierung an — gebündelt
  wie der Sparkle- und der Soft-Wrap-Eintrag. Einträge, deren altes Menü
  AppKit bereits freigegeben hat, ziehen ebenfalls um.
- **Nach dem Umzug stehen die Fenster in ihrer bisherigen Reihenfolge.** Die
  Einträge lagen in einem Wörterbuch ohne zugesicherte Reihenfolge; ein
  eigenes Reihenfolge-Array hält jetzt die Anlage-Reihenfolge, auch bei
  einem halb umgezogenen Abschnitt. Der Test vergleicht die vollständige
  Titelfolge statt einer Menge.
- **Hilfe:** Der Absatz „Mehrere Dateien auf einen Schlag" beschrieb den
  Einfachklick noch als Datei-Vorschau; er zeigt seit v1.118.0 den Diff.
  In beiden Sprachen berichtigt.

## [v1.118.0] — 2026-09-02

### Geändert

- **Einfachklick in der Änderungen-Liste zeigt den Diff, Doppelklick öffnet
  die Datei.** Bisher öffnete der Einfachklick die Datei als Vorschau und der
  Diff war nur über das Kontextmenü erreichbar. Jetzt landet der Diff der
  Zeile im kursiv beschrifteten Vorschau-Tab, den der nächste Einfachklick
  wiederverwendet; der Doppelklick öffnet die Datei dauerhaft und übernimmt
  dabei den Tabplatz der Diff-Vorschau, statt sie daneben stehen zu lassen.
  „Änderungen anzeigen (Diff)“ und „Datei öffnen“ im Kontextmenü öffnen
  weiterhin dauerhafte Tabs; für gelöschte Dateien lädt der Doppelklick die
  letzte Git-Version schreibgeschützt. Die Hilfe beschreibt das neue
  Verhalten in beiden Sprachen (Produktentscheidung 2026-09-02).

### Qualitätssicherung

- Zwei neue Unit-Tests belegen die Vorschau-Semantik des Diff-Tabs und die
  Platzübernahme durch den Doppelklick; der Fenster-Selbsttest
  `gitmultidiscard` klickt nun doppelt und prüft, dass keine Diff-Vorschau
  verwaist.

## [v1.117.2] — 2026-09-02

Code-Review vom 2026-09-02 abgearbeitet (acht Funde, alle behoben).

### Behoben

- **Die Tab-Untermenüs überleben einen Neuaufbau des Fenster-Menüs.** SwiftUI
  baut das App-Menü nach dem Start noch einmal neu; wechselte dabei die
  Menü-Instanz, blieben die Einträge am alten, unsichtbaren Menü hängen.
  `WindowsMenuTabs` zieht sie jetzt samt Trenner um. Die frühere doppelte
  Registrierung über `NSApp.addWindowsItem` in `DocumentWindowController`
  entfällt; das Menü pflegt nur noch ein Weg.
- **VoiceOver kündigt die Git-Symbolknöpfe als „Änderungen bereitstellen“,
  „Aus Bereitstellung nehmen“ und „Änderungen verwerfen“ an.** Der
  Tooltip-Overlay setzt keinen Accessibility-Text; die Knöpfe tragen jetzt
  eine eigene Beschriftung. Die Tooltips dieser drei Knöpfe waren außerdem
  nicht lokalisiert.
- **Der deaktivierte Fetch-Knopf zeigt seinen Tooltip.** Er nutzt jetzt wie
  die anderen Git-Knöpfe `fastraHelp` statt `.help`, das auf deaktivierten
  Bedienelementen nichts anzeigt.
- **Ein veralteter Ordner-Sprung löscht den Hinweis des neuesten Sprungs
  nicht mehr.** Der Folgeauftrag, den `loadFolderMatchFile` für einen
  geänderten Snapshot startet, räumte `folderNavigationNotice` ab, bevor der
  Generations-Guard ihn verwarf. Löschen steht jetzt hinter dem Guard;
  Regressionstest mit drei überlappenden Aufträgen.
- **`release.sh` vergisst die DMG-Gerätekennung nicht mehr bei einem
  Prüffehler.** Die Zugehörigkeitsprüfung unterscheidet jetzt eigenes
  Gerät, nachweislich fremdes Gerät und gescheiterte Prüfung
  (`hdiutil info`-Fehler, unlesbare Plist); nur der zweite Fall leert
  `ATTACHED_DEV`. Vorher konnte der Exit-Trap ein noch eingehängtes Image
  nicht mehr aushängen.
- **Der tabflood-Selbsttest hinterlässt kein Testverzeichnis mehr.** Sein
  `defer` lief nie, weil `finish` per `exit()` endet; das Verzeichnis räumt
  jetzt `finish` selbst auf.

### Geändert

- **Die Ordnerliste des Suchdialogs baut im Scroll-Zweig nur sichtbare Zeilen
  auf** (`LazyVStack`) und schlägt das Häkchen je Zeile in einem einmal
  gebauten Index nach statt per Suche über das ganze Array.

## [v1.117.1] — 2026-09-01

### Behoben

- **Die Tab-Untermenüs im Fenster-Menü erscheinen jetzt auch in
  wiederhergestellten Sitzungen.** Beim App-Start existiert das
  Fenster-Menü noch nicht; der Aufbau war an Titeländerungen gebunden und
  kam danach nie wieder zum Zug — das Menü zeigte nur AppKits einfachen
  Fenster-Eintrag ohne Tabs. Der Aufbau läuft jetzt bei jedem
  Fenster-Update und versucht es beim Start erneut, bis das Menü da ist.
- **Dokumentfenster stehen nicht mehr doppelt im Fenster-Menü.** AppKits
  automatischer Eintrag entfällt zugunsten des Tab-Untermenü-Eintrags;
  das Häkchen am Schlüsselfenster übernimmt der eigene Eintrag. Der
  `sessionrestore`-Selbsttest prüft beides am echten Startpfad.

## [v1.117.0] — 2026-09-01

### Neu

- **Ein Zähler-Knopf neben der Tab-Leiste zeigt die Anzahl der offenen Tabs
  des Fensters.** Ein Klick öffnet ein Menü mit allen Tabs (aktiver mit
  Häkchen, ungespeicherte mit Dirty-Punkt) zum direkten Springen — nützlich,
  sobald die scrollende Leiste nicht mehr alle Tabs gleichzeitig zeigt.

## [v1.116.0] — 2026-09-01

### Behoben

- **Viele offene Tabs sprengten das Seitenleisten-Layout.** Die
  „GEÖFFNET“-Liste wuchs als ungebremste Liste mit jedem Tab weiter,
  verdrängte erst den Dateibaum und drückte schließlich Tab-Leiste und
  Fensterkopf aus dem sichtbaren Bereich. Die Liste ist ersatzlos entfernt;
  der neue Fenster-Selbsttest `tabflood` prüft die Layout-Invariante mit
  40 Tabs (feste Seitenleisten-Elemente bleiben sichtbar).
- **Gleiche Fehlerklasse im Suchdialog vorsorglich behoben:** Die Liste
  „Zuletzt verwendete Ordner“ wächst mit jedem hinzugefügten Ordner
  unbegrenzt und hätte den fest bemessenen Dialog genauso gesprengt. Ab
  acht Einträgen scrollt sie jetzt in fester Höhe.

### Neu

- **Das Fenster-Menü zeigt pro Dokumentfenster ein Untermenü mit allen
  offenen Tabs.** Der aktive Tab trägt ein Häkchen, ungespeicherte den
  Dirty-Punkt; ein Klick holt das Fenster nach vorn und wählt den Tab. Das
  schließt die Lücke der entfernten Seitenleisten-Liste — besonders über
  Fenstergrenzen hinweg.

## [v1.115.0] — 2026-09-01

### Geändert

- **Der Branch-Bereich der Seitenleiste hat jetzt zwei Zeilen.** Oben stehen
  Branch-Wechsler und Remote-Vergleich, darunter die Aktions-Knöpfe mit mehr
  Abstand und Platz für künftige weitere Knöpfe. Eine einzige Zeile war schon
  bei kurzen Branch-Namen voll und bei langen nie ausreichend.
- **Das Filterfeld „Dateien filtern“ sitzt jetzt kompakt rechts neben dem
  Projektnamen.** Es bleibt bewusst schmal und wächst mit einer breiter
  gezogenen Seitenleiste; die Zählerzeile „N von M Dateien“ erscheint
  weiterhin über dem Baum. Das Schließen-X der Kopfzeile entfällt — es bot
  keinen Vorteil, „Projektansicht schließen“ bleibt im Rechtsklickmenü.
- **Tooltips erscheinen jetzt auch auf deaktivierten Knöpfen.** SwiftUI
  unterdrückt Tooltips deaktivierter Bedienelemente; eine AppKit-Brücke
  (`fastraHelp`) zeigt sie trotzdem — gerade ein ausgegrauter Bild-Knopf
  (Pull, Fetch, Commit, Push) muss erklären, was er täte.

## [v1.114.0] — 2026-09-01

### Geändert

- **Die Anzahl geänderter Dateien steht jetzt als Badge direkt auf dem
  Änderungen-Tab der Seitenleiste.** So ist sie auch sichtbar, während der
  Dateien- oder Graph-Tab offen ist. Die Zahl zählt jede Datei einmal, egal ob
  ihre Änderung bereitgestellt ist oder nicht; Tooltip und VoiceOver nennen sie
  ausgeschrieben. Die bisherigen Zähler-Kapseln in den Abschnittsköpfen
  „BEREITGESTELLT“ und „ÄNDERUNGEN“ entfallen dafür.

## [v1.113.19] — 2026-09-01

### Behoben

- **Schnelle Folge-Sprünge zu Treffern derselben noch ungeöffneten Datei
  führen jetzt den neuesten Sprung aus.** Beide Aufträge teilen den laufenden
  Dateiread, statt dass der zweite Sprung dessen Platzhalter entwertet und
  anschließend selbst verloren geht.
- **Hinweise zu ungesicherten Funddateien verschwinden beim nächsten
  erfolgreichen Sprung und nennen die zwei wirksamen Abläufe.** Ohne Speichern
  schließen erlaubt den erneuten Sprung; nach dem Speichern ist wegen des
  geänderten Plattenstands eine neue Suche nötig.
- **Der Release-Lauf unterscheidet einen Gerätewechsel von einem blockierten
  eigenen DMG-Mount.** Beide Abbrüche nennen jetzt die tatsächliche Ursache,
  statt jeden Detach-Fehler als fremd gewordene Geräteidentität zu melden.

## [v1.113.18] — 2026-08-31

### Behoben

- **Mehrere schnelle ⌘G-/Pfeil-Eingaben bewegen die Ordner-Treffer-Auswahl
  jetzt um je einen Treffer weiter.** Die Navigation merkt ihr Ziel synchron
  vor, statt jeden Nachfolger aus dem erst asynchron bestätigten Index zu
  berechnen.
- **Die Pfeiltasten navigieren in der fokussierten Trefferliste wieder.** Die
  Listenansicht verarbeitete Pfeiltasten intern, ohne die Treffer-Navigation
  auszulösen; verdeckt wurde das vom Return-Kürzel des „Nächster"-Buttons.
  Der `navmatch`-Selbsttest prüft die Listennavigation jetzt mit Pfeil-runter,
  sodass der Button-Shortcut den Sprung nicht mehr ersatzweise liefern kann.
- **Nur ein echter Plattenstand-Konflikt verwirft die Ordner-Trefferbasis.**
  Ein Sprung in eine noch ladende Funddatei lässt die gültigen Ergebnisse
  stehen; eine mit ungesicherten Änderungen geöffnete Funddatei bekommt einen
  eigenen Hinweis statt der wirkungslosen Aufforderung, erneut zu suchen.
- **Ersetzungen im Datei-Bereich aktualisieren die erkannte Sprache auch bei
  ähnlich langem neuen Inhalt.** „Alle ersetzen" und Einzel-Ersetzen erzwingen
  die Inhaltserkennung jetzt wie der Geöffnet-Bereich; zugleich entfällt die
  unnötige Längenberechnung für Tabs ohne Inhaltserkennung.
- **Die 4D-Makro-Discovery kann nicht mehr an untergeschobenen
  Spezialdateien hängen bleiben.** Makro-XMLs, `dependencies.json` und
  Info.plists werden nicht blockierend geöffnet, nur als reguläre Dateien
  akzeptiert und in fester Größe gelesen; auch die Projektwurzel-Suche hält
  jetzt das gemeinsame Eintragsbudget ein.
- **Der Release-Lauf bricht sichtbar ab, wenn das RW-Image nicht aushängbar
  ist.** Vorher konvertierte er das weiter eingehängte Image und der
  Aufräum-Trap kannte das Gerät nicht mehr.

## [v1.113.17] — 2026-08-30

### Behoben

- **Ordner-Treffer prüfen auch bei bereits geöffneten Dateien den aktuellen
  Plattenstand.** Ein noch nicht zugestelltes Fremdänderungs-Ereignis kann
  dadurch keinen veralteten Treffer-Sprung mehr freigeben.
- **Das Makro-Quellenlimit beendet die Komponentensuche nicht mehr vor einer
  späteren brauchbaren Komponente.** Das gemeinsame Eintragsbudget begrenzt
  zugleich auch die Suche in Programme- und Sprachordnern.

## [v1.113.16] — 2026-08-30

### Behoben

- **Schnell wechselnde Ersetzungsvorschauen bleiben auch über einen gekappten
  Zwischenstand hinweg serialisiert.** Ein noch laufender, nicht kooperativ
  abbrechbarer Diff endet jetzt sicher, bevor der nächste vollständige Diff
  beginnt.

## [v1.113.15] — 2026-08-30

### Behoben

- **Die Ersetzungsvorschau zeigt keine unvollständige Trefferbasis mehr als
  vollständigen Dokumentvergleich.** Gekappte Treffer werden verständlich
  erklärt; schnell aufeinanderfolgende, nicht kooperativ abbrechbare
  Diff-Berechnungen laufen außerdem nacheinander statt gleichzeitig.
- **Ordner-Treffer öffnen nur noch den exakt durchsuchten Dateistand.** Fastra
  prüft den Snapshot vor dem Aktivieren oder Veröffentlichen des Tabs, verwirft
  überholte Sprünge und fordert sichtbar zu einer neuen Suche auf. Dateien
  oberhalb der 32-MiB-Grenze des navigierbaren Editors werden bereits bei der
  Suche mit dem zutreffenden Grund übersprungen.
- **Direkte Ersetzungen in geöffneten Tabs erkennen einen vollständigen
  Formatwechsel sofort.** Damit aktualisieren sich Sprache und Dokumentformat
  auch dann, wenn alter und neuer Inhalt fast gleich lang sind.
- **Abgebrochene Recovery-Journal-Schreibvorgänge hinterlassen keine
  namenlosen Reste mehr.** Temporäre Journale tragen Prozess und Startkennung;
  Fastra entfernt beim nächsten Start ausschließlich Fragmente nachweislich
  beendeter Besitzer.
- **Der Release-Bau hängt keine wiederverwendete Gerätenummer aus.** Unmittelbar
  vor jedem DMG-Detach prüft das Skript, ob das Gerät weiterhin zum eigenen
  beschreibbaren Image gehört.
- **Ein zusätzliches Dokumentfenster behält auch bei einem Start im Hintergrund
  Größe und Einfügepunkt.** Die Rahmenkorrektur hängt nicht mehr von einem
  ausbleibenden Key-Window-Ereignis ab; der Editor legt seinen ersten Cursor
  an, ohne dafür einem anderen Fenster den Tastaturfokus zu nehmen.
- **Ein schnelles zweites Return in der Suchmaske springt zuverlässig zum
  nächsten Treffer.** Fastra wiederholt den Fokuswechsel vom Suchfeld zur
  Trefferliste, falls SwiftUI den ersten Fokuswunsch vor dem Layout verwirft.

### Verbessert

- **Die 4D-Makrosuche begrenzt nun auch die geprüften Verzeichniseinträge.** Ein
  gemeinsames Budget von 4096 Einträgen schützt Projekt-, Komponenten- und
  Makroordner, bevor ein gültiger XML-Katalog gefunden wird.
- **Trefferhervorhebung in der Ordnersuche fragt auf dem UI-Thread keine
  Dateimetadaten mehr ab.** Bereits kanonische Ergebnis-URLs werden nur noch
  rein lexikalisch standardisiert.

## [v1.113.14] — 2026-08-29

### Behoben

- **Eine verspätete Spracherkennung überschreibt nicht mehr den Stand eines
  inzwischen direkt geänderten Puffers.** Neben Tab und Dokument bindet Fastra
  jedes Analyseergebnis jetzt an die genaue Inhaltsgeneration. Das schützt
  besonders ungespeicherte, endungslose Tabs, die „Alle ersetzen“ außerhalb
  des aktiven Editor-Bindings verändert.

## [v1.113.13] — 2026-08-29

### Behoben

- **Die Inhaltserkennung hält ihre 64-KiB-Grenze auch bei komplexem Unicode
  ein.** Die Probe endungsloser, ungespeicherter Dokumente wird jetzt an einer
  gültigen UTF-8-Skalargrenze abgeschnitten. Ein einzelner Graphemcluster aus
  sehr vielen Kombinationszeichen kann dadurch nicht mehr weit mehr Inhalt als
  vorgesehen in die Hintergrundanalyse tragen; der Detektor weiß außerdem, ob
  die Probe das vollständige Dokument enthält.

## [v1.113.12] — 2026-08-29

### Verbessert

- **Das 4D-Makro-Quellenlimit beendet die Suche jetzt am letzten benötigten
  Fundort.** Sind die höchstens 256 Quellen bereits durch höher priorisierte
  Projektkomponenten belegt, durchsucht Fastra nicht mehr zusätzlich die
  Benutzer- und Programme-Ordner. Die verknüpfte `dependencies.json` wird
  außerdem wie eine Makro-XML auf höchstens 8 MiB begrenzt.

## [v1.113.11] — 2026-08-29

### Behoben

- **Seitenleisten stellen ihre Scrollposition auch bei einer frühen
  Layoutmeldung zuverlässig wieder her.** Der AppKit-Beobachter unterdrückt
  Aufbaupositionen jetzt bereits vor dem verzögerten Wiederherstellungslauf;
  ein kurzer Wechsel zu Änderungen oder Verlauf setzt einen weit nach unten
  gescrollten Dateibaum dadurch nicht mehr auf den Anfang zurück.

## [v1.113.10] — 2026-08-29

### Verbessert

- **Suchen über viele Dateien oder geöffnete Tabs bereiten das Suchmuster nur
  noch einmal pro Lauf vor.** Ordnersuche, Geöffnet-Suche, Vorschau und
  Mehrdatei-Apply verwenden denselben unveränderlichen RegEx- und
  Ersetzungsplan für alle Eingaben. Die Treffer- und Ersetzungssemantik bleibt
  unverändert; große Eingabemengen vermeiden die bisherige Kompilierarbeit pro
  Datei oder Tab.

## [v1.113.9] — 2026-08-29

### Behoben

- **Ordner-Treffer springen nicht mehr in einen inzwischen abweichenden
  Dokumentstand.** Die Suche liefert kanonische Datei-URLs und den gelesenen
  Snapshot aus dem Hintergrundlauf mit. Trefferklick, Ordner-Apply,
  Rückgängig und anschließendes Tab-Nachladen vergleichen diese Werte auf dem
  Main-Thread nur noch im Speicher. Ein atomar ersetzter, noch ladender oder
  ungespeichert bearbeiteter Ziel-Tab erhält keinen veralteten Sprung.

## [v1.113.8] — 2026-08-29

### Behoben

- **Ein Prozess- oder Stromausfall lässt keinen anonymen Dateistand aus einem
  atomaren Speichervorgang zurück.** Fastra synchronisiert vor jedem Namenstausch
  ein Recovery-Journal mit Ziel, Temp-Pfad, Cleanup-Pfad, Dateiidentitäten und
  Inhaltsprüfsummen. Der nächste App-Start ordnet unveränderte Fassungen zu,
  nennt ihre tatsächlichen Pfade und löscht bei einem unklaren Stand keine
  davon.

## [v1.113.7] — 2026-08-29

### Behoben

- **Sehr große Dateien öffnen ohne einen versteckten Scan bis zum Dateiende.**
  Fastra begrenzt die automatische Binär- und Encoding-Erkennung auf die ersten
  1 MiB plus höchstens drei UTF-8-Randbytes. CP1252 und Latin-1 bleiben dabei
  mit ihrem tatsächlichen Encoding abschnittsweise lesbar; ein an der Grenze
  geteilter UTF-8-Skalar wird nicht als Legacy-Encoding fehlgedeutet.

## [v1.113.6] — 2026-08-29

### Behoben

- **Schnelle Abschnittswechsel lassen keine überholten Datei-Lesevorgänge mehr
  im Hintergrund weiterlaufen.** Die Hex- und Großdateiansicht beendet den
  vorherigen Task beim nächsten Slider-Schritt; Byte- und Textreader prüfen den
  Abbruch vor Öffnen, Seek, Read, Schlussprüfung und Dekodierung.

## [v1.113.5] — 2026-08-29

### Behoben

- **Die vollständige Ersetzungsvorschau blockiert bei großen Dokumenten nicht
  mehr die Oberfläche.** Fastra berechnet Nachher-Text und Zeilen-Diff jetzt
  abbrechbar im Hintergrund und übernimmt nur das Ergebnis derselben Dokument-
  und Treffergeneration. Feste Grenzen für Textgröße, Zeilenzahl und den
  unterschiedlichen Diff-Mittelteil verhindern unkontrollierten Speicher- oder
  Rechenaufwand; bei Überschreitung erklärt das Sheet die Grenze und lässt
  „Alle ersetzen“ gesperrt.

## [v1.113.4] — 2026-08-29

### Behoben

- **Abschnittsansichten zeigen nach einem gleichzeitigen Fremdwrite keine
  unvollständigen oder gemischten Dateiseiten mehr.** Hex- und große
  Textdateien binden jeden Read an die beim Öffnen erfasste Dateigröße und
  vergleichen danach Inode, Größe sowie Änderungszeiten erneut. Eine
  Verkürzung oder ein gleich langer In-place-Write verwirft den gesamten
  Abschnitt mit einem Hinweis auf „Von Festplatte neu laden“.

## [v1.113.3] — 2026-08-29

### Behoben

- **Die Inline-Ersetzungsvorschau funktioniert auch im Bereich „Geöffnet“
  und zeigt nie den alten Debounce-Stand.** Der Bereich speichert seine
  Treffer pro offenem Tab, während die Vorschau bisher nur die dort
  absichtlich leere Datei-Trefferliste las. Sie löst ihre Quelle jetzt über
  den aktiven Tab auf und verlangt dieselbe aktuelle Optionsbindung wie
  Navigation und „Alle ersetzen“; nach Tippen oder einem Optionswechsel
  verschwindet der alte Vorschauinhalt bis zum frischen Suchergebnis.

## [v1.113.2] — 2026-08-29

Sechs Fixes aus dem Code-Review vom 2026-08-29; der siebte Fund
(Abbruchsignal durch die Diff-Pipeline) steht als eigene Etappe in der
ROADMAP.

### Behoben

- **Der Element-Picker ist wieder ohne vorheriges RegEx-Einschalten
  erreichbar.** Seit dem Klartext-Default (v1.113.0) war sein Knopf bei
  ausgeschaltetem RegEx deaktiviert — die dokumentierte automatische
  Aktivierung („der Element-Picker schaltet den Modus selbst ein") fehlte im
  UI. Der Knopf bleibt jetzt im Klartext-Modus bedienbar und schaltet den
  RegEx-Modus beim Öffnen automatisch ein, wie es die RegEx-Vorlagen schon
  tun und Hilfe/Changelog es beschreiben.
- **Ein verzögertes Nachzeichnen malt keine veralteten Suchtreffer mehr.**
  Nach einem Edit blieben die Datei-/Geöffnet-Treffer absichtlich im Modell
  stehen (keine blinkende Trefferzahl); der gedrosselte Scroll-Relay und ein
  Editor-Remount zeichneten diese alten Bereiche aber bis zum Ende des
  neuen Suchlaufs erneut — an Positionen des alten Textstands. Die
  Live-Anzeige verlangt jetzt dieselbe Freigabe wie „Alle ersetzen"
  (Trefferbasis gehört zu den aktuellen Suchoptionen).
- **Eine verspätete tool4d-Completion kann die Makro-Sperre eines neueren
  Laufs nicht mehr löschen.** Nach Home oder Fensterschluss lief der alte
  Engine-Lauf im Hintergrund weiter; seine Completion setzte die gemeinsame
  Sperre zurück und erlaubte damit einen weiteren parallelen Lauf desselben
  Fensters. Engine-Läufe tragen jetzt eine Lauf-Identität, und nur die
  Completion des aktuell registrierten Laufs darf die Sperre freigeben.
- **„Ersetzen"/„Alle ersetzen" im Geöffnet-Bereich bricht die
  Makro-Nachbearbeitung des betroffenen Tabs ab.** Die programmgesteuerte
  Inhaltsänderung lief am Editor-Binding und damit an dessen Makro-Abbruch
  vorbei; Diff-Berechnung und Makro-Sperre blieben bis zum Rechenende
  aktiv, obwohl dieselbe Änderung beim Tippen sofort abbricht.
- **Ein In-place-Fremdwrite im letzten Aufräumfenster des atomaren
  Speicherns bleibt erhalten.** Schrieb ein Fremdprozess über einen offenen
  Deskriptor in die verdrängte Inode, nachdem deren Inhalt zuletzt geprüft
  war, bestand der unveränderte Gerät/Inode-Vergleich und das Aufräumen
  löschte den fremden Stand mit. Das Löschen ist jetzt an den zuletzt
  verifizierten Versionsstand (Größe, mtime) gebunden; bei Abweichung wird
  der Name zurückgestellt und Recovery gemeldet.
- **Der Release-Lauf kann kein fremdes „Fastra"-Volume mehr auswerfen.** Der
  EXIT-Trap von `release.sh` hängte das RW-Volume über seinen Mountpfad aus;
  nach dem eigenen Detach konnte während der minutenlangen Notarisierung ein
  fremdes gleichnamiges Volume denselben Pfad belegen und wurde dann vom
  Trap ausgeworfen — und ein früher Fehler in der Mountpunkt-Auswertung ließ
  das eigene Volume hängen. Aufgeräumt wird jetzt ausschließlich über die
  beim Attach gemerkte Geräteidentität (dev-entry), die nach dem eigenen
  Detach gelöscht wird; ein Test führt den echten Trap-Code gegen ein
  protokollierendes Fake-hdiutil aus.

## [v1.113.1] — 2026-08-28

### Behoben

- **Nach Tippen in eine Rechteckauswahl blinkt in jeder Zeile ein Cursor.**
  Bisher bekam bei einer Auswahländerung mit vielen Cursorn auf einmal nur
  eine Selektion pro Aktualisierungslauf ihre Cursor-Anzeige — nach dem
  Tippen in ein Rechteck fehlten dadurch fast alle Cursor, vereinzelt stand
  einer an veralteter Position; die Texteingabe selbst war korrekt
  (v1.113.0). Ursache war eine
  Kurzschluss-Auswertung in der Cursor-View-Aktualisierung des Editors;
  jetzt wird jede Selektion in jedem Lauf positioniert.

## [v1.113.0] — 2026-08-28

### Geändert

- **Neue Suchen starten im Klartext-Modus; RegEx ist ein bewusster
  Opt-in.** Der RegEx-Schalter stand seit der Demo-Phase beim App-Start
  immer auf „an“ — eine Klartext-Suche mit Sonderzeichen fand dann
  scheinbar grundlos nichts. Der schon damals
  dokumentierte Ziel-Default „RegEx aus“ gilt jetzt: Wer RegEx kennt,
  schaltet es ein; RegEx-Vorlagen und der Element-Picker aktivieren den
  Modus weiterhin automatisch.

### Behoben

- **Tippen in eine Rechteckauswahl zerreißt die Zeilen nicht mehr.** Beim
  Ersetzen mehrerer nicht-leerer Bereiche (ein Bereich pro Rechteckzeile)
  verrechnete der Editor die Verschiebung der übrigen Cursor — jeder tiefere
  Cursor sammelte den Fehler aller vorigen Ersetzungen auf und stand danach
  mitten in seiner Zeile; jeder weitere Tastendruck fügte dort ein. Die Cursor bleiben
  jetzt hinter ihrer
  jeweiligen Ersetzung; Regressionstests decken Tippen, Rechteck-Backspace
  und wiederholtes Einrücken ab.
- **Kein Absturz mehr beim Zeichnen veralteter Suchtreffer-Markierungen.**
  Schrumpfte das Dokument nach einer Live-Suche (etwa durch Rechteck-Backspace
  über alle Zeilen), zeigten die statisch gemerkten Treffer-Bereiche hinter
  das Dokumentende; der nächste Zeichenzyklus brach die App mit einer
  NSRange-Exception ab (Crash-Report 2026-08-28, SIGTRAP in
  `_crashOnException`). Der Zeichenpfad kappt Bereiche jetzt an den
  Dokumentgrenzen, und ein Edit räumt die Live-Trefferanzeige sofort —
  die gedrosselte Suche zeichnet sie danach mit frischen Bereichen neu.

## [v1.112.12] — 2026-08-28

### Behoben

- **Ein folgenlos abgelehnter Metadaten-Schritt beim atomaren Speichern wird
  sauber zurückgetauscht.** Fastra entscheidet den Rücktausch wieder anhand der
  gebundenen Inode-Version und des Ersatzinhalts: Eine tatsächliche teilweise
  Metadatenänderung bleibt wegen ihrer geänderten `ctime` weiterhin als
  Recovery-Fall erhalten, ein Fehler ohne Dateiwirkung dagegen nicht. Die reine
  Inode-Bindung liest den vollständigen Ersatzinhalt nicht mehr ein drittes Mal.
- **Die gesamte Nachbearbeitung eines 4D-Makro-Ergebnisses ist abbrechbar.**
  Schon der Tokenizer reagiert während großer Methoden auf einen Abbruch;
  Rücktokenisierung und Diff teilen einen vom Workspace verwalteten Task. Eine
  Inhaltsänderung sowie Tab-, Fenster- oder Workspace-Abbau geben die
  Makro-Sperre unmittelbar frei und verwerfen verspätete Ergebnisse.
- **Makro-Katalogbudgets werden in einem statt drei Durchläufen je Quelle
  gemessen.** Cachegrenzen heißen im Code nun entsprechend ihrer tatsächlichen
  Bedeutung Gewicht statt Textmenge; Regressionstests belegen sowohl die
  Verdrängung bausteinreicher als auch den Cachetreffer kleiner Kataloge.
- **Der Selbsttest-Runner behandelt auch leere Skip-Arrays unter macOS-bash 3.2
  sicher.** Vollständig übersprungene Fensterläufe verwenden an beiden
  Ausgabestellen dasselbe maschinenlesbare und lesbare Ergebnisformat.

## [v1.112.11] — 2026-08-27

### Behoben

- **Der letzte Aufräumschritt des atomaren Speicherns löscht nur noch den
  nachweislich eigenen Stand.** Statt eines bedingungslosen `unlinkat` auf den
  fremd erreichbaren Temp-Namen beansprucht ein atomares Rename den Eintrag
  zuerst unter einem zufälligen privaten Namen; erst nach bestätigter Bindung
  an die bereits verifizierte Inode wird gelöscht. Ein im letzten Moment fremd
  ersetzter Stand wird zurückgestellt und als Konflikt zur Klärung gemeldet.
  Beim Rücktausch wird der eigene Ersatzinhalt nach dem Tausch zusätzlich am
  gebundenen Deskriptor erneut gehasht, weil die Versionsprüfung die vom
  Rename geänderte ctime ausblenden muss.
- **Das 256-Quellen-Budget der 4D-Makros gilt schon während der Suche.** Ein
  fremder „Macros v2“-Ordner mit sehr vielen Einträgen wird begrenzt und lazy
  aufgezählt; je Fundort werden höchstens die alphabetisch ersten Dateien im
  Rahmen des Restbudgets gehalten und sortiert, statt alle Einträge zu
  materialisieren und erst beim Laden zu kürzen.
- **Wiederholte `<method_name/>`-Tags zählen aufs Textbudget je
  Makro-Quelle.** Der normalisierte Ersatztext (14 UTF-16-Einheiten je Tag)
  wird über dieselbe Budgetbuchung erfasst wie normaler Zeichentext; eine
  Quelle oberhalb der dokumentierten Grenze fällt vollständig heraus.
- **Ein entwerteter 4D-Makro-Rücktokenisierungslauf bricht ab.** Der
  Hintergrund-Task wird im Workspace verwaltet und bei Inhaltsänderung oder
  Tab-Schließen abgebrochen, statt wertlos weiterzurechnen und die Makro-Sperre
  bis zum Ende zu halten; gelernte Token-Suffixe werden über einen Index nach
  erstem Wort gesucht statt linear über alle gelernten Namen je Token.

## [v1.112.10] — 2026-08-26

### Behoben

- **Gleichzeitige Fremdänderungen bleiben beim atomaren Speichern erhalten.**
  Fastra bindet die eigene Ersatzdatei unmittelbar nach dem Namenstausch an
  ihre geprüfte Inode-Version. Ändert ein anderer Prozess diese Inode danach,
  tauscht oder löscht Fastra sie nicht als vermeintlich eigenen Stand; Ziel und
  verdrängte Ausgangsdatei bleiben zur sicheren Klärung erhalten.
- **Große 4D-Methoden werden ohne quadratische Präfixkopien
  rücktokenisiert.** Fastra bestimmt `var`- und `#DECLARE`-Typpositionen in
  einem Vorwärtslauf und erledigt die Rücktokenisierung des tool4d-Ergebnisses
  vollständig im Hintergrund, bevor es die Diff-Vorschau aufbaut.
- **Fremde 4D-Makrokataloge begrenzen jetzt auch ihre Bausteine.** Pro Quelle
  und Katalog gelten feste Grenzen für Literale und Platzhalter; der Cache
  rechnet auch Makro- und Bausteinobjekte in sein Speichergewicht ein.
- **Bestätigte Fremdstände großer und binärer Dateien werden nach dem letzten
  verworfenen Hex-Edit geladen.** Eine eigene Generation erkennt den neueren
  Plattenstand auch dann, wenn die Datei absichtlich keinen vollständigen
  Inhaltssnapshot besitzt.

## [v1.112.9] — 2026-08-26

### Behoben

- **Markdown-Druckaufträge enden auch bei WebKit- und Fensterfehlern
  verlässlich.** Provisorische Navigationsfehler, ein beendeter Webprozess und
  eine insgesamt festhängende Vorbereitung liefern jetzt einen sichtbaren
  Fehler statt WebView und Fenster unbegrenzt festzuhalten. Schließt der Nutzer
  das Ursprungsfenster während der Vorbereitung, bricht Fastra den daran
  gebundenen Auftrag genau einmal ab und öffnet kein Druckblatt am geschlossenen
  Fenster.
- **Druckfehler gelten nicht mehr als Nutzerabbruch.** Fastra unterscheidet die
  ausdrückliche Cancel-Disposition des Systemdialogs von einem fehlgeschlagenen
  Spool- oder PDF-Speicherauftrag und zeigt den Fehler im normalen Menüweg an.

## [v1.112.8] — 2026-08-26

### Behoben

- **4D-Makroergebnisse bleiben an das vollständige Dokument gebunden.**
  Vorschau und Anwenden prüfen jetzt zusätzlich Dokumentidentität, kanonischen
  Pfad und Projektgeneration; ein wiederverwendeter Vorschau-Tab oder „Sichern
  unter“ kann kein Ergebnis mehr auf eine andere Datei übertragen. Verzögerte
  Meldungen erscheinen als Sheet am Fenster des Starts, auch wenn inzwischen
  ein anderes Fenster aktiv ist.
- **Die tool4d-Vorbereitung blockiert den Editor nicht mehr.** Projekt- und
  Programmsuche sowie Tokenanalyse laufen gemeinsam im Hintergrund. Der
  Makrolauf bleibt bis zur fertigen Diff-Vorschau gesperrt, sodass ein älterer
  Diff keinen neueren überholen kann. Ein hinter einem anderen Fensterlauf
  eingereihter Auftrag prüft seine Dokumentbindung vor Temp-Dateien,
  Watch-Transaktion und Prozessstart erneut.
- **Die Watch-Datei der Makro-Engine bleibt innerhalb des echten
  `userPreferences.*`-Ordners.** Ähnlich benannte Ordner, Verzeichnissymlinks
  und irreguläre Dateien werden abgewiesen; Umbenennungen und das spätere
  Zurücklegen bleiben über einen offenen Deskriptor an den verifizierten Ordner
  gebunden. Eine im letzten Moment von 4D neu angelegte Datei wird nicht
  überschrieben. Kann das Dateisystem keine exklusive Umbenennung garantieren,
  startet Fastra tool4d nicht und rollt bereits vorbereitete Ordner zurück;
  nach einem Timeout wartet die Wiederherstellung auf das bestätigte Prozessende.
- **Fremde Makro-XML besitzt feste Speichergrenzen.** Dateigröße, Makrozahl,
  Quellzahl und gehaltener Text sind begrenzt. Unveränderte Quellen eines
  4D-Projekts kommen beim Ordnerwechsel aus einem begrenzten
  Fingerabdruck-Cache; Standalone-Dateien teilen darin ihre globalen Quellen.
- **Genauere 4D-Sprachpakete gewinnen vor allgemeineren.** Bei `pt-BR` wird
  zuerst `pt-BR.lproj` und erst danach `pt.lproj` verwendet; `zh-Hant-TW`
  berücksichtigt zusätzlich `zh-Hant.lproj` vor `zh.lproj`.

## [v1.112.7] — 2026-08-25

### Behoben

- **4D-Typen bleiben bei der Rücktokenisierung unverändert.** Aus einem
  Befehlsvorkommen gelernte Suffixe für `Date` oder `Time` werden nicht mehr in
  `var`- oder `#DECLARE`-Typangaben eingesetzt.
- **Der 4D-Projektindex bündelt Änderungen während eines laufenden Scans.** Da
  der synchrone Dateisystemscan nicht mitten im Lauf abbrechen kann, startet
  Fastra nun höchstens einen Folgescan statt mehrerer paralleler Vollscans und
  veröffentlicht keinen möglicherweise gemischten Zwischenstand.

## [v1.112.6] — 2026-08-25

### Behoben

- **Dateiverlauf, Vergleichsdialog und tool4d-Diagnosen verwerfen veralteten
  Kontext.** Der Verlauf behandelt Git-Pathspec-Sonderzeichen im Dateinamen
  wörtlich und zeigt bei einem fehlgeschlagenen Refresh die echte Fehlermeldung
  statt alter Commitzeilen. Der Vergleichsdialog prüft ausgewählte Tabs nach
  Hex- oder Lademodusänderungen erneut. Eine späte tool4d-Antwort muss weiterhin
  zu Dokument, Dateipfad, Inhalt und Projektgeneration ihres Starts passen;
  auch „Zur Fehlerstelle springen“ prüft diese Bindung unmittelbar vor dem
  Sprung.

## [v1.112.5] — 2026-08-25

### Behoben

- **Ungespeicherte Hex-Änderungen bleiben über Tab- und Ansichtswechsel
  erhalten.** Der Zustand lag bisher in der jeweils sichtbaren SwiftUI-Ansicht
  und verschwand, sobald Fastra sie neu aufbaute. Der Dokument-Tab besitzt jetzt
  die Änderungsliste sowie ihren Rückgängig-/Wiederholen-Verlauf und wird mit
  der ersten Byteänderung dauerhaft statt als wiederverwendbare Vorschau geführt.
- **Schließen, Beenden, Projektwechsel, Neuladen und Speichern schützen offene
  Byteänderungen.** Die gemeinsamen Verlustprüfungen erkennen neben geändertem
  Text nun auch eine Hex-Änderung. Sichern führt in die vorgeschriebene sichtbare
  Vorschau zurück; ein ausdrückliches „Nicht sichern“ beziehungsweise bestätigtes
  Neuladen verwirft die Byteänderungen. „Sichern unter“ schreibt aus der
  Hex-Ansicht keinen veralteten Textinhalt mehr, sondern erklärt die derzeitige
  Grenze.
- **Fehlerhafte Hex-Zeileneingaben zeigen ihren Grund in der Ansicht.** Die
  bisher nur intern gespeicherte Meldung ist jetzt sichtbar und lokalisiert.
- **Ein laufender Hex-Speichervorgang bleibt über Tabwechsel hinweg gesperrt.**
  Schließen, Neuladen, Verwerfen und weitere Byteeingaben warten bis zum Ende;
  ein Fehler bleibt am Dokument sichtbar. Der Undo-Verlauf speichert pro
  Zeilenaktion nur noch deren höchstens 16 Offsets statt jedes Mal die gesamte
  wachsende Änderungsliste.
- **Dateibaum-Aktionen berücksichtigen alle Dokumentfenster.** Umbenennen hängt
  jeden offenen Tab auf den neuen Pfad um und wartet auf laufende Hex-Saves;
  Umbenennen, Ordner-Apply und Papierkorb teilen dieselbe appweite Pfadsperre.
  Der Papierkorb-Pfad lehnt offene
  Byteänderungen in jedem Fenster ab und sperrt neue Hex-Eingaben bis zur
  asynchronen Rückmeldung des Systems. Saubere Hex- und Abschnitts-Tabs werden
  beim Löschen geschlossen, statt als leere, vermeintlich gerettete Puffer zu
  erscheinen.
- **Ordner-Apply und Rückgängig sperren ihre Zieldateien in allen Fenstern.**
  Während der Operation lassen sich betroffene Text- und Hex-Tabs weder ändern,
  speichern, neu laden noch schließen. Nach dem Schreiben lädt Fastra jeden
  offenen Tab derselben Datei neu; ein später geöffnetes Fenster übernimmt die
  laufende Sperre ebenfalls.
- **Ein Text- oder Zeilenendenwechsel verwirft veraltete Hex-Historie.** Undo und
  Redo können dadurch keine Byte-Offsets aus einem früheren Plattenlayout in den
  neu gespeicherten Text zurücktragen. Ein Text-Save aktualisiert außerdem die
  Dateigröße und baut eine bereits sichtbare Hex-Ansicht auf dem neuen
  Platten-Snapshot auf.
- **Hex-Speichern gleicht dieselbe Datei in allen Fenstern ab.** Saubere Tabs
  laden den neuen Plattenstand sofort nach; Fastra wartet dafür nicht auf einen
  erneuten Wechsel zur App.
- **Eine extern verschwundene Datei schützt ihren letzten Volltext auch bei
  offenen Hex-Änderungen.** Verwirft der Nutzer die Byteänderung danach, bleibt
  der nicht mehr auf der Platte vorhandene Text beim Schließen rückfragepflichtig.
- **Nach „externen Stand behalten“ lädt Hex-Verwerfen den bestätigten
  Plattenstand.** Das gilt auch für Undo bis zur letzten Byteänderung; der Tab
  kann dadurch nicht mehr sauber wirken und zugleich veraltete Bytes zeigen.
- **Hex-Verwerfen und Save-Rückmeldungen bleiben in gesperrten Dokumenten
  wirksam.** Ein externer Dateiverlust während des Speicherns kann den Tab nicht
  mehr dauerhaft im Zustand „wird gespeichert“ festhalten; alte SwiftUI-Werte
  können gespeicherte oder bewusst verworfene Byteänderungen nicht zurückholen.
- **Hex-Saves teilen die appweite Pfadsperre aller Dateioperationen.** Zwei
  Fenster können deshalb nicht gleichzeitig dieselbe Datei speichern; auch ein
  dirty geretteter Volltext bleibt beim Verwerfen nur der Byteänderungen erhalten.
- **Viele Hex-Zeilen wachsen ohne vollständige Session-Kopie pro Eingabe.**
  Zeilenänderung, Undo und Redo mutieren den dokumentgebundenen Zustand direkt;
  SwiftUI beobachtet nur eine skalare Änderungsgeneration statt das gesamte
  Byte-Dictionary; die Save-Sperre hasht außerdem nur ihre UUID statt die
  gesamte Vorschau.
  Jede Aktion prüft neben Tab, Dokument und Pfad eine unveränderlich erfasste
  Hex-Basisgeneration. Dadurch kann weder ein spätes Textfeld-Ereignis einen
  wiederverwendeten Vorschauplatz ändern noch eine alte Ansicht nach einem
  Reload den neuen Bearbeitungszweig verwerfen oder rückgängig machen.
- **Ein Hex-Save entwertet die betroffene Ordner-Suchvorschau.** Treffer,
  Navigation und Apply können dadurch nicht auf dem vorherigen Plattenstand
  sichtbar oder freigegeben bleiben.

### Tests

- Sechsunddreißig neue Lebenszyklus-Regressionen prüfen Tabbesitz, Vorschau-Permanenz,
  Ansichtsbindung, Undo/Redo, Eingabefehler, Schließen, Beenden, Projektwechsel,
  Vorschau-Reuse, Papierkorb, Sammel-Reload, Fremdänderungen sowie beide
  Speicherbefehle.

## [v1.112.4] — 2026-08-25

### Behoben

- **Eine Fremdänderung im letzten Augenblick vor dem Dateiaustausch bleibt
  erhalten.** Speichern, Apply, Rückgängig und Hex hielten bisher nach ihrer
  abschließenden Inhaltsprüfung kein fest gebundenes Dateiobjekt bis zum
  Replace. Ein anderes Programm konnte in dieser schmalen Lücke einen neuen
  Stand einwechseln, den Fastra anschließend überschrieb. Alle vier Pfade
  verwenden jetzt denselben deskriptorgebundenen Namenstausch: Der tatsächlich
  verdrängte Stand bleibt bis zur Nachprüfung unter dem temporären Namen
  erhalten und wird bei einem erkannten Konflikt zurückgetauscht.
- **Der sichere Schreibpfad bricht auf Volumes ohne atomaren Namenstausch ab.**
  Fastra fällt nicht auf einen ungeschützten Replace zurück. Kann ein Konflikt
  wegen einer weiteren gleichzeitigen Änderung nicht eindeutig zurückgesetzt
  werden, löscht Fastra keinen der beteiligten Pfade automatisch.

### Tests

- Vier Regressionen belegen für Speichern, Apply, Rückgängig und Hex, dass ein
  atomar eingewechselter Fremdstand im letzten Commit-Fenster nicht verloren
  geht; diese vier Fälle waren mit dem alten Replace-Pfad auf Weemac rot.
  Weitere direkte Tests prüfen einen In-place-Write mit zurückgesetztem
  Änderungsdatum, die Hashbindung der vorbereiteten Datei, Hardlinks,
  Metadaten, Aufräumen sowie das Apply-Journal bei einem Fehler vor dem Tausch.

## [v1.112.3] — 2026-08-25

### Behoben

- **Die letzte geladene Kopie einer extern gelöschten oder unlesbaren Datei
  bleibt vor stillem Schließen geschützt.** Ein zuvor sauberer Text-Tab erhält
  jetzt einen Änderungspunkt, solange sein Pfad nicht mehr als reguläre Datei
  gelesen werden kann. Kehrt exakt der gespeicherte Inhalt zurück, verschwindet
  der reine Schutzpunkt wieder; eine zwischenzeitliche lokale Bearbeitung
  bleibt dagegen ungespeichert markiert.
- **Laden und Fremdänderungs-Erkennung beziehen sich auf dasselbe
  Dateiobjekt.** Ein atomarer Austausch zwischen dem Hintergrund-Read und der
  Main-Thread-Completion konnte bisher den neuen Inode neben dem alten Inhalt
  als bereits bekannten Stand speichern. Eine folgende Prüfung übersah die
  Änderung dann. Inhalt, Snapshot und Platten-Fingerabdruck entstehen jetzt am
  selben geöffneten Deskriptor.
- **Die Stabilitätsprüfung akzeptiert keinen Snapshot eines anderen Inodes.**
  Der Inspector koppelt den gelesenen Hash jetzt ausdrücklich an Volume,
  Dateiidentität und Bytezahl seiner Vorher-/Nachher-Beobachtung.

### Tests

- Vier neue Regressionen prüfen den verschwundenen und wiederkehrenden Pfad,
  lokale Bearbeitung währenddessen, einen Austausch zwischen Loader und
  Completion sowie die Inode-Kopplung des Inspectors. Die drei Fehlerfälle
  waren vor der Korrektur auf Weemac rot; der erweiterte Bereichslauf bestand
  anschließend mit 73 Tests.

## [v1.112.2] — 2026-08-25

### Behoben

- **Treffernavigation über mehrere offene Tabs behält ihre Position.** Beim
  Sprung in einen anderen Tab setzte der Suchlauf den flachen Trefferindex
  während des Tabwechsels auf null. Der Editor erreichte zwar das richtige
  Ziel, die Trefferliste blieb aber beim ersten Fund; der nächste ⌘G-Sprung
  lief deshalb von der falschen Stelle weiter. Ein navigationsbedingter
  Tabwechsel erhält den Index jetzt bis zur bestätigten Zielauswahl.
- **Vor/Zurück startet nach einer verkürzten Trefferliste beim sichtbaren
  Treffer.** War der gespeicherte Index bereits außerhalb der neuen Liste,
  berechnete Fastra die nächste Position noch aus diesem alten Wert. Die
  Navigation verwendet jetzt den bereits auf die aktuelle Liste geklemmten
  Ausgangstreffer.

### Tests

- Neue Regressionen bilden den synchronen Tabwechsel im Workspace und
  geklemmte Vor-/Zurück-Navigation mit und ohne Wrap-around ab. Beide waren vor
  der Korrektur auf Weemac rot.

## [v1.112.1] — 2026-08-25

### Behoben

- **„Alle ersetzen“ wirkt nur auf eine vollständig sichtbare Trefferbasis.**
  Datei- und Geöffnet-Suche materialisieren höchstens 2.000 Treffer, zeigten
  aber die wahre höhere Gesamtzahl an. „Alle ersetzen“ berechnete anschließend
  alle Ersetzungen neu und änderte dadurch auch Treffer jenseits der sichtbaren
  Vorschau. Bei einer gekürzten Liste bleibt der Befehl jetzt gesperrt, bis ein
  genauerer Suchbegriff alle Treffer sichtbar macht. Enthält die Geöffnet-
  Vorschau einen schreibgeschützten Tab, sperrt Fastra den gesamten Befehl,
  statt nur die editierbaren Treffer stillschweigend zu ändern.
- **Eine neue Suche sperrt die Navigation zur alten Trefferliste sofort.**
  Während des 120-ms-Debounce und des anschließenden Hintergrundlaufs blieb die
  vorige Datei-/Geöffnet-Liste absichtlich sichtbar. Klick, Return, Chevron und
  ⌘G konnten diese bereits entwerteten Treffer trotzdem noch anspringen. Die
  Liste darf zur flackerfreien Orientierung stehen bleiben, liefert aber erst
  nach einem abgeschlossenen Lauf mit den aktuellen Optionen wieder
  Navigationsziele.
- **Eine veraltete Trefferbasis verändert die Zwischenablage nicht mehr.**
  Während der neue Suchlauf noch ausstand, konnten die sichtbaren Kopieren- und
  Extrahieren-Schaltflächen auf der bereits entwerteten Liste arbeiten. Beide
  bleiben jetzt bis zum aktuellen Ergebnis gesperrt; der Kopierpfad schützt die
  vorhandene Zwischenablage zusätzlich direkt.
- **Lange Änderungsvorschauen zeigen die eigentlichen Änderungen.** Bei mehr
  als 5.000 ausgerichteten Dokumentzeilen kappte Fastra bisher stumpf am
  Anfang; ein später Treffer konnte unsichtbar bleiben, obwohl „Alle ersetzen“
  aktiv war. Die Vorschau behält jetzt zuerst sämtliche Änderungszeilen und
  füllt nur freie Plätze mit nahem Kontext. Passen selbst die Änderungen nicht
  vollständig ins Limit, bleibt Apply gesperrt.
- **Ein Projektwechsel übernimmt keinen Seitenleistenzustand des vorigen
  Projekts.** Gemeinsame Scroll-Schlüssel öffneten den neuen Dateibaum, die
  Änderungen oder den Graphen an der alten Position. Stand beim Wechsel ein
  anderer Seitenleisten-Tab vorn, konnte außerdem das alte Filterergebnis bis
  zum nächsten Scan erhalten bleiben. Projektwechsel leeren jetzt Positionen
  und Filterergebnis gemeinsam mit dem Filtertext.

### Tests

- Sieben neue Regressionstests für veraltete Datei-/Geöffnet-Navigation,
  gekürzte oder teilweise schreibgeschützte Apply-Vorschauen und den Schutz
  der Zwischenablage sowie eine späte und eine übervolle Dokumentvorschau. Die
  Navigations- und die späte Vorschauprüfung waren vor der Korrektur rot. Die
  Navigationsprüfung zeigte: Die physische Liste blieb wie beabsichtigt stehen,
  wurde aber weiter als Navigationsziel geliefert.

## [v1.112.0] — 2026-08-24

### Neu

- **Verlauf einer einzelnen Datei.** Rechtsklick auf eine Datei im
  Dateien-Tab der Seitenleiste → „Git-Historie anzeigen“ springt auf den
  Graph-Tab und zeigt dort nur noch die Commits dieser Datei. Die Kopfzeile
  nennt Datei und Commit-Zahl, der Knopf „Ganze Historie“ führt zurück.
  Grundlage ist `git log --follow -- <pfad>`: Der Verlauf reicht damit auch
  über Umbenennungen hinweg zurück. Die gefilterte Liste wird bewusst
  einspurig gezeichnet — in einer nach Pfad gefilterten Historie fehlen die
  Eltern-Commits, und der normale Lane-Algorithmus zöge daraus Striche für
  Äste, die es nicht gibt.

### Behoben

- **Der Wechsel des Seitenleisten-Tabs warf die Arbeit im Dateien-Tab weg.**
  Beleg aus dem Arbeitsbetrieb (2026-08-24): nach einem Blick in den
  Graph-Tab war die gefilterte Dateiliste wieder ungefiltert und die
  Scrollposition zurück am Listenanfang. Ursache: SwiftUI zeigt immer nur
  einen der drei Tabs und baut die anderen vollständig ab — samt
  Filterergebnis, Aufklappzustand des Graphen und NSScrollView. Filterergebnis,
  Seitenleisten-Modus und aufgeklappte Commits liegen jetzt am Workspace;
  die Scrollposition jeder Liste merkt sich `SidebarScrollMemory` und stellt
  sie nach dem Neuaufbau wieder her (mit Nachzieh-Schleife, weil ein
  LazyVStack seine Zeilen erst nach und nach auslegt und `NSClipView` ein
  zu großes Ziel nicht selbst begrenzt).

### Tests

- 30 neue Unit-Tests: git-Argumente des Dateiverlaufs, Repo-relativer Pfad
  (Symlink-Projekt, Nachbarordner mit gleichem Namensanfang), einspuriges
  Layout, Positionsspeicher und Wiederherstellungs-Rechnung.
- Zwei neue Fenster-Selbsttests: `githistory` (4 Commits gesamt, 3 für die
  gewählte Datei, Tab-Wechsel, echter Klick auf „Ganze Historie“) und
  `sidebarstate` (Filter 80/80 und Scrollposition überleben den Tab-Wechsel).
  Dazu der Diagnose-Modus `historyshot` für die Sichtprüfung der Kopfzeile.

## [v1.111.2] — 2026-08-24

### Behoben

- **Absturz beim Tippen nach Backspace und Shift+Pfeil (Datenverlust).**
  Beleg: Crash-Report vom 2026-08-24 aus dem Arbeitsbetrieb (SIGTRAP in
  `CEUndoManager.registerMutation`, „CFString cannot be created from a
  negative number of bytes“). Der Anker einer Shift-Auswahl
  (`TextSelection.pivot`) überlebte jeden Edit; nach einem Backspace stand
  er rechts vom Cursor, und das nächste Shift+→ errechnete daraus eine
  Auswahl mit negativer Länge (z. B. `{10, -1}`). Der folgende Tastendruck
  reichte den Bereich an den Undo-Manager weiter, dessen Bereichs-Wächter
  nur Anfang und Ende prüfen — bei negativer Länge gehen beide auf, und
  CoreFoundation bricht die App ab. Drei Schichten im
  CodeEditTextView-Patch (`build.sh` 4z14): Der Edit verwirft den Anker
  (Wurzel), `replaceCharacters` überspringt korrupte Bereiche statt
  abzustürzen, und beide Auswahl-Setter weisen negative Längen ab.

### Tests

- Vier Regressionstests (`StaleSelectionPivotTests`) über das reale
  Nutzer-Szenario Shift-Auswahl → Backspace → Shift+→ → Tippen; gegen den
  unkorrigierten Stand rot belegt (Testprozess starb mit Signal 5 und
  identischem Stack wie der Crash-Report).

## [v1.111.1] — 2026-08-22

Code-Review 2026-08-22, ein P2-Fund.

### Behoben

- **Ein Suchmusterwechsel entwertet offene Treffer-Sprünge.** Klickte der
  Nutzer in einer Ordner- oder Projektsuche auf einen Treffer einer noch
  ladenden Datei und änderte vor Abschluss des Ladens das Suchmuster (oder
  Optionen, Scope, Quellen), sprang der Editor nach dem Laden trotzdem zum
  Treffer des alten Musters, und der alte Trefferindex wanderte in die
  inzwischen leere oder neue Trefferliste. `searchInputsDidChange` verwarf die
  Trefferbasis, ließ aber die beim Klick gezogene Sprungnummer gelten. Jede
  Invalidierung der Ordner-Vorschau (Sucheingabe, verworfene Vorschau nach
  Apply/Rückgängig, neuer Ordnerlauf, geschlossene Maske) entwertet jetzt
  offene Sprungaufträge mit (`Workspace.invalidateMatchJumps`) und verwirft
  einen noch nicht verbrauchten `pendingEditorJump`. Ausgenommen bleibt der
  Dokumentwechsel der Navigation selbst: Im Geöffnet-Scope aktiviert der
  Sprung den Ziel-Tab, bevor er postet, und darf sich nicht selbst entwerten.

### Tests

- Zwei Regressionstests: Klick → laufender Datei-Load → Musterwechsel →
  Lade-Completion postet nicht mehr und lässt den Index stehen (gegen den
  unkorrigierten Stand als rot belegt: Sprung gepostet, Index 1 in leerer
  Liste); der Tabwechsel einer Geöffnet-Navigation entwertet den eigenen
  Auftrag nicht.

## [v1.111.0] — 2026-08-21

### Behoben

- **Zwei schnelle Treffer in derselben, noch ladenden Datei springen nicht
  mehr rückwärts.** Jede Navigation zieht jetzt eine Auftragsnummer
  (`Workspace.beginMatchJump()`); eine verspätete Lade-Completion postet ihren
  Sprung nur, solange ihre Nummer die aktuelle ist. Der bisherige Dokument-
  beziehungsweise URL-Guard erkannte diesen Fall nicht, weil beide Aufträge
  dieselbe Datei meinen: Der Editor sprang zum älteren Treffer, während
  Trefferliste und Trefferindex den neueren zeigten.
- **4D-Makros überschreiben keine ⇧⌘-Menübefehle mehr.** Der Tastenrouter
  nimmt ein Makro-Kürzel auch mit gedrückter Umschalttaste an, die
  Kürzelreservierung zählte aber nur schlichtes ⌘. Ein Makro mit `/l` oder
  `/m` schlug deshalb in einer `.4dm`-Datei die realen Befehle ⇧⌘L
  („Soft Wrap") und ⇧⌘M („Markdown-Vorschau rechts anzeigen").
  `AppMenuShortcutKeys.reservedMacroKeys` reserviert jetzt ⌘ und ⇧⌘.
- **Überlappende gelernte 4D-Namen erzeugen keinen doppelt tokenisierten Code
  mehr.** Sind `Future Tail:K91:2` und `Tail:K92:3` beide gelernt, schrieb die
  Rücktokenisierung an dasselbe Textende beide Suffixe (`…:K91:2:K92:3`) und
  damit syntaktisch ungültigen 4D-Code in die Datei. `retokenize` plant die
  Einfügungen jetzt vorwärts, belegt den Bereich des längsten Treffers und
  lässt die darin liegenden Tokens aus.

### Tests

- Drei Regressionstests: veralteter Sprungauftrag postet nicht mehr,
  ⇧⌘-Menübefehle sind reserviert (Option/Control weiterhin nicht), und der
  Roundtrip mit überlappenden gelernten Namen bleibt verlustfrei. Der dritte
  Test wurde gegen den unkorrigierten Stand als rot belegt.

## [v1.110.0] — 2026-08-20

### Behoben

- **Schnelle Treffer-Navigation verliert keine Befehle mehr.** Bei einer
  bereits offenen Datei führt Fastra den möglichen Editor-Sprung und den
  sichtbaren Trefferindex wieder in derselben Main-Thread-Runde fort. Zuvor
  sahen mehrere schnelle „Nächster Treffer“-Befehle denselben alten Index:
  70 Befehle bewegten die Auswahl nur vom ersten zum zweiten Treffer, obwohl
  die nachgelagerte Scrollanzeige weiterhin reagierte. Dokument-ID-Prüfung
  und Schutz vor veralteten Scrollaufträgen bleiben erhalten.

### Tests

- Der bestehende End-to-End-Selbsttest `searchmark` treibt 70 unmittelbar
  aufeinanderfolgende Navigationsbefehle und prüft Trefferindex, Trefferliste,
  Editor-Zentrierung sowie die sichtbare Markierung im echten Editor.

## [v1.109.0] — 2026-08-20

Folgereview der 4D-Makro-, Treffer-Sprung- und Prozessabbruch-Änderungen aus
v1.108.0.

### Behoben

- **4D-Typdeklarationen bleiben gültig.** „Befehls-Token ergänzen“ und die
  Rücktokenisierung hängen an `Date` und `Time` in `var`- oder
  `#DECLARE`-Deklarationen keine Befehlsnummer mehr an. Mehrwortige neue
  Befehle und Konstanten erhalten jetzt das längste vollständig gelernte
  Token-Suffix statt eines Suffixes mitten im Namen.
- **4D-Makros werden ohne stille Bedeutungsänderung ausgeführt.** Fastra bildet
  alle dokumentierten Datumsformate 0–8 und Zeitformate 0–6 ab, erkennt auch
  ausgeschriebene Standardvarianten des Komplettieren-Aufrufs und weist
  unbekannte Tags auch innerhalb von `<method>` mit ihrem Namen zurück.
- **Makro-Kürzel verdrängen keine App-Befehle.** Der aktuelle Menübaum bleibt
  maßgeblich; bei doppelten Makro-Kürzeln behält nur die zuerst geladene Quelle
  das Kürzel. Tooltips unterscheiden gleichnamige Makros nach Komponente,
  Benutzerordner oder 4D-Version.
- **Die Makro-Engine schützt Projektdateien und beendet zuverlässig.** Fastra
  verwendet den ausdrücklich eingestellten Projektordner, bewahrt bei
  unterbrochenen Läufen jede Watch-Datei und stellt die jüngste Fassung wieder
  her. Abbruch, ausbleibender Rückruf und ein fehlgeschlagener
  Prozessgruppenstart haben jetzt eine Frist und liefern ein Ergebnis.
- **Eingetragene 4D-Werkzeugpfade werden überall gleich geprüft.** Ein Ordner
  zählt nicht mehr als tool4d-Binary; „Dokument prüfen“ nennt einen ungültigen
  Pfad statt einen heuristischen Erfolg zu melden. Die beiden Pfadfelder prüfen
  nur noch ihren eigenen Wert und verwerfen verspätete Ergebnisse.
- **Treffer-Navigation hält Anzeige und Editor zusammen.** Verzögerte Sprünge
  sind an die Dokument-ID statt an einen wiederverwendbaren Tabplatz gebunden;
  bei einem zwischenzeitlichen Tabwechsel bleibt auch der sichtbare
  Trefferindex unverändert. Cursor- und Scrollspeicher verwenden durchgehend
  dieselbe Dokument-ID.
- **Prozessabbrüche signalisieren nur verifizierte Prozesse.** Git und Smart
  Paste prüfen PID und Startzeit vor TERM, CONT und KILL; `errno` wird direkt
  nach der Kernel-Abfrage gesichert. Ein seltener Fehler beim Erzeugen der
  Prozessgruppe kann den Runner nicht mehr unbegrenzt festhalten.

### Tests

- Neue Regressionstests decken 4D-Pfadgrenzen, Watch-Wiederherstellung,
  Datums-/Zeitformate, Makro-Kollisionen, Dokumentidentitäten, unterdrückte
  Treffer-Sprünge und die unmittelbaren Prozesssignale ab.

## [v1.108.0] — 2026-08-20

Abarbeitung der offenen Funde aus dem Code-Review vom 2026-08-19/20.

### Behoben

- **Ein Makro-Menüpunkt führt wieder genau sein eigenes Makro aus.** Die
  Makro-ID bestand aus Dateiname plus laufender Nummer. Real heißen mehrere
  gleichzeitig geladene Makro-Dateien „Macros.xml" (die mitgelieferte in
  4D.app und eine in einer Projekt-Komponente) — deren IDs waren damit
  identisch, und der Klick traf immer das Makro der ersten Quelle. Die ID
  enthält jetzt den vollen Quellpfad; im Menü-Tooltip steht weiterhin der
  kurze Dateiname.
- **⌘T bleibt außerhalb von 4D „Neuer Tab".** Beim Wechsel auf eine
  Nicht-`.4dm`-Datei wurde der Makro-Katalog geleert, ein noch laufender
  Hintergrund-Scan füllte ihn aber gleich wieder. Dessen Kürzel schluckten
  danach ⌘T und Co. mit einem Piepton. Der Scan wird jetzt beim Verlassen
  einer 4D-Methode entwertet, sein Ergebnis zusätzlich gegen die aktive
  Datei geprüft, und ein Kürzel gilt nur noch als verarbeitet, wenn das
  Makro wirklich lief.
- **⌘W schließt zuverlässig den Tab.** Ein Makro mit dem Namenssuffix „ /w"
  zeigte im Menü ⌘W an, konnte darüber aber nie auslösen (die Tab-Route
  gewinnt). Das Kürzel `w` wird jetzt gar nicht erst vergeben; das Makro
  bleibt über seinen Menüeintrag ausführbar.
- **Ein unbekannter 4D-Platzhalter setzt keinen unvollständigen Text mehr
  ein.** Ein Platzhalter-Tag, das Fastra nicht kennt, verschwand still aus
  dem eingefügten Text. Solche Makros gelten jetzt als nicht ausführbar und
  nennen den Platzhalter im Grund.
- **Fremde Komplettieren-Aufrufe gelten nicht mehr als bekannte Variante.**
  Die Zuordnung akzeptierte null bis drei beliebige Argumente als
  Standard-Variante und ignorierte Text hinter der schließenden Klammer.
  Geprüft werden jetzt die vier dokumentierten Signaturen samt
  Methodenplatzhalter, `False` und Leerstring.
- **Token-Suffixe neuer 4D-Symbole überleben einen Makrolauf.** Nach dem
  Detokenisieren hält der Tokenizer ein noch unbekanntes `FutureCommand()`
  für einen Methodenaufruf, nicht für einen Befehl — sein gelerntes Suffix
  wurde deshalb nicht zurückgeschrieben und das Vorschau-Ergebnis wich vom
  Ausgangscode ab. Die Rücktokenisierung berücksichtigt jetzt alle
  Namens-Token. (Mehrwortige unbekannte Symbole bleiben eine benannte
  Grenze, siehe ROADMAP.)
- **Makro-Engine: Die Watch-Datei des Engine-Projekts kann nicht mehr
  verloren gehen.** Jeder Lauf löschte dieselbe feste Sicherungskopie, bevor
  er die aktuelle `debuggerWatches.json` dorthin verschob — ein Rest eines
  abgebrochenen früheren Laufs (die dann einzige Fassung) wurde damit
  weggeworfen, und zwei Fenster konnten sich gegenseitig überschreiben.
  Sicherungen tragen jetzt eine laufeigene Kennung, ein liegen gebliebener
  Rest wird zuerst zurückgestellt, und alle Läufe sind prozessweit
  serialisiert.
- **Der Makrolauf blockiert die Oberfläche nicht mehr.** Arbeitsordner
  anlegen, Code schreiben, Watch-Dateien verschieben und das Ergebnis lesen
  liefen auf dem Main-Thread; bei einer großen Methode oder einem langsamen
  Laufwerk hing die App davor und danach. Das alles läuft jetzt im
  Hintergrund, nur das fertige Ergebnis kommt zurück.
- **Der Makro-Katalog findet auch ein 4D in `~/Applications`.** Der
  benutzereigene Programme-Ordner fehlte in der Suche, obwohl der
  tool4d-Finder ihn längst kennt.
- **Ein eingetragener tool4d-Pfad wird ernst genommen.** Leerraum und `~`
  werden aufgelöst; ein gesetzter, aber unbrauchbarer Pfad fällt nicht mehr
  still auf die automatische Suche zurück, sondern erscheint als Problem
  direkt unter dem Feld und beim Makroaufruf.
- **Git-Abbruch trifft nur noch nachweislich eigene Prozesse.** Ohne beim
  Start sicher gelesene Startzeit des Gruppenleiters galt jede nicht leere
  Prozessgruppe als eigene — nach dem Ende der ursprünglichen Gruppe konnte
  das eine fremde unter derselben Nummer sein. Außerdem gingen SIGTERM und
  SIGCONT an die nackte Gruppen-ID; jetzt gehen sie einzeln an die
  gesnapshotten Prozesse, jeweils nach erneuter Prüfung ihrer Startzeit.
- **Eine abgebrochene Git-Aktion hängt nicht mehr dauerhaft.** Scheiterte
  die Gruppenabfrage (oder war sie nicht sicher prüfbar), wurde gar nichts
  beendet und der Git-Slot blieb belegt. Jetzt greift in diesem Fall der
  bekannte direkte Kindprozess, und die Gruppenabfrage wiederholt sich bei
  `ENOMEM` mit der neu gemeldeten Größe statt „Gruppe leer" zu melden.
- **Umbenannte Bilder, PDFs, Hex- und Abschnittsansichten lassen sich
  wieder drucken.** Diese vier Ansichten hingen allein an der Tab-Kennung;
  nach dem Umbenennen oder Verschieben las das Modell weiter am alten Pfad,
  und der Ausdruck wies die veraltete Druckvorlage ab. Die Ansichtsidentität
  enthält jetzt den Pfad.
- **Ein schneller Tabwechsel verwirft die Ausschnitt-Wiederherstellung des
  verlassenen Tabs.** Beim Wechsel B → C liefen die Nachzieh-Versuche für B
  auf der inzwischen montierten Ansicht von C weiter und sprangen dort an
  Bs Ausschnitt. Die Wiederherstellung ist jetzt an ihr Dokument gebunden.
- **Ein Treffer-Sprung markiert nicht mehr im falschen Dokument.** Zwischen
  dem Tabwechsel beziehungsweise dem Laden der Fundstelle und dem verzögert
  gesendeten Sprung konnte der Nutzer erneut den Tab wechseln. Der Sprung
  nennt jetzt sein Zieldokument und unterbleibt, wenn ein anderes vorn ist.
- **Die Einstellungen öffnen sich ohne Verzögerung.** Die tool4d-Suche und
  die Prüfung des Engine-Projektpfads liefen synchron auf dem Main-Thread.

## [v1.107.0] — 2026-08-19

### Behoben

- **Ein Treffer-Sprung kann nicht mehr in der Editor-Neuerzeugung verloren
  gehen.** Der Sprung zu einem Suchtreffer (Listen-Klick, ⌘G, „Zu Zeile
  springen") lief bisher allein über eine einmalige Notification. Fällt die
  genau in den Moment, in dem SwiftUI den Editor neu erzeugt (Tab-Wechsel,
  Abschluss des asynchronen Ladens), ist der alte Empfänger schon abgehängt
  und der neue noch nicht abonniert — der Klick wirkte „folgenlos".
  Reproduziert im weemac-Gesamtlauf und lokal (jump-Selbsttest, 1 von 3
  Läufen, Selektion blieb dauerhaft leer). Jeder Sprung hinterlegt sich
  jetzt zusätzlich als konsumierbarer Zustand am Workspace
  (`PendingEditorJump`); ein frisch eingehängter Editor desselben Dokuments
  holt ihn beim Erscheinen nach und verbraucht ihn.
- **jump-Selbsttest gehärtet:** Die Selektionsprüfung löst die Editor-View
  in jedem Poll-Tick neu aus der Hierarchie auf (statt eine beim Start
  eingefangene, womöglich ersetzte View zu befragen) und beobachtet nur
  wirklich bediente Durchläufe — Fremdlast verbraucht das Fenster nicht.

## [v1.106.0] — 2026-08-19

Übernahme des Scroll-Fixes aus der parallelen Linie (dort als 1.103.1/196
vorbereitet; diese Nummern blieben unveröffentlicht und werden hier durch
1.106.0/199 ersetzt, weil main inzwischen bei 1.105.0 stand).

### Behoben

- **Tab-Rückwechsel verliert die Scrollposition nicht mehr unter Last.** Die
  Wiederherstellung des gemerkten Ausschnitts meldete unter hoher Systemlast
  fälschlich Erfolg: `NSClipView` begrenzt ein programmatisches Scrollziel
  nicht selbst, der Rücklese-Wert zeigte deshalb kurz das volle Ziel, obwohl
  das frisch montierte Dokument erst wenige hundert Punkte hoch ausgelegt war
  — das nächste AppKit-Layout schnappte dann an den Dokumentanfang zurück
  (belegt im Selbsttest-Gesamtlauf: „ist=5235" bei 533 pt Dokumenthöhe,
  danach y=0). Die Wiederherstellung begrenzt ihr Ziel jetzt selbst aufs
  aktuell Erreichbare, meldet Erfolg nur, wenn das Ziel wirklich im
  ausgelegten Dokument liegt, und zieht sonst nach, bis die Dokumenthöhe
  aufgewachsen ist. Für künftige Diagnosen protokolliert der Pfad mit
  `FASTRA_SCROLLRESTORE_DEBUG=1` seine Schritte auf stderr; damit war der
  zuvor nur im Gesamtlauf auftretende `tabscroll`-Fehlschlag eingrenzbar.

## [v1.105.0] — 2026-08-19

4D-Methodeneditor-Makros in Fastra (ROADMAP-Idee #28, Prompt vom 2026-08-19).

### Neu

- **„Makros"-Menü für `.4dm`-Dateien.** Fastra sucht dieselben „Macros v2"-
  XML-Fundorte ab wie 4D selbst — Komponenten des Projekts der offenen Datei
  (`Components/….4dbase/Macros v2`, ab v21 `Contents/Macros v2`, plus
  `dependencies.json`-Verweise), benutzerweit
  (`~/Library/Application Support/4D/Macros v2`) und die installierte 4D.app
  (sprachabhängige `Macros.xml`, höchste Version gewinnt). Trenner-Makros
  werden Menü-Separatoren (`FourDMacros.swift`, `FourDMacroDiscovery.swift`).
- **Text-Makros laufen nativ:** Platzhalter (`<method_name/>`,
  `<selection/>`, `<date/>`, `<time/>`, `<user_os/>`) werden ersetzt,
  `<caret/>` setzt den Cursor; das Einfügen ist ein Undo-Schritt.
- **Komplettieren-Familie über die tool4d-Engine:** Der Puffer wandert
  detokenisiert an die neue Startup-Methode `MacroRun` des konfigurierbaren
  Engine-Projekts (Einstellungen → 4D), das Ergebnis erscheint als
  Diff-Vorschau (DualPane) und wird erst nach „Anwenden" als ein
  Undo-Schritt geschrieben — nur solange das Dokument exakt dem
  Vorschau-Stand entspricht. Token-Suffixe (`:C41`, `:K5:70`) stellt eine
  lernende Rücktokenisierung aus dem Original wieder her
  (`FourDTokenTransform.learnedSuffixes/retokenize`), denn das Makro
  erwartet und liefert untokenisierten Code (gemessen am 2026-08-19).
  Bekannte tool4d-Falle entschärft: `debuggerWatches.json` im Engine-Projekt
  wird für den Lauf beiseitegelegt und danach zurückgelegt (sonst Exit 139).
- **Shortcuts aus den Makronamen:** `/x`-Suffixe werden zu ⌘-Kürzeln
  (⌘# „Methode analysieren und ergänzen", ⌘T „Kürzel und Datum einsetzen").
  Kontextsensitiv über den Tastatur-Monitor: In `.4dm`-Dokumenten gewinnt
  das Makro, überall sonst behält ⌘T „Neuer Tab" (`KeyRouting`).
- **Einstellungen → 4D:** tool4d-Pfad (Discovery bleibt der Default) und
  Makro-Engine-Projekt mit sichtbarer Pfadprüfung statt stillem Fallback.
- **Grenzen sichtbar gemacht:** Makros mit Zwischenablage-, Editor- oder
  Host-Bezug (FileMerge, Sortieren, „Ungenutzte Methoden" …) erscheinen im
  Menü und erklären beim Aufruf, warum sie nur im 4D-Methodeneditor laufen;
  `00_DM_Info`/`Compiler_*` bleiben vom Komplettieren ausgenommen.

Belege: Unit-Suite grün (u. a. XML-Parser/Discovery/Capability, Rendering-
und Rücktokenisierungs-Roundtrip, KeyRouting-Kürzel), Fenster-Selbsttest
`macro4d` (Discovery → Katalog → natives Makro → Caret → Undo), Engine-
Selbsttest `macro4dengine` end-to-end mit echtem tool4d gegen ein
MacroRun-Engine-Projekt, Lokalisierungs-Audit, Build mit Portabilitäts-
prüfung. Die Gegenstelle `MacroRun` liegt im MAO_Makros-Projekt.

## [v1.104.0] — 2026-08-19

Sichtbare Push-Rückmeldung in der Änderungen-Seitenleiste. Die Nummern 1.103.1/Build 196
sind bewusst übersprungen: Sie sind
für die getrennte tabscroll-Korrektur reserviert.

### Behoben

- **Push-Karten bleiben nicht mehr dauerhaft grau.** Nach einem Push (und
  generell nach jeder Git-Aktion) publizierte der letzte Refresh-Durchlauf
  einen Snapshot, in dem noch nachlaufende Git-Operationen als „beschäftigt"
  eingefroren waren — danach publizierte niemand mehr, und alle Git-Knöpfe
  der Seitenleiste blieben deaktiviert, bis ein Wechsel des
  Seitenleisten-Tabs zufällig einen frischen Snapshot erzwang. Jetzt meldet
  der Operations-Koordinator das Leerlaufen seiner Warteschlange an den
  Repository-Store, der daraufhin den untätigen Zustand publiziert
  (`GitOperationsCoordinator.setQueueDrainObserver`).
- **Die ganze Push-Karte ist klickbar.** Vorher traf nur der gemalte Text
  („Push zu …"); der `.plain`-Button hatte keine `contentShape`-Trefferfläche
  über die volle Kartengröße.

### Neu

- **Push-Karten zeigen ihren Zustand.** Während der Push läuft, dreht in der
  Karte ein Kreis-Indikator (die Karte ist solange deaktiviert); nach dem
  Erfolg erscheint für zwei Sekunden ein grünes Häkchen. Fehler zeigen wie
  bisher ihre echte Git-Meldung als Dialog. Jeder Push-Ablauf trägt dafür
  einen Begleit-Token (`GitPushFlowToken`), der auch auf jedem Abbruch- oder
  Fehlerpfad die Laufanzeige zuverlässig zurücknimmt.
## [v1.103.0] — 2026-08-19

Abarbeitung des Code-Reviews vom 2026-08-19 (13 Funde, alle bestätigt):

### Behoben

- **Git-Abbruch kann keine fremde Prozessgruppe mehr treffen.** Der
  SIGTERM→SIGKILL-Nachschlag schießt nicht mehr auf die nackte
  Prozessgruppen-ID (die der Kernel nach dem Ende aller Mitglieder sofort
  neu vergeben kann), sondern merkt sich die Mitglieder mit PID und
  Startzeit und beendet später nur einzeln verifizierte Prozesse. Vor jedem
  Gruppensignal wird zusätzlich geprüft, dass die beim Start gemerkte
  Leiter-Startzeit noch stimmt. Die Kernel-Aufrufe sind injizierbar; ein
  Regressionstest spielt die Wiedervergabe der Gruppen-ID deterministisch
  durch.
- **Hex-Ansicht: Kein Bearbeiten alter Bytes unter neuen Adressen.** Während
  eines langsamen Seitenwechsels zeigte die Ansicht bereits den neuen
  Seitenindex, aber noch die Bytes der alten Seite — eine Bearbeitung in
  diesem Fenster plante eine Änderung am falschen Offset mit dem falschen
  Altwert. Jetzt leert der Seitenwechsel die Bytes sofort (Spinner statt
  Mischanzeige), und der Drucksnapshot wird währenddessen zurückgezogen;
  die Text-Abschnittsansicht verhält sich gleich.
- **Bild- und PDF-Druck drucken das sichtbare Vorschau-Objekt.** Vorher lud
  der Druckweg die Datei erneut von der Platte: War sie seit dem Aufbau der
  Vorschau ersetzt worden, druckte Fastra anderen Inhalt als das Fenster
  zeigte. Jetzt melden Bild- und PDF-Vorschau ihr geladenes Objekt an den
  Workspace, und gedruckt wird genau dieses Objekt; ohne geladene Vorschau
  lehnt der Auftrag sichtbar ab. Das macht den Weg zugleich synchron —
  kein festgehaltenes, womöglich schon geschlossenes Fenster und kein
  doppeltes Lesen der Kopf-/Fußzeilen-Einstellung im Ladefenster mehr.
  Der `print`-Selbsttest belegt die Zusage: Nach dem Ersetzen der Datei auf
  der Platte druckt Fastra weiter den sichtbaren Stand.
- **tool4d-Version nur noch aus der echten Bundle-Struktur.** Die Zuordnung
  verlangt nach Symlink-Auflösung exakt `tool4d….app/Contents/MacOS/tool4d`;
  ein Binary an fremder Stelle unter einem nur passend benannten
  Verzeichnis erhält keine fremde Versionsnummer mehr.

### Geprüft und dokumentiert

- **Einstellungen → Drucken erklärt die echte Reichweite:** Schriftgröße
  gilt auch für die gedruckte Markdown-Vorschau (seit v1.101.0),
  Zeilennummern nur für Quelltext, Kopf-/Fußzeile für Quelltext-, Hex- und
  Bildausdrucke. Hilfe (beide Sprachen) präzisiert, dass der
  Markdown-Ausdruck inhaltlich der Vorschau entspricht, die Schriftgröße
  aber aus den Druckeinstellungen kommt.
- **`print`-Selbsttest schärfer:** positiver Nachweis der gerenderten
  KaTeX-Formel („𝐸=𝑚𝑐2" in mathematischen Kursivzeichen im leerraumfreien
  PDF-Text — roher Quelltext enthielte gewöhnliche Buchstaben) statt nur
  der Abwesenheit des TeX-Quelltexts; die Menüprüfung verlangt die richtigen
  Titel der drei Druckpunkte, und das Druckblatt muss am erwarteten
  Dokumentfenster hängen (ein Fehler-Blatt zählt nicht).
- **Selbsttest-Runner meldet frühe Abstürze sofort:** Endet ein direkt
  gestarteter Testprozess ohne Ergebnis-Zeile, meldet der Runner den
  echten Exit-Code als FAIL, statt die volle Frist (beim print-Test vier
  Minuten) als irreführenden Timeout abzuwarten.
- **Toter Code entfernt:** der konstant `true` übergebene
  `monospaced`-Parameter des Text-Druckwegs samt unerreichbarem
  Proportionalschrift-Zweig und der ungenutzte `workspace`-Parameter des
  Markdown-Druckwegs.
- **ROADMAP konsistent:** Der WYSIWYG-Status steht nur noch an einer Stelle
  (beauftragt 2026-08-18); der erledigte Willkommens-Platzhalter-Eintrag
  ist raus — die Historie dazu steht im CHANGELOG zu v1.60.0.

## [v1.102.0] — 2026-08-18

### Neu

- **Druckoptionen direkt im Druckdialog.** Der Systemdialog hat jetzt einen
  „Fastra“-Abschnitt mit Schaltern für Kopf-/Fußzeile (die vier Eckangaben
  Dokumentname, Datum, Dateipfad, Seitenzahl) und — bei Quelltext — für die
  Zeilennummern. Die Dialog-Vorschau folgt sofort und paginiert bei den
  Zeilennummern live neu; die Wahl wird in den Einstellungen gemerkt und gilt
  damit auch für den nächsten Ausdruck. Beim Hex-Abzug entfällt der
  Zeilennummern-Schalter (der Abzug trägt seine Adressen selbst), beim
  Bildausdruck gibt es den Kopf-/Fußzeilen-Schalter. Damit ist die zu
  v1.100.0 bewusst gezogene Grenze „kein Zubehörfeld im Druckfenster“ nach
  dem Feedback der manuellen Druckabnahme aufgehoben.

## [v1.101.0] — 2026-08-18

Abarbeitung des Code-Reviews vom 2026-08-18 (16 Funde, alle bestätigt):
Korrekturen an der neuen Druckfunktion, ein Prozessgruppen-Race im
Git-Abbruchweg und eine kleine tool4d-Erkennungslücke.

### Behoben

- **Seitenumbruch des Textdrucks:** Eine Zeile, die die Seitengrenze schnitt,
  wurde unten auf der alten Seite angeschnitten gezeichnet und auf der
  Folgeseite noch einmal ganz ausgegeben. Eine volle Seite endet jetzt genau
  an der Oberkante der ersten Zeile, die nicht mehr passt — wie von Hilfe und
  Changelog zugesagt liegt jeder Umbruch zwischen zwei Zeilen.
- **Hex-Ansicht:** Nach dem Ausschalten von „Bearbeiten erlauben" zeigten die
  schreibgeschützten Zeilen die rohen Datei-Bytes, der Ausdruck enthielt aber
  weiterhin die offenen Änderungen. Anzeige und Drucksnapshot nutzen jetzt
  dieselben effektiven Bytes.
- **Drucksnapshot großer Dateien:** Beim Wechsel auf eine inhaltsgleiche
  Nachbarseite behielt der Ausdruck Abschnittsnummer und Hex-Basisadressen der
  alten Seite; nach einem fehlgeschlagenen Seitenwechsel druckte er den alten
  Abschnitt weiter. Gemeldet wird jetzt jeder abgeschlossene Ladevorgang, und
  ein Fehler leert die alte Seite.
- **Wirkungsloser Dekorationsrand:** Markdown- und PDF-Druck zeichnen keine
  Kopf-/Fußzeile; der dafür reservierte Rand verkleinerte dort trotzdem die
  Druckfläche. Er wird jetzt nur noch für Text-, Hex- und Bildausdruck
  reserviert.
- **Schriftgröße des Markdown-Ausdrucks:** Die Einstellung
  „Drucken → Schriftgröße" galt bisher nur für Text und Hex; Markdown druckte
  fest mit 11 pt. Jetzt gilt die Einstellung für alle Textfassungen.
- **Asymmetrische Druckerränder:** Kopf- und Fußzeile rechneten mit dem linken
  Rand auch rechts; bei asymmetrischen Systemrändern konnte die rechte Angabe
  in den unbedruckbaren Bereich laufen. Beide Ränder gehen jetzt getrennt ein.
- **Oberfläche beim Bild-/PDF-Druck:** Bild-Dekodierung und PDF-Öffnen liefen
  beim Druckbefehl auf dem Main-Thread und konnten die Oberfläche blockieren;
  beides lädt jetzt im Hintergrund.
- **Git-Abbruchweg:** Beendete sich ein Git-Prozess genau zwischen
  Abbruchsignal und Registrierung des SIGKILL-Nachschlags, blieb der
  Nachschlag unverwaltet und konnte nach einer Wiedervergabe der
  Prozessgruppen-ID theoretisch eine fremde Prozessgruppe treffen. Die
  Registrierung liegt jetzt vor den Signalen und wird nach Abschluss
  abgelehnt.
- **tool4d-Version:** Für ein versioniert benanntes Bundle
  („tool4d_v21….app"), das über PATH oder den gemerkten Pfad gefunden wurde,
  erschien die Version als unbekannt; jetzt gilt dieselbe Namensregel wie bei
  der Programme-Ordner-Suche.
- Der v1.100.0-Changelog-Eintrag versprach Drucken „für jede Ansicht";
  strukturierte Vergleichsansichten haben bewusst keinen Druckweg. Der Eintrag
  nennt diese Grenze jetzt.

### Intern

- Der `print`-Selbsttest schreibt bei gesetztem `FASTRA_PRINT_TEST_OUTPUT_DIR`
  in einen frischen UUID-Unterordner statt direkt in den angegebenen Ordner —
  vorher konnten gleichnamige Nutzerdateien überschrieben werden. Er prüft
  jetzt die ⌘P-/⌥⌘P-/⇧⌘P-Menüpunkte strukturell (ein synthetisches ⌘P-Event
  erreicht SwiftUI-Menübefehle nicht; ein echter Tastendruck wurde per
  System-Events-Probe belegt), weist die gerenderte KaTeX-Formel sowie Bild-
  und PDF-Ausdruck pixelbasiert nach; der Runner gibt ihm eine eigene, aus
  seinen Phasen abgeleitete Frist (240 s). Neue Regressionstests für
  Seitenrechtecke, Dekorationsrand, Hex-Overlay, Seitenmodelle,
  Git-Eskalation und tool4d-Versionserkennung.

## [v1.100.0] — 2026-08-17

Vollständige Druckfunktion. Fastra konnte bisher gar nicht drucken: Das
„Datei"-Menü hatte keinen Druckeintrag, und ⌘P war unbelegt.

### Neu

- **Drucken (⌘P) für Text-, Markdown-, Hex-, Bild- und PDF-Ansichten.**
  Gedruckt wird, was zu sehen ist: der Quelltext des Editors, die gerenderte
  Markdown-Vorschau, der sichtbare Abschnitt einer großen Datei, der Hex-Abzug,
  eine Bild-/SVG-Vorschau oder ein PDF-Dokument Seite für Seite. Der Menüpunkt
  nennt die Fassung mit, sobald ein Dokument mehr als eine anbietet
  („Drucken: Markdown-Vorschau…"). Strukturierte Vergleichsansichten
  (Git-/Datei-Diff nebeneinander) haben bewusst keinen Druckweg.
- **Markdown wahlweise gerendert oder als Quelltext.** Beide Fassungen stehen
  als eigene Menüpunkte im „Datei"-Menü; ⌥⌘P druckt immer den Quelltext. Die
  gerenderte Fassung geht über WebKit und enthält deshalb wirklich das, was die
  Vorschau zeigt — Tabellen, Formeln (KaTeX) und Diagramme (Mermaid). Der
  Auftrag wartet auf deren Fertigstellung, statt ein halbfertiges Dokument zu
  drucken.
- **Kopf- und Fußzeile mit Seitenzahlen** bei Quelltext, Hex-Abzug und
  Bildausdruck: Dokumentname und Datum oben, Dateipfad und „Seite n von m"
  unten. Bei einer abschnittsweise geladenen großen Datei nennt die Kopfzeile
  den gedruckten Abschnitt — ein Ausdruck, der wie die ganze Datei aussieht,
  aber nur ein Stück davon ist, wäre irreführend.
- **Zeilennummern im Ausdruck**, umgebrochene Fortsetzungszeilen rücken unter
  den Text ein. Neuer Einstellungsbereich „Drucken" für Zeilennummern,
  Kopf-/Fußzeile und Schriftgröße; „Papierformat…" (⇧⌘P) für Papiergröße und
  Ausrichtung.
- Der Seitenumbruch des Textausdrucks liegt immer zwischen zwei Zeilen. Der
  Hex-Abzug verkleinert seine Schrift so weit, dass eine Rasterzeile ganz auf
  die Seite passt — umgebrochen wäre das Raster unlesbar.
- Über zwei Megabyte Text fragt Fastra vor dem Drucken nach und nennt die
  geschätzte Seitenzahl. Das Aufteilen in Seiten muss auf dem Bedien-Thread
  laufen; ohne diese Frage stünde die Oberfläche bei einer sehr großen Datei
  ohne Erklärung still. Abgeschnitten wird nie.

### Technisch

- Neuer Selbsttest `print`: Er druckt alle sechs Fassungen ohne Drucker in
  PDF-Dateien und prüft am Ergebnis Seitenzahl und Inhalt — etwa dass der
  Vorschau-Ausdruck den Diagrammtext enthält und kein rohes Markdown, und dass
  keine Hex-Rasterzeile umbricht. Zum Schluss belegt er, dass ⌘P das
  System-Druckfenster am Dokumentfenster öffnet.

### Testinfrastruktur

- **Der lastabhängig rote Unit-Test „Veraltete Prüfung eines wiederverwendeten
  Tabplatzes verändert das neue Dokument nicht" ist erklärt und behoben** —
  ohne Produktänderung, das geprüfte Verhalten war die ganze Zeit korrekt.
  Gemessen: Im vollen parallelen Lauf stand der Main-Actor 6,98 s am Stück
  still (alle `@MainActor`-Tests teilen sich im selben Prozess einen Actor);
  die 5-Sekunden-Frist der Warteschleife verstrich vollständig in dieser
  Pause. Prüfung, Reload und Datei-Read liefen korrekt, nur nach dem
  Testfenster. `waitUntil` zählt jetzt nur noch Zeit, in der die Schleife
  wirklich an die Reihe kam; ein echter Hänger verbraucht die Frist
  unverändert. Details in AGENTS.md unter „Bekannte technische Fallen".

## [v1.99.3] — 2026-08-17

Abarbeitung des Code-Reviews vom 2026-08-17 (7 Funde: 1 P1, 4 P2, 2 P3;
alle behoben — vier Produkt-Fixes, drei Testhärtungen).

### Behoben

- **Fremdänderungs-Prüfung ohne Speicherlast:** Die Prüfung auf extern
  geänderte Dateien las die mögliche Fremdfassung bislang vollständig in den
  Speicher (bis 256 MiB pro Tab, parallel möglich), obwohl sie nur Hash,
  Größe und Dateiidentität vergleicht. Der Vergleichs-Snapshot entsteht
  jetzt streamend über 4-MiB-Blöcke — die Speicherlast ist damit unabhängig
  von der Dateigröße beschränkt.
- **Prüfanlässe gehen nicht mehr verloren:** Traf ein ausdrücklicher
  Fremdänderungs-Check (etwa nach einem Hex-Schreibvorgang) ein, während für
  denselben Tab schon eine Prüfung lief, wurde er stillschweigend verworfen —
  der Tab blieb bis zum nächsten Aktivierungsereignis veraltet. Solche
  Anlässe werden jetzt gemerkt und nach Abschluss der laufenden Prüfung mit
  frischem Zustand nachgeholt.
- **Keine falsche zweite Rückfrage nach „Behalten“:** Wurde ein Tab während
  einer laufenden Fremdänderungs-Prüfung dirty, entschied die Prüfung noch
  mit ihrer veralteten Lese-Entscheidung — „Behalten“ speicherte dann keinen
  Snapshot der akzeptierten Fremdfassung, und eine spätere reine
  Metadatenänderung fragte fälschlich erneut. Ändert sich der Dirty-Zustand
  während der Prüfung, wird das Ergebnis jetzt verworfen und sofort mit dem
  aktuellen Zustand neu geprüft.
- **Git-Abbruch kann keine fremden Prozesse mehr treffen:** Der nach
  SIGTERM geplante SIGKILL-Nachschlag auf die Git-Prozessgruppe blieb auch
  nach regulärem Prozessende aktiv; eine inzwischen neu vergebene
  Gruppen-ID hätte fremde Prozesse getroffen. Die Eskalation gehört jetzt
  dem Abbruch-Token, wird nach nachgewiesenem Gruppenende gelöscht und
  prüft die Gruppe unmittelbar vor der Zustellung erneut.

### Intern

- Testhärtungen aus demselben Review: `tabcompare` sendet wieder exakt
  einen Shift-Klick (stabile Vorbedingungen statt Klick-Wiederholung, die
  eine echte Klick-Regression verdeckt hätte); der 4D-Index-Workspace-Test
  wartet mit derselben gemeinsamen Frist wie die übrige Suite; die
  Fenster-Selbsttests holen Workspace und Fenster als Registry-Paar statt
  aus der unsortierten Fensterliste.

## [v1.99.2] — 2026-08-16

### Behoben

- **„Hilfe → tool4d finden…“ erkennt versionierte Bundle-Namen:** Ein real
  von 4D heruntergeladenes tool4d heißt versioniert (etwa
  `tool4d_v21_nightly_….app`); die Suche in den Programme-Ordnern fand aber
  nur den exakten Namen `tool4d.app`. Jetzt zählt jedes Bundle, dessen Name
  mit „tool4d“ beginnt; bei mehreren gewinnt die höchste Version aus dem
  Info.plist (numerisch verglichen, „21.0“ schlägt „20.10“).

## [v1.99.1] — 2026-08-16

Abarbeitung des Code-Reviews vom 2026-08-16 (8 Funde, alle behoben).

### Behoben

- **Automatische Spracherkennung bleibt nicht mehr hängen:** Folgt auf eine
  große Änderung sofort eine kleine, wurde die laufende Analyse verworfen und
  die Ersatzanalyse an einer nie gelieferten Länge gemessen — die Erkennung
  blieb dann auf dem alten Stand. Die Drosselung zählt jetzt nur noch
  tatsächlich gelieferte Analysen.
- **Schnelles Tippen hält keine verworfenen Dokument-Snapshots mehr:** Der
  Debounce-Auftrag der Spracherkennung liegt jetzt im Detector-Zustand statt
  in der wartenden Main-Queue-Closure; abgesagte Aufträge geben ihren
  Snapshot sofort frei statt erst nach 0,8 s.
- **App-Aktivierung blockiert die Oberfläche nicht mehr:** Der
  Platten-Fingerabdruck der Extern-Änderungs-Erkennung (`open`+`fstat` je Tab)
  entsteht jetzt in der Hintergrundprüfung statt auf dem Main-Thread — wichtig
  bei getrennten oder nicht reagierenden Datenträgern.
- **Kein Extern-Änderungs-Dialog mehr am falschen Tab:** Nach „Sichern unter“
  oder Verschieben im Dateibaum konnte ein veralteter Befund zum alten Pfad
  den neu gebundenen Tab treffen und dort Reload oder Dialog auslösen. Die
  Ergebnisübernahme und alle Reload-Pfade prüfen jetzt zusätzlich die URL.
- **„Behalten“ warnt bei unveränderten Bytes nicht erneut:** Ist die
  Fremdfassung anders groß als der Tab-Stand, liest die Prüfung bei
  ungespeicherten Änderungen die Bytes jetzt einmal im Hintergrund mit;
  „Behalten“ merkt sich die akzeptierte Fassung, und eine spätere reine
  Metadatenänderung erzeugt keinen weiteren falschen Dialog.
- **tool4d-Prüfung leckt nach Tabwechsel keinen Speicher mehr:** `cancel()`
  auf einem bereits abgeschlossenen Lauf installierte einen nie wieder
  gelösten Selbsthalter; Lauf- und LSP-Zustand blieben bis zum App-Ende im
  Speicher. Zusätzlich löst der Aufrufer seine Besitzreferenz jetzt auch bei
  gewechseltem Tab.
- **4D-Signaturhilfe folgt umgehängten Archiv-Symlinks:** Der Signatur-Cache
  löst 4DZ-Archivpfade jetzt wie normale Methodendateien vollständig auf;
  vorher konnte ein umgebogener Archiv-Symlink Signaturen aus dem alten
  Archiv liefern.

### Intern

- Totes Zustandsmodell der alten datumsbasierten Extern-Änderungs-Erkennung
  entfernt (`ExternalChange.Action`, `EditorTab.diskModificationDate` samt
  synchroner Datumsabfrage); Tests prüfen jetzt die tatsächlichen
  Beobachtungs- und Snapshot-Entscheidungen.

## [v1.99.0] — 2026-08-15

### Behoben

- **XPath navigiert nur mit aktuellen, gültigen Quellbereichen:** Nach einem
  Inhalts- oder Tabwechsel kann ein älterer Hintergrundindex weder Treffer
  installieren noch in das geänderte Dokument springen. Beim Schließen kehrt
  der Fokus in genau das Fenster zurück, das die Leiste geöffnet hat.
- **Der XML-Index lehnt beschädigte Struktur zuverlässig ab:** Fehlende
  Tag-Enden, mehrere Wurzeln, doppelte oder unvollständige Attribute und
  ungültige Entities werden verständlich gemeldet. CDATA, Emoji am Textanfang,
  Standard-Entities und sehr tiefe Dokumente behalten korrekte Sprungziele.
- **XPath-Eingabe und Vorschläge bewahren gültige Namen und `//`:** Wörter wie
  `ancestor` sind als Elementnamen erlaubt; `]` darf in einem zitierten
  Attributwert stehen und Descendant-Vorschläge bleiben in beliebiger Tiefe
  verfügbar.

### Tests

- **21 XPath-Regressionen decken Parser, Index, Modell und große Eingaben ab:**
  Darunter sind sechzehn beschädigte XML-Strukturen, 12.000 Verschachtelungen,
  CDATA/Emoji-Offsets, Entity-Vergleiche und ein Inhaltswechsel mit altem Index.

## [v1.98.0] — 2026-08-15

### Behoben

- **Eigene Vorlagen bleiben über mehrere Fenster erhalten:** Speichern,
  Importieren und Löschen führen den gemeinsamen Stand zusammen, statt
  zwischenzeitliche Änderungen eines anderen Fensters zu überschreiben.
- **Vorlagenimporte sind begrenzt und melden nur übernommene Einträge:** Fastra
  liest höchstens 1 MB, verwirft ungültige sowie reservierte IDs und zeigt die
  tatsächliche Anzahl importierter Vorlagen lokalisiert an.
- **Zeilenbezogene Vorlagen beachten LF, CRLF und CR:** Markdown-Überschriften,
  Dateipfade, Codeblöcke und Leerraum-Vorlagen enden zuverlässig an der
  jeweiligen Zeilengrenze.
- **„Aus Beispiel…“ lehnt mehrdeutige Sternchen ab:** Ein wörtliches `*` wird
  nicht mehr still als Platzhalter ausgegeben.

### Tests

- **Vorlagenbibliothek und mitgelieferte Muster besitzen neue Regressionen:**
  Die Tests decken konkurrierende Fensterstände, begrenzte Importe,
  reservierte IDs, mehrdeutige Beispiele und alle drei Zeilenendtypen ab.

## [v1.97.0] — 2026-08-15

### Behoben

- **UI-Skalierung aktualisiert die Mindestgröße des Einstellungsfensters:** Ein
  bereits geöffnetes Fenster übernimmt neue Skalierungswerte und bemisst seine
  Grenze am Inhalt statt am Rahmen.
- **Englische Einfüge-Befehle bleiben eindeutig:** Das Editor-Kontextmenü zeigt
  wieder „Paste“, während der Tabellen-Dialog ausdrücklich „Insert Table“
  verwendet. Überschriften zu Zeilenende-Leerraum behalten ihre Großschreibung.

### Tests

- **Fenstergröße und Lokalisierung besitzen neue Wächter:** Ein fensterloser
  AppKit-Test prüft anfängliche und aktualisierte Inhaltsgrößen; das
  Lokalisierungs-Audit lehnt doppelte englische Schlüssel ab.

## [v1.96.0] — 2026-08-15

### Behoben

- **Die automatische Spracherkennung folgt gleich langen Ersetzungen:** Ersetzt
  neuer Inhalt einen ungespeicherten Text vollständig, prüft Fastra ihn auch
  dann erneut, wenn seine Zeichenzahl unverändert bleibt.
- **JSON-Prüfpositionen berücksichtigen alle Zeilenenden:** Die Rückfallebene
  für Byte-Offsets zählt neben LF nun auch CRLF und CR als Zeilenumbruch.

### Tests

- **Zwei Regressionen belegen Neuprüfung und Positionszählung:** Die Tests
  decken gleich lange Inhaltswechsel sowie LF-, CRLF- und CR-Zeilenenden ab.

## [v1.95.0] — 2026-08-15

### Behoben

- **Duplikate entfernen bewahrt echte Leerzeilen am Dateiende:** Das bloße
  Datei-End-Newline zählt nicht mehr als zweite leere Zeile und löscht dadurch
  keine tatsächlich vorhandene Leerzeile.

### Tests

- **Eine Regression trennt Leerzeilen vom Datei-End-Newline:** Der Test deckt
  eine und zwei echte Leerzeilen vor dem abschließenden Zeilenumbruch ab.

## [v1.94.0] — 2026-08-15

### Behoben

- **Ersetzte tool4d-Prüfungen räumen ihren Prozess zuverlässig auf:** Ein
  abgebrochener LSP-Lauf bleibt bis zum kontrollierten Prozessstopp erhalten,
  auch wenn unmittelbar die nächste Prüfung beginnt.
- **Beschädigte 4D-Eingaben bleiben begrenzt:** Fastra lehnt verschlüsselte
  Komponenteneinträge, übergroße Methodendateien und unplausibel hohe
  klassische Parameternummern ab, statt Chiffretext zu lesen oder ungebremst
  Speicher zu belegen.
- **4D-Strings bleiben auch bei unvollständigem Escape im Dokumentbereich:**
  Ein Schluss-Backslash erzeugt keinen Token mehr, der über das Dateiende ragt.
- **4D-Formularregeln unterscheiden Wahrheitswerte von Zahlen:** JSON-Schema-
  Werte wie `true` und `1` gelten bei `enum` und `const` nicht mehr als gleich.

### Tests

- **Sechs Regressionen belegen die Schutzgrenzen:** Die Tests decken
  Prozessabbruch, ZIP-Verschlüsselung, Dateigröße, Parameternummer, Tokenbereich
  und typgenaue JSON-Gleichheit ab.

## [v1.93.0] — 2026-08-15

### Behoben

- **Verworfene Dateifilter brechen ihre Arbeit wirklich ab:** Beim schnellen
  Tippen oder bei aufeinanderfolgenden Dateiänderungen laufen überholte
  Hintergrundscans nicht mehr bis zur Sicherheitsgrenze weiter.
- **Nachbarordner öffnen im auslösenden Fenster:** Bei mehreren Fenstern bleibt
  jede Auswahl im Nachbarordner-Menü an den Workspace ihres ursprünglichen
  Seitenleistenkopfs gebunden.

### Tests

- **Regressionen prüfen Abbruchweitergabe und Fensterbindung:** Die Tests
  belegen den Abbruch des abgelösten Scans und zwei nacheinander ausgelöste
  Nachbarordner-Menüs mit getrennten Workspaces.

## [v1.92.0] — 2026-08-15

### Behoben

- **Finder-Öffnen bringt das Dokumentfenster nach vorn:** Ist die Suchmaske
  eines passenden Fensters geöffnet, wählt Fastra beim Öffnen einer Datei von
  außen nun ausdrücklich das zugehörige Dokument statt der Suchmaske.

### Tests

- **Eine Regression prüft Dokument- und Suchfenster desselben Workspace:**
  Selbst wenn die Suchmaske in der Vordergrund-Reihenfolge zuerst steht, muss
  der Finder-Pfad das Dokumentfenster wählen.

## [v1.91.0] — 2026-08-15

### Behoben

- **Einzel-Ersetzen funktioniert in allen geöffneten Dokumenten:** Der
  „Ersetzen“-Befehl verwendet nun den ausgewählten Treffer samt Ziel-Tab,
  respektiert schreibgeschützte Ansichten und springt nach dem asynchronen
  Neulauf zum nächsten vorhandenen Treffer.
- **Fenster überschreiben keine gemeinsam gespeicherten Listen mehr:**
  Zuletzt benutzte Projekte, Suchverlauf und Suchordner werden vor jeder
  Änderung mit dem aktuellen persistenten Stand zusammengeführt.

### Tests

- **Regressionen prüfen Ziel-Tab, Weitersuchen und zwei Fenster:** Die Tests
  decken Einzel-Ersetzen einschließlich schreibgeschützter Tabs sowie
  konkurrierende Änderungen an Projekten, Verlauf und Suchordnern ab.

## [v1.90.0] — 2026-08-15

### Behoben

- **Dateivergleiche zählen Windows-Zeilen korrekt:** Ein CRLF-Zeilenumbruch
  wird in der zweispaltigen Ansicht als ein gemeinsamer Trenner behandelt.
  Dadurch erscheinen zwischen echten Zeilen keine erfundenen Leerzeilen mehr,
  und Zeilennummern sowie Änderungsblöcke bleiben korrekt ausgerichtet.

### Tests

- **Eine Regression prüft CRLF-Zeilen im Dateivergleich:** Drei echte Zeilen
  müssen genau drei Anzeigezeilen mit der Änderung an Zeile zwei ergeben.

## [v1.89.0] — 2026-08-15

### Behoben

- **Der Markdown-Erstnutzungshinweis bleibt im auslösenden Fenster:** Bei
  mehreren geöffneten Dokumentfenstern zeigt nur noch der Workspace den
  Hinweis, in dem ein Formatbefehl oder das Einfügen eines Bildes ausgeführt
  wurde. Selbsttests lesen dabei dieselbe isolierte Einstellungs-Suite wie die
  Oberfläche.

### Tests

- **Eine Regression prüft Sender und Empfänger:** Das Ereignis trägt den
  auslösenden Workspace und wird von einem anderen Workspace abgewiesen.

## [v1.88.0] — 2026-08-15

### Behoben

- **Minifizieren blockiert große JSON- und XML-Dokumente nicht mehr:** Die
  Verarbeitung läuft wie das Formatieren im Hintergrund. Fastra übernimmt das
  Ergebnis nur, wenn Dokument, Tab und Auswahl seit dem Start unverändert
  geblieben sind.

### Tests

- **Regressionen prüfen Ausführung und Editorpfad:** Eine kontrolliert
  angehaltene Transformation muss den UI-Thread freigeben und auf dem
  Main-Thread zurückkehren; der echte Minify-Befehl muss sein Ergebnis
  anschließend asynchron über den revisionsgebundenen Editorpfad anwenden.

## [v1.87.0] — 2026-08-15

### Behoben

- **Extern ersetzte Dateien werden auch mit beibehaltenem oder älterem
  Änderungsdatum erkannt:** Fastra vergleicht beim Zurückkehren in die App
  Dateiidentität, Größe, Änderungs- und Statuszeit. Nur bei einer Abweichung
  prüft es den Inhalt im Hintergrund; reine Metadatenänderungen lösen dadurch
  kein unnötiges Neu-Laden aus.
- **Mehrere Fenster verlieren keine zuletzt geöffnete Datei mehr:** Vor dem
  Ergänzen der gemeinsamen Liste lädt jedes Fenster den aktuellen Stand neu.
  Ein länger offenes zweites Fenster kann Einträge des ersten damit nicht mehr
  durch seine veraltete lokale Kopie löschen.

### Tests

- **Regressionen prüfen konservierte Zeitstempel und zwei Fenster:** Ein
  atomarer Fremd-Write mit unverändertem Datum muss den sauberen Tab neu laden;
  zwei vorab geöffnete Workspaces müssen anschließend beide Recent-Dateien im
  gemeinsamen Store erhalten.

## [v1.86.0] — 2026-08-15

### Behoben

- **Force Push bleibt an die bestätigte Adresse gebunden:** Der eigenständige
  Force-with-Lease-Befehl zeigt nun neben Remote, Ref und Commit-IDs auch die
  effektive Push-Adresse. Ändert sie sich während der Bestätigung, bricht
  Fastra ab; beim anschließenden Git-Prozess steht die geprüfte Adresse nur in
  der Prozessumgebung und kann nicht durch eine neue Remote-Konfiguration
  ersetzt werden.
- **Git-Lesevorgänge mit unterschiedlicher Prozesskonfiguration werden nicht
  mehr zusammengelegt:** Gleiche Argumente reichen für die Deduplizierung nur
  noch aus, wenn auch Umgebung, Command-Konfiguration, Standardeingabe und
  Ausführungsgrenzen identisch sind. Damit kann eine Remote-Prüfung nie das
  Ergebnis einer anders gebundenen Prüfung erhalten.
- **Beendete Git-Prozesse hinterlassen keine weiterlaufenden Helfer:** Hält ein
  Hook oder Kindprozess geerbte Ausgabekanäle offen, beendet Fastra nach dem
  Elternprozess die verbliebene Prozessgruppe kontrolliert, statt nur die
  eigenen Pipe-Enden zu schließen.
- **Geerbte Git-Trace-Schalter können keine Netzwerkdiagnose mehr einschalten:**
  Fastra entfernt alle `GIT_TRACE*`-Variablen sowie `GIT_CURL_VERBOSE`, bevor
  ein Git-Prozess startet. Dadurch können vertrauliche Header weder unbemerkt
  in der Fehlerausgabe noch in einer Trace-Datei landen.

### Tests

- **Regressionen prüfen Adresswechsel, Prozessrichtlinien, Kindprozesse und
  Trace-Variablen:** Die Tests belegen den Abbruch vor einem umgeleiteten Force
  Push, getrennte Coordinator-Slots, das Ende eines abgekoppelten Helfers und
  die bereinigte Prozessumgebung.

## [v1.85.0] — 2026-08-15

### Behoben

- **Hex-Speichern bleibt bei fremden Änderungen geschlossen:** Vor dem
  atomaren Ersetzen prüft Fastra jeden in der Vorschau gezeigten Altwert
  erneut. Hat ein anderes Programm eines dieser Bytes geändert, bleibt die
  Datei unangetastet und die geplante Änderung sichtbar.
- **Große Binärdateien blockieren beim Speichern nicht mehr die Oberfläche:**
  Fastra kopiert und ändert sie jetzt in begrenzten Abschnitten auf einem
  Hintergrund-Thread, statt die vollständige Datei in den Speicher zu laden.
- **Abschnittsansichten können nicht mehr an Sonderdateien hängen:** Byte- und
  Textseiten öffnen nur reguläre Dateien nichtblockierend; ein nachträglich
  auf eine FIFO, einen Socket oder ein Gerät umgebogener Pfad wird abgewiesen.
- **Schnelle Seitenwechsel zeigen keinen veralteten Abschnitt mehr:** Bei der
  Folge 0 → 1 → 0 kann die späte Antwort des ersten Ladevorgangs die neu
  angeforderte Seite 0 nicht mehr überschreiben.

### Tests

- **Regressionen decken Vorschaukonflikte, Abschnittsgrenzen und FIFO-Pfade
  ab:** Die Tests prüfen den unveränderten Fremdstand, Änderungen über mehrere
  Kopierabschnitte, den sofortigen Abbruch beider Seitenreader und einen
  deterministisch verzögerten 0-1-0-Seitenwechsel.

## [v1.84.0] — 2026-08-15

### Behoben

- **Die Änderungsvorschau zählt Windows-Zeilen wieder richtig:** CRLF wird im
  vollständigen Vorher/Nachher-Vergleich als ein gemeinsamer Zeilenumbruch
  behandelt. Dadurch erscheinen keine erfundenen Leerzeilen mehr und die
  angezeigten Zeilennummern bleiben mit dem Dokument ausgerichtet.

### Tests

- **Ein Regressionstest prüft CRLF in der vollständigen Vorschau:** Drei echte
  Dokumentzeilen müssen genau drei ausgerichtete Diff-Zeilen mit den Nummern
  1, 2 und 3 ergeben.

## [v1.83.0] — 2026-08-15

### Behoben

- **Verworfene Restore-Ladevorgänge ersetzen die Tab-Wahl nicht mehr:** Wurde
  beim Wiederherstellen mehrerer Dateien ein noch ladender Tab entwertet
  (etwa nach „Projekt schließen“), sprang die Auswahl zeitversetzt auf den
  beim Ladestart gemerkten Vorgängertab zurück — auch wenn inzwischen bewusst
  eine andere Registerkarte gewählt war. Der Rücksprung passiert jetzt nur
  noch, wenn der verworfene Lade-Platzhalter selbst noch aktiv war.

## [v1.82.0] — 2026-08-15

### Behoben

- **Quelltext-Klicks scrollen die Vorschau nicht mehr zurück:** Fanden die
  Nachzieh-Versuche eines früheren Klicks ihr Ziel erst in einem späten
  Anlauf, konnten sie einen inzwischen erfolgten neueren Sprung wieder
  wegscrollen; ebenso machte ein parallel laufender Inhaltstausch einen
  gerade sichtbaren Sprung durch das Wiederherstellen seiner zuvor gemerkten
  Scrollposition rückgängig. Jetzt zählt allein der jüngste Klick, und ein
  erfolgreicher Sprung entwertet die gemerkte Scrollposition.

## [v1.81.0] — 2026-08-14

### Neu

- **Quelltext-Klick richtet die Markdown-Vorschau aus:** Ein normaler Klick in
  den Editor scrollt die integrierte Vorschau zum passenden Markdown-Block und
  versucht, ihn mittig anzuzeigen. Tastaturbewegungen, Suchsprünge,
  Rechtsklicks und programmatische Selektionen lösen den Abgleich nicht aus.
  Überholte Nachzieh-Schritte eines vorherigen Vorschau-Klicks werden dabei
  entwertet, damit sie den anschließend bewusst gewählten Quelltextausschnitt
  nicht wieder wegscrollen.

### Tests

- **Der Markdown-Sprungtest arbeitet nun in beide Richtungen:** Er klickt im
  echten WebKit-Dokument in einen mehrzeiligen Absatz, setzt die Vorschau
  zurück nach oben und klickt anschließend über die AppKit-Ereignisqueue weit
  unten in den echten Editor. Cursorzeile, WebKit-Scrollposition, Quellmarker
  und Zielgeometrie müssen gemeinsam stimmen.

## [v1.80.0] — 2026-08-14

### Behoben

- **Zeilennummern und Faltleiste scrollen wieder mit dem Dokument:** Der
  dokumenthohe Floating-Gutter bestimmt seine sichtbaren Zeilen nun im
  Koordinatensystem der Textansicht und rechnet Zeichen-, Hover- und
  Klickpositionen anschließend in seine lokale Ansicht um. Dadurch zeigt ein
  langes, mehrzeiliges Dokument oben wieder die ersten und unten die letzten
  Zeilennummern; Auswahlhintergrund und Faltmarkierungen bleiben ausgerichtet.

### Tests

- **Der schwierige prozedurale Dokumentkorpus prüft den echten Gutter:** Ein
  2.400-zeiliges Soft-Wrap-Dokument wird im realen Editoraufbau nach ganz oben
  und ganz unten gescrollt. Textansicht und tatsächlich zum Zeichnen gewählte
  erste Gutter-Zeile müssen jeweils übereinstimmen. Der In-App-Test
  `softwrapanchor` verlangt dieselbe Übereinstimmung auch beim Umschalten von
  Soft Wrap.

## [v1.79.0] — 2026-08-14

### Behoben

- **Große umgebrochene Dokumente blockieren beim ersten Layout kürzer:**
  CodeEditTextView erzeugt für die zehntausenden Umbruchfragmente einer
  Megazeile keine einzelne Zufallskennung mehr. Eine erst bei Bedarf erzeugte
  Generation pro tatsächlich aufgebauter logischer Zeile plus fortlaufendem
  Fragmentindex hält die Kennungen für View-Reuse eindeutig. Der intern
  erzeugte Klartextspeicher meldet seine bereits vollständigen Schrift- und
  Farbattribute außerdem sofort als gültig, statt AppKit beim ersten CoreText-
  Layout die gesamte Megazeile noch einmal prüfen zu lassen. Extern
  übergebene Textspeicher bleiben unverändert.
- **Geschlossene Suchmasken hinterlassen keine veralteten Sprungziele:**
  Treffer, Navigation und Vorschau werden beim Schließen gemeinsam verworfen;
  Bearbeiten bei geschlossener Maske startet weiterhin keine versteckte Suche.
- **Verspätete Sitzungswiederherstellung respektiert „Projekt schließen“:**
  Ein noch laufender Datei-Load kann den gerade geschlossenen Projektordner
  nicht über seinen fertigen Tab erneut öffnen.
- **Schreibgeschützte Git-Vorversionen bleiben unverändert:** Die Wahl der
  Zeilenenden ist dort deaktiviert und kann den Tab weder ändern noch fälschlich
  als ungespeichert markieren.

### Tests

- **Der 4,36-MB-Geschwindigkeitstest verlangt echte sichtbare Text-Views:**
  Ein ausgebliebenes Startlayout kann den Test nicht mehr durch einen eigenen
  Layout-Aufruf bestehen. Der Main-Thread-Herzschlag misst im 10-ms-Takt bei
  unveränderter Grenze von 250 ms. Der prozedurale Mehrformat-Korpus schaltet
  Soft Wrap über den echten Editor-Controller ein und prüft beide
  Scrollbalkenzustände.

## [v1.78.0] — 2026-08-13

### Behoben

- **Eine als JSON gemerkte `.txt`-Datei behält Soft Wrap am Fensterrand:**
  JSON startet nun ebenso wie Reiner Text mit Soft Wrap. Dadurch fällt eine
  große Textdatei nach einer früheren manuellen JSON-Wahl beim erneuten Öffnen
  nicht mehr auf eine ungebrochene Megazeile zurück. Eine ausdrücklich
  gespeicherte eigene Abweichung bleibt wirksam.
- **Der Belastungstest prüft den tatsächlich gemeldeten Öffnungspfad:**
  `loadperf` merkt für die prozedurale 4,36-MB-`.txt`-Megazeile JSON und
  verlangt am echten Editor neben kurzen Main-Thread-Pausen nun Soft Wrap am
  Fensterrand, mehrere Umbruchfragmente und keinen horizontalen Scrollbalken.

## [v1.77.0] — 2026-08-13

### Behoben

- **Git-Aktionen bleiben an ihrem sichtbaren Zustand gebunden:** Ein normaler
  Push bricht ab, wenn der erste konfigurierte Remote nicht aufgelöst werden
  kann, statt unbemerkt den nächsten Remote zu verwenden. Externe
  Git-Änderungen aktualisieren außerdem offene Index- und HEAD-Vorversionen.
- **Git-Vorversionen sind konsequent schreibgeschützt:** Suchen und
  Treffernavigation funktionieren weiterhin, einschließlich Auswahl und
  Scrollen in der nativen Vorversionsansicht. Ersetzen, Formatieren,
  Minifizieren und Prüfen werden dort weder angeboten noch als erfolgreicher
  Modellzugriff gezählt.
- **Ein verspäteter Sitzungs-Restore überschreibt keinen Nutzerwechsel mehr:**
  Wird während des Ladens ein anderes Projekt geöffnet, bleiben dessen Tabs,
  aktiver Tab und Projektkontext unangetastet.
- **Formatieren und Minifizieren verwenden den wirksamen Formattyp direkt:**
  Der Produktpfad folgt damit derselben geprüften JSON-/XML-Formatwahl wie die
  Befehlsfreigabe, auch bei einer manuellen JSON-Wahl für eine `.txt`-Datei.

## [v1.76.1] — 2026-08-13

### Behoben

- **Das Öffnen einer 4,36-MB-Megazeile blockiert die App nicht mehr:** Der
  Ladeabschluss veröffentlicht den fertigen Tab nur einmal, Footer-Statistiken
  werden gebündelt und in einem Durchlauf gezählt, und eine geschlossene
  Suchmaske startet keine unsichtbare Volltextsuche. Das Editor-Framework
  vermeidet außerdem drei vollständige attributierte Kopien derselben Zeile
  sowie wiederholte Soft-Wrap-Durchläufe während der unmittelbar
  aufeinanderfolgenden SwiftUI-Startaktualisierungen.
- **Der Geschwindigkeitstest deckt jetzt den tatsächlichen Öffnungspfad ab:**
  Ein prozedural erzeugtes `.txt`-Dokument läuft durch `Workspace.loadFile`,
  Soft Wrap und den echten Editoraufbau. Der Main-Thread-Herzschlag bleibt bis
  eine Sekunde nach dem sichtbaren Editor aktiv, statt bereits im Lade-Callback
  zu enden.

## [v1.76.0] — 2026-08-12

### Behoben

- **Soft Wrap bleibt auch bei einer einzelnen Megazeile schnell und frei
  schaltbar:** Fastra erzeugt nur die sichtbaren Umbruch-Views, verwendet das
  vollständige Fragmentmodell für exaktes Scrollen weiter und beschleunigt den
  Wortumbruch langer alphanumerischer Folgen. Die in 1.75.0 eingeführte
  automatische Abschaltung samt Sperre ist vollständig entfernt.
- **Der Wechsel einer großen `.txt`-Datei zu JSON bleibt stabil und
  responsiv:** Provisorische Startgeometrie wird nicht mehr als vollständig
  sichtbar behandelt; Syntaxfarben werden abschnittsweise geladen und folgen
  dem Scrollen. Veraltete Geometriebereiche können beim Sprachwechsel keinen
  `IndexSet`-Absturz mehr auslösen.

### Verbessert

- **Formatieren ist in der Fußzeile sichtbar:** Der Schalter bleibt auch im
  Textmodus auffindbar und erklärt dort, dass zuerst JSON oder XML gewählt
  werden muss. Nach der Wahl formatiert er auch mehrere MiB große Dokumente im
  Hintergrund.
- **Der prozedurale Belastungskorpus prüft den vollständigen Produktpfad:** Die
  serialisierten 4,36-MB-Tests decken Soft Wrap, Scrollen, sichtbare
  Fragment-Views, progressives JSON-Einfärben sowie JSON-/XML-Formatierung und
  die Editorübernahme ab; eine zusätzliche reine Buchstabenfolge schützt den
  ungünstigsten Wortumbruchfall.

## [v1.75.0] — 2026-08-12

### Behoben

- **Dokumente mit einer einzelnen Megazeile bleiben responsiv:** Fastra setzt
  Soft Wrap nur für das betroffene Dokument automatisch aus, portioniert die
  unsichtbare CoreText-Arbeit und begrenzt Syntax-Highlighting auf den echten
  Bildschirmausschnitt. Eine 4,36-MB-Datei öffnet dadurch ohne minutenlange
  Folgearbeit; der horizontale Scrollbalken erhält den vollständigen Text.
- **Manuell gewähltes JSON oder XML lässt sich unabhängig von der Endung
  formatieren:** Auch eine `.txt`-Datei folgt nun der bewussten Formatwahl.
  Mehrere MiB große Formatierungen laufen außerhalb des UI-Threads und werden
  nur übernommen, wenn Dokument und Auswahl inzwischen unverändert blieben.

### Verbessert

- **Schwierige große Dokumente besitzen einen dauerhaften Testkorpus:** Die
  Tests erzeugen TXT, JSON, XML, CSV und Markdown in der gemeldeten
  Größenklasse prozedural aus erfundenem, ungültigem Base64-artigem Text. Es
  werden weder Nutzerdaten noch große Fixture-Dateien ins Repository gelegt.

## [v1.74.0] — 2026-08-12

### Hinzugefügt

- **Änderungen lassen sich als Liste oder Ordnerbaum anzeigen:** Der neue
  Umschalter verwendet in der Baumansicht dieselben Ordner-Symbole und
  Aufklapp-Henkel wie der Dateien-Reiter. Die Seitenleiste lässt sich für lange
  Pfade nun bis 760 Punkte verbreitern.
- **Einfach- und Doppelklick unterstützen schnelles Durchsehen:** Ein
  Einfachklick öffnet eine kursive, wiederverwendbare Vorschau; ein Doppelklick
  oder die erste Bearbeitung macht den Tab dauerhaft.

### Verbessert

- **Gelöschte Dateien bleiben inspizierbar:** Ihr Name erscheint
  durchgestrichen, ein Klick lädt die passende Vorversion aus Index oder HEAD
  in einen schreibgeschützten Editor. Tabtitel und Schloss sind rot; ein
  Schreibversuch zeigt die Erklärung direkt an der Einfügemarke.
- **Datei-Tabs bleiben eindeutig lesbar:** Vollständige Dateinamen bestimmen
  die variable Tabbreite; die Leiste scrollt horizontal. Inaktive Tabs besitzen
  weiterhin eine eigene Fläche und einen sichtbaren Rand.
- **Git-Sicherheit und Bedienung sind sichtbarer:** Alle kleinen Knöpfe über
  der Änderungen-Liste reagieren auf Hover. Verwerfen einzelner, mehrerer oder
  aller Änderungen bleibt bestätigt; auch „Letzten Commit ergänzen“ verlangt
  jetzt vor dem Umschreiben des Commits eine ausdrückliche Bestätigung.
- **Vorschauen bleiben auch unter Last eindeutig:** Rasches Durchsehen bricht
  ersetzte Datei-Ladevorgänge kooperativ ab; Cursor, Ausschnitt und
  Vergleichsauswahl wandern nicht auf die nächste Vorschau. Projektwechsel
  können verspätete Datei- oder Git-Ladevorgänge nicht zurückdrehen, und
  gemischte Git-Löschzustände lesen die richtige Fassung aus Index oder HEAD.

## [v1.73.0] — 2026-08-12

### Behoben

- **Lange Undo-/Redo-Folgen bleiben absturzfest:** Gebündelte Textänderungen
  scrollen erst nach dem vollständigen Aktualisieren des Text- und
  Zeilen-Speichers. Der im 2.000-Runden-Dauertest beobachtete Absturz in
  `scrollSelectionToVisible` tritt dadurch nicht mehr auf.
- **Speichern scrollt kein fremdes Fenster mehr:** Dokumentbefehle, Suche,
  Treffer-Navigation und Git-Aktionen besitzen nur noch ein eindeutiges
  Dokumentfenster als Ziel. Ist stattdessen Hilfe, Einstellungen oder ein
  anderes Hilfsfenster vorn, bleibt ein Dokument im Hintergrund unberührt.
- **Markdown-Bilddateien folgen exakt ihrem Undo-Schritt:** Link und neu
  erzeugte Datei sind direkt derselben Undo-Gruppe zugeordnet. Identische
  Linktexte werden nicht mehr verwechselt; veränderte oder ausgetauschte
  Dateien und Ordner werden vor Undo, Redo und Verwerfen geschützt.
- **Git-Remote-Fehler bleiben sichtbar und lokal begrenzt:** Ein defekter
  Remote entfernt keine bereits aufgelösten Push-Ziele mehr. Gekürzte oder
  fehlgeschlagene Git-Ausgaben werden nicht als vollständiger Stand
  veröffentlicht; die echte Git-Meldung bleibt sichtbar.
- **Test-Runner räumen sicherer auf:** Prozessgruppen werden nur signalisiert,
  wenn sie nachweislich dem Runner gehören. GUI-Sperren unterscheiden
  wiederverwendete Prozess-IDs anhand der Startzeit, und Performance-Läufe
  werden erst nach vollständig erfolgreicher Zustandswiederherstellung
  gespeichert.

### Verbessert

- **Tabwechsel blockieren die Oberfläche nicht mehr mit Dateisystemarbeit:**
  Git-Wurzel und Projektordner werden im Hintergrund bestimmt und nur für den
  weiterhin aktiven Tab übernommen.
- **Drag-and-drop und lange Editorsitzungen verursachen weniger Arbeit:** Beim
  Ziehen eines Bildes prüft Fastra nur noch die deklarierten Datentypen statt
  wiederholt die vollständigen Bilddaten zu laden. Veraltete 4D-Signaturanfragen
  werden verworfen, erledigte Bild-Undo-Schritte behalten keine globalen
  Beobachter, und Git liest für Remote-Vergleiche keine lokalen Branches mehr
  doppelt ein.

## [v1.72.1] — 2026-08-11

### Behoben

- **Eine ausdrücklich aktualisierte Branch-Liste zeigt externe Wechsel sicher:**
  Läuft beim Aktualisieren bereits ein vollständiger Git-Lesevorgang, folgt
  danach genau ein neuer Lauf. Ein externer Checkout kann dadurch nicht mehr
  im Ergebnis des schon vorher begonnenen Lesevorgangs verschwinden.

### Verbessert

- **Tests hinterlassen keine verstreuten Preferences- und Temp-Dateien mehr:**
  Unit-Tests, In-App-Selbsttests und der Dauertest laufen jeweils in einer
  eigenen Wegwerf-Sandbox für temporäre Dateien und Core-Foundation-
  Preferences. Der äußere Runner entfernt leere, von `cfprefsd` verzögert
  zurückgeschriebene Test-Domains erst nach dem Prozessende. Erfolg, Fehler,
  Timeouts und Signale räumen außerdem Kindprozesse auf; nur wiederverwendbare
  Build- und Dependency-Caches bleiben erhalten.
- **Selbsttests geben Systemzustand zuverlässig zurück:** Tests mit Copy/Paste
  sichern die Zwischenablage itemgetreu und auf Platte und stellen sie auch
  nach einem App-Absturz wieder her. Sparkle startet in Selbsttests nicht, und
  über LaunchServices gestartete Debug-Bundles werden danach wieder
  abgemeldet. Diagnosebeweise bleiben privat und auf fünf Läufe begrenzt.

## [v1.72.0] — 2026-08-11

### Hinzugefügt

- **Ahead/Behind ist für jeden Remote sichtbar:** Seitenleiste und Commit-Graph
  unterscheiden lokale und entfernte Branches, zeigen den Stand je Remote und
  geben mehreren Remotes dauerhaft unterscheidbare Farben.
- **Push besitzt eine gebundene Vorschau:** Fastra holt zuerst den aktuellen
  Remote-Stand, zeigt Ziel, Adresse, Commit und die zu übertragenden
  beziehungsweise lokal fehlenden Commits. Zwischen Vorschau und Ausführung
  werden alle Werte erneut geprüft. Ein abgelehnter Nicht-Fast-Forward-Push
  wird verständlich erklärt; Force-with-Lease bleibt ein eigener, ausdrücklich
  bestätigter Folgeschritt.
- **Mehrere Remotes lassen sich getrennt pushen:** Jeder lokal konfigurierte
  Remote erhält im Änderungen-Tab eine eigene vollständig klickbare Fläche;
  zwei Ziele stehen bei normaler Breite nebeneinander. Jeder Push besitzt seine
  eigene Vorschau und Bestätigung. Bewusst gewählte Pushs verändern die
  Upstream-Konfiguration nie, auch nicht bei einem Branch ohne Upstream.

### Verbessert

- **Selbsttestzeiten werden je Mac lokal protokolliert:** Standard- und
  Langläufe besitzen getrennte, begrenzte Historien und warnen bei deutlichen
  Verschlechterungen oder einem veralteten Langlauf. Ein gemeinsamer GUI-Lock
  verhindert, dass parallele Fenstertests ihre Ergebnisse verfälschen; feste
  Wartezeiten des Runners wurden durch kurze Zustandsabfragen ersetzt.

### Behoben

- **Gespeicherte Fenster gehen auch bei einem sehr langsamen Start nicht mehr
  verloren:** Die Wiederherstellung wartet auf die tatsächliche Registrierung
  des ersten Dokumentfensters, statt den gesamten gespeicherten Zustand nach
  zehn Sekunden still zu verwerfen.
- **Der Projektkontext folgt dem aktiven Datei-Tab:** Auch tief verschachtelte
  und ungetrackte Dateien zeigen immer die Wurzel ihres Git-Repositories. Das
  gilt beim normalen Tabwechsel ebenso wie für den impliziten Wechsel nach dem
  Schließen eines Tabs aus einem anderen Projekt.
- **⌘W schließt ausschließlich im aktiven Fenster:** Auch ein Fenster mit
  geöffnetem Ordner und leerem Willkommen-Tab kann kein Dokumentfenster im
  Hintergrund mehr als versehentliches Ziel verwenden.

## [v1.71.0] — 2026-08-11

### Hinzugefügt

- **„Speichern unter“ bietet eine Formatauswahl:** Fastra schlägt für neue
  Text- und Markdown-Dateien `.txt` beziehungsweise `.md` vor. Das Menü enthält
  alle gebündelten Syntaxsprachen sowie CSV und XML, setzt beim Wechsel die
  passende Endung und lässt weiterhin jede eigene Endung von Hand zu.
- **Dateien lassen sich duplizieren:** Das Rechtsklickmenü im Dateibaum erzeugt
  kollisionsfreie Namen wie `Notiz Kopie.md` und `Notiz Kopie 2.md` und öffnet
  die Kopie sofort. Dokument-Tabs besitzen nun dieselben Dateiaktionen sowie
  „Speichern“, „Diesen Tab schließen“ und „Andere Tabs schließen“; ohne
  gespeicherte Datei bleiben unpassende Aktionen sichtbar deaktiviert.

### Verbessert

- **Umbenennen beginnt mit dem vorhandenen, vollständig markierten Namen:**
  Direktes Tippen ersetzt ihn; Pfeil rechts setzt den Cursor ans Ende, wenn nur
  etwas angehängt werden soll.
- **Der aktive Tab bleibt vollständig sichtbar:** Nach Öffnen, Schließen oder
  Dokumentwechsel scrollt die Tab-Leiste zum aktiven Dokument. Eine manuell
  gewählte Scrollposition bleibt bis zu einer solchen Änderung erhalten.
- **Die aktuelle Zeile ist in Hell und Dunkel klarer erkennbar:** Der
  kontrastreichere Hintergrund läuft auch durch die Zeilennummern-Spalte. Im
  Hellmodus setzt sich eine Textauswahl als helleres Blau klar davon ab; die
  bewährte dunkle Darstellung bleibt unverändert.

### Behoben

- **Klammerartige Fließtextzeilen lösen keine Code-Einrückung mehr aus:** In
  `.txt`- und Markdown-Dateien wird eine Zeile wie `(1,5) …` nach Return nicht
  vier Zeichen eingerückt; eine leere unmittelbare Vorzeile setzt eine zuvor
  vorhandene Einrückung zuverlässig zurück.
- **Markdown-Bilder landen einheitlich unter `images`:** Das gilt für
  Zwischenablage und Drag-and-drop. Beim Ziehen zeigt der Editor die wirkliche
  Einfügemarke, folgt der Mausposition und scrollt am oberen oder unteren Rand.
- **Rückgängig umfasst eingefügte Bilddateien:** ⌘Z entfernt neben dem von
  Fastra eingefügten Link nur die bei genau diesem Paste/Drop neu erzeugte
  Datei; ⌘⇧Z stellt beides wieder her. Bereits vorhandene oder manuell
  verlinkte Dateien bleiben unangetastet.

## [v1.70.1] — 2026-08-11

### Behoben

- **Globale Menübefehle wirken im vordersten Dokumentfenster:** Nach einer
  Sitzungswiederherstellung mit mehreren Fenstern konnten unter anderem
  „Neuer Tab“, „In Markdown umwandeln“ und Einträge aus „Zuletzt benutzt“
  noch den zuletzt erzeugten statt den aktuell bedienten Arbeitsbereich
  treffen. Fastra löst diese Befehle nun über das tatsächliche vorderste
  Dokumentfenster auf.
- **Der Dauertest stellt seinen vorausgesetzten Vordergrundzustand selbst
  her:** Vor simulierten Benutzeraktionen aktiviert er Fastra und den
  konkreten Editor. Dadurch werden verlorene GUI-Ereignisse nicht mehr als
  Produktfehler protokolliert; fehlgeschlagene Responder-Befehle enthalten
  zugleich eine genaue Fokusdiagnose.

## [v1.70.0] — 2026-08-11

### Behoben

Vollständige Abarbeitung des Code-Reviews vom 2026-08-11 (28 Funde, alle
triagiert und bestätigt):

- **Git-Aktionen sind geschlossen gegen mehrdeutige Ziele und fremde Daten:**
  Push-Adressen stehen nicht mehr in der Prozessargumentliste; mehrere
  Push-Adressen und URL-Umschreibregeln führen zu einem sichtbaren Abbruch.
  Ein unversionierter Ordner wird beim Verwerfen nicht mehr rekursiv samt
  ignorierter Inhalte gelöscht, und Fastra entfernt nie selbst einen
  möglicherweise fremden `index.lock`.
- **Markdown-Bilder sind gegen parallele Änderungen abgesichert:** Quelle und echter
  Zielordner bleiben über geöffnete Dateideskriptoren gebunden, Teilkopien
  werden nie sichtbar und eine gleichzeitig entstandene Datei wird nicht
  überschrieben. Bildnamen werden als sichere Markdown-Links maskiert. Die
  Vorschau beobachtet auch umhängbare Verzeichnis-Symlinks, ohne dafür
  Dateisystemzugriffe auf dem Main-Thread auszuführen.
- **Fensterzustände bleiben eindeutig:** Eine laufende Markdown-Umwandlung
  bleibt auch nach dem Schließen ihres Fensters diesem Lauf zugeordnet; andere
  Fenster erklären die Belegung und bieten keinen wirkungslosen Knopf an.
  Die 4D-Parameterhilfe blendet einen alten Aufruf sofort aus, verdichtet
  Archivarbeit auf den jüngsten Cursorstand und folgt umgehängten Symlinks.
- **Grenz- und Fehlerpfade melden sich korrekt:** Smart Paste prüft das
  Ausgabelimit auch nach dem abschließenden Leeren der Pipes, Datei-Proben
  verschlucken keine Lesefehler, Undo zeigt Backup-Fehler verständlich und
  fehlgeschlagene Test-Defaults bleiben zur erneuten Bereinigung registriert.
- **Testwerkzeuge greifen nicht in Arbeitsdaten ein:** Der Dauertest kopiert
  ein konfiguriertes 4D-Projekt vollständig in seine isolierte Testwelt und
  schreibt nie in die Quelle zurück. Zwischenablage-Besitz wird nur noch für
  echte test-eigene Kopieraktionen beansprucht; fehlende Selbsttest-Binaries
  und ungültige LaunchServices-Bundles liefern Exit 2 als Umgebungsfehler.

## [v1.69.0] — 2026-08-10

### Behoben

Vollständige Abarbeitung des Code-Reviews vom 2026-08-10 (30 Funde, alle
triagiert und bestätigt). Schwerpunkte:

Git-Sicherheit:

- **Fastra löscht kein fremdes `index.lock` mehr:** Der Abbruchpfad des
  Index-Locks merkt sich beim Erwerb die Dateiidentität (Gerät + Inode) und
  entfernt die Lock-Datei nur, wenn sie unverändert die eigene ist. Vorher
  konnte in einem engen Zeitfenster der frisch angelegte Lock eines anderen
  Git-Prozesses gelöscht werden — mit Risiko eines beschädigten Index.
- **„Verwerfen" wirkt nur noch im bestätigten Repository:** Einzel- und
  Mehrfach-Verwerfen frieren den Repository-Kontext vor der Rückfrage ein.
  Wechselt das Projekt, während der Bestätigungsdialog offen ist, bricht die
  Aktion mit sichtbarer Meldung ab, statt gleichnamige Dateien im neuen
  Repository zu verwerfen oder zu löschen.
- **Push geht an die geprüfte Adresse:** Der Push wird per Konfigurations-Pin
  an genau die Adresse gebunden, die die Sicherheitsprüfung bestätigt hat.
  Eine zwischenzeitlich extern umgebogene Remote-Konfiguration kann den
  laufenden Push nicht mehr auf ein nie bestätigtes Ziel umlenken.

Dateisicherheit:

- **Größenprüfung und Inhalt stammen jetzt garantiert aus derselben Datei:**
  Editor-Laden, Undo-Backups und Vorschau-Bilder lesen am selben
  Dateideskriptor, an dem Typ, Größe und Identität geprüft wurden. Ein
  Symlink- oder Datei-Austausch im richtigen Moment konnte vorher die
  32-MiB-Grenze umgehen und beliebig große Dateien in den Speicher ziehen.
- **`md-clip`-Ausgaben haben ein hartes Gesamtlimit:** Ein defektes
  Konvertierungsprogramm kann Fastra nicht mehr über unbegrenzt wachsende
  Ausgabepuffer zum Absturz bringen; stattdessen erscheint ein verständlicher
  Konvertierungsfehler.

Markdown und Editor:

- **Die Vorschau bleibt nicht mehr leer, wenn man sofort nach dem Öffnen
  tippt:** Das jeweils neueste Fragment wird vollständig geladen, auch wenn
  die Erstnavigation noch nicht gestartet war.
- **Die Vorschau läuft beim schnellen Tippen nicht mehr hinterher:** Wartende
  Render-Anforderungen werden verdichtet — nur die jüngste wird gerendert
  („der jüngste gewinnt").
- **Verlinkte Bilder aktualisieren sich zuverlässig:** Der Bildwächter
  beobachtet zusätzlich den Ordner des symlink-aufgelösten Ziels.
- **Kein fremder Import-Zustand mehr in Zweitfenstern:** Jedes Fenster zeigt
  nur noch den eigenen Umwandlungsfortschritt; das eigene Angebot bleibt
  auch während einer fremden Umwandlung sichtbar.
- **Parallele Bild-Drops kollidieren nicht mehr beim Anlegen des
  `images`-Ordners:** Anlage, Besitzentscheidung und Kopie laufen unter
  demselben Lock.
- **„Einfügen mit passender Einrückung" doppelt die Einrückung nicht mehr,**
  wenn der Cursor bereits hinter Einrückungszeichen steht: Der vorhandene
  Präfix wird in den ersetzten Bereich aufgenommen.
- **Fensterwiederherstellung verklemmt sich nicht mehr,** wenn ein Fenster
  während des Ladens geschlossen wird: Jeder Ladevorgang meldet sein Ende
  jetzt garantiert genau einmal.

4D-Unterstützung:

- **Signaturhilfe:** Veraltete Hilfe kehrt nach dem Ausblenden nicht mehr
  zurück; Code hinter einem schließenden `*/` bekommt wieder Hilfe und
  Vervollständigung; Datei- und Archivzugriffe laufen vollständig im
  Hintergrund statt bei jeder Cursorbewegung auf dem Main-Thread.
- **Vervollständigung:** Der manuelle Auslöser (⌃Leertaste) wirkt nur noch im
  auslösenden Fenster; ein bereits von v1.66.0 gepatchter Build-Checkout wird
  jetzt korrekt auf die neue Patch-Position migriert.
- **Hervorhebung:** Projekt- und Komponentenmethoden mit vielen Wortteilen
  werden vollständig hervorgehoben; nicht lesbare Einträge (tote Symlinks)
  gelangen nicht mehr in den Methodenindex.

Testinfrastruktur (ohne Produktverhalten, aber Teil der Zusagen an Agenten):

- `selftest.sh` meldet herausgefilterte Fenstertests jetzt als Skips und
  liefert dann zwingend Exit 2 statt eines irreführenden Exit 0; eine
  Trap-Bereinigung räumt bei Abbruch auf; die Fensteraktivierung trifft per
  PID das richtige Bundle. Der `pasteindent`-Selbsttest und die
  Soak-Bereinigung sichern die Zwischenablage des Nutzers und stellen nur
  noch nachweislich test-eigenen Inhalt wieder her; der Soak-Lauf setzt
  4D-Dateien nur noch zurück, wenn ihr Inhalt exakt dem Teststand entspricht.

## [v1.68.3] — 2026-08-09

### Behoben

Zweiter Block der Abarbeitung des Code-Reviews vom 2026-08-09
(Markdown-Bildablage und Vorschau):

- **Der Bildlink landet nach asynchronem Kopieren nicht mehr an einer
  inzwischen veränderten Stelle:** Paste und Drop merken sich beim Start eine
  revisionsgebundene Einfügemarke (Tab, Inhalts- und Auswahlrevision,
  Auswahl). Nur ein völlig unverändertes Ziel ersetzt die damalige Auswahl;
  nach Tippen oder Cursorbewegung wird der Link an der aktuellen Position
  rein eingefügt, ohne neu markierten Text zu löschen.
- **Ein `images`-Symlink kann die Bildablage nicht mehr aus dem
  Dokumentordner herausleiten:** Ist `images` ein symbolischer Link oder
  eine Datei, wird die Ablage mit verständlicher Meldung abgewiesen, statt
  still ins Linkziel zu schreiben.
- **Ein Verzeichnis mit Bildendung (z. B. `archiv.png`) wird nicht mehr als
  Bild kopiert:** Die Drop-Einteilung prüft den symlink-aufgelösten Dateityp;
  ein Symlink auf ein echtes Bild bleibt zulässig.
- **Zwischenablage-Bilder blockieren die Oberfläche nicht mehr:** Auch der
  Paste-/Browser-Drop-Pfad dekodiert und schreibt jetzt im Hintergrund
  (bisher nur der Datei-Drop).
- **Parallele Bildablagen kollidieren nicht mehr beim Dateinamen:** Die
  Paste-Ablage serialisiert Namenswahl und Schreiben je Zielordner; die
  Dateikopie wiederholt bei einem belegten Namen die Suffixsuche.
- **Mehrere gleichzeitig gezogene Dateien behalten ihre Reihenfolge:** Die
  Drop-Sammlung sortiert nach Provider-Index statt nach Callback-Tempo.
- **Die Vorschau zeigt nach Stil- oder Dokumentwechsel keinen alten Inhalt
  mehr:** Ein liegengebliebenes Render-Fragment des vorherigen Ladevorgangs
  wird beim vollständigen Neuladen verworfen.
- **Ein per Symlink referenziertes Bild erscheint jetzt in der Vorschau:**
  Typ- und Größenprüfung laufen am aufgelösten Ziel statt am Link.

## [v1.68.2] — 2026-08-09

### Behoben

Erster Block der Abarbeitung des Code-Reviews vom 2026-08-09 (Fensterwahl beim
Beenden und Tab-Schließen):

- **Der Beenden-Rückfall kann nicht mehr das Suchfenster statt des
  Dokumentfensters nach vorn holen:** `CommandTargeting.registeredWindow`
  schließt Such- und Hilfefenster im Registry-Rückfall jetzt aus. Vorher
  konnte die Sicherungsrückfrage vor dem Suchfenster erscheinen, während das
  betroffene Dokument unsichtbar blieb.
- **Beenden würfelt die Fensterreihenfolge nicht mehr durcheinander:** Die
  Rückfrageschleife läuft jetzt in echter Vordergrund-Reihenfolge über die
  eingefrorene Fensterliste statt über die ungeordnete `allLive`-Menge, holt
  nur noch Fenster mit sicherungspflichtigen Tabs nach vorn und erfasst die
  Sitzung erst nach den Dialogen — so bleibt beim nächsten Start das echte
  Vorderfenster vorn, und ein per „Sichern unter…“ erst im Dialog benannter
  Tab landet trotzdem in der Wiederherstellung.
- **Abgebrochenes Tab-Schließen lässt den aktiven Tab unverändert:**
  `closeTab` und `closeOtherTabs` stellen bei „Abbrechen“ oder gescheitertem
  Sichern den zuvor aktiven Tab wieder her, statt den abgefragten Tab aktiv
  zu lassen.
- Tote Doppelimplementierungen entfernt (`descendantTextView`-Kopien in
  EditorContextMenu und MarkdownAssist, unbenutztes
  `CommandTargeting.targetWorkspace()`).

## [v1.68.1] — 2026-08-09

### Behoben

Nacharbeit aus dem vollen Selbsttest- und Dauertestlauf zu v1.68.0:

- **Nach dem ersten Vorschlags-Popup blieb die Ein-Zeichen-Filterung für
  immer aktiv** (neuer CESE-Patch 4b-3): Upstream deklariert
  `completionWindowDidClose()`, ruft es aber nirgends auf — Fastras
  `windowIsOpen` wurde dadurch nie zurückgesetzt, und nach dem ersten Popup
  öffnete jedes einzelne getippte Zeichen die Liste. Das Schließen wird
  jetzt im zentralen `willClose()` gemeldet. Gefunden von der neuen
  `completion4d`-Phase.
- **Der manuelle Ein-Zeichen-Trigger wird nicht mehr scharfgeschaltet, wenn
  Esc nur ein offenes Popup schließt** (Patch 4b-2 verschoben: Meldung erst
  nach dem isVisible-Zweig) und verfällt zusätzlich nach 0,5 s ohne
  folgenden Request.
- **Cmd-/Shift-Klicks im Änderungen-Panel stornieren den wartenden
  Einzelklick-Öffner nicht mehr:** Auswahl-Aufbau lässt eine zuvor per
  Einzelklick angeforderte Datei weiterhin öffnen; nur ein neuer
  Plain-Klick oder Doppelklick ersetzt bzw. storniert den Warteposten
  (Selbsttest `gitmultidiscard` schreibt den Vertrag fest).
- **Die Sitzungswiederherstellung gibt unter Fremdlast nicht mehr nach 2 s
  auf:** Das Wartefenster auf das erste SwiftUI-Fenster beträgt jetzt 10 s.
  Vorher ließ ein langsamer Kaltstart alle weiteren Fenster weg — im
  Dauertest kam nach dem Neustart nur 1 von 3 Fenstern zurück (Soak-Befund
  2026-08-09 unter kontrollierter Fremdlast).

## [v1.68.0] — 2026-08-09

Etappe 4 des Soft-Wrap-Pakets (Beschluss 2026-07-19), Teil 1 und 2:
Einrückungsprofile und „Einfügen und Einrückung angleichen". Teil 3 — die
rein visuelle Einrückung von Soft-Wrap-Folgezeilen — bleibt als eigener
Roadmap-Punkt offen; die BBEdit-Semantik der drei Modi ist dort bereits
erhoben und festgehalten.

### Hinzugefügt

- **Einrückungsprofil pro Format:** Im Soft-Wrap-Optionsmenü der Fußzeile
  wählbar — die Tab-Taste fügt einen Tabulator oder 2/3/4/8 Leerzeichen
  ein, die Tabbreite (2/3/4/8 Spalten) bestimmt die Darstellung.
  Werkstandard bleibt das bisherige Verhalten (vier Leerzeichen, Tabbreite
  vier). Das Profil wird wie Soft Wrap pro Dokumentformat gespeichert,
  wirkt sofort in allen offenen Dokumenten und über Neustarts hinweg;
  „Für … auf Werkseinstellung zurücksetzen" nimmt es mit zurück.
- **„Einfügen und Einrückung angleichen"** (Bearbeiten-Menü, ⌥⇧⌘V; BBEdit
  „Paste and Match Indentation", Handbuch 16.0.2 S. 89): Der
  Clipboard-Block landet auf der Einrückung der Zielzeile — gemeinsame
  Basis-Einrückung entfernt, relative Verschachtelung erhalten, Ergebnis in
  Tabs/Leerzeichen des wirksamen Profils. Leere Zielzeile → die zuletzt
  davor stehende nicht leere Zeile zählt; Leerzeilen bleiben leer; der
  Zeilenendungsstil des Dokuments bleibt erhalten; ohne abschließenden
  Clipboard-Umbruch endet auch das Ergebnis ohne. Die gesamte Einfügung ist
  eine Undo-Aktion. Bei Rechteck- oder Mehrfachauswahl erklärt der Befehl
  sichtbar, dass er dort nicht wirkt — niemals nur der erste Bereich.

### Geändert

- **Alle Einrückungswege teilen ein Profil:** Tab-Taste und
  Return-Auto-Indent (Editor-Konfiguration), Einrücken/Ausrücken sowie
  Tabs↔Leerzeichen verwenden dieselben Profilwerte. Einrücken setzt beim
  Leerzeichen-Werkstandard jetzt vier Leerzeichen statt wie bisher einen
  Tab — vorher benutzten Tab-Taste und „Einrücken" unterschiedliche
  Einheiten. Eine Profiländerung formatiert bestehenden Text nie
  automatisch um.

### Intern

- Neue Unit-Tests für Profil-Persistenz/-Validierung (inklusive
  unveränderter Alt-Payloads), die Whitespace-Ausdrucksformen und
  tabellarische Fälle des Einfüge-Algorithmus (verschachtelt, gemischte
  Tabs/Spaces, Leerzeilen, CRLF, fehlender End-Umbruch, Unicode, leere und
  mittige Zielzeilen). Fenster-Selbsttest `pasteindent` prüft den echten
  Befehlsweg samt Einzel-Undo. Die BBEdit-Live-Gegenprüfung per Automation
  scheiterte in dieser Sitzung an der fehlenden System-Events-Freigabe;
  die Semantik stammt aus dem Handbuch (S. 89/125/262) und ist in den
  Tabellentests festgeschrieben.

## [v1.67.1] — 2026-08-09

### Behoben

Zwei offene Funde aus dem langen Dauertest (2026-08-07/08):

- **Ein geschlossenes Fenster kommt beim Öffnen einer weiteren Datei nicht
  mehr zurück.** Der Kaltstart-Beobachter, der gepufferte Finder-Open-URLs
  ausliefert, blieb dauerhaft registriert — jedes später erzeugte Fenster
  stieß damit eine Nachlieferung aus dem Öffnen-Puffer an und konnte Dateien
  eines längst geschlossenen Fensters wieder öffnen (mit 1.63.3
  reproduziert). Der Beobachter meldet sich jetzt nach der ersten
  Auslieferung nach Kaltstart-Ende ab; `sessionrestore` und `coldopen`
  prüfen die Zustellwege weiter.
- **Wurzel des Nachzieh-Scrollens behoben** (CodeEditSourceEditor-Patch
  4c-2): Nach einem Treffer-Sprung verglich der Editor-Reconcile den
  SwiftUI-Zustand (nur Zeile/Spalte, `range == .notFound`) mit den
  aufgelösten Controller-Positionen — nie gleich, der Zweig feuerte bei
  jeder SwiftUI-Neubewertung erneut und konnte die aktive Ansicht beim
  Markieren mit der Maus nachziehen. Der Vergleich läuft jetzt über
  `controller.resolveCursorPosition`; ein bereits angewandter Sprung gilt
  als gleich und der Zweig wird still. Sprung- und Scroll-Selbsttests
  (`jump`, `bgscroll`, `scrolljump`, `dragscroll`, `dragnoscroll`,
  `multisearch`, `markdownjump`) bleiben grün; die ursprüngliche
  Kriech-Beobachtung war nicht deterministisch reproduzierbar und bleibt
  zur Bestätigung im Blick.

## [v1.67.0] — 2026-08-09

### Verbessert

Die beiden zusammengehörigen Markdown-Vorschau-Punkte aus dem Code-Review
vom 2026-08-06 — gemeinsam umgesetzt über dasselbe Fundament (Rendern im
Hintergrund, abgesichert über eine Generationsnummer):

- **Ein extern ausgetauschtes Bild erscheint jetzt in der offenen Vorschau.**
  Fastra beobachtet die Elternordner aller referenzierten Bilder über FSEvents
  (`MarkdownImageWatcher`, mehrere Pfade, ohne Projektbindung) und spielt bei
  einer Änderung generationengesichert ein frisches Fragment ein; der
  Bild-Token aus Pfad, Änderungsdatum und Größe umgeht dabei WebKits
  Speicher-Cache. Vorher zeigte die Vorschau die alte Fassung, bis sich
  Markdown, Dokumentpfad oder Darstellungsstil änderten. Geprüft am echten
  Vorschau-Pfad: neuer Fenster-Selbsttest `mdimagewatch` tauscht die Datei am
  gleichen Pfad aus und misst die dargestellte Bildbreite (1 px → 2 px).
- **Das Vorschau-Fragment entsteht nicht mehr auf dem UI-Thread.** Alle
  cmark-Renderläufe laufen über eine serielle Hintergrund-Queue — auch die
  synchronen Einstiege, denn die cmark-Extension-Registrierung ist global und
  parallele Läufe wären ein Wettlauf. Bei vielen Bildern oder Bildern auf
  einem Netzlaufwerk konnte das Tippen vorher sichtbar hängen; veraltete
  Ergebnisse verwirft die Vorschau über ihre Generationsnummer.

## [v1.66.1] — 2026-08-09

### Behoben

- **Der Fristablauf der Markdown-Umwandlung aus der Zwischenablage beendet
  jetzt die ganze Prozessgruppe.** md-clip startet über denselben
  Prozessgruppen-Launcher wie Git; vorher überlebten von md-clip gestartete
  Kindprozesse (pandoc, Helfer) den Abbruch (Roadmap „Bekannte Fehler";
  Regressionstest mit echtem Enkelprozess).
- **`setSelectedRange` weist ungültige Auswahlbereiche ab** (neuer
  CodeEditTextView-Patch 4t-2): Ein `{NSNotFound, 0}` aus veraltetem State
  konnte über den Attachment-Beobachter ein `IndexSet` bauen und die App
  beenden — die Plural-Form filterte bereits, die Singular-Form übernahm
  ungeprüft. Die bestehende Auswahl bleibt bei einem abgewiesenen Bereich
  stehen (Regressionstest).
- **Ein per SIGKILL beendeter Git-Vorgang lässt keinen toten `index.lock`
  mehr zurück:** Läuft die SIGTERM-Schonfrist unter Last ab, bevor git
  aufräumt, entfernt Fastra die nachweislich eigene Lockspur jetzt selbst —
  vorher hing jede weitere Git-Aktion an ihr fest (sporadisch in vollen
  Testläufen beobachtet).
- **Testinfrastruktur räumt ihre Preferences-Domains vollständig ab:** Der
  Registry-Purge entfernt jetzt auch die geleerten Plist-Dateien; ein voller
  `swift test`-Lauf hinterlässt null Test-Domains (vorher sammelten sich
  hunderte 42-Byte-Reste pro Tag an).

## [v1.66.0] — 2026-08-09

### Behoben

Robustheit-Nacharbeit aus dem Code-Review vom 2026-08-02 — die beim damaligen
Release v1.60.1 bewusst zurückgestellten Punkte, gebündelt nach Thema:

- **I/O-Härtung:** Alle vollständigen Datei-Reads (Suche, Apply, Undo, Laden)
  laufen über einen gemeinsamen, deskriptorbasierten Pfad: nicht blockierendes
  Öffnen (eine benannte Pipe kann den Ladevorgang nicht mehr festhalten),
  Typprüfung am geöffneten Deskriptor statt am Pfad (kein
  Symlink-Umbiegefenster mehr) und eine 256-MiB-Obergrenze mit chunkweisem
  Lesen — eine unerwartet riesige Datei landet nicht mehr komplett im
  Speicher, die Ordnersuche weist sie als eigenen Skip-Grund aus. Das
  4DZ-Zentralverzeichnis ist auf 32 MiB gedeckelt, Komponenten-Methodendateien
  werden am symlink-aufgelösten Pfad geprüft. Ein Datei-Set mit einer
  Symlink-Wurzel arbeitet ab sofort auf dem kanonischen Ziel — ein Apply
  ersetzt damit nie mehr den Link selbst.
- **Git:** Der Push nennt sein Ziel als expliziten Refspec und bricht bei
  Detached HEAD sichtbar ab; unmittelbar vor der Netzwerkaktion wird das
  Push-Ziel erneut aus Git gelesen. Beim Verwerfen bleiben Konfliktdateien
  ausgenommen, und fehlgeschlagene Löschungen unversionierter Dateien werden
  sichtbar gemeldet statt verschluckt. Im Änderungen-Panel öffnen zwei
  schnelle Klicks auf verschiedene Zeilen nur noch die zuletzt geklickte
  Datei, und ein Projektwechsel im Doppelklick-Wartefenster öffnet nichts
  mehr aus dem alten Projekt.
- **Nebenläufigkeit/UI:** `Workspace.shared` und die Kontextaktivierung
  konvergieren immer auf den letzten Stand; der 4D-Methoden-Scan bricht nach
  einem Projektwechsel wirklich ab; die Scroll-Wiederherstellung gilt pro
  Fenster statt prozessweit; die Markdown-Import-Leiste erscheint nur im
  auslösenden Fenster; die Session-Wiederherstellung meldet ihren Abschluss
  auch dann, wenn das Fenster vorher geschlossen wurde; die 4D-Signaturhilfe
  liest Methodendateien und Archive im Hintergrund statt beim Tippen auf dem
  Main-Thread (Cache-Treffer bleiben synchron).
- **Undo/Apply:** Rückgängig lädt Backups nacheinander statt alle vorab in
  den Speicher und überspringt bereits restaurierte Einträge vor dem
  Backup-Zugriff. Der ungenutzte `planSHA256` ist entfernt; das test-only
  `apply(plan:)` läuft jetzt als dünner Adapter über den produktiven
  Transaktionskern — die Apply-Sicherheitstests prüfen damit den echten
  Schreibpfad statt einer Kopie.
- **4D-Sprachhelfer:** Die Vervollständigung schweigt in Kommentaren und
  String-Literalen; der manuelle Aufruf (Esc/⌃Leertaste) liefert schon ab
  einem Zeichen (neuer CESE-Patch meldet den manuellen Weg); die
  Signaturhilfe kennt Blockkommentare (`/* … */`, auch mehrzeilig) und
  findet Methodendateien auf case-sensitiven Dateisystemen über die
  Schreibweise aus dem Index; verlinkte Methodendateien werden indexiert;
  der Tokenizer begrenzt die Longest-Prefix-Suche auf die Wortzahl des
  längsten Tabelleneintrags (keine quadratischen Kosten auf Prosa-Zeilen).
- **Editor-Details:** Der Doppelklick-Zellenpatch rückt clusterweise zurück
  (kein Sprung mitten in Emoji/kombinierte Zeichen); die Rechteckauswahl
  zählt Spalten ohne komplette Zeilenkopien; die Emoji-Selektor-Operationen
  weiten Auswahlgrenzen auf ganze Zeichen aus (kein Doppel-Selektor an der
  Auswahlkante); nicht geschlossene HTML-Elemente der Markdown-Vorschau
  schließen erst am Dokumentende statt mitten im Text.
- **Selbsttest-/Skript-Hygiene:** Fixture-Anlegefehler zählen als
  Umgebungsproblem (Exit 2 statt 1); der Defaults-Janitor behält seine
  Skript-Spur, wenn `pkill` scheitert; `screenshot-run.sh` stellt den
  vorherigen Appearance-Wert exakt wieder her; `selftest.sh` räumt seine
  stderr-Dateien auf (bei echten FAILs bleiben sie mit sichtbarem Pfad zur
  Diagnose liegen); der `completion4d`-Selbsttest prüft zusätzlich den
  manuellen Ein-Zeichen-Aufruf und die Kommentar-Stille.

## [v1.65.1] — 2026-08-09

### Behoben

- **Alt-Doppelklick „Gehe zum Ziel“ springt im Fenster des Klicks.** Die Geste
  holte ihren Workspace aus dem globalen `Workspace.shared` statt aus dem
  geklickten Fenster — dieselbe Fehlerklasse wie die mit v1.64.0 behobenen
  Menübefehle, beim damaligen Umbau übersehen. Bei zwei offenen Fenstern
  öffnete der Methodensprung die Zieldatei dadurch im falschen Fenster und
  konnte dort sogar eine gleichnamige Methode des anderen Projekts treffen
  (reproduziert mit dem neuen Zwei-Fenster-Selbsttest `gototargetwin`; der
  Klick ins hintere Fenster ließ dieses unverändert und öffnete stattdessen
  im vorderen dessen eigene `ZielMethode.4dm`). Die Zielwahl läuft jetzt über
  `CommandTargeting.workspace(for:)`.
- **Der Wächter `window-targeting-audit.sh` erfasst jetzt auch
  `Workspace.shared`.** Bisher prüfte er nur direkte Fensterzugriffe über
  `NSApp.windows` — genau deshalb blieb die Stelle oben unentdeckt.
  Lesezugriffe auf `Workspace.shared` außerhalb einer begründeten
  Ausnahmeliste sind jetzt ebenfalls ein Baufehler; Zuweisungen und
  `===`-Identitätsvergleiche bleiben erlaubt. Gegen den echten Verstoß
  geprüft: Vor dem Fix meldete er exakt die fehlerhafte Zeile, danach nichts.

## [v1.65.0] — 2026-08-09

### Behoben

- **Fastra bricht unter Last nicht mehr beim Rückgängigmachen ab.** Nach
  langer Arbeit mit mehreren großen Dokumenten konnte ein Undo die App ohne
  Rückfrage beenden: Das Editor-Layout arbeitete in einem kurzen Fenster noch
  mit den Zeilen des alten, längeren Texts und griff damit hinter das neue
  Textende (NSRangeException). Zwei Sicherungen greifen jetzt: Das Layout
  läuft nicht mehr gegen einen erkennbar inkonsistenten Zwischenstand an,
  und eine veraltete Zeilen-Range wird vor dem Zugriff ehrlich auf das
  aktuelle Textende geklemmt. Gefunden im langen realistischen Dauertest
  (`app/soak-test.sh`, Absturz nach ~1600 Aktionen); Regressionstest
  `TextLinePrepareForDisplayClampTests`.
- **Hintergrundfenster scrollen nicht mehr ungefragt.** Nach einem
  Treffer-Sprung konnte ein nie angefasstes Fenster im Hintergrund spontan
  zu seinem alten Sprungziel zurückscrollen, sobald eine prozessweite
  Einstellung (etwa der UI-Zoom) alle Editor-Ansichten neu bewertete. Das
  Nachziehen der Einfügemarke bleibt für alle Fenster erhalten; nur das
  Scrollen ist jetzt an das aktive Fenster gebunden. Ebenfalls ein Befund
  des langen Dauertests; neuer Fenster-Selbsttest `bgscroll`.

## [v1.64.0] — 2026-08-08

### Behoben

- **Menübefehle wirken wieder in dem Fenster, das man gerade bedient.** Bei
  zwei offenen Dokumenten konnte ⌘B im Hintergrundfenster formatieren, an
  einer nie angeklickten Stelle. Betroffen waren acht Befehle: Fett und
  Kursiv, Dokument formatieren, minifizieren und prüfen, Zeilen sortieren,
  Spalte einfügen und die Spaltenauswahl. Ursache war eine Fenstersuche über
  eine ungeordnete Liste — sie lieferte bei mehreren Fenstern ein zufälliges.
- **„Formatieren", „Minifizieren" und „Prüfen" nehmen die Dateiendung aus dem
  eigenen Fenster.** Sie lasen sie bisher aus dem zuletzt aktivierten
  Dokument und schrieben in ein möglicherweise anderes — bei zwei Fenstern
  konnten das verschiedene Dateien sein.
- **Ein Bild landet samt Datei im selben Dokument.** Beim Einfügen aus der
  Zwischenablage kam der Editor aus dem vorderen Fenster, der Ablageort der
  Bilddatei aber aus dem zuletzt aktivierten. Zeigten die auf verschiedene
  Fenster, lag die Datei neben dem einen Dokument und der Link im anderen.
- **Fastra bricht nicht mehr ab, wenn in ein Dokument noch nie geklickt
  wurde.** Ein frisch geöffneter Editor hat keine Auswahl; wurde in diesem
  Zustand ein Bild eingefügt oder ein Formatbefehl ausgelöst, endete die
  Anwendung ohne Rückfrage. Auslösbar, indem man ein Bild in ein gerade
  geöffnetes Markdown-Dokument zieht.
- **Die Rückfrage beim Beenden zeigt, worum es geht.** Bisher konnte eine
  Meldung zu einem Dokument „Ohne Titel" erscheinen, das in keinem Fenster
  und keinem Tab zu finden war. Gefragt wird jetzt nur noch für Dokumente
  mit einem echten Fenster; dieses kommt nach vorn, und der betroffene Tab
  wird sichtbar gemacht. Nach „Abbrechen" steht wieder der vorherige Tab
  vorn.

## [v1.63.3] — 2026-08-07

### Behoben

- **Ein Bild, das gemeinsam mit einer anderen Datei auf ein Markdown-Dokument
  gezogen wird, ist wieder verlinkt.** Seit die Bild-Ablage im Hintergrund
  läuft (1.63.1), war die mitgezogene Datei bereits als neuer Tab geöffnet,
  wenn das Kopieren fertig war. Der fertige Link wurde deshalb verworfen —
  damit er nicht im inzwischen vorderen fremden Text landet —, und das Bild lag
  unverlinkt im `images`-Ordner. Die übrigen Dateien öffnen jetzt erst, wenn
  der Link steht.

## [v1.63.2] — 2026-08-07

### Behoben

- **Die gemerkte Formatwahl geht im Mehrfensterbetrieb nicht mehr verloren.**
  Jedes Dokumentfenster hielt eine eigene Kopie des Speichers und schrieb sie
  vollständig zurück: Wählte Fenster B ein Format, verschwand still die Wahl,
  die Fenster A kurz zuvor getroffen hatte. Beide Fenster lesen und ändern
  jetzt immer den aktuellen Stand.
- **„Speichern unter“ nimmt die Formatwahl mit an den neuen Pfad.** In einem
  noch nie gespeicherten Tab hatte die Wahl mangels Datei gar keinen Ort, und
  auch bei einer bestehenden Datei blieb sie am alten Pfad zurück. Beim
  nächsten Öffnen fiel Fastra deshalb auf die Automatik zurück — gerade bei
  einer Datei ohne Endung ist das sichtbar.
- **Datei- und Ordnerumbenennungen ziehen die Formatwahlen mit.** Bisher blieb
  der Eintrag am alten Pfad liegen. Für eine geschlossene Datei in einem
  verschobenen Ordner gab es nicht einmal einen Tab, über den sich das hätte
  nachbessern lassen.
- **Ein ausgetauschtes Vorschaubild wird auch dann erkannt, wenn Größe und
  Änderungsdatum gleich bleiben.** Die interne Adresse beschreibt die Datei
  jetzt zusätzlich über Inode und Statusänderungszeit. Vorher konnte ein
  Sync-Werkzeug, das Zeitstempel erhält, ein anderes Bild unter derselben
  Adresse hinterlassen — WebKit lieferte dann weiter die alte Fassung aus
  seinem Zwischenspeicher.
- **„Alle ersetzen“ in der Vorschau ist gesperrt, solange die gezeigten Zeilen
  zum vorigen Suchmuster gehören.** Der Knopf sah kurz nach einem Tastendruck
  aktiv aus, der Klick blieb aber folgenlos. Vorschau und Suchdialog fragen
  jetzt dieselbe Freigabe ab.
- **Die einmalige Höhenkorrektur lässt ein selbst gezogenes Fenster in Ruhe.**
  Sie läuft erst, wenn die Sitzungswiederherstellung alle Dokumente geladen
  hat; wer währenddessen ein sichtbares Fenster kleiner zog, sah es danach
  wieder aufgezogen.

### Sicherheit

- **Der private Sparkle-Signierschlüssel liegt nicht mehr in der Umgebung des
  gesamten Veröffentlichungs-Jobs.** Er hängt jetzt allein am Signierschritt;
  das Auflösen der Abhängigkeiten läuft in einem eigenen Schritt ohne ihn.
  Zusätzlich sind die fremden Actions auf vollständige Commits fixiert statt
  auf verschiebbare Hauptversions-Tags.

## [v1.63.1] — 2026-08-07

### Behoben

- **Ein abgelegtes oder eingefügtes Bild blockiert die Oberfläche nicht mehr.**
  Kopieren und die Prüfung auf eine schon vorhandene, byte-gleiche Datei liefen
  auf dem Bedien-Thread; ein großes Bild oder viele gleichnamige Kandidaten
  ließen das Fenster spürbar stehen. Beides läuft jetzt im Hintergrund;
  eingefügt wird erst danach und nur, wenn noch dasselbe Dokument offen ist.
- **Eine nach oben gezogene Spaltenauswahl hebt die richtige Zeile hervor.**
  Die Zeilenbereiche eines Rechtecks stehen immer von oben nach unten; die
  aktuelle Zeile wurde deshalb an der untersten statt an der zuletzt bewegten
  Zeile gezeichnet.

### Dokumentation

- Die READMEs sagen jetzt auch, dass die Trefferhervorhebung im Ordner- und
  Projekt-Bereich nur gilt, solange der offene Tab zur durchsuchten
  Dateifassung passt — die mitgelieferte Hilfe sagte das bereits.
- Drei Roadmap-Verweise zeigten auf falsche Zeilen. Sie nennen jetzt Typ- und
  Funktionsnamen, die beim Verschieben von Code nicht veralten.

## [v1.63.0] — 2026-08-06

### Neu

- **Die Formatwahl aus der Fußzeile gilt jetzt der Datei, nicht nur dem Tab.**
  Wer eine Datei im Sprach-Chip auf ein Format stellt, findet sie beim nächsten
  Öffnen wieder so vor. Das zählt vor allem bei Dateien ohne Endung, für die die
  Automatik nichts erkennen kann. „Automatisch“ löscht den gemerkten Eintrag.
- **Neue Fenster öffnen in praktischer Höhe.** Ohne Vorbildfenster nimmt ein
  neues Fenster mindestens 80 % der nutzbaren Bildschirmhöhe ein statt der
  bisherigen festen 720 Punkte. Kleiner ziehen bleibt jederzeit möglich; eine
  einmalige Korrektur beim ersten Start hebt außerdem zu flach gespeicherte
  Fenster an.

### Behoben

- **Die Markdown-Vorschau folgt der Formatwahl der Fußzeile.** Ein Umstellen auf
  „Markdown“ öffnet die Vorschau samt Format-Toolbar auch ohne `.md`-Endung; ein
  Wechsel auf ein anderes Format schließt sie wieder. Bisher entschied allein der
  Dateiname, sodass beides wirkungslos blieb.
- **Nach dem Austausch eines Bildes zeigt die Vorschau das neue Bild.** Die
  interne Adresse eines Vorschaubildes hieß für das erste Bild jedes Renderlaufs
  gleich; WebKit lieferte darunter seine zwischengespeicherte, also die alte
  Fassung. Im Quelltext stand der neue Dateiname, in der Vorschau das vorherige
  Bild, und erst ein Neustart räumte den Zwischenspeicher. Die Adresse beschreibt
  jetzt die Datei selbst (Pfad, Änderungsdatum, Größe).
- **Die Fußzeile wird nicht mehr abgeschnitten.** Sie hatte eine feste Höhe von
  24 Punkten. Sobald der Ansichts-Umschalter dazukam — er erscheint nur bei einer
  gespeicherten Datei —, wuchs ihr Inhalt darüber hinaus und der Fensterrand
  schnitt ihn unten ab.

## [v1.62.2] — 2026-08-06

### Behoben

- **Die Vorabprüfung eines Ordner-Apply deckt jetzt wirklich alle Ziele ab.**
  Dateien, deren Ersetzung genau den Ausgangstext ergibt, werden beim Schreiben
  übersprungen — sie fielen dadurch auch aus der abschließenden Prüfung heraus.
  Änderte sich eine solche Datei zwischen Planung und Schreibphase, blieb das
  unbemerkt, während die übrigen Dateien geschrieben wurden.
- **Sehr lange Zeilen sprengen den Speicher nicht mehr.** Der in der
  Trefferliste gezeigte Zeilenrest wird jetzt nach rund 400 Zeichen mit „…“
  gekürzt. In einer großen Datei ohne Zeilenumbruch entstand vorher pro Treffer
  eine fast vollständige Kopie der Zeile.
- **Die Umwandlung nach Markdown prüft ihren Arbeitsordner strenger.** Ist der
  vom Werkzeug erzeugte Ausgabeordner selbst ein symbolischer Verweis, wird das
  Ergebnis nicht mehr übernommen.
- **Nach Ordner-Apply und Rückgängig verlangt die Maske eine neue Suche.** Die
  sichtbare Trefferliste stammte sonst weiterhin von der Dateifassung vor dem
  Schreiben.
- **Ersetzen-Aktionen sind während der kurzen Nachlaufzeit nach einem
  Tastendruck gesperrt.** Vorschau, „Ersetzen“ und „Alle ersetzen“ sahen in
  diesem Fenster aktiv aus, taten aber nichts; eine geöffnete Vorschau schloss
  sich dabei sogar ohne jede Änderung.
- **Der Menüpunkt „In Ordnern suchen…“ wechselt jetzt immer in den
  Ordner-Bereich.** Die Kurzbefehle ⌘F und ⇧⌘F holen eine befüllte Maske
  weiterhin nur nach vorn.
- **Ein Einstellungs-Selbsttest fasst keine echten Nutzerdaten mehr an.**
  Editor-Profile, Erscheinungsbild und der wiederherstellbare Sitzungszustand
  liefen bisher an der Testisolierung vorbei.
- **Eine gescheiterte Bildübernahme lässt keinen leeren `images`-Ordner
  zurück.**
- **Ein Import wird nicht mehr abgelehnt, wenn nur die Fehlerausgabe des
  Werkzeugs unvollständig war.** Maßgeblich ist allein die Standardausgabe.

### Intern

- Der Wächter über die ausgehende Historie bricht ab, wenn `git show` für einen
  Commit scheitert, statt ihn mit leerem Inhalt als geprüft zu behandeln.
- Debug-Bundles behalten beim Signieren ihre Debug-Symbole; nur der
  Release-Build wird gestrippt.

## [v1.62.1] — 2026-08-05

### Behoben

- **Das Anklicken eines Ordner-Treffers startet keine neue Suche mehr.** Das
  Öffnen der Funddatei verändert intern die Tab-Liste, den aktiven Tab und
  gegebenenfalls das angezeigte Projekt. Diese Änderungen galten bisher auch
  im Ordner-Bereich fälschlich als neue Sucheingabe: Die Trefferliste wurde
  geleert, neu aufgebaut und sprang dabei zum ersten Ergebnis. Suchauslöser
  werden jetzt nach Bereich getrennt; die bestehende Trefferbasis und der
  aktive Eintrag bleiben beim Öffnen erhalten.

## [v1.62.0] — 2026-08-05

### Hinzugefügt

- **Die Trefferliste zeigt nach jedem Fund den restlichen Zeileninhalt.** Der
  Treffer bleibt deutlich, der folgende Kontext erscheint schwächer. Gleich
  benannte Fundstellen lassen sich dadurch unterscheiden, bevor man eine Datei
  öffnet.
- **Alle Treffer des sichtbaren Dokuments sind sofort farbig markiert** — auch
  bei Suchen über geöffnete Tabs, Ordner oder Projekte. Der aktive Treffer
  erhält zusätzlich eine deutlichere, farbige aktuelle Zeile.

### Geändert

- **Treffersprünge zentrieren die Zielzeile im Editor.** Nur nahe
  Dokumentanfang oder -ende wird auf den erreichbaren Ausschnitt begrenzt.
- **Die aktuelle Zeile bleibt auch bei einer Textauswahl sichtbar.** Eine
  mehrzeilige oder rechteckige Auswahl behält genau eine aktive Zeile; ihre
  eigentlichen Auswahlflächen bleiben vollständig erhalten.
- **Eine offene, befüllte Suchmaske behält ihren Suchbereich.** ⌘F und ⇧⌘F
  holen sie dann nur nach vorn. Ist die Maske geschlossen oder das Suchfeld
  leer, wählen die Kürzel weiterhin Datei beziehungsweise Ordner.

### Behoben

- **Ein versehentlicher Scope-Wechsel leert die Ordner-Trefferliste nicht mehr.**
  Damit bleibt auch ein angeklickter unterer Treffer aktiv, statt nach einer
  neuen Datei-Suche wieder beim ersten Ergebnis zu landen.

## [v1.61.0] — 2026-08-05

### Hinzugefügt

- **Neue Dokumente beginnen beim Speichern im Ordner der zuvor aktiven Datei.**
  Nach ⌘T bleibt damit der Arbeitsordner erhalten — unabhängig davon, ob zuerst
  Text eingefügt oder der leere Tab direkt gespeichert wird. Ein bewusst in der
  Seitenleiste markierter Ordner hat weiterhin Vorrang; der Projektordner bleibt
  der letzte Rückfall.

### Behoben

- **Die erste Ordnersuche crasht in der installierten App nicht mehr.** Der
  ripgrep-Locator griff noch direkt auf SwiftPMs `Bundle.module` zu. Auf dem
  Build-Mac verdeckte dessen absoluter Rückfallpfad den Fehler; auf einem
  anderen Mac endete der erste Suchlauf mit einem Fatalfehler. Die Suche nutzt
  jetzt Fastras portablen Ressourcen-Locator, und das Bundle-Gate führt selbst
  eine echte Ordnersuche aus, während alle lokalen Build-Bundles verborgen
  sind.

## [v1.60.2] — 2026-08-05

### Behoben

- **Lokale Bilder mit reservierten Zeichen im Dateinamen erscheinen wieder in
  der Markdown-Vorschau.** Ein prozentcodiertes `#` wurde zu früh decodiert und
  danach fälschlich als Beginn eines URL-Fragments behandelt; der Dateipfad
  brach dadurch vor dem Zeichen ab.
- **Hineingezogene Bilddateien landen gesammelt im Unterordner `images`.** Der
  ursprüngliche Dateiname bleibt erhalten; Namenskollisionen bekommen wie
  bisher ein Suffix, und identische Dateien werden nicht doppelt kopiert.

## [v1.60.1] — 2026-08-02

Sammelstand aus dem Code-Review vom 2026-08-02. Ausschließlich Fehlerbehebungen;
kein neues Verhalten.

### Behoben

- **„Alle ersetzen" wirkt wieder nur auf die sichtbare Trefferbasis.** Änderte
  man Suchbegriff oder Ersatztext, wurden im Datei- und Geöffnet-Bereich zwar
  die Ergebnisse neu berechnet — aber erst nach einer kurzen Verzögerung. In
  diesem Fenster gab die noch sichtbare, alte Trefferzahl eine Ersetzung frei,
  die bereits mit dem neuen Muster gerechnet wurde: eine Änderung, deren
  Vorschau nie zu sehen war. Die sichtbaren Treffer merken sich jetzt, zu
  welchen Suchoptionen sie gehören; „Alle ersetzen" und „Ersetzen" laufen erst
  wieder, wenn Vorschau und Eingaben zusammenpassen. Für den Ordner-Bereich galt
  das schon vorher. Die Trefferliste bleibt dabei bewusst stehen, damit die
  Anzeige beim Tippen nicht flackert.
- **Eine Datei ohne echte Änderung bricht den Ordner-Apply nicht mehr ab.**
  Enthielt ein Auftrag eine Datei, deren Treffer zwar existieren, deren
  Ersetzung aber genau denselben Text ergibt (etwa „foo" durch „foo" ohne
  Beachtung der Großschreibung), scheiterte der gesamte Vorgang — auch alle
  echten Änderungen der übrigen Dateien. Solche Dateien werden jetzt
  übersprungen und bekommen weder Sicherung noch Rückgängig-Eintrag. Nur wenn
  sich keine einzige Datei ändert, wird der Auftrag abgelehnt.
- **Ein neu geladener Tab gilt wieder als gespeichert.** Wurden offene Tabs nach
  einer Ordner-Ersetzung von der Platte nachgeladen, blieb die Vergleichsbasis
  für den Änderungspunkt auf dem Stand vor dem Nachladen stehen. Ein Rückgängig
  auf den alten Inhalt ließ den Tab dann fälschlich sauber aussehen, und ⌘W
  hätte ihn ohne Nachfrage geschlossen. Inhalt, Platten-Abbild und
  Vergleichsbasis werden jetzt gemeinsam aktualisiert.
- **Das Versionsdatum im Fenstertitel stimmt wieder mit dem Changelog überein**
  (siehe v1.60.0: Bundle nannte 2026-07-25 statt 2026-07-30). Ein Test
  vergleicht beide Quellen jetzt mechanisch.

### Sicherheit

- **Die Markdown-Umwandlung vertraut der Antwort ihres Werkzeugs nicht mehr
  blind.** Der von `poormans-text` gemeldete Ergebnispfad wurde ungeprüft
  verschoben. Eine fehlerhafte Antwort konnte damit die Quelldatei selbst
  bewegen — gegen die zugesagte Regel „Die Quelle wird nie verändert". Der Pfad
  muss jetzt nachweislich eine gewöhnliche Datei im eigenen Arbeitsordner sein;
  Verweise und Ordner werden abgewiesen. Zusätzlich gilt eine bekanntermaßen
  abgeschnittene Ausgabe als Fehler und wird gar nicht erst gelesen: Vorher
  konnte abgeschnittenes, aber zufällig noch lesbares JSON als gültiges Ergebnis
  durchgehen.
- **Die Markdown-Vorschau schließt sich, wenn die HTML-Bereinigung scheitert.**
  Die Vorschau rendert bewusst mit `CMARK_OPT_UNSAFE` und verlässt sich darauf,
  dass rohes HTML und Linkziele vorher geprüft wurden. Schlug in dieser Prüfung
  ein cmark-Aufruf fehl, lief sie stillschweigend weiter und ungeprüftes HTML
  hätte WebKit erreichen können. Jetzt meldet die Bereinigung ihren Fehlschlag,
  und die Vorschau zeigt in diesem Fall nur escapeten Klartext.

### Intern

- Der Wächter gegen interne Angaben in der öffentlichen Historie prüft jeden
  ausgehenden Commit einzeln statt nur den Netto-Diff, wertet grep-Fehler nicht
  mehr als „nichts gefunden" und lässt im Release-Lauf nur noch Exitcode 0
  durch.
- Der Einstellungs-Dialog hält die Selbsttest-Isolierung auch dort ein, wo er
  AppStorage-Wrapper im `init()` neu aufbaut; der zugehörige Wächter erkennt
  diese Schreibweise jetzt.
- Der `newwindow`-Selbsttest erwartet den Willkommens-Zustand statt einer leeren
  Tab-Liste und scheitert damit nicht mehr bei korrektem Produktverhalten.

## [v1.60.0] — 2026-07-30

Der Sprung von 1.53.1 auf 1.60.0 ist bewusst größer als die Arbeit einer
einzelnen Version. Zwischen dem 2026-07-26 und dem 2026-07-30 wanderte die
Versionserhöhung in eigene Release-Commits und blieb dann ganz aus, sodass sechs
nutzersichtbare Änderungen unter der unveränderten Nummer 1.53.1 liefen. Ein
installiertes Bundle war damit nicht mehr von einem älteren zu unterscheiden.
Ab dieser Version erhöht wieder jede nicht-triviale Änderung die Nummer im selben
Commit; der Sprung gleicht den aufgelaufenen Rückstand aus.

### Hinzugefügt

- **Mehrere Dateien auf dem Änderungen-Tab gemeinsam behandeln**. In der Dateiliste
  markiert ein Klick eine Zeile,
  ⇧-Klick den Bereich bis dorthin und ⌘-Klick einzelne Zeilen zusätzlich oder
  wieder ab — wie in macOS-Listen üblich; markierte Zeilen sind farbig
  hinterlegt. Eine Aktion auf einer markierten Zeile (Verwerfen,
  Bereitstellen, Aus-Bereitstellung-nehmen; Hover-Knopf wie Kontextmenü)
  wirkt dann auf die ganze Auswahl, und das Kontextmenü nennt die Anzahl.
  Verwerfen fragt einmal für die gesamte Auswahl und weist dabei gesondert
  aus, wie viele nicht versionierte Dateien dabei gelöscht werden. Getrackte
  Pfade gehen in ein gemeinsames `git checkout --`, Bereitstellen und
  Entnehmen in ein gemeinsames `git add` beziehungsweise `git reset` — ein
  Git-Aufruf statt einer Kette pro Datei.
- **Sammel-Knöpfe im Kopf der Änderungen-Abschnitte** (VS-Code-Vorbild, hier
  aber dauerhaft sichtbar statt nur bei Maus-über-Kopfzeile). „ÄNDERUNGEN"
  bekommt drei Knöpfe: Gesamt-Diff aller offenen Änderungen in der
  zweispaltigen Ansicht öffnen (`git diff HEAD`), alle Änderungen verwerfen,
  alles bereitstellen. „BEREITGESTELLT" behält seinen Knopf, der alles wieder
  aus der Bereitstellung nimmt.

### Behoben

- **Die Abschnittsköpfe der Änderungen-Liste scrollen nicht mehr weg**. „BEREITGESTELLT"
  und „ÄNDERUNGEN" bleiben samt
  ihren Sammel-Knöpfen oben stehen; bei 85 geänderten Dateien waren
  Überschrift und Knöpfe vorher nach wenigen Zeilen aus dem Bild. Zwei
  Folgefehler derselben Kopfzeile fielen dabei auf und sind mitbehoben: Die
  Anzahl-Badge wurde seit dem dritten Knopf zusammengequetscht (bei 60
  Änderungen nur noch ein Strich), und in einer schmal gezogenen Seitenleiste
  schnitt die Überschrift den letzten Knopf ab. Jetzt weicht zuerst die
  Überschrift — gekürzt, nie umgebrochen; Knöpfe und Anzahl bleiben
  vollständig.
- **In der zweispaltigen Diff-Ansicht laufen die Spalten nicht mehr ineinander**. Jede
  Zeile, die breiter als eine
  halbe Fensterbreite war, wurde über die Spaltengrenze hinaus gezeichnet und
  überschrieb den Text der anderen Seite — betroffen waren Git-Diffs und
  „Dateien vergleichen" gleichermaßen. Ursache: Beide Zellen bekamen
  `maxWidth: .infinity` und teilten sich damit die sichtbare Breite, während
  der Text darin per `fixedSize` auf seiner vollen Idealbreite bestand und
  ungeklippt darüber hinaus zeichnete. Jetzt sind beide Spalten gleich breit
  und teilen sich die Fläche, und zu langer Text bricht innerhalb seiner
  Spalte um. Umbruch statt Kürzung mit „…", weil ein Diff das Zeilenende
  nicht verschweigen darf; beide Seiten einer Zeile bleiben gleich hoch,
  damit kein Hintergrund mitten in der Zeile endet. Zwischenstand auf dem Weg
  dahin — Spaltenbreite aus der längsten Zeile — ist bewusst verworfen: Eine
  einzige lange Zeile schob die zweite Spalte aus dem Bild und machte den
  Nebeneinander-Vergleich unbrauchbar.
- **⌘W schließt in sinnvoller Reihenfolge.** Nach dem Schließen des aktiven
  Tabs wird jetzt der zuletzt benutzte verbleibende Tab aktiv (Fallback: der
  Nachbar an derselben Position) statt stumpf der erste Tab der Leiste.
  Vorher schloss die Folge „echtes Dokument öffnen, mehrere leere Tabs per ⌘T
  anlegen, zweimal ⌘W" das echte Dokument: Das erste ⌘W warf den Fokus auf
  `tabs.first` zurück, und das zweite traf damit das Dokument.
- **Fehlendes pandoc wird erklärt statt verschwiegen.** War Poor Man's Text
  installiert, aber das von ihm benötigte pandoc nicht, verschwand das
  Umwandlungsangebot bisher wortlos: kein Hinweis über dem Editor, und ein
  `.rtfd`-Paket öffnete kommentarlos als Ordner. Jetzt nennen Hinweisleiste
  und `.rtfd`-Rückfrage das fehlende Zusatzprogramm samt Installationsweg
  (`brew install pandoc`, danach Fastra neu starten). Grundlage ist die
  `unavailableReason`-Angabe des Formatkatalogs; unverstandene Gründe
  erscheinen wörtlich statt gedeutet.
- **Kein Fenster ohne Tabs mit Geister-Editor mehr.** Nach dem Schließen des
  letzten Tabs blieb der Workspace mit null Tabs zurück; zeigte macOS die am
  Leben gehaltene Fenster-Szene später wieder an (Dock-Klick wirkt wie
  App-Start), stand ein Fenster ganz ohne Tabs da, dessen Editorfläche sich
  tippen ließ, aber in kein Dokument schrieb (einmalig beobachtet).
  Doppelt abgesichert: Beim Fensterschließen parkt der
  Workspace jetzt im Willkommens-Zustand, und ein Fenster ohne jeden Tab
  zeigt notfalls die Willkommensseite statt des Geister-Editors.

### Geändert

- **Die Tooltips der Sammel-Knöpfe nennen die Alternative**: „Alle Änderungen verwerfen —
  einzelne oder mehrere Dateien über
  Rechtsklick bzw. ⇧/⌘-Klick". Wer den Knopf sieht, erfährt damit auch, dass
  es die feinere Auswahl gibt; gleiches gilt für Bereitstellen und
  Aus-Bereitstellung-nehmen.
- **Willkommen ist jetzt ein Platzhalter über neuen Tabs, kein eigener Tab
  mehr** (Firefox-Neuer-Tab-Muster; ersetzt
  das Willkommen-Tab-Modell vom 2026-07-12). Jeder unberührte leere Tab —
  Start, ⌘T, ⌘N-Fenster — zeigt die Starthilfe (Wortmarke, Einstiegs-
  Aktionen, Zuletzt-Liste) als Overlay über der Editorfläche; der Cursor
  steht tippbereit in Zeile 1, das erste Zeichen blendet sie aus, ein wieder
  komplett geleerter Tab zeigt sie erneut. Kein Tab trägt mehr die
  Beschriftung „Willkommen". Die Starthilfe erscheint bewusst auch in
  Fenstern mit geladenem Projekt: Fastra setzt beim Öffnen einer Einzeldatei
  implizit den Elternordner als Projekt — eine Projekt-Sperre hätte sie im
  Alltag praktisch unsichtbar gemacht.
  Der Zustand ist rein aus dem Tab abgeleitet (`isPristineScratch`) — das
  frühere `isWelcome`-Flag samt Sonderpfaden (Willkommen unterdrücken/
  wiederherstellen beim Datei-Laden, Umwandeln in ⌘N-Fenstern) ist komplett
  entfernt; Datei-Laden, Projektwechsel, Home, Fensterschließen und die
  Sitzungswiederherstellung arbeiten jetzt über dieselbe einfache Regel
  „unberührte leere Tabs bleiben stehen und werden beim Öffnen echter
  Dateien abgeräumt". ⌘N wirkt im reinen Startzustand weiter wie ⌘T; ein
  frisches ⌘N-Fenster zeigt — wie in Firefox — ebenfalls die Starthilfe.
- **Markdown-Toolbar nennt Tastenkürzel im Tooltip**, z. B. „Fett (⌘B)".
  Kürzel-Beschreibung und Markdown-Menü speisen
  sich jetzt aus derselben Quelle (`MarkdownFormatCommand.shortcut`) und
  können nicht mehr auseinanderlaufen.

### Intern

- **Die Zeilen der Änderungen-Liste sind jetzt ein Button statt einer
  Tap-Gesten-Kette.** Modifier und Klickzahl liest der Handler aus dem
  auslösenden Event (`NSApp.currentEvent`); der Einzelklick markiert sofort
  und öffnet die Datei erst nach Ablauf des Doppelklick-Fensters, ein
  Doppelklick storniert diesen wartenden Öffner und zeigt wie bisher nur den
  Diff. Grund für den Umbau: SwiftUIs `TapGesture(count: 2).exclusively(...)`
  reagierte in dieser Liste überhaupt nicht auf synthetische Klicks, womit
  das Verhalten nicht automatisiert prüfbar war. Zwei dabei gelernte Fallen
  stehen jetzt in `AGENTS.md` (Nicht-Maus-Events und `clickCount`;
  `postEvent` statt `sendEvent` für `NSApp.currentEvent`).
- **Neuer Fenster-Selbsttest `gitstickyheader`** füllt ein echtes Repo mit 60
  Änderungen, scrollt die Liste um 400 pt und prüft dann: Die Liste hat sich
  wirklich bewegt, der Abschnittskopf steht unverändert an derselben Stelle,
  er klebt an der Listenoberkante, und beide geprüften Kopf-Knöpfe sind
  vollständig sichtbar. Gegengeprüft: Ohne `pinnedViews` meldet er „Der
  Abschnittskopf ist mitgescrollt (vorher y=232, nachher y=-168)". Dazu der
  Diagnose-Shot `gitstickyshot`. Eine erste Testfassung war selbst falsch —
  sie scrollte über `NSApp.postEvent` (kam nie an) und suchte den Kopf an der
  falschen Kante, weil SwiftUIs Hosting-Views geflippt sind (y wächst nach
  unten); beides steht jetzt als Falle in `AGENTS.md`.
- **Neuer Fenster-Selbsttest `diffwide`** messt die Geometrie der
  zweispaltigen Diff-Ansicht an den echten Zell-Frames: beide Spalten gleich
  breit, Spaltenbreite unabhängig vom Inhalt, keine Überlappung, und die
  ~900 Zeichen lange Zeile mehrzeilig hoch — nur dann bricht der Text in
  seiner Spalte um. Gegengeprüft: Mit dem alten Layout meldet er
  „Die lange Zeile ist nur 22 pt hoch … der Text bricht nicht um, sondern
  läuft über die Spaltengrenze". Dazu der Diagnose-Shot `diffwideshot` für
  die Sichtprüfung und fünf Unit-Tests der Breitenrechnung.
- **Neuer Fenster-Selbsttest `gitmultidiscard`** fährt den gemeldeten
  Bedienfall an einem echten Temp-Repo mit M-, D- und U-Zeile ab: Klick,
  ⇧-Klick, ⌘-Klick, Verwerfen über den Hover-Knopf, danach Einzel- und
  Doppelklick sowie die beiden neuen Kopf-Knöpfe. Geprüft wird gegen Gits
  echten Status, nicht gegen den UI-Zustand.
- **Fokusverlust im `navmatch`-Selbsttest zählt als Umgebungsproblem.** Verliert
  Fastra den Fokus an eine fremde App, sagt der Test das jetzt und der Runner
  zählt einen Umgebungs-FAIL (Exit 2) statt eines Funktionsfehlers — wie
  `completion4d` es an allen seinen Fokus-Prüfungen schon tat. Ist Fastra
  dagegen aktiv und nur ein anderes eigenes Fenster hat den Key-Status, bleibt
  es ein echter Fehler; genau den sucht der Test. Vorher verdeckte ein Lauf auf
  einem benutzten Mac echte Fehler in derselben Zusammenfassung.
- **Wächter gegen interne Angaben im ausgehenden Stand.**
  `app/public-history-audit.sh` prüft Commit-Nachrichten gegenüber dem
  öffentlichen Remote auf private IP-Bereiche, absolute Home-Pfade,
  E-Mail-Adressen und ssh-Remotes; die eigenen Rechner- und Hostnamen kommen
  aus einer gitignorierten lokalen Musterliste und werden zusätzlich gegen
  hinzugefügte Zeilen geprüft. Im Release-Lauf ist ein Fund ein hartes Gate.
  Hintergrund: Solche Angaben lassen sich im Dateiinhalt vor dem Push noch
  generalisieren, in einer Commit-Nachricht nach dem ersten Push nicht mehr.
- **`softwrapmodes` ist nicht mehr sporadisch rot.** Der Test merkte sich die
  Identität der Editor-TextView, sobald überhaupt eine im Baum hing — also
  möglicherweise noch vor dem planmäßigen Neuaufbau, den `EditorView` beim
  Kippen von `isLoading` auslöst (nur so übernimmt CodeEditSourceEditor den
  geladenen Inhalt). Der spätere Vergleich lief dann gegen ein bereits
  ersetztes Objekt, und der Test scheiterte mit „Controller vor Font-Zoom
  verloren", ohne dass am Produkt etwas defekt war — gemessen zwei von acht
  Läufen. Er wartet jetzt auf einen stabilen Editor: Tab fertig geladen und
  dieselbe TextView über drei aufeinanderfolgende Prüfungen. Danach zwölf von
  zwölf Läufen grün.

  Gefunden hat das erst die Diagnose: Beide Fehlermeldungen des Tests nennen
  jetzt einzeln, was abweicht, und der Ablauf protokolliert die
  Editor-Identität an jedem Schritt. Vorher hieß es nur „Controller verloren"
  beziehungsweise es wurden sechs Zusagen in einer Sammelmeldung
  zusammengefasst — beides ließ offen, was tatsächlich passiert war.

- **Die Versionsregel steht wieder ausdrücklich in `AGENTS.md`.** Sie war nie
  förmlich abgeschafft, verwässerte aber in der Praxis: Ab 1.52.0 entstanden
  eigene `chore(release):`-Commits für den Bump, und nach 1.53.1 unterblieb er
  ganz. Der Abschnitt „Version und Veröffentlichung" nennt jetzt beides
  ausdrücklich — nicht-triviale Änderung erhöht die Version im selben Commit,
  reine Doku und Tests nicht — samt Begründung, warum ein nicht unterscheidbares
  Bundle in `/Applications` Testbeobachtungen wertlos macht.

## [v1.53.1] — 2026-07-28

### Behoben

- **Der Such-Spinner bleibt nicht mehr hängen.** Wurde eine laufende Suche im
  Datei- oder Geöffnet-Bereich abgebrochen und der anschließende Ordner-Lauf
  danach verworfen — weil der Suchbegriff zu kurz war oder kein Ordner aktiv
  ist —, drehte sich der Spinner dauerhaft weiter, obwohl gar nichts mehr
  suchte. Nur die Ordner-Anzeige wurde zurückgesetzt. Jetzt werden Spinner,
  Trefferzahl und Kappungs-Hinweis des Buffer-Bereichs an derselben Stelle
  mit geleert.
- **Nicht reguläre Dateien werden ehrlich abgewiesen.** Beim Öffnen prüft
  Fastra jetzt zuerst, ob der Pfad überhaupt eine reguläre Datei ist. Eine
  FIFO (benannte Pipe) ohne Schreiber ließ das Öffnen sonst unbegrenzt warten
  und hielt den ladenden Thread dauerhaft fest. Im selben Zug zählt ein
  fehlgeschlagener Attributabruf nicht mehr als Größe 0 — sonst hätte eine
  sehr große Datei die Abschnitts- und Hex-Grenze umgehen und komplett im
  Speicher landen können. Symlinks auf reguläre Dateien bleiben normal
  ladbar und melden nun die Größe der Zieldatei statt die des Link-Eintrags.
- **Die erste git-Pfad-Auflösung dreht nie mehr den RunLoop des Aufrufers.**
  `xcode-select -p` lief beim allerersten Git-Zugriff synchron auf dem Thread
  dieses Zugriffs, und `Process.waitUntilExit` dreht dabei den RunLoop. Traf
  das den Main-Thread mitten in einem SwiftUI-Layout-Durchlauf, feuerten
  Update-Observer reentrant und die App stürzte mit SIGSEGV ab (Befund
  2026-07-17). v1.20.0 hatte nur den bekannten Auslöser entschärft — die
  Seitenleiste startet ihre Git-Abfragen seither erst im nächsten
  Main-Loop-Durchlauf. Jetzt ist die Ursache selbst behoben: Die Auflösung
  läuft über `BackgroundOnceResolver` immer genau einmal auf einer eigenen
  Hintergrund-Queue, wird beim App-Start vorgewärmt, und Warten darauf
  blockiert höchstens kurz einen Thread, ohne dessen RunLoop zu drehen.
  Nebenbei entfällt damit der bisherige unsynchronisierte Cache, auf den
  UI- und Git-Hintergrundthreads gemeinsam zugriffen. Sechs neue
  Regressionstests decken die Mechanik ab; der `xcode-select`-Test schlägt
  gegen die alte `waitUntilExit`-Variante nachweislich fehl.

### Intern

- **Selbsttests lesen nicht mehr die echten App-Einstellungen.** Jeder
  Selbsttest-Prozess bekommt über `SelfTest.workspaceDefaults()` eine frisch
  geleerte eigene Defaults-Suite. An `@AppStorage` lief diese Isolierung
  bisher vorbei: ohne `store:` liest SwiftUI immer `UserDefaults.standard`,
  also die tatsächlichen Einstellungen des Benutzers. Eine ausgeblendete
  Seitenleiste (`editor.sidebarVisible = false`) genügte deshalb, damit der
  Selbsttest-Prozess die Seitenleiste gar nicht erst aufbaute — `gitstagefolder`
  fand die Hover-Knöpfe der `material/`-Zeile nicht mehr im AppKit-Baum, und
  `gitpushbutton` sah ein leeres Push-Ziel, weil `refreshGitPushTarget()` nur
  aus `GitChangesView.onAppear` läuft. Beide Tests fielen reproduzierbar aus,
  obwohl am Produkt nichts defekt war und `swift test` grün blieb.

  Alle `@AppStorage`-Deklarationen geben die Suite jetzt ausdrücklich als
  `store:` mit; im Normalbetrieb liefert `workspaceDefaults()` weiterhin
  `.standard`, das Produktverhalten bleibt unverändert. Der neue
  `AppStorageIsolationTests` prüft die Regel an der Quelle, damit eine künftige
  Deklaration ohne `store:` dieselbe Lücke nicht still wieder aufreißt. Die
  fünfzehn Selbsttests, die die integrierte Markdown-Vorschau einschalten,
  schreiben denselben Schlüssel jetzt ebenfalls in die isolierte Suite —
  vorher liefen sie nach der Umstellung ins Leere und waren nur durch den
  Vorgabewert `true` gedeckt. Nebeneffekt: auch die README-Screenshots
  entstehen jetzt unabhängig davon, wie der Benutzer seine Seitenleiste
  gerade eingestellt hat.
- **Testläufe hinterlassen keine toten Defaults-Domains mehr.** Jeder Testlauf
  legt UUID-Suiten an; `removePersistentDomain` leert sie, cfprefsd lässt die
  leere Plist aber liegen. Der `TestDefaultsJanitor` löscht bei jedem
  `swift test` verwaiste Suiten (bekanntes Präfix samt UUID-Suffix, älter als
  eine Stunde, damit parallele Läufe unberührt bleiben). Erste Bereinigung:
  1796 → 20 Dateien.
- **`completion4d` wartet nicht mehr zu kurz.** Die Warteschleife vor der
  Komponenten-Phase brach nach 2 s ab, während die übrigen Schleifen desselben
  Tests 6 s zulassen. Auf belasteter Maschine meldete der Test dadurch etwa
  jeden dritten Lauf einen Fehler, obwohl das Vorschlagsfenster nur später
  schloss.
- `Workspace.shared` und `ActiveDocumentContext` schützen ihre gemeinsamen
  Referenzen jetzt mit einem kurz gehaltenen Lock. Im Produkt wechselt der
  Fokus nur auf dem Main-Thread, weshalb das bisher nicht auffiel; die
  parallele Testsuite erzeugt Workspaces aber aus mehreren Threads, und zwei
  gleichzeitige Zuweisungen gaben dieselbe alte Referenz doppelt frei — am
  2026-07-26 als Absturz (`SIGSEGV` in `objc_destructInstance`) im
  vollständigen Testlauf beobachtet.
- Lastabhängig wackelige Tests warten nicht länger auf feste
  Zeitfristen, sondern auf das tatsächliche Ereignis (Fan-out des
  Git-Zustands, Ladezusage, gewonnene Zeitüberschreitung einer Lock-Transaktion).
  Alle vier Seitenleisten-Ladetests nutzen dafür denselben Helfer: Ein
  Dauer-`Task.yield()` hielt den Main Actor beschäftigt und verzögerte genau
  die Zustellung, auf die sie warteten.
  Wo eine Frist bleibt, ist sie ausdrücklich nur eine Hänge-Erkennung mit
  begründeter Zahl. Die beiden Lock-Transaktionstests lösen die
  Zeitüberschreitung über einen neuen, ausschließlich testseitigen Auslöser in
  `GitRunner.runHoldingIndexLock` genau an der geprüften Stelle aus, statt eine
  Wanduhrfrist gegen den Start eines echten Git-Prozesses zu setzen.
- `selftest.sh` hängt nicht mehr unbegrenzt, wenn die Automation-Freigabe für
  System Events fehlt. In einer ssh-Sitzung oder einem launchd-Job wartete der
  Apple-Event dauerhaft auf einen TCC-Dialog, den dort niemand wegklickt. Der
  Aufruf ist jetzt doppelt begrenzt und gibt nach der ersten Zeitüberschreitung
  auf; aktiviert wird dann allein über LaunchServices, was auf einem unbenutzten
  Mac für echten Fensterfokus genügt. Damit sind die Fenster-Selbsttests auch
  auf einem entfernten Mac fahrbar (Rezept in `docs/BUILD-AND-TEST.md`).
- **Testläufe hinterlassen keine verwaisten Fixture-Prozesse mehr.** Der
  SIGKILL-Pfad-Test startet bewusst einen Kindprozess, der SIGTERM blockiert
  und sich selbst stoppt. Bricht der Lauf vor dem Aufräumen ab, blieb er
  liegen. Der neue `TestFixtureProcessJanitor` beendet solche Reste bei jedem
  `swift test` und löscht ihre Skripte — nur nach bekanntem Namensmuster und
  nur älter als eine Stunde, damit parallele Läufe unberührt bleiben.
- Die Vorbedingungen des `tool4dlsp`-Selbsttests stehen jetzt in
  `docs/BUILD-AND-TEST.md`: Er braucht ein installiertes tool4d und eine
  ausdrücklich übergebene sichere Kopie eines echten 4D-Projekts. Ein selbst
  zusammengesetztes Minimalprojekt genügt nachweislich nicht.

## [v1.53.0] — 2026-07-27

### Neu

- **Text-Transformation „Emoji-Darstellung erzwingen (U+FE0F)".** Zeichen wie
  `⏸`, `⏹` oder `▶` sind laut Unicode Textzeichen und erscheinen erst mit
  angehängtem Variantenselektor überall als farbiges Emoji. Die neue Operation
  in der Unicode-Gruppe schreibt genau diese Absicht in die Datei — danach
  zeigen auch Vorschau, Browser, GitHub und Keynote das farbige Symbol, nicht
  nur Fastras Editor mit seinem Schriftrückfall.

  Die Auswahl ist eng gezogen und gemessen, nicht geraten: Zeichen mit eigener
  Farbdarstellung (🎶) bleiben unberührt, ebenso die Schriftzeichen `©`, `®`,
  `™`, `‼` und `⁉` sowie `#`, `*` und die Ziffern — alle fünf beziehungsweise
  drei Gruppen sind formal Emoji-fähig, würden aber als Symbol gerendert und
  normalen Text verfälschen. Einfache Pfeile, Häkchen, Bullets und
  Gedankenstriche sind gar nicht Emoji-fähig und damit ohnehin außen vor.
  Ein vorhandener Selektor wird nicht verdoppelt (zweimal anwenden ist ein
  No-Op), eine ausdrückliche Textform (U+FE0E) bleibt stehen, und
  **„Emoji-Darstellung aufheben"** ist der Rückweg. Wie die übrigen
  Unicode-Operationen wirkt sie auf die Selektion — ohne Selektion auf das
  ganze Dokument — und unterstützt die Rechteckauswahl.

## [v1.52.2] — 2026-07-27

### Behoben

- **Doppelklick markiert Emojis und Symbole.** Upstreams Wortgrenzen kennen
  nur Bezeichner, Leerraum, Zeilenenden und Satzzeichen; ein Doppelklick auf
  ein Emoji, einen Pfeil oder ein mathematisches Symbol markierte deshalb gar
  nichts. Jetzt markiert er den ganzen Graphem-Cluster — Basiszeichen samt
  Variantenselektor, Surrogatpaare, Hautfarben-Modifikatoren und
  ZWJ-Familien bleiben eine Einheit. Auch ein Klick, der auf dem
  Variantenselektor landet, markiert den vollständigen Cluster; vorher zählte
  Foundation ihn zu den alphanumerischen Zeichen und markierte ihn allein.

### Dokumentiert

- **Warum manche Symbole in der Vorschau schmal aussehen.** Zeichen wie `⏸`
  sind laut Unicode Textzeichen und werden erst mit angehängtem
  Variantenselektor (U+FE0F) zum farbigen Emoji. Der Editor zeigt sie farbig,
  weil macOS für sie nur die Emoji-Schrift besitzt; die Vorschau folgt der
  Unicode-Regel wie Browser, GitHub oder Keynote. Fastra verändert die Datei
  dabei nicht. Die Hilfe erklärt das jetzt in beiden Sprachen, und der neue
  `-selftest emojipreview` hält die Grenze mit Pixelmessungen an vier Fällen
  fest — inklusive der Gegenrichtung, damit die Emoji-Präsentation nicht
  unbeabsichtigt erzwungen wird und Pfeile und Häkchen mitkippen.

## [v1.52.1] — 2026-07-27

### Behoben

- **Kopieren aus dem Editor liefert reinen Text.** Bisher landete ein
  attributierter Text auf dem Clipboard, wodurch RTF der oberste Flavor war.
  Programme mit Rich-Text-Vorrang übernahmen damit Editorschrift und -farbe —
  und ihr Weg über RTF beziehungsweise HTML verlor den Emoji-
  Variantenselektor: Aus `⏸️` (U+23F8 U+FE0F) wurde `⏸`. Ein Plaintext-Editor
  schreibt jetzt nur noch reinen Text. Mehrere Einfügemarken werden dabei
  zeilenweise verbunden; vorher schrieb Fastra getrennte Pasteboard-Objekte,
  von denen beim Einfügen nur das erste ankam.
- **Der sichtbare Ausschnitt überlebt den Tab-Wechsel.** Der eigentliche
  Editor wird beim Wechsel neu erzeugt und startet am Dateianfang; danach
  machte die wiederhergestellte Einfügemarke nur sich selbst sichtbar. Beim
  Zurückwechseln stand die Cursorzeile deshalb in der obersten
  Bildschirmzeile. Fastra merkt sich den Ausschnitt jetzt pro Tab und stellt
  ihn nach dem Aufbau wieder her. Ein gezielter Sprung (Suchtreffer, ⌘J)
  hat weiterhin Vorrang.

## [v1.52.0] — 2026-07-26

### Neu

- **Enge HTML-Positivliste in der Markdown-Vorschau.** Bisher wurde jedes rohe
  HTML durch „raw HTML omitted" ersetzt — damit blieb auch der verbreitetste
  README-Aufbau unsichtbar, ein Bild in `<p align="center">`. Die Vorschau
  rendert jetzt eine kleine, fest umrissene Menge: Absatz-, Auszeichnungs-,
  Listen- und Tabellenelemente, `<a>`, `<img>` sowie `<details>`/`<summary>`.

  Die Grenze ist bewusst eng gezogen. Verboten bleiben `<script>`, `<style>`,
  `<iframe>`, `<object>`, `<svg>` und `<math>` — die letzten beiden, weil sie
  die HTML-Parsingregeln umschalten und über `foreignObject` beziehungsweise
  `annotation-xml` zurück nach HTML führen. Ebenso verboten sind alle
  Ereignis-Attribute (`onerror` und Verwandte), `style`, `class` und `id`:
  ohne sie kann ein Dokument sich weder über die Vorschau legen noch Text
  verstecken noch Fastras eigene Skripte per DOM-Clobbering stören.

  Drei Eigenschaften tragen die Sicherheit: Der Prüfer **erzeugt die Ausgabe
  neu**, statt Eingabebytes durchzureichen — WebKit sieht damit nur Text, den
  Fastra selbst geschrieben hat. Er ist **fail-closed je Fragment**: Passt ein
  Detail nicht in die enge Grammatik, fällt das ganze Fragment weg statt
  halbrepariert zu werden. Und er sieht **nur die Fragmente aus der Datei**,
  nie Fastras erzeugtes HTML.

  Die `script-src`-Regel der Vorschau nutzt jetzt einen pro Render neuen Nonce
  statt `'unsafe-inline'`. Sollte die Positivliste je etwas durchlassen, bliebe
  es eine HTML-Injektion und würde keine Codeausführung. Unsichere Link-Schemata
  (`javascript:`, `vbscript:`, `file:`, `data:`) prüft Fastra seitdem selbst,
  weil cmark das nur im vorher genutzten sicheren Modus tat.

  Unverändert gilt: Entfernte Bilder werden neutralisiert, lokale laufen über
  interne Tokens, und `default-src 'none'` verbietet jeden Netzabruf. Der
  Selbsttest `markdown` prüft im echten WebKit-DOM beides — dass das zentrierte
  Bild erscheint und dass weder ein Ereignis-Attribut noch ein eingeschleustes
  `<script>` zur Ausführung kommt.

- **Dokumente in Markdown umwandeln.** Ist
  [Poor Man's Text](https://github.com/DanielMuellerIR/poormans_text)
  installiert, bietet Fastra beim Öffnen eines erkannten Fremdformats (RTF,
  RTFD, DOCX, ODT, DOC) über dem Editor **In Markdown umwandeln** an. Denselben
  Befehl gibt es im Ablage-Menü und im Rechtsklickmenü des Projektbaums. Ein
  `.rtfd`-Dokument liegt auf der Platte als Ordner; ein Klick darauf — beim
  Öffnen wie in der Projekt-Seitenleiste — fragt deshalb, ob umgewandelt oder
  als Ordner geöffnet werden soll, statt es stillschweigend aufzuklappen. Das Ergebnis landet neben dem Original — nur Text als
  `Name.md`, mit extrahierten Bildern als Ordner `Name` mit `Name.md` und
  `images/`. Ein belegter Zielname führt auf `Name-2`; Bestehendes wird nie
  überschrieben, die Quelle bleibt bytegleich. Gemeldete Formatverluste stehen
  danach sichtbar in der Leiste.

  Fastra führt dabei **keine eigene Formatliste**: Welche Dateitypen umwandelbar
  sind und ob das nötige Pandoc installiert ist, beantwortet
  `poormans-text --formats --json`. Kommen dort Formate hinzu, wirken sie ohne
  Fastra-Update. Die Antwort wird beim App-Start vorgewärmt und fünf Minuten
  zwischengespeichert (Aufruf gemessen ≈ 10 ms), damit das Öffnen von Dateien
  unverzögert bleibt; wer ein frisch aktualisiertes Werkzeug sofort nutzen will,
  startet Fastra neu. Fehlt das Werkzeug oder versteht es `--formats` noch
  nicht, bleibt die Funktion still verborgen — wie bei fehlendem git.
  Neuer fensterloser Selbsttest `markdownimport`.

### Behoben

- Die Abfrage „Fastra möchte Geräte in deinem lokalen Netzwerk suchen" nennt
  jetzt ihren Grund. Fastra sucht selbst keine Geräte — den Dialog löst der
  automatische `git fetch` beim Aktivieren aus, sobald ein Projekt ein Remote im
  Heimnetz hat; macOS rechnet den Zugriff des Hilfsprozesses der App zu. Die
  `NSLocalNetworkUsageDescription` in `app/Info.plist` erklärt das nun im Dialog
  statt ihn unbegründet erscheinen zu lassen.
- Die Projekt-Seitenleiste liest Ordnerinhalte nicht mehr bei jedem
  SwiftUI-Render-Durchlauf synchron von der Platte. Bei sehr großen Ordnern
  war das ein Main-Thread-Fresser: 30.000 Einträge kosteten pro Durchlauf
  rund 940 ms Enumeration+Sortierung — die App wirkte eingefroren. Die Listings liegen
  jetzt in einem Cache pro
  Ordner (Zugriff ≈ 0,4 µs); Dateiänderungen (FSEvents) lesen im Hintergrund
  neu ein, der bisherige Stand bleibt bis zur Lieferung sichtbar.
- Beim Wechsel auf ein anderes Projekt beobachtet der Dateibaum jetzt
  wirklich den neuen Ordner: FSEvents-Wächter, Verzeichnis-Cache und
  Aufklappzustand hingen bisher am zuerst geöffneten Projekt — externe
  Dateiänderungen im neuen Projekt kamen nie an, und der gespeicherte
  Aufklappzustand des neuen Projekts wurde nicht geladen.
- Fastra nimmt Ordner und beliebige Dateien jetzt auch über LaunchServices an.
  Die `CFBundleDocumentTypes` in `app/Info.plist` deklarierten nur Textdateien;
  deshalb lehnte macOS `open -a Fastra <Ordner>` ab, obwohl die App Ordner
  längst als Projekt öffnet — ein Drop auf das Dock-Icon umgeht diese Prüfung und
  funktionierte darum. Neu: eigener Eintrag für Ordner (`public.folder`,
  `public.directory`) und ein Auffangeintrag „Alle Dateien" (`public.item`) für
  Bilder, E-Books und Binärdateien, die Vorschau und Hexeditor ohnehin anzeigen.
  `LSHandlerRank` bleibt überall `Alternate`: Fastra bietet sich an, wird aber
  nicht Standard-App. Wirksam erst nach einem neuen, installierten Build.

## [v1.51.0] — 2026-07-25

### Hinzugefügt

- Geteilte 4D-Komponentenmethoden besitzen nach der Übernahme aus dem
  Typeahead eine eigene semantische Darstellung: orange und fett in Hell und
  Dunkel. Projektmethoden bleiben grün beziehungsweise dunkelblau und gewinnen
  weiterhin bei Namenskollisionen; Befehle behalten unverändert ihre bisherige
  Farbe. Ein Component-Index-Refresh invalidiert nun auch den Highlight-
  Provider.
- Die Projekt-Suche erklärt ihren verbindlichen `DerivedData`-Ausschluss
  sichtbar. Neue und bestehende Projektkonfigurationen enthalten ihn effektiv,
  ohne den direkten Component-Index für
  `Project/DerivedData/methodAttributes.json` zu beeinflussen.
- Read-only-Diagnose-Selbsttests messen reale Projektsuchen mit Kandidaten-,
  Treffer-, CPU- und Speicherdaten sowie den davon getrennten Datei-/Editor-
  Ladepfad.

### Geändert

- Ausschlüsse werden pro Suchlauf nur einmal kompiliert und vor teuren
  Paket-/Dateimetadatenprüfungen angewandt. Sichere komponentenbezogene Muster
  verkleinern bereits die `rg --files`-Kandidatenmenge; Fastras eigener Matcher
  bleibt der verbindliche Nachfilter. Paketzugehörigkeit wird pro Verzeichnis
  gecacht, temporäre Dateiobjekte werden pro Datei freigegeben.
- Ein Punkt-Suffix wie `.json` ist als Kurzform exakt gleichbedeutend mit
  `*.json`. Explizite Globs, `?`, `**`, projekt-relative Slash-Muster und die
  bestehende Groß-/Kleinschreibung bleiben erhalten; Ordner-Muster wie
  `userPreferences.*` schließen den ganzen Baum in beliebiger Tiefe aus.
- Änderungen an Suchbegriff, Dateityp oder Projekt-Ausschlüssen leeren alte
  Mehrdatei-Treffer synchron. Spinner beziehungsweise „Suchen erforderlich“
  erscheinen sofort; Navigation, Vorschau und Apply bleiben bis zum Ergebnis
  des aktuellen Laufs gesperrt.

### Leistung

- Reale Messung auf einem 575-MB-4D-Projekt: Die Dateikandidaten sinken von
  47.030 auf 2.275. Drei warme `util_*`-Läufe mit 1.552 Treffern benötigen
  0,342/0,347/0,347 Sekunden (Median 0,347 Sekunden; zuvor sichtbar etwa
  6,4 Sekunden). Der separate Pfad für die 22-KB-Datei `folders.json` meldet
  den Load-Callback nach 0,087 Sekunden und den montierten Editor nach
  0,259 Sekunden; deshalb war kein eigener Load-/Editor-Fix nötig.

## [v1.50.4] — 2026-07-25

### Behoben

- Der erste Push eines Branches verwendet nicht mehr den fest angenommenen
  Remote `origin`, sondern ausdrücklich den ersten Remote in der lokalen
  Git-Konfiguration. Damit funktionieren Repositories, deren einziges oder
  bevorzugtes Ziel beispielsweise `backup` heißt.

### Geändert

- Nach einem lokalen Commit wird der Commit-Bereich bei sauberem Arbeitsbaum
  zum Push-Knopf. Er nennt den ausgewählten Remote und zeigt dessen effektive
  Push-Adresse direkt darunter. Das Ziel wird vor dem Klick erneut geprüft;
  ändert es sich zwischen Anzeige und Aktion, bricht Fastra ohne Übertragung ab.

## [v1.50.3] — 2026-07-25

### Behoben

- Die Hover-Aktionen im Git-Tab **Änderungen** besitzen jetzt eigene,
  nebeneinanderliegende Klickflächen. Insbesondere staged `+` bei einer von
  Git zusammengefassten unversionierten Ordnerzeile wie `material/` deren
  vollständigen Inhalt, statt wirkungslos zu bleiben oder einen Datei-
  Öffnungsversuch mit Warnton auszulösen.

## [v1.50.2] — 2026-07-24

### Behoben

- Der Tipp-Scroll-Fix aus v1.50.1 verursachte einen neuen Absturz: Das
  Filter-Binding mit eigenen get/set-Closures kollidierte mit SwiftUIs
  Zugriffsverfolgung (SIGSEGV in `swift_beginAccess`). Der fehlerhafte
  Scroll-Reconcile ist jetzt stattdessen direkt in CodeEditSourceEditor
  deaktiviert (dokumentierter Checkout-Patch 4x); der `EditorView` nutzt
  wieder das normale `@State`-Binding. Am realen Ablauf
  geprüft (⌘V, ⌘Z/⇧⌘Z, Tippen, Return — Scroll folgt, kein Absturz).

## [v1.50.1] — 2026-07-24

### Behoben

- Tippen scrollt den Cursor jetzt zuverlässig in den Sichtbereich: CESEs
  SwiftUI-State-Reconcile drehte den frischen Tipp-Scroll mit einer
  veralteten `scrollPosition` zurück, sobald ein weiteres SwiftUI-Update
  (z. B. die Fußzeile) zwischen Scroll und Rückschreiber lief — der Cursor
  verschwand nach Return unter dem Fensterrand und Getipptes blieb
  unsichtbar. Fastra filtert die Scroll-Position jetzt aus dem State-Binding
  (Scrollen steuert ausschließlich `convergeScroll`); Details F.23 in
  `app/LESSONS-LEARNED.md`, Wächter `typescroll` im Standardlauf.
- Crash nach ⌘V + ⌘Z am Dateiende behoben: Ein Scroll im Undo-Fenster
  fragte die Geometrie einer veralteten Cursorposition hinter dem neuen
  Textende ab; `rectForOffset` warf eine NSRangeException (SIGABRT).
  Neuer Checkout-Patch 4w clampt Offsets ehrlich gegen den echten Storage
  (F.24, Regressionstest `TextLayoutManagerStaleOffsetTests`).

## [v1.50.0] — 2026-07-24

### Hinzugefügt

- 4D-Vervollständigung und Parameterhilfe kennen jetzt auch die geteilten
  Methoden (`shared`) der Projekt-Komponenten unter `Components/` —
  gekennzeichnet mit dem Komponentennamen und einsortiert nach den
  Projektmethoden. Drei Komponentenformen werden gelesen: entpackte
  `.4dbase`-Ordner mit `.4dm`-Quellen, `.4DZ`-Archive (interpretiert) und
  kompilierte `.4DZ` ohne Quelltext. Archive werden dafür nicht entpackt:
  Ein eigener minimaler ZIP-Leser holt nur die benötigten Einträge mit
  Größenlimit heraus.
- Signaturquellen ehrlich nach Verfügbarkeit: `.4dm`-Quelle (Platte oder
  Archiv), sonst die mitgelieferte Methodendokumentation
  (`Documentation/Methods/*.md`, BOM-/CR-tolerant geparst), sonst nur der
  Methodenname im Typeahead — keine erfundenen Parameter; belegt eine
  Doku keine Parameter, zeigt das Panel `(…)` statt „keine Parameter“.
  Nur geteilte Methoden werden angeboten (`//%attributes` bzw.
  `methodAttributes.json`); bei Namensgleichheit gewinnt die
  Projektmethode. Realprüfung an einem großen realen 4D-Projekt:
  440 geteilte Methoden aus sechs kompilierten Komponenten in unter 10 ms.

### Geändert

- Der 4D-Signaturparser normalisiert Zeilenenden (`\r\n`, `\r`) und ein
  führendes UTF-8-BOM — nötig für die von 4D exportierten
  Methodendoku-Dateien.

## [v1.49.0] — 2026-07-24

### Hinzugefügt

- Die 4D-Vervollständigung schlägt jetzt auch die Projektmethoden des
  geöffneten Projekts vor — in der Original-Schreibweise des Dateinamens und
  als „Projektmethode“ gekennzeichnet, einsortiert zwischen Befehlen und
  Konstanten. Damit funktioniert das Typeahead auch in verschachtelten
  Aufrufen, in denen ein Argument selbst ein Methodenaufruf ist.

### Intern

- Der Selbsttest `sighelp4d` deckt jetzt ausdrücklich verschachtelte Aufrufe
  ab: Innerhalb der inneren Klammern zeigt die Parameterhilfe die innere
  Methode, hinter deren schließender Klammer wieder die äußere. Die
  Stack-Logik dafür war bereits Teil von v1.48.0.

## [v1.48.0] — 2026-07-24

### Hinzugefügt

- 4D-Parameterhilfe wie im 4D-Methodeneditor: Steht der Cursor innerhalb der
  runden Klammern eines Projektmethoden-Aufrufs (die öffnende Klammer genügt;
  mit schließender Klammer überall dazwischen), zeigt ein kleines Panel unter
  der Aufrufzeile die Signatur der Methode. Der Parameter, in dem der Cursor
  gerade steht, ist hervorgehoben; darunter erscheint der Kommentarkopf der
  Methode (alles bis zur ersten Nicht-Kommentar-Zeile). Beide 4D-Stile werden
  gelesen: `#DECLARE($name : Typ; …)->$rückgabe : Typ` mit benannten
  Parametern sowie klassische `C_TEXT($1;$2;…)`-Deklarationen — dort zählen
  nur `$N` als Parameter, `$0` ist die Rückgabe und mitdeklarierte Prozess-
  oder Interprozessvariablen bleiben außen vor. Die Informationen stammen
  direkt aus der `.4dm`-Datei der Methode im Projektbaum (tool4d ist dafür
  nicht nötig); für eingebaute 4D-Befehle erscheint die Signatur aus der
  mitgelieferten Befehlsliste. Komponenten- und Plugin-Methoden folgen später.

### Behoben

- Lange `/* … */`-Kommentarblöcke in 4D-Dateien verlieren nach einem Edit
  innerhalb des Blocks nicht mehr die Farbe hinter der Editposition. Der
  4D-Highlighter lieferte Bereiche, die über den neu einzufärbenden Abschnitt
  hinausreichten; CodeEditSourceEditor verwirft solche Bereiche vollständig.
  Die Treffer werden jetzt auf den angefragten Abschnitt zugeschnitten.

### Intern

- Neue verankerte Selbsttests: `comment4d` (Kommentarfarbe bleibt nach Edit im
  Block erhalten; schlug vor der Korrektur reproduzierbar fehl), `sighelp4d`
  (Parameterhilfe erscheint mit Signatur und Kommentarkopf und verschwindet
  außerhalb der Klammern) und `emojisplit` (Emojis bleiben über alle
  Umbruchbreiten in Attributläufen, Fragmenten und Glyphen ungeteilt — als
  Wächter für den gemeldeten, mit v1.48.0 nicht mehr reproduzierbaren
  Emoji-Zerfall). Der Signatur-Parser ist zusätzlich mit 15 Unit-Tests und
  einem Probelauf über 749 reale Projektmethoden abgesichert.

## [v1.47.0] — 2026-07-24

### Hinzugefügt

- Der Änderungspunkt im Tab verschwindet wieder, sobald Änderungen den Inhalt
  exakt auf den gespeicherten Stand zurückführen — egal ob per Rückgängig oder
  durch manuelles Löschen der Eingabe (VS-Code-/BBEdit-Verhalten). Nach dem
  Speichern gilt der neue Stand als Vergleichsbasis; auch das Zurückschalten
  eines geänderten Zeilenendes räumt den Punkt wieder ab.

### Behoben

- Klicks und Doppelklicks treffen den Text jetzt bis unmittelbar vor den
  vertikalen Scrollbalken. Die ausgeblendete Minimap fing bisher in einem rund
  90 Punkte breiten Band an der rechten Editorkante alle Mausereignisse ab —
  besonders auffällig neben der Markdown-Vorschau, wo umbrochene Zeilen bis an
  den Scrollbalken reichen: Der Cursor ließ sich dort nicht setzen, Wörter am
  rechten Rand nicht per Doppelklick markieren.
- Ein Doppelklick auf die rechte Hälfte des letzten Zeichens eines Wortes
  markiert jetzt das Wort statt des Leerraums dahinter (Zeichenzellen-Logik
  wie in NSTextView und BBEdit).
- Eine schnelle Maus-Auswahl beginnt jetzt zuverlässig am angeklickten
  Zeichen. Bisher wurde der Anker erst mit dem ersten Zieh-Ereignis gesetzt;
  bei schnellen Bewegungen — insbesondere unter den unteren Fensterrand —
  konnte die Auswahl dadurch weitab vom Klickpunkt beginnen und schien
  „unten aus dem Fenster zu laufen“.

### Intern

- Drei neue, in `selftest.sh` verankerte Regressionstests schützen die
  Klickpfade dauerhaft: `rightedge` prüft in der gemeldeten Nutzergeometrie
  (Markdown-Split, Zeilen bis 646 Zeichen) ein Raster von Klickpunkten bis
  einen Punkt vor dem Scrollbalken samt Doppelklick an der Umbruchkante;
  `dragscroll` verlangt beim Ziehen unter den Fensterrand Autoscroll und den
  am Klickpunkt verankerten Auswahlbeginn; `selshort` wiederholt den
  Shift+↓-Scrolltest in der kleinen, stark umbrochenen Datei des
  Fehlerberichts. `dirtyundo` sichert den Änderungspunkt über den echten
  Editor-Undo-Pfad; sieben neue Unit-Tests decken die Vergleichsbasis ab.
- Die Ursachen sind als F.19–F.21 in `app/LESSONS-LEARNED.md` dokumentiert,
  die zugehörigen Checkout-Patches 4t–4v in `docs/BUILD-AND-TEST.md`.

## [v1.46.8] — 2026-07-22

### Behoben

- Startet Fastra durch einen Datei-Doppelklick im Finder, stellt es die
  gespeicherten Projektfenster weiterhin wieder her und öffnet die angeforderte
  Datei zusätzlich. Ist die Sitzungswiederherstellung unter **Einstellungen →
  Start** abgeschaltet, öffnet Fastra ausschließlich die angeforderte Datei.

### Intern

- Die LaunchServices-Selbsttests decken beide Startvarianten mit einer
  gespeicherten Sitzung aus zwei Projektfenstern ab und beobachten den Zustand
  zusätzlich auf verspätete Restore- oder Datei-Open-Ereignisse.

## [v1.46.7] — 2026-07-22

### Behoben

- Startet Fastra durch einen Datei-Doppelklick im Finder, öffnet es jetzt genau
  diese Datei im Startfenster. Eine gespeicherte vorige Sitzung erzeugt dabei
  weder ein zweites Willkommensfenster noch verdrängt sie die angeforderte Datei.

### Intern

- Der neue Selbsttest `coldopen` kombiniert einen echten LaunchServices-
  Kaltstart mit einer abweichenden gespeicherten Sitzung und prüft Fenster,
  Tabs sowie die tatsächlich geöffnete Datei.
- Der Doppelklick-Selbsttest trennt Fenster-Hit-Test und Wortauswahl, damit
  Hintergrundläufe nicht mehr vom synthetischen Mausqueue-Timing abhängen.

## [v1.46.6] — 2026-07-22

### Behoben

- Nach Texteingaben bleiben auch neu angehängte Teile einer langen,
  umgebrochenen Zeile vollständig anklickbar. Ein Doppelklick am Wortende
  markiert damit wieder dasselbe ganze Wort wie ein Doppelklick am Wortanfang.

## [v1.46.5] — 2026-07-22

### Geändert

- Die Optionen in „Suchen & Ersetzen“ stehen dauerhaft in zwei Zeilen. „Nur in
  Auswahl“ beginnt linksbündig unter „RegEx“, „∗ wörtlich“ steht daneben und
  bleibt auch ohne Stern sichtbar.
- „∗ wörtlich“ ist nur bei ausgeschaltetem RegEx und mindestens einem `*` im
  Suchausdruck aktiv. Entfällt eine Voraussetzung, wird die Option abgewählt;
  der erweiterte Tooltip erklärt die Bedingungen.
- Die Mindesthöhe des Suchfensters wurde für das zweizeilige Layout um 26 Punkte
  erhöht, seine Mindestbreite bleibt unverändert.

## [v1.46.4] — 2026-07-22

### Hinzugefügt

- Ein sichtbarer Haus-Schalter führt das aktuelle Fenster sicher zum
  Willkommensbildschirm zurück. Bei ungesicherten Inhalten bestätigt eine erste
  folgenlose Rückfrage zunächst den gesamten Wechsel; erst danach folgen die
  einzelnen Speicherdialoge.

### Behoben

- Willkommen kann weiterhin neben neuen, unbenannten Entwürfen stehen, aber
  nicht mehr neben einer gespeicherten Datei oder einem geöffneten Ordner.
  Datei- und Projektöffnungen sowie das erste Sichern schließen Willkommen
  automatisch.
- Eine unvollständig wiederhergestellte Sitzung kann nicht mehr einen Editor
  ohne Tab hinterlassen. Ein verspäteter Restore verwirft dabei keine Inhalte,
  die seit dem App-Start neu eingegeben wurden.

## [v1.46.3] — 2026-07-22

### Behoben

- Ordner-Ersetzungen prüfen jetzt vor dem ersten Schreiben alle Dateien gegen
  die sichtbare Vorschau. Externe Änderungen oder ungespeicherte betroffene
  Tabs blockieren den Vorgang, statt neuere Inhalte zu überschreiben.
- Rückgängig erfasst nur tatsächlich angewendete Dateien und überschreibt
  keine Änderungen, die nach der Ersetzung entstanden sind. Das persistierte
  Journal kann auch unterbrochene Apply- und Undo-Zustände sicher einordnen.
- Speichern erkennt externe Änderungen unmittelbar vor dem atomaren Austausch.
  Ein bestätigter Konflikt gilt nur für den gerade geprüften Plattenstand;
  weitere Änderungen brechen den Schreibvorgang ab.
- UTF-32 mit Little- oder Big-Endian-BOM bleibt bei Suche und Ersetzung korrekt
  ausgerichtet. Typische Windows-1252-Zeichen werden vor dem allgemeinen
  Latin-1-Fallback erkannt und bytegetreu zurückgeschrieben.
- Smart-Paste bindet das ursprüngliche Fenster, den Tab, Editor und die Auswahl.
  Wechselt das Ziel während der Konvertierung, wird nichts eingefügt.

### Geändert

- Planung, Backup und Schreiben einer Ordner-Ersetzung laufen dateiweise im
  Hintergrund. Die Suchmaske zeigt den Fortschritt und erlaubt einen sicheren
  Abbruch vor Beginn der kurzen Schreibphase.
- Überholte Ordnersuchen reichen den Abbruch bis zur Dateiaufzählung und den
  Match-Schleifen durch. Die ripgrep-Ausgabe wird gleichzeitig, begrenzt und
  mit Zeitlimit gelesen; unvollständige Dateilisten werden sichtbar abgelehnt.

### Intern

- Ein expliziter Apply-Transaktionsvertrag bindet Suchoptionen, Vorschau-
  Snapshots und Treffer in einem stabilen Plan-Hash. Regressionstests decken
  Konflikte, Fehler während des Journals, Prozessabbruch, große Ausgaben und
  verzögerte Einfügeziele ab.

## [v1.46.2] — 2026-07-21

### Behoben

- Die mit Shift und Pfeiltasten bewegte Auswahlkante bleibt nun auch in
  langen, weit unten geöffneten Markdown-Dokumenten mit unterschiedlich stark
  umbrochenen Zeilen sichtbar. Das faule Editor-Layout kann ihre endgültige
  Position nach dem ersten Scrollen noch verschieben; Fastra gleicht sie nach
  dem Layout erneut ab.

### Intern

- Der gepackte Regressionstest startet jetzt mit einer kalt
  wiederhergestellten Markdown-Sitzung, 2.200 ungleich langen Zeilen und echten
  Shift-Pfeiltasten über mehrere Runloop-Durchläufe. Damit schlug der zuvor
  übersehene Fall vor der Korrektur reproduzierbar fehl.

## [v1.46.1] — 2026-07-21

### Behoben

- Wird eine Textauswahl mit Shift und den Pfeiltasten über den unteren
  Fensterrand hinaus erweitert, scrollt der Editor jetzt automatisch mit und
  hält die bewegte Auswahlkante sichtbar.

### Intern

- Ein enger CodeEditTextView-Patch verwendet die aktive Auswahlkante als
  Scrollziel. Ein Controller-Regressionstest und ein Selbsttest mit echten
  wiederholten Shift-Pfeiltasten im gepackten Markdown-Split-Editor schützen
  das Verhalten.

## [v1.46.0] — 2026-07-21

### Hinzugefügt

- Text zwischen `==`-Paaren lässt sich nun wie mit einem Textmarker
  hervorheben. Die sichere Markdown-Vorschau rendert die lokale Erweiterung in
  einer festen, für Hell und Dunkel passenden Farbe; verschachteltes Markdown
  bleibt aktiv, Code wörtlich. Toolbar, Haupt- und Rechtsklickmenü bieten den
  Befehl „Hervorheben“ (⇧⌘H), und Kopieren bewahrt die Hervorhebung in HTML und
  Rich Text.
- Der neue Markdown-Befehl „Harter Zeilenumbruch“ erinnert an die
  Markdown-Schreibweise und fügt zwei normale Leerzeichen plus einen normalen
  Umbruch ein. Vor einem vorhandenen Umbruch vereinheitlicht er die
  Leerzeichen, ohne eine zusätzliche Leerzeile anzulegen; der Tooltip erklärt
  den erzeugten Quelltext.

### Intern

- Eine kleine lokale cmark-Erweiterung erzeugt das semantische `mark`-Element,
  ohne unsicheres Roh-HTML freizuschalten. Unit- und WebKit-DOM-Tests schützen
  Parsergrenzen, Farbhintergrund, Rich-Text-Kopie und Textbearbeitung.

## [v1.45.1] — 2026-07-21

### Behoben

- Sichtbare Markdown-Leerzeilen nach einer Liste werden nun auch dann
  gerendert, wenn cmark die Leerraumzeilen noch dem letzten leeren
  Listeneintrag zurechnet. Die Leerzeilen stehen als vollständig leere
  Dokumentzeilen zwischen Liste und folgendem Block.

### Intern

- Ein eigenständiger WebKit-Selbsttest misst die tatsächlichen Rechtecke von
  sechs aufeinanderfolgenden Leerzeilen im Kontext Liste → Leerzeilen → Text.

## [v1.45.0] — 2026-07-21

### Hinzugefügt

- Fastras Markdown-Vorschau kennt nun eine bewusst enge Erweiterung für
  sichtbare Leerzeilen: Eine Quellzeile nur aus mindestens zwei normalen
  ASCII-Leerzeichen erzeugt genau eine vollständig leere Textzeile. Leere
  Zeilen und Zeilen mit genau einem Leerzeichen behalten die CommonMark-
  Semantik; harte Umbrüche und wörtliche Codeblöcke bleiben unverändert.

### Intern

- Die Erweiterung ergänzt ausschließlich kontrollierte interne HTML-Blöcke im
  bereits geparsten cmark-Baum. Dadurch bleiben GFM-Listen, Blockzitate,
  Tabellen, Formeln, Bilder, Quellzeilensprünge und die sichere HTML-Grenze
  erhalten. Unit- und WebKit-DOM-Tests schützen Rendering und Kopiertext.

## [v1.44.5] — 2026-07-20

### Behoben

- Öffnet man aus dem Finder eine Datei, während nur der Willkommensbildschirm
  offen ist, erscheint sie jetzt in genau diesem Fenster statt in einem
  zweiten. Allgemein nimmt ein leeres Fenster (Willkommensbildschirm oder nur
  leere „Ohne Titel"-Tabs, ohne ungesicherte Arbeit) eine geöffnete Datei auf,
  bevor ein neues Fenster entsteht.

## [v1.44.4] — 2026-07-20

### Behoben

- Nach dem Schließen aller Tabs und Neustart erscheint wieder der
  Willkommensbildschirm. Zuvor kam der zuletzt geöffnete Ordner mit einem
  leeren „Ohne Titel"-Tab zurück; ein Fenster ohne offene Dateien wird jetzt
  nicht mehr wiederhergestellt.

### Geändert

- Öffnet man aus dem Finder eine Datei, die zu einem weiter hinten liegenden
  Fenster gehört, kommt direkt das passende Fenster nach vorn — nicht mehr
  zuerst das bisherige Vorderfenster und dann das passende (weniger Unruhe).

## [v1.44.3] — 2026-07-20

### Behoben

- Beim Wiederherstellen der letzten Sitzung blitzt kein leerer „Ohne Titel"-
  Tab mehr auf, bevor die gespeicherten Dateien erscheinen.
- Das „Fenster"-Menü listet jetzt auch das Startfenster, nicht nur zusätzlich
  geöffnete Fenster.
- Eine aus dem Finder geöffnete Datei landet im Fenster, dessen Projekt oder
  Repository sie enthält (auch wenn dieses hinten liegt), und holt es nach
  vorn. Passt kein offenes Fenster, entsteht ein neues. Zuvor ging jede
  Öffnung ins vorderste Fenster, unabhängig vom angezeigten Projekt.
- Öffnet eine Datei in einem passenden Fenster, kommt genau dieses Fenster
  nach vorn — nicht mehr versehentlich ein anderes.

## [v1.44.2] — 2026-07-20

### Behoben

- Der Splitter der linken Seitenleiste (und der rechten Markdown-Vorschau)
  verschiebt sich beim Ziehen nur noch im eigenen Fenster. Zuvor bewegte er
  sich in allen offenen Fenstern gleichzeitig, weil die Breite prozessweit
  geteilt war. Jede gezogene Breite gilt jetzt pro Fenster; der zuletzt
  eingestellte Wert dient weiterhin als Startbreite neu geöffneter Fenster.

## [v1.44.1] — 2026-07-20

### Behoben

- Das kleine X zum Schließen eines Dokument-Tabs besitzt nun eine deutlich
  größere, zuverlässige Mausfläche. Steht der Zeiger auf dem X, wird es
  hervorgehoben und ein Klick schließt den gemeinten Tab, statt nur den Tab
  auszuwählen oder folgenlos zu bleiben.

### Intern

- Auswahl und Schließen eines Tabs sind nicht mehr als verschachtelte SwiftUI-
  Buttons aufgebaut. Ein In-App-Selbsttest prüft mindestens 22 × 22 Punkte
  Klickfläche und einen echten Randklick auf einen inaktiven Tab.

## [v1.44.0] — 2026-07-20

### Hinzugefügt

- Zeilen lassen sich über das Text- und das Rechtsklickmenü ausdrücklich
  alphabetisch auf- oder absteigend sortieren. Die Sortierung wirkt auf die
  Auswahl oder das ganze Dokument, bleibt bei gleichen Zeilen stabil und
  erhält einen abschließenden Zeilenumbruch.
- Fastra stellt beim nächsten Start standardmäßig die zuletzt geöffneten
  Projektfenster, gespeicherten Dokumente, aktiven Tabs und Fensterpositionen
  wieder her. Unter **Einstellungen → Start** lässt sich das abschalten.
  Inhalte ungesicherter oder unbenannter Dokumente werden bewusst nie
  gespeichert oder wiederhergestellt.

### Behoben

- Eine Auswahl oder Einfügemarke gehört jetzt zum jeweiligen Dokument-Tab.
  Beim Öffnen oder Wechseln auf eine andere Datei wird sie nicht mehr auf
  deren gleichlautenden Zeichenbereich übertragen. Dadurch formatieren,
  prüfen und transformieren Dokumentbefehle nicht versehentlich nur einen
  aus dem vorherigen Tab geerbten Teilbereich.
- Beim Beenden einer Sitzung mit mehreren Dokumentfenstern bleiben alle noch
  offenen Fenster im Wiederherstellungs-Snapshot, auch wenn AppKit ein hinteres
  Fenster während des Beenden-Vorgangs bereits unsichtbar geschaltet hat.
  Wirklich geschlossene Fenster bleiben weiterhin ausgeschlossen.

### Intern

- Die Sitzungsdatei enthält ausschließlich Pfade und Fensterzustand; AppKits
  undurchsichtige eigene Fensterwiederherstellung ist zugunsten dieses
  kontrollierten Formats deaktiviert.
- Unit-Tests prüfen Sortierrichtungen, abschließende Zeilenumbrüche,
  verschwundene Dateien, tab-eigene Selektionen, Mehrfenster-Snapshots und den
  Ausschluss ungesicherter Inhalte. Ein
  Cold-Start-Selbsttest stellt zwei echte Fenster mit drei gespeicherten Tabs
  wieder her; ein Editor-Selbsttest bedient beide Sortierrichtungen über den
  echten Menübefehlspfad und prüft beim Dateiwechsel die echte Einfügemarke.
- Ein gelegentlicher Computer-Use-Menüvolltest besitzt nun eine dokumentierte
  Prüffolge sowie eine wegwerfbare Test-App mit eigener Bundle-ID, Testdateien
  und ausschließlich lokalem Git-Remote.

## [v1.43.4] — 2026-07-20

### Behoben

- „Zeilen verbinden“ lässt auch eine per ⌘A vollständig ausgewählte CSS- oder
  Textdatei bei ausgeschaltetem Soft Wrap sichtbar. Nach Verbinden,
  Rückgängig und Wiederholen liegt der stabile Cursor am Dokumentanfang, statt
  eine einzige sehr lange Vollauswahl als fehlerhaften Layoutanker zu behalten.

### Geändert

- Lokale Debug-, Ad-hoc- und nur Developer-ID-signierte Test-Builds bleiben im
  Projekt-Root. Ausschließlich ein erfolgreich notarisiertes, gestapeltes und
  von Gatekeeper akzeptiertes Bundle darf nach `/Applications` installiert
  werden. Dadurch bleibt die macOS-Code-Identität produktiver Installationen
  stabil und Ordnerfreigaben werden nicht bei jedem Test-Build erneut abgefragt.

### Intern

- Der Editor-Selbsttest bildet nun den gemeldeten Fall mit 61 CSS-Zeilen,
  echter Vollauswahl und ausgeschaltetem Soft Wrap ab.
- Regressionstests schützen die Installationsgrenze vor künftigem Rückfall.
- Der Installationslauf protokolliert weder Zertifikatsbezeichnung noch den
  lokalen Notary-Profilnamen.

## [v1.43.3] — 2026-07-20

### Behoben

- „Zeilen verbinden“ hält auch bei langen Markdown-Dokumenten Text, Gutter und
  Cursor sichtbar, statt nach der Ganzdokument-Transformation leer zu wirken.
- Rückgängig und Wiederholen stellen bei diesen Textoperationen die passende
  Cursor-/Auswahlposition wieder her. Dadurch entsteht nach ⌘Z kein leerer
  Bildschirm oberhalb von Zeile 1 und nicht mehr das ganze alte Dokument als
  unerwartete Auswahl.

### Intern

- Ein echter Editor-Selbsttest prüft Verbinden, Undo und Redo nicht nur am
  Modelltext, sondern auch an den tatsächlich sichtbaren Soft-Wrap-Fragmenten.

## [v1.43.2] — 2026-07-20

### Behoben

- „Alles auswählen“ (⌘A) markiert nun auch optisch die letzte Textzeile
  vollständig, wenn eine Datei mit einem Zeilenumbruch endet. Das gilt ebenso
  bei Soft Wrap und für LF-, CRLF- sowie CR-Zeilenenden.

### Intern

- Ein enger CodeEditTextView-Patch unterscheidet die rechte Auswahlkante der
  letzten Textzeile von der Cursorposition in der nachfolgenden leeren
  Dateiende-Zeile. Ein echter Auswahlgeometrie-Test schützt alle drei
  Zeilenendvarianten.

## [v1.43.1] — 2026-07-20

### Intern

- GitHub Actions führt die Swift-Tests seriell aus, damit reale Prozesse und
  asynchrone Main-Queue-Übergaben auf Hosted Runnern nicht um gemeinsame
  Worker-Pools konkurrieren und dadurch fälschlich ihre Testfristen reißen.
- Ordner-Leerstand und inhaltsbasierte Spracherkennung besitzen injizierbare
  Arbeits-/Rückgabe-Scheduler; ihre Tests prüfen dieselben Zustandsübergänge
  ohne zeitabhängiges Polling. Der tool4d-SIGKILL-Test wartet auf echte
  Kernel-/Prozesssignale, und Soft-Wrap-Store-Tests verwenden vollständig
  getrennte Benachrichtigungszentren.

## [v1.43.0] — 2026-07-20

### Hinzugefügt

- **Zwei Dokument-Tabs für einen Vergleich auswählen:** Ein Shift-Klick auf
  einen zweiten normalen Text-Tab lässt den aktuellen Tab eindeutig aktiv und
  markiert genau einen Vergleichspartner schwächer. Ein weiterer Shift-Klick
  ersetzt oder entfernt diesen Partner; ein normaler Tab-Klick kehrt zur
  Einzelauswahl zurück. Sehr lange Dateinamen werden in der Mitte gekürzt,
  statt einen überbreiten Tab zu erzeugen.
- **Vergleich direkt aus der Tab-Leiste:** Das Rechtsklickmenü beider
  markierter Tabs bietet „Dateien vergleichen…“. Der bestehende Dialog öffnet
  sich mit beiden Dokumenten in sichtbarer Tab-Reihenfolge bereits links und
  rechts ausgewählt; Leerraum-, Leerzeilen- und Groß-/Kleinschreibungsoptionen
  bleiben vor dem Start frei wählbar.

### Intern

- Modelltests schützen Primärtab, Höchstzahl, ungeeignete Tabarten,
  Aufräumen und Dialog-Vorbelegung. Der Fenster-Selbsttest `tabcompare`
  führt einen echten Shift-Klick aus, beobachtet beide Markierungsrollen,
  prüft die zwei Dialogfelder und räumt per normalem Klick wieder auf.

## [v1.42.0] — 2026-07-19

Etappe 3 des Soft-Wrap-Pakets: Rechteckauswahl auf logischen Zeilen.

### Hinzugefügt

- **Rechteckauswahl unter Soft Wrap:** Option-Drag behandelt jede logische
  Textzeile genau einmal; sichtbare Umbruchfragmente werden nicht zu
  zusätzlichen Rechteckzeilen. Kurze und leere Zeilen, Tabs, CRLF sowie
  zusammengesetzte Unicode-Zeichen bleiben sicher.
- **Sichtbare Spaltenbefehle:** „Spalte einfügen“ (⌃⌘V) setzt
  Zwischenablage-Zeilen untereinander an der linken Rechteckkante oder am
  Cursor ein und füllt kurze Zielzeilen tabstopp-bewusst auf.
  „Rechteckauswahl nach oben/unten“ (⌃⇧↑/↓) erweitert oder verkleinert die
  Auswahl auf logischen Zeilen.

### Geändert

- Copy, normales Paste, Tippen, Backspace/Delete und Cut bearbeiten alle
  Teilbereiche als eine Undo-Aktion. Eine Clipboard-Zeile füllt das ganze
  Rechteck; mehrere Zeilen werden zeilenweise verteilt. Fehlen Clipboard-
  Zeilen, werden verbleibende Rechteckteile geleert; ein Überschuss läuft
  unter dem Rechteck weiter.
- Zeichenbezogene Transformationen arbeiten unabhängig auf jedem
  Rechteckteil. Befehle für ganze Zeilen oder mögliche Zeilenumbrüche sind
  während einer Rechteckauswahl gesperrt und erklären den Grund.

### Intern

- Versionierter CodeEditTextView-Patch mit harten Upstream-Markern sowie
  Selbsttests `colsel`, `colselwrap` und `colpaste` für Punktauswahl,
  Soft-Wrap-Logik, Unicode/Tab/CRLF, kurze Zeilen, Zwischenablage und
  exakt eine Undo-Gruppe pro Aktion.

## [v1.41.2] — 2026-07-19

### Behoben

- Beim Einschalten von Soft Wrap bleibt der Dokumentausschnitt jetzt ruhig.
  Die oberste sichtbare Textzeile bleibt erhalten, ohne während des
  Layoutaufbaus wiederholt auf- und abzuspringen.

### Intern

- Der CodeEdit-Patch ersetzt zeitversetzte Scrollkorrekturen durch höchstens
  24 Layoutschritte im selben Runloop und setzt nur die stabile Endposition
  sichtbar. `softwrapanchor` beobachtet nun alle 20 ms beide
  Umschaltrichtungen in einem Dokument mit 2.400 langen Zeilen und schlägt
  bereits bei einer sichtbaren Zwischenabweichung fehl.

## [v1.41.1] — 2026-07-19

### Behoben

- Beim Ein- und Ausschalten von Soft Wrap bleibt die oberste sichtbare
  logische Textzeile identisch. Auch in langen Dokumenten springt der
  Fensterausschnitt nicht mehr durch die geänderte Höhe der Umbruchfragmente.

### Intern

- Der CodeEdit-Patch verankert die tatsächliche oberste Textzeile und führt
  das asynchrone Layout begrenzt auf sie zurück, ohne das gesamte Dokument
  synchron auszulegen. Der Fenster-Selbsttest `softwrapanchor` prüft beide
  Umschaltrichtungen sowie Text, Auswahl, Dirty- und Undo-Zustand.

## [v1.41.0] — 2026-07-19

Etappe 2 des Soft-Wrap-Pakets: Umbruchziele und Seitenlinie.

### Hinzugefügt

- **Drei Umbruchziele pro Format:** Fensterbreite, appweite Seitenlinie oder
  feste Spalte. Für feste Breiten stehen 72, 80, 100 und 120 sowie eine
  freie Eingabe von 20 bis 500 bereit. Die Zielwahl schaltet Soft Wrap ein;
  ein schmaleres Fenster bleibt immer die harte Obergrenze.
- **Unabhängige Seitenlinie:** Sichtbarkeit und Spalte sind appweit über
  Soft-Wrap-Optionen, Darstellung-Menü und Einstellungen erreichbar. Linie
  und Umbruch verwenden dieselbe Schrift-, Zoom- und Inset-Geometrie.

### Geändert

- Der Umbruch bevorzugt Wortgrenzen und fällt bei langen Einzelwörtern auf
  vollständige Zeichen zurück. Auch extrem schmale Breiten erzeugen
  mindestens ein vollständiges Unicode-Graphem pro Fragment.
- Ziel-, Breiten-, Fenster- und Zoomwechsel verändern weder Text, Auswahl,
  Dirty-Zustand noch Undo-Verlauf. Profilformat v1 wird verlustfrei auf v2
  migriert.

### Behoben

- Die vorhandene Seitenlinie lag durch halbierte Zeichen-/Inset-Werte an der
  falschen Spalte und zeichnete zudem außerhalb ihrer lokalen View-Bounds.
- Die 4D-Theme-Regressionstests laden ihre Referenzwerte wieder aus
  gebündelten öffentlichen Test-Fixtures statt aus entfernten Planungsdateien.

### Intern

- Reproduzierbarer CodeEdit-Patch für feste Layoutbreiten, exakte
  Seitenliniengeometrie und Unicode-Fortschritt; reale Layout-/Render-Tests
  sowie In-App-Selbsttest `softwrapmodes` für Zielwechsel, Resize und Zoom.

## [v1.40.0] — 2026-07-19

Etappe 1 des Soft-Wrap-Pakets: Formatprofile und Bedienung.

### Hinzugefügt

- **Schneller Soft-Wrap-Schalter in der Fußzeile.** Der sichtbare Ein/Aus-
  Zustand steht direkt neben dem Format-Chip. Hauptklick schaltet sofort;
  separater Pfeil und Rechtsklick öffnen dieselben nativen Optionen mit
  formatspezifischem Zurücksetzen auf die Werkseinstellung. Der vorhandene
  Menüpunkt unter „Darstellung“ schaltet und spiegelt denselben Wert.
- **Persistente Profile pro effektivem Dokumentformat.** Reiner Text,
  Markdown, HTML und XML starten mit Soft Wrap; 4D, JSON, CSV und andere
  Code-/Konfigurationsformate ohne. Abweichungen gelten appweit für offene
  und später geöffnete Dokumente desselben Formats. Ein ausdrücklich
  vorhandener früherer globaler Wert wird einmalig nur für Reinen Text
  übernommen.

### Geändert

- **Eine zentrale Formatidentität** steuert nun Format-Chip, Editor-Grammatik,
  Soft-Wrap-Profil und Hauptmenüstatus. Manuelle Sprachwahl gewinnt vor
  Datei-/Inhaltserkennung; die 4D-Containerformate werden als 4D, JSON oder
  XML nach ihrem tatsächlichen Inhalt behandelt.
- Die frühere globale Soft-Wrap-Einstellung wurde entfernt. Umschalten
  reconciliert die reale Editor-TextView sofort, ohne Text, Auswahl,
  Dirty-Zustand, Undo-Verlauf oder Datei zu verändern. Ohne Soft Wrap bleibt
  horizontales Scrollen erhalten.

### Intern

- Versionierter, mit isolierten `UserDefaults` testbarer Profil-Store samt
  Migration und fensterübergreifender Benachrichtigung; Vollständigkeitstest
  erzwingt für jede auswählbare Sprache eine bewusste Default-Klasse.
- Neuer Fenster-Selbsttest `softwrapprofiles` prüft Markdown-/4D-Defaults,
  Live-Reconcile, neue und bestehende 4D-Tabs sowie den echten
  Hauptmenüpfad. `hscroll` läuft wieder verbindlich in der Gesamtsuite.

## [v1.39.0] — 2026-07-19

### Hinzugefügt

- **Projektmethoden im 4D-Highlighting.** Fastra liest die Namen aus
  `Project/Sources/Methods` nebenläufig und case-insensitiv ein, aktualisiert
  den Index bei Projekt-Dateiänderungen und färbt diese Methoden mit der
  eigenen 4D-Methodenfarbe (hell/dunkel, fett/kursiv). Prozessvariablen,
  Tabellen einschließlich `[Tabelle:ID]` und echte Strings bleiben getrennt.
- **tool4d-LSP-Diagnosepfad.** „Text → Dokument prüfen“ startet bei
  gespeicherter `.4dm`-Methode in einem geöffneten 4D-Projekt ein bereits
  vorhandenes tool4d über dessen lokalen LSP-Modus. Fastra bündelt und lädt
  tool4d weiterhin nicht. Der JSON-RPC-Lauf ist auf `127.0.0.1` begrenzt,
  übergibt Workspace und sichtbaren Editorstand und beendet Verbindung und
  Kindprozess nach jedem Lauf sicher. Nicht-`null`-Diagnoseberichte zeigen
  Zeile/Spalte; `null` bleibt bewusst ein Fehler statt ein grüner Check. Die
  Dokument-URI wird wie der Workspace kanonisiert, damit der macOS-Alias
  `/tmp` ↔ `/private/tmp` nicht zu einem falschen `null` führt.
- **Hilfe-Fenster mit ⌘W.** Das Schließen der vorderen Hilfe lässt alle
  Dokument-Tabs unverändert; der Fenster-Selbsttest belegt dies mit zwei
  Hintergrund-Tabs und einem echten ⌘W-Ereignis.

### Intern

- Pull-Diagnosen (`textDocument/diagnostic`) mit `publishDiagnostics`-Fallback,
  Mock-LSP- und echter Prozess-Abbruchtest sowie optionaler Integrations-
  Selbsttest `tool4dlsp` für lokal installiertes tool4d mit ausdrücklich
  übergebener sicherer Projektkopie.
- Der CodeEdit-Theme-Patch erhält einen optionalen Methoden-Slot mit sicherem
  Default für alle bestehenden Sprachen. `highlight4d` beobachtet zusätzlich
  Projektmethode, Prozessvariable und String im echten Editor.

## [v1.38.2] — 2026-07-19

### Behoben

- **4D-Vervollständigung beim Tippen.** Nach dem ersten Zeichen konnte der
  Editor eine absichtlich noch leere 4D-Anfrage intern als aktiv behalten.
  Der zweite Buchstabe aktualisierte dadurch nur eine unsichtbare Liste.
  Eine verworfene Anfrage wird jetzt sauber geschlossen; ab zwei Zeichen
  erscheint die Vorschlagsliste wieder wie dokumentiert.

### Intern

- Neuer Fenster-Selbsttest `completion4d`: Lädt eine echte `.4dm`-Datei,
  prüft das Auto-Popup nach `AL` sowie ⌃Leertaste, ↓, gezielten Klick und
  Doppelklick in der echten CESE-Vorschlagstabelle.

## [v1.38.1] — 2026-07-18

### Behoben

- **„Dokument prüfen“ und „Dokument minifizieren“ im Rechtsklickmenü.**
  Beide lagen bisher nur im Menü **Text**, obwohl „Dokument formatieren“
  im Kontextmenü stand — wer sie dort suchte, fand sie nicht. Rechtsklick
  und Menüleiste teilen sich jetzt denselben Apply-Pfad; im Kontextmenü
  wirken sie auf die angeklickte TextView. Die Einträge bleiben wie bisher
  ausgegraut, wenn die Dateiendung des Tabs nicht unterstützt wird.
- **Hilfe:** Der Abschnitt „Text-Transformationen“ nennt jetzt das
  Rechtsklickmenü, die unterstützten Dateiendungen und den häufigsten
  Grund für ausgegraute Einträge (neuer Tab ohne Endung). Die englische
  Hilfe nannte „Check document“ statt des echten Menütitels
  „Validate Document“.

## [v1.38.0] — 2026-07-18

Etappe 7 des Wunschpakets 2026-07c: Alt-Doppelklick „Gehe zum Ziel“
nach dem Vorbild des 4D-Methodeneditors.

### Hinzugefügt

- **Alt-Doppelklick springt zur Definition.** Gesten-Entscheidung: Es
  bleibt beim Alt-Doppelklick des Vorbilds — die Alt-Drag-Spaltenauswahl
  beginnt mit einem Einzelklick und kollidiert nicht (`colsel`-Selbsttest
  bleibt grün); CESEs ⌘-Hover-Springen braucht tree-sitter-Identifier und
  funktioniert für 4D/Markdown nicht.
- **4D (`.4dm`):** Methodenname → Projektmethode
  (`Project/Sources/Methods/<Name>.4dm`, auch mehrwortige Namen),
  Klassenname → `Project/Sources/Classes/<Name>.4dm`,
  `Function`-Definitionen in der aktuellen Datei springen lokal.
  Projektwurzeln werden über die Vorfahren der aktiven Datei und die
  Seitenleisten-Projektwurzel gefunden. Fallback: Projektsuche mit dem
  Namen (Suchdialog, Ordner-Bereich) — nie ein stiller No-Op.
- **Markdown:** relative Dateipfade in Links/Bildern öffnen im Editor,
  `http(s)`/`mailto` im Browser, `#anker` springen zur Überschrift
  (gleiche Slug-Regeln wie die Hilfe); auch Autolinks und nackte URLs.
- **Generische Provider-Schnittstelle** (`GoToTargetProvider`) mit genau
  diesen zwei Providern — weitere Sprachen sind bewusst späterer Ausbau.
  Nicht auflösbare Ziele melden sich dezent: Beep, kurzes Aufblitzen am
  Wort, Hinweis in der Seitenleiste.

### Intern

- Pure Ziel-Auflösung mit Fixture-Tests (Methoden-/Klassen-/Function-
  Ziele, Linkarten, Anker, Registry); Fenster-Selbsttest `gototarget`
  mit echten synthetischen Alt-Doppelklicks über die Event-Queue.

## [v1.37.0] — 2026-07-18

Etappe 6 des Wunschpakets 2026-07c: 4D-Werkzeuge aus den Katalogen.
Quellen-Lizenzen sind dokumentiert und attribuiert
(THIRD-PARTY-NOTICES.md + Hilfe): 4D-Doku
CC BY 4.0 (abgeleitete Fakten), formsSchema.json MIT.

### Hinzugefügt

- **4D-Vervollständigung mit Signatur-Hilfe:** In `.4dm`-Methoden (nur
  bei aktiver 4D-Sprache) schlägt der Editor beim Tippen Befehle samt
  Syntax-Signatur und Konstanten vor (CESE-CodeSuggestion-System:
  Esc/⌃Leertaste öffnen manuell, ↑/↓ wählen, Return/Tab übernimmt —
  macOS-übliches Verhalten). Unaufdringlich: automatisch erst ab zwei
  getippten Zeichen; die Übernahme ersetzt das getippte Teilwort als
  normaler, mit ⌘Z widerrufbarer Edit. Der Generator
  (`app/tools/generate-4d-symbols.py`) zieht dafür zusätzlich
  Syntax-Signaturen und Befehlsnummern aus den Befehlsseiten
  (1247 Signaturen, 1252 Nummern).
- **`.4DForm`-Schema-Validierung:** „Dokument prüfen“ validiert
  Formulardateien nach der JSON-Syntax zusätzlich gegen das gebündelte
  `formsSchema.json` (MIT, © Mathieu Ferry) — mit Fehlerposition,
  JSON-Pfad und Sprung zur Stelle. Eigener minimaler Schema-Prüfer
  (`JSONSchemaLite`, exakt die vom Schema genutzten Konstrukte; im
  Zweifel keine Meldung: `oneOf` wird bewusst wie `anyOf` geprüft).
- **Transformation „tokenisierter Export ↔ Klartext“** im Text-Menü:
  „4D: Token-Suffixe entfernen“ strippt `:Cnnn`/`:Knn:mm` token-basiert
  (Strings/Kommentare bleiben unangetastet); „4D: Befehls-Token
  ergänzen“ fügt Befehlsnummern wieder an. Konstanten-Nummern kennt
  keine öffentliche Quelle — Konstanten bleiben beim Ergänzen ehrlich
  unverändert (steht so im Menütitel).

### Intern

- Neue pure Logik `FourDCompletionLogic` (Präfix-Erkennung mehrwortiger
  Befehle, Matching), `JSONSchemaLite` (inkl. Pfad→Position-Läufer) und
  `FourDTokenTransform` (Roundtrip-getestet); insgesamt 39 neue Tests.

## [v1.36.0] — 2026-07-18

Etappe 5 des Wunschpakets 2026-07c: 4D-Struktur-Hinweise.

### Hinzugefügt

- **„Dokument prüfen“ für `.4dm`-Methoden:** heuristischer Check auf
  Basis des vorhandenen 4D-Tokenizers — Block-Balance (`If/End if`,
  `For each/End for each`, `Case of/End case`, `Repeat/Until`,
  `While/End while`, `For/End for`, `Function`-Grenzen in Klassen,
  `Else`-Zuordnung), Klammer-Balance (`()`, `[]`, `{}` außerhalb von
  Strings, Kommentaren und `[Tabellen]`), String- und
  Kommentar-Balance. Ein Klick springt zur Stelle.
- **Ehrlich als „Struktur-Hinweise“ benannt** — kein Compiler-Ersatz,
  auch nicht im Erfolgsfall („keine Auffälligkeiten“ statt „gültig“;
  Verweis auf tool4d). Im Zweifel keine Meldung statt einer falschen:
  Schlüsselwörter zählen nur am Zeilenanfang (`4D.Function` bleibt
  Typ-Annotation), `Begin SQL`-Blöcke werden nicht gedeutet, Klammern
  nur über das ganze Dokument bilanziert.

### Intern

- Neue pure Prüf-Logik `FourDStructureCheck` mit 21 Fixture-Tests
  (valide Methoden/Klassen erzeugen keine Hinweise; kaputte Fälle
  finden die richtige Zeile).

## [v1.35.0] — 2026-07-18

Etappe 4 des Wunschpakets 2026-07c: tool4d-Ersteinrichtungshilfe.
Fastra bündelt tool4d weiterhin nicht, lädt nichts herunter und führt
nichts aus — Hilfe ja, versteckte Netzwerkaktionen nein.

### Hinzugefügt

- **4D-Erst-Kontakt-Hinweis:** Beim ersten Öffnen einer `.4dm`- oder
  `.4DProject`-Datei erscheint der dezente, nicht-modale Hinweis
  („4D erkannt — Fastra kann mit tool4d beim Prüfen der Syntax helfen“)
  mit Sprung in den neuen Hilfe-Abschnitt. Einmal pro Nutzer; beide
  Buttons („Einrichtung anzeigen“ / X) quittieren dauerhaft
  (Mechanik des Markdown-Assist-Hinweises aus v1.31.0).
- **Hilfe-Abschnitt „4D und tool4d“** (Deutsch + Englisch, gestrafft aus
  `docs/tool4d.de.md`): was tool4d ist, Bezugsquellen (Download-Seite,
  VS-Code-Extension „4D-Analyzer“), headless-Prüfbefehl, Lizenzlage.
- **„Hilfe → tool4d finden…“:** prüft die bekannten Orte (PATH,
  Programme-Ordner, globalStorage der 4D-Analyzer-Extension), zeigt
  Fundort und Version (aus dem Bundle-Info.plist gelesen — nie durch
  Ausführen ermittelt) oder erklärt die Bezugsquellen mit Button
  „Download-Seite öffnen“. Der Fundort wird als Grundlage der späteren
  Prüf-Integration (Etappe 8) gemerkt, aber nicht ausgeführt.

### Intern

- Pure, mit Fixtures getestete Pfad-Discovery `Tool4DDiscovery`
  (PATH-Reihenfolge, höchste Extension-Version, Version ohne
  Programmstart); Fenster-Selbsttest `tool4dhint` (Hinweis erscheint
  genau einmal, echter Klick öffnet die Hilfe am Anker; isolierte
  Selbsttest-Defaults verbrauchen das echte Nutzer-Flag nicht).

## [v1.34.0] — 2026-07-18

Etappe 3 des Wunschpakets 2026-07c: Suchfunktion in der Projektansicht.

### Hinzugefügt

- **Dateinamens-Filter in der Projekt-Seitenleiste:** dauerhaft sichtbares
  kompaktes Filterfeld über dem Dateibaum (bewusst keine versteckte
  Ausklapp-Lupe — zentrale Funktionen bleiben sichtbar und mit der Maus
  erreichbar). Filtert live nach Dateinamen: case-insensitiver
  Teilstring, bewusst kein Fuzzy-Matching; Unicode-Case-Faltung
  inklusive („STRASSE“ findet „Straße“).
- Treffer erscheinen mit aufgeklappten Elternordnern, Nicht-Treffer sind
  ausgeblendet. Escape oder das X leeren den Filter und stellen den
  vorigen Aufklappzustand unverändert wieder her (der gespeicherte
  Zustand wird während des Filterns nie angefasst).
- Zähler „N von M Dateien“ unter dem Feld; wird der Scan an der
  Sicherheitsgrenze (50.000 Dateien) gekappt, steht das sichtbar dabei.
- Leeres Ergebnis → verständlicher Leerzustand statt leerem Baum, mit
  Link „Im Inhalt suchen…“, der den Suchdialog mit Ordner-Bereich
  öffnet (der Filter durchsucht nur Namen — Volltext bleibt Sache des
  Suchdialogs).
- Scan läuft asynchron (debounced, abbrechbar) und wiederholt sich bei
  externen Dateiänderungen (FSEvents) idempotent; FSEvents setzen das
  Filterfeld nicht mehr zurück (Baum-Identität hängt jetzt nur noch am
  Baum, nicht am Feld).

### Intern

- Neue pure Filterlogik `FileTreeFilter` mit Unit-Tests (Teilstring,
  Umlaute, versteckte Dateien, Eltern-Aufklappung, Kappung,
  Symlink-Zyklen-Schutz; Pfad-Kanonisierung wie `contentsOfDirectory` —
  `resolvingSymlinksInPath` wäre falsch, es entfernt `/private`);
  Fenster-Selbsttest `sidebarfilter` (echtes Ein-/Ausblenden gerenderter
  Zeilen, Zähler, Zustands-Wiederherstellung).

## [v1.33.0] — 2026-07-18

Etappe 2 des Wunschpakets 2026-07c: Git-Diffs rendern über denselben
Dual-Pane-Renderer wie „Dateien vergleichen“ — eine Optik, eine
Tastatur-Navigation, eine Differenzen-Liste. Der Git-spezifische Unterbau
(`GitDiffRequest`/`GitDiffParser`, Hunk-Folding, Mehr-Datei-Diffs,
Commit-Metadaten, Unified-Fallback für Merge-Diffs) bleibt unverändert;
ein Abbildungs-Test belegt: gleiche Eingabe → gleiche Zeilen-Ausrichtung
wie beim früheren Renderer.

### Geändert

- **Git-Diff-Tabs haben jetzt die Differenzen-Liste unten** (wie „Dateien
  vergleichen“): ein Eintrag je zusammenhängendem Unterschied mit
  Zeilenangaben, bei Mehr-Datei-Diffs mit Dateinamen davor; Klick springt
  dorthin.
- **Navigation vereinheitlicht:** ⌥↑/⌥↓ springen auch im Git-Diff zum
  vorigen/nächsten Unterschied; die bisherigen ⌥⌘[/⌥⌘]-Shortcuts bleiben
  als Zweitbelegung erhalten. Der Zähler heißt jetzt in beiden Ansichten
  „Unterschied X von Y“ und zählt zusammenhängende Unterschiede statt
  Git-Hunks; die Übersichts-Leiste rechts markiert entsprechend
  Unterschiede (der Datei-Diff bekommt sie damit ebenfalls).
- Ausgeklappte Falt-Bereiche im Datei-Diff behalten ihren
  Einklapp-Knopf (Verhalten wie im Git-Diff).

### Intern

- Neuer gemeinsamer Renderer `DualPaneDiffView` plus pure Abbildung
  `GitDiffDisplay` (Git-Modell → gemeinsames Anzeige-Modell) mit
  Verhaltensgleichheits-Tests; der bisherige `GitSideBySideDiffView`
  entfällt.

## [v1.32.0] — 2026-07-18

Etappe 1 des Wunschpakets 2026-07c: Diff-Kern & Datei-Diff dual-pane
nach dem BBEdit-Vorbild „Find Differences“/„Compare Against Disk File“
(User Manual 16.0.1, S. 130–134).

### Hinzugefügt

- **„Dateien vergleichen…“ (Suchen-Menü, ⌃⌘D):** Dialog mit Links/Rechts-
  Auswahl (Dateiauswahl-Button, Drag-and-drop-Feld, Popup mit offenen Tabs
  und zuletzt geöffneten Dateien; aktiver Tab links vorbelegt) und den
  Vergleichsoptionen „Leerraum am Zeilenende“, „alle Leerraum-
  Unterschiede“, „Leerzeilen“ und „Groß-/Kleinschreibung“ (Voreinstellung:
  nichts ignorieren; Wahl bleibt gemerkt). Fehlende, binäre oder als
  Ordner gewählte Pfade melden sich verständlich direkt am Feld.
- **Dual-Pane-Differenzansicht ohne Git:** eigener, UI-freier Diff-Kern
  (`FileDiff`, Myers-Diff über Foundations `CollectionDifference` mit
  Intraline-Hervorhebung) — funktioniert komplett ohne installiertes Git.
  Beide Spalten scrollen synchron (eine Liste, Muster Git-Diff), lange
  unveränderte Abschnitte sind mit Kontext eingeklappt und pro Abschnitt
  einblendbar. Kopfzeile mit beiden Dateinamen (Tooltip: voller Pfad) und
  den aktiven Optionen.
- **Differenzen-Liste unten (BBEdit-Vorbild):** ein Eintrag je Unterschied
  („Zeilen 12–14 geändert“, „Zeile 30 nur links“, „Zeile 7 nur rechts“);
  Klick wählt den Unterschied und scrollt beide Spalten dorthin, ⌥↑/⌥↓
  springen zum vorigen/nächsten Unterschied.
- **„Mit gespeicherter Fassung vergleichen“ (Suchen-Menü):** vergleicht
  den ungespeicherten Editor-Inhalt des aktiven Tabs direkt mit dem
  Plattenstand derselben Datei — nur aktiv bei ungespeicherten Änderungen.
- **Ehrliche Grenzen statt stiller Verfälschung:** identische Dateien
  werden ausdrücklich gemeldet („Keine Unterschiede — N Zeilen identisch“
  samt aktiver Optionen); Binärdateien, nicht lesbare Dateien, Dateien
  über 32 MiB, über 200.000 Zeilen oder mit mehr als 30.000 Zeilen
  Unterschiedsbereich zeigen eine verständliche Erklärung statt eines
  Diffs. Ignorierte Leerzeilen bleiben sichtbar, zählen aber nicht als
  Unterschied.
- **Hilfe-Abschnitt „Dateien vergleichen“** (Deutsch + Englisch) und
  Fenster-Selbsttest `filediff` (echtes Sheet, echte gerenderte
  Unterschiede, echter Klick auf die Differenzen-Liste mit beobachtetem
  Scroll-Sprung).

### Intern

- Neuer Diff-Kern `FileDiff` mit 35 Unit-Tests (Ausrichtung, alle
  Optionen, Leerzeilen-/Unicode-Fälle, Falten, Grenzen, Ladepfad);
  Vergleichs-Tabs verhalten sich wie Git-Tabs (read-only, kein Speichern,
  kein Ansichts-Umschalter) und recyceln sich bei gleichem Vergleich.

## [v1.31.0] — 2026-07-18

Etappe 5 des Wunschpakets 2026-07b: Assistiertes Markdown-Schreiben.
Fastra ersetzt damit TextEdit für „Text + Bilder, weiter bearbeitbar“ —
ohne WYSIWYG-Umbau.

### Hinzugefügt

- **Formatierungsbefehle auf den Quelltext** (nur bei Markdown-Tabs):
  Format-Toolbar über dem Editor (bei schmaler Spalte horizontal
  scrollbar), „Markdown“-Menü mit Shortcuts und Rechtsklick-Submenü —
  Fett (⌘B), Kursiv (⌘I), Code (⇧⌘K), Überschrift 1–3 (⌘⌥1–3), zurück zu
  Text (⌘⌥0), Aufzählung (⇧⌘8), nummerierte Liste (⇧⌘7), Zitat (⇧⌘9),
  Link (⌘K), „Tabelle einfügen…“ (Dialog: Spalten, Kopfzeile). Alles
  normale, mit ⌘Z widerrufbare Textedits auf Auswahl bzw. Cursor-Zeile;
  Listen-/Zitat-/Überschrift-Befehle ersetzen einander statt zu stapeln.
- **Bild einfügen per Paste (⌘V):** Bilddaten aus der Zwischenablage
  landen als Datei neben dem Dokument
  (`dokumentname-JJJJ-MM-TT-hhmmss.png`; PNG/JPEG/GIF behalten ihr
  Format, alles andere wird verlustfrei PNG) und werden relativ an der
  Cursorposition verlinkt. Definierte Reihenfolge: Bilddateien vom
  Pasteboard vor rohen Bilddaten vor normalem Text-Einfügen; ⌘⇧V bleibt
  die explizite Rich-Text-Konvertierung (SmartPaste).
- **Bild einfügen per Drag-and-drop:** Eine Bilddatei wird unverändert in
  den Dokumentordner kopiert (Kollision → Suffix; byte-identische Datei
  wird wiederverwendet statt doppelt abgelegt; Dateien im Dokumentbaum
  werden nur verlinkt) und relativ verlinkt. Browser-Drags ohne lokale
  Datei (rohe Bilddaten) verhalten sich wie Paste. Klare Abgrenzung: Im
  Markdown-Editorbereich gewinnt „einfügen“ für Bilder, andere Dateien
  und der Rest des Fensters behalten „öffnen“.
- **Ohne Speicherort keine stille Ablage:** Ungespeicherte Dokumente
  zeigen die verständliche Meldung „Erst speichern“ (⌘S).
- **Vorschau folgt dem Einfügen:** Nach jedem Bild-Einfügen scrollt die
  integrierte Vorschau zur Einfügestelle (`data-srcline` rückwärts
  genutzt); lokale relative Bilder rendert sie bereits über den
  vorhandenen Asset-Pfad.
- **Erst-Nutzungs-Hinweis:** Beim ersten Formatbefehl oder Bild-Einfügen
  erscheint ein dezenter, nicht-modaler Hinweis mit Sprung in den neuen
  Hilfe-Abschnitt „Markdown schreiben“ (Anker-API aus Etappe 4).
- Selbsttest `mdassist` (Toolbar layoutet, Bild-Paste end-to-end mit
  Datei/Link/Vorschau-Scroll, Drop-Abgrenzung einfügen vs. öffnen) sowie
  Unit-Tests für Formatbefehle, Namensvergabe, Kollisions-/Dedup-Logik
  und Relativpfade.

## [v1.30.0] — 2026-07-18

Etappe 4 des Wunschpakets 2026-07b: Hilfe.

### Hinzugefügt

- **Fastra-Hilfe (⌘?):** Neues Hilfe-Menü mit mitgelieferter Hilfe in
  Deutsch und Englisch (Wahl nach App-Sprache). Die Hilfe erklärt kompakt
  alles Nicht-Selbsterklärende: Suchen & Ersetzen (Wildcards `*`/`**`,
  RegEx, Capture-Pillen, Suchbereiche, Vorschau→Apply), alle 31
  Text-Transformationen plus Formatieren/Prüfen/Minifizieren, die
  Ansichten Text/Vorschau/Hex, Markdown-Vorschau, Sprachwahl,
  4D-Unterstützung, XPath-Leiste, Projekt-Seitenleiste, Git sowie
  Encoding/Zeilenenden. Bewusst ohne Bilder (Ausbau-Idee in `ROADMAP.md`),
  kein Apple-Help-Buch (Indexer-/Caching-Ärger) — gerendert read-only über
  den vorhandenen lokalen Markdown-Renderer.
- **Eigenes Hilfe-Fenster statt Tab:** Die Hilfe bleibt neben dem Dokument
  lesbar, nimmt nicht an der Tab-/Projektverwaltung teil und ist über eine
  Anker-API (`HelpWindow.show(anchor:)`) abschnittsgenau ansteuerbar —
  vorbereitet für die Erst-Nutzungs-Hinweise aus Etappe 5.
- **Pflege-Mechanismus `app/help-audit.sh`:** Commit-basierter Wächter nach
  dem Muster des Lokalisierungs-Audits. Eine Markerdatei
  (`app/help-reviewed-commit`) hält den zuletzt hilfegeprüften Commit; das
  Skript listet produktrelevante Commits seither. Im Normallauf ein
  Hinweis, im Release-Lauf (`--release`, in `release.sh` verdrahtet) ein
  harter Fehler. Die inhaltliche Bewertung bleibt bewusst Agenten-Arbeit
  (Regel in `AGENTS.md` ergänzt).
- Selbsttest `help`: Hilfe lädt aus dem gepackten Bundle (beide Sprachen),
  rendert echte Überschriften (DOM-Beobachtung) und der Anker-Sprung
  scrollt real. Unit-Tests für Anker-Slugs, Abschnitts-Anti-Drift und
  `help-audit.sh` gegen temporäre Repo-Fixtures.

## [v1.29.0] — 2026-07-18

Etappe 3 des Wunschpakets 2026-07b: Sprachmenü & 4D wählbar.

### Hinzugefügt

- **4D manuell wählbar:** Das Sprachmenü in der Fußzeile bietet jetzt auch
  „4D“ an. Die Wahl aktiviert den 4D-Highlight-Provider samt 4D-Theme
  unabhängig von der Dateiendung — und lässt sich über „Automatisch“ oder
  eine andere Sprache wieder verlassen. Die Endungs-Automatik (.4dm) bleibt
  unverändert; manuelle Wahl gewinnt wie bisher.
- **Eigen-Sprachen-Registry:** Eine zentrale Beschreibung aller Sprachen
  außerhalb von CodeEditLanguages (derzeit nur 4D: Anzeigename, Endungen,
  Grammatik-Unterbau, Themes, Highlight-Provider). Sprachmenü und
  Editor-Routing speisen sich aus dieser einen Quelle; ein
  Anti-Drift-Unit-Test stellt sicher, dass jede unterstützte Sprache
  (gebündelte Grammatiken + Registry) im Menü wählbar ist und die bewusst
  versteckten Hilfs-Grammatiken dokumentiert bleiben.
- `.4DProject`/`.4DForm` (JSON) und `.4DCatalog`/`.4DSettings` (XML)
  behalten ihr bisheriges Routing — das sind echte JSON-/XML-Dateien.
- Selbsttest `highlight4d` prüft zusätzlich den manuellen Override an einer
  Nicht-.4dm-Datei (Farben erscheinen und verschwinden real im Editor).

## [v1.28.0] — 2026-07-18

Etappe 2 des Wunschpakets 2026-07b: Suchdialog.

### Hinzugefügt

- **Live-Markierung aller Treffer im Editor (BBEdit „Show matches“):**
  Solange die Suchmaske offen ist, markiert der Editor im Datei-Scope alle
  Treffer der Live-Suche als flache, helle Hervorhebungen (über den
  vorhandenen EmphasisManager des gepinnten Editors, eigene Gruppe
  `fastra.search` — kein CESE-Patch). Die Anzeige folgt der debounced
  Live-Suche und dem Scrollen (neu ausgelegte Zeilen werden gedrosselt
  nachgezeichnet) und räumt sich bei Musterwechsel, Scope-Wechsel,
  Tab-Wechsel und Dialogschluss. Reine Anzeige: kein Einfluss auf Undo,
  Dirty-Zustand, Ersetzen oder die Trefferbasis der Vorschau. Obergrenze
  sind die materialisierten Treffer (2 000); beim Kappen sagt der bestehende
  Hinweis in der Maske jetzt zusätzlich, dass nur die ersten N markiert
  sind. Ordner-/Projekt-/Geöffnet-Scope markieren weiterhin nur über die
  Trefferliste.
- Neuer Fenster-Selbsttest `searchmark`: beobachtet die echten
  Emphasis-Layer (auch nach einem Sprung ans Dokumentende), das
  Mitscrollen der Trefferliste und das Aufräumen nach Dialogschluss.

### Geändert

- **Trefferliste scrollt zum aktiven Treffer:** Bei Navigation (Return,
  Pfeiltasten, Voriger/Nächster, Klick) zentriert die Liste den aktiven
  Treffer. Beim bloßen Neu-Suchen (Muster getippt) springt sie bewusst
  nicht.
- **Nur noch ein hervorgehobener Button pro Scope:** „Alle ersetzen · N“
  verliert seine Sonder-Hervorhebung und wird ein normaler Button —
  Cmd+Return und Trefferzahl bleiben. Den blauen Default-Look trägt damit
  automatisch genau der Button, der an Return hängt („Nächster“ im Datei-/
  Geöffnet-Scope, „Suchen“ im Ordner-Scope).

## [v1.27.0] — 2026-07-18

Etappe 1 des Wunschpakets 2026-07b: Navigation & Chrome.

### Hinzugefügt

- **Gemeinsamer Seitenleisten-Kopf auf allen drei Tabs:** Der Kopf
  (Projektname + Schließen-X) erscheint jetzt auch auf „Änderungen“ und
  „Graph“, nicht mehr nur im Dateien-Tab. Neu für alle Tabs: Tooltip mit dem
  vollen Pfad auf dem Namen sowie ein Rechtsklickmenü mit „Im Finder
  zeigen…“ und „Projektansicht schließen“. Der Dateien-Tab behält
  zusätzlich sein Vollmenü (Neue Datei/Ordner, Terminal).
- **Cmd-Klick auf den Projektnamen wechselt zum Nachbarprojekt:** Ein Menü
  zeigt alle Ordner im selben Elternordner (nur Ordner, versteckte
  ausgeblendet, alphabetisch, aktueller mit Häkchen); die Auswahl wechselt
  das Projekt wie „Ordner öffnen“. Das Listing läuft asynchron; ein nicht
  lesbarer Elternordner zeigt eine verständliche Meldung statt eines leeren
  Menüs.
- **Cmd-Klick auf einen Dokument-Tab zeigt das macOS-Pfadmenü:** Datei
  zuoberst (zeigt sie im Finder), darunter jeder Elternordner (öffnet ihn im
  Finder) — Ersatz für das Cmd-Klick-Menü der ausgeblendeten Titelzeile.
  Ungespeicherte Tabs haben kein Menü.
- Neuer Fenster-Selbsttest `sidebarheader` (Kopf sichtbar, Umschalter in der
  Fußzeile, Umschalter verschwindet ohne Datei).

### Geändert

- **Git-Root beim automatischen Ordner-Öffnen:** Öffnet man eine Einzeldatei
  ohne offenes Projekt, zeigt die Seitenleiste jetzt den Wurzelordner des
  Git-Repositorys (auch Worktrees) statt stur den Elternordner; ohne Repo
  bleibt es beim Elternordner. Wer einen Unterordner ausdrücklich als
  Projekt öffnet, behält ihn unverändert.
- **Ansichts-Umschalter (Text/Vorschau/Hex) in der Fußzeile:** Der
  Umschalter sitzt jetzt kompakt rechts in der Statusleiste statt in einer
  eigenen Zeile über dem Editor — eine Zeile mehr Platz für den Inhalt.
  Sichtbarkeit (nur bei mehreren Ansichten), Menüpunkte und Shortcuts
  unverändert.

### Dokumentiert

- **Befund Fenstertitel-Wegfall:** Die Titel-Pipeline
  (`MainWindowTitle.swift`) ist nicht tot — `window.title` speist weiterhin
  Mission Control, Dock, Fenster-Menü und VoiceOver. Entfallen sind nur die
  Proxy-Icon-Funktionen der versteckten Titelzeile: das Cmd-Klick-Pfadmenü
  (ersetzt durch das Tab-Pfadmenü) und der Datei-Drag aus der Titelzeile
  (bewusst ersatzlos, mögliche Alternative in `ROADMAP.md`).

## [v1.26.0] — 2026-07-18

### Hinzugefügt

- **Klick in der Markdown-Vorschau springt in den Editor:** Ein Klick auf eine
  Textstelle der Vorschau scrollt den Editor an die zugehörige Quellzeile und
  setzt den Cursor dorthin. Blöcke tragen dafür ihre Quellzeile im gerenderten
  HTML; innerhalb eines Absatzes wird die Zeile über die Zeilenumbrüche vor der
  Klickstelle aufgelöst, sodass auch ein langer Absatz zeilengenau bleibt.
  Codeblöcke zeigen auf ihre erste Codezeile statt auf die Fence-Zeile.
  Die Spalte ist eine Näherung: Der gerenderte Text enthält kein Markup, ist
  also kürzer als die Quelle — bei Fließtext trifft sie gut, sonst landet der
  Cursor etwas zu früh in der richtigen Zeile.
- Links in der Vorschau öffnen weiterhin den Standardbrowser, und eine gezogene
  Textauswahl löst keinen Sprung aus.

### Behoben

- **XPath-Leiste sprang nicht, wenn man sofort nach dem Öffnen tippte:** Der
  Index entsteht asynchron. Wer schneller war, verlor den Sprung ganz — die
  Leiste zeigte die Treffer an, der Editor blieb aber stehen. Der verpasste
  Sprung wird jetzt nachgeholt, sobald der Index steht. Ein späterer
  Index-Neubau nach einer Dokumentänderung springt weiterhin nicht von selbst.
  Betraf vor allem große Dateien, bei denen der Indexbau länger dauert.
- **Dunkler Balken am rechten Rand der Vorschau nach einem Hell-/Dunkel-Wechsel
  im laufenden Betrieb:** Die Farbe für den Bereich außerhalb der Seite wurde
  nur beim Erzeugen der WebView gesetzt und fror damit WebKits eigene Ableitung
  aus dem Dokument ein. Sie folgt jetzt jedem Wechsel.
- **Vorschau begann sichtbar tiefer als die erste Editorzeile:** Der obere
  Abstand des ersten Blocks trennte nichts und entfällt nun — besonders
  auffällig bei einer H1, deren Abstand sich auf die doppelte Schriftgröße
  bezieht.

### Geändert

- Blockelemente der Vorschau tragen jetzt ein `data-srcline`-Attribut. Beim
  Kopieren wird es entfernt, damit in Pages oder Mail nichts davon ankommt.

### Entfernt

- **Separates Markdown-Vorschaufenster:** Der Controller war zuletzt ohne
  Aufrufer — kein Menüeintrag, kein Shortcut — und von der integrierten
  Vorschau neben dem Editor vollständig abgelöst.

## [v1.25.0] — 2026-07-17

### Hinzugefügt (Wunschpaket Juli 2026, Etappe 6 — Lint, Minify, tool4d)

- **„Text → Dokument prüfen“:** native Validierung für JSON und XML
  (inkl. plist, xsd, xsl, svg und 4D-Containerdateien) mit Fehlerposition
  (Zeile/Spalte, multibyte-sicher übersetzt) und Meldung in Nutzersprache;
  ein Klick springt zur Fehlerstelle. Bewusst keine gebündelten Linter für
  JavaScript, CSS oder HTML (Größe/Lizenz/Wartung außer Verhältnis).
- **„Text → Dokument minifizieren“:** JSON kompakt über die vorhandene
  Formatter-Infrastruktur (Schlüssel werden — konsistent zum Formatieren —
  sortiert); XML bewusst konservativ: nur Einrückungs-Whitespace (mit
  Zeilenumbruch) zwischen Tags entfällt, einzelne Leerzeichen zwischen
  Inline-Elementen sowie CDATA und Kommentare bleiben unangetastet.
  Roundtrip-Tests (minify → format) sichern die Semantik.
- **tool4d-Anleitung statt Integration:** `docs/tool4d.de.md` und
  `docs/tool4d.md` beschreiben Bezug (product-download.4d.com bzw.
  4D-Analyzer-Extension) und headless-Syntaxprüfung. Die direkte Anbindung
  ist dokumentiert zurückgestellt (projektbasiertes tool4d, LSP-Aufwand,
  Nutzungsbedingungen ungeklärt — siehe ROADMAP.md); tool4d wird niemals
  gebündelt.

## [v1.24.0] — 2026-07-17

### Hinzugefügt (Wunschpaket Juli 2026, Etappe 5 — XPath-Navigation)

- **Schwebende XPath-Leiste** (⇧⌘X bzw. „Suchen → XPath-Navigation…“) für
  XML-artige Dokumente (.xml, .xsd, .xsl, .xslt, .plist, .svg-Quelltext,
  .4DCatalog, .4DSettings): Beim Tippen springt der Editor live zur ersten
  Fundstelle, Enter/Pfeile navigieren weiter; Kind-Element- und
  Attributnamen werden aus dem Dokument vorgeschlagen.
- **Dokumentiertes XPath-Teilset:** absolute/relative Pfade, `//`, `*`,
  `[n]`, `[@attr]`, `[@attr='wert']`, `@attr`, `text()` — alles andere
  meldet die Leiste verständlich als nicht unterstützt (README).
- **Eigener Index mit Quell-Offsets:** ein SAX-artiger Ein-Pass-Scanner
  arbeitet direkt auf UTF-16-Code-Units (Foundations XPath liefert keine
  Textpositionen; byteorientierte Zeilen-/Spaltenangaben wären bei
  Umlauten/Emoji falsch). Der Index entsteht asynchron im Hintergrund und
  wird bei Dokumentänderungen debounced erneuert; bei kaputtem XML bleibt
  der letzte gültige Index aktiv und der Fehler erscheint dezent in der
  Leiste. Neuer Selbsttest `xpath` (Panel-Öffnen + echter Editor-Sprung).

## [v1.23.0] — 2026-07-17

### Hinzugefügt (Wunschpaket Juli 2026, Etappe 4 — 4D-Unterstützung)

- **4D-Methoden (.4dm) mit Syntax-Highlighting:** ein eigener, leichter
  Tokenizer über CodeEditSourceEditors `HighlightProviding`-Protokoll —
  bewusst keine neue tree-sitter-Grammatik (Bundle wächst nur um ~24 KB).
  Erkannt werden Kommentare (`//`, `/* */`), Strings, Zahlen,
  Schlüsselwörter, mehrwortige englische Befehle und Konstanten
  (case-tolerant, Longest-Prefix, inkl. `:C…`/`:K…`-Suffixe), `$lokale`
  Variablen und `$1`-Parameter, `<>interprozess`, Prozessvariablen,
  `[Tabellen]` samt Feldern, Methodenaufrufe und Klassensyntax.
- **Befehls-/Konstantenlisten** (1270 Befehle, 2306 Konstanten) werden als
  eigene, generierte Datenstruktur aus der lokalen 4D-Dokumentation
  abgeleitet (`tools/generate-4d-symbols.py`) — reine Namenslisten, keine
  Doku-Inhalte.
- **4D-Farbthemes hell/dunkel** pro Dokument: Zeigt der Editor eine
  .4dm-Datei, gelten eigene statische Themes nach öffentlich gebündelten
  Referenzwerten (nur Vordergrundfarben und Bold/Italic; Underline kennt
  das CESE-Attributmodell nicht —
  dokumentierter Verzicht, ebenso errors/plug_ins). Ein kleiner
  `EditorTheme`-Patch in `build.sh` entkoppelt dafür drei ungenutzte
  Farb-Slots; alle bestehenden Sprachen sehen exakt unverändert aus
  (Standard-Themes belegen die Slots mit den bisherigen Sammelfarben).
- **Endungs-Mapping:** `.4DProject`/`.4DForm` → JSON-Grammatik,
  `.4DCatalog`/`.4DSettings` → XML-Pfad (HTML-Grammatik); Footer zeigt
  passende Format-Labels. Neuer Selbsttest `highlight4d` beobachtet die
  echten 4D-Vordergrundfarben im gepackten Bundle — hell und dunkel.

## [v1.22.0] — 2026-07-17

### Hinzugefügt (Wunschpaket Juli 2026, Etappe 3 — Spracherkennung)

- **Inhaltsbasierte Spracherkennung für ungespeicherte Tabs:** Tabs ohne
  Dateiendung erhalten ihr Syntax-Highlighting jetzt aus dem Inhalt —
  konservativ und nur bei hoher Konfidenz (JSON, XML, HTML, Markdown, CSS,
  JavaScript), zusätzlich Shebang-/Modeline-Skripte über die bislang
  ungenutzte Editor-Erkennung. Nach einer Block-Einfügung (Paste) wird
  sofort analysiert, beim Tippen erst nach 0,8 s Ruhe und nur bei
  substanzieller Änderung; analysiert werden höchstens die ersten ~64 KB,
  immer im Hintergrund. Eine einmal gesetzte Erkennung flackert nicht
  (Wechsel nur bei starker Gegenevidenz). Nach dem Speichern gewinnt wie
  bisher die Dateiendung.
- **Manueller Sprachumschalter im Footer:** Der Format-Chip ist jetzt ein
  Menü. Die manuelle Wahl gewinnt immer (vor Endung und Erkennung) und
  beendet die Automatik für den Tab; „Automatisch“ schaltet sie wieder ein.
- Gespeicherte Dateien ohne Endung (z. B. Skripte) erkennen ihre Sprache
  jetzt ebenfalls per Shebang/Modeline.

## [v1.21.0] — 2026-07-17

### Hinzugefügt (Wunschpaket Juli 2026, Etappe 2 — Ansichten & Vorschau)

- **Ansichts-Umschalter Text/Vorschau/Hex:** Bietet eine Datei mehrere
  Ansichten, erscheint über dem Editorbereich ein Umschalter; zusätzlich
  gibt es Menüpunkte im „Darstellung“-Menü (⌃⌘1/2/3). Damit ist der
  vorhandene Hex-Modus für jede gespeicherte Datei manuell erreichbar.
  Die manuelle Wahl gilt pro Tab.
- **Read-only-Bildvorschau** für PNG, JPEG, GIF, HEIC, TIFF und WebP über
  ImageIO — große Bilder werden direkt auf Vorschaugröße dekodiert
  (Downsampling, nie das Vollbild im Speicher); die Kopfzeile zeigt echte
  Pixelmaße und Dateigröße. Bild- und PDF-Dateien öffnen standardmäßig in
  der Vorschau statt im Hex-Modus.
- **Read-only-PDF-Vorschau** über PDFKit mit Blättern und Zoom.
- **SVG** öffnet standardmäßig als gerenderte Vorschau; „Text“ zeigt den
  Quelltext im normalen Editor mit XML-Highlighting, Hex bleibt wählbar.
- Öffnet man einen Text-Tab mit ungespeicherten Änderungen im Hex-Modus,
  weist eine Hinweiszeile darauf hin, dass Hex den Plattenstand zeigt.
  Nach einem Hex-Schreibvorgang gleicht Fastra offene Text-Tabs derselben
  Datei über die vorhandene Extern-Änderungs-Erkennung ab.
- Hex-Bearbeitung bleibt unverändert Opt-in (Bestätigung, Änderungsvorschau,
  zweite Bestätigung); der veraltete Kommentar „Bearbeitung ist bewusst
  deaktiviert“ wurde korrigiert. Neuer Selbsttest `previewrender` beobachtet
  das echte Rendering (Pixelfarbe der Bildvorschau, Umschalter-Wirkung,
  PDF-Seite im PDFKit-Dokument).

## [v1.20.0] — 2026-07-17

### Hinzugefügt (Wunschpaket Juli 2026, Etappe 1 — UX-Verbesserungen)

- **⌘N im Willkommenszustand:** Zeigt das aktive (und einzige) Fenster nur den
  Willkommen-Tab, legt ⌘N jetzt wie ⌘T einen neuen Tab im selben Fenster an,
  statt ein zweites, fast identisches Fenster zu stapeln. In allen anderen
  Zuständen bleibt ⌘N unverändert das Fenster-Kommando. Neuer Selbsttest
  `welcomenew`; der `newwindow`-Selbsttest startet dafür aus einem normalen
  Editor-Zustand.
- **Elternordner beim Einzeldatei-Öffnen:** Öffnet man eine einzelne Datei
  (Menü, Doppelklick, Drag) und im Fenster ist kein Ordner geladen, erscheint
  der unmittelbare Elternordner der Datei als Projekt in der Seitenleiste.
  Der Editor-Fokus bleibt auf der Datei; bereits offene fremde Tabs bleiben
  bestehen. Ist schon ein Ordner offen, ändert sich nichts.
- **Standard-Speicherort:** Der „Sichern unter…“-Dialog schlägt als Zielordner
  den in der Seitenleiste markierten Ordner vor, sonst den Projektordner,
  sonst gilt das Systemverhalten. Ordner lassen sich dafür jetzt in der
  Seitenleiste per Klick markieren (Klick auf eine Datei hebt die Markierung
  auf).
- **Leere Ordner ohne Aufklapp-Chevron:** Ordner ohne sichtbaren Inhalt
  (gleiche Filterregeln wie beim Aufklappen) zeigen nur das Ordnersymbol und
  bleiben selektierbar. Die Leer-Prüfung läuft asynchron im Hintergrund und
  blockiert auch auf langsamen Volumes nichts.
- **Sichtbarer Ordnerwechsel nach Schließen:** Werden alle zum geöffneten
  Ordner gehörenden Tabs geschlossen und alle verbliebenen Dateien liegen
  unter einem anderen Ordner, wechselt die Seitenleiste auf diesen Ordner —
  nur ohne aktive Such-/Ersetzungsvorschau, nie wenn dabei ein Tab schließen
  müsste, und immer mit kurzem, nicht-modalem Hinweis in der Seitenleiste.

### Behoben

- Erscheint die Projekt-Seitenleiste programmatisch (neu: Elternordner-Öffnen),
  liefen ihre Git-Statusabfragen bisher mitten im SwiftUI-Layout-Pass. Der
  allererste Git-Verfügbarkeitscheck spinnt dabei den RunLoop (`xcode-select`
  mit `waitUntilExit`) — unter Last stürzte die App mit SIGSEGV ab. Die
  Abfragen starten jetzt erst im nächsten Main-Loop-Durchlauf.
- Der `gitactions`-Selbsttest löste Aktionen teils in dem kurzen Fenster aus,
  in dem der exklusive Git-Koordinator-Slot der Vorgänger-Aktion noch belegt
  war — die Aktion verpuffte still (in der echten UI ist der Menüpunkt dann
  deaktiviert). Der Test wartet jetzt wie ein Nutzer auf das aktive Menü.

## [v1.19.2] — 2026-07-17

### Behoben

- Neue Dokumentfenster über ⌘N übernehmen jetzt zuverlässig die Größe des
  zuletzt benutzten Dokumentfensters. SwiftUI setzte den zuvor übernommenen
  AppKit-Rahmen beim ersten Layout noch auf seine knappe Inhaltsgröße zurück;
  Fastra stellt den gewünschten Rahmen nach diesem einmaligen Layout-Schritt
  wieder her. Die technische Mindestgröße bleibt unverändert, damit Fenster
  weiterhin bewusst sehr klein gezogen werden können. Suchdialoge und
  Markdown-Vorschaufenster dienen nicht versehentlich als Größenvorlage.
- Der echte `newwindow`-Selbsttest setzt das Ausgangsfenster auf eine markante
  Größe und vergleicht nach ⌘N den tatsächlich sichtbaren `NSWindow`-Rahmen.

## [v1.19.1] — 2026-07-17

### Behoben

- SwiftUI baute das App-Menü kurz nach dem Start erneut auf und entfernte dabei
  den bereits eingefügten Sparkle-Eintrag. Fastra synchronisiert „Nach Updates
  suchen …“ jetzt nach dem Menüaufbau, bei Menüänderungen und beim Aktivieren der
  App idempotent neu. Der gepackte Selbsttest wartet gezielt bis nach diesem
  späten Wiederaufbau; ein Unit-Test schützt zusätzlich vor doppelten Einträgen.

## [v1.19.0] — 2026-07-17

### Hinzugefügt

- **Signierte Updates direkt in Fastra:** Der neue Menüpunkt „Nach Updates
  suchen …“ prüft einen signierten Appcast, lädt das notarisiert veröffentlichte
  DMG und installiert erst nach ausdrücklicher Zustimmung. Version 1.19.1
  ersetzt 1.19.0 als einmalig manuell zu installierenden Bootstrap, weil dort
  der sichtbare Menüpunkt den späten SwiftUI-Menüaufbau noch nicht überstand.

### Datenschutz und Sicherheit

- Sparkle 2.9.4 ist exakt gepinnt. App, DMG und Sparkles innere Helfer werden
  mit Developer ID signiert und von Apple notarisiert; Update-Archiv und Feed
  erhalten zusätzlich eine eigene Ed25519-Signatur. Signierte Feeds und die
  Prüfung vor dem Entpacken sind verpflichtend, Delta-Updates deaktiviert.
- Automatische Prüfungen senden kein Hardware- oder Systemprofil. Fastra
  kontaktiert nur den dokumentierten GitHub-Pages-Feed; die Installation bleibt
  immer zustimmungspflichtig.

### Qualitätssicherung

- Build, lokaler Installationspfad und Release verwenden eine gemeinsame,
  explizite Signierreihenfolge von eingebetteten Mach-O-Dateien über Sparkles
  Autoupdate und Updater bis zum äußeren App-Bundle. Der neue Selbsttest
  `updates` prüft den echten Menüpunkt und alle sicherheitsrelevanten Plist-Werte
  im gepackten Bundle.

## [v1.18.1] — 2026-07-16

### Behoben

- Der Splitter zwischen Dokumentinhalt und Markdown-Vorschau ließ sich nur
  begrenzt bewegen: Die Vorschau war auf 760 Punkte gedeckelt, weshalb der
  Dokumentinhalt in einem breiten Fenster nie schmal gezogen werden konnte —
  obwohl dasselbe schmale Layout beim Verkleinern des Fensters entstand. Die
  Vorschau darf jetzt so breit werden, wie das Fenster es zulässt; dem
  Dokumentinhalt bleiben mindestens 240 Punkte. Die gewünschte Breite bleibt
  beim Verkleinern des Fensters erhalten und kehrt beim Aufziehen zurück.
- Die Rückfrage zum automatischen Fetch sagte zu, dass „weder Dateien noch der
  aktuelle Branch“ geändert werden. `git fetch` schreibt aber sehr wohl in den
  `.git`-Ordner: Remote-Tracking-Refs, `FETCH_HEAD` und neue Objekte. Der Text
  sichert jetzt genau das zu, was tatsächlich gilt — Projektdateien und aktueller
  Branch bleiben unverändert.

## [v1.18.0] — 2026-07-16

### Hinzugefügt

- **Koordinierter Git-Status und Auto-Fetch:** Status, Branches und Graph werden
  als zusammengehöriger Repository-Snapshot geladen. Fastra koordiniert
  kollidierende Befehle über Fenster und verknüpfte Worktrees hinweg. Fetch kann
  manuell oder bei aktiver App zeitgesteuert laufen; letzter Erfolg und Fehler
  bleiben in der Seitenleiste sichtbar.
- **Sicherer Pull:** Rebase, Merge und nur Fast-Forward sind ausdrückliche
  Strategien. Vor dem Pull prüft Fastra Upstream, Arbeitsbaum, Konflikte und
  laufende Merge-/Rebase-/Cherry-pick-/Revert-Vorgänge, fragt bei lokalen
  Änderungen nach und validiert den Zustand unmittelbar vor dem Befehl erneut.
- **Reduzierter Side-by-side-Git-Diff:** Text-Patches erscheinen auf Wunsch in
  einer gemeinsamen, synchron ausgerichteten Zeilenliste mit Intra-Zeilen-
  Hervorhebung, Faltungen, Hunk-Navigation über ⌥⌘[ und ⌥⌘] sowie einer
  Übersichtsleiste. Root-, Index-, Arbeitsbaum-, Commit- und Datei-Diffs nutzen
  jeweils eine typisierte Vergleichsbasis.
- **Konflikthilfe im normalen Editor:** Normale und diff3-Marker lassen sich
  blockweise ansteuern; oberer, unterer oder beide Blöcke werden über die native
  Editor-Mutation übernommen und bleiben mit Befehl-Z rückgängig. Binäre, nicht
  sicher dekodierbare und nur abschnittsweise geladene Dateien zeigen stattdessen
  eine klare Grenze. Merge, Rebase, Cherry-pick und Revert lassen sich nach
  erneuter Prüfung fortsetzen oder abbrechen; Rebase unterstützt zusätzlich Skip.
- **Kuratierte Git-Aktionen:** Neuer Branch, Stash mit oder ohne unversionierte
  Dateien, Stash Pop, Cherry-pick und Revert ergänzen die vorhandenen Aktionen.
  Force Push ist ausschließlich mit einem exakten `--force-with-lease`-Ziel und
  eigener Bestätigung verfügbar. Git-Identität kann repository-lokal oder nach
  einer zweiten Bestätigung global als zusammengehöriges Name/E-Mail-Paar
  konfiguriert werden.
- **Nativer Terminalaufruf:** „Terminal im aktuellen Ordner …“ übergibt die
  Projekt- beziehungsweise Dateiverzeichnis-URL direkt an Terminal.app, ohne
  Shell- oder AppleScript-Konstruktion.

### Geändert

- Git-Status verwendet `git status --porcelain=v2 --branch -z`; Status-, Graph-
  und Diff-Protokolle behandeln NUL-getrennte rohe Pfade verlustfrei. Nicht als
  UTF-8 adressierbare Pfade bleiben sichtbar, sperren aber gezielt nur die nicht
  verlustfrei mögliche Einzeldateiaktion.
- HEAD im Graphen folgt ausschließlich der exakten Status-OID und bleibt auch
  bei Detached HEAD und Merge-Commits eindeutig. Graph-Dateien und Metadaten
  werden bytebasiert aus einem begrenzten `git log -z`-Protokoll gelesen.
- Ahead/Behind erklärt, mit welchem Remote-Tracking-Stand verglichen wird. Die
  Git-Einstellungen steuern Fetch-Intervall, Aktivierungs-Fetch, Remote-Auswahl,
  Prune und Pull-Strategie, ohne Git-Konfiguration still zu verändern.
- Git-Aktionen teilen einen app-weiten Busy-Zustand; Menüs, Konfliktleiste und
  Graph-Kontextaktionen besitzen lokalisierte Hilfetexte und passende
  Accessibility-Beschriftungen beziehungsweise -Hinweise.

### Sicherheit

- Große Textdateien behalten ihr erkanntes Encoding und ihre ursprüngliche BOM
  bis in die abschnittsweise Ansicht. UTF-8-Skalare sowie UTF-16-Codeunits und
  Surrogatpaare werden an 256-KiB-Grenzen nicht mehr getrennt; jede Seite wird
  streng und ohne erfundene Ersatzzeichen dekodiert. Auch eine ausdrückliche
  Encoding-Wahl umgeht die read-only-Grenze für Dateien über 32 MiB nicht.
- BOM-loses UTF-16 wird nicht mehr aus Nullbyte-Parität erraten, weil dieselben
  Bytes ebenso 16-Bit-PCM-/UInt16-Binärdaten sein können. Solche Dateien öffnen
  automatisch fail-closed als Hex; bekanntes BOM-loses UTF-16 bleibt über die
  ausdrückliche Aktion „Neu öffnen mit Encoding“ verfügbar.
- Git-Prozesse laufen ohne Shell, ohne interaktive Credential-/Askpass-Abfrage,
  mit begrenzter Ausgabe und Zeitlimit. Bei Abbruch oder Timeout werden auch
  von Git gestartete Hooks und Helper derselben Prozessgruppe beendet. Eine
  eigene priorisierte Deadline-Queue hält diese Fristen auch unter hoher
  paralleler Last zuverlässig ein.
- „Als gelöst markieren“ schreibt nicht über `git add` aus einem möglicherweise
  veralteten Arbeitsbaum. Fastra prüft gespeicherte Bytes, Attribute,
  Konvertierungskonfiguration, Indexstufen und HEAD mehrfach, erzeugt den Blob
  mit den für den Pfad gültigen Git-Filtern und setzt genau einen Stage-0-Eintrag,
  während Git selbst Index- und Ref-Locks hält. Die Aktion commitet oder pusht
  nicht.
- Vor jeder Textauflösung fragt Fastra die pfadspezifischen Attribute mit
  `git check-attr -z` ab. Von Git durch `binary`, `-text`, `-diff` oder den
  binären Merge-Treiber klassifizierte Konflikte bleiben auch bei reinem
  UTF-8-Arbeitsbauminhalt im Terminalpfad; dieselbe Prüfung sperrt den finalen
  Stage-0-Pfad erneut.
- Identitätsabhängige Commits und Identitätsschreibvorgänge teilen eine
  app-weite Schranke. Include- und `includeIf`-Werte werden bei Reads beachtet;
  Teilfehler beim paarweisen Schreiben rollen auf den vorherigen Stand zurück.
- Push mit Lease bindet Quell-OID, Remote, Ziel-Ref und erwartete entfernte OID
  vor der Bestätigung fest. Ein nacktes `--force` wird nicht angeboten.

### Qualitätssicherung

- Neue Pure-, Prozess- und Repository-Integrationstests decken bytebasierte
  Pfade, Status/Graph/Diff, Koordination, Fetch/Pull, Konfliktmarker, Undo,
  Git-Locks, Filter und Encodings, laufende Operationen, Zusatzaktionen,
  Force-with-Lease, Identity-Includes und Abbruch-/Timeout-Races ab. Reale Git-
  Tests verwenden ausschließlich temporäre Repositories und lokale Bare-Remotes.
- Lokalisierungs-Audit und Tests erfassen zusätzlich dynamische Git-Aktions-
  und Erfolgstexte. Die getrennte visuelle Abnahme in Deutsch und Englisch,
  Light, Dark und erhöhtem Systemkontrast prüfte Tastatur, Tooltips, den von
  VoiceOver genutzten Accessibility-Baum und den echten Editor-Delegate.
- Verifizierter Abschlusslauf: 969 Swift-Tests in 28 Suiten, Lokalisierungs-
  Audit, Debug-Build, portable App samt gepacktem Lokalisierungs-Selbsttest und
  26 In-App-Selbsttests bestanden jeweils mit Exit 0. Release-Build, Signatur,
  Notarisierung und Veröffentlichung waren nicht Teil dieses Laufs.

## [v1.17.3] — 2026-07-15

### Behoben

- Eine frische Installation startet nicht mehr mit dem automatisch erzeugten
  Musterdokument `contacts.md`, das wie eine unbekannte fremde Datei wirken
  konnte, sondern immer mit dem erklärenden Willkommensbildschirm ohne
  vorbelegte Such- oder Ersetzungsdaten.
- Das DMG-Fenster berücksichtigt den höheren Finder-Chrome aktueller
  macOS-Versionen und zeigt seinen Hintergrund bis zur unteren Anleitung
  vollständig statt abgeschnitten.

### Geändert

- Der reproduzierbar erzeugte DMG-Hintergrund verwendet für den Programmtitel
  Sora SemiBold und beschreibt Fastra als „Native macOS text editor“.

## [v1.17.2] — 2026-07-15

### Behoben

- Neue Dokumentfenster über ⌘N übernehmen weiterhin ausreichend große
  Vorderfenster, starten nach kleinen oder fehlerhaft restaurierten Frames aber
  mindestens in der normalen Größe 1100 × 720 statt in der knappen technischen
  Mindestgröße.

## [v1.17.1] — 2026-07-15

### Behoben

- Notarisierte Installationen und Releases prüfen das lokale notarytool-Profil
  jetzt vor dem teuren Build. Auf einem neuen Mac führt ein interaktiver,
  clone-lokaler Bootstrap durch die Keychain-Einrichtung, ohne Credentials,
  Apple-ID oder internen Profilnamen ins öffentliche Repository zu schreiben.
  Nichtinteraktive Läufe brechen früh mit einer sicheren Einrichtungsanleitung
  ab, statt erst beim Upload nach dem Build zu scheitern.

## [v1.17.0] — 2026-07-15

### Hinzugefügt

- Die lokale Markdown-Vorschau zeigt relative Rasterbilder aus dem Ordner der
  geöffneten Markdown-Datei, TeX-Formeln in `$…$` und `$$…$$`, Mermaid-Diagramme
  aus `mermaid`-Code-Blöcken sowie Syntaxhervorhebung in übrigen Code-Blöcken.
- KaTeX, Mermaid und highlight.js werden mit ihren Lizenzen im App-Bundle
  mitgeliefert. Die Vorschau benötigt dafür weder ein CDN noch eine andere
  Netzverbindung.

### Geändert

- Die Suchdialog-Screenshots in beiden READMEs erscheinen mit 84,2 Prozent der
  Dokumentfensterbreite. Damit entspricht ihre Darstellung wieder dem realen
  Fensterbreitenverhältnis von 640 zu 760 Punkten.
- Release- und Installationsskript können den lokalen Notary-Profilnamen aus
  `fastra.notaryProfile` in der nicht veröffentlichten `.git/config` lesen;
  eine explizite `NOTARY_PROFILE`-Umgebungsvariable hat weiterhin Vorrang.

### Sicherheit

- Ein internes URL-Schema liefert ausschließlich freigegebene Render-Ressourcen
  und lokale Rasterbilder bis 32 MiB. Remote-Bilder, freie Dateipfade und SVG-
  Ressourcen bleiben gesperrt; eine Content Security Policy unterbindet
  Netz-Subressourcen, Frames und Medien.
- Mermaid läuft im strikten Sicherheitsmodus ohne HTML-Beschriftungen; KaTeX
  rendert ohne vertrauenswürdige Befehle als natives MathML.

### Qualitätssicherung

- Zehn Markdown-Unit-Tests sichern GFM, Bildpfade, Netzsperre, Formelsemantik,
  Code-Ausnahmen, CSP, Bibliotheken und Mermaid-Verdrahtung. Alle 784 Swift-Tests
  sind erfolgreich.
- Der neue In-App-Selbsttest `markdown` beobachtet im echten WebKit-DOM ein
  dekodiertes lokales Bild, KaTeX-MathML, Mermaid-SVG und hervorgehobenen Code.
  Die Portabilitätsprüfung kontrolliert zusätzlich die Render-Bibliotheken im
  gepackten Ressourcenbundle.

## [v1.16.17] — 2026-07-15

### Behoben

- Ein mit ⌘N geöffnetes leeres Dokumentfenster erhält jetzt zuverlässig
  den Tastaturfokus und einen gültigen Einfügepunkt. Text kann dadurch sofort
  getippt oder aus der Zwischenablage eingefügt werden.

### Qualitätssicherung

- Der Mehrfenster-Selbsttest prüft nach einem echten ⌘N das neue Key-Window,
  dessen reale Editor-TextView als First Responder und den Einfügepunkt am
  Dokumentanfang.

## [v1.16.16] — 2026-07-15

### Behoben

- Return im Suchfeld aktiviert den ersten Treffer, ohne den Tastaturfokus an
  den verdeckten Dokumenteditor abzugeben. Das Suchfenster bleibt aktiv; Pfeil
  hoch/runter navigiert durch die Treffer und Return springt zum nächsten.
  Suchsprünge scrollen und selektieren weiterhin im zugehörigen Dokument,
  können dort aber keine nachfolgenden Tastatureingaben mehr auslösen.

### Qualitätssicherung

- Der `navmatch`-Selbsttest prüft den echten Return-Pfad vom Suchfeld zur
  Trefferliste, einen zweiten Return zur Weiternavigation, den unveränderten
  Dokumentinhalt und den beim Suchfenster verbleibenden Tastaturfokus.

## [v1.16.15] — 2026-07-14

### Behoben

- Trefferklicks und Sprungbefehle aus einer Suchmaske wirken bei mehreren
  Dokumentfenstern nur noch auf den zugehörigen Editor. Eigene Suchdialoge je
  Fenster können dadurch gleichzeitig offen bleiben, ohne Auswahl, Fokus oder
  Scrollposition eines anderen Dokuments zu verändern.

### Qualitätssicherung

- Ein neuer In-App-Selbsttest öffnet zwei Dokumentfenster mit je eigener
  Suchmaske und prüft die tatsächliche Selektion, sichtbare Zielzeile und den
  unveränderten Editor des anderen Fensters.

## [v1.16.14] — 2026-07-14

### Behoben

- Der Release-Workflow signiert ausführbare Mach-O-Ressourcen in SwiftPM-Bundles
  nun explizit mit Developer ID, Secure Timestamp und Hardened Runtime. Dadurch
  akzeptiert Apples Notarisierung auch das gebündelte `rg` und seine PCRE2-Dylib.

## [v1.16.13] — 2026-07-14

### Hinzugefügt

- Ein GitHub-Actions-Workflow führt bei Änderungen an `main` und bei Pull
  Requests die vollständigen Swift-Tests sowie die Lokalisierungsprüfung aus.

### Geändert

- Der Programmname erscheint auf der Willkommen-Seite, links oben in der App
  und im Über-Dialog einheitlich in Sora SemiBold mit einem kleinen
  hochgestellten Sternchen. Die Schrift wird samt SIL-OFL-Lizenz gebündelt;
  alle übrigen UI-Texte bleiben in der macOS-Systemschrift.

## [v1.16.12] — 2026-07-14

### Geändert

- Die Willkommen-Seite zeigt unter dem Programmnamen jetzt dezent die
  Versionsnummer und das zugehörige ISO-Datum. Der lateinische Wahlspruch und
  die bisherige Texteditor-Beschreibung entfallen dort.

## [v1.16.11] — 2026-07-14

### Hinzugefügt

- Der Root-Aufruf `./install.sh` startet jetzt denselben vollständigen
  Release-, Notarisierungs- und Installationsablauf wie `app/install.sh`.
  `NOTARY_PROFILE` und Optionen wie `--no-notarize` werden unverändert
  durchgereicht.

## [v1.16.10] — 2026-07-14

### Geändert

- Der „Über Fastra"-Dialog folgt jetzt der Anordnung des Favenio-Dialogs: Der
  lateinische Wahlspruch steht — mit deutscher Übersetzung nach Favenio-Muster
  („mit größter Leichtigkeit zu den Sternen") — direkt unter der Version und
  oberhalb der Tagline; die Abstände sind kompakter.

## [v1.16.9] — 2026-07-14

### Hinzugefügt

- Auf das Fastra-Fenster oder App-Symbol gezogene Ordner werden als Projekt
  geladen. Ist kein Dokumentfenster offen, erzeugen Datei- und Ordner-Öffnen
  automatisch ein neues Fenster.

### Geändert

- Beim Öffnen eines Projekts schließt Fastra saubere Datei-Tabs außerhalb des
  neuen Ordners. Ungesicherte Tabs, unbenannte Notizzettel und Dateien aus dem
  neuen Ordner samt Unterordnern bleiben erhalten.
- Die Willkommen-Seite zeigt abhängig von Fensterhöhe und UI-Skalierung nur
  vollständig passende Einträge der zuletzt benutzten Projekte.

### Behoben

- Dateinamen und Pfade der Änderungen-Ansicht nutzen den Platz bis kurz vor
  dem weiter rechts stehenden Git-Status. Hover-Aktionen überlagern den Text
  erst bei Bedarf, statt dauerhaft unsichtbare Breite zu reservieren.
- Der Seitenleisten-Hintergrund endet im Inhalt und im Fenster-Chrome exakt an
  der Splitterlinie; rechts davon beginnt ohne hellen beziehungsweise dunklen
  Überstand die Editorfläche.
- Der Markenname auf der Willkommen-Seite wird bei kleinen Fenstern und großer
  UI-Skalierung nicht mehr über den oberen Fensterrand hinausgeschoben.

### Qualitätssicherung

- Vier neue Tests sichern Ordner-Drops, Projektwechsel über Verzeichnisgrenzen
  und die höhenabhängige Willkommen-Liste. Alle 776 Swift-Tests sind erfolgreich.

## [v1.16.8] — 2026-07-14

### Behoben

- Die Änderungen-Ansicht gibt dem wichtigen Dateinamen jetzt Vorrang vor dem
  ergänzenden Ordnerpfad. Bei wenig Platz wird zuerst der Pfad an seinem Anfang
  gekürzt; nur wenn nötig endet der Dateiname kurz vor dem Git-Status mit einer
  Ellipse, statt bereits in seiner Mitte abgeschnitten zu werden.

## [v1.16.7] — 2026-07-14

### Behoben

- Die nativen macOS-Ampelknöpfe werden vertikal an Fastras tatsächlich
  sichtbarer, per UI-Zoom skalierter Titelleiste ausgerichtet. Bei vergrößerter
  Oberfläche kleben sie nicht mehr optisch am oberen Fensterrand; der Abstand
  zum Programmnamen entspricht dadurch dem übrigen Fenster-Chrome.

### Qualitätssicherung

- Ein neuer Geometrietest sichert die Ampelposition bei normaler und skalierter
  Titelleistenhöhe. Alle 772 Swift-Tests sind erfolgreich.

## [v1.16.6] — 2026-07-13

### Geändert

- Haupt- und zusätzliche Dokumentfenster verwenden dieselbe Startgröße und
  eine bedienbare Mindestgröße von 760 × 400 Punkten.
- Der Schalter für die linke Seitenleiste ist kompakter; der Markenblock sitzt
  höher und besitzt keine Trennlinie mehr zur Titelleiste.

### Behoben

- ⌘N übernimmt keine unbedienbar kleine Fenstergröße mehr.
- Bei schmalen Fenstern bleibt die linke Seitenleiste vollständig sichtbar.
  Der komprimierbare Hauptbereich schiebt sie nicht mehr aus dem linken
  Fensterrand; Programmname und Tab-Leiste bleiben erreichbar.

### Qualitätssicherung

- Zwei neue Tests sichern Mindestgröße, Kaskadenversatz und die Übernahme
  ausreichend großer Vorderfenster. Alle 771 Swift-Tests sind erfolgreich.

## [v1.16.5] — 2026-07-13

### Behoben

- Zusammenlaufende Graph-Lanes bleiben bis zum gemeinsamen Commit vollständig
  sichtbar; die Neben-Lane endet nicht mehr eine Zeile vorher im Nichts.
- Seitlich wechselnde Graph-Linien treffen und verlassen Commit-Knoten an der
  passenden linken beziehungsweise rechten Kante statt am oberen oder unteren
  Rand.

### Qualitätssicherung

- Der Merge-Regressionstest prüft nun beide eingehenden Lanes direkt am
  gemeinsamen Commit. Alle 769 Swift-Tests und der App-Build sind erfolgreich.

## [v1.16.4] — 2026-07-13

### Behoben

- Bei Merge-Historien bleibt die blaue HEAD-Lane auch dann bis zur gemeinsamen
  Vorgeschichte erhalten, wenn `git log` den Nebenast zuerst ausgibt. Die
  Neben-Lane mündet am gemeinsamen Vorfahren ein, statt dessen Farbe bis zum
  Root-Commit zu übernehmen.

### Qualitätssicherung

- Ein neuer Graph-Regressionstest bildet die beobachtete Topo-Reihenfolge nach.
  Alle 769 Swift-Tests und der App-Build sind erfolgreich.

## [v1.16.3] — 2026-07-13

### Geändert

- Die Seitenleiste ist mindestens 180 Punkte breit. „Fastra“ bleibt immer
  vollständig sichtbar; bei wenig Platz wird zuerst das Datum vollständig
  ausgeblendet und erst danach darf die Version gekürzt werden.

### Behoben

- Jeder neu erzeugte Editor synchronisiert nach seinem ersten Auto-Layout die
  tatsächliche Minimap-Breite mit dem rechten Text-Inset. Zeilen umbrechen
  dadurch sofort vor der Minimap und nicht erst nach einem manuellen Resize.
- Alte gespeicherte Seitenleistenbreiten unterhalb des neuen Minimums werden
  beim Anzeigen normalisiert, sodass der erste Splitter-Drag nicht springt.

### Qualitätssicherung

- Drei neue Minimap-Tests prüfen die Inset-Regel sowie einen echten
  CodeEditSourceEditor-Controller mit sichtbarer Minimap. Alle 768 Swift-Tests
  sind erfolgreich.

## [v1.16.2] — 2026-07-13

### Geändert

- Aufgeklappte Graph-Commits zeigen neben dem vollständigen Dateinamen den
  Autor statt des Verzeichnispfads. Der Dateiname erhält dabei Vorrang vor
  nachrangigen Metadaten.
- Die Symbole des Seitenleisten-Umschalters sind rund 20 Prozent kleiner; die
  gesamte Segmentfläche reagiert nun auf Klicks.

### Behoben

- Die blaue Graph-Lane ist fest für den ausgecheckten Branch reserviert. Auch
  wenn `git log --all` einen neueren Neben-Branch zuerst liefert, bleibt die
  darunterliegende `main`- beziehungsweise HEAD-Historie wie in VS Codium blau.

### Qualitätssicherung

- Ein neuer Lane-Test bildet einen Neben-Branch oberhalb von HEAD nach. Alle
  765 Swift-Tests sind erfolgreich.

## [v1.16.1] — 2026-07-13

### Geändert

- Der Seitenleisten-Umschalter verwendet kompakte Symbole für Dateien,
  Änderungen und Graph. Der Markenblock zeigt den Programmnamen etwas kleiner,
  Version und Datum dagegen besser lesbar.

### Behoben

- Der linke Splitter konsumiert seine Mausgeste nun in einer eigenen
  AppKit-Fläche und verschiebt beim Verbreitern der Seitenleiste nicht länger
  gleichzeitig das Hauptfenster.
- Kopieren aus der Markdown-Vorschau schreibt neben Klartext und HTML auch
  natives RTF in die Zwischenablage. Dadurch übernimmt Pages Überschriften,
  Listen und Hervorhebungen als formatierten Text.

### Qualitätssicherung

- Neue Regressionstests sichern die Trennung zwischen Splitter- und
  Fenster-Drag sowie die RTF-Repräsentation. Alle 764 Swift-Tests sind
  erfolgreich.

## [v1.16.0] — 2026-07-13

### Hinzugefügt

- Die linke Seitenliste und die integrierte Markdown-Vorschau lassen sich über
  direkte Schalter in der obersten Fensterzeile ein- und ausblenden. Der
  Seitenleistenkopf zeigt Fastra samt Version und Versionsdatum.
- Die Markdown-Vorschau erlaubt Textauswahl über mehrere Blöcke hinweg. Beim
  Kopieren landen Klartext und semantisches HTML gemeinsam in der Zwischenablage;
  Überschriften, Listen, Tabellen, Links und Hervorhebungen bleiben dadurch in
  Rich-Text-Zielen formatiert.

### Geändert

- Das Hauptfenster verwendet keinen sichtbaren nativen Titelbalken mehr. Tabs
  und Bereichsschalter sitzen direkt neben den macOS-Ampelknöpfen; der
  Fastra-/Versionsblock gehört allein zur Seitenleiste und der Editor beginnt
  ohne leere zweite Kopfzeile unmittelbar unter den Tabs.
- Fenster-Chrome, Tabs, Seitenleisten, Editor und Vorschau verwenden eine
  ruhige neutrale Hell-/Dunkelpalette mit blauem Akzent. Die frühere gelbe
  Markenfarbe wurde entfernt; aktive Tabs erscheinen als kompakte Pillen.
- Der lokale Markdown-Renderer stellt alle verwendeten GFM-Erweiterungen als
  HTML dar, speichert keine Website-Daten und lädt keine externen Bilder.

### Behoben

- Alle vertikalen Splitter messen Ziehbewegungen nun in globalen Koordinaten,
  behalten den Ausgangswert eines Drags und besitzen eine mittige 11-Punkt-
  Trefferfläche. Dadurch zappeln sie nicht mehr, lassen sich beidseitig leicht
  greifen und halten den Links-rechts-Cursor zuverlässig sichtbar.
- Die AppKit-Eigenschaften des eigenen Fenster-Chromes werden nur bei einer
  tatsächlichen Wertänderung gesetzt. Das verhindert einen AttributeGraph-
  Absturz beim Start beziehungsweise beim Wechsel des Erscheinungsbilds.

### Qualitätssicherung

- Drei neue Rich-Text-Tests sichern GFM-Tabellen, die zweifache Clipboard-
  Repräsentation und das Blockieren externer Bilder. Alle 762 Swift-Tests und
  der Lokalisierungs-Audit mit 225 verwendeten Schlüsseln sind erfolgreich.

## [v1.15.0] — 2026-07-13

### Hinzugefügt

- Die Vorlagenverwaltung speichert eigene Such- und Ersetzungsvorlagen und
  importiert oder exportiert sie als JSON. Aus einem Vorher-/Nachher-Beispiel
  lässt sich zudem ein Platzhalter-Muster ableiten.
- Markdown-Dokumente erhalten standardmäßig eine integrierte rechte Vorschau;
  sie folgt der Dokument-Skalierung und bietet eine getrennte Leseschriftwahl.
- Hex-Dateien bleiben zunächst schreibgeschützt. Ein bewusster Bearbeitungsmodus
  zeigt vor dem atomaren Speichern alle geänderten Bytes und verlangt eine
  Bestätigung.
- ⌘−, ⌘+ und ⌘0 skalieren die Oberfläche dauerhaft; die Varianten mit ⇧
  skalieren ausschließlich die Dokument-Schrift. JSON und XML lassen sich
  verlustarm formatieren.

### Verbessert

- Folder-Suchen verwenden das mitgelieferte ripgrep zur Dateiauflistung und
  behalten bei Fehlern den bisherigen Dateisystem-Fallback bei. Methodik und
  Messwerte stehen in `docs/ripgrep-benchmark.md`.
- XML wird beim Öffnen zentral erkannt, im Footer ausgewiesen und erhält die
  verfügbare strukturbezogene Syntaxhervorhebung. Live-Vorschau, Inline-Diff,
  dynamische Such-Tokenfarben und stabile persistente Splitter ergänzen die
  Suche und Vorschau.
- Einstellungen öffnen ausreichend groß, bleiben verkleinerbar und schließen
  mit ⌘W ausschließlich ihr eigenes Fenster.

### Qualitätssicherung

- Neue Tests sichern Vorlagen, Dateisuche, Hex-Änderungen, Dokumenttypen,
  Skalierungen, Splitter und Formatierung. 759 Swift-Tests sowie 24
  In-App-Selbsttests sind erfolgreich.

## [v1.14.5] — 2026-07-13

### Behoben

- Der Footer zeigt in geöffneten Dokumenten keinen Trefferstatus, solange
  noch kein Suchausdruck eingegeben wurde.

## [v1.14.4] — 2026-07-13

### Verbessert

- Das Fastra-App-Icon nutzt die verfügbare Icon-Fläche jetzt vollständig aus;
  der bisherige transparente Rand ließ es neben anderen Apps unnötig klein wirken.

## [v1.14.3] — 2026-07-13

### Geändert

- Jeder erfolgreiche `build.sh`-Lauf kopiert Fastra anschließend nach
  `/Applications/Fastra.app`; auch Debug-Builds sind damit sofort startbereit.

## [v1.14.2] — 2026-07-13

### Hinzugefügt

- `Fn`+← und `Fn`+→ (Home/End) springen im fokussierten Editor an den
  Anfang beziehungsweise das Ende der Datei. Mit ⇧ wird die Auswahl erweitert.

### Behoben

- Der Footer zeigt im Willkommen-Tab keinen irreführenden Trefferstatus mehr,
  bevor eine Suche überhaupt sinnvoll ist.

## [v1.14.1] — 2026-07-13

### Hinzugefügt

- Das Kontextmenü der Projekt-Dateiliste kann Dateien, Ordner und den
  Projektordner mit „Im Finder zeigen…“ direkt im Finder auswählen.

## [v1.14.0] — 2026-07-13

### Hinzugefügt

- Ein Doppelklick auf einen Commit im Git-Graph öffnet wieder dessen
  vollständigen Diff; der Einzelklick zum Auf- und Zuklappen der Dateiliste
  bleibt parallel erhalten.
- Ein Doppelklick auf eine Datei in der Git-Änderungen-Ansicht öffnet ihren
  abschnittsgenauen Diff. Bereitgestellte, offene und unversionierte Dateien
  werden dabei passend gegen Index, Working-Tree oder eine leere Datei verglichen.

### Verbessert

- Der vollständige Commit-Diff zeigt vor den einzelnen Patches eine kompakte
  Liste der betroffenen Dateinamen und Änderungszahlen.

### Qualitätssicherung

- Zwei neue Argumenttests sichern die Commit-Dateiliste und alle drei Arten
  von Datei-Diffs; 733 Unit-Tests und der Lokalisierungs-Audit sind erfolgreich.

## [v1.13.1] — 2026-07-13

### Behoben

- Zeilen in der Git-Änderungen-Ansicht behalten beim Einblenden ihrer
  Hover-Aktionen jetzt ihre Höhe und Textposition bei.

## [v1.13.0] — 2026-07-13

### Hinzugefügt

- Commits im Git-Graph lassen sich inline aufklappen. Die Dateiliste zeigt
  Pfad und Git-Status; ein Doppelklick öffnet ausschließlich den Diff dieser
  Datei aus dem gewählten Commit im Hauptbereich.
- Der Commit-Tooltip zeigt Autor, relatives und exaktes Datum, Betreff,
  Datei-/Einfügungs-/Löschungszahlen sowie den Kurz-Hash.

### Verbessert

- Der Graph folgt enger der VS-Code-/Codium-Darstellung: Hauptlane blau,
  Nebenäste orange, Merge-Knoten als Ring und kompaktere Kurven. Jede Zeile
  reserviert nur noch die tatsächlich belegten Lanes.
- Autor und Betreff stehen gemeinsam in einer Zeile; die separate Datumsspalte
  entfällt zugunsten eines längeren sichtbaren Commit-Texts.
- Auch Merge-Commits liefern ihre Dateiliste und Änderungszahlen relativ zum
  ersten Eltern-Commit.

### Qualitätssicherung

- Parser-Tests decken Zeitstempel, Dateistatus und Numstat-Zahlen ab; ein
  weiterer Test sichert den dateispezifischen Diff-Aufruf und die Merge-Option.
- 731 Unit-Tests, Lokalisierungs-Audit, App-Build und Graph-Screenshot sind
  erfolgreich.

## [v1.12.2] — 2026-07-13

### Behoben

- Fastra und die betroffenen Editor-Module suchen ihre SwiftPM-Ressourcen in
  einer gepackten App nun zuerst im standardkonformen Ressourcenordner.
  Zuvor kaschierte ein absoluter lokaler Build-Pfad den Verpackungsfehler auf
  dem Build-Mac; auf anderen Macs stürzte Fastra beim Start sofort ab.

### Qualitätssicherung

- Jeder Debug- und Release-Build blendet vor Abschluss alle lokalen
  SwiftPM-Build-Fallbacks aus und muss den fensterlosen Lokalisierungsstart
  bestehen. `install.sh` wiederholt dieselbe Prüfung mit der tatsächlich nach
  `/Applications` kopierten App und meldet erst danach Erfolg.

## [v1.12.1] — 2026-07-13

### Behoben

- Der Git-Graph begrenzt seinen Inhalt nun fest auf die Seitenleistenbreite.
  Lange Branch-Namen können beim Scrollen zu älteren Verzweigungen keine
  endlose SwiftUI-Layout-Neuberechnung mit stark wachsendem Speicherverbrauch
  mehr auslösen.

## [v1.12.0] — 2026-07-12

### Hinzugefügt

- **Vollständige englische Lokalisierung zusätzlich zu Deutsch:** Statische
  SwiftUI-Texte, dynamische Status-/Zählertexte, AppKit-Menüs und -Dialoge,
  Tooltips, Git-Rückmeldungen, Suchvorlagen, Regex-Lernhilfen, der
  Erststart-Demo-Inhalt und Finder-Metadaten folgen automatisch der
  macOS-Sprachreihenfolge.
- Der zentrale `L10n`-Zugriff lokalisiert auch Enum-Rohwerte und formatierte
  Meldungen, die SwiftUI nicht selbst extrahieren kann. Das Haupt-App-Bundle
  und das SwiftPM-Modulbundle erhalten beide ihre benötigten Tabellen.
- `localization-audit.sh` vergleicht alle statisch erkannten SwiftUI-Schlüssel
  mit 498 englischen Einträgen und prüft Format-Platzhalter. Drei Unit-Tests
  sichern dynamische Werte, alle Vorlagen und Regex-Hilfen; der fensterlose
  Selbsttest `localization` prüft die tatsächliche App-Verpackung. Ein echter
  englischer Suchfenster-Screenshot wurde visuell abgenommen.

### Verbessert

- Treffer-/Dateizähler verwenden nun auch im Englischen korrekte Singular-
  und Pluralformen.

## [v1.11.0] — 2026-07-12

### Hinzugefügt

- **Vollständige Side-by-side-Diff-Vorschau:** Vorher- und Nachher-Dokument
  werden zeilenweise synchron ausgerichtet; Einfügungen, Löschungen,
  Ersetzungen und unveränderte Kontextzeilen bleiben in zwei gleich breiten
  Panels nachvollziehbar. Mehrzeilige Ersetzungen sind abgedeckt, die Anzeige
  wird bei 5.000 Zeilen mit ehrlichem Gesamtzähler begrenzt.
- **Konfigurierbarer Extrahieren-Dialog:** Treffer lassen sich mit
  Zeilenumbruch, Komma, Semikolon, Tab oder eigenem Trennzeichen in ein neues
  Dokument oder die Zwischenablage schreiben. Optional stehen CSV-artiges
  Quoting, Deduplizierung und Transformation durch das Ersetzungsmuster bereit.
- **Vollständiger Projekt-Scope:** Pro Projekt persistente Datei-Sets können
  Ordner und Einzeldateien kombinieren. Eigene Dateitypfilter und
  projekt-relative Glob-Ausschlüsse begrenzen die Suche; ungültige Pfade
  bleiben außerhalb des Projekts und überlappende Wurzeln erzeugen keine
  doppelten Treffer.
- Unit-Tests prüfen Diff-Ausrichtung und -Kappung, alle Extraktionsoptionen,
  Konfigurationspersistenz und -reparatur, Globs, direkte Dateien und
  überlappende Wurzeln. Der `project`-Selbsttest prüft Datei-Set und Ausschluss
  über den echten Workspace/SearchRunner-Pfad.

## [v1.10.0] — 2026-07-12

### Hinzugefügt

- **Native Hex+ASCII-Ansicht für Binärdateien:** Eine Null-Byte-Probe routet
  Binärdateien automatisch in einen schreibgeschützten, adressierten Hex-View.
  Pro Seite werden nur 4 KiB gelesen und 256 Zeilen virtualisiert; Fastra
  benötigt keine zusätzliche HexFiend-Abhängigkeit.
- **Abschnittsweises Laden großer Textdateien:** Dateien über 32 MiB öffnen in
  einer schreibgeschützten 256-KiB-Seitenansicht mit freier Navigation. Der
  Speicherbedarf bleibt unabhängig von der Dateigröße begrenzt; Speichern ist
  gesperrt, damit ein Teilbuffer niemals die Originaldatei überschreibt.
- **Gutter-Dimmen:** Zeilennummern treten in nicht-vorderen Dokumentfenstern
  zurück und erhalten beim Fokuswechsel sofort wieder volle Deckkraft.
- Die bereits von der gepinnten CodeEditTextView-Version unterstützte
  Rectangle Selection per ALT-Drag ist nun als verbindliches Verhalten
  dokumentiert und ihr bestehender Mehrfachselektions-Selbsttest läuft in der
  Standardsuite.
- Neue Selbsttests `filemodes`, `colsel` und `gutterdim` prüfen das echte
  Workspace-Routing, die echte Editor-Mehrfachselektion und den echten
  CodeEditSourceEditor-Gutter. Unit-Tests sichern Binärerkennung,
  Großdatei-Schwelle und seitenweises Lesen ab.

## [v1.9.0] — 2026-07-12

### Hinzugefügt

- **Live-Dateibaum über FSEvents:** Externe Änderungen durch Terminal, Git oder
  andere Programme aktualisieren auch tiefe, aufgeklappte Projektordner ohne
  Polling. Ein rekursiver Integrationstest sichert das echte macOS-Ereignis ab.
- **Dateibaum-Kontextmenü:** neue Dateien und Ordner anlegen, Einträge
  umbenennen und nach nativer Bestätigung in den Papierkorb verschieben.
  Namen werden zentral validiert; Fehler erscheinen verständlich im Dialog.
- Der Aufklappzustand wird pro Projekt gespeichert und beim nächsten Öffnen
  wiederhergestellt.
- Die Branch-Zeile bietet alle lokalen Branches als Liste an und wechselt
  asynchron per `git switch`. Der bestehende Git-End-to-End-Selbsttest prüft
  nun Branch-Laden, Auswahl und echten Wechsel.
- Push, Pull und Fetch zeigen nach Erfolg für drei Sekunden eine nicht-modale
  Bestätigung in der Seitenleiste. Fehler zeigen weiterhin die echte
  Git-Ausgabe.

### Behoben

- Parallele Statusabfragen verwenden `--no-optional-locks`, damit ein beim
  Projektöffnen laufendes `git status` nicht mehr kurz mit Commit-, Stage- oder
  anderen schreibenden Aktionen um `index.lock` konkurriert.

## [v1.8.0] — 2026-07-12

### Hinzugefügt

- **Globale UI-Skalierung über ⌘+, ⌘− und ⌘0:** Editor, Suchfelder,
  Seitenleiste, Datei-/Änderungs-/Graph-Ansichten, Tab-Leiste, Footer,
  Willkommensseite, Vorschauen und Hilfsfenster verwenden eine gemeinsame,
  persistente Zoomstufe. Native SwiftUI-Controls wechseln passend zwischen
  kleinen, regulären und großen Kontrollgrößen.
- Semantische Schriftrollen und ein zentraler `uiScale`-Environment-Wert
  ersetzen die zuvor in `Theme.swift` und Einzelansichten verteilten festen
  SwiftUI-Schriften. Eingebettete AppKit-Textansichten und der SourceEditor
  ziehen live mit, ohne Text, Auswahl oder Undo-Historie neu aufzubauen.
- Unit-Tests sichern Normalstufe, Grenzwerte und monotone Skalierung ab.

### Geändert

- Tab-Leiste, Footer, Suchfelder und die wichtigsten eigenen Control-Rahmen
  skalieren ihre Höhe zusammen mit der Schrift; die Zoomstufe ist auf einen
  layoutstabilen Bereich von −3 bis +5 begrenzt und bleibt über App-Starts
  erhalten.

## [v1.7.0] — 2026-07-12

### Hinzugefügt

- **Git-Graph in der Seitenleiste** (dritter Modus neben „Dateien" und
  „Änderungen", nur bei Git-Repos): zeigt die Commit-Historie mit echten
  VS-Code-artigen Multi-Lane-Verzweigungslinien — parallele Branches liegen in
  eigenen, farbigen Spalten, Merges gabeln und laufen sichtbar wieder zusammen.
  Jede Zeile trägt Branch-/Tag-Pillen (HEAD-Branch fett, Tags mit Symbol),
  Betreff, Autor und Datum; ein Klick öffnet den Commit als Diff-Tab. Die
  Historie lädt asynchron beim Projekt-Öffnen und nach jedem Commit neu.
- Die Graph-Kernlogik (`git log`-Parser + Lane-Zuweisung) liegt rein und ist
  durch Unit-Tests abgedeckt (linear, Verzweigung + Merge, geteilter Parent,
  Root, Refs-Parsing). Neuer Screenshot-Selbsttest `graphshot` für die visuelle
  Abnahme.

## [v1.6.1] — 2026-07-12

### Behoben

- **„Text-Geist" bei langen umgebrochenen Zeilen beseitigt:** Wörter werden
  nach Paste oder Datei-Laden nicht mehr mehrfach gezeichnet, und Text läuft
  nicht mehr rechts aus dem Editor. Ursache war ein Fehler in
  CodeEditTextView: Der absolute Endindex eines CoreText-Zeilenumbruchs wurde
  als Bereichslänge verwendet. Ab dem zweiten Fragment überlappten die
  gezeichneten Bereiche dadurch immer stärker. Checkout-Patch 4i rechnet nun
  korrekt `Länge = Endindex - Startindex`; der Patch verifiziert sich beim
  Build selbst.
- Der In-App-Selbsttest `ghosttext` prüft die tatsächliche CoreText-Nutzlast,
  Fragmentbreiten und doppelt belegte Dokumentbereiche nach Laden und Resize.
  Er gehört jetzt zur standardmäßig ausgeführten Selbsttest-Suite.

## [v1.6.0] — 2026-07-12

### Hinzugefügt

- Minimap-Schalter im Menü „Darstellung"; die Minimap ist standardmäßig aus.
- Ziehbarer, persistenter Splitter für die Breite der Projekt-Seitenleiste.
- Per ⌘N erzeugte Zusatzfenster erscheinen im Menü „Fenster".

### Geändert

- Willkommensseite und Fenstertitel sind sachlicher formuliert; der
  Willkommenszustand heißt im Tab ebenfalls „Willkommen".
- ⌘N öffnet direkt einen leeren Editor statt weiterer Willkommensseiten.
- Das Schließen des letzten Fensters beendet Fastra nicht mehr; die App bleibt
  für ein neues Fenster aktiv.

## [v1.5.1] — 2026-07-12

### Hinzugefügt

- **Erster Push legt den Upstream selbst an:** Hat der aktuelle Branch noch
  keinen Upstream, macht die „Push"-Aktion automatisch `push -u origin HEAD`,
  statt die kryptische „has no upstream branch"-Meldung zu zeigen. Selbsttest
  `gitactions` deckt den Fall ab.

## [v1.5.0] — 2026-07-12

Projekt- & Git-Ausbau, Etappe 2 (Git-Sichtbarkeit + kuratierte Aktionen).

### Hinzugefügt

- **Git-Status in der Projekt-Seitenleiste:** Bei einem Git-Projekt zeigt der
  Kopf den aktuellen Branch mit Ahead/Behind-Zählern und einem Auffrisch-Knopf;
  geänderte Dateien im Dateibaum werden eingefärbt und mit einem Kürzel
  markiert (M/U/A/D/R/!), Ordner mit geändertem Inhalt bekommen einen Punkt.
  Alles über das `git`-CLI (`GitRunner`), asynchron, nie den Main-Thread
  blockierend. Auto-Auffrischung beim Zurückwechseln in die App und nach
  Speichern.
- **git wird dialogfrei erkannt** (`GitRunner`): Homebrew- bzw. das echte
  CLT-git werden direkt angesprochen, nie der `/usr/bin/git`-Stub (der sonst
  den Command-Line-Tools-Installationsdialog auslöst). Fehlt git komplett,
  bleibt die gesamte Git-UI still weg — keine Meldung, kein Dialog.
- Selbsttest `git` (fensterlos, echtes Temp-Repo end-to-end) + Diagnose-Shot
  `gitshot`; Unit-Tests für Status-Parsing und git-Pfad-Auflösung.
- **Verlauf als read-only-Tab** (`git log --graph`): Commit-Zeilen sind
  anklickbar und öffnen den Commit per `git show` in einem weiteren Tab.
  Öffnen über das Uhr-Symbol in der Branch-Zeile.
- **Diff als read-only-Tab** (`git diff HEAD`): Unified-Diff mit Färbung
  (hinzugefügt grün, entfernt rot, Hunk-/Datei-Header und Commit-Metadaten
  betont). Öffnen über das ±-Symbol in der Branch-Zeile. Beide Git-Tabs sind
  gegen ⌘S/Speichern-unter abgesichert und pro Art dedupliziert.
- **Kuratierte Git-Aktionen** (Popup in der Branch-Zeile + „Git"-Menü in der
  Menüleiste, gleiche Einträge): Alles committen, Letzten Commit ergänzen
  (amend --no-edit), Push, Pull (Fast-Forward), Pull (mit Merge), Fetch,
  Verlauf durchsuchen (Pickaxe `log -S`) und Zum vorherigen Branch (`switch -`).
  Jeder Punkt trägt einen dezenten Hilfe-Text als Tooltip. Aktionen laufen
  asynchron; Erfolg frischt Status + offene Git-Tabs auf, Fehler zeigt die
  wörtliche git-Ausgabe. Selbsttest `gitactions` prüft Push/Pull/Amend/Switch/
  Pickaxe end-to-end gegen ein lokales bare-Remote.

### Behoben

- **Regression aus v1.4.0:** Die dortige URL-Kanonisierung (`/var` →
  `/private/var`) hatte drei bestehende Unit-Tests in Temp-Verzeichnissen rot
  gemacht (ein force-unwrap crashte den Testlauf und maskierte es beim
  Abschluss). Test-Helper an die kanonische Tab-URL angeglichen.

## [v1.4.0] — 2026-07-12

Projekt- & Git-Ausbau, Etappe 1 (siehe ROADMAP.md → „Projekt- & Git-Ausbau").

### Hinzugefügt

- **Willkommensbildschirm:** Erscheint statt des Editors, wenn nichts geöffnet
  ist (Folgestart mit leerem unbenanntem Tab; der Demo-Tab des Erststarts hat
  Vorrang). Bietet „Neue Datei", „Datei öffnen…", „Ordner öffnen…" und die
  Liste der zuletzt benutzten Projekte — ein Klick lädt das Projekt.
  Sichtbarkeits-Bedingung pur in `WelcomeLogic` (getestet); Tab-Klick, ⌘T
  oder jede Öffnen-Aktion blenden ihn aus.
- **Projekte:** Ein Projekt ist ein Ordner — explizit über „Ordner öffnen…"
  (⇧⌘O, neuer Menüpunkt) gewählt oder automatisch still gemerkt, sobald eine
  Datei aus einem Git-Repository geladen wird (`.git`-Erkennung aufwärts,
  auch `git worktree`-Dateien). Persistenz in `fastra.recentProjects`
  (JSON, max. 12, Muster RecentSearchFoldersStore).
- **Hierarchische Datei-Seitenleiste:** Bei geladenem Projekt zeigt die
  Seitenleiste den Dateibaum (Ordner zuerst, Finder-Sortierung, Versteckte
  übersprungen; lazy pro Ebene, kein Vollscan). Klick auf Datei lädt sie in
  einen Tab (inkl. Aktiv-Markierung), Klick auf Ordner klappt auf/zu; die
  „GEÖFFNET"-Liste rückt kompakt darunter. Schließen-Knopf blendet den
  Baum wieder aus.
- Selbsttest `project` (fensterlos, end-to-end) + Diagnose-Shots
  `welcomeshot`/`projectshot`; ~30 neue Unit-Tests (ProjectStore, FileTree,
  WelcomeLogic, URL-Kanonisierung).

### Behoben

- **Datei-URLs werden beim Öffnen kanonisiert** (`/var` ≠ `/private/var`,
  `canonicalPathKey`): Vorher konnten Tab-Dedup und die Aktiv-Markierung im
  Projektbaum an unterschiedlichen URL-Formen derselben Datei scheitern.
  `resolvingSymlinksInPath` reicht dafür nicht (lässt `/private`-Aliasse
  dokumentiert stehen).

## [v1.3.0] — 2026-07-10

### Hinzugefügt

- **Doppelstern `**` im Platzhalter-Modus:** ein Lauf aus zwei oder mehr
  Sternen ist eine Fanggruppe, die auch über Zeilenumbrüche fängt (z.B.
  `BEGIN**END` sammelt den kompletten Block dazwischen ein). Der Einzelstern
  bleibt wie gehabt zeilenintern; auch im Ersetzen-Feld zählt `**` als ein
  Verweis. Der Hinweis „Ersetzen hat mehr ∗ als Suchen" zählt jetzt Läufe.
  (Vorher war `**` ein entartetes Doppel-`(.+)`.)
- Diagnose-Selbsttest `searchshot` (Screenshot-Helfer: Suchmaske im leeren
  Ausgangszustand, analog `wildcardshot`).

### Geändert

- **Spendenaufruf vorerst deaktiviert** (Hauptschalter
  `DonationPrompt.isEnabled = false`):
  Banner erscheint nicht mehr; Logik, View, Start-Zähler und Tests bleiben
  vollständig erhalten, Reaktivierung = ein Flag. Finale Entscheidung vor
  Release (siehe todo.md).

### Behoben

- **Placeholder in den Suchen-/Ersetzen-Feldern sitzt jetzt exakt auf der
  Position des getippten Texts** (war vertikal zentriert und dadurch einen
  Tick tiefer sowie 2 px weiter links).

## [v1.2.0] — 2026-07-10

### Behoben

- **Editor-Syntax-Highlighting färbt wieder** (betraf auch v1.0: Sprache
  wurde erkannt, Code blieb aber monochrom). Root Cause: CodeEditLanguages
  baute den Highlight-Query-Pfad doppelt (`…/Resources/Resources/…`) — die
  `highlights.scm`-Dateien wurden nie gefunden. Fix als build.sh-Patch 4h
  (layout-robuste Pfad-Auflösung). Neuer Selbsttest `highlight` zählt die
  echten Vordergrundfarben im Editor-TextStorage und wacht über Regressionen.
- **Suchen-/Ersetzen-Felder im Dark Mode lesbar:** Feld-Hintergrund, Text-,
  Platzhalter-, Insertion-Point- und Fehler-Farben der RegEx-Felder sind
  jetzt dynamisch (hell/dunkel) statt hartkodiert weiß/Ink.

### Hinzugefügt

- **Vorlagen-Liste mehr als verdoppelt (16 → 38):** zwei neue Kategorien
  „Wörter & Zeilen" (u.a. „Ein Wort", „Zwei Wörter (tauschen)",
  „Nachname, Vorname → Vorname Nachname", „Doppeltes Wort", Anführungs-
  zeichen/Klammern-Inhalt) und „Leerraum & Aufräumen" (mehrfache
  Leerzeichen, Zeilenende-Leerraum, Einrückung, Tabulatoren, Leerzeilen);
  dazu Ergänzungen in den bestehenden Kategorien (Hex-Farbe, Versions-
  nummer, Dateiname, ISO-Zeitstempel, HTML-Kommentar, englische Dezimal-
  zahl, Prozent, Euro-Betrag). Bestehende Vorlagen bleiben oben; viele
  neue bringen eine sinnvolle Standard-Ersetzung mit (z.B. Namen tauschen).

## [v1.1.0] — 2026-07-10

### Hinzugefügt

- **Dark Mode.** Warmes dunkles Design passend zum Cream/Ink/Gold-Light-Theme:
  alle Farb-Tokens in `Theme.swift` sind jetzt dynamisch (helle + dunkle
  Ausprägung, aufgelöst über die effektive Appearance), der Code-Editor
  bekommt ein eigenes dunkles Theme (`fastraThemeDark`), die Token-Färbung
  im RegEx-Eingabefeld hat dunkle Farbvarianten. Goldgelb bleibt in beiden
  Modi der Marken-Akzent.
- **Einstellungen → Erscheinungsbild (⌘,):** Dark Mode „Automatisch"
  (folgt dem macOS-System), „Hell" oder „Dunkel" — wirkt sofort auf alle
  Fenster und ist persistent (`AppearanceSetting`). Das app-weite Erzwingen
  von Hell (v1.0-Behelf gegen weiß-auf-weiß) entfällt.
- 7 neue Unit-Tests (Einstellungs-Mapping, Theme-Unterscheidung, Minimap-
  Colorspace-Wächter, dynamische Farbauflösung hell/dunkel). 624/624 grün,
  Selbsttest-Suite 15/15 PASS; Kontrast-Wächter (`contrast`) zusätzlich im
  erzwungenen Dark Mode grün.

## [v1.0.0] — 2026-07-10

Erster produktiver Release. Umfasst alle Build-Stände v0.10.x aus dem Branch
`sprint_to_v1` (BBEdit-Nachbau Teil 1–5, Bundle-Verschlankung auf ~53 MB,
Suchdialog-QA, Mehrfenster-Betrieb); manuell abgenommen.

### Behoben (2026-07-10, v0.10.15 Build-Stand)

- **⌘W und das Tab-X schließen beim letzten Tab das Dokumentfenster**, statt
  einen leeren Fensterrahmen mit null Tabs stehen zu lassen. Bei mehreren Tabs
  bleibt das bisherige Verhalten unverändert: nur der gewählte Tab schließt.
- Ein leeres unbenanntes Dokument schließt ohne Rückfrage — auch wenn es durch
  Tippen und anschließendes Löschen technisch noch als geändert markiert ist.
  Ein unbenanntes Dokument mit Inhalt verwendet weiterhin die sichere
  Rückfrage Sichern/Abbrechen/Nicht sichern. Gespeicherte, leer bearbeitete
  Dateien bleiben ebenfalls rückfragepflichtig, weil Disk-Inhalt betroffen ist.
- Die zentrale Schließen-Logik gilt gleichermaßen für ⌘W, Tab-X und den roten
  Schließen-Knopf zusätzlicher Dokumentfenster. Vier neue Unit-Regressionstests
  sowie der erweiterte `newwindow`-Selbsttest decken Entscheidung und echtes
  NSWindow-Schließen ab. 617/617 Unit-Tests grün.

### Hinzugefügt (2026-07-10, v0.10.14 Build-Stand)

- **⌘N öffnet ein neues Dokumentfenster** mit genau einem leeren, unbenannten
  Dokument. Jedes Fenster besitzt einen eigenen `Workspace`; Tabs,
  ungesicherter Inhalt und Suchzustand werden nicht zwischen Fenstern geteilt.
- Globale Befehle wie ⌘F, ⌘S, ⌘O, Smart-Paste und Markdown-Vorschau folgen dem
  aktiven Dokumentfenster. Such- und Vorschaufenster behalten dabei die
  Zuordnung zu ihrem Ursprungsdokument.
- ⌘Q und die Erkennung extern geänderter Dateien berücksichtigen alle offenen
  Dokumentfenster. Zusätzliche Fenster schützen ungesicherte Tabs auch beim
  Schließen über den roten Fensterknopf.
- Neuer In-App-Selbsttest `newwindow`: löst den echten ⌘N-Menübefehl aus,
  prüft das zweite sichtbare Fenster und beweist durch getrennte Änderungen,
  dass beide Dokumente unabhängig sind. Ein Fokuswechsel mit echtem ⌘T prüft
  zusätzlich das Command-Routing. 613/613 Unit-Tests, 15/15 Selbsttests und
  Debug-App-Build grün.

### Behoben (2026-07-10, v0.10.13 Build-Stand)

- Smart-Paste leert stdout und stderr von `md-clip` jetzt fortlaufend und
  nicht blockierend. Große Konvertierungen können damit nicht mehr den
  Pipe-Puffer füllen und vor dem Prozessende hängen bleiben.
- Der Fehlerpfad wartet nicht mehr auf Pipe-EOF. Ein von Pandoc oder einem
  anderen Unterprozess geerbter stderr-Descriptor kann Smart-Paste deshalb
  nicht mehr nach dem Ende von `md-clip` blockieren.
- Beim 10-Sekunden-Timeout werden beide Pipe-Descriptoren zuverlässig
  geschlossen. Ignoriert `md-clip` SIGTERM, beendet Fastra den Prozess nach
  kurzer Schonfrist per SIGKILL.
- Drei echte Prozess-Regressionsfälle ergänzen die Suite: 200-kB-stdout,
  geerbter stderr-Descriptor und SIGTERM-resistenter Timeout. 613/613
  Unit-Tests grün; Debug-App-Build erfolgreich.

### Behoben (2026-07-10, v0.10.12 Build-Stand)

- Der kontextuelle Schalter „∗ wörtlich" wird im Datei-Scope nicht mehr am
  rechten Rand der Suchmaske abgeschnitten, sondern erscheint vollständig in
  einer eigenen, an den Eingabefeldern ausgerichteten Optionszeile.
- Der Detailkopf im Such-Scope „Geöffnet" zeigt jetzt den Namen des Tabs, aus
  dem der aktive Treffer tatsächlich stammt. Zuvor konnte dort bis zum ersten
  Treffer-Klick fälschlich der Name des gerade aktiven Tabs stehen.
- Capture-Group-Pillen werden auch im Platzhalter-Modus korrekt ausgewertet:
  `$2 $1` setzt in Vorschau und Ersetzung wieder die Inhalte der beiden durch
  `*` erzeugten Gruppen ein, statt die Zeichenfolge wörtlich auszugeben.
- Das Ersetzen-Feld nimmt Pillen-Drops jetzt über seine vollständige sichtbare
  Höhe an, einschließlich des unteren Zeilenrands.
- Die Trefferliste zeigt Zeilennummern ohne das missverständliche Präfix „Z",
  das in der kleinen Monospace-Schrift wie eine „2" aussehen konnte.
- Das Hauptfenster verwendet wieder die native macOS-Titelzeile mit dem Namen
  der aktiven Datei. Ein CMD-Klick auf Dateisymbol oder Titel zeigt AppKits
  hierarchisches Pfadmenü; dessen Ordner lassen sich im Finder öffnen.

### Bundle-Größe drastisch reduziert — Apple-Silicon-only (2026-07-08, v0.10.12)

- **App-Bundle von 489 MB auf ~53 MB (−89 %)** — kleiner als BBEdit (68 MB).
- **Kein Intel/x86_64 mehr**: Fastra wird nur für Apple Silicon (arm64) gebaut.
- **Totes Grammatik-XCFramework nicht mehr ins Bundle kopiert:** `CodeLanguagesContainer`
  (CodeEditLanguages, `.binaryTarget`) ist ein statisches ar-Archiv (~375 MB, universal), das
  zur Build-Zeit ins Binary gelinkt und zur Laufzeit nie geladen wird — reines totes Gewicht.
- **Exotische Sprach-Grammatiken ausgeschnitten** (build.sh-Patch 4g): Verilog, OCaml
  (+Interface), Julia, Haskell, Scala, Agda, Elixir, Zig (~50 MB). Dart + alle Mainstream-
  Sprachen behalten Syntax-Highlighting; ausgeschnittene Sprachen werden als Plaintext behandelt.
- **Release-Build strippt Debug-Symbole** und signiert danach ad-hoc neu (Pflicht auf Apple Silicon).
- Verifiziert: 599/599 Unit-Tests, 14/14 In-App-Selbsttests grün; Signatur gültig, arm64-only.

### BBEdit-Nachbau Teil 5 — Suche & Dateimodell (2026-07-04, v0.10.11)
> Quelle: systematischer Neu-Durchgang durchs BBEdit User Manual **16.0.1** (Kap. 3, 5, 7, 8) auf noch nicht übernommene, zum Kern passende Funktionen. Fünf Features übernommen; bewusst nicht übernommen: Pattern Playground (unsere Live-Vorschau + Pillen decken das ab), Live-Match-Highlighting im Editor (CESE-Framework-Grenze, v1.1+), Folds/Spell/Completion/Multi-Window (außerhalb „light editor").
- **Case-Transformationen im Ersetzungsmuster** (Kap. 8 S. 216): `\U`/`\L` (alles Folgende GROSS/klein bis `\E`), `\u`/`\l` (nur nächstes Zeichen) — wirken auf den ersetzten Text inkl. `$N`-Backrefs. Beispiel: `(\w+), (\w+)` → `\U$2\E $1` macht aus „Müller, Markus" → „MARKUS Müller". Neue pure Logik `CaseTemplate` (Segment-Parser + Zustandsmaschine, NSRegularExpression expandiert die Backrefs pro Segment); greift in Treffer-Vorschau, „Alle ersetzen" und Ordner-Apply. Plain-/Platzhalter-Modus bleibt strikt literal.
- **Treffer extrahieren (BBEdit „Extract", S. 168/193):** Button neben „Treffer kopieren" — sammelt alle Treffer zeilengetrennt in ein neues unbenanntes Dokument (dirty, Schließen-Rückfrage greift). Ist das Ersetzen-Feld gefüllt, wird jeder Treffer erst transformiert (`$1` → reine Gruppen-Liste); leer = roh. Im Datei-Scope ungekappt (alle Treffer, nicht nur die 2000 materialisierten der Live-Liste).
- **Such-Scope „Geöffnet" ist jetzt echt** (BBEdit „Open text documents", Kap. 7 S. 184): Suche über alle offenen Tabs in-memory (auch ungespeicherte), live beim Tippen, Trefferliste pro Tab gruppiert, Klick/⌘G aktiviert den Ziel-Tab und springt zum Treffer. „Alle ersetzen" ersetzt in allen Tabs (nur im Speicher, geänderte Tabs werden dirty; ⌘S speichert wie gewohnt). Der Scope war seit v0.5 angelegt, aber nie implementiert und zuletzt ausgeblendet.
- **Extern geänderte Dateien werden erkannt** (BBEdit „Reload from Disk" / „Automatically refresh documents", Kap. 3 S. 59): Beim Zurückwechseln in die App wird jeder offene Tab gegen die Platte geprüft. Sauberer Tab → lädt still neu; Tab mit ungespeicherten Änderungen → Rückfrage „Behalten / Neu laden" (Behalten merkt sich die Entscheidung, fragt nicht bei jedem App-Wechsel erneut). Eigenes Speichern löst keinen Fehlalarm aus. Neu im „Ablage"-Menü: **„Von Festplatte neu laden"** für den aktiven Tab.
- **Unicode-Transforms im „Text"-Menü** (Kap. 5 S. 156): „Leerzeichen vereinheitlichen" (alle Unicode-Space-Varianten wie NBSP/schmale Spaces → ASCII-Space), „Diakritische Zeichen entfernen" (á→a, ü→u), „Unicode zusammensetzen (NFC)" und „Unicode zerlegen (NFD)". Der No-Op-Schutz vergleicht bei NFC/NFD scalar-exakt (Swifts `String ==` gilt kanonisch äquivalent — sonst wäre die Normalisierung immer ein „No-Op").
- Qualität: +52 Unit-Tests (598 gesamt grün), neuer fensterloser Selbsttest `openscope` (echter SearchRunner-Async-Pfad), komplette Selbsttest-Suite 14/14 PASS.

### Behoben (2026-06-27, v0.10.9)
- **Beenden abgebrochen: ursprünglich aktiver Tab bleibt aktiv** (Code-Review-Befund): Beim ⌘Q-Beenden sicherte `confirmCloseAllDirtyForQuit` pro Dirty-Tab über `mayCloseTab`, das im „Sichern"-Zweig `activeTabID` kurz auf den gerade gesicherten Tab umsetzt. Wurde das Beenden bei einem späteren Tab abgebrochen, blieb fälschlich der zuletzt gesicherte Tab aktiv statt des ursprünglich aktiven (anders als `closeTab`, das `previousActive` rettet). Jetzt wird wie bei `closeTab` der ursprünglich aktive Tab gemerkt und am Ende — egal ob beendet oder abgebrochen — wiederhergestellt. +1 Repro-Test (535 gesamt grün).

### Schließen-/Beenden-Rückfrage bei ungespeicherten Änderungen (2026-06-25, v0.10.8)
> BBEdit-Verhalten (GUI-Abnahme): ein leeres/unverändertes Dokument schließt sofort, ein Dokument mit ungesicherten Änderungen fragt erst.
- **Tab schließen (⌘W / Tab-X / „Andere Tabs schließen"):** bei ungespeicherten Änderungen erscheint die BBEdit-Rückfrage **Sichern / Abbrechen / Nicht sichern**. „Abbrechen" lässt alles unverändert, „Nicht sichern" verwirft, „Sichern" schreibt (bzw. öffnet „Sichern unter…" bei unbenanntem Dokument) und schließt erst bei Erfolg — ein abgebrochenes Speichern-Panel hält den Tab offen, damit nichts verloren geht. Saubere Tabs schließen weiterhin ohne Rückfrage. Zentrale Logik `Workspace.closeTab` für alle drei Schließen-Wege.
- **App beenden (⌘Q):** beendet nicht mehr stillschweigend bei ungesicherten Tabs, sondern führt pro betroffenem Tab dieselbe Rückfrage (`applicationShouldTerminate` → `Workspace.confirmCloseAllDirtyForQuit`); „Abbrechen" bricht das Beenden ab. (Automatisches Speichern ohne Rückfrage wäre das riskantere Verhalten — bewusst die Rückfrage-Variante wie BBEdit-Default.)
- Die Modal-Entscheidung ist über `Workspace.confirmCloseHandler` injizierbar → der komplette Schließen-/Beenden-Pfad ist unit-getestet (+13 Tests, 534 gesamt grün), der Dialog selbst per GUI-Abnahme.

### BBEdit „Text"-Menü-Basics, Teil 4 (2026-06-25, v0.10.7)
> Quelle/Vergleich: BBEdit User Manual, Kap. 5 „Text Transformations". Drei weitere Transforms, schwerpunktmäßig die RegEx-nahen — passen besonders gut zum Fastra-Kern.
- **Zeilen mit Treffer behalten/löschen (BBEdit „Process Lines Containing"):** ein RegEx-basierter Zeilenfilter. „Nur Zeilen mit Treffer behalten" wirft alles weg, was das Muster nicht enthält; „Zeilen mit Treffer löschen" entfernt die Treffer-Zeilen. Muster wird im Dialog abgefragt (RegEx, per Default Groß-/Kleinschreibung egal). Ein versehentlicher Voll-Wipe des Dokuments wird verhindert (würde der Filter alle Zeilen entfernen → kein Effekt, Beep). Neue pure Logik `LineFilter`.
- **Process Duplicate Lines (BBEdit „Process Duplicate Lines"):** zwei neue Modi neben dem bestehenden „Duplikate entfernen" (das je das erste Vorkommen behält) — „Nur doppelte Zeilen behalten" (zeigt jede mehrfach vorkommende Zeile einmal, in Reihenfolge des ersten Auftretens; macht Dubletten in Logs/Listen sichtbar) und „Mehrfach vorkommende Zeilen entfernen" (lässt nur die einmaligen Zeilen stehen). Sorgfältige Behandlung des Datei-End-Newlines (Phantom-Leerzeile zählt nicht als Inhalt).
- **Zeilen hart umbrechen (BBEdit „Hard Wrap"):** bricht jede Zeile greedy an Wortgrenzen auf eine im Dialog abgefragte Spaltenbreite (Default 72) um — das Gegenstück zu „Zeilen verbinden". Wörter werden nie zerschnitten (ein überlanges Einzelwort bleibt ungebrochen auf eigener Zeile); führende Einrückung bleibt an der ersten Zeile, Mehrfach-Whitespace zwischen Wörtern kollabiert zu einem Leerzeichen; CRLF und Datei-End-Newline bleiben erhalten.
- Alle drei pur, Undo-fähig, erreichbar im Menüleisten-„Text"-Menü und im Editor-Rechtsklick-Submenü. +48 Unit-Tests (521 gesamt grün). Menü-Dispatch per Selbsttest `textop` belegt; unabhängig gegengeprüft (Befunde eingearbeitet: ein Process-Duplicate-Test mit falscher Erwartung, ein zu schwacher Hard-Wrap-Invarianten-Test, das `.+ERROR`-Muster eines Filter-Tests — alle korrigiert).

### Behoben (2026-06-25, v0.10.7)
- **Neuer Tab / Editor bekommt sofort den Tastaturfokus** (GUI-Abnahme-Befund): Nach ⌘T (sowie Tab-Wechsel / fertig geladener Datei) war die Editor-Textfläche nicht First Responder — ein direktes ⌘V verpuffte, bis man einmal in den Text klickte. Der frisch gemountete Editor fokussiert sich jetzt selbst (`EditorView.focusActiveEditor` in `.onAppear`), aber nur wenn das Hauptfenster ohnehin Key ist → die schwebende Suchmaske behält bei offenem Suchfeld ihren Fokus (kein Fokus-Klau). Jump-Fokus-Pfade (Selbsttests `navmatch`/`jump`) unverändert grün, 521 Unit-Tests grün.

### BBEdit „Text"-Menü-Basics, Teil 3 (2026-06-25)
> Quelle/Vergleich: BBEdit User Manual 14.6.9, Kap. 5 „Text Transformations" — Semantik 1:1 übernommen.
- **Anführungszeichen schwungvoll (BBEdit „Educate Quotes"):** die kontextsensitive Umkehrung von „Straighten Quotes" — gerade `"`/`'` werden zu typografischen `“ ”` / `‘ ’`. Öffnend vs. schließend entscheidet sich am Zeichen davor (Textanfang/Whitespace/öffnende Klammer → öffnend, sonst schließend); ein Apostroph mitten im Wort (don't, it's) wird korrekt zu `’`. Englischer Stil wie BBEdit; längenstabil, Emoji/Surrogatpaare bleiben unversehrt.
- **Zeichen tauschen / Wörter tauschen (BBEdit „Exchange Characters/Words"):** vertauscht zwei benachbarte Zeichen (bzw. Wörter) je nach Cursor/Selektion — der klassische „Buchstaben verdreht"-Fix. Vier Regeln wie BBEdit: Cursor mitten in der Zeile → links/rechts tauschen; am Zeilenanfang → die zwei folgenden; am Zeilenende → die zwei vorangehenden; bei Selektion → erstes und letztes Element. Arbeitet auf Graphem-Grenzen (Emoji bleiben heil), bewegt nie einen Zeilenumbruch.
- **Zeilennummern hinzufügen/entfernen (BBEdit „Add/Remove Line Numbers"):** stellt jeder Zeile ihre laufende Nummer voran (rechtsbündig auf die Breite der größten Nummer aufgefüllt, ein Trenner-Leerzeichen, Nummerierung relativ zum Block ab 1); Entfernen strippt einen führenden Nummern-Lauf (tolerant gegen fremd-nummerierte Dateien, Zeilen ohne Nummer bleiben stehen). CRLF bleibt erhalten.
- **Escape-Sequenzen auflösen (BBEdit „Convert Escape Sequences"):** ersetzt in einem Durchlauf `\n \r \t \f \\`, Hex (`\xNN`, `\x{…}`), Unicode (`\uNNNN`, `\u{…}`), HTML-Entities (numerisch vollständig, benannte kuratiert inkl. dt. Umlaute) und Prozent-Escapes (`%NN` als UTF-8-Bytefolge, mehrbyte-fähig). Malformte/unbekannte Sequenzen und ungültige Skalarwerte bleiben literal stehen — Texthygiene für Logs/4D-Exporte.
- Alle vier pur (`TextOperations`), Undo-fähig, erreichbar im Menüleisten-„Text"-Menü und im Editor-Rechtsklick-Submenü. +53 Unit-Tests (473 gesamt grün).

### BBEdit „Text"-Menü-Basics, Teil 2 (2026-06-25)
> Quelle/Vergleich: BBEdit User Manual 14.6.9, Kap. 5 „Text Transformations" — Semantik 1:1 übernommen.
- **Steuerzeichen entfernen (BBEdit „Zap Gremlins"):** entfernt unsichtbare Steuerzeichen (C0-Bereich inkl. NUL sowie DEL) aus Selektion bzw. ganzer Datei — Tab, Zeilenumbruch und Wagenrücklauf bleiben erhalten. Texthygiene für Logs/4D-Exporte; arbeitet pro Unicode-Scalar (Emoji bleiben unversehrt).
- **Anführungszeichen gerade richten (BBEdit „Straighten Quotes"):** wandelt geschwungene Quotes (“ ” „ ‟ ‘ ’ ‚ ‛) in gerade `"` / `'` — gegen aus Word/Web kopierte Quotes, die CSV/JSON/SQL brechen.
- **Zeilen verbinden (BBEdit „Remove Line Breaks"):** zwei Varianten — „mit Leerzeichen" (Fließtext) und „ohne Trenner" (Daten-/Spalten-Zusammenzug). Ein abschließendes Datei-End-Newline wird geschluckt (kein Trenner am Ende), CRLF-Eingabe erzeugt kein verirrtes `\r`.
- Alle drei pur (`TextOperations`), Undo-fähig, erreichbar im Menüleisten-„Text"-Menü und im Editor-Rechtsklick-Submenü. +13 Unit-Tests.

### Behoben (2026-06-25)
- **Absturz der inline Live-Vorschau bei Tab-/Datei-Wechsel:** Beim Wechsel auf einen kürzeren oder leeren Buffer rief die Live-Vorschau `ReplacePreview.build` kurz mit stale Treffern (Ranges des alten Inhalts) gegen den neuen, kürzeren Text auf → `lineRange(for:)` lief out of bounds und die App stürzte ab. `ReplacePreview.build` filtert solche Treffer jetzt defensiv heraus (schützt auch das „Vorschau der Änderungen"-Sheet). +2 Regressions-Tests. **Gefunden per fenstergezieltem GUI-Screenshot-Test** (`-selftest wildcardshot`).
- **„PLATZHALTER"-Label brach in zwei Zeilen um** (breiter als die 80-pt-Label-Spalte, anders als „GRUPPEN") → eine Zeile erzwungen + bei Bedarf leicht skaliert.

### Suchdialog: Performance + Treffer-Navigation (RC-Abnahme, 2026-06-22)
- **Trefferliste virtualisiert (`List` statt nicht-lazy `VStack`):** Bei vielen Treffern (echter Fall: 36.905) rief jeder Treffer-Klick einen Neuaufbau aller bis zu 2000 Zeilen auf dem Main-Thread hervor → Beachball, träges CMD+W, träge Hauptfenster-Klicks (der geteilte Workspace re-rendert den offenen Dialog mit). `List` (NSTableView-backed) rendert nur sichtbare Zeilen und aktualisiert die aktive-Treffer-Markierung zuverlässig (anders als der früher problematische LazyVStack). `HitGroup` bekam eine stabile Identität (vorher `UUID()` pro Render).
- **Treffer-Sprung scrollt bei großen Dokumenten wieder hin:** Klick/CMD+G markierte den Treffer, scrollte aber nicht dorthin (41k-Zeilen-Datei). Ursache: CESEs `scrollSelectionToVisible()` läuft ins Leere, wenn die Ziel-Zeile noch nicht ausgelegt ist (boundingRect `.zero`). Fix app-seitig: nach dem Sprung über `scrollToRange` scrollen, Ziel aus der Zeilennummer gerechnet (nicht aus der Selektion, die zum async-Zeitpunkt noch nicht gesetzt ist). Abgesichert durch neuen Selbsttest `scrolljump` (Sprung Zeile 1900 → Treffer im sichtbaren Bereich; prüft zugleich aufsteigende Trefferliste).
- **Bedeutungslose Scope-Zahlen entfernt:** Die Badges an „Datei/Geöffnet/Ordner" (8/51/51) waren hartcodierte Prototyp-Reste, an nichts gekoppelt — raus. Die echte Treffer-Zahl steht weiter bei „Treffer (N)".
- **Start ohne offenen Suchdialog:** `showSearchDialog` startet jetzt `false` (war Test-Default); CMD+F / CMD+SHIFT+F öffnen ihn. Die fenster-abhängigen Selbsttests (cmdw/fields/navmatch) öffnen die Maske selbst.

### Tab-Verhalten (RC-Abnahme, 2026-06-22)
- **Leeres Startdokument wird beim Datei-Öffnen abgeräumt (BBEdit-Verhalten):** Öffnet man eine Datei, während das leere unbenannte „Ohne Titel"-Dokument offen ist, verschwindet dieses jetzt — es ist wertlos. Getippter/„dirty" Inhalt bleibt dagegen immer erhalten. Pure Logik `Workspace.tabsRemovingEmptyScratch` + 8 Tests (inkl. loadFile-Integration).

### Editor-Fixes aus der RC-Abnahme (2026-06-22)
- **Gutter-Durchschuss behoben:** Die Zeilennummern-Spalte zeichnete über den oberen Rand des Editor-Bereichs hinaus ins Tab-/Header-Band (CESEs Gutter ist ein Floating-Subview, der ohne Clipping über seinen ScrollView hinausragt). Fix: `.clipped()` am Editor in `EditorView`. Der zunächst vermutete Titelleisten-Auto-Inset war nicht die Ursache (der Überstand blieb mit `contentInsets = 0` unverändert); der 0-Inset bleibt dennoch als sinnvolle Konfig für den versteckten Titelleisten-Modus (keine Phantom-Polsterung über dem Text).
- **Drag-Selektion über die Gutter-Spalte repariert:** Schnelles Linksziehen über die Zeilennummern fror die Selektion ein, statt bis Spalte 1 zu wachsen. Ursache: CESEs `mouseDragged` clampt die Drag-Position auf `max(0, …)` — im Gutter-Inset-Bereich liefert `textOffsetAtPoint` dort `nil`, und das `guard … else { return }` bricht den Drag ab. Fix als sechster `build.sh`-Checkout-Patch (CodeEditTextView): Clamp auf `max(layoutManager.edgeInsets.left, …)` → der Punkt mappt auf den Zeilenanfang statt nil. (Maus-Interaktion, nicht unit-testbar — per echtem Drag verifiziert.)

### Feature J (Platzhalter-Suche `*`) — Schritt 1 (2026-06-22)
- **Pure Übersetzungslogik `WildcardPattern`** (`*` → gierige Gruppe `(.+)` auf der Such-Seite, `$N` auf der Ersetzen-Seite; alles andere wörtlich via `escapedPattern`/`escapedTemplate`) + 21 Tests. **Noch nicht in die Such-Engines verdrahtet** — `*` wird in der App weiterhin wörtlich gesucht; das Anschließen (inkl. Mini-Schalter „`*` wörtlich nehmen") ist Schritt 2.

### Feature J (Platzhalter-Suche `*`) — Pillen + Live-Vorschau (2026-06-24)
- **Platzhalter-Pillen:** Im Plain-Modus mit `*` zeigt der Suchdialog jetzt eine `PLATZHALTER`-Zeile mit einer nummerierten Pille `$1…$N` pro Stern — dieselbe Low-Friction-Mechanik wie die Capture-Group-Pillen: aufs Ersetzen-Feld ziehen oder anklicken fügt `$N` ein. (`wildcardGroupsRow` + `WildcardPill` in `FloatingSearchDialog`, Wiederverwendung von `RegexFieldTextView`-Drop + `replaceFieldController`.)
- **Inline Live-Vorschau Vorher→Nachher:** Direkt unter den Feldern erscheint beim Tippen ein kompakter Vorher→Nachher-Streifen (erste 3 betroffene Zeilen + „… und N weitere") — in den Buffer-Scopes, sobald Ersetzen-Text und Treffer da sind. Wiederverwendung der getesteten `ReplacePreview.build`-Logik (gleiche Quelle wie das große „Vorschau der Änderungen"-Sheet); live korrekt, weil `replacePattern` ein Such-Trigger ist.
- **Stabile Vorschau-Identität:** `ReplacePreview.Row` bekommt eine stabile Identität (Zeilennummer statt frischer `UUID()` je `build` → kein ForEach-Identitäts-Flackern bei der live mittippenden Vorschau — dieselbe Falle wie früher bei `HitGroup`). Die Pillen-Zeile bleibt textfrei wie ihr RegEx-Pendant `groupsRow`.
- 405 Unit-Tests grün; Selbsttest `wildcard` um den End-to-End-`replacedText`-Check erweitert (`The *` → „The ring"), `pilldrop`/`replaceall`/`fields` weiter PASS.

---

## [v0.9] — 2026-06-11 (Release Candidate)

### Empty States + Kontrast-Fixes (2026-06-11, v0.8-Rest/v0.9)
- **Leer-Zustände gestaltet:** Hinweis im leeren Editor („Datei öffnen (⌘O), Text eingeben oder Datei hierher ziehen“, nicht-interaktives Overlay), Platzhalter für leere Markdown-Vorschau, „Kein Treffer ausgewählt.“ im Treffer-Detail, Ordner-Scope-„Keine Treffer“ vom Datei-Scope unterscheidbar.
- **Footer zeigt echte Daten:** Der seit der Prototyp-Phase hardcodierte Demo-Text („51 Treffer · 4 Dateien“ / „Multi-File“) ist durch echte Treffer-/Datei-Zahlen je Scope ersetzt (pure `FooterLogic.searchSummary`, 6 neue Tests — 285 gesamt).
- **Kontrast:** Neues Theme-Token `accentReadable` (dunkles Bernstein, ~4:1 auf Weiß) für kleine Akzente (Icons, Strokes, Dirty-Punkt, Indikator) — das helle Goldgelb hatte dort nur ~1,4:1, bleibt aber als Flächen-/Button-Farbe erhalten (Branding). Pill-Kontur auf neutrales Grau.

### Asynchrones Datei-Laden ohne UI-Block (2026-06-11, v0.9)
- Datei-I/O + Encoding-/Line-Ending-Erkennung laufen im Hintergrund (`FileLoader` + `Task.detached`); der Tab erscheint sofort mit Lade-Spinner, die UI bleibt bedienbar. Generation-Guard verhindert Races (Tab schließen/erneut laden während des Ladens). Treffer-Sprung nach Datei-Wechsel wartet jetzt auf die Lade-Completion (behebt latentes Race).
- Messung (`-selftest loadperf`, Debug-Build): 10/50/100 MB → größte Main-Thread-Lücke 48/54/50 ms (Akzeptanz: < 250 ms). Bekannte Grenze: das Einsetzen des Inhalts in den Editor (CESE-Mount) blockiert weiterhin proportional zur Dateigröße — laut Scope-Entscheidung akzeptiert, Chunk-Loading ist v1.1+.

### Selbsttest-Infrastruktur repariert — „kein Hauptfenster"-Bug gelöst (2026-06-11)
- **Root Cause:** AppKit interpretiert unbekannte positionale Argumente (`--selftest-…`) als „zu öffnende Datei" — SwiftUI erzeugt dann nie das WindowGroup-Hauptfenster (App startet fensterlos, Main-Thread idle). Früher kaschierte die Fenster-Restauration aus dem Saved State das Problem; die `-ApplePersistenceIgnoreState YES`-Konvention legte es frei. Der Code der v0.7/v0.8-Etappen war unschuldig.
- **Fix:** Selbsttest-Auswahl jetzt via `-selftest <name>` (NSArgumentDomain) oder Umgebungsvariable `FASTRA_SELFTEST=<name>`; die alte Aufrufform wird erkannt und FAILt sofort mit Migrations-Hinweis. Fensterbasierte Tests pollen bis 15 s auf ihr Fenster (statt 2-s-Guard) und liefern bei Timeout einen Fenster-Dump.
- **Neu: `selftest.sh`** — Runner für alle In-App-Selbsttests; kapselt sämtliche Umgebungs-Fallen (Persistence-Flag, Bildschirm-Lock-Check, externe Aktivierung für den fokus-pflichtigen cmdw-Test) und liefert agententaugliche Exit-Codes (0 = PASS, 1 = echter FAIL, 2 = nur Umgebungs-FAILs).
- **Neu: `-selftest windows`** — Diagnose-Dump aller NSApp.windows über 10 s (das Messinstrument, das den Root Cause fand).

### Weitere Befunde aus der GUI-Verifikation (2026-06-11)
- Doppeltes „Darstellung"-Menü beseitigt — Markdown-Vorschau hängt jetzt im System-View-Menü (`CommandGroup(after: .sidebar)`).
- Demo-Erststart startet im Datei-Scope: neue Nutzer sehen sofort die Demo-Treffer statt „Kein Ordner ausgewählt.".
- Selbsttest-Defaults-Leak geschlossen: `recentSearchFolders` lief an der injizierten Suite vorbei hart über `.standard` — Selbsttests müllten Temp-Ordner in die echte Ordnerliste.
- DonationPrompt-Test-Flaky deterministisch gefixt (Double-Rundung beim Epochen-Wechsel von `timeIntervalSince1970`, isoliert gemessen).
- Verifikation: 285/285 Unit-Tests (6 Läufe), Selbsttest-Suite 8/8 PASS (4 Läufe, 0 Flakes), release.sh-ad-hoc-DMG real gebaut und gemountet.

---

## [v0.8] — 2026-06-11

### Phase 5 — Markdown, Editor-Extras, Polish (Sprint-Etappe 3)
- **Markdown-Vorschau** (⌘⇧M): Read-only-Fenster via swift-markdown-ui 2.4.1 (GFM, `.gitHub`-Theme), folgt dem aktiven Tab live.
- **Smart-Paste** (⌘⇧V): formatierter Clipboard-Inhalt wird über das installierte `md-clip`-CLI (stdout-Modus, GPL-sauber) als Markdown eingefügt; saubere Degradation mit Installations-Hinweis.
- **„Über Fastra"-Dialog** mit Version aus dem Bundle; ersetzt das Standard-About.
- **Donation-Banner** (dezent, über dem Footer): ab dem 10. Start, 90 Tage Ruhe nach „Später"; pure `DonationPrompt`-Logik mit Tests.
- **Editor-Kontextmenü**: Zeilen sortieren, Duplikate entfernen, Smart-Paste — Undo-fähig über `TextView.replaceCharacters` (pure `LineOperations`, 14 Tests).
- Entschieden → v1.1: Rectangle Selection, Gutter-Dimmen (Begründungen in `_log/decisions.md`).

---

## [v0.7] — 2026-06-11

### Phase 3 — Drag & Drop Capture Groups (Sprint-Etappe 2)
- **RegexTokenizer**: tree-sitter-regex 0.25.0 via SwiftTreeSitter → flache Token-Liste (Anker/Klasse/Quantifier/Literal/Gruppe …) mit UTF-16-Ranges + Capture-Group-Struktur; pure Logik mit ~55 Tests.
- **Inline-Token-Highlighting** im Find-Feld: NSTextView-basiertes `RegexFieldView` färbt Tokens direkt im `textStorage` (kein Cursor-Sprung); bei RegEx=aus keine Färbung.
- **Capture-Group-Pills live** aus der Tokenisierung; Drag liefert `$N` ins Replace-Feld (Drop an Caret-Position), Klick fügt ein.
- **Geführte Gruppen-Definition** am Treffer-Detail: Selektion snappt auf Token-Grenzen (`GroupBuilder.propose`), App setzt `(…)` im Pattern; „Gruppe löschen" via `GroupRemoval`; Verweigerung beept statt still zu ändern.
- **Gruppen-Visualisierung** (Hybrid): farbige Pills + farbige Beitrags-Hinterlegung der Gruppen im Treffer-Detail (Re-Match-Ranges, `SelectableMatchText`).

---

## [v0.6] — 2026-06-11

Phase 4: echte RegEx-Suche (aktiver Buffer + Ordner), Apply-Engine mit
Undo-Backup, Navigations-Shortcuts — plus die am 2026-06-03 gemeldeten
Bugfixes. (Frühe v0.6-Detail-Historie steht teils noch unter [v0.5] unten:
Der Changelog wurde damals nicht getrennt, die Versions-Trennung kam erst
am 2026-06-03. Code-Wahrheit: alles ab Commit nach `v0.5`-Tag ist v0.6.)

### Phase 4 — Suche, Navigation, Apply
- **Echte Buffer-Suche** auf dem aktiven Tab (`BufferSearch`, debounced via `SearchRunner` 120 ms): Treffer mit Range/Zeile/Spalte/Ersetzungstext. Trefferliste, Counter, Detail-Bereich, „Alle ersetzen" live. Roter Fehlerstreifen mit `NSRegularExpression`-Meldung bei kaputtem Pattern.
- **Ordner-Suche** (`FolderSearch` + `Task.detached`): Treffer pro Datei, Click/CMD+G öffnet die Ziel-Datei automatisch. Recent-Folders-Persistenz (UserDefaults), Dateityp-Filter (~40 Textformate), Binärdatei-Schutz (BOM vor Null-Byte-Heuristik).
- **Navigation:** CMD+G / CMD+SHIFT+G (Treffer vor/zurück, Wrap-around), CMD+J Zu-Zeile-Springen (`GotoLineParse`, versteht `42` und `42:8`).
- **Apply-Sicherheits-Gate** (`ApplyEngine`): Dry-Run-`plan(...)` ohne Datei-Zugriff; Schreibseite atomar via `FileManager.replaceItemAt` mit SHA-256-Backup unter `~/Library/Application Support/Fastra/undo/`, bit-exaktes `undo(_:)`, Auto-Cleanup > 30 Tage. Folder-Apply mit > 200 MB-Schwellen-Warnung + „Rückgängig". 20 dedizierte Tests.

### Find-Panel-Aufblitzen — deterministisch beseitigt (2026-06-03)
- Bei schnellem CMD+F (Editor fokussiert) blitzte das Editor-Find-Panel manchmal kurz auf, bevor die Reconciliation es schloss. Der Monitor-Reinstall-auf-flagsChanged half nur „meistens" (Race-Condition). **Finaler Fix:** `build.sh` patcht den resolved CodeEditSourceEditor-Checkout so, dass dessen CMD+F-Handler das Panel gar nicht erst öffnet (`showFindPanel()` → `return event`). CMD+F geht ausschließlich an unsere Suchmaske — Aufblitzen unmöglich, unabhängig von der Monitor-Reihenfolge. Reconciliation + Monitor-Reinstall bleiben als Sicherheitsnetz. `--selftest-findbar` pollt jetzt ~1,2 s auf transientes Aufblitzen. (Doku: LESSONS-LEARNED F.9, CLAUDE.md → QA-Strategie.)

### Such-Eingabefelder editierbar + Datei-Drag&Drop (2026-06-03)
- **Find-Feld endlich tippbar:** war ein statisches `Text` mit fest verdrahtetem E-Mail-Demo-Highlight (ignorierte die echte Eingabe komplett) → echtes `TextField`. Das Replace-Feld war nie kaputt; der gemeldete „nicht änderbar"-Befund war Verwechslung mit dem toten Find-Feld daneben (per neuem `--selftest-fields` belegt — prüft beide Felder real auf Editierbarkeit + Tastatureingabe). Inline-Token-Highlighting (tree-sitter) bleibt v0.7.
- **Datei-Drag&Drop in den Editor:** Datei(en) auf den Editor ziehen lädt sie in Tabs (`DropHandling` pur + `onDrop`, Akzent-Rahmen als Feedback). 5 `DropHandlingTests`. (Nicht zu verwechseln mit dem Capture-Group-DnD ins Replace-Feld → v0.7.)
- **Editor-Inhalt beim Tab-Wechsel:** behob latenten Bug (Drop legte Tab an, zeigte aber alten Inhalt) — CodeEditSourceEditor setzt seinen Text nur einmal in `makeNSViewController` und schiebt Binding-Änderungen nicht zurück. Fix: SourceEditor per `.id(activeTab.id)` an die Tab-ID koppeln → Neuerzeugung beim Tab-Wechsel lädt den neuen Inhalt (galt auch für Folder-Treffer-Klicks). Regressions-Test `--selftest-tabswitch`.
- **„Ordner hinzufügen…":** toter Button verdrahtet — NSOpenPanel mit Mehrfach-Auswahl, neue Ordner landen oben + aktiviert, dedupliziert (`Workspace.prependingFolders`, 5 `FolderAddTests`).
- Info.plist-Version 0.1.0 (verwaist) → 0.6.0.

### Plain-Text-Modus: Replace-String jetzt wirklich literal (2026-06-03)
- **Latenter Bug:** Bei abgeschaltetem RegEx-Modus war die Find-Seite korrekt literal (escapt via `buildRegex`), die **Replace-Seite aber nicht** — `BufferSearch.find` und `ApplyEngine.planSingle` reichten den Replace-String immer als RegEx-Template an `NSRegularExpression.replacementString`. Ein Plain-Text-Replace wie `$5.00` oder `C:\neu` wurde als (leerer) Backref bzw. Escape-Sequenz gedeutet — Datenverfälschung, die dem dokumentierten `SearchOptions.replace`-Vertrag widersprach.
- **Fix:** zentraler `ApplyEngine.replacementTemplate(for:)` — RegEx-Modus reicht roh durch, Plain-Modus neutralisiert `$`/`\` via `NSRegularExpression.escapedTemplate`. Beide Such-Pfade nutzen ihn (Single Source). 5 neue Tests (`BufferSearchTests`, `ApplySafetyTests`), 126/126 grün.

### Sprint-Etappe 1 — v0.6-Abschluss (2026-06-11, Branch `sprint_to_v1`)
- **Gesamt-Treffer-Cap für die Ordner-Suche** (Freeze-Schutz): `FolderSearch.find` bricht dateiübergreifend sauber ab, sobald 10.000 Treffer erreicht sind — keine weiteren Dateien werden gelesen. Kein silent truncation: oranger Hinweis-Streifen in der Maske („Trefferliste auf 10.000 gekappt — Suchbegriff verfeinern."). 3 neue FolderSearchTests.
- **`--selftest-search`** (neu): treibt Workspace + SearchRunner End-to-End — Buffer-Scope (bekannter Text, Treffer-Anzahl + Zeile/Spalte des ersten Treffers), Live-Ordner (echter Temp-Ordner, Debounce-Polling, `folderTotalMatches`) und Negativ-Pfad. Fängt die „0 Treffer trotz vorhandener"-Klasse, die reine Unit-Tests nicht sehen.
- **`--selftest-contrast`** (neu): Weiß-auf-weiß-Wächter — sammelt alle `NSTextField` in Such- und Hauptfenster ein und prüft Textfarbe gegen effektiven Hintergrund (WCAG-Luminanz, Schwelle 2.0). FAIL bei 0 geprüften Feldern (Test-Selbstschutz). Grenze: SwiftUI-`Text`-Views bridgen nicht immer zu `NSTextField` — der Test fängt primär die Eingabefeld-Klasse des ursprünglichen Dark-Mode-Bugs.
- **Demo-Inhalt nur noch beim ersten Start:** `DemoData.consumeFirstLaunch` (UserDefaults-Flag) — der allererste Start lädt wie bisher Demo-Tab + vorbelegtes E-Mail-Pattern (Interview-Erkenntnis 4: leerer Start verhindert Einstieg), jeder weitere Start beginnt mit leerem unbenanntem Tab ohne Pattern. Selbsttest-Läufe nutzen eine isolierte, pro Lauf geleerte UserDefaults-Suite — deterministisch und ohne das echte Erststart-Flag zu verbrauchen. 3 neue FirstLaunchTests.
- **Gutter-Dimmen → v1.1 verschoben:** `GutterView.backgroundColor` ist in CodeEditSourceEditor `internal`; ein sechster Checkout-Patch für einen Nice-to-have wäre unverhältnismäßig (Entscheidung in `_log/decisions.md`).

### `--selftest-cmdw` entflaked (2026-06-04)
- Der CMD+W-Schließen-Selbsttest schlug sporadisch fehl (häufiger im Release). Ursache war nicht die Funktion — CMD+W schließt die Suchmaske zuverlässig — sondern der Test selbst: er prüfte den Fenster-Zustand einmal nach fixen 0,6 s. Schloss das Fenster geringfügig später, gab es einen falschen FAIL. Fix wie beim Findbar-Test: App via `NSApp.activate` nach vorn holen (CMD+W routet nur ans Key-Window) und über ~1,5 s engmaschig pollen (`pollForClose`) — PASS, sobald das Fenster unsichtbar wird. Verifiziert: 12/12 PASS (alle Tick 1, schließt < 30 ms), übrige Selbsttests weiter grün.

---

## [v0.5] — 2026-05-27

Etappe „Suchmasken-Konzept umsetzen: Datenstruktur + Vorlagen". (Der
Abschnitt „v0.6-Vorbereitung — Apply-Sicherheits-Gerüst" weiter unten
gehört streng genommen schon zu v0.6 — historisch hier protokolliert.)

### Behoben
- **Zombie-Find-Bar bei CMD+F (deterministisch behoben):** Der „Zombie" ist CodeEditSourceEditors eigenes Find-Panel (interner keyDown-Monitor bei fokussiertem Editor). Die Reihenfolge konkurrierender NSEvent-Monitore ist nicht zuverlässig steuerbar. Fix: Wir beobachten `editorState.findPanelVisible` (vom Editor zurückgeschrieben) — wird es `true`, setzen wir es sofort `false` (Panel schließt) und öffnen stattdessen unsere Suchmaske. Verworfen: NSApplication-Subclassing zur sendEvent-Interception (ersetzt unter SwiftUI die interne `AppKitApplication` → ganze App maus-tot) und Monitor-Reihenfolge-Tricks (flaky).
- Neuer In-App-Selbsttest `Fastra --selftest-findbar` (`SelfTest.swift`): postet echtes CMD+F im laufenden App-Prozess und prüft, ob das Editor-Find-Panel auftaucht. Fängt genau die App-weite Event-Bug-Klasse, die reine Unit-Tests nicht abdecken.

### Element-Picker
- `[+]`-Button neben dem Find-Feld öffnet ein Popover mit kategorisierten RegEx-Bausteinen (Anker · Zeichenklassen · Zeichengruppen · Quantifizierer · Gruppen), jeder mit Klartext-Hinweis. Auswahl hängt den Token ans Find-Pattern an. Pure Daten in `RegexElements`, abgedeckt durch `RegexElementsTests` (keine leeren Felder, eindeutige Symbole, einfügbare Token kompilieren). Inline-Autocomplete (`\` `[` `(`) folgt später.
- Popover-Lesbarkeit: Symbole in lesbarem Blau (statt Gelb) auf opakem Hintergrund.

### Footer (Cursor & Statistik)
- Cursor-Position live im Footer: Label kompakt „Z … · Sp …". Bei Selektion wird die *bewegte* Kante (am Mauszeiger) gezeigt — über eine Anker-Heuristik, da `CursorPosition` keine Zieh-Richtung liefert. Aktualisiert dynamisch beim Ziehen in beide Richtungen.
- Footer wird gedimmt (45 % Deckkraft), wenn das Hauptfenster nicht vorn ist (Suchmaske/andere App) — statt Inhalte auszublenden (BBEdit-Verhalten). Editor behält seine Cursor-Position.
- Footer-Statistik (Zeichen/Wörter/Zeilen) bezieht sich auf die Selektion, falls eine besteht, sonst auf die ganze Datei (mit „Sel"-Marker). Berechnung läuft asynchron auf einem Hintergrund-Thread (Generation-Token verwirft veraltete Ergebnisse) — blockiert große Dateien nicht.

### Regressions-Schutz (Tests)
- Shortcut-Routing in reine, getestete Funktion `KeyRouting.route` extrahiert — `sendEvent` und der Fallback-Monitor nutzen dieselbe Logik (keine Divergenz mehr).
- Footer-Logik (bewegte Kante, Statistik) in pure Helfer `CursorFooter` / `DocumentStats` extrahiert.
- Find-Bar-Abwehr (`disableFindBars`, `purge`, `isFindRelated`) testbar gemacht.
- Neue Test-Suites `KeyRoutingTests`, `FooterLogicTests`, `FindBarSuppressionTests` — Gesamtsuite 30 Tests, < 0,1 s.
- Manuelle Smoke-Checkliste + Root-Cause in `AGENTS.md` (Abschnitt QA-Strategie) dokumentiert.

### Hinzugefügt
- `Patterns/Pattern.swift` — `PatternTemplate`-Datenstruktur mit `PatternCategory`, `groupLabels`, `defaultReplacement`.
- `Patterns/BuiltInPatterns.swift` — 16 kuratierte RegEx-Vorlagen in 4 Kategorien (Identifikatoren, Datum & Zeit, Text-Strukturen, Zahlen) inkl. Dateipfad-Trennung (Ordner + Dateiname).
- `Tests/FastraTests/PatternTests.swift` — Swift-Testing-Suite mit 7 Test-Suites: Compile-Check, Example-Match, Group-Label-Konsistenz, ID-Eindeutigkeit, Replacement-Ref-Validität, Kategorie-Filter-Konsistenz. ~50 Test-Cases, < 5 ms.
- Test-Target `FastraTests` in `Package.swift`.
- Detail-Spezifikation des Suchmasken-Konzepts (Element-Picker hybrid, Vorlagen-Strategie offen, Debounce-Werte, Detail-Bereich fest unten) im PM-Dokument festgeschrieben.
- Test-Policy in `AGENTS.md`: selbstständige Test-Initiative, Manuell-Tests aktiv anstoßen, Automatisierung im Rahmen ohne Rückfrage.

### Geändert
- `build.sh` SwiftLint-Plugin-Patch für CodeEditSourceEditor von sed auf perl umgestellt — das sed-Multiline-Pattern brach unter macOS mit neuerer CESE-Version. Perl-Variante ist robuster.
- Git-Tags für v0.1, v0.2, v0.3 nachträglich auf die korrekten Commits gesetzt (CHANGELOG-konform).

### Suchmasken-Layout (Grobschnitt, statisch — Logik in v0.6/v0.7)
- Vollständiges Maskenlayout in SwiftUI: Vorlage-Dropdown (immer aktiv, aktiviert RegEx automatisch), Suchbereich-Pills mit Tooltips, Find-Feld mit Token-Highlighting + Element-Picker-Stub, Such-Optionen-Toggle-Zeile (RegEx / Groß=klein / Ganzes Wort / Wrap-around), Replace-Feld, Capture-Group-Pills, Sofort-Trefferliste mit Datei-Gruppierung, „Treffer kopieren"-Button, Pfeil-Navigation, Treffer-Detail mit farbigen Group-Highlights, Action-Zeile (Abbrechen · Vorschau der Änderungen · Alle ersetzen).
- Suchmaske als eigenes normales NSWindow (kein Floating-Panel) via `SearchPanelController`. Hauptfenster bleibt bedienbar. Position und Größe persistieren via `setFrameAutosaveName`.
- Wachsende Maske: Bei Scope „Ordner" klappt animiert ein Bereich mit Recent-Folders-Liste auf (Checkbox + Minus-Button), „Ordner hinzufügen…", Dateityp-Filter („Bekannte Textformate" / „Alle Dateien"). Bei „Datei"/"Geöffnet" bleibt kompakt.
- Mindestgrößen knapp gehalten: kompakt 424 px (~3 Treffer), Ordner 624 px (~4 Treffer), Breite ≥ 640 px. Window wächst beim Scope-Wechsel automatisch, schrumpft nie. On-Screen-Validierung schützt gegen Off-Screen-Frames aus Multi-Monitor-Setups.
- Diff-Panel aus dem Hauptfenster entfernt — Editor nimmt 100 % ein. Wiederkehr in v0.9/v1.1+.

### Tastatur
- CMD+F öffnet im Datei-Modus, CMD+SHIFT+F im Ordner-Modus, ESC blendet aus.
- **CMD+W** schließt die Suchmaske, wenn sie vorn ist (sonst schließt es wie gewohnt den aktiven Tab). Routing in `KeyRouting`, abgedeckt durch Unit-Test + In-App-Selbsttest `--selftest-cmdw`.

### v0.6-Vorbereitung — Apply-Sicherheits-Gerüst
- `FileScanner.isBinary` / `isBinaryFile` — Null-Byte-Heuristik (8000-Byte-Fenster wie Git) für den Binär-Schutz; liest nur den Dateianfang.
- Reproduzierbarer Test-Korpus (`Tests/FastraTests/Support/TestCorpus.swift`): 10 Dateien mit verschiedenen Encodings (UTF-8, Latin-1, UTF-16LE+BOM, Win-1252), Line-Endings (LF/CRLF/CR), leer und 2 Binärdateien.
- `ApplySafetyTests`: grüne Bausteine (Binär-Erkennung inkl. dokumentiertem UTF-16-Sonderfall, Line-Ending-Erkennung, Korpus-Integrität) plus `withKnownIssue`-Markierung für das noch offene Apply-Gate (Dry-Run, Byte-Vergleich, mtime-Unverändertheit, atomare Writes, bit-exaktes Undo). Noch kein Apply-Code.
- **Apply-Engine Dry-Run-Stufe** (`Sources/Fastra/ApplyEngine.swift`): pure `ApplyEngine.plan(files:options:)`-Funktion, die Such-/Ersetzen-Pläne berechnet ohne eine einzige Datei zu verändern. Modell-Typen: `SearchOptions`, `ReplacePlan`, `PlannedFileChange`, `PlannedMatch`, `SkipReason`. Encoding bleibt erhalten (BOM-Erkennung vor Null-Byte-Heuristik → UTF-16 wird nicht fälschlich als binär verworfen). Binärdateien landen als `.binary`-Skip im Plan, niemals stillschweigend. Ungültige RegEx → alle Dateien `.invalidPattern`, kein Apply möglich.
- 12 neue Dry-Run-Tests in `ApplySafetyTests`: mtime-Unverändertheit, Treffer-Vollständigkeit, Binär-Skip, UTF-16-Round-Trip mit BOM, Latin-1-Byte-Erhalt, Leere-Datei-Idempotenz, CRLF-Erhalt, Plain-Text-Meta-Escape, ungültige RegEx, Case-Sensitivity, Whole-Word, Capture-Backref-Auflösung.
- **Apply-Engine Schreibseite + Undo**: `ApplyEngine.apply(plan:backupRoot:cleanupOlderThan:)` schreibt pro Datei atomar via `FileManager.replaceItemAt(_:withItemAt:)`. Vor jedem Apply wandern die Original-Bytes aller zu verändernden Dateien in einen Session-Ordner unter `~/Library/Application Support/Fastra/undo/session-<ISO-ts>-<uuid8>/` — schlägt der Backup-Schritt fehl, wird nichts geschrieben. Manifest (`manifest.json`) mit SHA-256-Hash jeder Original-Datei. `ApplyEngine.undo(_:)` spielt das Backup atomar zurück (Hash-Check vor Restore). `ApplyEngine.cleanupBackups(maxAge:)` läuft automatisch vor jedem Apply und löscht Session-Ordner älter als 30 Tage (konfigurierbar). Fremde Dateien im Backup-Root bleiben unangetastet.
- 8 Schreib-/Undo-Tests in `ApplySafetyTests`: newBytes werden geschrieben, Backup enthält Original-Bytes mit korrektem Hash, bit-exaktes Undo über mehrere Dateien, fremde Dateien unverändert (Inhalt + mtime), Plan mit invalidPattern wird abgelehnt, Manifest-Round-Trip, Cleanup entfernt alte Sessions ohne fremde Ordner anzufassen, keine Temp-Datei-Leichen neben Originalen. Gesamtsuite 60/60 grün, <0,1 s.
- CMD+F-Routing über NSApplication-Subklasse `FastraApplication`, die `sendEvent` überschreibt — vor jeder Key-Equivalent-Verarbeitung. Beendet einen langen Eskalations-Pfad (Local-Monitor → Find-Menü-Purge → NSTextView-Find-Bar deaktivieren → schließlich NSApp-Subklasse).
- `CommandGroup(replacing: .textEditing) { }` plus aktive Bereinigung der Edit-Menü-Hierarchie um find-bezogene Selektoren (`performTextFinderAction:`, `performFindPanelAction:`).

### Build
- `Fastra.app`-Bundle aus `build.sh` heraus — Menüleiste funktioniert (CMD-Shortcuts mussten sonst durchs Terminal).
- `build.sh` killt laufende Fastra-Instanz vor dem Build (verhindert halb-überschriebene Binaries).

### Geändert
- „Groß-/Kleinschreibung" → „Groß = klein" (kompakter Label, Bedeutung invertiert via abgeleitetem Binding, Tooltip erklärt).
- Alle Optionen-Toggles mit `.fixedSize(horizontal: true)` gegen mehrzeiligen Umbruch.

### Offen in v0.5 (Implementierung)
- Element-Picker als Popover-Komponente (`[+]`-Button neben Find-Feld).
- Token-Snap-Logik (Mapping Detail-Selektion → RegEx-Tokens) — Knochenarbeit.
- Cursor-Position im Footer durchreichen.
- Demo-Inhalt / Beispiel-Pattern beim ersten Start.

### Maskenlayout-Grobschnitt
- `FloatingSearchDialog` jetzt mit allen statischen Bausteinen aus dem Konzept: Vorlage-Dropdown (immer aktiv, schaltet RegEx automatisch ein), Such-Optionen-Toggle-Zeile mit Tooltips, Trefferliste mit Datei-Gruppierung, Treffer-Detail-Bereich mit farbigen Group-Highlights.
- **Wachsende Maske:** Bei Scope „Ordner" klappt animiert ein Bereich mit Recent-Folders-Liste (Checkbox + Minus-Button), „Ordner hinzufügen…"-Button und Dateityp-Filter („Bekannte Textformate" / „Alle Dateien") auf. Bei „Datei" und „Geöffnet" bleibt die Maske kompakt.
- **Draggable Floating Panel** via `NSPanel` mit `.nonactivatingPanel`-Style — Hauptfenster bleibt während der Suche bedienbar.
- **„Treffer kopieren"-Button** (Clipboard-Icon) links der Navigations-Pfeile: alle Treffer LF-getrennt ins Clipboard. Roh, ohne Dedup. Voller Extrahieren-Dialog auf v1.1+.
- **„Projekt"-Scope aus v1.0 entfernt** (Variante B): Definition noch offen, kommt in v1.1+ zurück. Nur noch drei Tabs: Datei / Geöffnet / Ordner.

### Geändert
- **Vorschau der Änderungen** (vormals „Preview"-Button) als Stub stehen gelassen — die ausgewachsene Side-by-side-Diff-Implementierung verschoben auf v0.9 oder v1.1+, weil die Sofort-Trefferliste in der Maske den primären Bedarf weitgehend erfüllt. Entscheidung über endgültigen Verbleib des Buttons nach Nutzer-Feedback.

### Konzept-Erweiterungen (2026-05-26)
- Such-Optionen als BBEdit-Stil-Toggles in der Suchmaske (Abschnitt B.5 im Suchmasken-Konzept). **Default `RegEx = aus`** — Haltung: „Editor mit RegEx-Superkraft", nicht „RegEx-Tool, das auch suchen kann".
- Tooltips für **alle** Schalter, deutsch formuliert.
- BBEdit als Referenz-Editor bei UI-Zweifeln (`AGENTS.md`/Zusammenarbeit).
- Wettbewerbs-Positionierungs-Tabelle in `AGENTS.md`: drei Alleinstellungen identifiziert (geführte Capture-Group-Def, Capture-Group-DnD, Markdown Smart-Paste).

---

## [v0.4] — 2026-05-26

Etappe „Projektdoku konsolidiert, Suchmasken-Konzept gestartet".

### Hinzugefügt
- `Produktmanagement/Suchmasken-Konzept-v1.0.md` — verdichtete PM-Beschreibung des erweiterten Suchmasken-Konzepts (Element-Dropdowns, Vorlagen-Picker, Sofort-Treffer in der Maske, Treffer-Detail-Bereich mit Token-Snap für Capture-Group-Definition).
- `CHANGELOG.md` (diese Datei).
- Versions-Header in `AGENTS.md`.
- Selbstständige Versionierungs- und Auto-Commit-Policy in `AGENTS.md`.
- Abschnitte „Brand & Visuelles", „Funktionsumfang v1.0", „Daten-Fluss", „v1.1+ Roadmap", „QA-Strategie", „Monetarisierung" in `AGENTS.md` (zuvor nur im Blueprint).

### Geändert
- Tone of Voice präzisiert: dezenter Humor nur in Name, Icon und ggf. Über-Dialog — nicht in der normalen GUI.
- Dark Mode auf v1.1+ verschoben, kein eigenes Akzentfarben-System für v1.0 (System-Accent reicht).
- Designentscheidungen „On-demand Preview als Default" und „Inline-Gruppen-Highlighting statt Tray" wieder auf „offen" gesetzt — hängen am Suchmasken-Konzept.
- Phasen-Tabelle um Scope-Spalte erweitert.
- Todos neu nach Versionen `v0.5` bis `v1.0` einsortiert.

### Entfernt
- `Fastra_Blueprint_V2.md` aus dem Root — nach `Archiv/Fastra_Blueprint_V2-archiviert.md` verschoben. Inhalte vollständig in `AGENTS.md` überführt.
- Interne Marketing-Notiz — passt nicht zum gewünschten seriösen Tone.
- Gold-Gelb-Akzent als Pflicht-Designtoken.
- `CLAUDE.md` aus dem Root (war bereits gelöscht, jetzt im Commit nachgezogen).

---

## [v0.3] — 2026-05-22

Etappe „AGENTS.md als agent-agnostische Single Source of Truth".

### Hinzugefügt
- `AGENTS.md` als zentrales Projektdokument für Tech-Stack, DNA, Roadmap und Erkenntnisse — modell- und agent-unabhängig.

### Commit-Referenz
- `442ad7a` — docs: add AGENTS.md as agent-agnostic single source of truth

---

## [v0.2] — 2026-05-21

Etappe „Nutzer-Research und Zielgruppen-Update".

### Hinzugefügt
- Nutzerinterviews in ein einheitliches Format migriert.
- Zielgruppen-Analyse und Discovery-Dokumente aktualisiert.

### Commit-Referenz
- `a25addc` — feat: migrate user interviews + update target-group docs

---

## [v0.1] — 2026-05-21

Initiale Etappe.

### Hinzugefügt
- Projekt-Baseline mit Ordnerstruktur.
- Drei Prototyp-Varianten (Variante-1 Vorschau, Variante-2 Keyboard, Variante-3 Mac-Native).
- Phase 1 (Shell & Styling) und Phase 2 (Editor + Datei-I/O) auf Variante-1.

### Commit-Referenz
- `7506baa` — chore: initial commit — project baseline with folder cleanup
