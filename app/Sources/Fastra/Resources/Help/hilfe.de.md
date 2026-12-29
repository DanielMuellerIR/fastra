# Fastra-Hilfe

Fastra ist ein quelloffener Texteditor für macOS, Linux und Windows 11. Du kannst
Markdown im Quelltext mit Vorschau oder direkt im formatierten Dokument
bearbeiten, Ordner als Projekte öffnen und Änderungen in Datei-Diffs und
im Git-Verlauf prüfen. In 4D-Projekten kannst du zu Methoden und Klassen
springen und unterstützte Makros ausführen. Gespeicherte Code-Erklärungen
spielen vorbereitete Schritte mit lokalen Quellausschnitten ab.

Bei schreibenden Mehrfachänderungen zeigt Fastra vor der Übernahme die
vollständige Vorschau und bindet die Änderung an den geprüften Dateistand.

## Linux: Codebereiche falten

Die Pfeile neben den Zeilennummern klappen erkannte Codebereiche ein und aus.
**Darstellung und Bearbeitung** bietet **Bereich ein-/ausklappen**, **Alle Bereiche
einklappen** und **Alle Bereiche ausklappen** für den aktiven Quellausschnitt.
Ein geöffnetes Elternstück bewahrt eingeklappte Kinder; Alt-Klick auf seinen
Pfeil bezieht die Kinder ein. Beide Ausschnitte einer geteilten Ansicht falten
unabhängig voneinander.

Ein Doppelklick auf den Platzhalter öffnet und markiert den vollständigen Body.
Ein Sprung hinein öffnet die umschließenden Bereiche. Rückschritt oder Entf am
gefalteten Rand öffnet zuerst; der nächste Tastendruck bearbeitet den Text.
Kopieren und Ausschneiden einer Auswahl übernehmen auch deren versteckte Teile.
Falten verändert weder Quelltext noch Rücknahme. Die schließende Codezeile steht
weiterhin separat mit ihrer ursprünglichen Nummer.

Die Erkennung verwendet dieselben Grammatikrevisionen und Bereichsregeln wie
auf dem Mac, einschließlich des eigenen 4D-Providers. Für Markdown-Überschriften
steht die Gliederung zur Verfügung. Analysegrenzen: 32 MiB Quelltext, 10.000
Bereiche und 512 Verschachtelungsebenen. Bei Zeit-, Speicher- oder Analysegrenzen
bleibt der Quelltext vollständig sichtbar; Fastra meldet die Grenze.

## Linux: Quelltext-Gliederung

Die Quellansicht bietet Zurück, Vorwärts und den Listenknopf für Markdown und
4D. Das Popup folgt der Einfügemarke und aktualisiert sich nach Änderungen von
selbst. Markdown zeigt Überschriften, 4D Klassenfunktionen oder den Methodennamen.
Ein Klick springt und schließt das Popup. Die Pfeile durchlaufen höchstens 100
Gliederungssprünge über noch geöffnete Dokumente. Nach Änderungen wird eine
Überschrift nur bei eindeutigem Titel, Typ und Ebene wiedergefunden; geschlossene
Dokumente und mehrdeutige Ziele werden nicht angesprungen. Grenzen: 10 MiB,
200.000 Zeilen und 10.000 Einträge. Rich verwendet dasselbe Popup und denselben
Verlauf: Überschriften bleiben in Rich, gespeicherte Quelltextpositionen wechseln
nach geprüfter Synchronisation in die Quellansicht. Die Auswahl folgt dem
sichtbaren Rich-Inhalt. Alt-Doppelklick in der Quellansicht springt zu normalen
4D-Funktionen, Projektmethoden und Klassen oder zu Markdown-Linkzielen. Lokale
Dateien werden im Editor geöffnet, externe Adressen im eingestellten Browser.
Ein Anker mit Dateipfad öffnet die Datei am Anfang. Der Kontextmenü-Eintrag
„Gehe zum Ziel an der Einfügemarke“ bietet denselben Einstieg, falls der Desktop
Alt-Mausgesten belegt. Lokale Sprünge und Textdateien verwenden den gemeinsamen
Verlauf. Unbekannte 4D-Namen öffnen mit erhaltenen Optionen die literale Projekt-
oder Ordnersuche; für 4D-Quelldateien dort „Alle Dateien“ wählen. Die schreibgeschützte Markdown-Verweisprüfung ist unter **Werkzeuge → Lokale Markdown-Verweise prüfen …** erreichbar; Dokument-/Projektbereich, Problemfilter und Quellsprünge verwenden dieselben Regeln.

## Linux: Sichtbare Markdown-Leerzeilen

Eine ansonsten leere Zeile mit mindestens zwei normalen Leerzeichen bleibt als
eine sichtbare Zeile erhalten, auch in Listen und Zitaten. Tabulatoren und
geschützte Leerzeichen lösen diesen Zusatz nicht aus. Code und unveränderte
Quellblöcke behalten ihre ursprünglichen Bytes. Eingaben in eine solche Zeile
lassen sich rückgängig machen; Kopieren und Einfügen erhalten die Abstände und
den eingetippten Text ohne interne Quellpositionsattribute.

## Linux: Speichern und Beenden

„Speichern unter …“ (Ctrl+Shift+S) zeigt für bestehende Textdokumente den
vollständigen Quell- und Zieltext, alle neuen Bildkopien und einen vorhandenen
Zielstand vor der Zustimmung. Beim Ordnerwechsel werden verwendete lokale
Rasterbilder geprüft mitgenommen; Originaldateien bleiben erhalten. Bei einer
Änderung der Bildherkunft beginnt Rückgängig nach sichtbarem Hinweis neu.
Nicht eindeutig übertragbare Verweise und überschrittene Vorschaugrenzen werden
ausdrücklich abgewiesen.

„Fastra beenden“ (Ctrl+Shift+Q) sammelt die Speicherentscheidungen aller Fenster.
Abbrechen oder eine inzwischen geänderte Grundlage erhält die Fenster.
Laufende Speicher- und Bilddateiaktionen müssen einschließlich ihrer letzten
Prüfung abgeschlossen sein. Ctrl+Q schließt das aktuelle Hauptfenster.

Der eigene Force-Push-Modus ist zunächst ausgeschaltet. Seine neue Vorschau
zeigt ausgehende und auf dem Zielbranch verdrängte Commits; eine eigene
Bestätigung erlaubt ausschließlich die dabei festgehaltene Server-Lease.

## Windows 11: Besonderheiten und Helfer

Fastra läuft unter Windows 11 (x64 und ARM64) portabel aus einem ZIP-Ordner oder als Pro-Benutzer-Installation unter `%LOCALAPPDATA%\Fastra` (mit `App Paths`-Eintrag für `Fastra.exe` und sauberer Deinstallation, die eigene Dokumente unberührt lässt).

Mit `Fastra.exe "C:\Texte\Meine Notizen.txt"` öffnest du eine Datei direkt. Für Textdateien mit der Endung `.txt` und Dateien ohne Endung wartet Fastra nicht auf das Importwerkzeug.

- **Markdown-Vorschau, WYSIWYG und Druck:** Nutzen die auf Windows 11 vorhandene Microsoft Edge WebView2 Runtime streng lokal ohne ausgehenden Netzwerkverkehr. PDF-Export und Druck schützen Quelldateien und eingebundene Bilder vor versehentlichem Überschreiben. Fehlt WebView2, bleibt der Quelltexteditor voll nutzbar und zeigt einen klaren Diagnosehinweis. Beim Ersetzen einer vorhandenen PDF-Datei müssen Ziel und Export jeweils höchstens 32 MiB groß sein. Wähle für größere PDFs einen neuen Dateinamen.
- **NTFS-Schutz und Mehrfachänderungen:** Schreibende Mehrfachänderungen verlangen wie auf macOS und Linux eine vollständige Vorschau, prüfen Dateiidentität und Sperren am geöffneten Handle und sichern Originale gegen Abbruch oder Absturz.
- **Tastatur und Bedienungshilfen:** Auf deutschen Tastaturen bleiben alle `AltGr`-Zeichen (`@ € { [ ] } \ ~ |`) frei von Kurzbefehlskonflikten. Die Oberfläche unterstützt Windows-Skalierung (100–200 %), helles/dunkles Windows-Design sowie Windows UI Automation und die Sprachausgabe (Narrator).
- **Lokale Helfer:** Ist `md-clip.exe` lokal installiert, fügt **Smart Paste** HTML/RTF aus der Zwischenablage als Markdown in einem einzigen Rückgängig-Schritt ein. Ist **Poor Man’s Text** (`poormans-text.exe`) installiert, wandelt Fastra unterstützte Dokumente und Sammlungen lokal mit Fortschritt, Abbruch und Verlusthinweisen um; umgekehrt öffnet Poor Man’s Text Ergebnisse direkt in Fastra.
- **Wechsel von 1.244.7 oder älter.** Starte Fastra nach dem Update einmal, bevor du es deinstallierst. Beim ersten Start erneuert Fastra die Deinstallationsskripte. Läuft noch eine Installation, wartet Fastra im Hintergrund bis zu zwei Minuten. Erscheint eine Warnung, starte Fastra nach Abschluss der Installation erneut. Bis dahin kann die alte Deinstallation bei laufendem Sitzungsbus unvollständig bleiben. Lokal geänderte Skripte bleiben erhalten.
- **Updates:** Die installierte Version prüft beim Start automatisch den signierten Update-Kanal (Ed25519). Unter **Menü → Updates … → Jetzt prüfen** kannst du die Suche wiederholen. Der Dialog zeigt den Stand der Prüfung und der Installation auch über Windows UI Automation an. Erst mit **Update laden und installieren** bestätigst du die Installation. Die neue Version wird beim nächsten Start aktiv. Die portable Ausgabe erhält keine automatischen Updates.

## Dokumente und Speichern

⌘T öffnet einen neuen Tab. Beim ersten Speichern schlägt Fastra den Ordner
der Datei vor, die unmittelbar vorher aktiv war — auch wenn du erst Text
einfügst oder den neuen Tab leer speicherst. Ein bewusst in der Seitenleiste
markierter Ordner hat Vorrang; ohne Dokumentkontext dient der Projektordner
als Rückfall.

⌘⇧← und ⌘⇧→ erweitern die Auswahl vom Cursor bis zum Anfang beziehungsweise Ende der
sichtbaren Zeile. Dies gilt im Texteditor sowie im Markdown-Quelltext und WYSIWYG. ⌥⇧←
und ⌥⇧→ wählen weiterhin wortweise aus.

**Klammerblock auswählen (macOS):** Stelle den Cursor beispielsweise direkt vor
`}` und wähle **Bearbeiten → Klammerblock auswählen** oder drücke **⌘B**.
Fastra markiert den kleinsten umgebenden `{…}`-, `[…]`- oder `(…)`-Block
**einschließlich der Klammern**. Wiederholen erweitert die Auswahl auf den
nächsten äußeren Block. Auch eine Position im Block oder unmittelbar hinter
seiner Schlussklammer funktioniert. Strings und Kommentare werden anhand der aktiven Syntaxgrammatik
übersprungen, damit ihre Klammern nicht mitzählen. Ausführbarer Code innerhalb
von JavaScript-Template-Interpolationen bleibt auswählbar. Ohne Grammatik werden
doppelt zitierte Zeichenketten und ihre Backslash-Escapes berücksichtigt. Text und Undo bleiben unverändert. Ohne passenden Block
ertönt ein Hinweiston. In Markdown bleibt ⌘B für **Fett** reserviert; dort ist
die Blockauswahl im Quelltext über das Menü erreichbar.

„Speichern unter…“ ergänzt bei neuen Text- und Markdown-Dokumenten `.txt`
beziehungsweise `.md`. Das Format-Menü bietet alle mitgelieferten
Syntaxsprachen sowie CSV und XML und setzt beim Wechsel die passende Endung.
Eine beliebige eigene Endung kannst du weiterhin direkt im Namensfeld eingeben.
Zeigt die Seitenleiste den Ordner der einzigen geöffneten Datei, folgt sie beim
Speichern unter einem neuen Pfad dem neuen Dokumentordner.

Beim Zurückwechseln zu Fastra werden extern umbenannte Dateien und Projektordner
auf demselben Datenträger anhand ihrer Identität wiedergefunden, sofern dessen
Dateisystem dauerhafte Datei-IDs unterstützt (beispielsweise APFS und HFS+).
Auf ExFAT erfolgt keine automatische Wiedererkennung. Dateiname, Pfad
und Seitenleiste werden aktualisiert; ungespeicherter Text bleibt erhalten.
Gelöschte Dateien oder nicht eindeutig wiedererkennbare Ziele werden nicht
automatisch neu gebunden. Ein ausgetauschter oder fremd geänderter Dateiinhalt
bleibt durch die üblichen Rückfragen beim Neuladen und Speichern geschützt.
Eine offene Mehrdatei-Vorschau behält ihre ursprünglichen Pfade. Werden ihre
Dateien oder Ordner umbenannt, muss die Suche vor dem Ersetzen erneut laufen.
Die Fähigkeit zum sicheren atomaren Dateiaustausch wird unabhängig davon
geprüft. Fehlt sie, erklärt Fastra den Abbruch und lässt die betroffene
Ausgangsdatei erhalten; es gibt keinen unsicheren Schreib-Rückfall.

Ziehe einen Tab innerhalb der Tab-Leiste an die gewünschte Stelle. Die
Einfügemarke zeigt, wo er beim Loslassen landet. Das funktioniert auch mit
ungespeicherten Tabs. Ziehe einen Dokument-Tab in die Tab-Leiste eines
anderen Fensters, um ihn dorthin zu verschieben. Er wird dort aktiv und nimmt
seine ungespeicherten Änderungen mit. Ist dieselbe Datei im Ziel schon offen,
bleiben beide Tabs an ihrem Platz.

Im visuellen Markdown-Editor beginnt die Rücknahme nach dem Fensterwechsel mit
einem neuen Verlauf. Fastra übernimmt eine visuelle Bearbeitung nur, wenn sie
sich ohne sichtbaren Verlust als Markdown übertragen lässt.

Gespeicherte Dokumente kannst du direkt vom Tab in den Finder oder eine andere
App ziehen. Bei ungespeicherten Änderungen wird die **gespeicherte Fassung**
weitergegeben; der Tooltip erklärt das. Der Editor wird dabei nicht gespeichert.
Neue Notizen und Vergleichs-Tabs lassen sich nicht als Datei ziehen.

## Drucken

⌘P druckt, **was du gerade siehst**. Welche Fassung das ist, hängt an der
aktiven Ansicht:

- Der Editor druckt den Quelltext mit Zeilennummern und Syntaxfarben. Die
  Farben kommen aus derselben Analyse wie im Editor, gelten für das ganze
  Dokument und verwenden immer den hellen Farbsatz der Sprache mit schwarzem
  Grundtext — unabhängig davon, ob der Bildschirm hell oder dunkel ist.
  Reiner Text bleibt einfarbig. Zwei Grenzen: Ab zwei Millionen Zeichen
  druckt Fastra ohne Farben, und liefert die Analyse nicht binnen zehn
  Sekunden, startet der Ausdruck ebenfalls einfarbig — in beiden Fällen
  fehlt die Farboption im Druckdialog. Zu lange Zeilen werden umgebrochen
  und die Fortsetzung rückt unter den Text ein; abgeschnitten wird nichts.
- Steht die Markdown-Vorschau neben dem Editor oder arbeitest du im visuellen
  Markdown-Editor, druckt ⌘P die **gerenderte**
  Fassung mit Tabellen, Formeln und Diagrammen — inhaltlich genau das Bild
  der Vorschau; die Schriftgröße des Ausdrucks kommt aus
  **Einstellungen → Drucken**, nicht aus dem Fenster-Zoom.
- Die Hex-Ansicht druckt den sichtbaren Abschnitt als Abzug. Noch nicht
  gespeicherte Byte-Änderungen stehen mit auf dem Papier, weil sie auch auf dem
  Bildschirm stehen.
- Bilder und SVGs werden auf eine Seite eingepasst, ein PDF-Dokument Seite für
  Seite unverändert gedruckt.
- Eine sehr große Textdatei wird abschnittsweise angezeigt und deshalb auch
  abschnittsweise gedruckt. Die Kopfzeile nennt dann, welcher Abschnitt es ist.

Bei Markdown ist die Wahl ausdrücklich deine: Das „Datei“-Menü hat neben
„Drucken…“ die Punkte **Markdown-Vorschau drucken…** und **Quelltext
drucken…**; ⌥⌘P druckt immer den Quelltext. Sobald ein Dokument mehr als eine
Fassung anbietet, nennt der Menüpunkt die Fassung mit, die ⌘P nimmt.

Kopf- und Fußzeile tragen Dokumentname und Datum oben, Dateipfad und
„Seite n von m“ unten. Ein Seitenumbruch liegt immer zwischen zwei Zeilen, nie
mitten in einer. Zeilennummern, Kopf-/Fußzeile und Syntaxfarben lassen sich
direkt im Druckdialog umschalten (Abschnitt „Fastra“); die Vorschau folgt
sofort, und die Wahl wird für den nächsten Ausdruck gemerkt. Dieselben Schalter und die
Schriftgröße des Ausdrucks stehen in **Einstellungen → Drucken**;
**Datei → Papierformat…** (⇧⌘P) bestimmt Papiergröße und Ausrichtung.

Zum Drucken in eine PDF-Datei gibt es keinen eigenen Befehl: Das übernimmt der
Systemdialog über „PDF“ unten links.

## Suchen und Ersetzen

Im Markdown-WYSIWYG-Modus öffnet ⌘F die Textsuche direkt im Dokument;
⌥⌘F öffnet dort die Quelltextsuche mit Ersetzen. Im Quelltextmodus öffnet
⌘F die Suchmaske im Datei-Bereich, ⇧⌘F im Projekt-Bereich (ohne
geöffnetes Projekt im Ordner-Bereich); ⌘E übernimmt die aktuelle Auswahl als
Suchbegriff. Ist die Maske bereits offen und das Suchfeld befüllt, holen ⌘F und
⇧⌘F sie nur nach vorn — der gewählte Bereich und die Treffer bleiben erhalten;
der Menüpunkt „In Projekt oder Ordnern suchen…“ wechselt dagegen immer in den
Projekt- beziehungsweise Ordner-Bereich. Die Maske schließt mit Escape oder
dem roten Punkt; die Trefferliste ist der einzige Bereich, der mit dem Fenster
wächst. Die Suche läuft **live beim Tippen**. In
der Trefferliste steht hinter jedem Fund der restliche Zeileninhalt als
Kontext; bei sehr langen Zeilen endet er nach rund 400 Zeichen mit „…“. Im
gerade sichtbaren Dokument werden die ersten 2 000 Treffer sofort farbig
markiert — im Ordner- und Projekt-Bereich nur, solange der geöffnete Tab
ungeändert zur durchsuchten Dateifassung passt.

**Suchbereiche** (oben in der Maske):

- **Datei** — der aktive Tab.
- **Geöffnet** — alle offenen Tabs (auch ungespeicherte).
- **Ordner** — die aktivierten Ordner auf der Platte. Die Live-Suche
  startet ab 3 Zeichen; „Suchen“ bzw. Return erzwingen sie jederzeit.
- **Projekt** — der Projektordner, eingeschränkt über Datei-Sets und
  Ausschlussmuster.

Unter Linux bleibt **Projekt** auch dann verfügbar, wenn der Dateibaum die
Grenze von 4.000 geladenen Einträgen erreicht. Der Baum lädt aufklappbare
Ordner bedarfsgerecht. Überschreitet die Wurzel oder ein aufgeklappter
Unterordner die Baumgrenze, zeigt der Dateien-Tab den Ordner abschnittsweise.
Die Projektsuche durchsucht die gebundene Projektwurzel bis zur eigenen
Grenze von 20.000 geprüften Dateien.

Nach einer vollständigen Projektsuche kannst du neben der Datei-Set-Auswahl
**Trefferdateien als Datei-Set speichern** wählen. Prüfe die relativ zum
Projekt angezeigten Pfade und gib dem Set einen Namen. Das Sichern wählt das
neue Set aus. Wähle es erneut, um dieselben Pfade mit einem anderen Begriff
zu durchsuchen. Die Projektfilter und Ausschlüsse gelten weiter.

Auch **ein oder zwei Zeichen** lassen sich in Ordnern und Projekten suchen:
Klicke auf **Suchen** oder drücke Return im Suchfeld. Solange der manuelle
Start aussteht, hebt Fastra den vorhandenen Knopf hervor und zeigt direkt
darüber die Aufforderung. Nach einem Lauf ohne Treffer meldet die Maske
„Keine Treffer in den durchsuchten Ordnern.“ Ein eigener Hinweis unterscheidet
davon Ergebnisse, die nach Dateiänderungen erneut gesucht werden müssen.

**Projekt-Ausschlüsse:** Mehrere Muster werden durch Kommas getrennt. Ein
einfaches Punkt-Suffix wie `.json` ist die Kurzform für `*.json`; ausdrückliche
Globs wie `userPreferences.*`, `foo?.txt` und `**` bleiben unverändert.
Ordner-Treffer schließen den ganzen Unterbaum aus, Slash-Muster beziehen sich
auf die Projektwurzel. Groß-/Kleinschreibung wird wie eingegeben beachtet.
`DerivedData` bleibt bei jeder Projekt-Suche unabhängig von der Tiefe
verbindlich ausgeschlossen; der Tooltip des Ausschlussfelds nennt das.
Änderst du Suchbegriff, Dateityp oder Ausschlüsse, entfernt Fastra
die alte Trefferliste sofort; Navigation und Freigaben werden
erst mit dem Ergebnis des neuen Laufs wieder aktiv.

Ordner- und Projekt-Suchen überspringen Dateien über 32 MiB, um die gemeinsame
Suche und Änderungsvorschau zu begrenzen. Einzelne Dateien können bis 128 MiB
vollständig im Editor geöffnet werden. Hat
sich eine Funddatei seit dem Suchlauf geändert, aktiviert Fastra sie nicht:
Die alte Trefferliste wird verworfen und ein Hinweis fordert zum erneuten
Suchen auf. Ist die Funddatei dagegen mit ungesicherten Änderungen geöffnet,
bleibt die Trefferliste stehen. Du kannst den Tab ohne Speichern schließen und
erneut springen. Wenn du die Änderungen speicherst, gehört die Datei nicht mehr
zur sichtbaren Trefferbasis; suche danach erneut.

**Platzhalter (Wildcards):** Ohne RegEx-Modus steht `*` für beliebigen
Text **innerhalb einer Zeile**, `**` auch **über Zeilengrenzen hinweg**.
Jeder Platzhalter wird automatisch zu einer Capture-Gruppe: Die Pillen
(`$1`, `$2` …) rechts neben dem Ersetzen-Feld lassen sich **anklicken oder
per Drag-and-drop** ins Ersetzen-Feld ziehen; bei vielen Gruppen scrollt die
Pillenreihe seitlich. Beispiel: Suchen `*, the`,
Ersetzen `The *` macht aus „ring, The“ → „The ring“. Der immer sichtbare
Schalter „∗ wörtlich“ behandelt `*` als normales Zeichen. Er ist nur aktiv,
wenn RegEx aus ist und der Suchausdruck mindestens ein `*` enthält.
Aufeinanderfolgende Sterne zählen zusammen als ein Platzhalter. Enthält
„Ersetzen“ mehr Platzhalter als „Suchen“, bleiben die überzähligen leer.
Der Hinweis unter dem Ersetzen-Feld erklärt diesen Fall.
Seit 1.242.48 gilt das auch ab der zehnten Position. Gespeicherte Ersetzungen
verwenden die korrigierte Auswertung ab der nächsten Vorschau.

**RegEx:** Der RegEx-Schalter aktiviert reguläre Ausdrücke
(ICU-Syntax, wie `NSRegularExpression`). Beim App-Start ist er
ausgeschaltet — neue Suchen laufen als Klartext- bzw. Platzhalter-Suche,
bis du RegEx bewusst einschaltest; RegEx-Vorlagen und der Element-Picker
aktivieren den Modus automatisch. Capture-Gruppen erscheinen
ebenfalls als Pillen. „Aus Beispiel…“ leitet ein Muster aus einem
Vorher/Nachher-Beispiel ab; Beispiele mit einem wörtlichen `*` sind dabei
mehrdeutig und werden nicht übernommen. Unter „Vorlagen verwalten…“ kannst du
eigene RegEx-Vorlagen speichern sowie als JSON importieren oder exportieren.
Importdateien sind auf 1 MB begrenzt; ungültige Einträge werden übersprungen.

**Optionen:** Groß-/Kleinschreibung, „Ganzes Wort“, „Wrap-around“ und
„Nur in Auswahl“ (sucht ausschließlich in der eingefrorenen Selektion).
„Ganzes Wort“ begrenzt den vollständigen Ausdruck, auch jede Alternative in
einem RegEx wie `foo|bar`. Die Nummern vorhandener Capture-Gruppen bleiben gleich.

**Ersetzen und Treffer freigeben:**

- „Ersetzen“ ersetzt nur den aktiven Treffer im Speicher und springt weiter. Diese einzelne Bearbeitung ist unabhängig von den Freigabe-Checkboxen.
- Für Mehrfachänderungen kreuzt du einzelne Treffer oder ganze Dateien an. Ein Strich in der Datei-Checkbox bedeutet: Ein Teil ihrer Treffer ist freigegeben. Neue Suchläufe beginnen ohne Freigaben.
- „Alle“ gibt alle editierbaren Treffer einer vollständigen Suche frei; „Keine“ entfernt die Freigaben. Die Zähler zeigen Gesamtzahl, Freigaben und editierbare Treffer. Nicht editierbare Treffer bleiben zur Navigation sichtbar und können nicht angekreuzt werden.
- „Freigaben prüfen · N“ (⌘Return) öffnet die vollständige Vorher/Nachher-Vorschau ausschließlich der freigegebenen Änderungen. Wähle die Datei im Menü, um ihre Änderungen zu prüfen. Unveränderter Kontext kann gefaltet sein; alle Änderungen bleiben erreichbar. Markierungen in ⟦…⟧ erklären exakte Unicode-Zeichen und Zeilenenden und werden nicht eingefügt.
- Erst „Freigegebene Änderungen anwenden“ führt den geprüften Auftrag aus. Suchoptionen, Quellen, Dokumentrevisionen und Ursprungsfenster müssen weiterhin zur Vorschau passen. Änderungen entwerten alte Freigaben. Schließen oder Abbrechen während der Vorbereitung verhindert ein späteres Apply dieser Vorschau.
- In **Datei** und **Geöffnet** ändert Apply ausschließlich den Speicher. Speichere die Dokumente anschließend ausdrücklich. Jede Änderung ist pro Dokument ein nativer Undo-Schritt: **⌘Z** nimmt sie zurück, **⇧⌘Z** wiederholt sie. Frühere Bearbeitungen bleiben erhalten, auch nach einem Tabwechsel und in der geteilten Markdown-Ansicht.
- „Speicheränderungen zurücknehmen“ nimmt die letzte Freigabe gemeinsam zurück; „Gemeinsam wiederherstellen“ wendet sie erneut an. Dafür müssen die tatsächlich geänderten Dokumente noch exakt auf der erwarteten Basis stehen. Spätere Änderungen an unbeteiligten Dokumenten bleiben erhalten. Nach weiteren Bearbeitungen eines betroffenen Dokuments nutze dessen eigenen Undo-Verlauf.
- In **Ordner** und **Projekt** schreibt Apply auf die Platte. Unter macOS prüft Fastra beim Erstellen der Vorschau und vor dem ersten Schreiben alle zur Suche passenden Textdateien erneut, auch solche ohne Treffer. Kommt eine passende Textdatei hinzu, fällt sie weg oder ändert sie sich, musst du erneut suchen und die Änderungen freigeben. Dateitypfilter und Ordnerausschlüsse gelten weiterhin. Fremdänderungen und ungesicherte Änderungen in betroffenen offenen Dateien verhindern den Vorgang. Wirkungslose Ersetzungen schreiben keine Datei.
- Unter macOS bleiben Treffer in schreibgeschützten Dateien sichtbar und können nicht freigegeben werden. Unter Linux kann Fastra eine freigegebene, lesbare Datei auch ohne Schreibrecht an der Datei atomar ersetzen, wenn der Ordner den Austausch erlaubt. Die Dateirechte bleiben dabei erhalten. Änderst du die Dateirechte nach der Vorschau, musst du die Freigabe neu prüfen.
- Die Ordner- und Projektsuche unter Linux prüft je Lauf bis zu 20.000 Dateien und 10.000 Treffer. Weitere Grenzen sind 8 MiB je Quelle und vorgeschlagenem Text, 64 KiB je Zeile, 10.000 Ordner, 100.000 Verzeichniseinträge, 128 Ordnerebenen, 128 MiB für Treffer- und Prüfdaten zusammen sowie 30 Sekunden. Auch geprüfte Dateien ohne Treffer zählen und werden vor dem Schreiben erneut geprüft. Bei einer Grenzmeldung schränke den Suchbereich ein und suche erneut. Wenn der vorgeschlagene Text einer Datei die 8-MiB-Grenze überschreitet, bleibt die gesamte Freigabe ohne Schreibwirkung. Die Trefferliste bleibt bedienbar. Entferne Freigaben und prüfe die reduzierte Vorschau erneut oder kürze den Ersatztext.
- Unter macOS stehen für die angezeigten Vorher- und Nachher-Texte zusammen 64 MiB zur Verfügung. Beim Überschreiten kannst du den Suchbereich einschränken oder weniger Treffer freigeben.
- Unter Linux verlangt eine Größenmeldung der Dateischreibprüfung eine neue Suche und Freigabe. Meldet Fastra einen teilweise ausgeführten Auftrag mit Wiederherstellungsdaten, bleibt deren Pfad im Fehlerhinweis erhalten.
- Ändert sich die Dateibasis, verwirft Fastra die Freigaben der betroffenen Suche. Suche erneut, prüfe die aktuellen Treffer und gib sie frei, bevor du eine neue Vorschau anwendest.
- Unter Linux verschwindet ein früherer Fremdänderungshinweis, sobald Apply, Rückgängig oder die Dateiwiederherstellung den bestätigten Dateistand in einen offenen, unveränderten Editor übernimmt. Weitere Fremdänderungen werden erneut gemeldet.
- Planung, Backup und Schreiben laufen mit Fortschritt im Hintergrund. „Apply abbrechen“ stoppt vor der Schreibphase ohne Zieldateiänderung. Eine bereits begonnene Schreibphase wird sicher beendet. Fastra schreibt **atomar pro Datei** und legt automatisch Sicherungen an. Eine Mehrdateiänderung kann bei Fehlern teilweise erfolgt sein. „Rückgängig“ restauriert tatsächlich angewendete Dateien bitgenau und stoppt bei späteren Änderungen oder fehlenden Rechten für die Wiederherstellung.
- Unter macOS wartet „Rückgängig“ auf den letzten Eingabestand der offenen visuellen Editoren. Sind betroffene Dokumente ungesichert oder werden sie noch geladen, wird die Rücknahme abgelehnt. Die Dateiprüfung läuft im Hintergrund. Betroffene Editoren sind bis zum geprüften Neuladen geschützt.
- Wird die Sicherungsablage während einer Dateiübernahme unter macOS ausgetauscht, hält Fastra an und nennt bestätigte Dateiänderungen und noch erreichbare Sicherungen. Fastra bietet Rückgängig oder Aufräumen für diesen Vorgang nur bei bestätigter Wiederherstellungsbasis an. Das gilt auch für Textabläufe auf Dateien.
- Eine inzwischen ausgetauschte Datei bleibt auch bei gleichem Text vor Rückgängig geschützt. Fehlt eine Sicherung, wird ihr Lesezugriff verweigert oder weicht ihr Inhalt vom Original ab, nennt Fastra die zugehörige Datei, die Ursache und den vollständigen Sicherungspfad. Bewahre bei Sicherungs- und Aufräumfehlern die genannten Dateien auf, bis die Ursache geklärt ist.
- Vor dem ersten Dateitausch prüft und synchronisiert Fastra die Original-Sicherungen. Erkennt Fastra beim Abbruch in dieser Vorbereitung eine ausgetauschte Sicherungsablage, meldet es den Fehler und lässt die vorhandenen Ordner stehen. Auch der gespeicherte Sitzungsfortschritt wird geprüft und synchronisiert.
- Wenn Fastra beim fehlgeschlagenen Apply noch keine Zieldatei geändert hat und eigene temporäre Restdateien sicher zuordnen kann, erscheint „Aufräumen“. Behebe die gemeldete Ursache und nutze die Aktion in der laufenden App, bevor du ein weiteres Apply startest. Fastra prüft die eigenen Restdateien vor dem Entfernen; die Zieldateien bleiben unverändert. Nicht eindeutig zuordenbare Pfade bleiben zur Klärung erhalten.
- Gekappte Trefferlisten, fehlende Suchquellen, Lesefehler und unvollständige Diffs geben kein Apply frei. Auch eine Kappung innerhalb einer einzelnen Datei nennt die tatsächlich sichtbare und die gezählte Trefferzahl. Nicht lesbare, zu große oder nicht dekodierbare Dateien werden mit Anzahl und Grund erklärt; der Tooltip nennt bis zu acht Pfade und die Zahl weiterer Dateien. Bewusst übersprungene Binärdateien sperren die Freigaben nicht. Verfeinere die Suche oder behebe die Ursache und suche erneut. Auf macOS umfasst die Freigabevorschau bis zu 1.000 Trefferdateien im Ordner- oder Projektbereich und 500 Eingaben in offenen Tabs. Es gelten je 64 MiB Original-, Ausgabe- und Vorschautext, 32 MiB Text pro Datei, 100.000 gemeinsame Vorschauzeilen und 60 Sekunden. Der Diff verarbeitet höchstens 200.000 Zeilen pro Seite und 30.000 unterschiedliche Zeilen im verbleibenden Vergleichsbereich. Kodierung, BOM und unveränderte Zeilenenden bleiben erhalten; nicht darstellbare Ersetzungen werden abgewiesen.

