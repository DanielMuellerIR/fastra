# WYSIWYG: Leerblöcke, Formatgrenzen und Ausschnitt

Die gemeinsamen WebKit-Skripte behandeln semantisch leere Absätze mit geerbten
Fett-/Kursiv-/Textmarker-Wrappern wie leere Absätze. Return erzeugt dadurch keine
isolierten Formatzeichen. Vollständiges Löschen entfernt den Cursorabsatz und
verwaiste Leerraumblöcke aus dem Quelltext. Verdeckte Referenzdefinitionen sowie
unveränderte Blockbytes und Nachlaufzeilen bleiben erhalten. Undo stellt den
vorherigen Zustand wieder her; wiederholter Neuaufbau vervielfacht keine Blöcke.

Geschützte Leerzeichen erzwingen nicht mehr grundsätzlich Inline-HTML. Die
wirklichen CommonMark-Delimitergrenzen entscheiden: `**Bold&nbsp;**` ist möglich;
ein Fall wie `Before<strong>&nbsp;Bold&nbsp;</strong>after` behält das notwendige
HTML. Verschachtelte Fett-/Kursiv-/Textmarkerformate dürfen ebenfalls Markdown
bleiben. Das Kopierfragment trägt die sichtbare Textmarkerfarbe direkt als
Inline-Stil und entfernt interne Blockkennungen. Die native RTF-Übernahme auf
macOS ist zusätzlich mit der echten Zwischenablage geprüft.

Der Mac-Host merkt den tatsächlichen visuellen Ausschnitt pro Dokument und
Quellrevision. Scrollmeldungen und der synchronisierte Aktionssnapshot gehören
zur bestehenden WebKit-Sitzung. Der Wiederaufbau wartet begrenzt auf Layout;
eigene Eingaben entwerten eine ausstehende Wiederherstellung. Fremde Dokumente,
Fenster oder alte Revisionen dürfen den gespeicherten Ausschnitt nicht nutzen.

Beim Tabellen-Drag misst die ProseMirror-Bridge die Scrollgrenze anhand von
`clientHeight` und bestätigt Bewegung über die Änderung von `window.scrollY`.
Die [AppKit-Ereignisfolge](../../app/LESSONS-LEARNED.md#synthetische-appkit-drags-können-das-tastenbit-verlieren)
unterscheidet synthetische Drags von Bewegungen mit gedrückter Primärtaste.

## Nachweis und offene Zuordnung

`tools/linux-probes/wysiwyg-report/run.py` prüft zehn synthetische Fälle mit
echtem GTK/WebKit. Sie bestehen nach Integration; dieselben Fälle mit dem
ursprünglichen Skript scheitern siebenmal. Einfaches Fett-Kopieren ohne
zusätzliches Leerzeichen, unveränderte Blockbytes und der Schutz gegen fremde
Clipboard-Metadaten waren bereits korrekt. Ein historischer Bericht aus
Version 1.157.0 allein belegt daher weder einen behobenen einfachen
Fett-Kopierfehler noch einen vorhandenen Fehler zwischen mehreren Fenstern.

Vier native Linux-Rich-Läufe bestehen auf Deutsch/Englisch bei 760/1180 Pixeln,
hell/dunkel: Formatierung, Tabellen, Undo/Redo, NBSP/Unicode, BOM und geschützte
Blöcke, tatsächliche Speichersynchronisierung sowie verworfene alte Antworten.
Drei Rich-Units und Clippy mit `-D warnings` bestehen ebenfalls.

Der vollständige Mac-Build und 13 gezielte WebKit-Testgruppen bestehen,
einschließlich echter RTF-Zwischenablage, einfacher Fett-Kopie in einen zweiten
Editor, verschachtelter Formatierung, Textmarker, wiederholter Roundtrips sowie
Löschen/Undo und Ausschnittbindung. Eine echte alte Scrollmeldung wird nach
Quellwechsel über die native WebKit-Brücke zugestellt und verworfen. Die einfache
Fett-Kopie erzeugt dabei kein zusätzliches geschütztes Leerzeichen; der historische
Einzelfehler bleibt am aktuellen Stand nicht reproduziert.
Der sichtbare WYSIWYG-/Split-Wechsel in der regulären, notarisiert installierten
Mac-App bleibt als eigene Produktabnahme offen.
Die anschließende Linux-Clipboardformatierung, bearbeitbare Textmarker und
Ausschnittanbindung sind unter [Rich-Markdown](F15-RICH-EDITOR.md) beschrieben.
Native RTF-, Bild- und Dateipaketimporte verwenden die gesondert dokumentierten
[Pfade für Bilder und RTF](rich-assets.md) und die lokale
[PMT-Anbindung](F13-HOST.md). Die später ergänzten gemeinsamen Bildskripte
benötigen weiterhin ihre erneute Mac-Fensterabnahme.

## Tabellen, Zwischenablage und Speicherhinweise (2026-12-17)

Der gemeinsame Editor kopiert Textteile eines Listenabsatzes ohne Listenrahmen.
Ganze Listenabsätze behalten den Rahmen. Ein einzeln ausgewählter harter
Umbruch behält ebenfalls den Rahmen, weil ein freistehendes `<br>` als
geschützter HTML-Block eingelesen werden kann.

Auf beiden Plattformen bleiben die Tabellenwerkzeuge in der vorhandenen
Formatleiste. Die Linux-Leiste bietet Zeilen-, Spalten- und Ausrichtungsmenüs.
Der Mac hat zusätzlich einen Dialog für tabulatorgetrennte Daten mit eigener
Bestätigung. Linux hat dafür bisher keinen entsprechenden Dialog. Der
laufende Vergleich der Ansicht mit dem neu gerenderten Markdown und der
JSON-Diagnoseexport mit lokalen Warnzählern gehören zum Mac-Editor.
Linux zeigt seine bestehenden Bearbeitungshinweise über der Textfläche an.

Bei der Linux-Gegenprüfung scheiterten auch mit einem älteren Build zwei
Tests. In `rich-clipboard` fehlte bei der dokumentweiten Auswahl am Ende ein
geschützter HTML-Block im kopierten Markdown. Ob die Auswahl oder die
Übertragung dafür verantwortlich ist, bleibt zu klären. `rich-blank-lines`
fand die Speichern-Schaltfläche nicht und erreichte daher den Vergleich mit
dem wieder geöffneten Dokument nicht.
