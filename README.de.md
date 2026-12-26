<p align="center">
  <img src="screenshots/app-icon.png" width="128" alt="Fastra App-Icon">
</p>

# Fastra – Nativer Texteditor für macOS, Linux und Windows 11

**🌐 Sprache / Language:** [English](README.md) · [Deutsch](README.de.md)

Fastra ist ein quelloffener Texteditor für macOS und Linux, in dem du Markdown
und Quellcode bearbeitest und Änderungen an Git-Projekten prüfst.

Schreibe Markdown direkt in der formatierten Ansicht oder im Quelltext mit
Vorschau. Öffne Ordner als Projekte, vergleiche Dateistände nebeneinander und
sieh mit installiertem Git nach, was sich geändert hat. Bei Ersetzungen über
mehrere Dateien hinweg prüfst du die vollständige Vorschau vor dem Schreiben.

[Markdown](#markdown-bleibt-lokal) · [Projekte und Git](#projekte-und-git-direkt-im-editor) ·
[4D](#4d-projekte-als-quellcode) · [Gespeicherte Code-Erklärungen](docs/LOCAL-CONTROL.md#gespeicherte-codefrage-ab-11290) ·
[Technische Daten und Messungen](docs/TECHNICAL-DATA.md)

![Fastra im Light-Mode mit sichtbarem Home-Button](screenshots/editor-light.png)

## Download und Installation

Fertige Builds gibt es als DMG auf der
[Releases-Seite](https://github.com/DanielMuellerIR/fastra/releases):
DMG laden, öffnen und Fastra in den Programme-Ordner ziehen. Das DMG ist
mit einer Developer-ID signiert und von Apple notariell beglaubigt,
Gatekeeper öffnet es deshalb ohne Warnung. Fastra muss zunächst einmal per DMG
installiert werden; ab Version 1.19.1 findet **Fastra → Nach Updates suchen …**
signierte Releases direkt in der App. Voraussetzung: macOS 14+ (Apple Silicon).

Für Linux x86-64 stehen DEB und portable Archive auf derselben Release-Seite bereit. Die [Linux-Paketdokumentation](docs/linux-port/F16-PACKAGING.md) nennt die Voraussetzungen.

## Funktionen

- **Textbausteine:** Lokale benannte Vorlagen mit ausfüllbaren Platzhaltern verwalten, das vollständige Ergebnis prüfen und mit einem Undo-Schritt in Quelle oder formatiertes Markdown einfügen. Begrenzter JSON-Import und Export erhalten vorhandene Bausteine.
- **Geteilte Quelltextansicht:** Zwei unabhängige Ausschnitte desselben Texts mit gemeinsamem Dokument-Undo bearbeiten.
- **Lokale Snapshot-Steuerung**: Der gebündelte
  [Helfer `fastra-control`](docs/LOCAL-CONTROL.md) zeigt begrenzten Text in einer
  eigenen schreibgeschützten Sitzung und bestätigt Inhalt und Auswahl über Jobs.
  AppleScript verwendet denselben Controller. Herkunftsgebundene Übergaben übernehmen
  eine eigene Sitzungskopie und zeigen Archivkette und Bindungsgrenzen.
- **Diff-Bericht**: Fertige Datei- und Git-Vergleiche als UTF-8-Differenzen-Liste exportieren.
- **Tabs per Ziehen umsortieren oder in ein anderes Fenster verschieben.**
  Beim Ziehen in andere Apps wird der letzte gespeicherte Stand der Datei weitergegeben.
- **Gespeicherte Code-Erklärungen**: Vorbereitete Erklärungen neben syntaxgefärbten
  Quellsnapshots wiedergeben, mit Splitter, Schrittnavigation und Soft Wrap.
- **Code-Faltung**: Methoden und Kontrollblöcke einklappen, auch in 4D-`.4dm`-Dateien.
- **Vorschau vor Apply**: Vorher/Nachher nebeneinander für Mehrfachänderungen;
  angewendet wird die geprüfte Trefferbasis.
- **Gezielte Trefferfreigabe**: Treffer oder Dateien ankreuzen, nur diese Änderungen vollständig prüfen und anschließend im Speicher oder auf der Platte anwenden. Neue Quellen oder Suchoptionen entwerten alte Freigaben.
- **`*`-Platzhalter-Suche** mit Capture-Semantik, ganz ohne RegEx-Kenntnisse.
- **Voller RegEx-Modus** mit farbigem Token-Highlighting und kuratierter Vorlagen-Bibliothek.
- **Capture Groups per Drag & Drop** vom Such- ins Ersetzen-Feld.
- **Bereiche**: Aktuelle Datei, alle offenen Tabs, Ordner oder eine konfigurierte
  Dateimenge im aktuellen Projekt.
- **Sofortiger Suchkontext**: Treffer zeigen den Rest ihrer Zeile (bei sehr
  langen Zeilen gekürzt); die ersten 2 000 Funde im sichtbaren Dokument sind
  markiert — im Ordner- und Projekt-Bereich nur, solange der geöffnete Tab
  ungeändert zur durchsuchten Dateifassung passt —, und das aktive Ziel wird
  auf einer deutlich hervorgehobenen Zeile zentriert.
- **Schnelle Projektfilter**: `.json` gilt als Kurzform für `*.json`,
  Ordner-Globs schließen ganze Bäume früh aus und `DerivedData` bleibt
  transparent immer außen vor.
- **Projekte und Git**: Dateibaum, Git-Änderungen und Dateidiffs direkt im
  Editor. Auf dem Mac gibt es zusätzlich einen mehrspurigen Commit-Graphen.
- **4D-Projektunterstützung**: Vertraute `.4dm`-Farben, Vervollständigung mit
  Signaturen, Prüfungen, Methodengliederung und Alt-Doppelklick-Navigation zu Methoden und Klassen.
  Ein gemeinsamer Sprungverlauf führt durch Gliederung, lokale Ziele und Markdown-Befunde.
- **Markdown**: Visueller Schreibmodus oder Quelltext mit lokaler Vorschau für
  Bilder, Formeln und Mermaid-Diagramme.
  Lokale Datei-, Bild- und Ankerverweise lassen sich im Dokument oder begrenzt
  im Projekt prüfen, mit nativer Befundliste und Quellsprüngen.
- **Dateien side-by-side vergleichen**: Zwei gespeicherte Dateien oder offene
  Tabs lassen sich frei wählen, ein bearbeiteter Tab auch mit seiner Fassung
  auf der Platte vergleichen. Shift-Klick auf einen zweiten Tab wählt beide
  Dokumente für den Schnellweg vor.
  Einzelne Blöcke lassen sich nach genauer Vorschau in einen zugeordneten
  editierbaren Tab übernehmen, mit nativem Undo/Redo; gespeichert wird separat.
  Andere Programme öffnen über den mitgelieferten
  [Helfer `fastra-diff`](docs/EXTERNAL-DIFF.de.md) einen schreibgeschützten
  Vergleich mit eigenen Seitennamen in einem separaten Fenster.
- **Lokale Ordner schreibgeschützt vergleichen**: Relative Pfade filtern,
  einseitige, identische, verschiedene oder nicht prüfbare Einträge ansehen
  und Dateipaare im vorhandenen Vergleich öffnen. Fortschritt, Abbruch und
  sichtbare Grenzen kennzeichnen unvollständige Ergebnisse.
- **Rechteckauswahl unter Soft Wrap** bleibt auf logischen Textzeilen;
  Spalten-Copy/Paste, Tippen, Löschen, Transformationen und „Spalte einfügen“
  sind jeweils eine widerrufbare Aktion.
- **Ein sichtbarer Home-Button** führt das aktuelle Fenster sicher zum
  Willkommensbildschirm zurück. Ungesicherte Arbeit wird zuerst gemeinsam
  bestätigt und erhält anschließend die normalen Speicherdialoge.
- **Drucken (⌘P)**: Quelltext mit Zeilennummern, Kopf-/Fußzeile und
  Seitenzahlen — oder bei Markdown wahlweise die gerenderte Vorschau mit
  Tabellen, Formeln und Diagrammen. Hex-Abzug, Bilder und PDFs drucken
  ebenfalls.
- **Heller und dunkler Modus** in beiden nativen Apps. Die Mac-App verwendet
  SwiftUI und AppKit, die Linux-App GTK 4.
- **Lokal & privat**: Keine Konten, Telemetrie, Dokument-Uploads oder Abos.
  macOS und Linux prüfen ihre eigenen signierten Fastra-Updatefeeds. Die
  Updateprüfung auf dem Mac sendet kein Hardware- oder Systemprofil.

## Projekte und Git direkt im Editor

Mit installiertem Git kannst du auf beiden Plattformen Änderungen ansehen,
bereitstellen und committen. Unter Linux kannst du Commits, Elternstände
und die zugehörigen Dateidiffs erkunden. Die Textsuche im Git-Verlauf
(`git log -S`) und die folgenden Details zum Git-Graphen und zu Remotes
beschreiben die Mac-App.

Beim Öffnen eines Ordners zeigt Fastra einen lebenden, hierarchischen Dateibaum
mit dauerhaft sichtbarem Dateinamensfilter. Git-Repositories erkennt die App
automatisch und merkt sie für den Startbildschirm. Dabei bleiben sie ganz normale
lokale Ordner: Fastra ist zuerst ein Texteditor, nicht der Ersatz für einen
vollwertigen Git-Client.

- Die Ansicht **Änderungen** trennt bereitgestellte von noch offenen Dateien.
  Einzelne Dateien lassen sich bereitstellen, aus der Bereitstellung nehmen oder
  nach Rückfrage verwerfen; ihr Diff öffnet sich im Editor. Darüber stehen
  Commit-Nachricht und Commit-Schaltfläche. Bei Konflikten aus Merge, Rebase,
  Cherry-pick oder Revert navigiert eine kompakte Leiste im normalen Editor
  durch die Konfliktblöcke, übernimmt obere, untere oder beide Seiten mit
  nativem Undo und markiert nur den verifizierten, gespeicherten Dateistand als
  gelöst. Binäre, von Git per Dateiattribut als binär klassifizierte oder nur
  abschnittsweise geladene Dateien erhalten eine ehrliche Grenze statt einer
  ungeeigneten Textauflösung.
- Die Ansicht **Graph** zeichnet Branches und Merges als nativen mehrspurigen
  Verlauf mit Branch- und Tag-Markierungen. Commits lassen sich aufklappen;
  ein Doppelklick auf Commit oder Datei öffnet den passenden Diff-Tab.
  Text-Patches können als schreibgeschützter Side-by-side-Diff mit ausgerichteten
  Zeilen, Intra-Zeilen-Hervorhebung, Faltungen, Übersichtsleiste und
  Tastaturnavigation zwischen Änderungsblöcken erscheinen. Binäre und kombinierte
  Patches bleiben über klare Metadaten beziehungsweise den auswählbaren
  Unified-Fallback zugänglich.
- In der Projekt-Seitenleiste und im Graph stehen Ahead/Behind-Zähler für jeden
  Remote. Lokale und entfernte Branches sind unterscheidbar, mehrere Remotes
  behalten ihre eigene Farbe. Fetch kann manuell oder bei aktiver App
  zeitgesteuert laufen; Alter und Fehler bleiben sichtbar. Manueller Fetch wählt
  einen Remote oder alle; Pull wählt Remote und Branch ausdrücklich, ohne den
  Upstream zu ändern. „Alle“ holt zuerst alle Remotes und fragt danach nach einer
  Pull-Quelle. „?“ kennzeichnet einen in der Sitzung noch nicht geholten Remote,
  „!“ einen fehlgeschlagenen Fetch. Pull verwendet eine gewählte Strategie
  (Rebase, Merge oder nur Fast-Forward), prüft das Repository unmittelbar vor
  dem Start erneut und versteckt weder automatischen Stash noch Push.
- Vor einem Push holt Fastra den Ziel-Remote und zeigt eine gebundene Vorschau
  mit Adresse, Ziel-Ref, Commit und Ahead/Behind-Zahlen. Ändert sich einer
  dieser Werte vor der Ausführung, wird nichts übertragen. Divergenzen und
  abgelehnte Nicht-Fast-Forward-Pushes werden erklärt; Force-with-Lease bleibt
  ein getrennt bestätigter Folgeschritt. Jeder konfigurierte Remote erhält eine
  eigene klickbare Push-Fläche; zwei Ziele stehen bei normaler Breite
  nebeneinander und lassen sich unabhängig übertragen. Die
  Upstream-Konfiguration bleibt dabei immer unverändert, auch wenn der Branch
  noch keinen Upstream besitzt.
- Kuratierte Aktionen decken neuen Branch, Stash/Pop, Cherry-pick, Revert sowie
  Fortsetzen und Abbrechen eines laufenden Git-Vorgangs ab. Destruktive oder
  verlaufsändernde Wege besitzen eine frische Vorprüfung und Bestätigung. Force
  Push ist ausschließlich als exakte **Force-with-Lease**-Aktion verfügbar.
  Die Git-Identität lässt sich repository-lokal oder nach gesonderter Bestätigung
  global konfigurieren.
- **Im Terminal öffnen** übergibt den Projektordner an Terminal.app, ohne in
  Fastra einen Shell-Befehl zu konstruieren oder auszuführen.

Die Git-Funktionen sind eine schlanke, asynchrone Oberfläche für das installierte
`git`-Kommando. Fehlt Git, bleiben die zugehörigen Bedienelemente unsichtbar;
bei Fehlern zeigt Fastra die tatsächliche Git-Meldung statt einer unklaren
Ersatzmeldung. Repository-Vorgänge werden über Fastra-Fenster hinweg koordiniert,
damit kollidierende Befehle nicht übereinanderlaufen.

## Suchen und Ersetzen mit Vorschau

Mit `*` erfasst du Text in einer Zeile, mit `**` auch über Zeilengrenzen
hinweg. Die erfassten Textstellen kannst du in der Ersetzung wiederverwenden.
Wähle die Treffer aus und prüfe die vollständige Vorschau, bevor Fastra
Dateien ändert.

> Aus `ring, The` wird `The ring`. Suche nach `*, The` und ersetze durch `The *`.

Das Sternchen gehört zum Namen Fastra, von *facillime ad astra*,
„mit größter Leichtigkeit zu den Sternen“.

<p align="center">
  <img src="screenshots/search-wildcards.png" width="84.2%" alt="Suchdialog mit Sternchen">
</p>

- Ziehe die nummerierten Fang-Pillen in das Ersetzen-Feld, um erfassten Text
  umzustellen.

Für reguläre Ausdrücke gibt es Token-Highlighting, Vorlagen und ziehbare
Capture-Gruppen.

<p align="center">
  <img src="screenshots/search-regex.png" width="84.2%" alt="Suchdialog im RegEx-Modus">
</p>

## 4D-Projekte als Quellcode

Fastra behandelt 4D-Quellcode nicht als gewöhnlichen Text. `.4dm`-Methoden
erhalten ein eigenes, vertrautes Farbschema für Befehle, Keywords, Variablen,
Tabellen und Kommentare. In einem geöffneten Projekt indexiert Fastra
`Project/Sources/Methods` unabhängig von Groß-/Kleinschreibung und hebt
Projektmethoden getrennt von Prozessvariablen hervor. Geteilte Methoden aus
Projekt-Komponenten bleiben auch nach der Typeahead-Übernahme als eigene
orange, fette Kategorie von Projektmethoden und Befehlen unterscheidbar.

Besonders nützlich beim Erkunden größerer Codebasen: **Alt-Doppelklick** auf
einen Methodennamen öffnet direkt die zugehörige Projektmethode, auf einen
Klassennamen die Klassendatei. `Function`-Definitionen in der aktuellen Klasse
springen lokal. Ist kein Ziel auffindbar, öffnet Fastra die Projektsuche mit
dem Namen, statt still nichts zu tun.

- Die Vervollständigung schlägt nach zwei eingegebenen Zeichen Befehle mit
  Syntax-Signaturen, Projektmethoden, geteilte Komponentenmethoden mit
  Komponentenname sowie Konstanten vor.
- **Dokument prüfen** bietet lokale Strukturprüfungen, validiert `.4DForm`-
  Dateien gegen ihr Schema und kann optional ein bereits installiertes tool4d
  für verbindliche Syntaxdiagnosen verwenden. Fastra bündelt oder lädt tool4d
  nicht.
- `.4DProject` und `.4DForm` öffnen als JSON, `.4DCatalog` und `.4DSettings` als
  XML. Transformationen im Text-Menü entfernen Token-Suffixe aus kanonischen
  4D-Exporten oder ergänzen Befehls-Token erneut.

Auf beiden Plattformen kann Fastra vorhandene 4D-Textmakros im
Macros-v2-Format ausführen. Die App liest die vorhandenen Benutzer- und
Komponentenquellen. Einfache Textmakros fügt der Mac direkt ein. Linux
zeigt sie vor der Übernahme im Diff. Unterstützte Komplettieren-Makros
benötigen `tool4d` und ein kompatibles MacroRun-Projekt. Ihr Ergebnis
erscheint auf beiden Plattformen zuerst als Diff.
[Linux-Makroquellen](docs/FOUR-D-MACROS.md) · [Ausführbare Makros](docs/LINUX-4D-MACRO-RUNTIME.md)

## Gespeicherte Textabläufe

**Text → Gespeicherte Textabläufe…** kombiniert vorhandene Transformationen und
Suchen/Ersetzen zu benannten, geordneten Abläufen. Prüfe jeden Schritt und das
Gesamtergebnis für das aktive Dokument, eine exakte Auswahl oder alle offenen
editierbaren Dokumente dieses Fensters. Speicheränderungen werden ausdrücklich
gespeichert und können gemeinsam zurückgenommen werden. Ordner und Projekt
verwenden Dateitypen, Datei-Sets und Ausschlüsse; Plattenänderungen prüfen alle
Snapshots und offene Fenster erneut und besitzen eine geschützte Rücknahme.
Fehler oder unvollständige Vorschauen blockieren den gesamten Plan. Definitionen
bleiben lokal und unterstützen begrenzten JSON-Import/-Export.

## Markdown bleibt lokal

Im visuellen Schreibmodus beginnen Überschriften, Text und Tabellen am selben linken Rand. Breite Tabellen lassen sich bei Bedarf horizontal scrollen. Die separate Vorschau behält ihre zentrierte Lesespalte. Jeder Codeblock besitzt einen Kopierknopf für reinen Code ohne Markdown-Zäune; im Ausdruck erscheinen die Knöpfe nicht.

Markdown lässt sich auch im WYSIWYG-Modus ohne sichtbaren Quelltext bearbeiten. Beim ersten Öffnen wählst du den Standard; später änderst du ihn in den Einstellungen oder wechselst das aktuelle Dokument mit dem Button neben Text/Hex (⌃⇧⌘M). Speichern unter kopiert nur verwendete lokale Bilder; neue Bilder erhalten kurze Dateinamen.

Tab und Shift-Tab rücken Listenpunkte ein und aus. Aufgabenlisten haben anklickbare Kästchen; leere Listenpunkte bleiben beim Kopieren als Platzhalter erhalten. In Tabellen wechseln Tab und Shift-Tab zwischen Zellen; Tab am Ende fügt eine Datenzeile hinzu. Eine Kontextleiste fügt Zeilen und Spalten ein, löscht oder verschiebt sie, richtet Spalten aus und fügt tabulatorgetrennten Text ein. Außerhalb von Listen und Tabellen fügt Tab vier geschützte Leerzeichen ein.

Für Markdown-Dateien lässt sich rechts neben dem Editor eine optionale,
live aktualisierte Vorschau mit dauerhaftem Splitter einblenden. Der lokale
Renderer beherrscht GitHub-Flavoured Markdown, darunter Tabellen, Aufgabenlisten,
Durchstreichungen, syntaxhervorgehobene Code-Blöcke und Links. Er zeigt außerdem
lokale Bilder, TeX-Formeln in `$…$` oder `$$…$$` und Diagramme aus
`mermaid`-Code-Blöcken. Markierter Vorschau-Text lässt sich als Klartext, HTML
oder Rich Text kopieren, sofern das Zielprogramm es unterstützt.

Eine Formatierungs-Toolbar sowie Befehle in Menü und Rechtsklickmenü decken
Hervorhebungen, Überschriften, Listen, Zitate, Links und Tabellen als normale,
widerrufbare Markdown-Edits ab. Ein eingefügtes Bild speichert Fastra neben dem
Dokument. Eine hineingezogene Bilddatei erhält einen kurzen Dateinamen
und wird nach `images/` kopiert. In beiden Fällen setzt Fastra einen relativen
Link, damit Text und Bilder gemeinsam portabel bleiben.

Fastras Vorschau ergänzt GFM um eine bewusst enge Schreibweise für sichtbare
Leerzeilen: Eine Quellzeile, die ausschließlich aus mindestens zwei normalen
ASCII-Leerzeichen besteht, erscheint als genau eine vollständig leere
Textzeile. Eine leere Zeile oder genau ein Leerzeichen verhält sich weiterhin
nach CommonMark. Die zwei Leerzeichen am Ende einer nichtleeren Zeile sowie
der Backslash bleiben normale harte Umbrüche; in Codeblöcken gilt die
Erweiterung nicht.

Text zwischen zwei Gleichheitszeichen-Paaren, etwa `==wichtig==`, erscheint mit
einem festen, ans Erscheinungsbild angepassten Textmarker-Hintergrund. Das ist
eine Fastra-Erweiterung und kein Standard-GFM; verschachteltes Markdown wird
weiterhin formatiert, Code bleibt wörtlich. Toolbar, Menü und Rechtsklickmenü
können den Textmarker setzen. Ein eigener Befehl **Harter Zeilenumbruch** fügt
genau zwei Leerzeichen am Zeilenende plus einen normalen Umbruch ein und macht
diese leicht zu vergessende Markdown-Schreibweise sichtbar.

Ein Klick in den Vorschautext scrollt den Editor an die zugehörige Quellzeile
und setzt den Cursor dorthin — auch innerhalb eines langen Absatzes, wo die
Zeile aus den Umbrüchen vor der Klickstelle bestimmt wird. Die Spalte ist eine
Näherung, weil im gerenderten Text die Markdown-Syntax fehlt. Links öffnen
weiterhin den Browser, und eine gezogene Textauswahl löst keinen Sprung aus.

Etwas HTML zeigt die Vorschau mit: Absätze, Textauszeichnungen, Listen,
Tabellen, Links, Bilder und `<details>`/`<summary>` — genug für den
verbreiteten README-Aufbau mit zentriertem Bild. Alles darüber hinaus entfällt,
darunter `<script>`, `<style>`, `<iframe>` und `<svg>` sowie sämtliche
Ereignis-Attribute und `style`, `class` und `id`. Passt an einem HTML-Abschnitt
etwas nicht in dieses enge Raster, fällt der ganze Abschnitt weg.

Die Vorschau und ihre Render-Bibliotheken arbeiten ausschließlich lokal.
Bildpfade werden relativ zur Markdown-Datei aufgelöst; externe Bilder werden
bewusst nicht nachgeladen. Schon das Öffnen einer Datei erzeugt also keinen
stillen Netzwerkverkehr. Links öffnet Fastra nur nach einem bewussten Klick.

**Smart-Paste** wandelt formatierten Inhalt aus Browsern oder Office-Programmen
an der Cursorposition in sauberes Markdown um. Dafür nutzt Fastra das separat
installierte Kommandozeilenwerkzeug
[md-clip](https://github.com/DanielMuellerIR/md-clip); fehlt es, erklärt Fastra
die Installation.

**Ganze Dokumente in Markdown umwandeln** kann Fastra, wenn
[Poor Man's Text](https://github.com/DanielMuellerIR/poormans_text) installiert
ist. Jedes erkannte Format — etwa DOCX, ODT, RTF, PDF, Tabellen,
Präsentationen, Bilder und E-Mails — bietet vor dem Öffnen **In Markdown
umwandeln** an. Das gilt im Öffnen-Dialog, im Finder, bei Drag-and-drop, auf dem
Willkommensbildschirm, unter „Zuletzt benutzt“ und in der Projekt-Seitenleiste,
einschließlich des Öffnens aktueller Dateien aus Git-Ansichten. **Als Quelltext
öffnen** zeigt das Original; **Abbrechen** öffnet nichts. Dokumentpakete wie RTFD
und MBOX bieten stattdessen **Als Ordner öffnen** an. Der Umwandlungsbefehl bleibt
auch im Ablage-Menü und im Rechtsklickmenü erreichbar.

Fastra fragt Poor Man's Text nach seinen Formaten und Containern. Neue Formate
brauchen dadurch kein Fastra-Update. Fehlt das Werkzeug, öffnen Dateien wie
gewohnt. Fehlt ein Zusatzprogramm wie Pandoc, erklärt der Dialog, was benötigt wird.

Das Ergebnis landet neben dem Original: entstand nur Text, als `Name.md`;
entstanden zusätzlich Bilder, als Ordner `Name` mit `Name.md` und `images/`.
Ist der Name schon belegt, weicht Fastra auf `Name-2` aus — Bestehendes wird nie
überschrieben, und das Originaldokument bleibt unverändert. Meldet die
Umwandlung Formatverluste, stehen sie danach sichtbar in der Leiste über dem
Editor.

### Was die Vorschau nicht tut

Ein Vorschaufenster stellt ein Dokument dar, das jemand anderes geschrieben
hat. Das ist einen Gedanken wert, denn eine gerenderte Vorschau sieht aus wie
ein harmloses Abbild der Datei — und ist keins.

Fastras Vorschau greift nie aufs Netz zu. Ihre Content-Security-Policy lautet
`default-src 'none'`, entfernte Bilder werden neutralisiert, lokale laufen über
interne Tokens. Skripte laufen nicht: kein `<script>`, kein `<style>`, kein
`<iframe>`, kein `<svg>` oder `<math>`, keine Ereignis-Attribute wie `onerror`,
kein `style`, `class` oder `id`. Link-Schemata, die ausführen statt zu
navigieren — `javascript:`, `vbscript:`, `file:`, `data:` —, prüft Fastra
selbst und verwirft sie. Der Prüfer baut die Ausgabe neu auf, statt
Eingabebytes durchzureichen; der Renderer sieht also nur Text, den Fastra
erzeugt hat. Formel- und Diagrammdarstellung liegen bei der App; von einem CDN
wird nichts geladen.

Der Kompromiss ist bewusst gewählt und kein Absolutismus. HTML vollständig zu
unterdrücken würde den verbreitetsten README-Aufbau zerstören, den es gibt: ein
zentriertes Logo als `<p align="center"><img …></p>`. Fastra rendert deshalb
eine kleine, feste Menge an Elementen, `<img>` eingeschlossen, und bezahlt das
mit den strengen Regeln oben.

Selbstverständlich ist das bei Werkzeugen, die Markdown schnell anzeigen, nicht.
Zwei Muster sind verbreitet genug, um sie zu kennen — in Vorschauen ebenso wie
in Editoren und Betrachtern: Entfernte Bilder werden geladen, wie sie
dastehen, und verraten damit demjenigen, der die Datei geschickt hat, dass und
ungefähr wann Sie sie geöffnet haben. Und Formel- oder Diagrammbibliotheken
kommen beim Anzeigen von einem öffentlichen CDN, das denselben Moment
mitbekommt. Beides ist nicht bösartig und meist umstellbar — aber es ist selten
sichtbar, und kaum jemand erwartet, dass eine Vorschau überhaupt ins Netz geht.
Nachprüfen lässt sich das bei jedem Werkzeug selbst: ein Dokument mit einem
entfernten Bild öffnen und dabei die ausgehenden Verbindungen beobachten, oder
im erzeugten HTML nachsehen, ob dort `<script src="https://…">` steht.

## Weitere Editorfunktionen

Das Text-Menü bündelt Transformationen, für die man sonst zu den ganz großen
Editoren greifen muss. Die anspruchsvolleren darunter:

- **Case-Transformationen im Ersetzungsmuster** (`\U \L \u \l \E`):
  Groß-/Kleinschreibung direkt beim Ersetzen umformen.
- **Zeilen verarbeiten, die … enthalten**: Suchen & Ersetzen nur auf Zeilen
  anwenden, die einem Filter entsprechen.
- **Doppelte Zeilen verarbeiten**: Duplikate erkennen und transformieren oder
  einsammeln.
- **Treffer extrahieren**: Alle Fundstellen in ein neues Dokument ausleiten.
- **Zap Gremlins**: Unsichtbare und ungültige Zeichen aufspüren.
- **Unicode-Normalisierung** (NFC/NFD), Diakritika entfernen, gerade ⇄
  typografische Anführungszeichen, Escape-Sequenzen sowie die
  Emoji-Darstellung erzwingen oder aufheben (Variantenselektor U+FE0F).
- Zeilen ausdrücklich alphabetisch auf- oder absteigend sortieren, verbinden
  und deduplizieren, harter Umbruch, Zeilennummern hinzufügen/entfernen,
  Wörter tauschen sowie JSON oder XML formatieren.
- **Transformation per Beispiel** leitet aus Vorher/Nachher-Text ein
  Platzhalter-Muster ab; eigene Suchvorlagen lassen sich speichern,
  importieren und exportieren.
- Große und binäre Dateien bleiben beherrschbar, unter anderem mit einer
  schreibgeschützten Hex-Ansicht und einem ausdrücklich aktivierten Edit-Modus.

Fastra bleibt dabei bewusst zugänglich: Es gibt Editoren mit noch mehr
Maschinerie, und mit entsprechender Lernkurve. Fastra deckt die Alltagsfälle
ab, ohne dass man ein Handbuch braucht.

Beim nächsten Start öffnet Fastra standardmäßig die zuletzt verwendeten
Projektfenster und gespeicherten Dokumente wieder. Das lässt sich unter
**Einstellungen → Start** abschalten. Inhalte ungesicherter oder unbenannter
Dokumente werden dabei bewusst nie gespeichert oder wiederhergestellt. Startet
Fastra durch einen Datei-Doppelklick im Finder, wird die gespeicherte Sitzung
wiederhergestellt und die ausdrücklich geöffnete Datei zusätzlich geöffnet. Bei
abgeschalteter Sitzungswiederherstellung öffnet sich nur die Finder-Datei.

### XPath-Navigation für XML

`⇧⌘X` öffnet für XML-artige Dokumente (`.xml`, `.xsd`, `.xsl`, `.xslt`,
`.plist`, `.svg`-Quelltext, `.4DCatalog`, `.4DSettings`) eine schwebende
XPath-Leiste: Beim Tippen springt der Editor live zur ersten Fundstelle,
Enter/Pfeile gehen weiter, Kind-Elemente und Attribute werden aus dem
Dokument vorgeschlagen. Unterstützt wird bewusst ein kompaktes Teilset:

- absolute (`/wurzel/kind`) und relative Pfade (wirken wie `//…`),
- `//` (beliebige Tiefe) und `*` (beliebiger Elementname),
- Prädikate `[n]`, `[@attr]`, `[@attr='wert']`,
- Ziele `@attr` und `text()`.

Alles andere (Achsen, Funktionen, `..`) meldet die Leiste verständlich als
nicht unterstützt. Bei fehlerhaftem XML bleibt der letzte gültige Index
aktiv; der Fehler erscheint dezent in der Leiste.

### Ansichten, Vorschau und Spracherkennung

- Der Ansichts-Umschalter im Footer (auch im Menü „Darstellung“,
  `⌃⌘1–3`) wechselt je Datei zwischen Text, Vorschau und Hex — damit ist
  die Hex-Ansicht für jede gespeicherte Datei erreichbar.
- Bilder (PNG, JPEG, GIF, HEIC, TIFF, WebP) und PDFs öffnen in einer
  schreibgeschützten Vorschau (große Bilder werden speicherschonend
  herunterskaliert); SVG rendert standardmäßig und lässt sich als
  XML-Quelltext bearbeiten.
- Ungespeicherte Tabs ohne Endung erkennen ihre Sprache konservativ aus dem
  Inhalt (JSON, XML, HTML, Markdown, CSS, JavaScript, Shebang-Skripte); der
  Format-Chip im Footer ist zugleich ein manueller Sprachumschalter, dessen
  Wahl immer gewinnt.
- Der sichtbare Soft-Wrap-Schalter daneben speichert Ein/Aus pro effektivem
  Format und synchronisiert alle offenen Dokumente dieses Formats. Reiner
  Text, JSON, Markdown, HTML und XML starten umbrochen; andere Code- und
  Konfigurationsformate ohne Umbruch und mit horizontalem Scrollen. Als
  Umbruchziel sind Fensterbreite, eine appweite Seitenlinie oder eine feste
  Spalte wählbar; die Seitenlinie lässt sich unabhängig einblenden.
- Alt-Drag markiert auch bei sichtbarem Umbruch ein Rechteck über logische
  Textzeilen. **Bearbeiten → Spalte einfügen** (`⌃⌘V`) setzt Clipboard-Zeilen
  untereinander ein und füllt kurze Zielzeilen bis zur gewählten Spalte auf.

### Syntax-Highlighting

Tree-sitter-basiertes Highlighting für 26 Sprachen und Dateiformate: Bash, C,
C++, C#, CSS, Dart, Dockerfile, Go (inkl. go.mod), HTML, Java, JavaScript/JSX,
JSON, Kotlin, Lua, Markdown, Objective-C, Perl, PHP, Python, Ruby, Rust, SQL,
Swift, TOML, TypeScript/TSX und YAML. Alles andere öffnet als reiner Text.

## Linux

Für Linux x86-64 stehen DEB-Pakete und portable Archive bereit. Die native Rust/GTK-App bietet visuelles Markdown, Projekte, Git, Diffs und Vorschauen für Ersetzungen. Bedienung und Grenzen stehen im [Linux-Umsetzungsstand](docs/linux-port/F07-LINUX.md) und in der [Abnahmematrix](docs/linux-port/F00-MATRIX.md).

Auch für Linux gibt es bequeme Einstiegsskripte. `./build.sh` baut die native
GTK-Anwendung und den GTK-freien Helfer `fastra-control`; `--release` erzeugt
einen optimierten Build, `./linux/run.sh` startet ihn. Die Entwicklungspakete der
Distribution müssen bereits installiert sein. Das Skript lädt den offiziellen
ICU-78.3-Quellcode, prüft den festgelegten SHA256 und baut ihn im privaten
Benutzercache. `--icu-prefix VERZEICHNIS` verwendet einen bereits mit
`tools/linux-package/build-icu.sh` erzeugten Präfix.

`./release.sh --unsigned` baut lokale DEB-, portable tar.gz- und ZIP-Pakete im
gepinnten Ubuntu-24.04-Dockerbuilder für x86_64. Eine lokal mit OpenPGP signierte
Fassung entsteht mit `./release.sh --key VOLLSTÄNDIGER_SIGNIERFINGERPRINT`.
Das Skript signiert und prüft die relativen `SHA256SUMS`; es veröffentlicht nichts.
`./linux/sign.sh --key FINGERPRINT PAKETVERZEICHNIS` signiert vorhandene Pakete.

`./install.sh --package PFAD_ZUM_PORTABLEN_ARCHIV` prüft Paket und Manifest und
installiert unter `~/.local`; frühere Versionen bleiben erhalten. `SHA256SUMS`
muss neben dem Archiv liegen. `--key FINGERPRINT` verlangt zusätzlich dessen
OpenPGP-Signatur. Alle Einstiegsskripte besitzen `--help`. Details stehen in den
[Linux-Build- und Paketierungshinweisen](docs/linux-port/F16-PACKAGING.md).

Linux-Benutzerinstallationen bieten **Updates …**: Die automatische tägliche GitHub-Prüfung lässt sich dort abschalten. Neue stabile Linux-Pakete werden erst nach Freigabe geladen und vor dem atomaren Versionswechsel gegen das herausgebersignierte Linux-Manifest und das Laufzeitmanifest geprüft. Die neue Fassung gilt nach Beenden und erneutem Start; die laufende Sitzung bleibt erhalten. Quellbuilds, Systempakete und der optionale Toolkitkanal behalten ihren bisherigen Updateweg.

## Windows 11 (x64 und ARM64)

Für Windows 11 stehen portable ZIP-Archive und Pro-Benutzer-Installer (`%LOCALAPPDATA%\Fastra`) jeweils für **x64** und **ARM64** bereit. Die Windows-Ausgabe teilt sich den Rust-Kern und die GTK4-/GtkSourceView5-Oberfläche mit Linux, nutzt für Markdown-Vorschau, visuellen Markdown-Editor und PDF-/Systemdruck ein eingebettetes **WebView2** (strikte Beschränkung auf lokale virtuelle Origins ohne ausgehenden Netzwerkverkehr) und bündelt die eigenen Schriften (`Sora`, `Geist`, `Geist Mono`), gepinntes ICU 78.3, gepatchtes Pango-Soft-Wrap sowie AccessKit-aktiviertes GTK4 für Windows UI Automation und die Sprachausgabe (Narrator).

- **Lokale Helfer:** Nutzt lokal installierte Werkzeuge `md-clip.exe` (Smart Paste HTML/RTF → Markdown mit atomarem Rückgängig) und `poormans-text.exe` (Dokument- und Sammlungsimport mit Fortschritt, kooperativem Abbruch und Rückweg über `App Paths\Fastra.exe`) ohne zweite Konverterlogik.
- **Updates:** Pro-Benutzer-Installationen unterstützen Ed25519-signierte Side-by-Side-Updates (**Updates …**) erst nach ausdrücklicher Zustimmung; laufende Sitzungen und ungesicherte Tabs bleiben bis zum regulären Neustart geöffnet. Portable und Quellbuilds erzeugen keinen automatischen Update-Netzwerkverkehr.
- **Aus dem Quellcode bauen und paketieren:** Siehe [windows/README.md](windows/README.md) (`tools/windows-native/build-runtime.py`, `windows/build.ps1`, `windows/package.ps1`, `windows/test-smoke.ps1` und `windows/test-hardware-x64.ps1`).

## Voraussetzungen & Installation

- macOS 14+ (Apple Silicon)
- DMG aus den [Releases](../../releases) laden, Fastra nach `/Programme`
  ziehen, fertig.
- Ab Version 1.19.1 stehen künftige signierte Releases unter
  **Fastra → Nach Updates suchen …** bereit und werden erst nach Zustimmung installiert.

### Aus dem Quellcode bauen

```bash
cd app
./build.sh release   # Bundle landet als Fastra.app im Projekt-Root
./test.sh            # Unit-Tests in einer isolierten Wegwerf-Sandbox
./selftest.sh        # In-App-Selbsttests
```

Details: [Build und Tests](docs/BUILD-AND-TEST.md) ·
[Erkenntnisse zu Abhängigkeiten](app/LESSONS-LEARNED.md) ·
[AGENTS.md](AGENTS.md) (Architektur & Produktprinzipien) ·
[ROADMAP.md](ROADMAP.md) · [CHANGELOG.md](CHANGELOG.md)

## Lizenz

[MIT](LICENSE), © 2026 Daniel Müller

Fastra bündelt und linkt Drittsoftware (Sparkle, ripgrep, PCRE2, die CodeEdit- und
tree-sitter-Komponenten, cmark-gfm sowie die Markdown-Vorschau-Assets). Deren
Lizenzen und Copyright-Vermerke sind in
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) gesammelt.
