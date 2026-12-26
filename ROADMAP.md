# Fastra — Roadmap

Hier stehen nur offene Produktarbeit und bewusst zurückgestellte Grenzen.
Erledigte Arbeit und historische Entscheidungen stehen in
[CHANGELOG.md](CHANGELOG.md).

## Linux-Kapazität und Abnahme

- **Weitere Grenzen im echten Ablauf prüfen.** Ab 1.243.39 erklären beide
  Pakete die Ausgabegrenze der Textsuche im Git-Verlauf. Das 15-Sekunden-
  Limit wurde an 30.000 Commits in beiden Paketen erreicht. Der Git-Graph
  zeigt auf beiden Plattformen bis zu 200 Commits. Linux erklärt beim
  historischen Dateivergleich die Datei- und Rechengrenzen. Ab 1.243.51
  unterstützt die Linux-Ordner- und Projektsuche 8 MiB je Datei. In beiden
  Paketen sind Ersetzung und Rücknahme an dieser Größe geprüft. Ab 1.243.53
  erklärt Linux auch die Grenze von 8 MiB für den vorgeschlagenen Text und
  verweigert bei Überschreitung den gesamten Schreibvorgang. 1.243.54
  erklärt auf beiden Plattformen das tatsächlich erreichte gemeinsame
  Vorschau-Budget. Vier 8-MiB-Dateien wurden von beiden Paketen verarbeitet,
  Linux auch sieben. In 1.243.59 kosteten sieben Vergleiche unter Linux
  1,71 Sekunden, der vollständige GTK-Seitenaufbau 26,30 Sekunden.
  In 1.243.60 verkürzte sich die sichtbare Prüfung aller sieben Seiten
  von 34,55 auf 31,69 Sekunden. Ab 1.243.62 nutzt GTK bei ähnlichen
  vollständigen Textfassungen ohne Zeilenzuordnung das vorhandene Layout
  weiter. Der vollständige Neuaufbau stärker abweichender Fassungen
  bleibt ein Ansatzpunkt. Vollständige Texte und die Bindung an den geprüften
  Auftrag gehören zur Abnahme.
  [Messungen und Grenzen](docs/TECHNICAL-DATA.md#wiederverwendung-des-textlayouts-unter-linux-mit-124362) · [Git-Graph und Objektvergleich](docs/TECHNICAL-DATA.md#git-graph-und-historischer-dateivergleich-ab-124345) · [Linux-Abnahmematrix](docs/linux-port/F00-MATRIX.md)

## Schreiben und Änderungen prüfen

- **Markdown-Quelltreue und lokale Ausgabe weiter prüfen.** Ab 1.243.26
  erzeugt der HTML-Export auf beiden Plattformen wiederholbar dieselben
  Bytes je Paket. Quelle und Schreibmodus behielten Tabelle, Link und Bild.
  Der Wechsel zurück zur Quelle enthielt genau die visuelle Texteingabe.
  Eine längere Quelle mit 96 Tabellen, eindeutigen Ankern und relativen
  Verweisen wurde vollständig exportiert. Im PDF-Druck fehlen die Linkziele
  auch unter WebKitGTK 2.54.3. Auf dem Mac funktionieren externe Linkziele;
  der Abschnittslink braucht eine echte PDF-Zielposition. Die Linux-Probe
  wiederholen, sobald eine verfügbare Runtime die PDF-Linkannotationen
  unterstützt. Der Wechsel
  des letzten Absatzes zur Überschrift erhält den Dateischluss. Ab 1.243.46
  bleiben auch die Leerzeilen beim Nummerieren einer Liste vor einer
  Linkdefinition erhalten. 1.243.55 bewahrt beim Nummerieren eines
  verschachtelten Listeneintrags die übrigen Aufzählungszeichen und die
  benachbarte Tabelle bytegleich. Ab 1.243.60 erhält auch das Ausrücken
  des letzten einzeiligen Eintrags einer mit `7)` beginnenden Unterliste
  die ursprünglichen Zeilen, wenn sie sich eindeutig zuordnen lassen.
  Die Quelltreue komplexerer Listen mit Fortsetzungszeilen bleibt offen.
  [HTML-Export](docs/TECHNICAL-DATA.md#lokaler-markdown-export-ab-124326) · [PDF-Linkprüfung](docs/TECHNICAL-DATA.md#linkziele-im-markdown-pdf-druck)
- **Aktuelle Leistung belegen.** Auf beiden Plattformen bis zu denselben
  sichtbaren Zuständen messen. Priorität haben der bedienbare visuelle
  Markdown-Editor, die vollständige Ersetzungsvorschau und der navigierbare
  Git-Diff. Den Korpus und die Messgrenzen zusammen mit den Zeiten festhalten.

## 4D-Projekte

- **Weitere lokale Komponenten bei 4D-Projektdiagnosen.** Ab 1.243.25 prüfen
  beide Pakete gespeicherte Methoden mit direkt installierten interpretierten
  `.4dbase`-Komponenten. Die Befunde sind nach Datei gruppiert und binden den
  Quellsprung an den geprüften Stand. Ab 1.243.61 funktioniert das auf
  macOS auch bei Projekten unter `/tmp`. Bei einer ausschließlich per
  `dependencies.json` deklarierten Nachbarkomponente meldet tool4d 21.2
  den freigegebenen Methodenaufruf auf beiden Plattformen als Fehler.
  Diese Auflösung und Projekte mit mehr als 2.000 Quellen bleiben offen.
  [Abnahme der 4D-Projektprüfung](docs/TECHNICAL-DATA.md#4d-projektdiagnosen-ab-124325)
  [Lokale Komponenten deklarieren](https://developer.4d.com/docs/21/Project/components)

## Linux-Portierung

Abläufe und nutzbare Größen an die Mac-Version angleichen. Die
Mac-Aufteilung von Hauptfenster und Suchfenster ist die Grundlage. Noch offen
sind die übrigen Werkzeugfenster und die abschließende Schriftangleichung.
Die [getrennten Größen für Oberfläche und Dokumenttext](docs/linux-port/F07-SOURCE-APPEARANCE.md#getrennte-größen-ab-12250) sind angebunden.
Die [appweite Wahl installierter Quellschriften](docs/linux-port/F07-SOURCE-APPEARANCE.md#appweite-quellschrift-ab-12210) ist angebunden.
Die [appweite Wahl von Automatisch, Hell und Dunkel](docs/linux-port/F07-SOURCE-APPEARANCE.md) erfasst auch bereits geöffnete Markdown- und Rich-Ansichten.
Die getrennten Lesewege für Vergleiche, Referenzprüfungen und visuelle Vorschauen
sowie vollständige schreibgeschützte Quelltext-Tabs sind im [Dokumentvertrag](docs/linux-port/F07-DOCUMENTS.md#reine-lesegrundlage-ab-12180) beschrieben.
Die freiwillige [Sitzungssicherung solcher Tabs](docs/linux-port/F07-DOCUMENTS.md#sitzungsreferenzen-ab-12200)
liest bei der Wiederherstellung den aktuellen Plattenstand erneut schreibgeschützt.
Die automatische [Wiederherstellung gespeicherter Dateipfade und Fenster](docs/linux-port/F07-DOCUMENTS.md#automatischer-startzustand-ab-12340) ist angebunden; ungesicherte Inhalte bleiben der getrennten freiwilligen Entwurfssicherung vorbehalten. Projektbezogene Wiederverwendung vorhandener Fenster bei zusätzlichen Öffnungsaufträgen bleibt offen.
Die übrigen offenen Unterschiede sind keine akzeptierten Plattformausnahmen.
Referenz und Linux mit gleichen Daten in Deutsch/Englisch, hell/dunkel sowie
bei Mindestbreite und breit vergleichen; Funktionsprüfungen ersetzen die
visuelle Abnahme nicht. Native Systemschriften, Dateiauswahl und vom
Fenstermanager bestimmte Fensteraktionen bleiben einzeln zu bewerten.

Die Linux-Version hat eine eigene GTK-Oberfläche und nutzt schrittweise
einen gemeinsamen Rust-Kern mit der nativen Mac-App. Entscheidungstests, Arbeitspakete und Abnahmekriterien stehen im
[Linux-Umsetzungsplan](docs/LINUX-PORT.md). Die Zusammenarbeit mit Poor Man's Text
läuft über dessen lokale CLI. Die isolierte Entscheidungsphase ist im [Entscheidungsbericht](docs/LINUX-DECISION.md)
festgehalten. Offen sind insbesondere vollständige Markdown-Parität,
die Verträglichkeit externer
4D-Enginekomponenten, vollständige Mehrdatei-Parität über die dokumentierten
Linux-Limits hinaus sowie Desktop-/IME-Abnahme. Der jeweils implementierte Umfang und
seine konkreten Grenzen stehen in der [Linux-Abnahmematrix](docs/linux-port/F00-MATRIX.md).

Die [mehrsprachige Syntaxfaltung](docs/linux-port/F07-FOLDING-FOUNDATION.md)
ist ab 1.217.0 im Linux-Editor angebunden, mit unabhängigen Ausschnitten und
gebundenen Hintergrundplänen. Die konkrete Absatz-/Platzhaltergrenze des nativen
Renderers ist dort beschrieben; die abschließende optische Gesamtabnahme bleibt
offen.

Die [gemeinsamen Druckvorgaben und hellen Syntaxfarben](docs/linux-port/F14-PRINTING.md#gemeinsame-druckvorgaben-ab-12350) sind angebunden. Vollständige Druckdekoration, Papierformat-Menü, Vektor-PDF-Druck und die dort belegte Unicode-Zuordnung des WebKit-/Skia-PDF-Backends bleiben offen.

Allgemeine native IME-Transaktionen einschließlich Preedit, Surrounding-Delete
und Cancel sowie Custom-Indenter, Tab-/Snippet- und AT-SPI-Folgen sind weiter
offen. Die nachgewiesenen einzelnen [nativen Editverträge](docs/linux-port/F01-NATIVE-EDIT-PLANS.md)
ersetzen diese Garantie nicht. Systempakete bleiben ohne feste Umbruchspalten
und ohne den privaten Vorprüfungsvertrag; der zusätzliche eigene Toolkitpfad
ist eine bewusste optionale Produktvariante. Kandidatenfenster-IME, vollständige
Screenreader-, Wayland- und weitere Treiber-/Distributionsabnahme fehlen noch.



## Editor-Erweiterungen


## Code-Erklärungen und Skriptbarkeit: weitere Etappen

- Ab 1.243.20 öffnet eine aus dem Projektmenü geladene Erklärung eine
  ausdrücklich gewählte Projektdatei an der erklärten Stelle, wenn die
  Originalbytes und der Editorpuffer übereinstimmen. Andere Bytes öffnen
  einen Vergleich mit der gespeicherten Fassung. Offen sind eine gezielte
  Auswahl der neuen Zielstelle direkt aus diesem Vergleich sowie portable
  Erklärungen mit bereits hinterlegtem, prüfbarem Projektpfad.
  [Abnahme auf Mac und Linux](docs/LOCAL-CONTROL.md#gespeicherte-codefrage-ab-11290)
- Ab 1.243.29 öffnen Agenten und Nutzer ein [lokales Commit-Review](docs/COMMIT-REVIEW.md)
  in einer eigenen schreibgeschützten Sitzung. Die bestehende Steuerung meldet
  den ersten Befund erst als bereit, wenn seine Markierung sichtbar ist.
  Das Paket bindet den Checkout, Parent und Commit, Blob-IDs und Prüfsummen.
  Die Wiedergabe funktioniert nach Fortschritt des Branches und nach einem
  Neustart ohne LLM.
- Portable Pakete für weitere Checkouts brauchen eine überprüfbare
  Neuzuordnung der Quellen. Weitere Fensteranordnungen und ein gesonderter
  Erklärbereich bleiben mögliche Erweiterungen. Freie Desktop-Texteinblendungen
  sind vorerst ausgeklammert.
- Kleine App-Größe erhalten: native vorhandene Komponenten nutzen, keine
  KI-Runtime oder Medienpakete bündeln; Größenänderungen je Etappe messen.
- Weitere Skriptbefehle nach tatsächlichem Nutzen ergänzen. Schreibende
  Automatisierung bleibt eine gesonderte Etappe mit vollständiger Vorschau
  und den bestehenden Apply-Prüfungen.

Ziele, Schnittstellen-Etappen und Abnahmekriterien stehen in
[Code-Erklärungen und Automatisierung](docs/CODE-EXPLANATIONS.md).
Der gespeicherte Codefrage-Player mit lokalen UTF-8-Snapshots ist ab 1.129.0
vorhanden. Ab 1.129.1 bestehen die installierte deutsche AppleScript- und
englische JXA-/CLI-Abnahme, echte Prozessneustarts und die Sichtprüfung bei
400/900 pt. Auch die tatsächliche Maus-/Umschalt-Pfeil-, Menü- und
⌘W-Abnahme besteht in beiden Sprachen; zwei dirty Arbeitsfenster und ihre
Einstellungen bleiben dabei unverändert.
Die historische Timeout-Ursache wird getrennt weiter diagnostiziert.

## Jetzt

- **Schwankende macOS-Selbsttests eingrenzen (2026-12-18).**
  Bei `tabsearchmemory` fehlte vereinzelt schon vor dem ersten Suchsprung
  der Einfügepunkt, obwohl der Editor First Responder war. Ein anderer
  Lauf bestand alle 48 Wechsel. `loadperf` maß auch ohne gleichzeitigen
  Swift-Test 422 ms Hauptthread-Pause bei einer Grenze von 250 ms.
  `diffnowrap` meldete einmal 7 % abweichende Bildpunkte und im Einzellauf
  0 %. Fenstergröße, abgeschlossenen Layoutdurchlauf und Cursorzustand beim
  Laden erfassen. Bei diesen Fehlern gab es keine Systemton-Anfrage.

- **Intermittierende Markdown-Tooltips eingrenzen.** Die Formatierungsbuttons
  besitzen Hilfetexte; der Auslöser für zeitweise ausbleibende Tooltips im
  WYSIWYG-Modus ist noch nicht reproduzierbar belegt.

- **Bild direkt nach dem Ausschneiden wieder einfügen (macOS, 2026-12-17).**
  In der [GitHub-Prüfung](https://github.com/DanielMuellerIR/fastra/actions/runs/50107594211)
  fehlte in `cutImageOwnsBytes(false)` der erwartete Verweis auf
  `images/2.png` bis zum Ende der Prüffrist. Das Ausschneiden und die Variante
  mit geschlossenem Quelldokument bestanden. Zwei lokale Gesamtläufe und
  zehn gezielte Wiederholungen mit beiden Varianten blieben unauffällig.
  Bei erneutem Auftreten den Zustand der Bildaktion, die Freigabe der
  Eingabe und das Ergebnis des Einfügens erfassen. Ob der Verweis verspätet
  eintraf oder das Einfügen ausblieb, ist offen.

- **4D-Parameterhilfe/Typeahead: verbliebene Komponenten-/Plugin-Grenzen**
  (verbleibende Grenze nach der Komponentenmethoden-Unterstützung; diese ist mit
  v1.50.0 umgesetzt — Typeahead + Signaturhilfe aus `.4dbase`, `.4DZ` und
  Methodendokumentation, nur geteilte Methoden, Projektmethode gewinnt):
  - **Plugins:** Struktur zuerst am echten Bundle erheben, nichts aus
    Erinnerung raten. **Stand 2026-08-09:** Ein reales Referenzprojekt mit
    `Plugins`-Ordner (enthält `4D InternetCommands.bundle`) ist inzwischen
    lokal verfügbar (privater Pfad, siehe gitignorierte
    `app/soak-test.local`) — die Erhebung kann bei Bedarf starten.
  - **GitHub-Abhängigkeiten:** `Project/Sources/dependencies.json` kann
    Komponenten benennen, die nicht unter `<Projekt>/Components/` liegen
    (z. B. von 4D verwaltete Downloads). Die Makro-Discovery liest bereits
    explizite `path`-Einträge; die Komponenten-Signaturhilfe durchsucht bislang
    nur `Components`/`components`. Der reale Ablageort verwalteter Downloads
    und dessen Einbindung in die Signaturhilfe bleiben offen.
  - **Benannte klassische Parameter:** 4D-Methodendoku kompilierter
    Komponenten deklariert Parameter teils als benannte Variablen
    (`C_LONGINT($pid_i)`) — der Parser zählt ehrlich nur `$N`/`#DECLARE`;
    das Panel zeigt dann `(…)`. Eine Zuordnung benannter Deklarationen zu
    Parameterpositionen wäre Raterei und bleibt bewusst außen vor.
- **Soft-Wrap-Abnahme mit realer Eingabemethode:** Die visuelle Einrückung
  verwendet den gemeinsamen Fragmentkern für Zeichnen, Caret, Klickziele,
  Auswahl, Drag und Minimap. Offen bleiben reale japanische Kandidateneingabe
  und der noch nicht bestätigte IME-Klickfall. Erst einen reproduzierten
  Befund korrigieren; die physische Bedienabnahme bleibt ein eigener Schritt.
- **Wunschpaket 3** (beschlossen 2026-07-18):
  **Alle acht Etappen umgesetzt:** Etappe 1 (Diff-Kern & Datei-Diff
  dual-pane, v1.32.0), Etappe 2 (Git-Diff auf gemeinsamem Renderer,
  v1.33.0), Etappe 3 (Dateinamens-Filter in der Projektansicht,
  v1.34.0), Etappe 4 (tool4d-Ersteinrichtungshilfe, v1.35.0),
  Etappe 5 (4D-Struktur-Hinweise, v1.36.0), Etappe 6
  (4D-Vervollständigung/`.4DForm`-Schema/Export-Transformation,
  v1.37.0), Etappe 7 (Alt-Doppelklick „Gehe zum Ziel“, v1.38.0), Etappe 8
  (4D-Syntaxdiagnosen via tool4d-LSP, v1.39.0).**
  - **Bewusste Grenze des Datei-Diffs:** Eindeutige gemeinsame Zeilen
    teilen große Vergleiche ab v1.133.0 in geordnete Teilbereiche auf.
    Ohne ausreichend passende Anker bleibt das Rechenbudget begrenzt:
    höchstens 30.000 Zeilen je verbleibendem Myers-Bereich und eine
    gemeinsame Arbeitsgrenze für alle Bereiche. Sehr unterschiedliche
    oder stark wiederholte Eingaben können weiterhin ehrlich abgelehnt
    werden; bis zu 200.000 Zeilen je Seite bleiben die Speichergrenze.
- **Wunschpaket 2** (beschlossen 2026-07-18): Alle fünf Etappen sind mit
  v1.27.0–v1.31.0 umgesetzt (Navigation & Chrome, Suchdialog, Sprachmenü
  mit wählbarem 4D, Hilfe samt `help-audit`-Mechanik, assistiertes
  Markdown-Schreiben mit Bild-Paste/-Drop). Das hier ursprünglich
  ausgeklammerte echte WYSIWYG („Schreibmodus“) ist mit v1.132.0 umgesetzt;
  die Darstellungswechsel sind mit v1.132.1 korrigiert und geprüft.
- **Wunschpaket Juli 2026** (beschlossen 2026-07-17): Die sechs Etappen sind
  mit v1.20.0–v1.25.0 umgesetzt. Bewusst offen geblieben:
  - **4D-Farbdetails:** Underline (Konstanten) kennt das CESE-Attributmodell
    nicht; `errors`/`plug_ins`/`member` aus den Farbvorgaben entfallen
    mangels Analyse bzw. Unterscheidbarkeit (siehe Slot-Mapping in
    `EditorView.swift`).

## Weitere 4D-Makrogrenzen

- **4D-Makros: verbliebene Grenzen** — Der Kern ist seit v1.105.0 gebaut
  (Discovery, Menü, native Text-Makros, Komplettieren über die tool4d-Engine
  mit Diff-Vorschau, ⌘#/⌘T). Bewusst offen: Makros mit Zwischenablage-,
  Editor-Auswahl- oder Host-Projekt-Bezug (FileMerge, Sortieren, „Ungenutzte
  Methoden" …) laufen nur im echten 4D-Methodeneditor — headless bräuchte je
  Makro eine code-übergebende Variante wie beim Komplettieren. Ebenfalls
  offen: ein warmer tool4d-Prozess, falls die Kaltstartzeit (real ~3 s) im
  Alltag stört.
  Native Auswahlplatzhalter in Text-Makros funktionieren bereits; die Grenze
  betrifft Makros, deren Ausführung den echten 4D-Editor oder das Host-Projekt
  benötigt.

## Kleine offene Ideen

- **Drucken: weiterhin bewusst gezogene Grenzen** (v1.100.0):
  - Die **gerenderte Markdown-Vorschau hat keine Kopf- und Fußzeile**. Diese
    Seiten setzt WebKit selbst; Seitenzahlen in den Papierrand einer
    WebKit-Seite gibt es ohne eigene Seitenaufteilung nicht. Quelltext-, Hex-
    und Bildausdruck haben sie.
  - **Kein eigener „Als PDF exportieren"-Befehl.** Der Systemdialog kann das
    schon („PDF" unten links), und ein zweiter Weg dorthin wäre nur eine
    weitere Stelle, die vom ersten abweichen kann. Programmatisch nutzt genau
    diesen Weg der `print`-Selbsttest.

- **Markdown-Umwandlung: bewusst offen gelassen** (umgesetzt 2026-07-26 über
  `poormans-text --formats`):
  - Der Formatkatalog wird beim Start vorgewärmt und fünf Minuten
    zwischengespeichert. Wird `poormans-text` in dieser Zeit aktualisiert,
    werden neue Formate nach Ablauf des Caches erneut abgefragt; ein
    Fastra-Neustart macht sie sofort verfügbar. Bewusst so — eine
    Invalidierung über einen Dateiwächter wäre für den Nutzen zu viel
    Maschinerie.
  - Es läuft immer nur eine Umwandlung gleichzeitig; der Befehl ist währenddessen
    gesperrt. Eine Warteschlange lohnt erst, wenn Stapelumwandlung gewünscht ist.
  - Der Katalog fragt nur, ob ein Werkzeug installiert ist, nicht welche
    Eingabeformate dessen Version beherrscht. Ein sehr altes Pandoc könnte
    deshalb erst beim Umwandeln scheitern — dann mit echter Fehlermeldung.

- **Hilfe später hübscher:** Die mitgelieferte Hilfe (Etappe 4 Wunschpaket
  2026-07b) verwendet Markdown, enthält aber keine Ablaufbilder. Screenshots/Illustrationen
  der zentralen Abläufe (Suchmaske, Vorschau→Apply, Git-Seitenleiste) wären
  ein sinnvoller späterer Ausbau.

- **Datenschutz-Erklärung der Markdown-Vorschau: Produktvergleiche bleiben
  bewusst draußen** (Rest der Idee 2026-07-28; der erklärende Abschnitt
  selbst steht seit v1.5x in README und mitgelieferter Hilfe, bewusst ohne
  Produktnamen und Werturteile). Sollte je ein konkreter Vergleich mit
  anderen Werkzeugen gewünscht sein: nur mit eigener, aktueller Messung,
  und dabei zwischen der vorgefundenen Konfiguration und der
  Auslieferungs-Voreinstellung unterscheiden — eine Aussage über die
  Voreinstellung braucht eine frische Umgebung. Die Einzelmessung vom
  2026-07-28 liegt in der privaten Projektdokumentation; ein öffentliches
  Repo ist kein Ort für ungeprüfte Befunde über fremde Software.

## Aus dem Dauertest und den Betriebsmeldungen (2026-08-07/08)

Der lange Dauertest (`app/soak-test.sh`) läuft — seit dem Realismus-Ausbau
auch mit echten Dokumenten, RTFD-Umwandlung samt sofortiger
Weiterbearbeitung, einem echten 4D-Projekt (Completion, Signaturhilfe,
ALT-Doppelklick), Fenstergeometrie, Kopieren/Einfügen zwischen Fenstern und
echten Menübefehlen (private Datenquellen in der gitignorierten
`app/soak-test.local`). Diese Punkte hat er oder der Arbeitsbetrieb gemeldet
und sie sind noch offen.

- **Die Ansicht kriecht beim Markieren mit der Maus nach unten** — nur in
  Markdown, nicht deterministisch reproduzierbar (der Selbsttest
  `dragnoscroll` fängt es nicht ein: synthetische Drag-Ereignisse kommen
  nicht einzeln an). **Wurzel mit v1.67.1 behandelt:** Das Nachzieh-Scrollen
  war seit v1.65.0 ans Key-Window gebunden (`bgscroll`); mit dem
  CESE-Patch 4c-2 vergleicht der Reconcile jetzt über
  `controller.resolveCursorPosition`, wodurch ein bereits angewandter
  Sprung (range == .notFound, nur Zeile/Spalte) als „gleich" gilt und der
  Zweig nicht mehr bei jeder SwiftUI-Neubewertung feuert. Die Beobachtung
  bleibt bis zur Bestätigung im Arbeitsbetrieb notiert; bei erneutem
  Auftreten Repro-Schritte und geöffnete Dokumente festhalten.
- **Das Fenstermenü listete nur eine von zwei offenen Dateien.** In kurzer
  Nachstellung korrekt — also zustandsabhängig. Seit v1.116.0 gibt es
  Tab-Untermenüs; v1.117.1 korrigiert deren Aufbau beim Start und nach
  Fensterwiederherstellung. Diese konkreten Korrekturen sind geprüft, die
  damalige sporadische Beobachtung bleibt ohne Bestätigung im Arbeitsbetrieb
  offen.
- **`folderSearch_deduplicatesOverlappingRoots` einmal rot** (2026-07-28,
  nicht reproduziert). Der Test meldete 0 statt 1 Treffer in einem
  vollständigen `swift test`; isoliert dreimal und in zwei weiteren
  vollständigen Läufen grün. Passt zur Klasse der lastabhängigen Befunde
  dieses Tages. Bei erneutem Auftreten notieren, ob der Lauf unter Fremdlast
  stand, und den Kandidatenpfad der Datei-Set-Wurzeln prüfen.

- **„Späte Attributantwort eines alten Tabs" lastabhängig rot**
  (`GitConflictAndAdvancedTests`, beobachtet 2026-08-09 in zwei von etwa
  acht vollständigen `swift test`-Läufen): Die erste Attributprüfung
  startete gar nicht (`executor.count == 0`) — der Guard in
  `invalidateAndRefreshActiveConflictInspection` bricht dann still ab.
  Der Test degradiert seit 2026-08-09 sauber (Issue statt Index-Trap, der
  vorher die ganze Suite beendete). Ursache unklar; Verdacht ist ein
  asynchroner Überschreiber von `gitStatus` unter Testparallelität. Bei
  erneutem Auftreten die Guard-Bedingungen einzeln protokollieren.

- **Eine Ursache lastabhängig roter Tests ist seit 2026-08-17 belegt und
  behoben.** Im vollen parallelen Lauf steht der Main-Actor mehrere Sekunden
  am Stück still, weil alle `@MainActor`-Tests im selben Prozess denselben
  Actor teilen (gemessen: 6,98 s Pause in einer 10-ms-Warteschleife). Eine
  Wanduhr-Frist verstrich dadurch, ohne dass der Test überhaupt nachsehen
  konnte; `waitUntil` misst seitdem nur noch beobachtete Zeit (AGENTS.md,
  „Bekannte technische Fallen"). Die beiden Befunde darüber stammen aus der
  Zeit davor und sind damit nicht erklärt: Sie melden einen falschen Wert,
  keine gerissene Frist. Bei einem neuen lastabhängigen Befund trotzdem
  zuerst prüfen, ob eine Frist beteiligt war.

- **Native GUI-Testbefunde (2026-11-13):** `navmatch` wählt den ersten
  Suchtreffer korrekt, schaltet danach per Pfeiltaste aber nicht zum nächsten
  aktiven Treffer. `textworkflow` besteht Anwenden, Undo und Redo, erreicht
  später beim Schließen eines erneut geöffneten Ablaufs jedoch den erwarteten
  Fensterzustand nicht. Beide Testfehler traten im Gesamtlauf und in der
  gezielten Wiederholung auf. Ursache und Auswirkung im normalen Betrieb
  sind noch ungeklärt; tatsächlichen Listenfokus, Fensteraktivierung und
  Sheet-Abschluss vor einer Produktänderung getrennt prüfen.

- **Markdown-CI-Befunde (2026-11-14):** Die vollständige macOS-CI scheiterte
  beim Schließen/Wiederöffnen nach einer Überschrift dritter Ebene im dunklen
  Theme (`MarkdownVisualTests.swift:348`) und beim Wiederöffnen gemischter
  Clipboard-Inhalte (`MarkdownVisualTests.swift:2224`). Beide Fälle bestanden
  im lokalen Gesamtlauf. Ursache und Wirkung außerhalb der CI sind noch offen;
  Speicherabschluss, Fensterzustand und Ladeabschluss getrennt nachprüfen.

## Offene Beobachtungen (nicht reproduziert)

- **⌘⇧+Pfeiltasten ohne Wirkung auf einem anderen Mac** (Nutzermeldung
  2026-07-29; auf dem Entwicklungs-Mac funktioniert es). Befund: Fastras eigenes
  Key-Routing (`KeyRouting.route`) fasst ⌘- und ⌘⇧-Pfeilkombinationen nicht
  an — sie gehen unverändert an den Editor durch; es gibt also keinen
  Fastra-Code, der das nur auf einem Rechner abschalten könnte. Verdacht:
  Umgebung des anderen Macs (systemweite oder App-Tastenkürzel, die
  ⌘⇧+Pfeil abfangen, Sonderbelegung der Tastatur). Bei erneutem Auftreten
  auf dem betroffenen Mac prüfen: Systemeinstellungen → Tastatur →
  Kurzbefehle auf Konflikte, und ob dieselbe Kombination in TextEdit
  funktioniert (falls nein, ist es kein Fastra-Thema).

- **Fenster ganz ohne Tabs mit tippbarer Editorfläche nach App-Start**
  (Nutzermeldung 2026-07-29, einmalig, kein Repro). Analyse: `tabs` kann
  nur über den Fensterschließen-Pfad (`prepareToCloseWindow`) dauerhaft leer
  werden; SwiftUI hält Szene samt Workspace am Leben und kann das Fenster
  später wieder anzeigen (Dock-Klick wirkt wie App-Start) — dann stand ein
  Fenster ohne Tabs da, dessen Editor ins Leere schrieb. Zweifach
  abgesichert: Nach dem Leeren kehrt der Workspace sofort in den
  Willkommens-Zustand zurück, und ein Fenster ohne jeden Tab zeigt zur Not
  die Willkommensseite statt des Geister-Editors. Sollte es dennoch wieder
  auftreten: notieren, ob die App vorher wirklich beendet war (⌘Q) oder nur
  alle Fenster geschlossen waren.

## Ältere offene Beobachtungen (2026-07-24/25, nicht reproduziert)

- **Editor-Befunde 2026-07-24/25:** Der Return-/Tipp-Scroll-Befund ist mit
  v1.50.1 gelöst (State-Reconcile-Race, F.23; verifiziert am
  Live-Repro), ebenso der dabei entdeckte ⌘V+⌘Z-Crash (F.24). Offen
  bleiben zwei Beobachtungen aus der Sitzung vor dem cfprefsd-Neustart
  vom 2026-07-24, seither nicht wieder aufgetreten: Palette-Emoji erschien
  erst nach dem zweiten Einfügen; Shift+← hinter Emojis erweiterte die
  Markierung sichtbar nicht. Beide passen zur selben Klasse „laufende
  Sitzung zeichnet veraltet“ (F.18); Wächter `typescroll` läuft im
  Standardlauf. Bei erneutem Auftreten: notieren, ob ein App-Neustart es
  behebt, und `FASTRA_TYPESCROLL_FIXTURE=<Dateikopie> ./selftest.sh
  typescroll` auf dem betroffenen Stand fahren.

- **Emoji „in zwei Zeichen zerplatzt“** (Nutzermeldung, wahrscheinlich noch
  v1.46.8): Mit v1.48.0 nicht reproduzierbar — Dateibytes intakt,
  Attributläufe/Fragmente/Glyphen über 121 Umbruchbreiten sauber, Fenster-
  Screenshot einwandfrei. Wächter `emojisplit` läuft im Standardlauf.
  Eine Gegenprüfung mit v1.49.0 ist offen; bei erneutem Auftreten Fensterbreite oder
  Screenshot zur Meldung geben.
- **„Tab-Wechsel repariert die Emoji-Darstellung“** (Nutzermeldung
  2026-07-27). Die beiden greifbaren Teile des Befunds sind geklärt und in
  v1.52.1/v1.52.2 abgearbeitet: Der Editor legte attributierten Text (RTF)
  aufs Clipboard, dessen RTF-nach-HTML-Weg U+FE0F verlor, und in der
  gemeldeten Datei steht über die ganze Git-Historie das nackte `⏸` ohne
  Variantenselektor, das Editor und Vorschau systembedingt unterschiedlich
  zeigen (Wächter `emojipreview`). Offen bleibt allein die Beobachtung, dass
  ein Tab-Wechsel die Darstellung verändert hat: Der Wächter `emojipaste`
  prüft Speicherinhalt, Attributläufe, Glyph-Runs, gezeichnete Pixel und die
  Live-Vorschau an 13 Einfügestellen und findet nichts. Passt zur Klasse
  „laufende Sitzung zeichnet veraltet“ (F.18). Bei erneutem Auftreten
  notieren: Editor-Text oder Vorschau, Fensterbreite, ob ein App-Neustart
  genügt, und welche Codepoints die Datei an der Stelle wirklich enthält.

  **Zwischenstand 2026-07-28:** Im echten Einsatz der notarisierten v1.53.1
  wurde die Emoji-Darstellung auf beiden Seiten — Editor und Vorschau — als
  korrekt gemeldet. Das ist der erste positive Gegenbefund seit der
  Meldung; die Beobachtung bleibt aber notiert, weil ein einzelner guter Lauf
  eine sporadische Zeichenfrage nicht ausschließt. Die Wächter `emojipaste`,
  `emojipreview` und `emojisplit` laufen weiter im Standardlauf.

- **Kurzzeitig doppelte Zeilenhöhe** beim Emoji-Einfügen über die
  Emoji-Palette (normalisierte sich nach dem nächsten Einfügen von selbst).
  Nicht reproduziert; passt zur Klasse „stehengebliebene Layoutfragmente
  nach Einfügung“ (F.18). Beobachtung im Blick behalten, bei erneutem
  Auftreten sofort Repro-Schritte notieren.

## Später – nur auf ausdrückliche Anfrage

- **Windows-Portierung:** Weder Machbarkeit noch Implementierung werden ohne
  ausdrücklichen Auftrag untersucht. Die beauftragte Linux-Portierung steht oben.
- **Monetarisierung:** Entschieden 2026-07-18 — Fastra ist Open Source;
  keine Lizenz-, Trial- oder Bezahlfunktionen. Höchstens ein
  Donation-Button kommt eventuell später, aber vorerst nicht und nur auf
  ausdrücklichen Auftrag.