Auf macOS prüft Fastra vor der ersten Dateiersetzung, ob die Datenträger
der betroffenen Dateien den sicheren atomaren Austausch unterstützen.
Meldet ein Datenträger fehlende Unterstützung, hält Fastra den ganzen
Auftrag an und nennt die betroffene Datei.

**Navigation:** Return bzw. ⌘G springt zum nächsten, ⇧⌘G zum vorherigen
Treffer; die Pfeiltasten wandern durch die Trefferliste, die dabei zum
aktiven Treffer scrollt. Der Editor zentriert die Zielzeile soweit es der
Dokumentrand erlaubt und hebt sie bei offener Suchmaske zusätzlich deutlich
farbig hervor. Die Zeilenhervorhebung bleibt auch über der Auswahl eines
Treffers sowie bei normalen mehrzeiligen oder rechteckigen Auswahlen sichtbar;
es wird dabei immer nur eine aktive Auswahlzeile betont. Escape blendet die
Maske aus.

Unter macOS öffnet „Dateiwiederherstellung…“ im Ordner- oder Projektbereich frühere Sitzungen aus Fastras geschützter Sicherungsablage. Wähle die Sitzung ausdrücklich aus und prüfe alle betroffenen Pfade, die Unterschiede zwischen aktuellem Dateistand und gesichertem Original sowie die verbleibenden Aufräumressourcen. Erst „Gezeigte Dateien wiederherstellen“ beziehungsweise „Gezeigte Sitzung abschließen“ startet die bestätigte Aktion. Alle Ziele der vollständigen Sitzung müssen innerhalb der gewählten Quellen liegen; ergänze nötigenfalls mehrere zugehörige Wurzeln im Ordnerbereich. Es werden keine Dateien beim App-Start automatisch zurückgeschrieben.

Abbrechen oder geänderte Quellen entziehen die Freigabe. Fastra prüft vor dem Schreiben erneut Sicherungen, Ziele, offene Dokumente und die Sitzungsablage. Ungesicherte betroffene Dokumente, weitere laufende Fastra-Kopien, geänderte Dateien und nicht vollständig darstellbare Vorschauen sperren die Aktion. Die Textansicht unterstützt 4 MiB je Datei und insgesamt 32 MiB Vorschautext. Größere und binäre Fassungen werden als Hex-Seiten mit frei wählbarem Byteoffset angezeigt. Eine teilweise erfolgte Rücknahme bleibt im Journal erhalten. Behebe die gemeldete Ursache und nutze „Sitzung erneut prüfen“, bevor du die verbleibende Rücknahme oder das Aufräumen bestätigst. Die laufende Rückgängig-Sitzung bleibt unabhängig davon erhalten. Sicherungen unterliegen weiterhin der bestehenden Altersbereinigung nach 30 Tagen; eine inzwischen entfernte oder ausgetauschte Sitzung verlangt eine neue Prüfung. Eine nicht mitwirkende App, die erst nach der letzten Prozessprüfung startet, lässt sich damit nicht ausschließen.

### Ordnerauswahlen wiederverwenden

Kreuze in **Aktuelle Ordnerauswahl** die gewünschten Ordner an und wähle **Ordnerauswahl speichern…**. Der Name erscheint unter **Gespeicherter Suchbereich**. Wähle einen gespeicherten Bereich, um seine Ordner anzusehen und gemeinsam zu durchsuchen. Der ausgewählte Bereich bleibt beim Neustart erhalten. Fehlende und ausgetauschte Ordner erscheinen weiterhin in der Liste und sperren die Suche. Wähle die Ordner erneut und speichere einen Suchbereich, wenn du einen neuen Stand verwenden willst. **Suchbereich entfernen** löscht nur die gespeicherte Auswahl. Eine bereits bestätigte Ersetzung und ihre Rücknahme bleiben an die geprüften Dateien gebunden.

Nach einer vollständigen Ordnersuche speichert **Trefferdateien als Suchbereich speichern** nur die gefundenen Dateien unter einem Namen. Das funktioniert auch ohne geöffnetes Projekt. Der Bereich zeigt die ursprüngliche Suche und die gespeicherten Pfade. Er durchsucht bei jeder neuen Suche den aktuellen Text genau dieser Dateien. Fehlende Dateien oder Verzeichnisse an ihrer Stelle sperren den Auftrag. Freigaben werden für die neue Suche neu erteilt.

## Dateien vergleichen

**Externe Änderungen prüfen…** gibt es im geöffneten Projekt im Menü
**Suchen**, unter Linux unter **Werkzeuge**. Wähle vor dem externen Lauf
eine bis acht gespeicherte Textdateien mit höchstens 4 MiB je Datei.
**Änderungen prüfen** liest anschließend genau diese Dateien erneut.
**Diff öffnen** zeigt für jede geänderte Datei den Ausgangsstand und den
geprüften gespeicherten Stand schreibgeschützt nebeneinander. Zeilenenden
und Unicode-Schreibweisen sind bei Unterschieden markiert und bleiben in
der exportierten Differenzen-Liste sichtbar. Sind nur die gespeicherten
Dateibytes verschieden, etwa wegen einer anderen Kodierung, erklärt
Fastra die Grenze des Textvergleichs. Markierter Text ist auf 32 MiB je
Spalte begrenzt.
Wähle einen Unterschied und dann **Geprüfte Zeile im Editor öffnen**. Bei
einer Löschung springt Fastra zur nächsten erhaltenen Zeile, am Dateiende
zur vorherigen. Der Sprung braucht denselben gespeicherten Stand und einen
übereinstimmenden Editorpuffer.
Der Ausgangsstand ist im geöffneten Projekt erneut abrufbar.

Für einen einzelnen Block in der Git-Projektwurzel wähle **Ausgewählten
Block für Git prüfen**. Für zwei Blöcke wähle den ersten und **Block für
gemeinsame Git-Prüfung vormerken**. Für drei Blöcke merke die ersten beiden
vor und wähle den dritten. Ein ausgewählter vorgemerkter Block bietet
**Vormerkung entfernen** an. Die Liste zeigt Dateipfad und Blocknummer.
Mit **Beide Blöcke für Git prüfen** oder **Drei Blöcke für Git prüfen**
öffnest du die gemeinsame Vorschau. Die Blöcke können aus bis zu drei Dateien
derselben externen Änderungsprüfung stammen. Öffne den Index-Diff jeder
beteiligten Datei über die Dateireiter. Bestätige einmal den
vollständigen Diff zwischen aktuellem und vorgesehenem Index. **Beide Blöcke
bereitstellen** oder **Drei Blöcke bereitstellen** schreibt die Auswahl
gemeinsam. **Bereitstellung zurücknehmen** stellt den vorherigen Indexstand
der Auswahl wieder her. Andere Änderungen behalten ihren Stand im Index
oder im Arbeitsbaum.

Bis zur Bestätigung bleiben der Git-Index und die Git-Objekte des
Repositorys unverändert.

Die gemeinsame Freigabe unterstützt bis zu drei Blöcke aus höchstens drei
bereits versionierte reguläre UTF-8-Dateien mit LF. Je Fassung und Datei gelten
256 KiB und 8.192 logische Zeilen einschließlich der Leerzeile nach einem
abschließenden LF. Bei einer zu großen oder zu langen Fassung zeigt Fastra
den Dateipfad, die betroffene Fassung, die gemessene Zahl und die Grenze.
Der Git-Index ist auf 32 MiB begrenzt. Ein aktiver Branch ohne Index-Konflikte
oder laufenden Git-Vorgang ist erforderlich. Ein geteilter Index,
`skip-worktree`, `assume-unchanged`, aktive Konvertierungsattribute der Datei,
ein ausführbarer `post-index-change`-Hook oder ein mehrdeutiger Block-Kontext
sperren die Freigabe. Änderungen am letzten Zeilenende separat prüfen.
Bei geänderten Dateien, Branch oder Index prüfe die Auswahl erneut.
Unter Linux kannst du dieselbe geprüfte Auswahl erneut bereitstellen, sobald eine vorübergehende Git-Indexsperre frei ist.

**Suchen → Dateien vergleichen…** (⌃⌘D) stellt zwei Dateien nebeneinander —
ganz ohne Git. Links und rechts lassen sich per Auswahl-Dialog, per
Drag-and-drop oder aus offenen Tabs und zuletzt geöffneten Dateien belegen;
der aktive Tab ist links vorbelegt.

- **Zwei offene Tabs vorwählen:** Erst den aktuellen Dokument-Tab festlegen,
  dann mit gedrückter Shift-Taste einen zweiten normalen Text-Tab anklicken.
  Der aktuelle Tab bleibt mit der stärkeren grauen Fläche eindeutig aktiv;
  der Vergleichspartner erscheint schwächer grau. Im Rechtsklickmenü eines
  der beiden Tabs öffnet „Dateien vergleichen…“ den Dialog mit beiden
  Dokumenten bereits links und rechts ausgewählt. Ein weiterer Shift-Klick
  ersetzt bzw. entfernt den Partner, ein normaler Tab-Klick hebt die
  Paar-Auswahl auf.
- **Optionen:** Leerraum am Zeilenende, alle Leerraum-Unterschiede,
  Leerzeilen sowie Groß-/Kleinschreibung lassen sich beim Vergleich
  ignorieren. Aktive Optionen stehen sichtbar im Kopf der Ansicht.
- **Differenzen-Liste:** Unter dem Diff listet Fastra jeden Unterschied
  („Zeilen 12–14 geändert“, „Zeile 30 nur links“). Ein Klick springt
  dorthin; ⌥↑/⌥↓ wandern zum vorigen/nächsten Unterschied.
- **Lange gleiche Abschnitte** sind eingeklappt und lassen sich pro
  Abschnitt einblenden.
- **Text kopieren:** Mit der Maus lässt sich Text innerhalb einer Spalte
  über mehrere Zeilen markieren und mit ⌘C kopieren. Zeilennummern und die
  andere Spalte werden nicht mitkopiert. Ein Klick setzt den Cursor; Shift-Klick
  erweitert die Auswahl von dort aus. Eingeklappte Abschnitte zuerst
  einblenden, wenn ihr Text in die Auswahl gehören soll.
- **Spaltenbreite:** Der Trenner zwischen beiden Seiten lässt sich ziehen —
  der Mauszeiger wird dort zum Verschiebe-Pfeil. Die linke Seite bekommt so
  mehr Platz, ohne dass das Fenster breiter werden muss; die rechte gibt
  genau diesen Platz ab. Die Aufteilung gilt für alle Vergleiche und bleibt
  über Neustarts erhalten. Ein **Doppelklick auf den Trenner** stellt die
  Werksteilung (halbe-halbe) wieder her. Mit VoiceOver lässt sich der Trenner
  auch ohne Maus in Fünf-Prozent-Schritten verschieben.
- **Soft Wrap:** Der Schalter in der Fußzeile wirkt auch hier und hat für die
  Vergleichsansicht eine eigene Einstellung, unabhängig von der Sprache der
  verglichenen Dateien. Eingeschaltet bricht zu langer Text in seiner Spalte
  um (Werkstandard). Jede umbrochene Zeile erhält die benötigte Höhe, auch
  nach Änderungen der Fenster- oder Spaltenbreite. Ausgeschaltet steht jede
  echte Zeile einzeilig da; was
  nicht in die Spalte passt, wird am Spaltenrand abgeschnitten und ragt nie
  in die andere Seite. Zusammen mit dem Trenner lässt sich so mehr von einer
  Seite lesen.
- **Mit gespeicherter Fassung vergleichen** vergleicht den ungespeicherten
  Editor-Inhalt des aktiven Tabs direkt mit dem Stand auf der Platte —
  praktisch vor dem Speichern.
- Identische Dateien meldet Fastra ausdrücklich; binäre, fehlende oder
  extrem große Dateien erklären sich mit einer verständlichen Meldung
  statt eines irreführenden Diffs.

Große Dateivergleiche können eindeutige gemeinsame Zeilen als Anker nutzen,
um auch verstreute Änderungen über die ganze Datei zuzuordnen. Fastra
verarbeitet bis zu 200.000 Zeilen je Seite. Die verbleibenden Teilbereiche
und deren gesamte Rechenarbeit bleiben begrenzt; ohne genügend passende
Anker kann der Vergleich weiterhin mit einer erklärten Grenze enden.

Über **„Diff-Liste exportieren…“** (Exportknopf in der Kopfzeile) speicherst du
einen UTF-8-Textbericht mit Quellen, Optionen, Zeilenbereichen und den originalen
geänderten Zeilen. Er enthält alle Unterschiede, auch bei eingeklappten
Bereichen. Die beim Öffnen des Speicherdialogs fertige Vergleichsbasis bleibt
maßgeblich. Bei Git stehen Einschränkungen ausdrücklich im Bericht. Wähle eine
eigene Berichtsdatei; Vergleichsquellen dürfen nicht überschrieben werden.

**Einzelne Blöcke übernehmen:** Wähle einen Unterschied in der Liste und
„Nach links“ oder „Nach rechts“ oberhalb der Spalten. Die gewählte Zielseite
muss ein zugeordnetes, weiterhin offenes editierbares Dokument sein.
Fastra zeigt vor dem Anwenden eine genaue Vorher-/Nachher-Vorschau. Markierungen
in ⟦…⟧ erklären übertragene Zeilenenden und exakte Unicode-Zeichen; sie werden
nicht eingefügt. Ein nur auf der Zielseite vorhandener Block wird entfernt,
ein nur auf der anderen Seite vorhandener eingefügt. Ignorierte Unterschiede
außerhalb des Blocks bleiben erhalten.

„Block übernehmen“ ändert ausschließlich das Zieldokument im Speicher und
besitzt natives Undo/Redo. Speichern erfolgt anschließend wie gewohnt mit der
gewählten Kodierung und Zeilenendkonvention. Der Vergleich wird nach der Übernahme
und bei der Rückkehr nach Dokumentänderungen neu berechnet. „Neu berechnen“ liest
die Quellen erneut. Veränderte, geschlossene oder ersetzte Dokumente und geänderte
Plattendateien sperren eine alte Vorschau. Die Vorbereitung ist abbrechbar;
unvollständige Vorschauen und Eingaben/Ausgaben über 32 MiB beziehungsweise
Vorschautext über 64 MiB geben keine Übernahme frei. Reine Dateiseiten und externe
Vergleichsfenster bleiben schreibgeschützt. Öffne ein Dokument vor dem Vergleich
als Tab, wenn du es als Ziel verwenden möchtest.

Der Vergleich schreibt selbst keine Dateien. Schließt du den
Vergleichs-Tab oder das Fenster, während er noch rechnet, endet die
Berechnung sofort; ein erneuter Vergleich derselben Dateien ersetzt eine
noch laufende Berechnung statt neben ihr zu laufen.

## Ordner vergleichen

**Suchen → Ordner vergleichen…** prüft zwei lokale Ordner ausschließlich lesend.
Wähle links und rechts einen Ordner, den Dateitypfilter und bei Bedarf dieselben
Ausschlussmuster wie in der Ordnersuche. Versteckte Einträge bleiben ausgeschlossen.
Die Liste zeigt relative Pfade mit **Nur links**, **Nur rechts**, **Identisch**,
**Verschieden** oder **Nicht prüfbar**. Binärdateien werden bytegenau verglichen.
Symlinks und besondere Dateien erscheinen als nicht prüfbar und werden nicht
verfolgt. Dateitypfilter und Ausschlüsse gelten für beide Seiten.
Ausschlussmuster behandeln zusammengesetzte und zerlegte Unicode-Schreibweisen
desselben Dateinamens gleich.

**Identisch** bedeutet gleiche Dateibytes, einschließlich Kodierung, BOM und
Zeilenenden. Der Dateivergleich zeigt dagegen Unterschiede im dekodierten
Zeilentext. Kodierung, BOM oder Zeilenendenstil können daher abweichen, obwohl
dieser Textvergleich keine Unterschiede anzeigt.

Markiere ein Dateipaar und wähle **Dateipaar öffnen**. Der vorhandene Dateivergleich
liest beide Dateien frisch; seine Text-, Binär- und Größenbeschränkungen gelten
weiter. Diese externen Dateiseiten bleiben schreibgeschützt. Es gibt keine
automatische Synchronisierung und keine Änderung an offenen Dokumenten.

Der Ordnervergleich ist eine datierte Momentaufnahme. **Neu vergleichen** liest
die Ordner erneut. Fortschritt und **Abbrechen** begleiten den Lauf. Lesefehler,
Änderungen während der Prüfung und erreichte Grenzen kennzeichnen das Ergebnis
ausdrücklich als unvollständig. Ein fehlender Eintrag gilt nur dann sicher als
einseitig, wenn die Gegenseite vollständig gelesen wurde.

Die Prüfung ist auf 20.000 Einträge und 100.000 besuchte Einträge je Ordner,
64 Verzeichnisebenen, 256 MiB je Datei und 2 GiB Lesebudget begrenzt. Dateien
werden in kleinen Blöcken gelesen; der Vergleich sammelt keine vollständigen
Dateiinhalte im Speicher. Abgebrochene Ergebnisse geben keinen vollständigen
Vergleich vor. Schließen des Tabs oder Fensters beendet seine Hintergrundarbeit.

## Text-Transformationen

Alle Transformationen wirken auf die Selektion — ohne Selektion auf das
ganze Dokument. Erreichbar über das Menü **Text** und das
Rechtsklickmenü im Editor.

- **Buchstaben:** GROSSBUCHSTABEN, kleinbuchstaben, Wörter Groß.
- **Whitespace:** Leerzeichen am Zeilenende entfernen, Tabs → Leerzeichen,
  Leerzeichen → Tabs, Einrücken, Ausrücken, Zeilen hart umbrechen…
- **Zeilen:** alphabetisch auf-/absteigend sortieren, Zeilen umkehren,
  Leerzeilen entfernen, Zeilen verbinden (mit/ohne Leerzeichen),
  Präfix/Suffix an Zeilen…, Zeilennummern hinzufügen/entfernen, Nur Zeilen
  mit Treffer behalten…, Zeilen mit Treffer löschen…, Nur doppelte Zeilen
  behalten, Mehrfach vorkommende Zeilen entfernen.
- **Zeichen:** Steuerzeichen entfernen, Anführungszeichen gerade richten,
  Anführungszeichen schwungvoll (englisch), Escape-Sequenzen auflösen,
  Zeichen tauschen, Wörter tauschen.
- **Unicode:** Leerzeichen vereinheitlichen, Diakritische Zeichen
  entfernen, Unicode zusammensetzen (NFC), Unicode zerlegen (NFD),
  Emoji-Darstellung erzwingen bzw. aufheben (U+FE0F).

**Emoji-Darstellung erzwingen** hängt an Zeichen, die erst mit dem
Variantenselektor U+FE0F farbig erscheinen, genau diesen Selektor an — aus `⏸`
wird `⏸️`. Danach zeigt nicht nur Fastras Editor, sondern auch die Vorschau,
der Browser, GitHub oder Keynote das farbige Symbol. Unangetastet bleiben
Zeichen, die schon farbig sind (🎶), die Schriftzeichen `©`, `®`, `™`, `‼` und
`⁉` sowie `#`, `*` und Ziffern — sie würden sonst zu Symbolen. Zweimal
anwenden ändert nichts mehr; **Emoji-Darstellung aufheben** ist der Rückweg.

Der sichtbare Schalter **Formatieren** in der Fußzeile sowie der Befehl
**Dokument formatieren** (⌥⇧F) im Menü **Text** und im Rechtsklickmenü rücken
JSON/XML hübsch ein. Bei aktiver Suchmaske gilt das Kürzel für deren Dokument.
Der Schalter bleibt im Textmodus sichtbar und erklärt
dort, dass zuerst JSON oder XML gewählt werden muss. Ebenfalls im Menü:
**Dokument prüfen**
(Syntaxprüfung mit Fehlerposition) und **Dokument minifizieren**. Formatieren
und Minifizieren folgen dem **effektiven Dokumentformat**: Automatisch werden
`json`, `xml`, `xsd`, `xsl`, `xslt` und `plist` unterstützt; nach einer
manuellen Wahl von **JSON** oder **XML** im Sprach-Chip funktionieren die
Befehle auch in einer `.txt`-Datei oder einem ungespeicherten Tab. Große
Formatierungen und Minifizierungen laufen im Hintergrund und werden nur
übernommen, solange Dokument und Auswahl unverändert sind. Nach zwei Sekunden
zeigt das Dokument einen Aktivitätshinweis. Wenn du während der Berechnung den Tab wechselst, zeigt das ursprüngliche Fenster den Abbruch und den Namen des betroffenen Dokuments. Textdateien bis 128 MiB werden
vollständig zum Bearbeiten geöffnet; größere Dateien verwenden die
Abschnittsansicht. Auch **Dokument
prüfen** folgt der effektiven Formatwahl: **JSON** aktiviert die Prüfung in
einer `.txt`-Datei, **Reiner Text** deaktiviert sie auch in einer `.json`-Datei.
Endungslos erkanntes XML und SVG werden als XML geprüft. Schreibgeschützte
Sonderansichten bieten die Prüfung nicht an. XML mit `xml:space="preserve"`
oder einer DTD bleibt beim Minifizieren unverändert, damit bedeutender
Leerraum und Entitätsinhalt erhalten bleiben.

Bei effektivem **JSON** behält eine `.4dform`-Datei zusätzlich ihre
Formular-Schema-Prüfung, auch nach manueller Wahl von JSON. Ein anderes
gewähltes Format gewinnt vor der Endung. **4D** aktiviert die lokalen
Strukturhinweise auch ohne `.4dm`-Endung; nur gespeicherte `.4dm`-Methoden in
einem geöffneten 4D-Projekt können zusätzlich tool4d nutzen. Ein Wechsel weg
von 4D verwirft noch ausstehende tool4d-Ergebnisse.

## Gehe zum Ziel

**Alt-Doppelklick** auf einen Namen springt zur Definition — nach dem
Vorbild des 4D-Methodeneditors:

- **4D (`.4dm`):** Ein Methodenname öffnet die Projektmethode
  (`Project/Sources/Methods/…`), ein Klassenname die Klassendatei;
  `Function`-Definitionen in der aktuellen Klassendatei springen lokal.
  Ist nichts davon auffindbar, öffnet Fastra die Projektsuche mit dem
  Namen — nie ein stiller Fehlschlag.
- **Markdown:** Relative Dateipfade in Links/Bildern öffnen im Editor,
  `http(s)`-/`mailto`-Adressen im Browser, `#anker` springen zur
  Überschrift in der Datei.

Die Alt-Drag-Spaltenauswahl bleibt unberührt (sie beginnt mit einem
Einzelklick). Nicht auflösbare Ziele melden sich mit einem kurzen
Aufblitzen und einem Hinweis in der Seitenleiste.

## Ansichten: Text, Vorschau, Hex

Der Umschalter rechts in der Fußzeile erscheint, sobald eine Datei mehr
als eine Ansicht bietet:

- **Text** — der normale Editor.
- **Vorschau** — Markdown gerendert, Bilder, PDFs und SVGs dargestellt.
- **Hex** — der gespeicherte Stand der Datei als Hexdump; ungespeicherte
  Änderungen des Text-Tabs sind dort nicht enthalten. Binärdateien
  öffnen direkt in der Hex-Ansicht, sehr große Textdateien in einer
  abschnittsweisen Ansicht. Beim schnellen Wechsel zwischen Abschnitten beendet
  Fastra jeden überholten Leseauftrag; nur der zuletzt gewählte Abschnitt wird
  weiter geladen.

Für die automatische Einordnung einer sehr großen Datei liest Fastra höchstens
die ersten 1 MiB plus bis zu drei Randbytes eines dort begonnenen UTF-8-Zeichens.
Die Startzeit wächst dadurch nicht mit der gesamten Dateigröße. Passt ein
späterer Abschnitt nicht zum erkannten Encoding, meldet die Ansicht den Fehler,
statt Ersatzzeichen einzusetzen. Über den Umschalter bleibt der gespeicherte
Stand dann als Hex sichtbar; ein bekanntes Text-Encoding lässt sich mit
**Encoding-Chip → Neu öffnen mit Encoding** ausdrücklich wählen.

Ändert ein anderes Programm die Datei genau während Fastra einen Abschnitt
liest, verwirft Fastra den Abschnitt vollständig, statt alte Metadaten mit
neuen Bytes zu mischen. **Ablage → Von Festplatte neu laden** übernimmt danach
den neuen Plattenstand samt geänderter Dateigröße. Bei ungesicherten
Änderungen gilt die Rückfrage für den genannten Tab und seinen Stand beim
Öffnen der Rückfrage. Bei der automatischen Rückfrage nach einer Änderung
von außen gilt „Behalten“ für die geprüfte Datei. „Neu laden“ lässt einen
Entwurf stehen, der sich seit dem Öffnen der Rückfrage geändert hat. Wenn
du während einer laufenden Fremdprüfung speicherst, prüft Fastra anschließend
die neue Dateifassung.

