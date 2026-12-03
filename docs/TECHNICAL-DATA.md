# Fastra Technisches Datenblatt

**Release 1.243.13, Build 559 · Messdatum 2026-12-02**

Fastra ist ein lokaler, quelloffener Texteditor mit visueller Markdown-Bearbeitung, Git-Projekten, Dateivergleichen und einer vollständigen Vorschau vor Mehrdatei-Ersetzungen. Die folgenden Werte beschreiben konkrete Vorgänge in den veröffentlichten Paketen auf zwei unterschiedlichen Testsystemen.

## Plattformen und Pakete

| | macOS | Linux |
|---|---|---|
| Plattform | macOS 14+ auf Apple Silicon | x86-64, GTK ≥ 4.12, GtkSourceView ≥ 5.6 und WebKitGTK 6 ≥ 2.40 laut Paketmanifest |
| Oberfläche | Swift, SwiftUI/AppKit, CodeEditSourceEditor | Rust, GTK 4, GtkSourceView, WebKitGTK |
| Gemessenes Paket | DMG, **20.523.862 Byte** (19,57 MiB) | Portables tar.gz, **31.482.737 Byte** (30,02 MiB) |
| Messplattform | Apple Silicon, macOS 26.7.3 | Linux Mint 22.2, x86-64, Xvfb und Openbox |