Die Hex-Ansicht ist zunächst schreibgeschützt. **Bearbeiten erlauben** schaltet
die Eingabe erst nach einer Warnung frei; **Vorschau & Speichern…** zeigt danach
jede geplante Byte-Änderung und fragt ein zweites Mal. Vor dem atomaren
Speichern prüft Fastra die angezeigten Altwerte erneut. Hat ein anderes Programm
eines dieser Bytes inzwischen geändert, bricht Fastra ab und lässt die Datei
sowie die sichtbare Änderungsliste unangetastet. Auch sehr große Binärdateien
werden dabei nur abschnittsweise im Hintergrund verarbeitet. Fastra hält den
beim atomaren Austausch tatsächlich verdrängten Stand bis zur Nachprüfung
erreichbar. Unterstützt ein Datenträger diesen sicheren Austausch nicht, wird
die Datei nicht geändert.

Offene Byte-Änderungen gehören zum Dokument: Sie bleiben beim Tabwechsel
erhalten, machen einen flüchtigen Vorschau-Tab dauerhaft und lassen sich mit
**⌘Z** und **⇧⌘Z** rückgängig machen beziehungsweise wiederholen. Bis zum
Speichern oder Verwerfen bleibt das Dokument in der Hex-Ansicht; gleichzeitige
ungespeicherte Text- und Bytefassungen sind dadurch ausgeschlossen. Schließen,
Beenden und **Sichern** führen zuerst zurück zur Änderungsvorschau. Ein
Fremdstand auf der Festplatte wird nicht automatisch über offene
Byte-Änderungen geladen. **Sichern unter…** ist für die Hex-Ansicht derzeit
nicht verfügbar; die Vorschau speichert ausschließlich in die geöffnete Datei.
Ein Datei- oder Ordnerpfad mit offenen Byte-Änderungen lässt sich über Fastras
Dateibaum erst nach dem Speichern oder Verwerfen in den Papierkorb legen.

## Textbausteine mit Platzhaltern

**Text → Textbausteine…** oder der Knopf im Editor öffnet lokale, benannte
Vorlagen. In Markdown steht der Knopf auch im formatierten Editor zur Verfügung.
Die Bausteine ergänzen die vorhandenen 4D-Makros; sie führen keine Skripte aus.

Unter Linux stehen Textbausteine auch unter **Menü → Werkzeuge → Textbausteine …**. Die Bibliothek und die Einfügevorschau arbeiten ebenso mit der beim Öffnen festgehaltenen Quell- oder Rich-Auswahl. Für Bildverweise im Rich-Modus muss das Zieldokument bereits gespeichert sein.

Wähle **Neu**, gib einen Namen und die Vorlage ein und speichere sie.
**Duplizieren** erzeugt eine unabhängige Kopie. Vorlagen lassen sich bearbeiten,
löschen und nach Namen durchsuchen. Nicht gespeicherte Vorlagenänderungen werden
vor dem Wechsel oder Schließen abgefragt. **Neu laden** übernimmt Änderungen der
Sammlung aus anderen Fenstern. Eine inzwischen geänderte Vorlage wird beim
Speichern nicht überschrieben.

Schreibe Platzhalter als `{{Name}}`, zum Beispiel:

```text
Hallo {{Name}},

wir treffen uns in {{Ort}}.
Viele Grüße an {{Name}}!
```

Jeder unterschiedliche Name erhält ein Feld in der Reihenfolge seines ersten
Auftretens. Wiederholte Namen verwenden denselben Wert. Leerzeichen am Anfang und
Ende des Namens werden entfernt; leere Namen, Klammern, Steuerzeichen und
Zeilenumbrüche sind darin nicht erlaubt. Einzelne Klammern bleiben wörtlich.
Feldwerte dürfen leer oder mehrzeilig sein. Return fügt einen Zeilenumbruch ein,
Tab wechselt zum nächsten Feld, Umschalt-Tab zum vorherigen. Unicode bleibt
erhalten. Ein Feldwert wie `{{Ort}}` wird wörtlich eingesetzt und nicht nochmals
als Platzhalter ausgewertet.

Die **Einfügevorschau** zeigt das vollständige Ergebnis. **Baustein einfügen** ersetzt genau
die Auswahl, die beim Öffnen im Dokument festgehalten wurde, oder fügt an der
festgehaltenen Schreibmarke ein. Die Vorlage muss vorher gespeichert sein. Ändert
sich das Dokument oder die Einfügestelle, ist das Ziel ungültig: schließe den
Picker und öffne ihn an der gewünschten Stelle erneut. **Schließen** verändert
den Dokumentinhalt nicht. Eine Einfügung ist ein Undo-Schritt und schreibt erst
beim normalen Speichern auf die Platte. Im geteilten Quelltext gilt die zuvor
bediente Ansicht. Im formatierten Markdown wird der erzeugte Markdown-Text über
den vorhandenen sicheren Renderer eingefügt; andere Quellblöcke bleiben erhalten.

**Importieren…** liest eine lokale JSON-Sammlung. Vor der Übernahme erscheinen die
vorgesehenen Namen. Namenskonflikte erhalten Nummern, vorhandene Bausteine werden
nicht ersetzt. Ändert sich die Sammlung während der Bestätigung, wird nichts
übernommen; öffne den Import erneut. Ungültige Dateien werden vollständig
abgewiesen. **Sammlung exportieren…** schreibt nur gespeicherte Vorlagen als JSON; ausgefüllte Feldwerte
werden weder gespeichert noch exportiert. Grenzen: 50 Bausteine, 80 Zeichen pro
Name, 16 KiB pro Vorlage und Feldwert, 32 unterschiedliche Platzhalter mit je
höchstens 64 Zeichen pro Name, 256 KiB Ergebnis und 1 MiB Sammlungsdatei.

## Gespeicherte Textabläufe

**Text → Gespeicherte Textabläufe…** öffnet wiederverwendbare, benannte Abläufe
für ein normales bearbeitbares Dokument in der Quelltextansicht. Rechteck- und
Mehrfachauswahl sind ausgeschlossen. In Markdown-WYSIWYG wechselst du zuerst
über den Umschalter zur Quelltextansicht.

Ein Ablauf besteht aus höchstens 32 geordneten Schritten: den vorhandenen
Textoperationen, Sortieren, Duplikate entfernen sowie Suchen/Ersetzen mit
RegEx, Wildcards, Capture-Gruppen und Case-Operatoren. Schritte lassen sich
aktivieren, deaktivieren, hinzufügen, entfernen und mit den Pfeilen umordnen.
Ihre Parameter bleiben in der Definition gespeichert. Jeder Schritt verwendet
das Ergebnis seines Vorgängers.

Wähle im **Bereich** das **Aktive Dokument**, **Offene Dokumente dieses Fensters**,
**Dateien aus Ordnern** oder **Dateien aus dem Projekt**. Beim aktiven Dokument
wählst du **Ganzes Dokument** oder **Auswahl (exakter Bereich)**. Die Auswahl wird
als ein Textausschnitt verarbeitet; ihre Nachbarn bleiben unverändert. Auch
Zeilenoperationen können dadurch keine außerhalb liegenden Zeichen verändern.
**Vorschau berechnen** zeigt das Gesamtergebnis. Über die Vorschau-Auswahl
prüfst du jeden aktiven Zwischenschritt. **Im Speicher anwenden** ist erst mit gespeicherter
Definition und sichtbarem, vollständigem Gesamtergebnis möglich und erzeugt
genau einen Rückgängig-Schritt. Es schreibt noch keine Datei auf die Platte.
Sobald das Blatt geschlossen ist, liegt der Tastaturfokus wieder im Editor. Mit ⌘Z machst du die Änderung rückgängig.
Ändert sich die Dokumentbasis, musst du den Dialog schließen und neu starten.

Bei **Offene Dokumente dieses Fensters** zeigt die Eingabeliste alle vollständig
geladenen, editierbaren Textdokumente dieses Fensters, auch ungespeicherte. Andere
Fenster gehören nicht dazu. Wähle jede Eingabe und ihr Gesamtergebnis oder einen
Schrittvergleich. Alle Dokumente werden vor der ersten Änderung gemeinsam
geprüft und zusammen im Speicher geändert. Speichere sie anschließend ausdrücklich.
**Speicheränderungen zurücknehmen** setzt den ganzen Satz zurück; **Gemeinsam
wiederherstellen** wendet ihn erneut an. Diese Aktion bleibt auch nach erneutem
Öffnen des Dialogs verfügbar, solange alle Dokumente exakt der angewendeten Basis
entsprechen. Schließen, Wiederverwenden oder Ändern eines Tabs sowie einzelnes
natives Undo entwerten die gemeinsame Rücknahme. Die einzelnen Dokumentverläufe
bleiben erhalten.

Ordner und Projekt lesen ausdrücklich die **Dateien auf der Platte**. Der
Ordnerbereich übernimmt die gemerkten aktiven Suchordner und lässt Ordner hinzufügen
oder entfernen. Projekt verwendet die vorhandenen Datei-Sets und Ausschlüsse;
beide Bereiche bieten den vorhandenen Dateitypfilter. Die Auswahl im Ablaufdialog
gilt für diese Vorschau. Jede passende Eingabe bleibt in der Liste, auch ohne
wirksame Änderung oder mit Fehler. Fehler und unvollständige Diffs blockieren
den ganzen Plan; es gibt kein stilles Überspringen und kein Anwenden einer Teilliste.

**Auf Platte anwenden** prüft alle Snapshots erneut, einschließlich wirkungsloser
Eingaben. Ungespeicherte Text- oder Hex-Zustände, Ladeaufträge und konkurrierende
Dateioperationen werden über alle Fenster geprüft. Die letzte WYSIWYG-Eingabe wird
zuvor synchronisiert. Dateiänderungen sind während Preflight und Schreiben appweit
kurz gesperrt. Saubere offene Dateien werden anschließend über die normalen
Workspace-Ladewege aktualisiert.

Lange Konfliktlisten lassen sich im Fehlerbereich vollständig scrollen; die
Dialogaktionen bleiben dabei sichtbar.

Die ursprüngliche Kodierung und BOM bleiben erhalten; nicht darstellbare Zeichen
werden als Fehler gemeldet. Geschrieben werden exakt die Ergebnisbytes der Vorschau,
ohne zusätzliche Zeilenenden-Normalisierung beim Speichern. Zeilenweise Schritte
mit unveränderter Zeilenzahl erhalten auch gemischte Endungen; ausdrücklich
eingefügte oder entfernte Zeilen und Zeilenenden bleiben im Vergleich sichtbar.
Aliase und Hardlinks dürfen dieselbe Eingabe nicht mehrfach bezeichnen.

Plattenschreiben ist **atomar pro Datei**, keine Gesamttransaktion über alle
Dateien. Ein Preflight-Fehler ändert keine Eingabe. Ein später Schreibfehler kann
eine geschützte Teilsitzung hinterlassen; der Dialog erklärt diesen Zustand.
**Plattenänderungen zurücknehmen** prüft vor jedem Zurückschreiben die angewendete
Dateibasis. Externe oder ungespeicherte Änderungen verhindern eine Überschreibung.
Nach dem Schließen bleibt die letzte Plattensitzung auch über die vorhandene
Ordner-Rückgängig-Aktion erreichbar. Nach dem ersten Schreibschritt führt ein
Abbruch den vorbereiteten Dateisatz mit Journal kontrolliert zu Ende; er stoppt
die Schreibphase dann nicht mehr zwischen Dateien.

Gleich aussehende Unicode-Änderungen, Steuerzeichen und abweichende Zeilenenden
werden zusätzlich in ⟦…⟧ dargestellt. Die Zusätze gehören nur zur Vorschau;
der tatsächliche Text bekommt sie nicht. Suchausdrücke und Textparameter sind
auf je 4 KiB begrenzt. **Neu laden** holt nach einem Speicherkonflikt die aktuelle
Definition, nachdem du deine lokalen Änderungen gespeichert oder verworfen hast.

**Neu**, **Duplizieren**, **Speichern** und bestätigtes **Löschen** verwalten die
lokalen Definitionen. Ungespeicherte Änderungen werden vor dem Verlassen
abgefragt. **Importieren… / Exportieren…** verwenden begrenzte JSON-Dateien;
Import fügt Kopien hinzu und überschreibt keine vorhandenen Abläufe. Änderungen
anderer Fenster werden beim Speichern geprüft.

Grenzen: 50 gespeicherte Abläufe, 32 Schritte je Ablauf, 4 MiB Dokument- und
Ergebnistext, 100.000 Ersetzungen je Schritt, fünf Sekunden Rechenzeit und
1 MiB je JSON-Datei. Zu große Zwischenstände, ungültige Ausdrücke oder Abbruch
liefern keine anwendbare Teilvorschau. Zeilenfilter behalten wie der Einzelbefehl
den Text, wenn sonst alle Zeilen entfernt würden. Mehrdokumentabläufe erlauben
höchstens 500 Eingaben und je 64 MiB Originaldaten, Ausgabedaten und gehaltene
Vorschautexte insgesamt; die 4-MiB-Grenze gilt weiter je Eingabe. Die gemeinsame
Dateiliste samt Vorschau ist auf 60 Sekunden begrenzt, die vollständige Dateiliste zusätzlich auf
8 MiB Pfadausgabe. Dateiliste, Dekodierung, Vorschau und Platten-Preflight laufen
im Hintergrund. Fortschritt und Abbruch sind im Dialog sichtbar; ein abgebrochener
oder durch neue Eingaben überholter Lauf gibt keinen Apply frei.

## Markdown

### Markdown als HTML exportieren

Auf dem Mac steht der Befehl im Menü **Markdown**, unter Linux im Menü
**Werkzeuge**. Fastra exportiert den aktuellen Quelltext oder die aktuelle
Fassung aus dem Schreibmodus. Das HTML enthält Tabellen, Verweise und
eingebettete lokale PNG-, JPEG-, GIF- und WebP-Bilder. Relative Links behalten
ihren Pfad und werden im Browser vom Speicherort der HTML-Datei aus aufgelöst.
Formeln und Diagramme bleiben als Text beziehungsweise Code erhalten.

Der Export verarbeitet bis zu 4 MiB Markdown und erzeugt bis zu 32 MiB HTML.
Ein fehlendes oder nicht lesbares Bild wird gemeldet. Die Markdown-Datei und
ihre Bilder bleiben beim Export unverändert.

### Lokale Markdown-Verweise prüfen

**Markdown → Lokale Verweise prüfen…** öffnet die Befundliste (Linux: **Werkzeuge → Lokale Markdown-Verweise prüfen …**). Wähle **Dokument**
oder bei geöffnetem Projekt **Projekt**, dann **Prüfen**. **Nur Probleme anzeigen**
blendet vorhandene Ziele aus. Wähle einen Befund und **Zur Quelle** für den Sprung
zur Quellzeile; WYSIWYG wechselt dabei in den Quelltext. Geänderte oder geschlossene
Quellen brauchen eine neue Prüfung. **Abbrechen** beendet den Lauf.

Die Prüfung liest ausschließlich lokal und schreibt keine Dateien. Netzadressen
(einschließlich `https:`, `mailto:` und fremden `file:`-Hosts) werden gezählt und
übersprungen. Relative Dateipfade brauchen eine gespeicherte Ausgangsdatei;
eigene Anker funktionieren auch ungespeichert. Pfad und echtes `#`-Fragment werden
vor dem Decodieren getrennt: `%23` bleibt Teil des Dateinamens. Referenzlinks folgen
CommonMark; nicht definierte Referenzen sind wörtlicher Text. Code und Kommentare
zählen nicht als Verweise.

Überschriftenanker folgen der bestehenden Fastra-Konvention: Kleinbuchstaben,
Buchstaben/Ziffern behalten, andere Zeichen als zusammengefasste Bindestriche.
Setext-Überschriften und Inline-Auszeichnungen zählen. Gleiche Überschriften oder
HTML-IDs sind **mehrdeutig**; automatisch nummerierte Anker werden nicht behauptet.
Gequotete HTML-`href`/`src` und `id` werden geprüft; `name` zählt nur an einem
`a`-Element als Sprungziel. Ungequotete Attribute,
CSS, `srcset`, Skripte, Stile und Anker fremder Dateiformate bleiben sichtbar ungeprüft.

Im Projektbereich zählen nur Dateien der geprüften Wurzel; eine äußere aktive
Datei bleibt außen vor. Offene Dateien mit bewusst gewähltem Markdown-Format
werden ebenfalls berücksichtigt. Ein Bereichswechsel verwirft den alten Bericht.
Die Liste nennt ihre tatsächlich geprüfte Projektwurzel. Unter Linux bleiben unbekannte Dateisystemtypen und Netzwerk-Mounts ungeprüft; Symlinks werden vor jedem weiteren Zugriff schrittweise aufgelöst.

Projekt-Ausschlüsse gelten; versteckte Dateien, Paketinhalte und Symlinkquellen
bleiben außen vor. Lokale Symlinkziele sind zulässig. Grenzen: 200 Markdown-Dateien,
10 MiB und 200.000 CR/LF-Zeichen je Quelle, 64 MiB Quelltext sowie jeweils 10.000
Verweise und Anker insgesamt. Lesefehler, nicht dekodierbare Quellen, Grenzen und
Abbruch ergeben eine unvollständige Liste. Offene Projektdateien dieses Fensters
zählen in ihrer aktuellen Fassung. Der Bericht ist eine datierte Momentaufnahme;
**Erneut prüfen** liest externe Änderungen neu.


Im visuellen Schreibmodus beginnen Überschriften, Text und Tabellen am selben linken Rand. Breite Tabellen lassen sich bei Bedarf horizontal scrollen. Die separate Vorschau behält ihre zentrierte Lesespalte.

Klicke mit der rechten Maustaste auf einen Link im visuellen Schreibmodus. **Im Standardbrowser öffnen** öffnet eine Webadresse. Bei einer E-Mail-Adresse startet **Im Mailprogramm öffnen** das Standardprogramm. **Als separate Datei öffnen** öffnet eine verlinkte Markdown-Datei in einem eigenen Tab desselben Fensters oder aktiviert ihren vorhandenen Tab. Relative Pfade beziehen sich auf den Ordner der gespeicherten Datei. Ein Abschnitt hinter `#` wird dabei nicht angesprungen. **Link kopieren** übernimmt die Adresse einschließlich eines solchen Abschnitts.

Über jedem Codeblock steht ein Kopierknopf. Er kopiert den dargestellten Code als Klartext, einschließlich Leerzeichen und Zeilenumbrüchen, ohne Markdown-Zäune oder Syntaxfarben. Mit Tastaturfokus lässt sich der Knopf per Leertaste auslösen; ein Häkchen bestätigt die Kopie. Quelle und Rückgängig-Verlauf bleiben unverändert. Im Ausdruck fehlen die Knöpfe.

Bei Markdown-Dokumenten zeigt die geteilte Ansicht rechts die gerenderte
Vorschau — bei einer `.md`-Datei automatisch, sonst sobald du das Format
im Sprach-Chip der Fußzeile auf Markdown stellst: Tabellen, Codeblöcke mit Syntaxfarben, Formeln (KaTeX) und
Mermaid-Diagramme — vollständig lokal, ohne Netzzugriff. Ein **Klick in
die Vorschau** springt im Editor zur passenden Quellzeile. Umgekehrt richtet
ein **Klick in den Quelltext** die Vorschau möglichst an derselben Stelle aus.
Beim Bearbeiten aktualisiert Fastra die geänderten Vorschau-Blöcke. Unveränderte
Blöcke behalten ihre Auswahl, den sichtbaren Ausschnitt und ihre Code-Kopierknöpfe.
Änderungen an Referenzdefinitionen werden in allen betroffenen Blöcken sichtbar.
Kopieren aus der Vorschau liefert echten Rich-Text (Überschriften, Listen, Fettung
bleiben erhalten). Aus dem Editor kopiert Fastra dagegen immer reinen Text:
ohne Schrift und Farbe und ohne dass ein Zielprogramm beim Umwandeln etwas
verändern kann.

**Symbole, die in der Vorschau schmal aussehen:** Manche Zeichen sind laut
Unicode Textzeichen und werden erst mit einem angehängten Variantenselektor
(U+FE0F) zum farbigen Emoji — zum Beispiel `⏸`, `⏹` oder `▶`. Der Editor zeigt
sie trotzdem farbig, weil macOS für sie nur die Emoji-Schrift besitzt; die
Vorschau folgt der Unicode-Regel und zeigt die schmale Textform, genau wie
Browser, GitHub oder Keynote. Fastra verändert die Datei dabei nicht. Soll das
Symbol überall farbig erscheinen, muss der Variantenselektor im Text stehen —
dafür gibt es **Text → Emoji-Darstellung erzwingen (U+FE0F)**.

### Besondere Vorschau-Syntax

Fastra verwendet GitHub-Flavoured Markdown und ergänzt es in der Vorschau um
die folgenden lokalen Darstellungen.

**Sichtbare Leerzeilen:** Eine Quellzeile ausschließlich aus mindestens zwei
normalen ASCII-Leerzeichen (`U+0020 U+0020`) erscheint als genau eine
vollständig leere Textzeile. Im folgenden Beispiel steht `␠` zur Erklärung für
ein normales Leerzeichen; die Zeichen `␠` werden nicht mit eingegeben:

```text
Erster Absatz
␠␠
Zweiter Absatz
```

Eine leere Zeile oder genau ein Leerzeichen folgt weiterhin CommonMark. Zwei
Leerzeichen am Ende einer **nichtleeren** Zeile und ein Backslash bleiben
normale harte Umbrüche. In eingerückten oder mit Backticks/Tilden begrenzten
Codeblöcken gilt die Erweiterung nicht. Beim Kopieren wird die sichtbare
Leerzeile als normaler Zeilenumbruch übernommen.

In Zitaten stehen die Leerzeichen hinter dem Zitatmarker (`>   `). Mehrere
harte Umbrüche im Fließtext oder in einem leeren WYSIWYG-Absatz bleiben als
saubere sichtbare Leerzeilen aus zwei Leerzeichen (`  `) erhalten, ohne
HTML-`<br>`-Tags einzufügen; `<br>` bleibt auf Überschriften, Tabellenzellen
und mehrfache Umbrüche innerhalb von Listenpunkten beschränkt.

**Textmarker:** Text zwischen zwei Gleichheitszeichen-Paaren wird mit einem
festen, zum hellen oder dunklen Erscheinungsbild passenden Hintergrund
hervorgehoben, zum Beispiel `==wichtig==`. Andere Markdown-Auszeichnungen
können darin verschachtelt werden; in Inline-Code und Codeblöcken bleiben die
Gleichheitszeichen wörtlich. Diese Schreibweise ist eine Fastra-Erweiterung und
gehört nicht zum GFM-Standard.

Ein einzelnes Gleichheitszeichen im Text braucht keinen Backslash, zum Beispiel
`Export als CSV = OK`. Auch beim Kopieren und Bearbeiten im WYSIWYG-Modus bleibt
dieses Zeichen unverändert.

**Formeln (KaTeX):** Formeln stehen inline zwischen einzelnen Dollarzeichen,
zum Beispiel `$E = mc^2$`. Ein eigener Formelblock beginnt und endet mit je
zwei Dollarzeichen:

```text
$$
\int_0^1 x^2\,dx = \frac{1}{3}
$$
```

**Mermaid-Diagramme:** Ein Codeblock mit der Sprache `mermaid` wird als Diagramm
gerendert. Andere Codeblöcke bleiben normaler, syntaxhervorgehobener Code:

````markdown
```mermaid
flowchart LR
  Start --> Prüfung
  Prüfung --> Ergebnis
```
````

KaTeX und Mermaid werden aus der App geladen und vollständig lokal ausgeführt;
die Vorschau benötigt dafür keinen Netzzugriff.

### Was die Vorschau nicht tut

Die Vorschau stellt ein Dokument dar, das jemand anderes geschrieben hat —
sie sieht aus wie ein harmloses Abbild der Datei und ist keins. Deshalb geht
sie nie ins Netz: `default-src 'none'`, entfernte Bilder werden neutralisiert,
lokale laufen über interne Tokens. Skripte laufen nicht, und Link-Schemata, die
ausführen statt zu navigieren (`javascript:`, `vbscript:`, `file:`, `data:`),
verwirft Fastra.

Ganz ohne HTML ginge es nicht: Der verbreitetste README-Aufbau ist ein
zentriertes Logo als `<p align="center"><img …></p>`. Fastra rendert deshalb
eine kleine, feste Menge an Elementen — Absätze, Auszeichnungen, Listen,
Tabellen, `<a>`, `<img>`, `<details>`/`<summary>` — und baut die Ausgabe dabei
neu auf, statt Eingabebytes durchzureichen.

Bei Werkzeugen, die Markdown schnell anzeigen, ist das nicht selbstverständlich.
Zwei Muster sind verbreitet: Entfernte Bilder werden geladen, wie sie
dastehen — wer die Datei geschickt hat, erfährt damit, dass und ungefähr wann
Sie sie geöffnet haben. Und Formel- oder Diagrammbibliotheken kommen beim
Anzeigen von einem öffentlichen CDN. Beides ist nicht bösartig und meist
umstellbar, aber selten sichtbar. Nachprüfen können Sie es bei jedem Werkzeug
selbst: ein Dokument mit einem entfernten Bild öffnen und die ausgehenden
Verbindungen beobachten.

## Zwei Ausschnitte derselben Datei

Mit **Quelltextansicht teilen** über der Quelle oder im Menü **Darstellung**
sehen Sie zwei Stellen desselben Dokuments übereinander. Die Trennlinie lässt
sich ziehen. Jeder Ausschnitt behält seine Auswahl, Faltung und Scrollposition.
Ein Klick in einen Ausschnitt bestimmt das Ziel für Editorbefehle, Suchsprünge
und die Statusanzeige.

Beide Ausschnitte bearbeiten denselben Text und denselben Undo-Verlauf.
Änderungen erscheinen sofort auf beiden Seiten; Rückgängig und Wiederholen
gelten gemeinsam. Speichern sichert weiterhin das Dokument. **Teilung schließen**
führt zur einzelnen Quelltextansicht zurück. Die Teilung gilt nur für dieses
Fenster; Tabwechsel merken beide Ausschnitte je Dokument.

Die Teilung steht für normale editierbare Quelltextdokumente zur Verfügung.
WYSIWYG, Vorschau, Hex, große Abschnittsansichten und schreibgeschützte
Sonderansichten verwenden ihre bisherigen Ansichten. Nach Rückkehr zur Quelle
kann die Teilung weiter genutzt oder über Darstellung geschlossen werden.

## Dokumentgliederung und Sprungverlauf

**Darstellung → Dokumentgliederung anzeigen** oder der Listenknopf öffnet die native
Gliederung. Markdown zeigt Überschriften, 4D zeigt Konstruktoren und Klassenfunktionen
mit Zeilennummern, einschließlich `get`/`set`-Accessoren und unterstützter Modifikatoren.
Eine 4D-Projektmethode ohne Klassenfunktionen erscheint unter ihrem Dateinamen.
Kommentare, Strings und SQL werden nicht als Funktionen ausgelegt. Die Gliederung ist
keine vollständige Syntaxprüfung; unvollständige oder nicht erkannte Kopfzeilen fehlen.
Weitere Codeformate erhalten keine behauptete Funktionsanalyse.

Die Pfeile und **Darstellung → Voriger Sprung / Nächster Sprung** führen durch
Gliederungssprünge, **Alt-Doppelklick → Gehe zum Ziel** und Quellsprünge aus lokalen
Markdown-Befunden. Der Verlauf gehört zum Fenster und umfasst seine geöffneten
Dokumente; andere Fenster behalten ihren eigenen Verlauf. Er merkt bis zu 100 Punkte.
Normales Blättern und Tippen erzeugen keine zusätzlichen Sprungpunkte.

Nach Quelländerungen werden Definitionen oder begrenzte Zeilenanker erneut gesucht.
Nur ein eindeutiges Ziel wird angesprungen. Geänderte, mehrdeutige, geschlossene oder
im Tabplatz ersetzte Ziele erklärt Fastra; ein fehlgeschlagener Rücksprung verschiebt
den Verlauf nicht. Geschlossene Dokumente werden nicht automatisch wieder geöffnet.
Navigation verändert und speichert keine Dokumentinhalte. Netzadressen werden vom
vorhandenen Zielbefehl erst auf deinen ausdrücklichen Klick extern geöffnet; sie
werden kein interner Sprungpunkt.

Neue Analysen und Zielauflösungen laufen im Hintergrund und verwerfen überholte
Ergebnisse. Grenzen: 10 MiB Quelle, 200.000 Zeilen und 10.000 Gliederungseinträge.
Die erneute Zeilenankersuche verwendet ebenfalls höchstens 10 MiB / 200.000 Zeilen;
sehr lange oder mehrdeutige Zeilen können nach Änderungen nicht sicher aufgelöst
werden. Unveränderte offene Dokumente benötigen diese erneute Suche nicht.

## Markdown schreiben

Fügst du eine eindeutige Markdown-Tabelle in einen leeren unbenannten Tab mit
automatischer Formatwahl ein, lässt Fastra den eingefügten Text im Quellmodus
stehen und schlägt beim Speichern `.md` vor. Aus Fastras WYSIWYG-Ansicht kopierte
Inhalte behalten beim Einfügen in einen leeren unbenannten Tab oder einen
Markdown-Quelltext-Tab ihr echtes Markdown; ein leerer Tab erkennt Markdown sofort
und nutzt deinen eingestellten Standardmodus. Einfache Listen, Text mit einzelnen
senkrechten Strichen und TSV-Tabellen reichen für die Markdown-Erkennung nicht
aus. Du kannst im Speichern-Dialog selbst `.md` wählen. Der Quelltext bleibt
erhalten und du kannst danach zur visuellen Bearbeitung wechseln. Unter Linux
erkennt Fastra Tabellen auch beim Einfügen per Mittelklick. Beim Speichern unter
einem neuen Markdown-Namen bleibt eine geöffnete Quellansicht aktiv.

Die **Dokumentgliederung** zeigt Markdown-Überschriften und springt im aktuellen
Bearbeitungsmodus zur Stelle. Ein Häkchen markiert den aktuellen Abschnitt. Codeblöcke
und geschütztes HTML zählen nicht als Überschriften. Der gemeinsame Sprungverlauf
ist im Abschnitt **Dokumentgliederung und Sprungverlauf** beschrieben.

**Tabellen bearbeiten:** Im WYSIWYG-Modus legt **Tabelle einfügen…** leere Zellen
an und setzt den Cursor in die erste Zelle. Klicke in eine Zelle und schalte
**Tabellenwerkzeuge** ein. Fastra merkt sich die Wahl und zeigt die Werkzeuge
in der vorhandenen Leiste, solange der Cursor in einer Tabelle steht. Über **Zeile** und
**Spalte** kannst du einfügen, löschen und verschieben; das Ausrichtungsmenü gilt
für die ganze Spalte. Die Kopfzeile und die letzte Spalte bleiben erhalten.
**Tab / Shift-Tab** wechseln zur nächsten bzw. vorigen Zelle; Tab in der letzten
Zelle fügt eine Datenzeile an. Am Zeilen- oder Zellenlimit erklärt eine Meldung,
warum keine neue Zeile eingefügt wird. Shift-Tab in der ersten Zelle verlässt die Tabelle.

In Zellen sind Fett, Kursiv, Hervorhebung, Code, Links und Zeilenumbrüche möglich.
„Normaler Text“ entfernt die Formatierung innerhalb der gewählten Zelle.
Überschriften, Listen, Zitate und weitere Tabellen lassen sich in einer
Markdown-Tabellenzelle nicht speichern; diese Buttons sind dort gesperrt und
erklären die Grenze im Tooltip.

**TSV einfügen…** zeigt tabulatorgetrennten Text aus der Zwischenablage in einem
bearbeitbaren Dialog. Einfügen beginnt an der aktuellen Zelle, ersetzt die
Zielzellen und erweitert die Tabelle bei Bedarf. Auch direktes Einfügen von
mehrzeiligem oder tabulatorgetrenntem Klartext in eine Zelle nutzt diesen Weg.
Formatkürzel und Formeln bleiben dabei Klartext. Führende, mehrfache und
nachgestellte Leerzeichen bleiben auch nach Speichern und erneutem Öffnen erhalten.
Grenzen: 1.000 Zeilen,
100 Spalten, 10.000 Zellen und 1 MiB eingefügter Text. Es gibt keine Teilübernahme
bei Überschreitung. Strukturänderungen lassen sich mit ⌘Z/⇧⌘Z rückgängig machen
und wiederholen. Verbundene HTML-Zellen und Auswahlen über mehrere Zellen
bekommen keine Strukturänderung; Fastra zeigt den Grund an. Während du eine Auswahl ziehst, bleibt die Werkzeugleiste stabil. Einzeiliger eingefügter Text erzeugt beim Ersetzen des gesamten Zellinhalts keinen zusätzlichen Umbruch.

**WYSIWYG:** Beim ersten Öffnen eines Markdown-Dokuments fragt Fastra, ob du direkt
in der formatierten Ansicht oder mit Quelltext und Vorschau arbeiten möchtest.
Im WYSIWYG-Modus bleiben Markdown-Kürzel verborgen. Die Format-Toolbar funktioniert
in beiden Modi. Tippen, Formatieren und Rückgängig erfolgen direkt im Dokument.
Beim Formatieren eines vorhandenen Blocks bleiben seine trennenden Leerzeilen
erhalten, etwa beim Nummerieren einer Liste vor einer Linkdefinition. Beim
letzten Block bleiben auch die Zeilenenden am Dateischluss erhalten.
Auch die freie Fläche unter einem kurzen Text gehört zum Editor: Klicke dort,
um weiterzuschreiben. Bewusst sichtbare Leerzeilen lassen sich genauso per Tastaturkürzel oder Toolbar direkt in eine Überschrift, Liste oder ein Zitat umwandeln.
Wo Markdown-Trennzeichen eine gewählte Formatierung nicht eindeutig ausdrücken
können, verwendet Fastra erlaubte HTML-Auszeichnungen im Quelltext, damit die
Darstellung beim Speichern und Wiederöffnen erhalten bleibt.
Auf dem Mac prüft Fastra sowohl laufend eine Sekunde nach der letzten Eingabe als
auch vor dem Speichern aus der WYSIWYG-Ansicht den sichtbaren Text, Blocktypen (Überschriften, Listen, Zitate),
Inline-Formatierungen und absichtliche Umbrüche im erzeugten Markdown. Wenn eine
Abweichung, ein wirkungsloser Befehl oder eine Störung auftritt, bleiben deine Eingaben im offenen Editor
erhalten. Über das Stethoskop-Symbol in der Werkzeugleiste, das Warnbanner oder
**Markdown → WYSIWYG-Diagnoseprotokoll…** lässt sich jederzeit eine anonymisierte
Diagnose ohne Dokumentinhalt kopieren oder ein vollständiges Protokoll für eine
Fehlermeldung sichern. Beide Berichte zählen die seit dem Start eingeblendeten
Speicherhinweise nach Ursache. Bleibt derselbe Hinweis sichtbar, zählt er nur
einmal. Die Zähler bleiben lokal und beginnen beim nächsten Start bei null.
Mit **Protokoll sichern…** im Hinweis sicherst du den Stand beim Auftreten der
Warnung. Der Hinweis lässt den Text frei. Mit dem Kreuz blendest du ihn aus und siehst wieder die Werkzeuge.
Aus einer Speicherwarnung exportierst du die Diagnose des Dokuments, das du
gerade sichern wolltest. Mit **Trotzdem speichern** schreibst du den geprüften
Markdown-Stand. Beim Wiederöffnen kann die formatierte Ansicht von deiner
aktuellen Ansicht abweichen. Den unveränderten Tab kannst du danach ohne weitere
Rückfrage schließen. Nach einer weiteren visuellen Änderung fragt Fastra beim
Schließen erneut nach. **Abbrechen** lässt die Änderungen im Editor.
Geschützte HTML- und Formelbereiche lassen sich im WYSIWYG-Modus nicht
formatieren. Fastra erklärt dies vor der Änderung; bearbeite solche Bereiche
im Markdown-Quelltext.

Normale Codeblöcke lassen sich auch unter Linux im WYSIWYG-Modus mit Syntaxfarben bearbeiten. Mermaid bleibt geschützt und wird als Diagramm dargestellt. Fehlerhafte Diagramme behalten ihren Code und zeigen eine Meldung; ihre Quelle bearbeitest du im Quelltextmodus.

**Return** beginnt einen neuen Absatz mit etwas Abstand. **Shift-Return (⇧↩)**
beginnt eine neue Zeile im selben Absatz, ohne zusätzlichen Absatzabstand.
Den gleichen Zeilenumbruch fügt der **↵-Button** neben den Formatierungsbuttons
für Fett und Kursiv ein; sein Tooltip nennt auch das Tastenkürzel.

Ein Minus mit anschließendem Leerzeichen beginnt eine Aufzählung. Return setzt
die Liste fort; Return in einem leeren Listenpunkt beendet sie. Fett und Kursiv
sind auch innerhalb von Überschriften dauerhafte Textauszeichnungen.

Kopierst du einen Textausschnitt aus einem Listenpunkt, bleibt die Formatierung
beim Einfügen in der Zeile erhalten. Wählst du den ganzen Listenabsatz aus,
kopierst du auch die Aufzählung oder Nummerierung.

Im WYSIWYG-Modus rückt **Tab** einen Listenpunkt um eine Ebene ein;
**⇧Tab** rückt ihn wieder aus. Das funktioniert auch mit nummerierten Listen
und Aufgabenlisten. Außerhalb von Listen und Tabellen fügt Tab vier geschützte
Leerzeichen ein, die ihre sichtbare Breite auch nach dem Speichern behalten; in Codeblöcken
fügt Tab ein Tabulatorzeichen ein. **Markdown → Aufgabenliste** oder der
Kästchen-Button in der Format-Toolbar erstellt ankreuzbare Aufgaben. Ein Klick
auf ein Kästchen ändert seinen Zustand; ⌘Z macht das rückgängig.
Absichtlich leere Listenpunkte bleiben beim Kopieren und Einfügen erhalten.
Auch ausgewählte Textteile behalten beim Kopieren und Ausschneiden ihre
Auszeichnungen und Links sowie den Überschriften-, Zitat-, Listen- oder
Codeblock-Kontext. Unterstreichung und Hoch-/Tiefstellung bleiben als erlaubtes
HTML erhalten. Benachbarter Text wird nicht mitkopiert; ausgewählter Zelltext
lässt sich mit seiner Inline-Formatierung ohne eine zusätzliche Tabelle einsetzen.
Formatierungen mit geschützten Leerzeichen können im Quelltext als Inline-HTML
erscheinen, damit ihre Darstellung beim Speichern und Moduswechsel erhalten bleibt.
Ausschneiden (⌘X) nimmt auch die Quellen geschützter Formeln und Diagramme mit;
⌘Z stellt die ausgeschnittene Auswahl wieder her. Kopierte und ausgeschnittene
Bilder besitzen eigene Bilddaten und lassen sich auch nach dem Schließen der
Quelle einfügen. Auch ein noch laufender Kopierexport bleibt nach einem Tabwechsel
oder dem Schließen der Quelle verfügbar. Beginnt während des Exports eine
Dokumentaktion wie Speichern oder Schließen, wird ein ausstehendes Ausschneiden
als Kopie abgeschlossen; die Auswahl bleibt im Dokument erhalten. Im Quelltext erhalten
Listenbefehle die vorhandene Einrückung und die Zeilenenden des Dokuments.
Beim Wechsel von Aufgabenlisten zu Aufzählungen oder nummerierten Listen
werden die Kästchen entfernt.

Der Button rechts vom **Text/Hex-Umschalter** (⌃⇧⌘M) wechselt die Ansicht nur für
das aktuelle Dokument. Unter **Einstellungen → Markdown** ändert
„Markdown im WYSIWYG-Modus bearbeiten“ den Standard für weitere Dokumente.

**Im formatierten Text suchen:** ⌘F oder die Lupe in der Markdown-Leiste öffnet
die Textsuche direkt über dem Dokument. Return/⌘G und ⇧Return/⇧⌘G gehen zum
nächsten beziehungsweise vorigen Treffer; die Pfeilbuttons tun dasselbe.
„Aa“ beachtet die Groß-/Kleinschreibung. Die Suche findet sichtbaren Text auch
über Fett-/Kursivgrenzen hinweg und verändert weder Markdown noch Undo.
Escape oder × schließt die Leiste. Suchbegriffe werden pro geöffnetem Dokument
nur im Arbeitsspeicher gemerkt.

**Quelltext…** in dieser Leiste beziehungsweise **Suchen → Markdown-Quelltext
suchen und ersetzen…** (⌥⌘F) öffnet die vollständige Suche für Markdown-Kürzel,
RegEx und Ersetzungen. Ein Sprung zu einem Treffer dieser Suche oder einer
Mehrdatei-Suche übernimmt zuerst deine letzten Eingaben und
wechselt für dieses Dokument zum Quelltext-Modus. Dort wird auch ein Treffer in
Markdown-Kürzeln exakt ausgewählt. Der Standard für andere Dokumente bleibt erhalten.

Unveränderte Blöcke behalten ihre Originalschreibweise. Bearbeitete Absätze werden
in gültiges Markdown zurückübersetzt; wörtliche Sonderzeichen werden geschützt.
Formeln, Diagramme und HTML-Blöcke bleiben geschützte Elemente. Sie lassen sich
mitkopieren oder als Ganzes entfernen; ihre innere Struktur wird nicht visuell
bearbeitet. Auch unvollständiges Markdown lässt sich öffnen und weiterbearbeiten.

**Speichern unter:** Beim Wechsel in einen anderen Ordner kopiert Fastra nur die
lokalen Bilder, die dieses Dokument tatsächlich verwendet, in dessen `images`-
Ordner. Andere Bilder, unbenutzte Referenzdefinitionen und Codebeispiele werden
nicht mitgenommen. Fehlende benötigte Bilder brechen die Speicherung mit einer
Meldung ab. Vorhandene Zieldateien werden nicht überschrieben.

Bei Markdown-Tabs erscheint über dem Editor eine **Format-Toolbar**; die
gleichen Befehle liegen im Menü „Markdown“ und im Rechtsklickmenü. Sie
wirken als normale, mit ⌘Z widerrufbare Textänderungen auf die Auswahl
bzw. die Cursor-Zeile: Fett (⌘B), Kursiv (⌘I), Hervorheben (⇧⌘H),
Code (⇧⌘K),
Überschrift 1–3 (⌘⌥1–3), zurück zu normalem Text (⌘⌥0), Aufzählung
(⇧⌘8), nummerierte Liste (⇧⌘7), Zitat (⇧⌘9), Link (⌘K) und
„Tabelle einfügen…“ (⌥⇧⌘T; kleiner Dialog: Spalten, Kopfzeile ja/nein).
Im WYSIWYG-Modus wandelt **Normaler Text** (⌘⌥0) ohne Auswahl den aktuellen Block
wieder in einen Absatz um und beendet die aktive Tipp-Formatierung, ohne bereits
vorhandene Formatierungen im Absatz zu entfernen; bei markiertem Text entfernt der
Befehl die Inline-Formatierung genau auf der Auswahl. **Link** (⌘K) ohne Auswahl
fügt die eingegebene Adresse direkt als sichtbaren Link ein.

Der Toolbar-Befehl **Harter Zeilenumbruch** (⌥⌘↩, im WYSIWYG-Modus auch ⇧↩,
⌥↩ oder ⌥⇧↩) fügt im Quelltext am Ende der Auswahl — im WYSIWYG an der
Einfügemarke bzw. unter Ersatz einer aktiven Auswahl — zwei normale
Leerzeichen und einen Zeilenumbruch ein. Wiederholtes Drücken im Fließtext
erzeugt im WYSIWYG-Modus eine sichtbare Leerzeile (`  `) statt `<br><br>`.
So bleibt die zugrunde liegende Markdown-Schreibweise im Quelltextmodus sauber,
HTML-frei und mit ⌘Z widerrufbar.

**Formatiert als Markdown einfügen** (⇧⌘V) wandelt HTML- oder RTF-Inhalt aus
Browsern und Office-Programmen mit dem separat installierten Werkzeug
`md-clip` um. Fastra bindet Fenster, Tab, Editor und Auswahl beim Start der
Umwandlung. Wechselst du währenddessen das Ziel oder bearbeitest den Inhalt,
wird kontrolliert abgebrochen und nichts in ein anderes Dokument eingefügt.

Rasterbilder mit einer Auflösung über 72 dpi werden in Vorschau und WYSIWYG
in ihrer logischen Größe dargestellt; ein Retina-Bild mit 144 dpi erscheint
mit halber Pixelbreite. Die Bilddatei und der Markdown-Quelltext bleiben unverändert.
Explizite HTML-Bildgrößen haben Vorrang.

**Bilder kopieren:** Kopieren aus Vorschau oder WYSIWYG liefert lokale Bilder
als eingebettete HTML-Daten und als RTFD-Bildattachments an andere Apps.
Die Bilddaten werden im Hintergrund ergänzt. Es gelten 32 MiB pro Bild und
64 MiB für die gesamte Kopie; nicht lesbare oder zu große Bilder bleiben als
Alt-Text erhalten. Ändert sich die Zwischenablage währenddessen, wird sie
nicht nachträglich überschrieben. Innerhalb Fastras bleibt die Markdown-Kopie
mit ihren Bildverweisen verfügbar.

**Bilder einfügen:** Ein Bild aus der Zwischenablage (⌘V) oder eine gezogene
Bilddatei wird im Unterordner `images` gespeichert und im Dokument verlinkt.
Die Kopien erhalten möglichst kurze Namen (`1.png` bis `9.png`, dann `a.png`
usw.). Originaldateien bleiben erhalten; ihre Namen werden für neue Kopien
nicht übernommen. PNG/JPEG/GIF behalten beim Einfügen aus der Zwischenablage
ihr Format, andere Formate werden PNG. Dateien werden unverändert kopiert.
Jede Einfügung erzeugt eine eigene Kopie mit freier Nummer, auch bei gleichen
Bilddaten. Speichere
neue Dokumente vor dem Einfügen von Bildern (⌘S).

Beim Einfügen von Fastra-Markdown übernimmt Fastra lokale Bilder nur aus den
mitkopierten Bilddaten. Fehlen diese Daten oder sind sie ungültig, bricht
Fastra das Einfügen ab. Die Quelldateien liest es dabei nicht nach.

Pro Dateiendung stehen 9.999 Bildnamen zur Verfügung. Sind alle belegt oder
für Rückgängig reserviert, erklärt Fastra die Grenze und fügt keinen Link ein.
Vorhandene Bilder bleiben erhalten.
Unter Linux kann eine fehlgeschlagene Einfügung einen Wiederherstellungsort
nennen. Prüfe den angezeigten Pfad und bewahre vorhandene Dateien auf.

Ein Klick wählt ein Bild im WYSIWYG-Modus aus. Mit der Löschtaste oder
**Rechtsklick → Löschen** entfernst du es; ⌘Z stellt es wieder her.
Bei schon gespeicherten Bildern wird die Datei erst beim nächsten Speichern
entfernt, damit der bisherige Plattenstand gültig bleibt. Bilder anderer
Markdown-Dateien im selben Ordner und anderer offener Dokumente bleiben erhalten.
Dateien außerhalb des unmittelbaren `images`-Ordners werden nicht automatisch entfernt.

Unter Linux meldet Fastra verweigerte Schreibrechte, wenn eine Bilddatei bei Rückgängig im `images`-Ordner bleibt. Behebe die Rechte und öffne im Bildmenü „Rücknahmedaten“, um die Bildrücknahme erneut zu versuchen.

Auf macOS wartet „Umbenennen“ in der Dateien-Seitenleiste auf laufende
Bildaktionen. Beim Umbenennen einer Markdown-Datei im selben Ordner mit
gleicher Dateiendung bleiben Rückgängig und Wiederholen im visuellen Editor verfügbar.

Entfernte Undo-Bilder liegen im Arbeitsspeicher. Bildbytes und Metadaten wie Finder-Tags, Zugriffsrechte
einschließlich macOS-Zugriffsregeln (ACLs), Eigentümer und Gruppe
teilen sich insgesamt 512 MiB für alle Fenster.
Lassen sich die Metadaten nicht wiederherstellen, bleibt die Bilddatei erhalten.
Kann Fastra im Bilderordner keine Prüfdatei für die Wiederherstellung anlegen,
zeigt „Rückgängig“ die Ursache an, etwa einen verweigerten Schreibzugriff.
Bei Platzmangel entfällt der älteste betroffene Dokumentverlauf vollständig.
Übersteigt schon eine einzelne Bildaktion das Limit, entfällt ihr Verlauf sofort.
Schließen oder Beenden gibt die gespeicherten Undo-Bilder frei.

⌘Z nach einer noch ungespeicherten Einfügung entfernt auch die neu erzeugte
Bilddatei; Redo stellt beides wieder her, solange der Verlauf verfügbar ist.
Ist ein benötigtes Bild auf der Platte geblieben, verwendet Wiederholen die aktuelle Datei am selben Pfad. Fehlt sie, zeigt Fastra den Pfad an und wartet mit dem Wiederholen auf die Datei.
Die ursprüngliche Quelldatei wird dafür nicht benötigt. Die Nummer bleibt bis zum Verwerfen des Undo-Schritts reserviert.
„Speichern unter“ nimmt nur noch verwendete Bilder mit. Beim Wechsel in einen
anderen Ordner beginnt der Markdown-Undo-Verlauf neu, damit alte relative
Bildpfade nicht in die neue Datei gelangen. Markdown und `images` können gemeinsam
kopiert, umbenannt und verschoben werden.

**Markdown → Images-Ordner aufräumen…** zeigt die unbenutzten Dateien im
unmittelbaren `images`-Ordner vor dem Löschen an. Speichere das Dokument vorher.
Andere Markdown-Dateien im selben Ordner, offene Dokumente und laufende
Bild-Undo-Schritte schützen ihre Dateien. Unterordner und symbolische Links
werden nicht entfernt. Auch Bild- und Downloadverweise zählen, die die Vorschau
nicht darstellt. Nicht unterstützte Dateiformate bleiben erhalten. Bei CSS,
alternativen HTML-Bildquellen oder Vorlagen bleiben vorsichtshalber alle Dateien
im betroffenen Images-Ordner erhalten. Nach Bestätigung prüft Fastra die Vorschau erneut.
Wenn die Vorschau durch geänderte Kandidaten veraltet ist, löscht Fastra nichts
und fordert dich auf, „Images-Ordner aufräumen“ erneut zu öffnen.
Bei einem Teilfehler nennt Fastra bereits entfernte, zurückgestellte und
erhaltene Pfade samt Ursache. Dabei können Dateien in einem privaten
Arbeitsordner erhalten bleiben. Nach einem unvollständigen Undo behält Fastra
die benötigten Bilddaten während der Sitzung für Redo. Nach einem Neustart
wird aus erhaltenen Dateien kein Undo-Verlauf wiederhergestellt.
Fehlermeldungen behalten die Ursache und Pfadangaben des abgeschlossenen
Bildvorgangs, auch wenn anschließend eine weitere Bereinigung läuft.
Ein später bestätigter Bildverweis beendet eine nur wegen geänderter offener
Referenzen abgewiesene Bereinigung ohne alte Abbruchwarnung. Echte frühere
Dateifehler und Teilfortschritte bleiben bis zu ihrer belegten Auflösung
sichtbar. Als früher erhalten gemeldete Pfade wurden nicht erneut geprüft;
Fastra sucht oder bereinigt solche abgetrennten Reste nicht automatisch.

Lässt sich die Prüfung offener Dokumente nicht stabil abschließen, endet das
Undo im Quelltext- und WYSIWYG-Modus trotzdem. Bereits wiederhergestellte
Zielbilder bleiben mit dem zugehörigen Text erhalten. Fastra warnt, dass
verbliebene Bilddateien nicht weiter bereinigt wurden. Für Redo benötigte
Bilddaten bleiben während der Sitzung erhalten.

Nach einem so abgeschlossenen visuellen Undo zeigt ein erfolgreiches Redo die
erledigte reine Abbruchursache nicht erneut. Echte Dateifehler und noch
ungelöste Restpfade bleiben weiterhin gemeldet.

Fastra veröffentlicht eine Bilddatei erst nach der vollständigen Kopie und
überschreibt keine gleichzeitig entstandene Datei. Wird der echte
`images`-Ordner währenddessen durch einen symbolischen Link ersetzt, bricht
die Ablage ab und schreibt nichts ins Linkziel.

Die Ablage bestätigt Erfolg erst nach der Synchronisierung der Datei und der
benötigten Ordnereinträge. Scheitert der Abschluss nach der Veröffentlichung,
kann eine vollständige Bildkopie erhalten bleiben. Die Fehlermeldung nennt
den Pfad; es wird kein neuer Bildlink eingefügt. Ein fehlgeschlagenes Redo
lässt den Text unverändert und kann erneut versucht werden. Leere
`images`-Ordner bleiben auch nach Rückgängig oder einem Fehler erhalten.

### HTML in der Vorschau

Markdown-Dateien enthalten oft etwas HTML — am häufigsten ein zentriertes Bild
am Anfang eines README. Die Vorschau zeigt davon eine bewusst kleine Auswahl:
Absätze, Textauszeichnungen, Listen, Tabellen, Links, Bilder sowie
`<details>`/`<summary>`.

Alles andere wird stillschweigend weggelassen, darunter `<script>`, `<style>`,
`<iframe>` und `<svg>`, außerdem sämtliche Ereignis-Attribute und die Angaben
`style`, `class` und `id`. Damit kann eine fremde Datei in der Vorschau nichts
ausführen, nichts nachladen und sich auch nicht über die Darstellung legen.
Passt an einem HTML-Abschnitt etwas nicht in dieses enge Raster, entfällt der
ganze Abschnitt — lieber sichtbar zu wenig als unbemerkt zu viel.

Bilder aus solchen HTML-Abschnitten werden wie Markdown-Bilder behandelt:
lokale Dateien erscheinen, entfernte Adressen werden nicht geladen. Das Öffnen
einer Markdown-Datei erzeugt also weiterhin keinen Netzverkehr.

## Dokumente in Markdown umwandeln

Ist das separat installierte Werkzeug **Poor Man's Text** vorhanden, kann Fastra
ganze Dokumente in Markdown umwandeln. Für jedes erkannte Format — etwa DOCX,
ODT, RTF, PDF, Tabellen, Präsentationen, Bilder und E-Mails — erscheint vor dem
Öffnen eine Rückfrage: **In Markdown umwandeln**, **Als Quelltext öffnen** oder
**Abbrechen**. Das gilt im Öffnen-Dialog, im Finder, bei Drag-and-drop, auf dem
Willkommensbildschirm, unter „Zuletzt benutzt“, in der Projekt-Seitenleiste und
beim Öffnen aktueller Dateien aus Git-Ansichten. **Abbrechen** öffnet und verändert
nichts. Der Umwandlungsbefehl bleibt auch im Menü **Ablage**, im Rechtsklickmenü
der Projekt-Seitenleiste und über dem geöffneten Original erreichbar.

Für die Rückfrage muss `poormans-text --formats --json` den Formatkatalog
liefern. Für RTF und RTFD muss Pandoc die Option `--sandbox` unterstützen.

Es läuft appweit höchstens eine Umwandlung. In einem zweiten Fenster bleibt das
eigene Angebot sichtbar, erklärt aber den laufenden Vorgang und ist bis zu
dessen Abschluss nicht anklickbar.

Während der Umwandlung zeigt die Leiste die aktuelle Phase und, soweit das
Werkzeug sie kennt, Seiten-, Tabellen- oder andere Zähler. **Abbrechen** beendet
den laufenden Vorgang. Fastra wartet auf das Ende des Werkzeugs, räumt den
Arbeitsordner auf und übernimmt keine Ausgabe. Die Quelle bleibt unverändert.
Ältere Werkzeugstände ohne Fortschrittsmeldungen zeigen weiter den laufenden
Vorgang und bleiben ebenfalls abbrechbar.

Dokumentpakete wie `.rtfd` und MBOX liegen als Ordner auf der Platte. Fastra
fragt beim Öffnen und in der Projekt-Seitenleiste, ob es sie umwandeln oder
**Als Ordner öffnen** soll. Ein Format kann sowohl Dateien als auch Pakete
unterstützen; maßgeblich ist der Katalog des installierten Werkzeugs.

**Wo das Ergebnis landet:** normalerweise direkt neben dem Original. Kann Fastra
dort nichts speichern, etwa bei einem Anhang aus Apple Mail, öffnet sich
**Markdown speichern unter …**. Wähle dort den Zielordner für Markdown und Bilder.
Mit **Abbrechen** wird kein Ergebnis gespeichert. Entstand nur Text, liegt er als
`Name.md`. Wurden Bilder mit herausgelöst, als Ordner `Name` mit `Name.md` und
einem Unterordner `images`. Ist der Name schon belegt — zum Beispiel weil
`Bericht.rtf` und `Bericht.docx` nebeneinanderliegen —, weicht Fastra auf
`Bericht-2` aus. Vorhandene Dateien werden nie überschrieben, und das
Originaldokument bleibt unverändert.

Sammlungen wie MBOX und ENEX behalten ihren vollständigen Ergebnisordner mit
Übersicht, Einzeldokumenten und Anlagen. Fastra öffnet die vom Werkzeug gemeldete
Übersicht (etwa `index.md`); ihre relativen Verweise bleiben erhalten.

Die Umwandlung ist bewusst verlustbehaftet: Markdown kann Struktur, Links,
einfache Auszeichnungen, Listen und Bilder erhalten, aber nicht jede Schrift und
kein Layout. Meldet das Werkzeug solche Verluste, stehen sie nach der Umwandlung
in der Leiste über dem Editor.

**Welche Formate angeboten werden**, fragt Fastra beim Start direkt bei Poor
Man's Text ab und merkt sich die Antwort fünf Minuten. Kann das Werkzeug später
mehr Formate, nutzt Fastra sie ohne eigenes Update — hast du gerade
aktualisiert und willst nicht warten, starte Fastra neu. Fehlt das Werkzeug
selbst, wird schlicht nichts angeboten. Ist es installiert, fehlt aber ein von
ihm benötigtes Zusatzprogramm (meist Pandoc), sagt Fastra das offen: Die Leiste
über dem Editor beziehungsweise die Rückfrage beim Öffnen erklärt, was
fehlt — Pandoc installierst du im Terminal mit `brew install pandoc` und
startest Fastra danach neu.

## Sprachen und Syntaxfarben

Fastra erkennt die Sprache an der Dateiendung, bei endungslosen Dateien
am Inhalt. Für die Inhaltserkennung liest Fastra höchstens die ersten 64 KiB
UTF-8. Der Sprach-Chip in der Fußzeile öffnet das Sprachmenü: Die manuelle
Wahl gewinnt immer vor der Automatik, „Automatisch“ kehrt zu ihr zurück.

Die manuelle Wahl merkt sich Fastra **für diese Datei**. Beim nächsten
Öffnen erscheint sie wieder in diesem Format — das ist vor allem für
Dateien ohne Endung wichtig, bei denen die Automatik nichts erkennen kann.
„Automatisch“ löscht den gemerkten Eintrag wieder. Umbenennen und
„Speichern unter“ nehmen den Eintrag an den neuen Pfad mit.