Die Downloadgrößen beziehen sich auf die komprimierten Dateien. Beide SHA-256-Prüfsummen wurden gegen die Angaben des Herausgebers abgeglichen. Der Mac-Test lief aus dem schreibgeschützt eingehängten DMG, der Linux-Test aus dem temporär entpackten Archiv. [Release und Prüfsummen](https://github.com/DanielMuellerIR/fastra/releases/tag/v1.243.13) · [Swift-Paket](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/app/Package.swift) · [Linux-Paket](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/crates/fastra-linux/Cargo.toml)

## Messungen

Je Vorgang ein Aufwärmlauf und sieben gewertete Läufe. Alle Zeitangaben sind **Median / Maximum** in Millisekunden. Der Dateisystem-Cache wurde zwischen den Läufen nicht geleert. Beide Betriebssysteme verwendeten eigene Testprofile.

| Vorgang | Datenmenge und Messpunkte | Ergebnis |
|---|---|---:|
| Ordnersuche auf macOS | 4.096 Dateien, 16 MiB, 512 Regex-Treffer. In-App-Messung vom Start der Ordnersuche bis zur Rückgabe aller Treffer. Frischer Prozess je Lauf, keine Anzeige im Messpfad. | **483 / 502 ms** |
| Ordnersuche unter Linux | Derselbe Ordner und Regex. Vom Auslösen der Suche bis zur Anzeige „Matches (512)“ in der laufenden GTK-App. | **880 / 962 ms** |
| Ersetzungsvorschau unter Linux öffnen | Nach der Suche alle 512 Treffer ausgewählt. Vom Öffnen der Freigabeansicht bis der erste Nachher-Text die Ersetzung zeigte und der Übernahme-Knopf verfügbar war. | **307 / 315 ms** |
| Externer Dateivergleich auf macOS | Zwei Dateien mit je 2.400 Zeilen und 72.000 Byte. 29 geänderte Blöcke. Vom Aufruf des mitgelieferten Helfers bis zur Anzeige „Unterschied 1 von 29“ über die Bedienungshilfen. App lief bereits. | **199 / 207 ms** |
| Externer Dateivergleich unter Linux | Dasselbe Paar. Vom Helferaufruf bis der sichtbare Diff fertig aufgebaut und sein Export-Befehl aktiv war. App lief bereits. | **135 / 183 ms** |
| Markdown-Quelltext öffnen auf macOS | UTF-8-Dokument mit 12.231 Byte und 704 Zeilenumbrüchen. Vom Start des Öffnungsbefehls bis der vollständige Quelltext über die Bedienungshilfen im Editor vorlag. | **597 / 1.165 ms** |
| Markdown-Quelltext öffnen unter Linux | Dieselbe Eingabegröße. Vom Start des Öffnungsbefehls bis zum Quelltext mit geprüftem Anfang und Ende im GtkSourceView. | **763 / 1.647 ms** |
| JSON-Datei innerhalb eines macOS-Projekts öffnen | 25.753 Byte. In-App-Messung vom Öffnen bis der vollständige Inhalt im nativen Editor vorlag. | **178 / 206 ms** |

Die Ordnersuchzeiten messen unterschiedliche Endpunkte. Die Linux-Ersetzungsvorschau ist eine eigene Messung nach der Trefferliste und der Auswahl. Die Messung endet vor dem Schreiben. Der externe Dateivergleich ist eine eigene Funktion neben dem Git-Diff. Bei Markdown wurden Quelltextöffnung und Übergabe durch das Betriebssystem gemessen. Die Zeiten für das Rendern der Vorschau und für die Eingabebereitschaft des visuellen Schreibmodus bleiben offen. Bei der Markdown-Serie kamen in derselben App-Sitzung nacheinander weitere geöffnete Dokumente hinzu. Die Maxima zeigen, wie stark der beobachtete Öffnungspfad streut. Die Systeme unterscheiden sich bei CPU, Arbeitsspeicher und SSD. Wie viel davon die gemessenen Laufzeiten erklärt, wurde nicht getrennt untersucht. Zeitwerte gelten für das jeweilige Testsystem.

### Beobachtete Grenzen

- **Linux-Ordnersuche.** Mit dem vorgefundenen Soft-Limit von 1.024 offenen Dateideskriptoren brach Fastra die 4.096-Dateien-Suche ausdrücklich mit „Too many open files“ ab. Die angegebenen Linux-Suchzeiten stammen aus Wiederholungen mit einem auf 16.384 angehobenen Limit für den Testprozess. Die Systemvorgabe wurde dafür nicht geändert.
- **Externer Linux-Dateivergleich.** Ein erster Test mit je 10.000 Zeilen wurde sichtbar abgewiesen. Der Helfer setzt für diesen Pfad ein Limit von 5.000 Zeilen an. Der gemessene Fall mit je 2.400 Zeilen liegt darunter. [Linux-Implementierung](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/crates/fastra-linux/src/external_diff.rs#L356)

### Linux-Ordnersuche ab 1.243.15

Am 2026-12-02 lief das lokal gepackte tar.gz auf demselben Linux-Testsystem.
Je Datei 4.096 Byte, 128 Dateien je Unterordner, ein Regex-Treffer in jeder
achten Datei. Das Soft-Limit des Editors lag bei 1.024. Deskriptoren und RSS
wurden im Editorprozess etwa alle 5 ms aus `/proc` abgetastet. Je eine
Messung, Zeiten ab Enter im Suchfeld.

| Dateien | Sichtbarer Endpunkt | Zeit | Höchststand Deskriptoren / RSS |
|---:|---|---:|---:|
| 4.096 | 512 Treffer | 0,61 s | 31 / 473 MiB |
| 9.000 | 1.125 Treffer | 1,40 s | 31 / 478 MiB |
| 20.000 | Grenze von 10.000 geprüften Dateien erreicht | 1,13 s | 28 / 452 MiB |

Die ersten beiden Messungen umfassen beim Höchststand auch die anschließende
Bedienung der Freigabevorschau. Beim 4.096-Dateien-Lauf änderte Apply nur die
freigegebene Datei. Undo stellte alle Dateiprüfsummen wieder her. Ein neuer
Treffer in einer anfangs trefferlosen Datei nach der Vorschau sperrte Apply.
Der Vergleich aller 4.096 Prüfsummen bestätigte, dass dieser Apply-Versuch
keine Datei änderte. Die veröffentlichte 1.243.13 erreichte im selben
4.096-Dateien-Korpus mit Systemaufruf-Trace 1.024 offene Deskriptoren und
brach bei `openat` mit `EMFILE` ab.

### Linux-Ordnersuche ab 1.243.19

Im lokal gepackten Editor fand der Suchbereich **Ordner** alle 2.500 Treffer
in 20.000 Dateien à 4.096 Byte in 2,18 s ab Enter. Das Soft-Limit war 1.024.
Im Editorprozess wurden bis zur Freigabevorschau höchstens 21 offene
Deskriptoren und 429 MiB RSS gemessen, davon bis zur Trefferliste 405 MiB.
Apply änderte in 2,95 s genau eine freigegebene Datei. Undo stellte in 0,83 s
alle 20.000 Prüfsummen wieder her. Ein neuer Treffer in der zuletzt geprüften,
zuvor trefferlosen Datei sperrte Apply nach der Freigabevorschau. Der Vergleich
aller Prüfsummen bestätigte, dass Apply nichts schrieb. Der Lauf mit 20.001
Dateien meldete nach 3,02 s die Dateigrenze und ließ keine Teilfreigabe zu.

Für Dateien ohne Treffer hält Fastra die Identität, Metadaten und den
SHA-256-Hash der gelesenen Bytes. Vor dem Schreiben prüft es diese Grundlage
erneut. Die Grenzen für die gespeicherte Vorschau und die Anzahl der Treffer
gelten weiter. Der separat geladene Projektbaum erlaubt 4.000 Einträge.

### Linux-Projektsuche ab 1.243.32

Am 2026-12-02 war im Linux-Paket 1.243.31 der Bereich **Projekt** bei
5.000 Dateien in Unterordnern nicht wählbar. Im Paket 1.243.32 fand
derselbe Einstieg auf dem Linux-Testsystem alle 2.500 Treffer in 20.000 Dateien zu je
4.096 Byte in 2,09 s ab Enter. Bei einem Soft-Limit von 1.024 waren bis zur
vollständigen Freigabevorschau höchstens 18 Dateideskriptoren geöffnet,
der maximale RSS betrug 449 MiB. Apply änderte genau eine freigegebene
Datei. Undo stellte alle 20.000 Prüfsummen wieder her.

Bei 4.100 Dateien direkt in der Projektwurzel blieb die Baumansicht mit
Erklärung leer. **Projekt** fand 513 Treffer in 1,05 s, mit höchstens
22 Deskriptoren und 414 MiB RSS bis zur Vorschau. Die gezielte Freigabe
und Rücknahme bestanden auch hier. Nach Austausch der Projektwurzel
bei geöffneter Vorschau verweigerte Apply mit sichtbarer Erklärung. Die
4.100 Originaldateien und die gleichnamige Ersatzdatei blieben bytegleich.
Die separate Anzeigegrenze bleibt
bei 4.000 Einträgen. Der Dateifilter erfasst geladene Zweige.

Der Ordnersuch-Selbsttest aus dem gepackten Mac-Editor fand mit demselben
20.000-Dateien-Korpus ebenfalls 2.500 Treffer, in 2,48 s bei 233 MiB RSS
des Editorprozesses. Diese Messung endet nach der Suche und umfasst
keine Oberfläche oder Freigabevorschau.

### Gespeicherte Ordnersuchbereiche ab 1.243.38

Das getrennte macOS-App-Bundle und die getrennte Linux-Benutzerinstallation
speicherten dieselbe Auswahl aus zwei Ordnern. Nach dem Neustart zeigten beide
Pfade und Namen der Auswahl. Die Suche fand je einen Treffer und ließ einen
dritten Ordner mit demselben Suchwort aus. Nach vollständiger Vorschau und
Freigabe änderte die Ersetzung beide Zieltexte. Die gemeinsame Rücknahme
stellte beide Dateien bytegenau wieder her.

Ein Austausch eines Zielordners bei gleicher Datei unter demselben Pfad nach
der Vorschau verhinderte jede Änderung. Nach einem weiteren Neustart blieben
sowohl der fehlende als auch der ausgetauschte Ordner sichtbar. Jeder Zustand
einzeln sperrte die Suche und die Freigabe. Unter Linux gilt weiterhin die
bestehende Grenze von 64 gleichzeitig durchsuchbaren Ordnern.

### Frühere Trefferdateien als Suchbereich ab 1.243.40

Beide getrennten Pakete speicherten ohne geöffnetes Projekt zwei Trefferdateien
aus derselben Ordnersuche. Nach dem Neustart zeigten beide gespeicherten Pfade
und den ursprünglichen Suchtext. Eine weitere Datei in denselben Ordnern
und ein nach dem Speichern hinzugefügter Treffer gehörten nicht zur neuen
Trefferliste. Vollständige Vorschau und anschließende Freigabe erfassten nur
die gespeicherten Dateien. Ersetzung und gemeinsame Rücknahme wurden
bytegenau geprüft. Ein Verzeichnis am Pfad einer gespeicherten Datei sperrte
die Suche und Freigabe vor jeder Änderung.

Vom Start des Testpakets bis zur sichtbaren gespeicherten Auswahl vergingen
auf Apple Silicon 1,70 s und auf Linux x86-64 1,73 s. Je ein Messlauf
inklusive Öffnen des Suchfensters und Abfrage der Bedienungshilfen.

### 1.000 gespeicherte Trefferdateien ab 1.243.42

Beide getrennten Pakete speicherten ohne Projekt 1.000 UTF-8-Textdateien mit
je vier Zeilen aus derselben Ordnersuche. Nach dem Neustart zeigten sie
den Namen, den ursprünglichen Suchtext und die Dateiliste. Ein erst nach dem
Speichern hinzugefügter Treffer und eine anfangs trefferlose Datei blieben
von Vorschau, Ersetzung und Rücknahme ausgeschlossen. Alle 1.000 Ersetzungen
und die anschließende Rücknahme wurden anhand der vollständigen Dateibytes
geprüft. Auf dem Mac blockierten auch der gleichnamige Austausch der letzten
Datei nach der Vorschau und eine Suche mit 1.001 Treffern die Freigabe.
Alle Dateibytes blieben dabei unverändert.

| Paket | Gespeicherter Bereich sichtbar | Vorschau für 1.000 Treffer | Schreiben bestätigt | Rücknahme abgeschlossen |
| --- | ---: | ---: | ---: | ---: |
| macOS, Apple Silicon | 2,88 s | 1,61 s | 52,33 s | 207,85 s |
| Linux, x86-64 | 1,38 s | 0,42 s | 5,83 s | 3,47 s |

Je Zustand ein Messlauf mit lokalen Dateien einschließlich Abfrage der
Bedienungshilfen. Die Vorschauzeit beginnt nach der Auswahl aller Treffer.
Auf dem Mac konnte 1.243.41 alle 1.000 Treffer anzeigen, verweigerte aber
die Freigabevorschau an der Grenze von 500 Dateien. In einem ersten Lauf mit
erhöhter Grenze und unveränderter Speicherverwaltung lag der residente
Arbeitsspeicher des Editors nach der Rücknahme bei 6,69 GiB. Mit Freigabe der
temporären Objekte pro Dateischritt lag der höchste Stichprobenwert beim
Schreiben bei 443 MiB und bei der Rücknahme bei 458 MiB. Der Linux-Kernel
meldete für den gesamten Lauf einen Höchststand von 340 MiB. Die verfügbaren
Datei-, Text- und Zeilenbudgets gelten weiterhin. Auf dem Mac begrenzt die
Vorschau Ordner- und Projektsuchen auf 1.000 Trefferdateien.

### Dateigröße bei der Projektsuche

Am 2026-12-03 prüften beide 1.243.49-Pakete je ein Projekt mit einer
UTF-8-LF-Datei von genau 4.194.304 Byte und einer kleinen Datei ohne
Treffer. Beide fanden den einen Treffer, zeigten den vollständigen
Ersetzungsdiff und änderten die Trefferdatei nach Freigabe. Die
Rücknahme stellte alle ursprünglichen Bytes wieder her.

| Paket | Treffer sichtbar | Vorschau bedienbar | Schreiben bestätigt | Rücknahme abgeschlossen |
| --- | ---: | ---: | ---: | ---: |
| Apple Silicon | 0,40 s | 1,00 s | 0,66 s | 0,38 s |
| Linux x86-64 | 0,54 s | 1,94 s | 0,43 s | 0,38 s |

Ein zusätzliches LF am Dateiende ergab 4.194.305 Byte. Unter Linux
erschienen der Dateipfad und der Hinweis auf die überstiegene
Dateigröße nach 0,59 s. Die unvollständige Suche sperrte die
Freigabe. Auf dem Mac funktionierte dieselbe Datei bis zur Rücknahme
(0,38/0,98/0,68/0,38 s). Je Zustand ein Messlauf vom jeweiligen Klick
bis zum Ergebnis einschließlich Bedienungshilfen. Zum Messzeitpunkt
galten 4 MiB pro Datei unter Linux und 32 MiB auf dem Mac.

1.243.51 prüfte mit demselben Generator eine 8.388.608-Byte-Datei. Beide
Pakete fanden einen Treffer, zeigten vollständige Fassungen, schrieben
die freigegebene Ersetzung und stellten die Originalbytes wieder her.
Linux zeigte bei der Vorschau beide vollständigen Texte und meldete,
dass die Zeilenausrichtung ihr Rechenbudget überschritt. Der Prozess erreichte rund 574 MiB RSS
in den Testläufen.

| Paket | Treffer sichtbar | Vorschau bedienbar | Schreiben bestätigt | Rücknahme abgeschlossen |
| --- | ---: | ---: | ---: | ---: |
| Apple Silicon | 0,48 s | 1,42 s | 0,86 s | 0,47 s |
| Linux x86-64 | 0,54 s | 6,09 s | 0,87 s | 0,53 s |

Die Linux-Rücknahmezeit stammt aus einem separaten Lauf mit denselben
Daten. Nach einem Neustart öffnete der Eintrag unter **Dateitransaktionen**
dieselbe 8-MiB-Datei. Das Werkzeug zeigte den geänderten und den letzten
Bereich beider Fassungen als Hex-Seiten. Nach Bestätigung waren die
Originalbytes nach 0,45 s wiederhergestellt.

Bei 8.388.609 Byte zeigte Linux nach 0,49 s die Grenze von 8 MiB und den
betroffenen Pfad. Ein Treffer in einer weiteren kleinen Datei blieb
sichtbar, die Freigabe des unvollständigen Auftrags blieb gesperrt. Auf
Apple Silicon ließ sich die Auswahl mit denselben Daten vollständig
freigeben und zurücknehmen (0,53/1,52/0,91/0,47 s). Je Zustand ein Messlauf
einschließlich Bedienungshilfen. Gespeicherte Dateiaufträge und die
Textansicht der Wiederaufnahme bleiben auf 4 MiB je Datei begrenzt.

1.243.53 prüfte dieselbe 8.388.608-Byte-Datei und einen zweiten Treffer in
einer kleinen Datei. Die Ersetzung verlängerte jeden Treffer um ein Byte.
Linux meldete nach 0,09 s beim Öffnen der großen Vorschauseite Pfad und
8-MiB-Ausgabegrenze und sperrte **Freigegebene Änderungen anwenden**.
Wurde aus der bereits sichtbaren kleinen Vorschauseite die Übernahme
aufgerufen, zeigte derselbe Dialog nach 0,38 s den Grund und sperrte
erneutes Anwenden. Beide Dateien behielten in beiden Läufen ihre
ursprünglichen Bytes. Auf Apple Silicon
waren Treffer, Vorschau, Schreiben und Rücknahme nach 0,53/1,52/0,91/0,46 s
sichtbar. Beide Dateiinhalte stimmten nach Rücknahme bytegleich mit den
Originalen überein. Je Endpunkt ein Messlauf.

### Gemeinsames Suchvorschau-Budget ab 1.243.54

Jede UTF-8-LF-Datei hatte 8.388.608 Byte, 8.192 Zeilen, einen Suchtreffer
und eine eindeutige letzte Zeile. Die Ersetzung änderte die Bytezahl
nicht. Bei vier Dateien waren auf beiden Plattformen alle Freigaben
möglich. Nach Schreiben und Rücknahme stimmten die Dateibytes jeweils
mit der erwarteten Fassung überein.

| Dateien und sichtbarer Endpunkt | Apple Silicon | Linux x86-64 |
| --- | ---: | ---: |
| 4 · Treffer vollständig sichtbar | 1,26 s | 0,56 s |
| 4 · erste Dateivorschau bedienbar | 5,66 s | 6,93 s |
| 4 · Schreiben bestätigt | 2,55 s | 0,99 s |
| 4 · Rücknahme abgeschlossen | 0,62 s | 0,68 s |
| 5 · erste Vorschau bedienbar oder Größenmeldung | 5,70 s (Meldung) | 6,82 s (Vorschau) |
| 7 · erste Vorschau bedienbar oder Größenmeldung | 5,73 s (Meldung) | 6,99 s (Vorschau) |
| 8 · Meldung zum Vorschau-Budget | 5,70 s ab Freigabeprüfung | 0,80 s ab Suche |

Der Mac zeigte die 64-MiB-Grenze für die angezeigten Vorher- und
Nachher-Texte. Linux meldete bei acht Dateien 128 MiB für die gemeinsamen
Treffer- und Prüfdaten und sieben davor vollständig geprüfte Dateien.
Auf dem Mac blieb **Anwenden** gesperrt. Linux zeigte keine Teilliste.
Die abgewiesenen Vorgänge veränderten keine Datei.

Unter Linux dauerte das Öffnen und Prüfen aller vier Vorschauseiten
23,34 s, bei sieben Seiten 35,92 s. Die vollständigen Vorher- und
Nachher-Texte waren je Datei anhand von Länge und letzter Zeile geprüft.
Im Sieben-Dateien-Lauf folgten Schreiben und Rücknahme nach 1,48 und
1,07 s, der Höchststand lag bei rund 708 MiB RSS. Je Zustand ein
Messlauf einschließlich Bedienungshilfen. Die Zahlen beschreiben den
Testkorpus. Quelltext, Kodierung und Treffer verändern den Bedarf.

#### Vergleich und Seitenaufbau mit 1.243.59

Erneuter Lauf mit derselben Suche und denselben 8-MiB-Dateien.
Interne Zeiten stammen aus temporären Messpunkten in Build 605.
Der sichtbare Ablauf wurde im regulären Suchfenster geprüft.

| Paket und Umfang | Vergleich | Vollständiger Seitenaufbau und sichtbare Prüfung |
| --- | ---: | --- |
| Apple Silicon · 4 Dateien | 0,71 s gesamt | Erste Seite nach 2,20 s ab Freigabeprüfung. Drei weitere Seiten je 0,99–1,07 s ab Auswahl. |
| Linux x86-64 · 4 Dateien | 0,96 s gesamt | 14,99 s GTK-Aufbau, 20,72 s vom Aufruf bis zur Prüfung aller Seiten. |
| Linux x86-64 · 7 Dateien | 1,71 s gesamt | 26,30 s GTK-Aufbau, 34,55 s vom Aufruf bis zur Prüfung aller Seiten. |

Der Mac hält je Datei 8.193 Vergleichszeilen einschließlich der
abschließenden Leerzeile vor. Die Ansicht zeigt die Zeilen beim Scrollen
und klappt unveränderte Blöcke ein. Die Mac-Zeiten messen die sichtbare
Seite einschließlich Bedienungshilfen. Linux befüllt beide Textpuffer
abschnittsweise, bevor das Anwenden aktiv wird. Dort misst die Summe
je Seite den ersten bis letzten Installationsschritt. Ein zusätzlicher
Aufbau der ersten Seite bei der Freigabe ist nur in der sichtbaren
Gesamtzeit enthalten. In jeder Linux-Seite wurden für beide Fassungen
8.388.608 Zeichen und die eindeutige letzte Zeile geprüft. Schreiben und
Rücknahme ergaben jeweils die erwarteten Dateibytes. Der Mac-Lauf endete
mit dem Schließen der Vorschau und bytegleichen Originalen.

1.243.60/606 fasst unter Linux bis zu vier Einzelschritte des vollständigen
Vergleichsaufbaus in einem Takt zusammen. Nach dem Zeitbudget von 3 ms
setzt der nächste Takt die Arbeit fort. Im regulären Suchfenster dauerten
Aufruf und Prüfung aller Seiten beim selben Korpus 18,92 s für vier
und 31,69 s für sieben Dateien. Beide Fassungen jeder Seite enthielten
8.388.608 Zeichen und den richtigen eindeutigen Nachlauf. Schreiben und
Rücknahme ergaben jeweils die erwarteten Dateibytes. Je Umfang ein Lauf
mit Bedienungshilfen. Die Zahlen sind Zeiten der sichtbaren Prüfung.

#### Wiederverwendung des Textlayouts unter Linux mit 1.243.62

Bei vollständigen Textansichten ohne Zeilenzuordnung kann GTK das Layout
der zuletzt aufgebauten Seite weiterverwenden. Der Hintergrundvergleich
ermittelt für beide Fassungen ein bytegleiches Präfix und Suffix an
UTF-8-Grenzen. Der alte und der neue Ausschnitt dazwischen dürfen je
höchstens 64 KiB belegen. Im Hauptthread muss der Plan noch zum selben
Pufferstand und zu dessen Zeichenzahlen passen. Die Ansicht zeigt die
beiden aktualisierten Fassungen, bevor die Freigabe wieder bedienbar
wird. Für andere Fassungen baut GTK beide Texte vollständig in
Abschnitten auf. Der Cache hält das letzte vollständige Textpaar mit
höchstens 32 MiB Text zusätzlich zu den GTK-Puffern und dem jeweils
neu vorbereiteten Textpaar.

Für die Abnahme öffneten beide Linux-Builds denselben Korpus über die
reguläre Projektsuche. Je ASCII-Datei mit LF gab es einen Treffer für
`needle_size`, ersetzt durch `edited_size`. Den eindeutigen Nachlauf
`tail 000001` bis `tail 000007` enthielten beide Fassungen unverändert.
Auf demselben x86-64-System mit GTK 4.14.5, Openbox und Xvfb (1.450 × 900)
liefen die im selben Ubuntu-Builder mit Rust 1.99.1 gebauten Varianten
pro Umfang dreimal gepaart in wechselnder Reihenfolge und mit
frischen Profilen.

Temporäre Messpunkte erfassten Vergleich und Pufferinstallation. Die
Summe für »GTK« reicht je sichtbarer Seite vom ersten bis zum letzten
Schritt der Pufferinstallation. Spätere Layoutarbeit von GTK geht in
die sichtbaren Zeiten ein. Für »Vergleich« und »GTK« zählt jede
ausgewählte Seite einmal. Der zusätzliche Aufbau der ersten Seite
für die Freigabe fließt in die sichtbare Zeit ab **Alle** ein. Die
Zeit ab **Freigaben prüfen** beginnt mit dem Klick auf den bereits
bedienbaren Knopf. Die sichtbaren Zeiten enden mit der ersten
bedienbaren Seite beziehungsweise nach der Prüfung aller ausgewählten
Seiten über AT-SPI. Das Signal für eine bedienbare Seite ist der aktive
Knopf **Anwenden**.

| Dateien | Version/Build | Vergleich | GTK | Erste ab Prüfen | Alle Seiten ab Prüfen | Erste / alle Seiten ab »Alle« |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 4 | 1.243.61/607 | 0,95 s | 7,641 s | 3,25 s | 15,73 s | 10,75 / 23,18 s |
| 4 | 1.243.62/608 | 0,96 s | 0,007 s | 3,28 s | 5,75 s | 7,48 / 9,95 s |
| 7 | 1.243.61/607 | 1,70 s | 13,173 s | 3,31 s | 28,26 s | 10,94 / 35,89 s |
| 7 | 1.243.62/608 | 1,68 s | 0,012 s | 3,27 s | 8,07 s | 7,38 / 12,19 s |

Die Tabelle enthält Mediane. Bei vier Dateien lagen die Einzelwerte für
die sichtbare Prüfung aller Seiten zwischen 15,475 und 15,830 s in
Build 607 und zwischen 5,739 und 5,818 s in Build 608. Bei sieben
Dateien lagen sie zwischen 27,742 und 29,122 s sowie zwischen 8,049
und 8,104 s. Der zusätzliche GTK-Aufbau vor dem Öffnen des Fensters
dauerte im Median weiterhin rund 2,1 s. Bei stärkeren Abweichungen
bleibt der Aufwand des vollständigen Neuaufbaus.

In jedem Linux-Lauf wurden je Seite für beide Fassungen 8.388.608
Zeichen, der richtige Nachlauf und der Such- bzw. Ersatztext am
Treffer geprüft. Nach Anwenden und Rücknahme stimmten die Dateibytes
jeweils mit der erwarteten Fassung überein. Das Produktpaket ohne
Messpunkte bestand dieselben Prüfungen. Nach raschem Seitenwechsel
blieb **Anwenden** bis zur vollständigen Vorschau gesperrt. Eine danach
extern geänderte Datei löste die Meldung zur veralteten Trefferbasis
aus. Das Anwenden änderte in diesem Fall keine Datei. Zwei weitere
Prüfungen deckten den vollständigen Neuaufbau bei großflächig
abweichendem Text und die Erholung nach einer Größenmeldung in der
Ansicht mit Escape-Sequenzen ab.

Auf Apple Silicon öffnete Build 608 denselben Vier-Dateien-Korpus im
regulären Suchfenster. Beide Fassungen jeder Seite zeigten Zeile 8.192
mit richtigem Nachlauf und die abschließende Leerzeile. Anwenden und
Rücknahme ergaben jeweils die erwarteten Dateibytes. Portabilitäts-,
Such- und Lokalisierungsselbsttests des gepackten Bundles bestanden.

### Rücknahme vieler Dateiersetzungen ab 1.243.47

Die getrennten Pakete prüften dieselben lokalen Projekte mit 100, 500 und
1.000 UTF-8-Dateien. Je Datei gab es einen Treffer in vier Zeilen.
Vorschau, Freigabe und Rücknahme nutzten das normale Suchfenster.
Nach Freigabe und Rücknahme wurden alle Dateien byteweise verglichen.

| Dateien | Vorschau/Schreiben/Rücknahme auf Apple Silicon | Vorschau/Schreiben/Rücknahme unter Linux x86-64 |
| ---: | ---: | ---: |
| 100 | 0,57 / 3,97 / 3,08 s | 0,39 / 1,07 / 0,63 s |
| 500 | 0,80 / 21,67 / 16,22 s | 0,40 / 3,22 / 2,15 s |
| 1.000 | 1,10 / 52,13 / 42,30 s | 0,40 / 6,00 / 3,27 s |

Je Zustand ein Messlauf vom jeweiligen Klick bis zur bedienbaren Vorschau,
verfügbaren Rücknahme oder bestätigten Wiederherstellung. Version 1.243.46
brauchte für die Rücknahme auf Apple Silicon 4,11 / 44,90 / 150,75 s,
unter Linux x86-64 0,66 / 1,92 / 3,33 s. Bei 1.000 Dateien entfielen in einer
12-Sekunden-Stackprobe vor der Änderung 3.559 von 4.510 Stichproben des
Undo-Workers auf die wiederholte Abfrage der Workspace-Konflikte. Danach
nahm die Verarbeitung des Journals 2.292 von 4.111 Stichproben ein.
Der Vorabcheck löst Datei-Aliasse nur bei blockierten Tabs auf. Die
Prüfung der offenen Tabs und der zu tauschenden Dateien erfolgt weiterhin
vor jedem Dateitausch.

### Journalaufwand bei 1.000 Dateien ab 1.243.58

Zwei getrennte Messpakete mit instrumentiertem Journal benutzten dieselben
1.000 vierzeiligen UTF-8-Dateien und prüften die Bytes nach dem Ersetzen und
nach der Rücknahme. Unter macOS erfasst die Messung die JSON-Kodierung
sowie die dauerhafte Veröffentlichung des Journalstands einschließlich
Identitätsprüfungen. Unter Linux erfasst sie die beiden Journalphasen
während der Rücknahme. Die Bytezahl summiert den jeweils an den
Journalpfad übergebenen JSON-Inhalt.

| Paket und Darstellung | Journalstände bei Undo | Journalbytes gesamt | JSON-Kodierung | Journalpersistenz | Undo sichtbar abgeschlossen |
| --- | ---: | ---: | ---: | ---: | ---: |
| Apple Silicon, eingerückt | 1.000 | 1.516.690.500 | 10,71 s | 11,82 s | 39,74 s |
| Apple Silicon, kompakt | 1.000 | 1.141.656.500 | 9,94 s | 9,90 s | 37,86 s |
| Linux x86-64, kompakt | 2 | 2.229.331 | 0,006 s | 0,019 s | 4,75 s |

Die kompakte Mac-Darstellung verringerte die übergebenen Journalbytes
um 24,7 %. Die JSON-Felder und sortierten Schlüssel blieben gleich. Das
gepackte 1.243.58 öffnete nach Neustart eine eingerückte Mac-Sitzung aus
1.243.57, zeigte die zehn wiederherzustellenden Dateien und stellte sie
nach der Bestätigung in 1,61 s bytegleich wieder her. Je Vergleich ein
Messlauf. Dateianzahl und Prüfpunkte bleiben unverändert.

Die regulären 1.243.58-Pakete verarbeiteten dieselben 1.000 Dateien im
Suchfenster und stellten alle Dateien bytegleich wieder her. Vorschau,
Freigabe und Rücknahme dauerten auf Apple Silicon 1,11 / 51,17 / 39,52 s
und unter Linux x86-64 0,40 / 6,24 / 4,39 s. In einem zusätzlichen
Mac-Lauf mit parallelen nativen Tests dauerten dieselben Zustände
1,13 / 60,40 / 39,60 s.

### Unterbrochene Rücknahme und Journalstände ab 1.243.59

Am 2026-12-03 stoppte ein instrumentiertes macOS-Paket 1.243.58/604
nach bestätigtem atomarem Dateitausch und vor dem nächsten Journalwrite.
Beim Ersetzen trug das zweite Ziel schon die neuen Bytes, während der
festgeschriebene Journaleintrag noch `pending` war. Beim Rückgängigmachen
trug das zweite Ziel bereits die Originalbytes, während sein Eintrag noch
`applied` war. Nach dem harten Prozessabbruch blieb jeweils der Hash des
Manifestes gleich. Die regulär gestartete App ordnete die Pfade in der
Wiederherstellungsvorschau richtig zu. Nach bestätigter Rücknahme stimmten
beide Originale einschließlich BOM und CRLF sowie die beiden Kontrolldateien
bytegenau. Die Kontrollen behielten ihre Dateiidentität.

1.243.59/605 schreibt bei der Rücknahme nach bis zu 64 Dateitauschen einen
vollständigen Journalstand. Ein Fehler bei einem späteren Tausch sichert
den bis dahin bestätigten Teilstand. Die zugehörigen temporären Anker
werden erst nach erfolgreicher Veröffentlichung des Journalstands entfernt.
Im erneuten Abbruchtest waren drei von vier Originalen bereits vorhanden,
während alle vier Journaleinträge noch `applied` waren. Fastra zeigte nach
Neustart genau eine ausstehende Wiederherstellung. Die bestätigte Rücknahme
ersetzte ausschließlich diese Datei. Die übrigen fünf Dateiidentitäten und
alle ursprünglichen Bytes blieben erhalten.

Im regulären Suchfenster ersetzten beide Mac-Pakete dieselben 1.000
vierzeiligen UTF-8-Dateien und stellten anschließend alle Originale
bytegleich wieder her. Auch zwei unbeteiligte Kontrolldateien blieben gleich.
Die Zählung beobachtet den fertig veröffentlichten Journalpfad, summiert
seine Dateigrößen und misst zwischen erster und letzter beobachteter
Veröffentlichung. Je Paket ein Lauf.

| Paket | Journalstände bei Undo | Journalbytes gesamt | Erste bis letzte Veröffentlichung |
| --- | ---: | ---: | ---: |
| 1.243.58/604 | 1.000 | 1.173.654.500 | 40,64 s |
| 1.243.59/605 | 16 | 18.779.160 | 18,33 s |

Die Journalbytes sanken um 98,4 %. Beim Kandidaten war die
Wiederherstellungsschaltfläche 20,66 s nach dem Rücknahme-Klick wieder
bedienbar. Beim Ausgangslauf wurde der sichtbare Abschluss erst nach
52,33 s abgefragt. Für den älteren instrumentierten Ausgangslauf siehe die
[separate Messung](#journalaufwand-bei-1000-dateien-ab-124358).

### Große Projektwurzeln im Linux-Dateien-Tab ab 1.243.35

Am 2026-12-02 zeigte das Linux-Paket bei 20.000 direkten Einträgen die
ersten 250 in 1,87 s einschließlich App-Start. Das Prozesslimit lag
bei 1.024 Deskriptoren. Blättern und Dateifilter öffneten auch die
letzte Datei. Mit Strg+H wurden zusätzlich `.gitignore` und `.git`
sichtbar. Beide ließen sich öffnen. Die Suche aus einem Unterordner
fand weiterhin die Treffer in der Projektwurzel und im Unterordner.

Ein nach dem Öffnen ersetzter Unterordner zeigte einen Fehler und
keine neuen Einträge. Über den übergeordneten Ordner ließ sich die
Navigation wieder aufnehmen. Bei 20.001 sichtbaren Einträgen meldete
das Paket die Grenze. Es zeigte keine ungeprüfte Teilliste.
Das gepackte Mac-Pendant öffnete mit denselben Daten die letzte per Name
gefilterte Datei, `.gitignore` und die Datei im Unterordner.

### Große Unterordner im Linux-Dateien-Tab ab 1.243.36

Ein Projekt mit kleiner Wurzel und 20.000 direkten Einträgen in
`Sources` konnte diesen Ordner im Paket 1.243.35 nicht aufklappen.
1.243.36 zeigte nach dem Aufklappen die ersten 250 Einträge. Der
Dateifilter öffnete die letzte Datei. Der Pfeil zum übergeordneten
Ordner führte erst aus dem leeren Kindordner zurück nach `Sources`
und dann in den normalen Baum. Die Projektsuche fand aus der
Ordneransicht die zwei erwarteten Treffer in der Wurzel und in
`Sources`. Die gelesenen Dateien blieben bytegleich. Die Probe auf
Das Linux-Testsystem lief mit dem Deskriptorlimit 1.024.
Mit demselben Korpus öffnete das Mac-Paket die letzte gefilterte
Datei und fand über **Projekt** dieselben zwei Treffer.

### Externer Linux-Dateivergleich ab 1.243.16

Am 2026-12-02 zeigte der normale Linux-Dateivergleich aus 1.243.13 für
10.000 LF-Zeilen je Seite 121 Änderungsblöcke. Der gebündelte Helfer desselben
Releases wies die Eingabe mit seinem Zeilenlimit ab. Der verifizierte
macOS-Helfer aus 1.243.13 zeigte für die bytegleichen Dateien ebenfalls
121 Blöcke.

| Zeilen je Seite | Unterschiede | Lokales Linux-Paket 1.243.16 |
|---:|---|---|
| 10.000 | Jede 83. Zeile geändert | 121 Blöcke, Export nach 0,81 s verfügbar. Letzter Block bei Zeile 9961 erreichbar. Export gegen alle 121 erwarteten Zeilenpaare geprüft. |
| 50.000 | Jede 83. Zeile geändert | 603 Blöcke, Export nach 2,63 s verfügbar. |
| 20.000 | Jede Zeile geändert, keine gemeinsamen Zeilen | Ablehnung nach 0,17 s. Der ungeteilte Abschnitt überschreitet die Grenze von insgesamt 30.000 Zeilen ohne gemeinsame Anker. |
| 100.000 | Jede 83. Zeile geändert | Das Fenster ließ sich während der Berechnung schließen. Derselbe Prozess öffnete danach erneut den 10.000-Zeilen-Vergleich mit 121 Blöcken. |

Zeiten aus je einem Lauf ab Start des Helfers, App bereits geöffnet.
Die Vergleichsgrenzen stehen in [Externer Dateivergleich](EXTERNAL-DIFF.md#linux).

Im gepackten Mac-Editor 1.243.24 waren mit bytegleichen Eingaben 121
Blöcke nach 0,90 s und 603 Blöcke nach 1,13 s sichtbar. Der letzte Block
der kleineren Probe war über die Navigation erreichbar. Der Mac verlangte
beim disjunkten Paar ebenfalls eine Aufteilung, nach 0,28 s. Nach dem
Schließen des 100.000-Zeilen-Fensters gelang der erneute Vergleich im
selben Prozess. Die Messung traf unter Linux zusätzlich den laufenden
Vergleich vor dem Schließen.
Die native Mac-Ausgabe enthielt auf beiden Größen jedes erwartete alte und
neue Zeilenpaar (14.921 und 74.207 Byte). Ein abgebrochener Export ließ sich
wiederholen. Die Eingabedateien blieben bytegleich.


### Textsuche im Git-Verlauf ab Linux 1.243.17

Am 2026-12-02 fanden beide gepackten Editoren für `needle[4D]` genau die
Commits, die den Text einfügten oder entfernten. Eine Verschiebung in derselben
Datei und ein Treffer auf einem unverbundenen Branch blieben draußen. Ein
Klick auf den Einfüge-Commit zeigte auf dem Mac den Patch und auf Linux das
historische Dateipaar. Eine leere Suche und die Wiederholung der ursprünglichen
Suche ließen Arbeitsdateien, Index und Git-Refs unverändert.

### Umfang der Linux-Verlaufssuche ab 1.243.34

Am 2026-12-02 lieferte Git für den wörtlichen Suchtext 450 Treffer aus
2.251 Commits. Das vorherige Linux-Paket machte die ersten 200 erreichbar.
1.243.34 zeigte die drei Abschnitte 1–200, 201–400 und 401–450. Jede
angezeigte Commit-ID stimmte mit Git überein. Nach einem externen Commit
blieb die ursprüngliche Trefferliste gültig. Der älteste Treffer öffnete
das gebundene historische Dateipaar. Eine neue Suche fand 451 Treffer.
Die App veränderte Arbeitsdatei, Index und Refs in keinem der Läufe.
Das Mac-Paket erreichte den ältesten der 450 ursprünglichen Treffer
im normalen scrollbaren Tab.

Bei 2.001 Treffern aus 10.006 Commits zeigte das Linux-Paket zehn
Abschnitte und meldete weitere Treffer. Alle 2.000 erreichbaren IDs
wurden geprüft. Der Git-Graph bleibt auf 200 Commits begrenzt.
Die Zeit- und Ausgabebudgets gelten zusätzlich.

### Ausgabegrenze der Git-Verlaufssuche ab 1.243.39

Beide getrennten Pakete prüften dieselbe Git-Historie mit 3.103 Commits,
einer verfolgten Datei und zwei wörtlichen Suchtexten. Der erste Suchtext
ergab 2.003 passende Commits. Beide Oberflächen zeigten die ersten 2.000,
den Hinweis auf weitere Treffer und denselben neuesten Commit. Der zweite
Suchtext ergab 1.100 Commits mit langen Betreffzeilen. Die Ausgabe mit
vollständigen IDs umfasste 2.368.300 Byte. Beide Oberflächen meldeten das
2-MiB-Ausgabebudget und zeigten keine Trefferliste. Zuvor zeigte macOS die
große Liste und Linux über zwei Millionen Zeichen Teilausgabe in der Diagnose.

| Sichtbarer Endpunkt nach Suchbestätigung | Apple Silicon | Linux x86-64 |
| --- | ---: | ---: |
| Trefferliste und Hinweis auf 2.000 Treffer | 0,37 s | 1,05 s |
| Hinweis auf das 2-MiB-Ausgabebudget | 0,32 s | 0,84 s |

Je Zustand ein Messlauf, inklusive Abfrage der Bedienungshilfen. Das
Suchbudget umfasst außerdem 15 Sekunden und bis zu 64 KiB Git-Diagnosen.
Die beiden Fälle erreichten das Zeitbudget nicht. Graph und Objektvergleich
verwenden ihre eigenen Grenzen.

Die Zeitgrenze wurde am 2026-12-03 mit dem Mac- und Linux-Paket 1.243.42
am selben Repository mit 30.000 Commits erreicht. Jeder Commit wechselte
zwischen zwei Fassungen derselben Datei mit je 4 MiB. Der Suchtext kam in
keiner Fassung vor, deshalb konnte keine Ausgabekappung den Lauf vorzeitig
beenden. Der Abbruchhinweis erschien 15,39 s nach Bestätigung auf Apple
Silicon und 15,42 s nach dem Suchklick unter Linux x86-64. Je ein Lauf
einschließlich Bedienungshilfen. Es erschienen keine Teiltreffer.
HEAD, Index und Arbeitsdatei blieben unverändert.

### Git-Graph und historischer Dateivergleich ab 1.243.45

Im selben Repository mit 30.000 Commits zeigten die gepackten Editoren
1.243.43 genau die jüngsten 200 Commits. Vom Öffnen des Graphen bis zur
Liste vergingen 0,38 s auf Apple Silicon und 0,46 s unter Linux x86-64.

Mit 1.243.45 wurden drei historische Änderungen aus zwei kleinen
Repositorys geprüft. Jede Änderung betraf eine Zeile in einer Datei
mit 8.192 Zeilen. Der Mac zeigt den Git-Patch. Linux liest beide
Fassungen vollständig und berechnet daraus den Vergleich.

| Zustand nach dem Öffnen des Vergleichs | Apple Silicon | Linux x86-64 |
| --- | ---: | ---: |
| UTF-8-Fassungen mit je 1.048.576 Byte | Patch nach 0,34 s | Beide Fassungen nach 0,74 s |
| ASCII-Fassungen mit je 1.048.576 Byte | Patch nach 0,38 s | Rechengrenze erklärt nach 0,39 s |
| ASCII-Fassung mit 1.048.577 Byte | Patch nach 0,35 s | Größengrenze mit exakten Bytezahlen erklärt nach 0,39 s |

Je Zustand ein Messlauf einschließlich Bedienungshilfen. Linux zeigt
bei einem Abbruch keine Teilfassung. Die 1-MiB-Grenze gilt je
historischer Fassung. Der vollständige Textvergleich hat zusätzlich
ein Rechenbudget von fünf Millionen Schritten. Arbeitsdatei, Index und
HEAD blieben bei den Prüfungen unverändert.

### Externe Änderungen ab 1.243.21

Am 2026-12-02 erfassten beide gepackten Editoren drei gespeicherte Dateien
eines Git-Projekts. Im Ausgangsstand war bereits eine Änderung bereitgestellt,
eine weitere lag im Arbeitsbaum. Ein externes Programm änderte zwei getrennte
Stellen in der Markdown-Datei und eine in der 4D-Methode. Der Editor meldete
zwei geänderte Dateien, zeigte ihre drei Blöcke und bot für die unveränderte
dritte Datei keinen Diff an. Ein Abbruch der erneuten Dateiauswahl erhielt
den Ausgangsstand. Git-HEAD, Indexbytes und Arbeitsdateien blieben bei der
Prüfung unverändert.

Der Ausgangsstand gilt bis zum Projektwechsel oder Schließen des
Editorfensters. Bis zu acht gespeicherte Textdateien mit je 4 MiB lassen sich
in einem Durchgang prüfen.

Ab 1.243.22 öffneten beide gepackten Editoren aus dem zweiten Markdown-Block
exakt die geänderte Zeile. Nach einer Änderung der gespeicherten Datei
verweigerten beide den Sprung. Der neue Dateistand und der Git-Index blieben
erhalten.

### Texttreue der externen Änderungsprüfung ab 1.243.33

Am 2026-12-02 meldeten die vorherigen Pakete auf beiden Plattformen
zwar eine geänderte Datei, zeigten aber nur den gewöhnlichen Textblock.
Eine geänderte Unicode-Schreibweise und der Wechsel von LF zu CRLF
fehlten. 1.243.33 zeigte alle drei Blöcke des gleichen Korpus. Die
Navigation erreichte den letzten Block. Der native Export unter
macOS und Linux enthielt exakt die sechs erwarteten Vorher-/Nachher-Zeilen
einschließlich der Markierungen. Arbeitsdatei und Git-Index blieben
bytegleich. HEAD behielt dieselbe Commit-ID. Eine hinzugefügte UTF-8-BOM löste
auf beiden Plattformen eine sichtbare Erklärung aus.

Die Prüfdatei ist weiterhin auf 4 MiB begrenzt. Markierter Text ist auf
32 MiB je Spalte begrenzt. Der Textvergleich stellt Unterschiede in der
Dateikodierung bei gleichem dekodiertem Text als Hinweis dar.

### Selektive Git-Freigabe ab 1.243.31

Beide gepackten Editoren prüften dieselbe Datei mit zwei Werkzeugänderungen,
einer früher bereitgestellten Änderung und einer weiteren Arbeitsbaumänderung.
Der vollständige Diff des Zielindex zeigte nur den gewählten Block. Abbruch
und eine nach der Vorschau geänderte Arbeitsdatei ließen den Index bytegenau
erhalten. Die Freigabe änderte genau den gewählten Block, Arbeitsdateien und
HEAD blieben erhalten. Undo stellte auf dem Mac die vorherigen Indexeinträge
und auf Linux die ursprünglichen Indexbytes wieder her.

Eine bereits versionierte UTF-8-Datei mit LF darf pro Fassung 256 KiB und
8.192 logische Zeilen umfassen, der Index 32 MiB. Passt der Arbeitsstand vor
dem Werkzeuglauf bytegenau zum Index, wird der gewählte Bereich direkt
übernommen. Bei anderen Indexbytes muss derselbe Kontext in beiden Fassungen
eindeutig sein. Der Test mit zwei gleichen Ankern verweigerte die Freigabe.

### Zwei extern geprüfte Blöcke ab 1.243.37

Im getrennten macOS-App-Bundle und in einer getrennten Linux-Benutzerinstallation
öffnete die normale externe Änderungsprüfung denselben Git-Korpus. Die Datei
enthielt drei Werkzeugänderungen. Die gemeinsame Indexvorschau zeigte nur die
ausgewählte Einfügung und Löschung. Eine bereits bereitgestellte Änderung in
derselben Datei und eine weitere bereitgestellte Datei blieben erhalten.
Die Arbeitsdateien einschließlich des übersprungenen Blocks blieben bytegleich.
Die Vorschau verlangte eine Bestätigung. Nach dem Schließen des bestätigten
Dialogs ohne Freigabe und nach Änderung von Arbeitsdatei, Index oder Branch
blieb der Index bytegleich zum Stand unmittelbar vor dem Klick. Der Branch
wechselte für den Test bei unveränderter Commit-ID. Eine Rücknahme stellte
die vorherigen Indexeinträge wieder her, unter Linux auch die Indexbytes.

| Paket | Vorschau bedienbar | Bereitstellung bestätigt | Rücknahme bestätigt |
| --- | ---: | ---: | ---: |
| macOS, Apple Silicon | 1,23 s | 1,24 s | 0,86 s |
| Linux, x86-64 | 1,20 s | 0,94 s | 0,68 s |

Je Zustand ein Messlauf vom Auslösen bis zum sichtbaren Ergebnis. Die Zeiten
enthalten die Abfrage der Bedienungshilfen. Die Grenzen der Einzelfassungen und
des Index gelten für die folgende Erweiterung auf mehrere Dateien weiter.

### Zwei Dateien gemeinsam bereitstellen ab 1.243.41

Beide getrennten Pakete prüften zwei versionierte UTF-8-LF-Dateien mit je
72 Zeilen. Die gemeinsame Vorschau zeigte pro Datei genau einen ausgewählten
Block zwischen aktuellem und vorgesehenem Index. Der jeweils zweite
Werkzeugblock erschien dort nicht. Die Bestätigung wurde nach dem Öffnen
beider Dateiansichten verfügbar. Die Bereitstellung änderte beide Indexeinträge
gemeinsam. Frühere bereitgestellte Änderungen in beiden Dateien und in einer
dritten Datei blieben erhalten. Die Arbeitsdateien und HEAD blieben unverändert.

Schließen nach bestätigter Vorschau ließ den Index bytegleich. Ein Wechsel zu
einem anderen Branch mit demselben Commit, ein neuer Indexeintrag und der
gleichnamige Austausch der zweiten Datei bei identischen Dateibytes verhinderten
die Freigabe. Der Index war jeweils bytegleich zum Stand vor dem Klick. Eine
gemeinsame Rücknahme stellte auf dem Mac die vorherigen Indexeinträge wieder
her, unter Linux auch die vorherigen Indexbytes.

| Paket | Beide Dateiansichten geprüft | Bereitstellung bestätigt | Rücknahme bestätigt |
| --- | ---: | ---: | ---: |
| macOS, Apple Silicon | 2,35 s | 2,07 s | 1,15 s |
| Linux, x86-64 | 0,95 s | 0,44 s | 0,42 s |

Je Zustand ein Messlauf vom Auslösen bis zum sichtbaren Ergebnis. Die Zeiten
enthalten die Bedienungshilfen und für die Vorschau den Wechsel zur zweiten
Datei. Die Freigabe umfasst zwei Blöcke aus höchstens zwei Dateien mit den
oben genannten Grenzen pro Fassung und für den Index.

### Drei Git-Blöcke gemeinsam bereitstellen ab 1.243.48

Beide gepackten Editoren prüften dieselben UTF-8-LF-Dateien mit je 3.960
Zeilen im Ausgangsstand und rund 230 kB pro Fassung. Im ersten Fall wurden
zwei Blöcke aus der ersten Datei und einer aus der zweiten bereitgestellt,
im zweiten alle drei aus einer einzelnen Datei. Der vollständige Index-Diff
zeigte je Datei die ausgewählten Blöcke und eine gemeinsame Bestätigung.
Unbeteiligte Index- und Arbeitsänderungen blieben erhalten. Ein Undo
stellte alle vorherigen Indexeinträge wieder her, unter Linux auch die
vorherigen Indexbytes.

Mit zwei Vormerkungen aus zwei Dateien bleibt die Freigabe eines Blocks aus
einer dritten Datei gesperrt. Schließen nach Bestätigung sowie Änderungen
an Branch, Index oder Dateibelegung nach der Vorschau ließen die Indexbytes
in allen Prüffällen unverändert.

| Auswahl | Vorschau/Bereitstellung/Rücknahme auf Apple Silicon | Vorschau/Bereitstellung/Rücknahme unter Linux x86-64 |
| --- | ---: | ---: |
| Drei Blöcke aus zwei Dateien | 4,79 / 3,29 / 1,97 s | 1,71 / 0,45 / 0,42 s |
| Drei Blöcke aus einer Datei | 2,97 / 2,03 / 1,63 s | 0,91 / 0,34 / 0,33 s |

Je Zustand ein Messlauf vom Auslösen bis zum sichtbaren Ergebnis. Die
Vorschauzeit umfasst das Öffnen aller beteiligten Dateiansichten und die
Prüfung der Änderungsblöcke einschließlich Abfrage der Bedienungshilfen.

### Drei Git-Dateien gemeinsam bereitstellen ab 1.243.49

Im selben Testprojekt wurde aus jeder der drei Dateien ein Block gewählt.
Fastra zeigte die drei Dateireiter im vollständigen Diff zwischen
aktuellem und vorgesehenem Index. Die Bestätigung wurde nach dem Öffnen
des dritten Reiters bedienbar. Freigabe und Rücknahme erfassten alle drei
Indexeinträge. Unbeteiligte Index- und Arbeitsdateiänderungen blieben erhalten.
Unter Linux stellte die Rücknahme auch die exakten vorherigen Indexbytes
wieder her.

Schließen nach Bestätigung, ein Branchwechsel auf denselben Commit, ein
veränderter Index und der gleichnamige Austausch der dritten Arbeitsdatei
bei identischen Dateibytes sperrten die gemeinsame Freigabe.

| Paket | Alle drei Index-Diffs geprüft | Bereitstellung bestätigt | Rücknahme bestätigt |
| --- | ---: | ---: | ---: |
| Apple Silicon | 5,33 s | 3,24 s | 1,73 s |
| Linux x86-64 | 2,36 s | 0,69 s | 0,46 s |

Je Zustand ein Messlauf vom jeweiligen Klick bis zum sichtbaren Ergebnis
einschließlich Bedienungshilfen. Die Dateifassungen hatten rund 230 kB.
Die Grenze von 256 KiB und 8.192 logischen Zeilen je Fassung gilt weiterhin.

### Git-Freigabe an der Dateigrenze ab 1.243.52

Beide getrennten Pakete prüften dieselben drei UTF-8-LF-Dateien mit je
262.144 Byte und 4.096 Zeilen. Fastra stellte einen geprüften Block je Datei
gemeinsam bereit und nahm alle drei Indexeinträge gemeinsam zurück. Vorher
bereitgestellte Änderungen, unabhängige Arbeitsdateiänderungen und
unbeteiligte Dateien blieben erhalten.

Mit 262.145 Byte in der dritten Arbeits- oder Indexfassung nannte Fastra
den Pfad, die betroffene Fassung, ihre tatsächliche Größe und die
Obergrenze. Beide Pakete sperrten die gemeinsame Freigabe und ließen die
Index- und Arbeitsdateibytes unverändert.

| Sichtbarer Zustand ab Bedienaktion | Apple Silicon | Linux x86-64 |
| --- | ---: | ---: |
| Vollständige Indexvorschau aller drei Dateien | 5,50 s | 2,40 s |
| Bereitstellung bestätigt | 3,10 s | 0,46 s |
| Rücknahme bestätigt | 2,13 s | 0,43 s |
| Hinweis bei zu großer Arbeitsfassung | 0,46 s | 0,50 s |
| Hinweis bei zu großer Indexfassung | 2,66 s | 0,57 s |

Je Zustand ein Messlauf einschließlich Bedienungshilfen. Die
Zeilengrenze bleibt bei 8.192 logischen Zeilen je Fassung.

1.243.56 prüfte drei Fassungen mit je 262.144 Byte und exakt 8.192
logischen Zeilen. Ein abschließendes LF zählt mit der sichtbaren
Leerzeile. Beide Pakete stellten je Datei einen markierten Block gemeinsam
bereit und stellten die vorherigen Indexeinträge gemeinsam wieder her.
Bei gleicher Bytegröße und 8.193 logischen Zeilen in der dritten Arbeits-
oder Indexfassung benannte die Meldung Datei, Fassung, Zeilenzahl und
Grenze. Der gesamte Index und alle Arbeitsdateien blieben dabei unverändert.

| Sichtbarer Zustand ab Bedienaktion | Apple Silicon | Linux x86-64 |
| --- | ---: | ---: |
| Vollständige Indexvorschau aller drei Dateien | 5,10 s | 2,78 s |
| Bereitstellung bestätigt | 4,02 s | 0,44 s |
| Rücknahme bestätigt | 2,53 s | 0,44 s |
| Hinweis bei zu langer Arbeitsfassung | 3,35 s | 0,62 s |
| Hinweis bei zu langer Indexfassung | 3,30 s | 0,62 s |

Je Endpunkt ein Messlauf. Ein separater Abbruch nach der vollständigen
Vorschau ließ auf beiden Plattformen den Index bytegleich. Das Mac-Paket
ließ auch den Objektbestand unverändert. Das Linux-Paket hinterließ
fünf lose Git-Objekte aus der Vorbereitung des Index-Diffs.

### Git-Objektbestand bei der Freigabe ab 1.243.57

Beide Pakete öffneten denselben Git-Prüfauftrag im Testrepository.
Jede der drei Dateien hatte 262.144 Byte und 8.192 logische Zeilen.
Nach vollständiger Vorschau und Schließen blieben Index, Objektbestand
und Arbeitsdateien unverändert. Das galt auch beim gleichnamigen Austausch
der dritten Arbeitsdatei sowie nach einem Branch- oder Indexwechsel
zwischen Vorschau und Schreiben. Unabhängige Änderungen blieben erhalten.

| Paket | Vollständige Indexvorschau | Bereitstellung bestätigt | Rücknahme bestätigt |
| --- | ---: | ---: | ---: |
| Apple Silicon | 5,52 s | 3,33 s | 2,41 s |
| Linux x86-64 | 2,73 s | 0,47 s | 0,46 s |

Der bestätigte Vorgang fügte je Repository drei neue Blobs hinzu.
Die Rücknahme stellte die vorherigen Indexeinträge wieder her.
Die drei bestätigten Git-Objekte blieben für Git erhalten.
Je Endpunkt ein Messlauf einschließlich Bedienungshilfen. Ein zusätzlicher
Linux-Test nutzt einen verknüpften Worktree und prüft, dass dessen
gemeinsamer Objektbestand erst bei der Freigabe erweitert wird.

In einem zweiten Prüfprojekt hatte nur der markierte Block der dritten
Datei einen zweimal vorhandenen Kontext von je sieben LF-Zeilen. Der
Index enthielt außerdem unabhängige Änderungen. Beide Pakete verweigerten
alle drei markierten Blöcke mit einem Hinweis auf die mehrdeutige
Zuordnung. Index, Git-Objekte und Arbeitsdateien blieben unverändert.
Die Meldung war ab Aufruf der gemeinsamen Vorschau nach 3,30 s auf
Apple Silicon und nach 0,61 s unter Linux x86-64 sichtbar. Befand sich
der wiederholte Kontext nur in der separat bereitgestellten Indexfassung,
verweigerten beide Pakete ebenfalls den gesamten Vorgang. Index, Git-Objekte
und Arbeitsdateien blieben gleich. Bis zu dieser Meldung dauerte es 3,28 s
auf Apple Silicon und 0,63 s unter Linux x86-64.

### Vertauschte Reihenfolge bei der gemeinsamen Git-Freigabe

Am 2026-12-03 markierten beide Pakete 1.243.58/604 zwei Blöcke in einer
versionierten UTF-8-LF-Datei. Der externe Vergleich zeigte die Änderungen
zuerst in `ALPHA`, dann in `BRAVO`. Eine unabhängige Indexänderung tauschte
beide Bereiche mit jeweils eindeutigem Kontext und ergänzte eine Kopfzeile.
Der Arbeitsstand behielt seine ursprüngliche Reihenfolge. Die gemeinsame
Prüfung lehnte den Auftrag auf beiden Plattformen ab und meldete, dass sich
die ausgewählten Blöcke dem unveränderten Indextext nicht eindeutig
zuordnen lassen. Die prüfende Ansicht bot keine Schreibfreigabe. Indexdatei,
Indexblob und beide Arbeitsdateien blieben bytegleich.

### 4D-Einrückung ab 1.243.23

Am 2026-12-02 zeigten beide gepackten Editoren mit tool4d 21.2 (21.100611)
das vollständige Diff einer Methode mit 481 Zeilen und 160 Änderungsblöcken.
Linux zeigte die Vorschau nach 3,22 s. Die Übernahme betraf nur die
Einrückung im Puffer. Je ein Undo stellte den ursprünglichen Puffer
vollständig wieder her. Eine zwischenzeitlich gespeicherte Änderung
entwertete die Vorschau. Die gespeicherten Methoden blieben beim Formatieren
unverändert. Im gleichen Test wurde eine un-tokenisierte Methode mit sieben
Zeilen geprüft. Die Oberfläche nennt die Grenze von 1 MiB UTF-8 pro Methode.

### 4D-Codeformatierung ab 1.243.28

Beide gepackten Editoren prüften mit tool4d 21.2 (21.100611) dieselbe
tokenisierte Methode mit 481 und mit 1.921 Zeilen sowie eine un-tokenisierte
Methode mit sieben Zeilen. Unter Linux erschien die vollständige Vorschau
nach 3,47 s, 3,66 s beziehungsweise 3,26 s. Die geprüfte Übernahme änderte
auf beiden Plattformen auch Abstände bei Zuweisungen und Aufrufen.
Literale, Kommentare, Tokens und Dateibytes blieben erhalten. Ein Undo
stellte den Originalpuffer wieder her. Eine gespeicherte Fremdänderung
sperrte die Übernahme. Unter Linux wurde die Vorschau zudem abgebrochen
und neu erstellt.

Die Oberfläche und die Hilfe nennen 1 MiB UTF-8 je Methode und Vorschlag.
Die Zuordnung schützt SQL-Blöcke und mehrdeutige Abstände. Separate Tests
prüfen auch gemischte Zeilenenden, Exponenten und Interprozessvariablen.

Am 2026-12-03 formatierten beide 1.243.43-Pakete dieselbe CRLF-Klasse
mit 970 Zeilen und tool4d 21.2 (21.100653). Der vollständige Diff zeigte
drei Änderungsblöcke. Beide formatierte Editorpuffer waren bytegleich,
einschließlich Zeilenenden. Der SQL-Block, Leerzeichen in Literalen und
die Arbeitsdatei blieben erhalten. Ein Undo stellte den Ausgangspuffer
wieder her.

| Paket | Vorschau bedienbar | Formatierter Puffer sichtbar | Ausgangspuffer nach Undo |
| --- | ---: | ---: | ---: |
| macOS, Apple Silicon | 3,15 s | 0,77 s | 0,68 s |
| Linux, x86-64 | 2,79 s | 0,48 s | 0,29 s |

Beide 1.243.46-Pakete öffneten ein vollständiges Projekt und formatierten
mit derselben tool4d-Version auch die Start-Datenbankmethode
(`DatabaseMethods/onStartup.4dm`, 708 LF-Zeilen) und eine Formularmethode
(`Forms/Review/method.4dm`, 711 LF-Zeilen). Beide Vorschauen zeigten 280
bzw. einen Änderungsblock. Der formatierte Puffer war je Methode in beiden
Paketen bytegleich. SQL und Leerzeichen in Literalen blieben erhalten.
Ein Undo stellte den Ausgangspuffer wieder her. Die Dateien blieben
während des gesamten Ablaufs bytegleich.

| Methode und Paket | Vorschau bedienbar | Formatierter Puffer sichtbar | Ausgangspuffer nach Undo |
| --- | ---: | ---: | ---: |
| Datenbank, Apple Silicon | 3,83 s | 0,70 s | 0,67 s |
| Datenbank, Linux x86-64 | 2,93 s | 0,46 s | 0,28 s |
| Formular, Apple Silicon | 2,83 s | 0,66 s | 0,67 s |
| Formular, Linux x86-64 | 2,73 s | 0,45 s | 0,28 s |

Mit 1.243.53 prüften beide Pakete zusätzlich einen Tabellentrigger mit
713 LF-Zeilen unter `Triggers/table_1.4dm`. Das Projekt enthielt einen
Katalog mit der zugehörigen Tabelle 1 und einem Primärschlüssel. Die
Vorschau, der formatierte Puffer und das Undo waren nach
3,73/0,64/0,66 s auf Apple Silicon und 2,80/0,47/0,28 s unter Linux
x86-64 sichtbar. Beide Puffer waren nach der Übernahme bytegleich.
Der SQL-Block, Leerzeichen in Literalen, die Methode und der Katalog
blieben erhalten. Ein Undo stellte den Ausgangspuffer bytegleich wieder her.

1.243.55 ergänzte eine Formular-Objektmethode mit 711 LF-Zeilen. Die
Formulardefinition band die Methode über die Schaltfläche **Run Probe**
an `Forms/Review/ObjectMethods/RunProbe.4dm`. Vorschau, übernommener
Puffer und Rücknahme waren nach 3,60/0,64/0,66 s auf Apple Silicon und
2,77/0,47/0,28 s unter Linux x86-64 sichtbar. Beide Formatpuffer waren
bytegleich. SQL, Literalabstände und gespeicherte Dateien blieben
erhalten. Ein Undo stellte den ursprünglichen Puffer wieder her.
[4D-Objektmethoden](https://developer.4d.com/docs/FormObjects/propertiesAction#method)

1.243.57 prüfte die Methode eines Eingabeformulars der Tabelle 1 mit
711 LF-Zeilen. Der Katalog band das Formular `Input`. Die Formulardefinition
verwies auf `TableForms/1/Input/method.4dm`. Beide Pakete formatierten
den Puffer bytegleich und stellten ihn vollständig zurück. Vorschau,
Übernahme und Undo dauerten 3,60/0,65/0,66 s auf Apple Silicon und
2,75/0,47/0,28 s unter Linux x86-64. Katalog, Formulardefinition,
Methodendatei, SQL und Leerzeichen in Literalen blieben erhalten.
Das zusätzliche Verzeichnis `Review` im ersten synthetischen Testprojekt
lieferte unter Linux keine vollständige Formatter-Antwort. Die geprüfte
Formularstruktur entspricht dem direkten Eingabeordner des
[4D-Depot-Beispiels](https://github.com/4d-depot/HDI_ORDA_Events_Save_Drop/tree/HEAD/Project/Sources/TableForms/1/Input).

1.243.58 prüfte die Objektmethode `TableForms/1/Input/ObjectMethods/RunProbe.4dm`
im Eingabeformular, gebunden an eine Schaltfläche der Tabelle 1.
Bei derselben 711-Zeilen-Quelle waren Vorschau, Übernahme und Rücknahme
auf Apple Silicon nach 3,61/0,66/0,66 s und unter Linux x86-64 nach
2,76/0,45/0,28 s sichtbar. Beide Formatpuffer waren bytegleich, ebenso
der wiederhergestellte Puffer und die gespeicherten Projektdateien.
Unter Linux lieferten mitkopierte AppleDouble-Dateien zunächst keine
vollständige tool4d-Antwort. Die erneute Prüfung mit bytegleichen
Projektdateien ohne diese Begleitdateien war erfolgreich.

1.243.58 formatierte auch die Methode des Ausgabeformulars auf beiden
Plattformen mit tool4d 21.2 (21.100611). Im Katalog der Tabelle 1
(`ProbeRecords`) verweist `output_form` auf `Output`. Dessen
`form.4DForm` bindet `method.4dm` unter `TableForms/1/Output/` ein.
Beide Diff-Vorschauen zeigten die Einrückungs- und Abstandsänderungen.
Nach Übernahme stimmten die beiden Formatpuffer mit 11.475 Byte
überein. SQL und Leerzeichen in Literalen blieben erhalten. Undo im
Editor stellte beide Puffer auf die ursprünglichen 12.175 Byte und
711 LF-Zeilen zurück. Die gespeicherte Methode blieb bytegleich.

Je Zustand ein Messlauf vom Auslösen bis zum sichtbaren Ergebnis,
einschließlich Bedienungshilfen. Die Projektstruktur folgt der
[4D-Projektreferenz](https://developer.4d.com/docs/Project/architecture).

### Projektwahl in den Linux-4D-Werkzeugen ab 1.243.50

Im Linux-Paket 1.243.48 blieb nach dem Klick auf **Projektbaum …** das
Werkzeug über dem Projektbaum. Ein Ordnerdialog erschien nicht. 1.243.50
öffnete bei allein geöffneter Datenbankmethode den Ordnerdialog nach 0,59 s.
Ein Abbruch ließ Methode, Werkzeugfenster und Runtimepfad verfügbar.
Nach Bestätigung des korrekten Ordners erschien der Auswahlhinweis
nach 0,37 s. Der Puffer blieb bis zur anschließenden
Formatierung bytegleich.

Mit 1.243.50 formatierten beide Pakete dieselbe 708-zeilige
Datenbankmethode wie oben und erzeugten wieder bytegleiche Puffer. Ab
Auslösen vergingen auf Apple Silicon 3,80/0,70/0,67 s und unter Linux
x86-64 2,32/0,48/0,30 s bis Vorschau, übernommenem Puffer und Rücknahme.
Je Zustand ein Messlauf einschließlich Bedienungshilfen. Die Datei blieb
gespeichert im ursprünglichen Zustand.

### Textmakro im 4D-Projekt mit 1.243.58

Beide Pakete öffneten dieselbe LF-Methode und fanden das lokale
Macros-v2-XML der eingebundenen Projektkomponente. **Roadmap Probe**
fügte am Anfang der Methode eine Kommentarzeile mit dem eingesetzten
Methodennamen aus `<method_name/>` ein. Auf dem Mac erfolgte die
Übernahme direkt aus dem Menü **Makros**, unter Linux zeigte **4D-Makros**
zuvor Ausgangs- und Ergebnistext samt eingefügter Zeile. Die Übernahme
änderte den Puffer. Ein Undo stellte ihn auf beiden Plattformen
bytegleich wieder her. Die gespeicherte Methode blieb gleich.

Auf Apple Silicon dauerte es 0,67 s bis zur Einfügung und 0,64 s bis
zum Undo. Unter Linux x86-64 dauerte es 1,34 s bis zum Katalogeintrag,
0,39 s bis zur vollständigen Vorschau und 0,30/0,55 s bis zur Einfügung
bzw. zum Undo. Je Zustand ein Messlauf einschließlich Bedienungshilfen.

### Komplettieren-Makro im 4D-Projekt mit 1.243.58

Beide Pakete führten die Variante `komplettieren` aus derselben
Projektkomponente aus. Das MacroRun-Projekt, tool4d 21.2 (21.100611)
und die Eingabe waren identisch. Die vollständige sichtbare Vorschau
zeigte unter anderem die Ersetzung von `C_LONGINT` durch `var` und
behielt den zugewiesenen Wert. Nach Übernahme waren beide Puffer mit
195 Byte bytegleich. Undo im Editormenü stellte beide auf die
ursprünglichen 67 LF-Bytes zurück. Die gespeicherte Methode blieb
bytegleich.

### Unsichtbare Projektdateien ab 1.243.24

Am 2026-12-02 wechselten beide gepackten Editoren mit dem sichtbaren
Schalter und dem jeweiligen Tastenkürzel zwischen beiden Ansichten.
Der Filter fand zwei `.gitignore`-Dateien in unterschiedlichen Ordnern.
Im Baum ließen sich die `.gitignore` an der Wurzel und eine Testdatei
in `.git` öffnen. Alle Prüfsummen blieben unverändert. Unter Linux
zählen eingeblendete Einträge zur bestehenden Baumgrenze von 4.000.

Mit 4.300 losen Objekten in einem echten Testrepository überschritt der
vollständige Linux-Baum die Grenze. In 1.243.26 verschwand beim Aktivieren
auch die `.gitignore` an der Wurzel. Ab 1.243.27 blieben die Wurzeleinträge
sichtbar. Fastra öffnete `.gitignore` sowie `.git/config` und lud
`.git/objects` beim Aufklappen. Die Dateiinhalte und der Git-Stand blieben
gleich. Der Filter deckt in diesem Modus die geladenen Ordner ab. Das
Eintragsbudget von 4.000 gilt auch für die gleichzeitig geöffneten Ordner.
Ein Ordner mit 4.001 direkten Einträgen wurde abgewiesen, während Wurzel und
benachbarte Dateien erreichbar blieben. Aus- und erneutes Einblenden gelang.
Auf dem Mac blieben bei demselben Objektkorpus die Wurzeleinträge erreichbar.
`.gitignore` und `.git/config` öffneten sich mit dem erwarteten Inhalt.

### 4D-Projektdiagnosen ab 1.243.25

Am 2026-12-02 meldeten beide gepackten Editoren mit tool4d 21.2 (21.100611)
dieselben zwei Fehler. Ein Aufruf einer im Projekt installierten und
freigegebenen Komponentenmethode blieb ohne Befund. Ein privater Aufruf
und eine fehlerhafte Zuweisung erschienen in zwei Dateigruppen.

| Gespeicherte Methoden | Mac | Linux |
|---:|---:|---:|
| 68 | 1,95 s | 2,93 s |
| 1.604 | 2,97 s | 2,94 s |

Die Zeit lief vom Start der Prüfung bis zur vollständigen Befundliste.
Abbruch und erneute Prüfung waren möglich. Der Quellsprung öffnete die
geprüfte fehlerhafte Methode. Nach einer Änderung der Zieldatei wurde der
Sprung abgewiesen. Mit 2.001 Methoden meldeten beide Pakete die Grenze
von 2.000 Quellen. Die Prüfung hinterließ keine Änderungen an den Testdateien.

1.243.61/607 prüfte ein Projekt unter dem macOS-Pfadalias `/tmp`.
Das Mac-Paket 1.243.60 brach noch vor dem Start der 4D-Abfrage ab,
wenn das Verzeichnislisting den Alias für die Projektdatei lieferte.
Der korrigierte Stand band die drei Methoden an den kanonischen
Projektpfad und sprang beim Befund in `PrivateCaller.4dm` auf Zeile 2,
Spalte 1. Bei direkt installierter Komponente meldeten beide Pakete nur
den privaten Aufruf. Mit derselben freigegebenen Komponente als
Nachbarprojekt, ausschließlich über `dependencies.json` deklariert,
meldeten beide zusätzlich den öffentlichen Aufruf. Ein direkter
LSP-Lauf mit tool4d 21.2 (21.100611) zeigte dasselbe Ergebnis bei
aktivierter und deaktivierter Abhängigkeitsoption. Die Auflösung über
diesen Weg ist weiterhin offen.

### Lokaler Markdown-Export ab 1.243.26

Am 2026-12-02 öffneten beide gepackten Editoren dieselbe Markdown-Datei mit
430 Byte, Tabelle, Weblink und lokalem PNG. In beiden Schreibmodi ließ sich
der Entwurf lokal ausgeben. Nach einer Eingabe im visuellen Schreibmodus
enthielt die Quelle genau das hinzugefügte Zeichen. Zwei HTML-Exporte dieses
Stands waren je Paket bytegleich (Mac 3.910 Byte, Linux 3.940 Byte). Rasterbild
und gespeicherte Quelle behielten ihre ursprünglichen Bytes. Der Abbruch im
Dateidialog legte keine Ausgabedatei an.

| Exportquelle und sichtbarer Endpunkt | Mac | Linux |
|---|---:|---:|
| 430 Byte bis zum Speicherdialog | 1,20 s | 1,17 s |
| 28.732 Byte bis zum Speicherdialog | 1,23 s | 1,08 s |

Das größere HTML enthielt auf beiden Plattformen alle 96 Tabellen, 96
eindeutige Überschriftenanker sowie Verweise innerhalb des Dokuments und
relative Verweise. Relative Ziele werden vom Exportort aus aufgelöst.
Die Grenzen liegen bei 4 MiB Quelle und 32 MiB fertigem HTML. Mathematik und
Diagramme bleiben in der statischen Ausgabe als Text beziehungsweise Code
erhalten. Der Linux-PDF-Druck bewahrte Text und Bild, lieferte aber keine
anklickbare PDF-Linkannotation. Auch ein eigenständiger WebKitGTK-2.52.6-
Drucktest mit sichtbaren HTTPS- und Abschnittslinks lieferte auf demselben
System keine Linkannotationen. Der lokale HTML-Export bewahrt die Ziele.

### Zeilenenden nach visueller Markdown-Formatierung ab 1.243.43

Beide getrennten Pakete änderten den letzten Absatz desselben 21.333 Byte
langen CRLF-Dokuments über **Überschrift 2** im Schreibmodus. Das Dokument
enthielt 96 Abschnitte mit Tabellen, Listen, Codeblöcken und einer gemeinsam
genutzten Linkdefinition. 1.243.42 fügte beim Speichern ein zweites CRLF
nach der Überschrift ein. 1.243.43 fügte ausschließlich die drei Bytes
`## ` vor dem Absatz ein. Die gespeicherten Dateien waren auf beiden
Plattformen bytegleich. Die Zeit ab dem Speichern-Befehl bis zum geprüften
Dateiinhalt betrug 0,60 s auf Apple Silicon und 0,09 s unter Linux x86-64.
Je ein Messlauf mit bereits geöffneter Ansicht. Ein Regressionstest prüft
auch LF, CR und einen Dateischluss ohne Zeilenumbruch sowie die Rücknahme.

Mit 1.243.46 wurde in beiden gepackten Editoren eine Aufzählung vor einer
Linkdefinition in demselben 10.514-Byte-LF-Dokument mit 96 Folgeabschnitten
nummeriert. 1.243.45 entfernte dabei eine vorhandene Leerzeile vor der
Definition. 1.243.46 änderte nur den Listenmarker von `+` zu `1.`. Beide
Dateien mit 10.515 Byte waren nach dem Speichern bytegleich.

| Endpunkt der Abnahme | Apple Silicon | Linux x86-64 |
| --- | ---: | ---: |
| Wechsel vom Schreibmodus bis zum vollständigen Quelltext | 0,34 s | 0,20 s |
| Speichern aus der Quellansicht bis zu den geprüften Dateibytes | 0,55 s | 0,18 s |

Je Zustand ein Messlauf. Der Regressionstest prüft LF, CRLF und CR sowie
die Rücknahme der Listenformatierung.

1.243.55 nummerierte in beiden Paketen einen einzelnen Unterpunkt neben
einer Tabelle in demselben 12.234-Byte-CRLF-Dokument mit 96 Folgeabschnitten.
Vor der Korrektur wechselten bei dieser Aktion zusätzlich drei Plusmarker
der äußeren und der verschachtelten Liste zu Minusmarkern. Danach änderte
sich nur der gewählte Marker von `+` zu `1.`. Die 12.235 gespeicherten
Bytes waren auf beiden Plattformen identisch. Tabelle, Linkdefinition,
Zeilenenden und übrige Quelle blieben erhalten.

| Endpunkt der Abnahme | Apple Silicon | Linux x86-64 |
| --- | ---: | ---: |
| Wechsel vom Schreibmodus bis zum vollständigen Quelltext | 0,45 s | 0,20 s |
| Speichern aus der Quellansicht bis zu den geprüften Dateibytes | 0,50 s | 0,03 s |

Je Endpunkt ein Messlauf mit Bedienungshilfen. Der gemeinsame Editor-Test
prüft auch, dass Undo die ursprüngliche Quelle wiederherstellt.

### Ausrücken einer nummerierten Markdown-Unterliste

Am 2026-12-03 rückten beide Pakete 1.243.58/604 denselben zweiten Eintrag
einer mit `7)` beginnenden Unterliste über Umschalt-Tab aus. Vor dem
Tastendruck war die Einfügemarke im Zieleintrag geprüft. Beide Pakete
zeigten den Eintrag danach auf der äußeren Ebene. In der gespeicherten
Quelle änderte sich zusätzlich `    7) Nested seven` zu `  7. Nested seven`.
Der Editor fügte zwei Leerzeilen zwischen den Einträgen ein. Tabelle,
Linkdefinition und Dateischluss blieben gleich. Aus 197 Bytes mit 16 CRLF
wurden auf beiden Plattformen bytegleich 194 Bytes mit 18 CRLF.

Mit 1.243.60/606 änderte sich bei derselben Probe auf beiden Plattformen
ausschließlich das Präfix des ausgerückten Eintrags. Der komplette
Quelltext hatte die erwarteten 192 Byte und 16 CRLF. Auf Apple Silicon
wurde der sichtbare Quellpuffer und unter Linux die gespeicherte Datei
geprüft. `    7) Nested seven`, Tabelle, Linkdefinition und Dateischluss
blieben bytegleich. Der gemeinsame Editor-Test deckt die Quellbytes und
Undo ab. Der quellentreue Pfad setzt einzeln zuordenbare Zeilen voraus.

### Linkziele im Markdown-PDF-Druck

Am 2026-12-03 druckten die beiden getrennten Pakete von 1.243.38 dieselbe
Markdown-Quelle mit zwei HTTPS-Zielen, einer Mailadresse und einem
Abschnittslink. Beide PDFs enthielten die sichtbaren Linktexte und den
letzten Absatz. Der normale PDF-Druck auf macOS hinterlegte drei korrekte
externe Linkziele. Der Abschnittslink zeigte auf `about:blank` statt auf
den Abschnitt. WebKitGTK 2.52.6 schrieb im regulären Linux-Druckdialog keine
Linkannotation. Der Fehler ist im [WebKit-Tracker](https://bugs.webkit.org/show_bug.cgi?id=302265)
offen.

Nach der letzten Bestätigung war das PDF auf Apple Silicon nach 1,15 s
lesbar, unter Linux x86-64 nach 0,32 s. Je ein Messlauf mit lokalem Ziel,
inklusive Bedienungshilfen und erster PDF-Prüfung. Das Mac-System druckte
auf Letter (eine Seite), das Linux-System auf A4 (zwei Seiten). Die Quelle
war bytegleich.

Ein erneuter Lauf mit dem Linux-Paket 1.243.58/604 und der vorhandenen
GNOME-50-Runtime prüfte dieselbe Quelldatei mit WebKitGTK 2.54.3 im
nativen Druckdialog. Die zwei A4-Seiten enthielten die vier Linktexte und
den letzten Absatz. Das PDF enthielt weiterhin keine Linkannotation und
kein PDF-Ziel für den Abschnitt. Der Backendstand wurde in der laufenden
Testinstanz geprüft.

Am 2026-12-03 war in der auf dem Testsystem verfügbaren GNOME-50-Runtime
weiterhin WebKitGTK 2.54.3 enthalten. WebKitGTK 2.54.4 war upstream
veröffentlicht. Der Fehler zu PDF-Linkannotationen war weiterhin offen.
[Release 2.54.4](https://webkitgtk.org/2026/12/02/webkitgtk2.54.4-released.html)
· [WebKit-Tracker](https://bugs.webkit.org/show_bug.cgi?id=302265)

### Lokales Commit-Review ab 1.243.29

Beide gepackten Editoren öffneten denselben echten Commit mit einer Datei,
342 Zeilen und zwei Befunden auf verschiedenen Seiten. Die erste Markierung
in Zeile 340 war sichtbar, sobald der Job `ready` meldete.

| Endpunkt | Mac | Linux |
|---|---:|---:|
| Steuerungsaufruf angenommen | 0,022 s | 0,033 s |
| Erster Befund sichtbar | 1,41 s | 0,72 s |
| Erster Befund sichtbar nach Prozessneustart und neuem Commit | 1,41 s | 0,75 s |

**Weiter** und **Zurück** führten zu den beiden gespeicherten Markierungen.
Nach einem weiteren Commit auf demselben Branch und einem Prozessneustart
ergab die Paketdatei dieselbe Position und dieselben Commit- und Blob-IDs.
Ein ungespeicherter normaler Puffer sowie Git-Index und Arbeitsdatei blieben
beim Review unverändert. Die Zeiten gelten für die jeweiligen Testgeräte.

Ein Vergleich mit 8.192 logischen Zeilen und 229.378 UTF-8-Bytes erreichte
die späte Markierung nach 2,90 s auf dem Mac und nach 0,91 s unter Linux.
8.193 Zeilen wurden auf beiden Systemen mit `reviewLimit` abgewiesen.
Der Abbruch eines laufenden Auftrags und die erneute Ansicht funktionierten.
Geprüft wurden Root, Umbenennung,
Löschung und Merge mit dem zweiten Parent. Fehlende Objekte, falsche
Prüfsummen, fremde Repository-Identität, falscher Parent und eine
Markierung innerhalb eines Zeichens führten zu den vorgesehenen Fehlern.
Der Test für Texttreue zeigte CRLF/LF und beide Unicode-Schreibweisen im Diff.
Das Mac-Release-Bundle wuchs gegenüber 1.243.28 um 244.719 Dateibytes (0,28 %).
[Aufruf, Schema und weitere Grenzen](COMMIT-REVIEW.md).

### Git-Dateien mit zwei Zuständen ab 1.243.30

Im Mac-Paket mit dem Stand von 1.243.29 fehlten bei `AM` und `AD` beide
offenen Zeilen in der flachen Liste. Mit Abschnitt und Git-Rohpfad als
Zeilenidentität zeigte 1.243.30 beide Pfade in beiden Abschnitten, auch
nach dem Wechsel Liste → Baum → Liste. Die Mehrfachauswahl mit gezieltem
Verwerfen bestand im separaten Fenstertest. Der gepackte Linux-Editor
zeigte dieselben Statuscodes in seiner Indexansicht. Index und Arbeitsdatei
behielten dort ihre Prüfsummen.

## Eigenschaften im Release

| Bereich | Unterstützter Ablauf und Voraussetzungen |
|---|---|
| Markdown | Formatierte Bearbeitung oder Quelltext mit lokaler Vorschau. Dokumentimport für die Formate, die das separat installierte Poor Man’s Text anbietet. |
| Projekte und Git | Lokale Projektordner, Datei- und Ordnervergleich sowie Git-Arbeit mit installiertem `git`. Beide Plattformen bieten die wörtliche Textsuche im Git-Verlauf über `git log -S`. Linux bietet eine Ansicht für Commits, Elternstände und Dateidiffs. |
| Mehrdatei-Ersetzung | Wörtliche Suche, `*` und `**`, reguläre Ausdrücke und Trefferfreigabe. Die vollständige Vorschau und der geprüfte Ausgangsstand bilden die Grundlage für das Schreiben. |
| 4D | Methoden- und Klassensprünge, Vervollständigung, Signaturhilfe und Strukturprüfungen. Vorhandene Macros-v2-Textmakros laufen im Editor. Unter Linux zeigen diese vor Übernahme einen Diff. Für zusätzliche Diagnosen ist lokales `tool4d` nötig. Vier unterstützte Komplettieren-Varianten brauchen zusätzlich ein kompatibles MacroRun-Projekt und zeigen ihr Ergebnis vor Übernahme im Diff. |
| Gespeicherte Code-Erklärungen | Ein vorbereitetes Paket enthält schreibgeschützte Quellstände und Navigationsschritte. Fastra prüft die Quellbytes anhand der hinterlegten Hashes. Die Wiedergabe läuft lokal und braucht keine KI. |
| Quellcode und Privatsphäre | MIT-Lizenz, lokale Dokumentverarbeitung, keine Telemetrie oder Konten. Git-Remote-Aktionen und Updateabrufe können sich mit den dafür vorgesehenen Quellen verbinden. |

[4D und tool4d](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/docs/tool4d.de.md) · [Linux-Makro-Runtime](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/docs/LINUX-4D-MACRO-RUNTIME.md) · [Code-Erklärungspakete](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/docs/LOCAL-CONTROL.md#gespeicherte-codefrage-ab-11290) · [Lizenz](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/LICENSE)

## Messfälle wiederholen

- **Suche.** 32 Unterordner mit je 128 ASCII-Dateien à 4.096 Byte. Jede achte Datei endet mit genau einer Zeile `FASTRA_BENCH_NEEDLE`. Alle übrigen Zeilen bestehen aus wiederholtem `alpha bravo charlie delta echo`. In beiden Apps denselben Ordner durchsuchen und den Regex `FASTR[A]_BENCH_NEEDLE` verwenden. Unter Linux war außerdem `FASTRA_BENCH_REVISED` im Ersetzfeld eingetragen. Auf dem Mac misst `-selftest searchperf` den Suchkern im Paket. [Parameter des Mac-Messlaufs](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/docs/SEARCH-PERFORMANCE.md#messmodus-verwenden)
- **Externer Diff.** Zeilen ab Index 0 mit `row 00000 value original line` und fortlaufender fünfstelliger Nummer erzeugen. Rechts in jeder 83. Zeile ab Index 0 `original` durch `revised!` ersetzen. Beide Dateien enden mit LF. Den gebündelten Helfer mit `--read-only`, eigenen Seitennamen und den zwei Dateipfaden aufrufen. [Aufruf des Diff-Helfers](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/docs/EXTERNAL-DIFF.md)
- **Markdown.** Ein Titel, 100 Abschnitte mit je einer Überschrift, einem Absatz mit Fettung und einem Ankerlink sowie zwei Listeneinträgen. Pro Lauf eine gleich große Kopie mit eigener Probezeile öffnen. Für die beobachtete Quelltextöffnung wurde der Quelltextmodus vorgewählt.
- **Projektdatei auf dem Mac.** `-selftest projectopenperf` liest aus dem Testprojekt `Project/Sources/folders.json`. Die Datei enthielt 250 gleich aufgebaute JSON-Einträge mit je zwei Methodennamen. Der Messpunkt verlangt den vollständigen Inhalt im CodeEdit-TextView. [Implementierung des Messpunkts](https://github.com/DanielMuellerIR/fastra/blob/v1.243.13/app/Sources/Fastra/SelfTestProjectPerformance.swift#L227)