Die Wahl steuert auch die Markdown-Funktionen: Stellst du eine Datei auf
**Markdown**, öffnet sich die Vorschau und die Format-Toolbar erscheint;
wechselst du auf ein anderes Format, schließt sich die Vorschau wieder.

## Editoroptionen und unsichtbare Zeichen

Das **Zahnrad oben links** öffnet die Editoroptionen. Es fasst Soft Wrap,
Umbruchziel, Einrückung, Tabbreite, Zeilennummern, Minimap und Seitenlinie zusammen.
Die Beschriftungen zeigen den Geltungsbereich: Umbruch und Einrückung gelten
weiterhin pro Format, Minimap und Seitenlinie in allen Fenstern.

**Unsichtbare Zeichen anzeigen** ist außerdem unter **Darstellung** verfügbar.
Leerzeichen erscheinen als Punkte, Tabulatoren als Pfeile und Zeilenenden als
Umbruchzeichen. Im Popover lassen sich diese drei Gruppen einzeln wählen.
Der Hauptschalter erhält diese Auswahl beim Aus- und Einschalten. Die Anzeige
und die Zeilennummern gelten für das jeweilige geöffnete Dokument; sie verändern
weder seinen Inhalt noch seinen Änderungsstatus. Für Markdown stehen diese
Optionen im Quelltextmodus zur Verfügung, nicht in der formatierten Ansicht.
In Git-Ansichten und schreibgeschützten Vorversionen sind die Editoroptionen deaktiviert.
Markdown-Listen erscheinen in Vorschau und WYSIWYG mit kompakten Zeilenabständen;
gewöhnliche Absätze und bewusst sichtbare Leerzeilen bleiben getrennt.
Wenn du einen einzelnen verschachtelten Listeneintrag nummerierst, behalten
die übrigen Aufzählungspunkte ihre bisherigen Markdown-Zeichen.

## Soft Wrap

Der kompakte **Soft-Wrap-Schalter** steht in der Fußzeile direkt neben
dem Sprach-Chip. Er zeigt **Ein** oder **Aus** sichtbar an; ein Hauptklick
schaltet sofort um. Der separate Pfeil und ein Rechtsklick öffnen dieselben
Optionen. **Darstellung → Soft Wrap** (⇧⌘L) schaltet denselben Wert. Bei vorderer Hilfe oder Einstellungen ist dieser Dokumentbefehl nicht verfügbar.

Soft Wrap wird **pro effektivem Dokumentformat** gespeichert und gilt
appweit für alle offenen und später geöffneten Dokumente dieses Formats.
Eine manuelle Sprachwahl bestimmt deshalb auch, welches Formatprofil gilt.
Im Optionsmenü entfernt „Für … auf Werkseinstellung zurücksetzen“ nur die
eigene Abweichung des aktuellen Formats.

Als **Umbruchziel** stehen Fensterbreite, die Seitenlinie (Page Guide) und
eine feste Spalte zur Wahl. Für feste Breiten gibt es die Vorgaben 72, 80,
100 und 120 sowie eine freie Eingabe von Spalte 20 bis 500. Die Zielwahl
schaltet Soft Wrap zugleich ein. Ist das Fenster schmaler als das gewählte
Ziel, wird am Fensterrand umbrochen.

Die **Seitenlinie** ist davon unabhängig einblendbar: im Soft-Wrap-
Optionsmenü, unter **Darstellung → Seitenlinie anzeigen** oder in den
Einstellungen unter **Editor**. Ihre appweite Spalte lässt sich dort
ebenfalls wählen; Vorgabe ist 80. Beim Umbruch bevorzugt Fastra
Wortgrenzen. Ein einzelnes langes Wort wird zeichenweise umbrochen, ohne
ein Unicode-Zeichen zu zerlegen.

Werkseitig ist Soft Wrap für **Reinen Text, JSON, Markdown, HTML und XML ein**.
Für **4D, CSV und andere Code-/Konfigurationsformate ist es aus**.
Eine `.txt`-Datei ohne gespeicherte eigene Abweichung öffnet deshalb mit
Soft Wrap am Fensterrand. Das bleibt auch so, wenn für sie JSON als Format
gemerkt ist.
Auch ein mehrere MiB großes Dokument mit einer einzigen logischen Zeile kann
mit Soft Wrap geöffnet, gescrollt und bearbeitet werden; Fastra hält dafür nur
den sichtbaren Ausschnitt als Editor-Views vor. Es gibt keine automatische
Abschaltung oder Sperre. Ohne Soft Wrap bleiben lange Zeilen über den
horizontalen Scrollbalken erreichbar. Das Umschalten ändert weder Text noch
Auswahl, Rückgängig-Verlauf oder gespeicherte Datei. Die oberste angezeigte
Textzeile bleibt dabei ruhig an derselben Stelle.

Die Option **Folgezeilen einrücken** richtet umgebrochene Fortsetzungen
**Bündig links**, **Wie erste Zeile** (Werkstandard) oder **Eine Stufe tiefer**
aus. Die zusätzliche Stufe verwendet die Tabbreite des Tabprofils oder die
Leerzeichenbreite des Einrückungsprofils. Die Wahl wird pro Format gespeichert
und schaltet Soft Wrap nicht ein. Sie verändert weder Text noch gespeicherte
Zeilenumbrüche. Die Minimap zeigt dieselben Umbruchfragmente. Der Vergleich
behält seinen eigenen einfachen Umbruch; diese Optionen gelten dort nicht.

## Einrückung

Im selben Optionsmenü steht das **Einrückungsprofil** des Formats: Die
Tab-Taste fügt wahlweise einen **Tabulator** oder **2, 3, 4 oder 8
Leerzeichen** ein; die **Tabbreite** bestimmt, wie breit ein Tabulator
dargestellt wird. Werkseinstellung sind vier Leerzeichen bei Tabbreite
vier. Auch dieses Profil gilt **pro Dokumentformat**, sofort für alle
offenen Dokumente und über Neustarts hinweg; „Für … auf Werkseinstellung
zurücksetzen“ nimmt es mit zurück.

Dasselbe Profil verwenden **Einrücken/Ausrücken** (Textmenü und
Rechtsklick), **Tabs in Leerzeichen/Leerzeichen in Tabs** und die
automatische Einrückung nach Return. Eine Profiländerung formatiert
bestehenden Text **nie** automatisch um — sie wirkt erst beim nächsten
Tippen oder Befehl.

**Bearbeiten → Einfügen und Einrückung angleichen** (⌥⇧⌘V) fügt den
Text der Zwischenablage so ein, dass er auf der Einrückung der Zielzeile
sitzt: Die gemeinsame Grund-Einrückung des kopierten Blocks wird entfernt,
die relative Verschachtelung bleibt erhalten, und das Ergebnis wird in
Tabs bzw. Leerzeichen des aktiven Profils ausgedrückt. Ist die Zielzeile
leer, zählt die zuletzt davor stehende nicht leere Zeile. Leerzeilen des
Blocks bleiben leer, der Zeilenendungsstil des Dokuments bleibt erhalten,
und die gesamte Einfügung ist eine einzige Rückgängig-Aktion. Bei einer
aktiven Rechteck- oder Mehrfachauswahl erklärt der Befehl sichtbar, dass
er dort nicht wirkt.

## Rechteckauswahl

Mit **Alt-Drag** markiert Fastra denselben Spaltenbereich über mehrere
**logische Textzeilen**. Das funktioniert auch bei Soft Wrap: Eine lange
Zeile bleibt genau eine Rechteckzeile, selbst wenn sie sichtbar über mehrere
Umbruchfragmente läuft. Kurze und leere Zeilen, Tabs, CRLF und
zusammengesetzte Unicode-Zeichen werden nicht künstlich zerlegt.

**Kopieren, Ausschneiden, Löschen, Tippen und normales Einfügen** wirken auf
alle Teilbereiche. Eine einzelne Clipboard-Zeile füllt jede Rechteckzeile;
mehrere Clipboard-Zeilen werden der Reihe nach verteilt. Hat das Clipboard
weniger Zeilen, werden die übrigen Rechteckteile geleert. Ein Überschuss wird
unter dem Rechteck fortgesetzt. Jede solche Mehrfachänderung ist mit einmal
⌘Z vollständig widerrufbar.

Unter **Bearbeiten** und im Rechtsklickmenü steht **Spalte einfügen**
(⌃⌘V). Der Befehl setzt Clipboard-Zeilen untereinander an der linken
Rechteckkante oder — ohne Rechteck — am Cursor ein. Zu kurze Zielzeilen
werden bis zur Zielspalte aufgefüllt; ganze Tabstopps verwenden Tabs, wenn
das aktive Einrückungsprofil Tabs verwendet, ein Rest bleibt als Leerzeichen.

**Rechteckauswahl nach oben/unten** (⌃⇧↑/↓) erweitert oder verkleinert ein
Rechteck um eine logische Zeile. Zeichenbezogene Befehle wie Groß-/Klein-
schreibung, Anführungszeichen- und Unicode-Transformationen arbeiten auf
jedem Rechteckteil getrennt. Befehle für ganze Zeilen oder mögliche neue
Zeilenumbrüche sind während einer Rechteckauswahl gesperrt und erklären den
Grund, damit nichts außerhalb des sichtbaren Rechtecks geändert wird.

## 4D-Unterstützung

`.4dm`-Methoden werden mit einem eigenen 4D-Farbschema dargestellt
(Befehle, Keywords, Variablen, Kommentare wie im 4D-Editor). In einem
geöffneten Projekt erkennt Fastra zusätzlich Methoden aus
`Project/Sources/Methods` unabhängig von Groß-/Kleinschreibung und hebt sie
klar anders als Prozessvariablen hervor. Geteilte Komponentenmethoden werden
orange und fett dargestellt und bleiben damit auch nach einer Typeahead-
Übernahme von Projektmethoden und normalen Befehlen unterscheidbar;
`[Tabelle:1]` bleibt eine Tabelle.
Über das
Sprachmenü lässt sich 4D auch für andere Dateien manuell aktivieren.
`.4DProject`/`.4DForm` sind echte JSON-Dateien, `.4DCatalog`/
`.4DSettings` echtes XML — sie öffnen mit JSON- bzw. XML-Darstellung.

**Vervollständigung:** In `.4dm`-Methoden schlägt Fastra ab zwei
eingegebenen Zeichen Befehle (mit Syntax-Signatur), die Projektmethoden des
geöffneten Projekts, geteilte Methoden der Projekt-Komponenten
(gekennzeichnet mit dem Komponentennamen) und Konstanten vor — Esc
oder ⌃Leertaste
öffnen die Liste auch manuell, ↑/↓ wählen, Return/Tab übernimmt, Esc
schließt. Die Namen, Signaturen und Befehlsnummern stammen aus der
offiziellen 4D-Dokumentation (CC BY 4.0, © 4D SAS — Details in den
Third-Party-Notices).

Unter Linux öffnet auch **Fastra-Menü → Werkzeuge → 4D-Vervollständigung …**
die Liste im aktiven 4D-Quelleditor.

**Parameterhilfe:** Steht der Cursor innerhalb der runden Klammern eines
Projektmethoden-Aufrufs, zeigt ein kleines Panel unter der Zeile die
Signatur der Methode — der Parameter, in dem der Cursor gerade steht, ist
hervorgehoben, darunter erscheint der Kommentarkopf der Methode. Die
öffnende Klammer genügt; mit schließender Klammer gilt die Hilfe überall
dazwischen. Fastra liest dafür direkt die `.4dm`-Datei der Methode: sowohl
`#DECLARE($name : Typ; …)->$rückgabe : Typ` als auch klassische
`C_TEXT($1;$2;…)`-Deklarationen (nur `$N` sind Parameter, `$0` ist die
Rückgabe). Für eingebaute 4D-Befehle erscheint die Signatur aus der
Befehlsliste. Verschachtelte Aufrufe folgen dem Cursor: Innerhalb der
Klammern der inneren Methode gilt deren Signatur, dahinter wieder die der
äußeren. In der geteilten Quelltextansicht folgt die Hilfe dem aktiven Ausschnitt.

**Komponenten:** Auch geteilte Methoden (`shared`) der Komponenten unter
`Components/` kennt Fastra — aus entpackten `.4dbase`-Ordnern ebenso wie
aus `.4DZ`-Archiven, die dafür nicht entpackt werden müssen. Bei
kompilierten Komponenten ohne Quelltext nutzt Fastra die mitgelieferte
Methodendokumentation als Signaturquelle; fehlt auch die, erscheint die
Methode nur im Typeahead, ohne erfundene Parameter (das Panel zeigt dann
`(…)`). Heißt eine Projektmethode wie eine Komponentenmethode, gewinnt
die Projektmethode — im Typeahead ebenso wie bei der farblichen Darstellung.

**`.4DForm` prüfen:** „Text → Dokument prüfen“ validiert Formulardateien
zusätzlich gegen das mitgelieferte Formular-Schema (MIT-lizenziert, von
Mathieu Ferry) und springt zur Fehlstelle samt JSON-Pfad.

**Export-Transformation:** Das Menü **Text** strippt Token-Suffixe
kanonischer 4D-Exporte (`ALERT:C41` → `ALERT`, auch `:Knn:mm`) bzw.
ergänzt Befehls-Token wieder. Konstanten-Nummern kennt keine
öffentliche Quelle — „Befehls-Token ergänzen“ lässt Konstanten deshalb
ehrlich unverändert.

**Struktur-Hinweise:** „Text → Dokument prüfen“ untersucht `.4dm`-Methoden
heuristisch auf Block-Balance (`If/End if`, `For each/End for each`,
`Case of/End case`, `Repeat/Until`, `While/End while`, `Function`-Blöcke)
sowie Klammer-, String- und Kommentar-Balance und springt zur Stelle.
Ehrlich gesagt: eine Heuristik, kein Compiler-Ersatz — verbindlich prüft
tool4d (nächster Abschnitt).

## 4D und tool4d

**4D-Code formatieren.** Unter macOS öffnet **Text → 4D-Code
formatieren…** die Vorschau. Unter Linux wähle **Werkzeuge → 4D-Werkzeuge
(tool4d)… → 4D-Code formatieren …**. Die Methode muss gespeichert sein und
zum geöffneten 4D-Projekt gehören. Falls nur die Methode geöffnet ist,
verwende im Linux-Werkzeug **Projekt wählen …** und wähle den Ordner, der
`Project` enthält. Die Methode bleibt geöffnet. Starte die Abfrage, sobald
der Projektbaum bereit ist. Die sichtbare Pufferfassung und der
Vorschlag sind auf je 1 MiB UTF-8 begrenzt. Fastra übernimmt Einrückung und
Abstände an eindeutigen Codegrenzen wie bei einer Zuweisung. Tokens, Strings,
Kommentartext, SQL-Blöcke und Zeilenenden bleiben erhalten. **Übernehmen**
ändert den geprüften Puffer in einem Rücknahmeschritt. Nach einer Änderung
am Puffer oder an der Datei erst eine neue Vorschau erstellen. Bei einer
leeren tool4d-Antwort unter Linux auf AppleDouble-Begleitdateien (`._…`) im
entpackten Projekt prüfen.

Fastra kann 4D-Code mit **tool4d**, der schlanken headless-Runtime von 4D,
auf Syntaxdiagnosen prüfen. tool4d ist laut 4D frei und ohne Lizenz nutzbar.
Fastra bündelt es bewusst nicht, lädt nichts herunter und startet keine
Installation.

**tool4d beziehen** — eine Quelle genügt:

- **4D-Downloadseite:** <https://product-download.4d.com> — Paket
  „tool4d“ passend zur eigenen 4D-Version laden und entpacken.
- **VS-Code-Extension „4D-Analyzer“** (Herausgeber „4D“): lädt tool4d
  automatisch nach, auf dem Mac unter
  `~/Library/Application Support/Code/User/globalStorage/4D.4d-analyzer/tool4d/…/tool4d.app`.

**Hilfe → tool4d finden…** prüft diese bekannten Orte (plus PATH und
Programme-Ordner), zeigt Fundort und Version an und merkt sich den Pfad.
In den Programme-Ordnern zählt jedes Bundle, dessen Name mit „tool4d“
beginnt — auch versionierte Downloads wie `tool4d_v21_nightly_….app` müssen
also nicht umbenannt werden. Liegen mehrere, wählt Fastra die höchste
Version.

**Eigener tool4d-Pfad:** In den Einstellungen unter „4D“ lässt sich die
ausführbare Datei direkt eintragen; `~` ist erlaubt. Nur ein leeres Feld
bedeutet „Fastra sucht selbst“. Zeigt ein eingetragener Pfad ins Leere, auf
einen Ordner oder auf etwas nicht Ausführbares, sagt das Feld das direkt —
Fastra weicht dann nicht still auf eine andere gefundene Installation aus.

**Dokument prüfen:** Ist eine gespeicherte `.4dm`-Methode Teil eines geöffneten
4D-Projekts und tool4d vorhanden, startet **Text → Dokument prüfen** eine
kurze lokale LSP-Prüfung. Fastra lauscht nur auf `127.0.0.1`, tool4d verbindet
sich dorthin; nach dem Ergebnis werden Verbindung und Prozess wieder beendet.
Auch Verbindungsaufbau und Initialisierung haben eine Wartefrist. Antwortet
tool4d dabei nicht rechtzeitig, beendet Fastra die Prüfung mit einem Hinweis.
Liefert tool4d einen nicht-`null`-Diagnosebericht, erscheinen Fehler mit Zeile
und Spalte und der erste lässt sich anspringen. Ein `null`-Bericht bedeutet
ausdrücklich „kein verwertbares Ergebnis“, niemals „fehlerfrei“. Eine sichere
Projektprobe mit tool4d 21.1 bestätigte einen vollständigen Diagnosebericht
und Shutdown; ein früheres `null` war der macOS-Alias `/tmp`, daher
kanonisiert Fastra Dokument- und Workspace-URI. Ohne tool4d oder ohne
zugehöriges Projekt bleiben die ausdrücklich heuristischen Struktur-Hinweise
verfügbar; sie sind kein Compiler-Ersatz.

**Gespeichertes 4D-Projekt prüfen** steht auf dem Mac im Menü **Text** und
unter Linux in **Werkzeuge → 4D-Werkzeuge (tool4d)**. Es prüft die gespeicherten
Methoden und Abfragen mit lokal im Projekt enthaltenen Komponenten. Die
Befunde sind nach Datei gruppiert und öffnen die geprüfte Quellstelle. Hat
sich die Datei geändert oder zeigt der Editor ungesicherte Änderungen,
verlangt Fastra eine erneute Prüfung. Grenzen sind 2.000 Quellen, 1 MiB pro
Datei, 64 MiB Prüfbasis und 200 Befunde. Wenn ein Bericht fehlt oder eine
Grenze erreicht ist, zeigt Fastra den unvollständigen Status.

**Headless-Prüfung von Hand:** tool4d arbeitet projektbasiert (immer die
`.4DProject`-Datei, nie eine einzelne Methode). Der zuverlässigste
Gesamtcheck läuft im kompilierten Modus:

```
…/tool4d.app/Contents/MacOS/tool4d \
  --project "Pfad/zum/Projekt/Project/MeinProjekt.4DProject" \
  --opening-mode=compiled --dataless --skip-onstartup
```

Fehler erscheinen auf der Konsole; Exit-Code ≠ 0 bedeutet Probleme.

## 4D-Makros

In `.4dm`-Dateien bietet Fastra die Makros des 4D-Methodeneditors an
(Menü „Makros“). Gefunden werden alle „Macros v2“-XML-Dateien, die 4D
selbst laden würde — bezogen auf das 4D-Projekt der offenen Datei:

- in den Komponenten des Projekts (`Components/….4dbase/Macros v2`,
  ab 4D v21 `….4dbase/Contents/Macros v2`, zusätzlich über
  `Project/Sources/dependencies.json` verknüpfte Pakete; Fastra liest aus
  dieser Abhängigkeitsliste höchstens 8 MiB),
- benutzerweit unter `~/Library/Application Support/4D/Macros v2`,
- in der installierten 4D.app selbst (sprachabhängige `Macros.xml`; bei
  mehreren Versionen gewinnt die höchste).

**Text-Makros** (etwa `If`/`While` oder eigene Einfüge-Makros) wendet Fastra
direkt an: Platzhalter wie `<method_name/>`, `<selection/>`, Datum/Zeit und
Benutzer werden ersetzt, `<caret/>` setzt den Cursor. Das Einfügen ist ein
normaler, undo-fähiger Schritt. Fastra unterstützt die Datumformate 0–8 und
Zeitformate 0–6 aus der 4D-Makrodefinition; eine fremde Formatnummer oder ein
unbekanntes Platzhalter-Tag wird erklärt, statt still anders eingesetzt zu
werden. Der Tooltip eines Menüeintrags nennt seine Quelle (Komponente,
benutzereigener Makroordner oder 4D-Version), damit gleichnamige Makros
unterscheidbar bleiben.

Fastra liest höchstens 8 MiB je Makro-XML und prüft pro Kataloglauf höchstens
4.096 Verzeichniseinträge. Es übernimmt je Quelle höchstens
4096 Makros, 4 Mi (4.194.304) UTF-16-Texteinheiten und 131.072 gespeicherte
Bausteine wie Literale oder Platzhalter. Der gesamte Katalog ist auf 256
Quellen, 8192 Makros, 8 Mi (8.388.608) UTF-16-Texteinheiten und 262.144 Bausteine
begrenzt; eine Quelle außerhalb dieser Grenzen wird nicht in das Menü
aufgenommen. Beim Wechsel zwischen Methodenordnern desselben Projekts verwendet
Fastra unveränderte Quellen aus einem Dateifingerabdruck-Cache, statt ihre XML
erneut zu parsen. Der Cache hält höchstens acht Kataloge und insgesamt 16
Mi (16.777.216) gewichtete Einheiten; neben dem Text zählen dabei jedes Makro und
jeder Baustein mit. Standalone-Dateien teilen darin die identischen globalen
Makroquellen.

**Die Komplettieren-Familie** (`MAO_MethodeKomplettierenNeu` samt ihrer
Varianten) läuft headless über tool4d gegen ein Engine-Projekt, das die
Startup-Methode `MacroRun` mitbringt; dessen Ordner steht in den
Einstellungen unter „4D“. Das Ergebnis erscheint immer zuerst als
Diff-Vorschau; „Anwenden“ ist ein einzelner Undo-Schritt und wirkt nur,
solange das Dokument noch exakt dem Stand der Vorschau entspricht.
Eine Inhaltsänderung sowie das Schließen des Tabs oder Fensters bricht die
Rücktokenisierung und den Diff-Aufbau ab; der Makrobefehl wird dabei sofort
wieder freigegeben.
Token-Suffixe (`:C41`, `:K5:70`) bleiben dabei erhalten: Fastra
detokenisiert vor dem Lauf und stellt die Suffixe aus dem Original wieder
her. `00_DM_Info` und `Compiler_*`-Methoden sind vom Komplettieren bewusst
ausgenommen.

**Shortcuts:** Ein `/x`-Suffix im Makronamen (etwa „… /#“) wird zu ⌘#.
Ein vorhandener App-Menübefehl gewinnt immer — auch dann, wenn er auf ⇧⌘
liegt, denn Fastra nimmt ein Makro-Kürzel auch mit gedrückter Umschalttaste an.
Belegt sind darum unter anderem ⇧⌘L („Soft Wrap“) und ⇧⌘M
(„Markdown-Vorschau rechts anzeigen“); ein Makro mit `/l` oder `/m` bleibt
deshalb ohne angezeigtes Kürzel und ist weiter über das Menü erreichbar. Dasselbe
gilt für jedes andere Makro, dessen Kürzel ein Menübefehl schon belegt.
Und ebenso ab dem zweiten Makro, wenn mehrere Quellen dasselbe Kürzel
vergeben; nur das zuerst geladene behält es. Ein Makro-Kürzel wird außerdem
nur als verarbeitet gewertet, wenn das Makro tatsächlich startet oder Text
einsetzt.

**Grenzen:** Makros, die Zwischenablage, Editor-Auswahl über 4D-Methoden
oder das Host-Projekt brauchen (etwa FileMerge- und Sortier-Makros), laufen
nur im echten 4D-Methodeneditor. Fastra zeigt sie im Menü und erklärt beim
Aufruf, warum sie hier nicht laufen. Dasselbe gilt für ein Makro mit einem
Platzhalter-Tag, das Fastra nicht kennt: Es würde sonst still unvollständigen
Text einsetzen.

## XPath-Leiste

Für XML-artige Dokumente blendet ⇧⌘X die XPath-Leiste ein: XPath-Abfrage
eintippen, Fastra zählt die Treffer und springt beim Navigieren an die
Fundstellen im Dokument. Bei unvollständigem oder ungültigem XML wartet die
Navigation auf einen wieder gültigen Dokumentstand, damit veraltete
Quellpositionen keinen Sprung auslösen.

## Projekt und Seitenleiste

Ohne geöffneten Ordner oder Repo gibt es keine Seitenleiste — weder auf dem
Willkommensbildschirm noch bei weiteren Tabs. Sie erscheint, sobald ein
Projekt offen ist; der Umschalter im Fenster-Chrome und „Seitenleiste
anzeigen“ blenden sie dann pro Fenster aus und ein, ohne den Dateibaum neu
aufzubauen. Neu geöffnete Fenster übernehmen die Einstellung des zuletzt
benutzten Fensters.

Beim Öffnen einer Einzeldatei zeigt die Seitenleiste automatisch den
passenden Ordner — liegt die Datei in einem Git-Repository, dessen
Wurzelordner. Bei offenen Tabs aus verschiedenen Git-Repositories folgt dieser
Kontext immer dem aktiven Datei-Tab, auch nach dem Schließen des zuvor aktiven
Tabs; tief verschachtelte und ungetrackte Dateien ändern daran nichts. Der Kopf
der Seitenleiste zeigt den Projektnamen (Tooltip:
voller Pfad); **⌘-Klick auf den Namen** öffnet ein Menü der
Nachbarordner zum schnellen Projektwechsel, das Rechtsklickmenü bietet
„Im Finder zeigen“ und „Pfad kopieren“. Letzteres kopiert den vollständigen POSIX-Pfad einschließlich Dateinamen in die Zwischenablage. **⌘-Klick auf einen Dokument-Tab** zeigt
das macOS-Pfadmenü der Datei. Der Dateibaum kann Dateien und Ordner
anlegen, umbenennen, duplizieren und in den Papierkorb legen. Ein Duplikat
erhält vor der Endung „Kopie“ samt nötiger laufender Nummer. Fastra öffnet eine
kopierte Datei automatisch, solange das ursprüngliche Fenster geöffnet ist
und du im selben Tab und Projekt geblieben bist. Nach einem Wechsel findest
du die Kopie im ursprünglichen Ordner. Das Rechtsklickmenü eines gespeicherten
Tabs enthält dieselben Dateiaktionen; bei einem noch ungesicherten Tab sind unpassende Punkte
deaktiviert. Die Seitenleiste lässt sich auf breiten Fenstern bis 760 Punkte
aufziehen, damit lange Pfade lesbar bleiben.

**Dateien filtern:** Das kompakte Filterfeld in der Projekt-Seitenleiste
filtert live nach Dateinamen (Teilstring, Groß-/Kleinschreibung egal —
bewusst kein Fuzzy-Matching); eine breiter gezogene Seitenleiste gibt ihm
mehr Platz. Treffer erscheinen mit aufgeklappten Elternordnern,
alles andere ist ausgeblendet; der Zähler über dem Baum zeigt
„N von M Dateien“.
Escape oder das X leeren den Filter und stellen den vorigen
Aufklappzustand wieder her. Der Filter durchsucht nur Namen — für
Inhalte gibt es „In Projekt oder Ordnern suchen…“ (⇧⌘F, auch als Link am leeren
Filterergebnis).

**Unsichtbare anzeigen** blendet im aktuellen Fenster versteckte Dateien
wie `.gitignore` und versteckte Ordner wie `.git` ein. Der Dateifilter folgt
derselben Einstellung. Das Kürzel lautet ⇧⌘. auf dem Mac und Strg+H unter Linux.

**Git-Farben im Dateibaum:** In Git-Repositories erscheinen unveränderte
getrackte Dateien und Ordner in normaler Primärtextfarbe, von `.gitignore`
erfasste Dateien und Ordner (einschließlich ihrer aufgeklappten Unterordner und
`.git`) dagegen in gedämpftem Grau. Geänderte, unversionierte, hinzugefügte,
gelöschte und im Konflikt stehende Dateien behalten Fastras Git-Farben samt
Kürzel rechts; enthaltende Ordner übernehmen die wichtigste Git-Farbe ihrer
Untereinträge samt farbigem Punkt rechts. In Projekten ohne Git bleiben alle
Einträge in Primärtextfarbe.

Überschreitet der Baum unter Linux seine Ladegrenze, zeigt Fastra zunächst
die Wurzelebene und lädt weitere Ordner beim Aufklappen. Der Filter erfasst
die geladenen Pfade. Überschreitet die Wurzel oder das Aufklappen eines
Unterordners die Baumgrenze, zeigt Fastra bis zu 250 Einträge je Seite. Die Pfeile blättern und führen zum
übergeordneten Ordner. Der Filter erfasst alle Namen im angezeigten Ordner,
auch auf späteren Seiten. Die Projektsuche bleibt an die Wurzel gebunden.
Für diese Ansicht gelten 20.000 Einträge, 4 MiB Dateinamen und zwei Sekunden
je Ordner. Bei einem unvollständigen Scan erscheint ein Hinweis.

Unter Linux zählt die Projektleiste beim Filtern die regulären Dateien im
gelesenen Baum. Bei einem unvollständigen Scan kennzeichnet der Zähler die
Dateien als erfasst. Beim Leeren des Filters verschwindet der Zähler.

Ein Wechsel zwischen den Seitenleisten-Tabs ist kein Neuanfang: Filtertext
samt Trefferliste, aufgeklappte Commits im Graphen und die Scrollposition
jeder Liste stehen beim Zurückwechseln wieder so da wie vorher.

## Commit-Review

Ein Agent kann ein lokales JSON-Paket mit Befunden zu einem konkreten Commit
erstellen. Öffne es unter **Datei → Commit-Review öffnen…** auf dem Mac
oder unter **Werkzeuge → Commit-Review öffnen …** auf Linux. **Zurück**
und **Weiter** markieren die Befunde auf der jeweils angegebenen alten oder
neuen Seite. Der Dateiauswahlschalter zeigt die weiteren Änderungen desselben
Commit-Vergleichs. Der Vergleich bleibt an den gewählten Parent und Commit
gebunden, auch wenn der Branch weiterläuft.

Version 1 arbeitet mit dem angegebenen lokalen Checkout und bereits vorhandenen
Git-Objekten. Fastra prüft bis zu 12 Befunde, acht gebundene Dateipaare und
128 geänderte Dateien je Commit-Vergleich. Eine Fassung darf 256 KiB UTF-8 und
8.192 logische Zeilen umfassen, die gebundenen Fassungen zusammen 2 MiB.
Fehlende Objekte, falsche Prüfsummen und ungültige Markierungen erscheinen
als Fehler. Öffne die Paketdatei nach einem Neustart erneut, um mit dem
ersten Befund zu beginnen.

## Git

Im Menü **Git** sind **Verlauf anzeigen** und **Änderungen anzeigen (Diff)**
verfügbar, sobald Fastra im aktiven Fenster ein Git-Repository erkannt hat.
Das gilt auch für ein frisch initialisiertes Repository vor dem ersten Commit.

Ist das Projekt ein Git-Repository (und `git` installiert), zeigt die
Seitenleiste zusätzlich die Tabs **Änderungen** und **Graph**. Der
Änderungen-Tab trägt eine kleine Zahl: die Anzahl der Dateien mit Änderungen
(jede Datei einmal gezählt, bereitgestellt oder nicht). Sie ist damit auch
sichtbar, während der Dateien- oder Graph-Tab offen ist. Im Einzelnen:

- Branch-Bereich in zwei Zeilen: oben Branch-Wechsel und der eigene
  Ahead/Behind-Stand für jeden Remote, darunter die Aktions-Knöpfe (Verlauf,
  Diff, Git-Aktionen, Fetch, Pull, Neu einlesen). Jeder Knopf erklärt sich
  per Tooltip — auch, solange er wegen eines laufenden Git-Vorgangs
  deaktiviert ist. Im Graph unterscheiden Form und Farbe lokale Branches von
  Remote-Branches; jeder Remote behält seine Farbe. Hat ein zweites
  Arbeitsverzeichnis desselben Repositorys (`git worktree`) einen Branch schon
  ausgecheckt, steht das im Auswahlmenü hinter seinem Namen: Git lässt denselben
  Branch nur an einer Stelle gleichzeitig zu. Fastra bietet dann an, dieses
  Verzeichnis als Projekt zu öffnen — der gesuchte Stand liegt dort schon.
  Ist der Ordner inzwischen gelöscht, git aber noch nicht darüber informiert,
  sagt Fastra das ebenfalls und nennt den Weg nach vorn: den verwaisten
  Eintrag mit `git worktree prune` abmelden, danach ist der Branch wieder
  frei.
- **Fetch und Pull:** Die Knöpfe öffnen eine Remote-Auswahl. Fetch holt einen
  gewählten Remote oder alle konfigurierten Remotes. Pull zeigt zusätzlich den
  Remote-Branch, der in den aktuellen lokalen Branch eingebunden wird; die
  Upstream-Konfiguration bleibt erhalten. „Alle abrufen, dann Pull-Quelle wählen“
  aktualisiert zunächst alle Remotes, danach wählst du genau eine Quelle.
  Die Pull-Strategie (Rebase, Merge, nur Fast-Forward) gilt weiterhin aus den
  Einstellungen. „?“ am Remote-Vergleich bedeutet: in dieser Sitzung noch nicht
  erfolgreich abgerufen; „!“ kennzeichnet einen fehlgeschlagenen Abruf. Pfeile
  zeigen dann weiterhin den letzten lokal bekannten Stand. Der Tooltip nennt
  das Alter des letzten Erfolgs; die Fetch-Rückmeldung nennt die geholten Remotes.
- **Änderungen:** Dateien bereitstellen/entnehmen, verwerfen und direkt
  committen. Gib über **Commit** eine Nachricht ein. Ist das Feld leer oder
  enthält es nur Leerraum, zeigt Fastra einen Hinweis und setzt den Cursor
  ins Feld. Die bereitgestellten Dateien bleiben unverändert.
  Nach einem lokalen Commit wird der Commit-Knopf zum Push-Knopf:
  Jeder lokal konfigurierte Remote erhält eine eigene vollständig klickbare
  Fläche mit Name und effektiver Push-Adresse; zwei Ziele stehen bei normaler
  Breite nebeneinander. Während der Push läuft, dreht in der Karte ein
  Kreis-Indikator; nach dem Erfolg zeigt sie zwei Sekunden lang ein grünes
  Häkchen, Fehler erscheinen als Dialog mit der echten Git-Meldung.
  Fastra pusht ausdrücklich nur zu dem angeklickten Ziel;
  die Upstream-Konfiguration bleibt dabei immer unverändert — auch wenn der
  Branch noch keinen Upstream besitzt. Push und Pull laufen asynchron. Vor dem
  Push holt Fastra den Remote-Stand und zeigt
  Adresse, Ziel-Ref, Quell-Commit sowie die lokalen und fehlenden Commits.
  Ändert sich diese Grundlage bis zur Ausführung, wird nichts übertragen.
  Divergenzen und abgelehnte Nicht-Fast-Forward-Pushes erhalten eine Erklärung;
  Force-with-Lease bleibt ein eigener bestätigter Folgeschritt. Auch der
  eigenständige Force-Push-Befehl im Graph zeigt die effektive Adresse und
  bindet die Ausführung an diesen bestätigten Stand. Mehrere
  effektive Push-Adressen desselben Remotes oder
  Git-Regeln, die Adressen per `insteadOf`/`pushInsteadOf` umschreiben, sind
  nicht eindeutig und werden mit Erklärung abgebrochen. Kann Fastra nur einen
  einzelnen Remote nicht lesen, bleiben die anderen Push-Ziele benutzbar und
  die echte Git-Meldung erscheint als Hinweis.
- **Mehrere Dateien auf einen Schlag:** In der Dateiliste markiert ein Klick
  eine Zeile und zeigt ihren Diff als vorläufige Vorschau, ⇧-Klick markiert
  den Bereich bis dorthin und ⌘-Klick einzelne Zeilen
  zusätzlich oder wieder ab. Markierte Zeilen sind farbig hinterlegt. Eine
  Aktion auf einer markierten Zeile — Verwerfen, Bereitstellen oder
  Entnehmen, per Knopf oder Kontextmenü — wirkt dann auf die ganze Auswahl;
  das Kontextmenü nennt die Anzahl. Vor dem Verwerfen kommt eine einzige
  Rückfrage für alle betroffenen Dateien, und sie sagt ausdrücklich, wie
  viele davon nicht versionierte Dateien sind (die werden gelöscht). Meldet
  Git einen ganzen unversionierten Ordner als eine Zeile, löscht Fastra ihn
  nicht rekursiv; dadurch bleiben darin liegende ignorierte Dateien erhalten.
- **Datei in .gitignore aufnehmen:** Klicke im Tab **Änderungen** mit der
  rechten Maustaste auf eine nicht versionierte Datei. Der Befehl ergänzt
  ihren genauen Pfad in der `.gitignore` im Repository-Wurzelordner.
  Er gilt für die angeklickte Datei, auch bei einer Mehrfachauswahl.
- **Liste oder Ordnerbaum:** Der Ordner-Knopf im ersten Abschnittskopf schaltet
  zwischen der kompakten flachen Liste und einem aufklappbaren Baum um. Der
  Baum verwendet dieselben Ordner-Symbole und Aufklapp-Henkel wie der
  Dateien-Reiter. Die Wahl bleibt für den nächsten Start erhalten.
- **Änderungen schnell durchsehen:** Einfachklick zeigt den Diff der Zeile in
  einem kursiv beschrifteten Vorschau-Tab; der nächste Einfachklick ersetzt
  ihn. Doppelklick öffnet die Datei selbst als dauerhaften Tab und nimmt dabei
  den Platz der Diff-Vorschau ein. Die erste Texteingabe macht einen
  Vorschau-Tab ebenfalls dauerhaft. „Datei öffnen“ und „Änderungen anzeigen
  (Diff)“ im Kontextmenü öffnen jeweils einen dauerhaften Tab. Gelöschte
  Dateien sind in der Liste durchgestrichen; ein Doppelklick öffnet ihre letzte
  Git-Version in einem schreibgeschützten Editor. Roter Tabtitel und Schloss
  zeigen den Zustand, ein Schreibversuch erklärt ihn direkt an der
  Einfügemarke. Wird das Projekt geschlossen oder gewechselt, endet eine
  noch laufende Git-Vorschau mit einem Hinweis. Bereits abgeschlossene
  Vorschauen bleiben beim Schließen des Projekts lesbar.
- **Sammel-Knöpfe im Abschnittskopf „ÄNDERUNGEN“:** Gesamt-Diff aller
  offenen Änderungen in der zweispaltigen Ansicht öffnen, alle Änderungen
  verwerfen, alles bereitstellen. Im Kopf „BEREITGESTELLT“ steht der Knopf,
  der alles wieder aus der Bereitstellung nimmt. Die Abschnittsköpfe bleiben
  beim Scrollen oben stehen, damit Überschrift und Knöpfe auch bei vielen
  Dateien erreichbar sind; in einer schmal gezogenen Seitenleiste wird
  zuerst die Überschrift gekürzt, nie ein Knopf.
- **Graph:** der Commit-Graph mit Verzweigungen und Merges. Ein Klick auf
  einen Commit klappt ihn auf. Direkt unter seiner Commit-Zeile
  stehen Autor, relative Zeit, Datum und Uhrzeit, der vollständige Betreff,
  Änderungsstatistik und Kurz-Hash; darunter folgen seine Dateien. Ein
  Doppelklick öffnet den Commit-Diff.
- **Verlauf einer einzelnen Datei:** Rechtsklick auf eine Datei im
  Dateien-Tab (oder auf ihren Dokument-Tab) → „Git-Historie anzeigen“.
  Fastra wechselt auf den Graph-Tab und zeigt dort nur noch die Commits
  dieser Datei, senkrecht untereinander statt als Verzweigungsbild — in
  einer nach einer Datei gefilterten Historie fehlen die dazwischen
  liegenden Commits, Äste wären dort erfunden. Umbenennungen werden
  mitverfolgt (`git log --follow`), sodass der Verlauf über den alten
  Dateinamen hinaus zurückreicht. Die Kopfzeile nennt Datei und
  Commit-Zahl; „Ganze Historie“ führt zurück zum ganzen Projekt. Klick und
  Doppelklick auf eine Commit-Zeile verhalten sich wie im ganzen Graphen.
- Verlauf (`git log`) und Diffs öffnen als schreibgeschützte Tabs; ein
  Klick auf einen Commit-Hash zeigt dessen Details.
- **Aktuelle Datei aus dem Verlauf öffnen:** Rechtsklick auf eine Dateizeile
  unter einem aufgeklappten Commit → „Datei öffnen“. Das öffnet den heutigen
  Stand im normalen Editor. Das Menü bietet auch die Aktionen des Dateibaums;
  es erscheint nur für noch vorhandene Dateien. Ein normaler Klick öffnet
  weiterhin den historischen Diff.
- Git-Diffs nutzen dieselbe zweispaltige Ansicht wie **Dateien
  vergleichen** — inklusive Differenzen-Liste unten und
  ⌥↑/⌥↓-Navigation (⌥⌘[/⌥⌘] funktionieren weiterhin). Beide Spalten sind
  immer gleich breit; Zeilen, die länger als eine Spalte sind, brechen
  innerhalb ihrer Spalte um, damit nichts abgeschnitten wird.
- Merge-Konflikte bekommen eine eigene Leiste mit sicheren
  Auflösungsschritten.

Fastra ist dabei ein dünnes Frontend über das installierte `git` —
destruktive Operationen verlangen eine sichtbare Bestätigung.

## Encoding und Zeilenenden

Cursorposition und Statistik bleiben einzeilig. Bei wenig Platz zeigt der
Tooltip die vollständigen Werte. Die Statistik zählt Zeichen, Wörter und
Zeilen; bei einer Auswahl bezieht sie sich auf den markierten Bereich.

In schmalen Fenstern kannst du die Dateiangaben links in der Fußzeile horizontal scrollen. Die Ansichtsumschalter bleiben rechts sichtbar.

Auf dem Mac blendet Fastra bei Platzmangel zuerst die Markdown-Vorschau und dann die Projektseitenleiste aus. Beide erscheinen wieder, sobald das Fenster breit genug ist.

Die Fußzeile zeigt Encoding und Zeilenende des aktiven Tabs:

- **Encoding-Chip:** „Neu öffnen mit Encoding“ lädt die Datei mit einem
  anderen Encoding neu von der Platte. Bei ungesicherten Änderungen gilt
  die Rückfrage nur für die darin genannte Datei. Return und Escape brechen
  ab und behalten den Entwurf. Wähle „Neu laden“, um ihn zu verwerfen.
- **Zeilenenden-Chip:** wählt LF, CRLF oder CR — die Umstellung wirkt
  beim nächsten Speichern.

Normales Speichern erhält auch gemischte Zeilenenden unverändert. Erst eine
geänderte Zeilenendenwahl vereinheitlicht sie beim nächsten Speichern. Der
konvertierte Inhalt erscheint anschließend in beiden Quelltextausschnitten
und besitzt einen gemeinsamen Rückgängig-Schritt.

UTF-32-Dateien mit BOM werden in beiden Byte-Reihenfolgen erkannt. Passt der
Inhalt nicht zur BOM oder endet er mit einer unvollständigen UTF-16-/UTF-32-
Codeeinheit, meldet Fastra einen Lesefehler. Bei
BOM-freien älteren Textdateien unterscheidet Fastra Windows-1252-Zeichen wie
typografische Anführungszeichen und das Eurozeichen von Latin-1. Erkennt
Fastra das Format nicht sicher, bleibt die Datei unverändert.

Wurde eine geöffnete Datei außerhalb von Fastra geändert, fragt Fastra beim
Zurückkehren in die App bei ungesicherten Änderungen nach; ein sauberer Tab
lädt den neuen Plattenstand still. Das gilt auch, wenn ein Fremdwerkzeug das
Änderungsdatum beibehält oder auf einen älteren Wert setzt. Beim Speichern
fragt Fastra ebenfalls ausdrücklich nach. Eine weitere Änderung unmittelbar
vor dem Schreibvorgang bricht das Speichern immer ab, statt den Plattenstand
still zu überschreiben. Dafür bleibt der beim atomaren Austausch tatsächlich
verdrängte Stand bis zur Nachprüfung erhalten und wird bei einem eindeutig
erkannten Konflikt zurückgetauscht. Unterstützt der Datenträger keinen sicheren
atomaren Austausch, verweigert Fastra den Schreibvorgang. Verändert ein anderes
Programm während der Nachprüfung erneut einen der beteiligten Pfade, erhält
Fastra die erreichbaren Fassungen und löscht keinen der beteiligten Pfade; die
Warnung nennt sie zur manuellen Klärung. Ein fremder Prozess, der eine bereits
geöffnete alte Fassung zugleich weiter beschreibt, lässt sich durch einen
macOS-Namenstausch nicht sperren.

Vor jedem solchen Namenstausch synchronisiert Fastra außerdem ein kleines
Recovery-Journal unter `~/Library/Application Support/Fastra/atomic-commit-recovery/`.
Es enthält nur Zuordnungsdaten und Prüfsummen, keine Dokumentinhalte oder Undo-Bilder.
Beim Öffnen wird ausschließlich die betroffene Datei geprüft. Endet der Prozess
oder der Mac zwischen Tausch und Abschlussprüfung, prüft Fastra beim Öffnen der betroffenen Datei ihre Identität und Inhaltsprüfsummen.
Nur wenn beide Fassungen noch eindeutig zu diesem unterbrochenen Vorgang
gehören, nennt Fastra ihre Pfade. Kopierte, verschobene oder inzwischen anders
belegte Dateien erben keine Recovery-Meldung. Unklare alte Einträge und die
zugehörigen Dateien bleiben erhalten, ohne andere Dokumente zu blockieren.
Ein nachweislich abgeschlossener Vorgang ohne zweite Fassung wird aus dem
Journal entfernt.

Verschwindet eine vollständig geladene Textdatei oder wird sie unlesbar,
markiert Fastra die im Tab verbliebene Kopie als ungespeichert; sie lässt sich
dadurch nicht ohne Rückfrage schließen.

## Fenster und Tabs

⌘T öffnet einen neuen Tab, ⌘N ein zweites, vollständig unabhängiges
Fenster (eigene Tabs, eigene Suche). Ein neues Fenster übernimmt die Größe
des vordersten Fensters; gibt es keins, öffnet es hoch genug, um den
Bildschirm wirklich zu nutzen. Kleiner ziehen kannst du es jederzeit — die
selbst gewählte Größe bleibt erhalten. ⌘S speichert, ⌘W schließt den Tab —
immer im Fenster mit Tastaturfokus; ein Dokumentfenster im Hintergrund wird
niemals als Ersatz gewählt. Bei ungespeicherten Änderungen fragt Fastra nach.
Ist Hilfe, Einstellungen oder „Über Fastra“ vorn, bleiben auch Speichern,
Suchen, Treffer-Navigation, Text- und Git-Befehle im Hintergrund wirkungslos.
Nach dem Schließen wird
der zuletzt benutzte Tab aktiv; mehrere frisch angelegte leere Tabs lassen
sich so mit mehrmaligem ⌘W in umgekehrter Reihenfolge wieder schließen,
ohne dass es ein älteres Dokument trifft. ⌘J springt zu einer
Zeilennummer.

Beim Wechsel zwischen Tabs behält jeder Tab seine Einfügemarke oder Auswahl
**und** seinen sichtbaren Ausschnitt — auch markierte Suchtreffer nach mehreren
Wechseln: Beim Zurückwechseln steht der Text wieder genau so da
wie beim Verlassen. Ein gezielter Sprung — Suchtreffer oder ⌘J — hat dabei
Vorrang und scrollt wie gewohnt zum Ziel.

Rechts neben der Tab-Leiste zeigt ein **Zähler-Knopf** die Anzahl der
offenen Tabs des Fensters; ein Klick öffnet ein Menü mit allen Tabs zum
direkten Springen — nützlich, sobald die scrollende Leiste nicht mehr alle
gleichzeitig zeigt. Das **Fenster-Menü** führt zusätzlich pro
Dokumentfenster ein Untermenü mit allen offenen Tabs (der aktive trägt
jeweils ein Häkchen, ungespeicherte den Dirty-Punkt). Ein Klick holt das
Fenster nach vorn und wählt den Tab — der
schnellste Weg zu einem Tab in einem anderen Fenster. Die frühere
„GEÖFFNET“-Liste der Seitenleiste ist dafür entfallen: Sie wuchs mit jedem
Tab weiter und verdrängte bei vielen Tabs den Dateibaum.

Nach dem Öffnen oder Schließen eines Dokuments und bei jedem Tabwechsel scrollt
die Tab-Leiste so, dass der aktive Tab vollständig sichtbar ist. Dazwischen
bleibt eine von Hand gewählte horizontale Scrollposition unangetastet. Das
Tab-Rechtsklickmenü bietet zusätzlich Speichern, diesen Tab schließen und alle
anderen Tabs schließen. Tabtitel zeigen Dateinamen immer vollständig; bei
vielen oder langen Namen scrollt die Leiste horizontal. Aktive und inaktive
Tabs besitzen klar verschiedene Flächen und Ränder.

Ein Punkt im Tab zeigt ungespeicherte Änderungen. Er verschwindet wieder,
sobald der Inhalt exakt dem gespeicherten Stand entspricht — egal ob per
Rückgängig oder durch manuelles Zurückändern. Nach dem Speichern gilt der
neue Stand als Vergleichsbasis.

Der Haus-Schalter links oben kehrt im aktuellen Fenster zum
Willkommensbildschirm zurück. Saubere Tabs werden dabei geschlossen. Gibt es
ungesicherte Inhalte, bestätigt eine erste Rückfrage zunächst nur den gesamten
Wechsel; Abbrechen lässt den Arbeitsbereich vollständig unangetastet. Erst nach
der Bestätigung fragt Fastra jede betroffene Datei einzeln nach dem Sichern.
Ein Abbruch dort hält Projekt und Tabs offen.

Der Willkommensbildschirm ist kein eigener Tab, sondern eine Starthilfe, die
über jedem neuen, noch unberührten leeren Tab liegt — wie die Neuer-Tab-Seite
eines Browsers. Der Cursor steht dabei schon tippbereit in Zeile 1; mit dem
ersten getippten Zeichen verschwindet die Starthilfe. Auch ein frischer
⌘T-Tab zeigt sie wieder, ebenso ein neuer Tab in einem Fenster mit geladenem
Projekt. Ein unberührter leerer Tab wird beim Öffnen einer Datei automatisch
abgeräumt.

Von außen lässt sich alles an Fastra übergeben: „Öffnen mit → Fastra“, ein Drop
auf das Dock-Icon oder `open -a Fastra …` im Terminal nehmen Dateien jeder Art
und auch Ordner an — ein Ordner wird als Projekt geladen. Fastra bietet sich für
alle Dateitypen an, macht sich aber nicht zur Standard-App; die Zuordnung per
Doppelklick bleibt also unverändert.

Öffnest du eine Datei aus dem Finder, landet sie im Fenster, dessen Projekt
oder Repository sie enthält, und dieses kommt nach vorn. Passt kein Fenster,
nutzt Fastra ein leeres Fenster (etwa den Willkommensbildschirm); gibt es auch
das nicht, öffnet sie in einem neuen. Startet Fastra durch diesen Vorgang neu,
wird zuerst die gespeicherte Sitzung wiederhergestellt und die ausdrücklich
geöffnete Datei danach zusätzlich geöffnet.

Beim nächsten Start stellt Fastra standardmäßig die zuletzt geöffneten
Projektfenster, gespeicherten Dokumente, aktiven Tabs und Fensterpositionen
wieder her. Unter **Einstellungen → Start** lässt sich das abschalten.
Inhalte ungesicherter oder unbenannter Dokumente werden nie gespeichert oder
wiederhergestellt. Fenster ohne offene Dateien werden nicht wiederhergestellt:
Hast du alle Tabs geschlossen, begrüßt dich beim nächsten Start wieder der
Willkommensbildschirm. Bei abgeschalteter Sitzungswiederherstellung öffnet ein
Finder-Start nur die ausdrücklich angeforderte Datei.

Ein Shift-Klick auf einen zweiten normalen Text-Tab markiert beide für den
Dateivergleich, ohne den aktuellen Tab umzuschalten. Der aktuelle Tab bleibt
stärker, der zweite schwächer hervorgehoben; ein normaler Klick beendet die
Paar-Auswahl.

## Fastra aus anderen Programmen als Vergleich öffnen

Ab Version 1.119.0 enthält Fastra den Helfer
`/Applications/Fastra.app/Contents/Helpers/fastra-diff`. Beispiel:

```sh
/Applications/Fastra.app/Contents/Helpers/fastra-diff --read-only --focus-diff --left-label "Original" --right-label "Änderung" -- "/pfad/links.txt" "/pfad/rechts.txt"
```

Die beiden Dateipfade stehen nach `--`. Jeder Aufruf öffnet ein eigenes
schreibgeschütztes Vergleichsfenster ohne Projektseitenleiste. Die normalen
Fenster und ihre Seitenleisteneinstellung bleiben erhalten. `--focus-diff`
aktiviert den Vergleich. Ohne Labels erscheinen die Dateinamen.

Exit-Code 0 bestätigt die Annahme; der Helfer wartet nicht auf das Schließen.
Nach spätestens zehn Sekunden endet die Übergabe mit Erfolg oder Fehler.
`--capabilities --json` liefert die unterstützten Fähigkeiten ohne App-Start.
Der vollständige Aufruf- und Fehlervertrag steht im Repository unter
`docs/EXTERNAL-DIFF.md`.

## Begrenzte Text-Snapshots lokal steuern

Ab Version 1.128.0 enthält Fastra zusätzlich
`/Applications/Fastra.app/Contents/Helpers/fastra-control`.
`--capabilities --json` nennt Fähigkeiten und Grenzen ohne App-Start.
`--request /pfad/auftrag.json` oder `--request -` nimmt einen JSON-Auftrag
für eine eigene schreibgeschützte Sitzung an. `--no-launch` vor diesen Optionen
beschränkt die Übergabe auf eine bereits laufende Instanz.

Textdateien bis 256 KiB werden mit erwartetem SHA-256 eingefroren. Nachträgliche
Dateiänderungen verändern den sichtbaren Snapshot nicht. Navigation und
Markierung verwenden seine Sitzungs- und Dokument-ID sowie denselben Hash;
Positionen zählen UTF-16-Einheiten ab null und liegen auf vollständigen Zeichen.
Normale Arbeitsfenster und ungespeicherte Inhalte bleiben erhalten. Snapshots
lassen sich auswählen, kopieren und durchsuchen, aber nicht bearbeiten oder
speichern; sie werden beim nächsten Start nicht wiederhergestellt.

Unter Linux übernehmen automatische Sprungmarkierungen die Maus-Zwischenablage PRIMARY nicht. Strg+C kopiert die sichtbare Auswahl weiterhin; eigene Eingaben im Snapshot-Fenster aktivieren die normale Auswahlanbindung wieder.

Ein erfolgreicher Aufruf bestätigt zunächst die Annahme eines Jobs.
Erst dessen Status `ready` bestätigt Inhalt, angewendete Auswahl und sichtbare
Zielstelle. Eigenes Erkunden, Abbruch oder Schließen verhindert späte Sprünge.
Der vollständige Vertrag mit Beispielen steht unter `docs/LOCAL-CONTROL.md`.
AppleScript verwendet denselben Vertrag: `control capabilities` nennt die
Fähigkeiten, `control inventory` das Inventar und `control request` nimmt den
JSON-Auftrag entgegen. Fenster, Dokumente, Sitzungen und Jobs besitzen lesbare
`id`- und `details`-Eigenschaften. Normale Arbeitsfenster lassen sich darüber
nicht verändern. Die externen Funktionsproben bestehen; die Diagnose eines
früheren Zustellungs-Timeouts bleibt in `docs/LOCAL-CONTROL.md` dokumentiert.

Bei Übergaben mit Herkunft übernimmt Fastra eine eigene Sitzungskopie. Der
Sender darf seine Zwischendatei erst nach `ready` und `adopted: true` entfernen.
Bei Archivmitgliedern zeigt ein eigener Herkunftsbereich das äußere Archiv,
alle Mitgliedsstufen und ihre Byte-Identität. Diese Kopie ist schreibgeschützt;
sie wird nicht ins Archiv zurückgeschrieben. Der Bereich erklärt ausdrücklich,
wenn nur die Quellengeneration statt des äußeren Inhaltsstands geprüft wurde.
Eine unbestätigte Trefferposition wird nicht als genauer Sprung ausgegeben.
Schließen und App-Ende entfernen die eigene Kopie; abgebrochene und
fehlgeschlagene Übergaben bestätigen keine Übernahme.

Der Sender kann für diese Übergaben die Textkodierung ausdrücklich angeben:
UTF-8, UTF-16 LE/BE, Windows-1252, ISO-8859-1 oder MacRoman. Die Fähigkeiten
nennen die unterstützten Kodierungen. Ohne Hinweis bleibt die bisherige
Erkennung erhalten. Eine widersprüchliche Datei-BOM verhindert die Übernahme;
Originalbytes, dekodierter Text und Markierung werden getrennt geprüft.

## Gespeicherte Code-Erklärungen

Mit **Datei → Code-Erklärung öffnen…** ein lokal gespeichertes JSON-Manifest
öffnen. Fastra prüft die mitgelieferten UTF-8-Quellen und ihre SHA-256-Hashes
und zeigt sie schreibgeschützt mit einem eigenen Erklärbereich. Zurück und
Weiter wählen einen Schritt; Pause hält die Führung an. Eigene Auswahl oder
Scrollen pausiert ebenfalls. **Zur Stelle** springt bewusst
zur aktuellen Stelle. Beenden schließt ausschließlich diese Sitzung. Auch **Datei → Schließen**
oder **⌘W** schließt das vordere Snapshot-Fenster; Arbeitsfenster bleiben erhalten.
Abbruch und Beenden funktionieren auch bei voller Auftragsliste.

Code- und Erklärungsschrift lassen sich getrennt anpassen; globale
Einstellungen bleiben erhalten. Das Paket lässt sich nach einem Neustart
wieder öffnen, ohne KI, Checkout oder Änderung der Arbeitsdateien. Fehlende
oder veränderte Quellen ergeben einen Fehler. Das Paketformat und der Start
über `fastra-control` stehen in der Projektdokumentation.

Öffnest du die Erklärung über das Menü eines geladenen Projekts, kannst du mit
**Aktuelle Projektdatei zur Erklärung öffnen** die zugehörige Datei wählen.
Fastra springt nur bei identischen Originalbytes und passendem Editorstand an
die erklärte Stelle. Bei abweichenden Bytes erscheint ein schreibgeschützter
Vergleich zwischen Snapshot und gespeicherter Projektdatei. Die gewählte
Datei muss im selben Projekt liegen und darf höchstens 256 KiB groß sein.

Die Quellen verwenden dieselben Syntaxfarben wie der Editor. Oben steht links
der Dateiname und rechts der Schreibschutz-Hinweis. Die Trennlinie zwischen
Code und Erklärung lässt sich ziehen; zusätzliche Fensterhöhe kommt dem
Erklärtext zugute. **Soft Wrap** schaltet den visuellen Zeilenumbruch der
Quelle, ohne ihren Inhalt zu ändern. Bei schmalen Fenstern stehen die
Schriftgrößen im Menü **Schrift** statt als einzelne Knöpfe.

## Codebereiche einklappen

Dreiecke neben den Zeilennummern klappen erkannte Bereiche ein und aus.
Der Platzhalter verdeckt Text nur auf dem Bildschirm; Kopieren, Speichern
und Suchen arbeiten weiter mit dem vollständigen Inhalt. Verschachtelte
Bereiche behalten ihren eigenen Zustand, wenn ihr Elternbereich wieder
geöffnet wird. **Option-Klick** auf ein Dreieck schaltet auch alle Kinder.
Ein Doppelklick auf den Platzhalter öffnet den Bereich und lässt ihn ausgewählt.
Ein Suchsprung öffnet die Bereiche, die das Ziel verdecken.

**Darstellung → Bereich ein-/ausklappen** schaltet den Bereich an der
Einfügemarke. Daneben stehen **Alle Bereiche einklappen** und
**Alle Bereiche ausklappen**. Die Erkennung verwendet die Sprachgrammatik;
4D-Methoden besitzen eine eigene Erkennung für Methoden, Kontrollblöcke und
If/Else-, Case- und Try/Catch-Zweige. Einrückung ist dafür nicht erforderlich.
Unvollständige Blöcke ohne passenden Abschluss werden nicht gefaltet.

Der gemeinsame Projektkopf neben der Marke zeigt Name und Pfad. Das Symbol
unterscheidet Git-Repositories und normale Ordner. Der Graph nennt die Zahl
aller über Git-Refs erreichbaren Commits; seine Liste bleibt auf 2.000 begrenzt.

Beim Kopieren und bei bearbeiteten Formatierungen verwendet WYSIWYG Markdown-
Auszeichnung, soweit die Zeichen an den Formatgrenzen dies erlauben. Geschützte
Leerzeichen bleiben erhalten. Return nach fettem oder markiertem Text erzeugt
einen leeren Absatz ohne sichtbare Formatzeichen; vollständiges Löschen lässt
eine leere Editorzeile zurück. Unveränderte Quellblöcke behalten ihre Schreibweise.
Der visuelle Ausschnitt wird pro Dokument für einen erneuten Moduswechsel gemerkt.
Kopierte Textmarker geben ihre Farbe auch an HTML- und RTF-Ziele weiter.

Lokale Rasterbilder in der Linux-Rich-Ansicht aktualisieren sich bei externen Dateiänderungen automatisch im Hintergrund. Text, Auswahl und Rücknahme bleiben erhalten. Fehlende oder ungültige Bilder behalten ihren Quellverweis, zeigen aber keine veralteten Bildbytes. Bilder, die nur noch für Wiederholen aufbewahrt werden, führen bei geprüften Verweisen nicht zu einer Fehlmeldung. Während Bild- und Clipboardaktionen wartet die Aktualisierung.

Im Linux-Fenster „Git · Lesen“ zeigt **Status**, ob sich der Ordner in einem
Git-Repository befindet. Außerhalb eines Repositorys sind **Verlauf**,
**Bereitgestellter Diff** und **Arbeits-Diff** nach der Diagnose deaktiviert.
Über **Ordner wählen …** kannst du zu einem Repository wechseln. Beide Diffs
funktionieren auch vor dem ersten Commit.

Die Textsuche im Git-Verlauf zeigt höchstens 2.000 passende Commits und meldet weitere Treffer. Für den Git-Aufruf gelten 15 Sekunden, bis zu 2 MiB Ausgabe und bis zu 64 KiB Diagnosen. Bei überschrittenem Zeit- oder Ausgabebudget zeigt Fastra den Grund. Schränke die Suche ein, um eine vollständige Trefferliste zu erhalten.

Öffne **Historie erkunden …**, gib wörtlichen Text ein und wähle
**Verlauf durchsuchen**. Git prüft die von HEAD erreichbaren Commits auf
hinzugefügte oder entfernte Vorkommen pro Datei. Eine Verschiebung innerhalb
derselben Datei lässt die Anzahl gleich. Wähle einen passenden Commit und
einen geänderten Pfad aus. **Gewähltes Dateipaar lesen** öffnet die historischen
Stände im Vergleich. Unter Linux liest der Vergleich je Dateifassung bis
zu 1 MiB. Bei einer größeren Fassung zeigt Fastra die Dateigröße und die Grenze.
Auch innerhalb dieser Größe kann die Textdifferenz das Rechenbudget
überschreiten. In diesem Fall erscheint ein Hinweis statt eines unvollständigen
Vergleichs. **Neuere Treffer** und **Ältere Treffer** wechseln
zwischen Abschnitten mit jeweils bis zu 200 Treffern aus derselben Suche.
Die Ergebnisliste zeigt bis zu 2.000 Treffer. Fastra meldet ausdrücklich,
wenn noch weitere Treffer vorliegen. **Historie neu lesen** leert die Suche
und zeigt wieder den Git-Graph.

In den Linux-Gitwerkzeugen öffnet „Commit erstellen …“ die vollständige Indexvorschau. Prüfe Tree, Parent-Commits, Autor/Committer, Nachricht und Diff und bestätige anschließend diesen Stand. Fastra verwendet den normalen Git-Commit mit aktiven Hooks und nativer Signierung. Späteres Staging und ungesicherte Editorpuffer bleiben erhalten. Hookänderungen, fehlerhafte Signierung oder eine veraltete Basis halten den Commit an; die tatsächliche Ausgabe und der anschließende Git-Zustand bleiben sichtbar. Git 2.43 oder neuer mit Files-Refs ist erforderlich.

## Linux: Updateprüfung

In aktiven Benutzerinstallationen öffnet **Updates …** die Updateeinstellungen.
Dort kannst du die tägliche automatische Prüfung des stabilen GitHub-Releases
ausschalten. Eine parallel laufende manuelle Prüfung ändert diese Wahl nicht.
Quellbuilds starten keine automatische Netzwerkprüfung.

## Linux: Markdown

Groß-/Kleinschreibung und Text-Systemlocale
Die Textmenübefehle und gespeicherte Einzel-, Mehrtab- und Dateiabläufe verwenden die erfasste Text-Systemlocale. Ihre ID erscheint im Menü und in Schritt-/Endvorschauen; die Oberflächensprache steuert diese Textregeln nicht. Localewechsel entwerten die alte Vorschau. Eine nicht bestimmbare Locale blockiert sichtbar. Die gesamte Auswahl wird gemeinsam transformiert, ohne Kontext außerhalb der Auswahl zu übernehmen. Vorhandene Größen-/Zeilengrenzen und ein gemeinsames Undo bleiben erhalten. Ersetzungstemplates behalten ihre bisherige Root-Semantik.

Geteilte Quellansicht
Beide Quellansichten besitzen eigene Auswahlen, Carets und Scrollpositionen. Textwerkzeuge, Navigation, Optionen und Paste verwenden die zuletzt benutzte Quellansicht auch nach Menü-/Dialogfokus. Ausschalten der Teilung setzt die primäre Ansicht als Ziel. Text und native Rücknahme bleiben gemeinsam. PRIMARY ändert sich nicht durch einen reinen Fokuswechsel; Aufheben der eigenen Auswahl gibt nur das zugehörige aktuelle eigene Angebot frei. Beim Überschreiben einer mehrstelligen Auswahl durch Tippen trennt GTK Löschen und Einfügen in zwei native Undo-Schritte; der zweite stellt den gelöschten Text wieder her. Fastra-Paste und Textoperationen besitzen weiterhin je ein gemeinsames Undo.

HTML und externe Links
Die Vorschau verwendet die enge Mac-Positivliste für HTML-Tags und Attribute. Tabellen, lokale Rasterbilder und aufklappbare Details werden dargestellt; Skripte, Netzbilder und fremde interne Positions-/Kopierattribute bleiben ausgeschlossen. Abgewiesenes HTML erscheint als Text. Rohe HTML-Bereiche ohne Quellzuordnung besitzen keinen Quelltextsprung oder eigenen Codekopierknopf. Ein ausdrücklich aktivierter HTTP-, HTTPS- oder Mailto-Link öffnet den Systembrowser beziehungsweise das Mailprogramm. Die Vorschau selbst bleibt lokal; automatische Navigation und andere Protokolle sind gesperrt.

Quelltext und Markdown-Vorschau per Klick
Die Trennlinie zwischen Quelltext und Vorschau lässt sich ziehen. Beim Wechsel zu Rich und zurück bleibt die gewählte Teilung für das geöffnete Dokument erhalten.

Ein Klick im Quelltext scrollt den passenden Vorschauabschnitt sichtbar. Ein Klick auf normalen Vorschautext setzt die Einfügemarke in der zuletzt benutzten Quellansicht, öffnet gegebenenfalls eingeklappte Bereiche und fokussiert den Editor. Links, Textauswahl und Kopierknöpfe bleiben eigene Aktionen. Die Spalte ist bei entferntem Markdown-Markup eine Näherung; es gibt keine fortlaufende Scrollkopplung.

Codeblöcke kopieren
Der Kopierknopf am Codeblock übernimmt den vollständig dargestellten Code als Klartext, einschließlich Tabs, Leerzeichen und abschließendem Umbruch. Er ist mit Maus und Tastatur bedienbar. Frühere HTML-/RTF-Formate werden ersetzt; der Quelltext und seine Rücknahme bleiben erhalten. Höchstens 2 MiB je Kopie; veraltete oder zu große Aufträge melden einen Fehler ohne Teilkopie. Druck und allgemeine Auswahlkopie enthalten keine Kopiercontrols oder internen Positionsattribute. LF, CRLF und reine CR-Zeilenenden werden über dieselbe zeilenendentreue Parseransicht verarbeitet.

Rechteckauswahl und Spaltenpaste berücksichtigen die aktuell eingestellte Tabbreite. Wird sie geändert, endet die bisherige Rechteckauswahl; Text und Rücknahme bleiben unverändert.

Rechtecke kopieren und ausschneiden
„Text → Rechteckauswahl“ bietet Kopieren, Ausschneiden, Spaltenpaste und Erweitern nach oben/unten. Ctrl+C/Ctrl+X kopieren das Rechteck als Klartext mit den ursprünglichen Zeilenenden; mehrzeilige Kopien besitzen einen abschließenden Umbruch. Ctrl+Shift+↑/↓ erweitert oder verkleinert über logische Zeilen, unabhängig vom sichtbaren Umbruch. Ctrl+V ersetzt ohne Auffüllen kurzer Zeilen; „Spaltenpaste“ füllt mit Tabs beziehungsweise Leerzeichen gemäß Editorprofil auf und funktioniert auch ab einer einzelnen Einfügemarke. Zusätzliche Clipboardzeilen setzen sich in folgenden Zeilen fort; fehlende Zeilen leeren nur markierte Zeichen. Jede Änderung besitzt ein gemeinsames Undo. Veraltete Aufträge und überschrittene Grenzen (4 MiB, 2001 Zeilen, 64 KiB je Ergebniszeile) ändern nichts.

Andere Tabs schließen
Das Menü an jeder Tab-Beschriftung bietet „Andere Tabs schließen“. Dieser Tab bleibt erhalten; alle übrigen ungesicherten Tabs werden vor dem gemeinsamen Schließen nacheinander abgefragt. Spätes Abbrechen erhält alle Tabs und die vorherige Aktivierung. Bereits ausdrücklich gespeicherte Dateien bleiben gespeichert. Laufende Änderungen sowie überholte Dokument- oder Tabstände halten den Vorgang an.

Formeln in der Markdown-Vorschau
Inline- und Blockformeln verwenden die mitgelieferte KaTeX-Darstellung. Unvollständige, verschachtelte oder nicht unterstützte Formeln bleiben mit verständlichem Hinweis als Originalquelle sichtbar. Code, HTMLbereiche und wörtliche Bild-/Linkziele werden nicht als Formeln umgedeutet. Vorschau, Codekopie, Bildreferenzen und Speichern unter erhalten ihre ursprünglichen Quellbereiche auch bei CR-Zeilenenden.

Formatprofile auf Linux
Tabbreite und Einrückungsbreite sind unabhängig von 1 bis 16 wählbar; Tabs/Leerzeichen und Fensterumbruch werden pro Syntaxformat gespeichert und für neue Tabs und Prozessneustarts übernommen. Ohne eigene Wahl gelten vier Leerzeichen und Breite vier. Plain Text, HTML, JSON, Markdown, XML und Diff verwenden ab Werk Fensterumbruch, Codeformate nicht. Zeilennummern und automatische Einrückung bleiben dokumentbezogen. Solange die gespeicherte Syntaxwahl geladen wird, sind Profiländerungen sichtbar gesperrt; eine ausdrückliche Syntaxwahl hat Vorrang. Noch ausstehende oder fehlgeschlagene Speicherungen halten normales Schließen und Beenden sichtbar an. Nach erfolgreichem Speichern Schließen erneut wählen; bei einer Sperre die Wahl beziehungsweise Schließen ausdrücklich erneut versuchen.

Zeilenenden auf Linux
Die Wahl LF, CRLF oder CR neben der Kodierung merkt eine Änderung vor. Erst Speichern konvertiert den Text; bis dahin bleiben die ursprünglichen Zeichen und die Rücknahme erhalten. Eine vorgemerkte Wahl zählt als ungesichert und bleibt nach Abbruch, fehlgeschlagenem Speichern und Sitzungswiederherstellung erhalten. Die bisher gespeicherte Wahl hebt die Vormerkung wieder auf. Ohne ausdrückliche Wahl erhält normales Speichern auch gemischte Zeilenenden.

Speichern unter zeigt den vollständig konvertierten Zieltext vor der Bestätigung. Kodierung und BOM bleiben erhalten. Am bisherigen Speicherort lässt sich die Konvertierung mit einem Undo zurücknehmen. Wird während des Speicherns weiter im Quelltext gearbeitet, bleibt der neuere Stand ungesichert; prüfe ihn und speichere erneut. In der Rich-Ansicht wartet die weitere Eingabe bis zum Abschluss der Speicherung.

Beim Schließen der Editoroptionen kehren Fokus und Auswahl in die vorherige Quellansicht zurück, sofern das Dokument und die Benutzerinteraktion unverändert geblieben sind.

Formeln in der Linux-Rich-Ansicht
Inline- und Blockformeln erscheinen gerendert. Die Formel selbst bleibt geschützt; ändere TeX und Delimiter im Quelltext. Der umgebende Absatz sowie Listen und Tabellen bleiben bearbeitbar. Nicht unterstützte oder verschachtelte Formeln zeigen einen Quellhinweis. Kopieren und Einfügen zwischen Rich-Ansichten erhalten die ursprüngliche Formelsyntax über Fastras Markdown-Format; normale HTML-Kopie enthält MathML und Klartext den sichtbaren Text. Die lokale Darstellung verwendet keine Netzverbindung.

Git-Pull auf Linux
„Git-Pull …“ bietet FF-only, Merge oder Rebase. „Quelle abrufen und Vorschau erstellen“ führt zuerst den sichtbaren Fetch aus; dabei können Refs und FETCH_HEAD geändert werden. Prüfe danach vollständige Commit-Patches, Status sowie Index- und Arbeitsdiff und bestätige den Vorgang ausdrücklich. Natives Git fetcht beim Pull erneut; Remote, fremdes Git und Hooks können zusätzliche oder teilweise Änderungen verursachen. Der abschließende Bericht zeigt den tatsächlichen HEAD und Dateistand auch nach Abbruch oder Fehlern. Es gibt keine automatische Rücknahme oder Fortsetzung. Während Pull und Nachscan warten Dateipublikationen und normales Schließen sichtbar; starte abgewiesene Aktionen danach ausdrücklich erneut.

Appweite Seitenlinie
„Seitenlinie anzeigen“ und „Seitenlinie: Spalte“ gelten für alle Fenster und beide Teilansichten, unabhängig von Syntaxformat und Zeilenumbruch. Wähle eine Spalte von 20 bis 500; ab Werk gilt 80 und die Linie ist aus. Einstellungen bleiben nach Neustarts erhalten. Während des ersten Ladens sind die Controls sichtbar gesperrt. Ausstehende oder fehlgeschlagene Speicherungen halten Schließen an; nach Erfolg Schließen erneut wählen. Die Optionen „Umbruchziel“ und „Folgezeilen“ werden in der dafür ausgelegten optionalen Textlaufzeit freigeschaltet. Wähle Fensterbreite, Seitenlinie oder eine feste Spalte von 20 bis 500; der sichtbare Bereich bleibt die Obergrenze. Folgezeilen bleiben linksbündig, folgen dem Einzug der ersten Zeile oder erhalten eine zusätzliche Einrückungsstufe. Die Einstellungen verändern keine Dateizeichen. Mit Systembibliotheken zeigt Fastra den Hinweis auf die optionale Laufzeit und verwendet weiter Fensterumbruch.

Quelltextpaste
Normales Einfügen über Ctrl+V, Shift+Insert und das Kontextmenü prüft Clipboardtext und vollständiges Ergebnis vor der ersten Änderung: höchstens 32 MiB und 64 KiB je Ergebniszeile, gültiges UTF-8, keine NUL-Zeichen. Ein abgewiesener Auftrag erhält Quelle, Auswahl und Undo. Neue Auswahlen oder überholte Antworten können keinen späteren Text überschreiben. Die normale Mittelklickpaste verwendet dieselbe Prüfung an der angeklickten Textposition, einschließlich der eingebauten Zeilennummernleiste, und verändert eine bestehende Auswahl nicht künstlich. Aktive Rechteckauswahl behält ihren eigenen Einfügepfad und ihr 4-MiB-Limit; andere Insertwege sind damit nicht pauschal geprüft.

### Linux: externer Vergleich

`fastra-diff` bietet den vorhandenen schreibgeschützten Aufrufvertrag auch unter Linux. Der Helfer wird mit den Paketen installiert; `--focus-diff` fordert ausdrücklich Fokus an. Das eigene Vergleichsfenster besitzt keine Editor-Speicherung. „Fastra beenden“ berücksichtigt normale ungesicherte Fenster. Lange normale Paste erhält den Caret sichtbar, solange die zugehörige Auswahl und Teilansicht unverändert bleiben.

Das externe Fenster verwendet dieselbe zweispaltige Darstellung mit Zeilennummern, Hervorhebungen, aufklappbaren gleichen Abschnitten, Differenzenliste und Übersicht. Die Schlosszeile kennzeichnet den Schreibschutz. Kopieren lässt Zeilennummern, Faltknöpfe und Ausrichtungsleerstellen weg. Der Export speichert die vollständige abgeschlossene Vergleichsbasis als lokalen Bericht und schützt auch umbenannte oder verlinkte Quelldateien vor dem Überschreiben. „Fastra beenden“ ist im Fenstermenü erreichbar.

Der Vergleich unterstützt je Seite bis zu 32 MiB Text und 200.000 logische Zeilen. Der vollständige Bericht kann bis zu 64 MiB groß werden. Ein beidseitig geänderter Abschnitt ohne gemeinsame Zeilen darf zusammen bis zu 30.000 Zeilen enthalten. Sehr ungleiche Eingaben können früher das Rechen- oder Speicherbudget erreichen. Die Meldung im Fenster nennt die Grenze. Schließen bricht die laufende Berechnung ab.

### Linux: stabile Sortierung und Dateimanager

Sortieren verwendet die im Menü und in Ablaufvorschauen angezeigte Textlocale mit numerischer, normalisierter ICU-Kollation. Groß-/Kleinschreibung und Satzzeichen zählen mit; Kleinbuchstaben stehen bei sonst gleichem Wort zuerst. Gleiche Schlüssel behalten in beiden Richtungen ihre ursprüngliche Reihenfolge, auch bei führenden Nullen und kanonisch gleichen Unicode-Schreibweisen. Die Quellbytes werden nicht normalisiert. Localewechsel entwerten alte Berechnungen. Gespeicherte Abläufe behalten ihr JSON-Format. Die Reihenfolge kann von Mac/Finder abweichen.

„Im Dateimanager zeigen“ im Projektfenster markiert den gewählten Projektordner in seinem Elternordner. Im Kontextmenü gespeicherter Dokumenttabs markiert die Aktion die Datei. Ein nicht verfügbarer Desktopdienst wird sichtbar erklärt; Dokumente bleiben unverändert.

### Automatische Links auf Linux

Markdown-Vorschau und Rich-Markdown erkennen automatische HTTP(S)-, www- und Mailadressen. Entities, Backslash-Escapes, Tabellen und Fußnoten erhalten ihre ursprünglichen Quellbereiche. Ein Link wie `https://example.com/$x$` behält die Formelsyntax als wörtlichen URL-Inhalt. Rich-Markdown erlaubt Mailto auch im Linkdialog und weist Steuerzeichen in Linkzielen ab. Externe Links bleiben in Rich gesperrt; die normale Vorschau öffnet freigegebene Protokolle nur nach ausdrücklichem Aktivieren. Abbruch oder eine überschrittene Komplexitätsgrenze übernehmen keine teilweise berechneten Links.

Externe Web- und Mail-Links öffnet der optionale Linux-Laufzeitkandidat über das Desktopportal. Fehlt dieses Portal, zeigt Fastra einen Fehler. Mit Systembibliotheken bleibt der bisherige Desktopaufruf aktiv.

### Native Eingabevorprüfung unter Linux

Der passende optionale Linux-Laufzeitkandidat prüft finale GTK-Textcommits sowie die angebundenen nativen Delete-, Backspace-, SmartBackspace- und Join-Aktionen vor deren Änderung auf 32 MiB insgesamt und 64 KiB je logischer Zeile. Eine abgewiesene Aktion erhält den unmittelbar davor bestehenden Text-, Auswahl- und Rücknahmezustand. Die Prüfung der Lösch- und Join-Aktionen gilt ohne aktive Komposition. Preedit, zusammenhängendes Surrounding-Delete mit Commit, weitere Einrückungsaktionen, Tab-/Snippet-Transaktionen und weitere native Mehrschrittaktionen bleiben gesonderte Grenzen; ein vollständiger IME-Vertrag wird nicht zugesagt.

Zusätzlich wird gewöhnlicher Return bei automatischer Einrückung in einer linearen Quellansicht vor der Änderung geprüft und gemeinsam rückgängig gemacht. Die Prüfung gilt für den eingebauten Einrücker und unverbrauchte Eingaben. Bereits von einer Eingabemethode bearbeitete Tasten bleiben außerhalb dieses Vertrags; Rechteck-Return behält seinen bisherigen Ablauf. Return fügt intern LF ein; vorhandene CRLF-Bytes bleiben erhalten.

## Linux: Oberfläche und Schriften

Die Linux-Oberfläche, Rich-Markdown, Markdown-Vorschau und der Quelltext-Editor bringen Geist Sans und Geist Mono (Geist 1.10.0) mit, einschließlich normaler, halbfetter, fetter und kursiver Darstellung (statische OTF-Schnitte für die native Oberfläche, WOFF2 für WebKit). Die Schriften funktionieren ohne Netzverbindung und ohne Installation im Desktop; Fastra verändert keine Systemschriften. Die Sora-Wortmarke bleibt erhalten, und eigene Dokument- oder Leseschriften lassen sich weiterhin in den Einstellungen wählen. Lizenz (`OFL.txt`) und Herkunftsnachweis liegen den Linux-Paketen bei.

## Linux: Dateivergleich

Shift-Klick auf einen zweiten Text-Tab markiert ihn als Vergleichspartner, ohne den aktiven Editor umzuschalten. Der aktive Tab bleibt kräftiger grau, der Partner schwächer grau. Ein weiterer Shift-Klick auf den Partner oder den aktiven Tab sowie ein normaler Klick hebt die Paarwahl auf. „Dateien vergleichen…“ im Kontextmenü eines markierten Tabs füllt beide Seiten in ihrer sichtbaren Tab-Reihenfolge. Auf einem unmarkierten Nachbartab erscheint diese Paaraktion nicht. Geschlossene und nicht mehr vergleichbare Tabs verlieren ihre Zuordnung.

Ctrl+Alt+Shift+D öffnet im Haupt- und Suchfenster den normalen Vergleichsdialog mit dem aktiven Dokument links; eine markierte Paarwahl wird dabei nicht übernommen. „Mit gespeicherter Fassung vergleichen“ unter „Werkzeuge“ ist für eine Textdatei mit ungespeicherten Änderungen verfügbar. Es öffnet direkt die gespeicherte Fassung links und den Editorinhalt rechts, auch im Rich-Modus. Dieser Direktvergleich verwendet Standardoptionen und lässt gemerkte Ignore-Optionen unverändert. Dateien werden durch den Vergleich oder eine Übernahme weiterhin nicht gespeichert.

„Dateien vergleichen …“ öffnet die kompakte Quellenauswahl. Beide Seiten können eine Datei oder einen ausdrücklich gewählten offenen Tab verwenden; der aktive editierbare Tab ist links vorbelegt. Die vier Ignore-Optionen bleiben über Neustarts erhalten. Das Ergebnis ist ein eigener schreibgeschützter Tab. Lange gleiche Abschnitte lassen sich aufklappen; Kopieren übernimmt nur eingeblendeten Text der gewählten Spalte, keine Zeilennummern, Ausrichtungsleerstellen oder Faltbeschriftungen. Soft Wrap in der Fußzeile wirkt auf beide Spalten. Die Einstellung gilt für Dateivergleiche unabhängig von normalen Textdokumenten. Ohne Umbruch bleiben lange Zeilen innerhalb der Spalte; eine zusätzliche horizontale Scrollleiste erscheint nicht.

Ziehe die Spaltenteilung am neun Pixel breiten Griff. Das Verhältnis gilt für alle Vergleichs-Tabs und Übernahmevorschauen und bleibt über Neustarts erhalten. Doppelklick setzt die Halbierung zurück. Mit F8 fokussierst du den Trenner, mit den Pfeiltasten änderst du die Teilung um fünf Prozentpunkte; Pos1 setzt sie zurück. Alt+↑/↓ wechselt zum vorigen beziehungsweise nächsten Unterschied mit Umlauf. Die Differenzenliste folgt der Auswahl. Beide Spalten teilen eine vertikale Scrollleiste und eine gemeinsame horizontale Scrollfläche. Bei schmalen Fenstern bleibt der Inhalt mindestens 919 Pixel breit. Die Übersicht rechts springt per Klick zum gewählten Unterschied; bei großen Vergleichen zeigt sie höchstens 160 Markierungen einschließlich des aktuellen Unterschieds. Beim Scrollen folgt die Auswahl dem Block an der oberen Sichtkante.

„Nach links“ und „Nach rechts“ übertragen den gewählten Unterschied ausschließlich in den zugeordneten offenen Tab. Eine nur über ihren Dateipfad gewählte Seite bleibt schreibgeschützt, auch wenn dieselbe Datei zusätzlich geöffnet ist. Die vollständige Vorschau erklärt exakte Unicode-Zeichen und Zeilenenden. Rich-Dokumente behalten ihren Modus und natives Undo/Redo. Unveränderte Bildversionen werden wiederverwendet. Zusammen mit den für Undo gehaltenen Bildern gelten höchstens 256 Bilder, 64 MiB Bilddaten und 64 Millionen dekodierte Pixel; eine Überschreitung bricht vor der Übernahme ab. Abbrechen während der Vorbereitung erhält den fertigen Vergleich. Veränderte oder geschlossene Quellen verlangen eine neue Berechnung; ein neu geöffneter Tab am selben Pfad ersetzt die alte Zuordnung nicht.

Der Exportknopf speichert einen vollständigen UTF-8-Textbericht. Wähle dafür eine eigene Datei; Vergleichsquellen und deren Aliase sind auch nach einer Umbenennung geschützt. Vergleiche sind auf 32 MiB und 200.000 logische Zeilen je Seite begrenzt; zusätzliche Rechen- und Speicherbudgets können vorher eine erklärte Grenze melden. Für Übernahmen gelten außerdem die Grenzen des jeweiligen Zieleditors: Quelltext 64 KiB je logischer Zeile, Rich 2 MiB und 10.000 Blöcke. Es gibt keinen still gekürzten Vergleich.

## Linux: Fenster und Bedienung

Das Hauptfenster enthält Tabs oben, den einblendbaren Projektbaum links und die Statusleiste unten. Ein leerer Tab zeigt Datei- und Ordneraktionen sowie zuletzt benutzte Projekte. Eine geöffnete Datei ersetzt nur einen vollständig unberührten leeren Tab; andere Dokumente bleiben erhalten.

Beim Aktivieren eines Texttabs erhält der Editor den Tastaturfokus. Mit Ctrl+C lässt sich seine vorhandene Auswahl direkt kopieren. „Neu öffnen in Tab“ im Kodierungsmenü fokussiert den neuen Texteditor. Ungespeicherte Änderungen und die Auswahl im ursprünglichen Tab bleiben erhalten.

„Suchen“ in der Statusleiste oder Ctrl+F öffnet das eigene Suchfenster. Die Bereiche Datei, Geöffnet, Ordner und Projekt bieten Suche, vollständige Vorschau und Trefferfreigaben. Escape oder Ctrl+W schließt das Suchfenster. Eine Übernahme verändert weiterhin nur die freigegebene, geprüfte Grundlage.

Wenn Fastra eine Dateiübernahme wegen einer geänderten Dateibasis abweist, verwirft es die Vorschau und ihre Freigaben. Erstelle eine neue Vorschau und gib die Änderungen erneut frei. Das gilt auch für gespeicherte Textabläufe auf Dateien.

Wurde der Projektordner am selben Pfad ausgetauscht, schließe unter Linux den alten Such- oder Textablaufdialog. Wähle den Ordner im Projektfenster erneut und erstelle dann eine neue Vorschau.

Datei und geöffnete Dokumente aktualisieren Treffer beim Tippen und bei Optionswechseln nach 120 ms, Ordner und Projekte nach 420 ms. Alte Vorschauen und Freigaben werden sofort ungültig. Ordner und Projekte beginnen ab drei sichtbaren Zeichen automatisch; kürzere Muster suchen Sie mit „Suchen“ oder Return. Ctrl+F fokussiert das bestehende Fenster des aktiven Bereichs und markiert das Suchfeld. Zusätzliche Ordnerausschlüsse bleiben beim Wiederöffnen im selben Editor erhalten; gespeicherte Ordner- und Projektwahlen sind unten beschrieben. Schließen beendet Suchaufträge und entfernt Quellmarkierungen.

Quellen bleiben während einer lesenden Ordner- oder Projektsuche bedienbar. Eine Änderung verwirft die alte Vorschau, beendet den alten Lauf und berechnet danach aktuelle Treffer. Ein reiner Suchlauf lässt sich durch Schließen des Suchfensters oder Editors abbrechen. Schreiben, Rücknahme, Textabläufe und noch nicht gesicherte Einstellungen müssen zuerst abgeschlossen oder abgebrochen werden.

Die Ordnerliste enthält zuletzt hinzugefügte Ordner. Kreuzen Sie die gewünschten Quellen an; Entfernen ändert nur die Liste. „Ordner hinzufügen…“ nimmt mehrere Quellen an. Ab acht Einträgen scrollt die Liste; bis zu 64 Ordner lassen sich gleichzeitig durchsuchen. „Dateitypen“ wählt bekannte Textformate oder alle Dateien, wobei Binärdateien weiterhin ausgelassen werden. Zusätzliche Ordnerausschlüsse stehen im aufgeklappten Dateitypmenü.

Nach dem Anwenden im Ordner- oder Projektbereich schließt Fastra die erledigte Freigabe. Hat sich eine Datei geändert, steht „Rückgängig“ im Suchfenster bereit.

Bei einer unvollständigen Ordner- oder Projektsuche bleiben gefundene Treffer
sichtbar und anwählbar. Nicht lesbare Dateien oder Ordner, nicht verlustfrei
dekodierbarer Text und einzelne Eingaben über den angezeigten Grenzen sperren
Freigabe und Anwenden. Die Liste übersprungener Eingaben beginnt mit den
blockierenden Pfaden. Behebe die gemeldeten Gründe oder grenze den Suchbereich
ein und suche erneut. Dateitypen, Dateisets und Ausschlüsse begrenzen die Suche.
Vollständig gelesene Binärdateien werden als übersprungen angezeigt und beim
Anwenden erneut geprüft. Verweise und besondere Dateien bleiben ausgeschlossen.

Das Vorlagenmenü am Suchfeld enthält die mitgelieferten Kategorien und eigene Vorlagen. Es liest die Sammlung beim Öffnen neu ein. Die Auswahl setzt den Suchausdruck und RegEx; einen Ersetzungsvorschlag übernimmt sie nur, wenn die Vorlage einen enthält. Bereich und übrige Optionen bleiben erhalten. „— Keine —“ entfernt nur die Vorlagenzuordnung, ohne die Felder zu leeren. Der Reglerknopf daneben öffnet die Verwaltung zum Speichern, Importieren und Exportieren. Leere Trefferlisten unterscheiden fehlende Eingaben, die Mindestlänge für die automatische Ordnersuche und abgeschlossene Suchläufe ohne Treffer. Ein Klick auf den bereits gewählten Bereich „Geöffnet“ zeigt dessen Umfang und Grenzen.

Im Projektbereich wählt „Datei-Set“ gespeicherte projekt-relative Dateien oder Ordner. „+“ legt ein Set an, „−“ entfernt das aktive Set, solange ein weiteres verbleibt. Pfade werden durch Komma oder Zeilenumbruch getrennt; „.“ erfasst das ganze Projekt. Absolute Pfade und „..“ sind nicht erlaubt. Ausschlüsse und Dateitypwahl gehören zum jeweiligen Projekt. DerivedData wird auch dann ausgeschlossen, wenn es nicht im Ausschlussfeld steht. Ordnerliste und Projektwahlen bleiben über Neustarts erhalten. Während ausstehende Änderungen gespeichert werden, wartet Schließen; danach erneut schließen.

Beim frischen Öffnen über Strg+F oder „Suchen“ im Editor wird eine mehrzeilige Auswahl als Suchbereich eingefroren. Eine sichtbare befüllte Suche behält ihren Bereich. „Nur in Auswahl“ erscheint nur bei Datei und ist ohne nichtleere lineare Auswahl deaktiviert. Geöffnet und zurück zu Datei behält einen noch zum aktiven Dokument gehörenden eingefrorenen Bereich. „∗ wörtlich“ wird beim Entfernen des Sterns zurückgesetzt und schaltet sich bei einem späteren Stern nicht selbst wieder ein.

Die untere Leiste bietet Voriger/Nächster, „Aus Beispiel…“, Ersetzen und Freigaben prüfen. In Datei/Geöffnet springt Return zum nächsten Treffer; Strg+G und Umschalt+Strg+G wechseln Treffer, Strg+Return öffnet die Freigaben. Im Ordner-/Projektbereich startet Return die Suche. „Ersetzen“ ändert nur den aktiven Treffer in einem editierbaren offenen Dokument und berechnet die Nachfolgetreffer neu. Dafür ist keine Sammelfreigabe nötig. Ein wirksamer Ersatz besitzt einen eigenen Rückgängig-Schritt; ein wirkungsloser Ersatz verändert weder Verlauf noch Änderungsstatus. Veraltete Quellen, geänderte Eingaben und zwischenzeitliche fremde Fenster verhindern die Übernahme einer verspäteten Berechnung.

Der Pfeilknopf am Ersetzungsfeld vertauscht Suchen und Ersetzen. Er verändert nur die Eingaben und berechnet die Treffer neu.

Die Capture-Pillen aller Suchbereiche entstehen direkt aus dem Suchmuster, auch ohne Treffer. Sie stehen horizontal scrollbar am Ersetzungsfeld. Ein Klick setzt die Gruppe an der Einfügemarke ein; Ziehen verwendet den nativen Text-Drop des Felds. Auch Gruppen nach Nummer 30 bleiben erreichbar. RegEx-Element-Picker und Verlauf stehen am Suchfeld; der Picker aktiviert RegEx und fügt an der Einfügemarke ein. Der Verlauf füllt beide Felder und fokussiert das sichtbare Suchfeld. Alt+H öffnet ihn im Suchfenster.

Im Detailkasten markieren Sie einen Textausschnitt. „Gruppe definieren“ rundet auf ganze RegEx-Bausteine und fügt die Gruppe ins Suchmuster ein; bestehende Ersetzungsreferenzen werden gleichbedeutend umnummeriert. „Gruppe löschen“ löst die markierte Gruppe auf, ohne Treffer die letzte Gruppe des Musters. Verwendete Ersetzungsgruppen, Rückverweise, Quantifizierer, riskante Alternativen und veränderte Inline-Flag-Grenzen verhindern die Aktion mit einem Hinweis. Die Befehle ändern nur die Suchfelder und entwerten alte Freigaben. Die Analyse ist auf 64 KiB Muster, 65.536 Syntaxknoten, 256 Baumebenen und 200 ms Parserzeit begrenzt; eine Grenze deaktiviert die Gruppenbearbeitung mit einem Hinweis.

Jede neue Suche beginnt ohne Freigaben. Wählen Sie Treffer einzeln oder mit „Alle“; ohne Auswahl bleiben Freigabevorschau und Anwenden gesperrt. Die Trefferliste gruppiert Dateien, zeigt den aktiven Treffer im Detail und bietet einzelne Freigaben sowie „Alle“/„Keine“. „Freigaben prüfen“ öffnet die vollständige, farbig markierte Vergleichsvorschau; erst dort werden freigegebene Änderungen angewendet. Überschreitet die Zeilenzuordnung ihr Rechenbudget, zeigt die Vorschau ausdrücklich beide vollständigen Texte ohne diese Zuordnung. Beim Dateiwechsel wird Anwenden freigegeben, sobald beide Fassungen der gewählten Datei vollständig bereitstehen. „Treffer extrahieren“ erzeugt ein neues ungesichertes Dokument oder kopiert in die Zwischenablage. Trennzeichen, Quoting, Duplikatentfernung und Ersetzung sind wählbar; die Ausgabe ist auf 16 MiB begrenzt. Für ein neues Dokument gilt zusätzlich die Editorgrenze von 64 KiB je logischer Zeile; die Zwischenablage darf längere Zeilen enthalten.

Trefferklicks und Vor-/Zurück springen zur geprüften Quelle; in der Trefferliste funktionieren auch Auf- und Abwärtspfeil. Die Ansicht markiert bis zu 2.000 Treffer und zusätzlich den aktiven Treffer; Treffer mit Länge null erscheinen als markierte Einfügestelle. Der Quelltext wählt den tatsächlichen Treffer aus; Text und Rückgängig bleiben erhalten. „Nur in Auswahl“ friert den beim Einschalten gewählten Bereich am Dokument ein. Trefferwechsel verändern diesen Bereich nicht; Textänderungen führen seine Grenzen mit. Zum Festlegen eines anderen Bereichs die Option aus- und wieder einschalten. Leere oder rechteckige Auswahlen werden abgewiesen, ohne im ganzen Dokument zu suchen. Geöffnete Tabs werden unabhängig vom Namen zugeordnet. Ordner- und Projekttreffer öffnen Dateien erst beim bewussten Sprung und verwenden passende offene Quellen erneut. Geänderte Plattendaten oder abweichende offene Puffer verhindern den Sprung mit einem Hinweis. Eine verspätete Ladeantwort nach Such- oder Fensterwechsel erzeugt kein neues Dokument.

In Rich-Markdown sucht Ctrl+F im sichtbaren formatierten Text, auch über Formatierungsgrenzen hinweg. Ctrl+G und Ctrl+Shift+G wechseln Treffer; Escape schließt die Suchleiste. „Quelltext …“ wechselt zur vollständigen Quelltextsuche. Die Rich-Fußzeile zählt den gesamten synchronisierten Markdown-Quelltext.

Home und das Öffnen eines anderen Projekts fragen bei ungesicherten Tabs nach Speichern oder Verwerfen. Abbrechen behält alle bisherigen Dokumente und das Projekt. Erst nach allen Entscheidungen schließt Fastra die alten Tabs und beginnt mit einem fokussierten leeren Tab.

Im Quelltext zeigen die Statuszahlen Zeichen, Wörter und Zeilen. Zusammengesetzte Emoji und kombinierte Zeichen zählen jeweils als ein sichtbares Zeichen; CRLF zählt als ein Zeilenende. Bei markiertem Text gelten die Zahlen der Auswahl und tragen „Sel“.

Ctrl+T öffnet einen neuen Tab; Ctrl+Shift+O öffnet die Ordnerauswahl.

Das Fastra-Menü rechts oben enthält die bisherigen Datei-, Werkzeug-, Hilfe- und Updateaktionen sowie die Sitzungssicherung. Das Zahnrad links öffnet Editoroptionen. Das Darstellungsmenü neben „Quelltextansicht teilen“ enthält weitere Editor- und Markdown-Befehle. Formatierung, Soft Wrap, Zeilenenden und Suche stehen in der Statusleiste. „Hex“ öffnet die gespeicherten Dateibytes in einem eigenen Tab; ungesicherter Quelltext bleibt im bisherigen Tab.

## Linux: Dateien ziehen und Markdown-Quelltext

Tabs umsortieren und gespeicherte Dateien weitergeben

Ziehe einen Tab innerhalb der Tab-Leiste an die gewünschte Stelle. Die
Einfügemarke zeigt, wo er beim Loslassen landet. Das funktioniert auch mit
ungespeicherten Tabs. Ziehe einen Dokument-Tab in die Tab-Leiste eines
anderen Fensters, um ihn dorthin zu verschieben. Er wird dort aktiv und nimmt
seine ungespeicherten Änderungen mit. Ist dieselbe Datei im Ziel schon offen,
bleiben beide Tabs an ihrem Platz.

Ziehe den Tab-Namen oder den Dateigriff neben einem gespeicherten Tab in den Dateimanager oder eine andere Anwendung. Übergeben wird der letzte gespeicherte Stand der Datei. Bei Hex- und Abschnittsansichten wird die ganze gespeicherte Datei übergeben. Ist die Quelle entfernt oder nicht mehr als Datei verfügbar, erklärt Fastra den Fehler.

Markdown-Auszeichnungen im Quelltext

Die kompakte Markdown-Quelltextleiste enthält dieselben 15 Befehle in derselben Reihenfolge wie auf dem Mac und scrollt bei wenig Platz horizontal. Fett, Kursiv, Markierung und Inlinecode zeichnen die Auswahl aus oder entfernen vorhandene Marker. Ohne Auswahl entsteht ein leeres Markerpaar mit der Einfügemarke dazwischen. Überschriften, Listen, Aufgaben, Zitat und harte Umbrüche erhalten die Dokument-Zeilenenden. Link setzt die Einfügemarke an die Eingabestelle; Tabellen bieten 1 bis 50 Spalten, anfangs drei mit Kopfzeile. Ein Befehl lässt sich gemeinsam rückgängig machen. Die Befehle erscheinen nur bei gewähltem Markdownformat im Quellmodus; für Rechteckauswahlen und gesperrte Quellen sind sie nicht verfügbar. Im Rich-Editor stehen zusätzliche Bearbeitungs-, Zwischenablage-, Bild- und Tabellenaktionen im Mehr-Menü.
Datei und Geöffnet zeigen unter den Eingaben bis zu drei bereits freigegebene geänderte Zeilen des aktiven Dokuments. Weitere Zeilen werden gezählt; „Freigaben prüfen“ zeigt alle Änderungen. Ohne Freigaben, bei leerer Ersetzung oder wirkungslosen Ersetzungen bleibt die kompakte Vorschau ausgeblendet. Neue Suchdaten entfernen den alten Stand sofort.

## Linux: reine Lesezugriffe

Dateivergleiche einschließlich externer Aufrufe und Ordnerpaare, lokale Markdown-Verweisprüfungen sowie Bild-, PDF- und SVG-Vorschauen lesen auch reguläre Hardlink-Dateien und Dateien, deren erweiterte Attribute nicht abgefragt werden können. Die Größen- und Analysegrenzen bleiben bestehen. Änderungen an Datei oder Pfad verwerfen die alte Lesebasis. Diese Werkzeuge ändern die Eingaben nicht; Berichtsexporte schützen auch umbenannte und verknüpfte Quellen.

Speichern und Ersetzen behalten ihre strengeren Prüfungen. Eine Lesebasis erteilt keine Schreibfreigabe. Vollständig lesbare Textdateien ohne sichere Schreibgrundlage öffnen in einem schreibgeschützten Quelltext-Tab mit Schloss und Hinweiszeile. Kopieren, Finden, Zeilen-/Spaltensprung, Gliederung, Vorschau und Textdruck bleiben verfügbar. Referenzsprünge prüfen die Lesebasis vor dem Öffnen erneut und bleiben im gemeinsamen Sprungverlauf.

„Als Kopie bearbeiten“ erstellt aus der sichtbaren Fassung einen neuen, ungespeicherten Text mit derselben Kodierung und BOM. Die Quelldatei wird dadurch nicht schreibbar. Relative Verweise bleiben Text; beim Speichern den passenden Zielordner wählen. Externe Änderungen oder fehlende Quellen erscheinen als Hinweis; die angezeigte Fassung bleibt erhalten. „Datei neu öffnen“ lädt den aktuellen Stand in einen neuen Tab. Bei aktivierter freiwilliger Sitzungssicherung werden für vollständige schreibgeschützte Quelltext-Tabs nur Dateipfad, Kodierung und Tab-Reihenfolge gespeichert. Nach ausdrücklicher Freigabe liest die Wiederherstellung den aktuellen Dateiinhalt erneut und hält ihn schreibgeschützt, auch wenn die Datei inzwischen sicher bearbeitbar wäre. Fehlende oder nicht lesbare Quellen blockieren ungesicherte Entwürfe nicht; die ursprünglichen Sicherungen bleiben zur erneuten Prüfung erhalten. Bearbeitbare Kopien nutzen die normale Inhaltswiederherstellung. Abschnitte, Hex- und andere Vorschau-Tabs bleiben ausgenommen. Überschreitet der dekodierte UTF-8-Text 32 MiB, verwendet Fastra die begrenzte Abschnittsansicht.


## Linux: Dokumentschrift

Die Editoroptionen enthalten eine appweite Wahl der gebündelten und installierten Festbreitenschriften einschließlich ihrer Schnitte. Die Wahl gilt gemeinsam für beide Quellausschnitte, weitere Fenster und schreibgeschützte Quelltexte. Schriftgröße und vorhandene Dokumentinhalte bleiben unverändert. „Standard (Geist Mono)“ verwendet Fastras gebündelte Festbreitenschrift; zusätzliche Systemschriften werden nicht installiert.

Die Wahl wird lokal im Hintergrund gespeichert. Fehlt eine früher gewählte Schrift, zeigt Fastra sie als nicht verfügbar an und verwendet vorläufig Geist Mono. Die gespeicherte Wahl bleibt bis zu einer ausdrücklichen neuen Auswahl erhalten. Ein Speicherfehler erhält die vorige Einstellung auf der Platte; „Erneut versuchen“ wiederholt die Sicherung. Quelldateien werden dadurch nicht geändert.

## Linux: Darstellungsmenü

Öffnen Sie „Darstellung und Bearbeitung“ neben dem Quelltext und wählen Sie „Editoroptionen …“. Unter „Unsichtbare Zeichen anzeigen“ können Sie Leerzeichen, Tabulatoren und Zeilenenden getrennt sichtbar machen. Die Einstellung gilt für beide Quellausschnitte des geöffneten Tabs. Text, Auswahl und Datei bleiben unverändert.

Befehlsknöpfe im Menü „Darstellung und Bearbeitung“, etwa „Spaltenpaste“, schließen das Menü nach ihrer Ausführung. Danach können Sie im Quelltext weitertippen. Umschalter bleiben im geöffneten Menü bedienbar.


### Linux: getrennte Größen für Oberfläche und Dokument

„Einstellungen …“ im Fastra-Menü oder Ctrl+, öffnet „Schrift und Größe“, auch auf der Startseite. Die installierte Festbreitenschrift und ihre Schnitte gelten weiterhin für alle Quellansichten. „Gesamte Oberfläche“ und „Dokumentschrift“ lassen sich unabhängig ändern: Oberfläche mit Ctrl +/−/0, Dokument mit Ctrl Shift +/−/0. Die Knöpfe −, + und „100 %“ bieten dieselben Befehle mit der Maus. Die Oberfläche besitzt die Mac-Stufen −3 bis +5, der Dokumenttext −4 bis +8. „Darstellung“ enthält ebenfalls alle sechs Befehle.

Die Dokumentschriftgröße gilt für beide Quellausschnitte, weitere Fenster, schreibgeschützte Quelltexte, Markdown-Vorschau und Rich-Markdown. Die reine Textvergrößerung in den formatierten Ansichten verändert keine Bildgrößen. Vergleiche und Werkzeugoberflächen folgen der Oberflächengröße. Text, Auswahl, Undo, Kodierung und Zeilenenden werden dadurch nicht bearbeitet.

Fastra speichert beide Größen gemeinsam lokal im Hintergrund und stellt sie beim nächsten Start wieder her. Ein Lade- oder Speicherfehler erscheint in den Einstellungen; „Erneut versuchen“ wiederholt den Vorgang. Beschädigte oder verknüpfte Einstellungsdateien werden nicht durch neue Werte überschrieben. Ein laufender Speichervorgang kann das Beenden kurz anhalten; ein dauerhaft fehlgeschlagener Vorgang verhindert das Schließen eines Dokuments nicht.


### Linux: Snapshot- und Erklärfenster

Snapshotfenster zeigen Dateiname und Status oben und den schreibgeschützten Text darunter. Schließen ist über die Titelleiste und Ctrl+W erreichbar. Der Code-Erklärplayer ordnet Quelltext und Erklärung übereinander an; darunter stehen Schrittwahl, Fortschritt und Schriftsteuerung sowie Zurück, Weiter, Pause, „Zur Stelle“, Soft Wrap und Beenden. Schmale Fenster fassen die vier Schriftbefehle unter „Schrift“ zusammen und verkürzen die Navigation auf Symbole mit Beschriftung für Bedienungshilfen und Hilfetext. Breite Fenster zeigen Code- und Erklärschrift mit direkten Minus-/Plusknöpfen. Die gespeicherten Größen entsprechen den logischen Mac-Größen.

Ein Klick auf den Dateinamen öffnet Frage und Quellauswahl. Die vollständigen Quellenangaben und Hashes bleiben im Hilfetext erreichbar. Eine andere Quelle, eigene Navigation, Umbruch- oder Schriftänderungen pausieren weiterhin den Player. „Zur Stelle“ kehrt bewusst zur geprüften erklärten Auswahl zurück. Arbeitsdateien werden dadurch weder bearbeitet noch gespeichert.


### Linux: Einstellungen und Erscheinungsbild

Das Zahnrad und Ctrl+, öffnen die globalen Einstellungen auch auf der Startseite. Unter „Erscheinungsbild“ folgt „Automatisch“ der GTK-Desktopvorgabe. Mit „Hell“ oder „Dunkel“ wählst du Fastras Darstellung selbst. Fenster, Quelltext, Popover, geöffnete Markdown-Vorschau und Rich-Markdown wechseln gemeinsam. Das gilt auch für die Text- und Absatzfarben offener Vergleiche und Übernahmevorschauen, ohne deren Auswahl oder Vergleichsbasis neu aufzubauen. Bereits dargestellte Vorschau-Diagramme werden passend neu eingefärbt. Text, Auswahl, ungesicherte Änderungen und Undo-Verlauf bleiben erhalten. Die Schriftgrößen werden unabhängig davon eingestellt.

Fastra merkt sich die Wahl lokal im Hintergrund. Ein Fehler erscheint mit „Erneut versuchen“; vorhandene Einstellungen werden nicht still überschrieben. Die Desktop-Einstellungen bleiben unberührt. System-Dateidialoge eines Desktop-Portals folgen weiterhin dem Desktop. Dokumentbezogene Editoroptionen bleiben über ihre eigenen Bedienelemente erreichbar.

Die Linux-Einstellungen gruppieren Erscheinungsbild, Schrift und Größe sowie Editor wie auf dem Mac. Unter **Editor** gilt die Seitenlinie für alle Quellansichten; sie verändert weder Text noch Umbruchvorgaben eines Formats. Kleine Einstellungsfenster scrollen. Die Titelleiste sowie Ctrl+W oder Escape schließen das Fenster.

Unter **Markdown → Vorschau-Schrift** wählst du die gemeinsame Leseschrift für Markdown-Vorschau und Rich-Editor. Beide beginnen wie am Mac bei 14 px und folgen dem Dokument-Zoom; Bilder behalten ihre Größe. Die Wahl gilt sofort in offenen Ansichten, ohne Quelltext, Auswahl oder Undo zu ändern. Die Standardschrift ist Geist. Fehlt eine gespeicherte Schrift, verwendet Fastra vorläufig Geist und behält die gespeicherte Wahl bei. Fehler beim Laden oder Speichern erlauben einen erneuten Versuch.

**Markdown → Bei Markdown rechts anzeigen** steuert die seitliche Vorschau appweit und ist standardmäßig eingeschaltet. Der Vorschauknopf verwendet dieselbe Wahl. Vorhandene und neue Markdown-Tabs übernehmen sie; inaktive Tabs laden ihre Vorschau erst beim Anzeigen. Rich-Markdown zeigt keine zusätzliche Seitenvorschau. Beim Zurückwechseln zum Quelltext gilt die aktuelle globale Wahl. Ein anderes Dateiformat schließt die Vorschau, ohne die Vorgabe zu ändern. Lade- und Speicherfehler bleiben in den Einstellungen sichtbar und erlauben einen erneuten Versuch.

Unter **Markdown → Markdown im WYSIWYG-Modus bearbeiten** wählst du den appweiten Standard für vorhandene und neue Markdown-Dokumente. Der Knopf rechts von Text/Hex und **Ctrl+Shift+Alt+M** überschreiben ihn nur für das aktuelle Dokument. Eine solche Dokumentwahl bleibt bei späteren Änderungen des Standards erhalten. Beim ersten bearbeitbaren Markdown-Dokument fragt Fastra nach dem Standard: **Alt+Return** wählt Quelltext und Vorschau, **Return** WYSIWYG. Die Wahl wird lokal gespeichert. Schreibgeschützte und nicht unterstützte Texte bleiben im Quelltext. Vor einem globalen Wechsel synchronisiert Fastra die Rich-Ansichten; laufende Aktionen oder geänderte Dokumente halten den Wechsel an. Die Einstellungen zeigen den Grund und bieten einen erneuten Versuch, ohne Inhalte zu verwerfen.

### Linux: Start und gespeicherte Fenster

Unter **Einstellungen → Start** ist „Zuletzt geöffnete Fenster und Dokumente wiederherstellen“ standardmäßig eingeschaltet. Beim nächsten normalen Start erscheinen gespeicherte Dateien und Projektfenster mit ihrer Tab-Reihenfolge, dem aktiven Dateitab, Größe und Maximierung. Unter X11 kommen die Positionen zurück; Fenster außerhalb der aktuellen Bildschirme werden wieder sichtbar platziert. Unter Wayland bestimmt der Desktop ihre Position.

Fastra lädt den aktuellen Plattenstand. Ungesicherte Änderungen, unbenannte Dokumente und erzeugte Vergleiche werden hier nicht gespeichert. Fenster ohne gespeicherte Dateien und fehlende Quellen entfallen. Die freiwillige Sitzungssicherung für ungesicherte Entwürfe bleibt davon getrennt. Eigene Eingaben, neue Tabs und Datei- oder Projektwechsel haben Vorrang vor einer noch laufenden Wiederherstellung. Öffnest du Fastra mit einer Datei, die beim Start bereits wiederhergestellt wird, zeigt Fastra den vorhandenen Tab. Weitere Dateien und gemeinsame Öffnungsaufträge mit einem Projektordner öffnen nach der Wiederherstellung in einem eigenen Fenster.

Ausschalten leert die gemerkte Fensterliste. Ein Fehler erscheint mit „Erneut versuchen“; vorhandene Daten bleiben erhalten. Kann Fastra den Startzustand beim Beenden nicht speichern, kannst du abbrechen, wiederholen oder ausdrücklich „Ohne Aktualisierung beenden“ wählen. Dann kann der nächste Start noch ältere Fenster und Pfade öffnen.

### Linux: Druckvorgaben

**Einstellungen → Drucken** enthält „Zeilennummern drucken“, „Kopf- und Fußzeile drucken“, „Syntaxfarben drucken“ und „Schriftgröße im Ausdruck“. Ab Werk sind die drei Optionen an und die Größe steht auf 10 pt; wählbar sind 6 bis 18 pt. Quelltext verwendet die gewählte Festbreitenschrift und den hellen Farbsatz seiner Sprache, auch bei dunkler Oberfläche. Zeilennummern sind rechtsbündig grau. Hex-Abzüge haben keine zusätzliche Nummernspalte und passen ihre Schrift nötigenfalls bis 6 pt auf das Papier an. Markdown und Rich übernehmen die Druckgröße. Bilder können Kopf-/Fußzeilen erhalten; PDF-Seiten erhalten keine zusätzliche Dekoration.

Die Checkboxen im nativen „Fastra“-Druckreiter ändern dieselben gespeicherten Vorgaben, auch nach „Abbrechen“. Bereits geöffnete Druckaufträge behalten ihre eigenen Dialogwerte. Papiergröße und Ausrichtung stehen im Druckdialog. Die Einstellungen werden lokal im Hintergrund gespeichert. Ein Fehler erhält die bisherige Datei und zeigt „Erneut versuchen“. Noch nicht geladene oder gespeicherte Vorgaben halten den Druck an. Text, Auswahl und Undo werden durch die Druckvorbereitung nicht geändert.

Bei Markdown-/Rich-PDFs können einzelne Schriftglyphen trotz richtiger Darstellung beim Kopieren andere Unicode-Zeichen liefern; belegt ist das bei griechischem Text. ASCII-Bindestriche zwischen Großbuchstaben bleiben durch den Druckstil erhalten. Falls kopierbarer PDF-Text entscheidend ist, ist **Quelltext drucken …** der hierfür geprüfte Weg. Die formatierte Ausgabe hat an dieser Stelle noch keine vollständige Mac-Parität.
