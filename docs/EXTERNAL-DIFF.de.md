# Fastra als externes Dateivergleichs-Werkzeug

**🌐 Sprache / Language:** [English](EXTERNAL-DIFF.md) · [Deutsch](EXTERNAL-DIFF.de.md)

Ab Fastra 1.119.0 liegt ein ausführbarer Helfer direkt im App-Bundle:

```sh
/Applications/Fastra.app/Contents/Helpers/fastra-diff \
  --read-only --focus-diff \
  --left-label "Original" --right-label "Geändert" -- \
  "/pfad/zur/linken datei.txt" "/pfad/zur/rechten datei.txt"
```

Für die Integration aus anderen Programmen startest du diese Datei direkt mit
einem Argument-Array; eine Shell ist nicht nötig. Entwicklungs-Bundles nutzen
denselben relativen Pfad `Contents/Helpers/fastra-diff`.

Um Befunde für ein festes Git-Paar aus Parent und Commit zu öffnen, verwende
das separate [Commit-Review-Paket](COMMIT-REVIEW.md) über `fastra-control`.

## Protokoll 1

Nach dem verpflichtenden Trenner `--` folgen genau zwei Dateipfade. Relative
Pfade beziehen sich auf das Arbeitsverzeichnis des Aufrufers. Leerzeichen,
Unicode und führende Bindestriche gelten nach `--` als normale Zeichen im
Dateinamen. Symbolische Links auf lesbare reguläre Dateien werden akzeptiert;
Verzeichnisse und Spezialdateien werden abgewiesen.

| Option | Bedeutung |
| --- | --- |
| `--left-label TEXT` | Sichtbarer Titel der linken Seite; Standard ist der Dateiname. |
| `--right-label TEXT` | Sichtbarer Titel der rechten Seite; Standard ist der Dateiname. |
| `--read-only` | Garantiert, dass Vergleichsaktionen keine der beiden Eingaben schreiben können. |
| `--focus-diff` | Macht das neue Vergleichsfenster aktiv, holt Fastra nach vorn und fokussiert den Vergleich. |

Jede Option darf höchstens einmal vorkommen. Labels verbrauchen das nächste
Argument unverändert als Text, auch wenn es mit `--` beginnt. Unbekannte
Optionen schlagen sichtbar fehl. Implizite Positionsoptionen, Merge-Modus,
Ausgabedateien oder ein Warten bis zum Schließen gibt es nicht. Anfragen dürfen
einschließlich JSON-Overhead höchstens 64 KiB groß sein.

Jeder Aufruf öffnet ein eigenes Vergleichsfenster mit Fastras bestehendem
Datei-Diff-Renderer. Externe Vergleiche in Protokoll 1 sind immer
schreibgeschützt, auch wenn `--read-only` weggelassen wird. Beide Eingaben
bleiben reine Vergleichsquellen und werden nie zu editierbaren Dokument-Tabs.
Speichern und Speichern unter sind in diesem Fenster deaktiviert; es gibt keine
Merge- oder Übernehmen-Aktion. Das Fenster zeigt ausdrücklich „Schreibgeschützter
Vergleich“ an.

Externe Vergleichsfenster haben keine Projektseitenleiste. Sie überschreiben
weder die normale Seitenleisten-Einstellung noch andere offene Fenster. Mit
`--focus-diff` erhält der Vergleich den Fokus; ohne die Option erscheint das
Fenster, ohne macOS um Aktivierung von Fastra zu bitten. Solche flüchtigen
Vergleiche werden bei der Sitzungswiederherstellung nicht restauriert. Das
Schließen eines Vergleichs beendet Fastra standardmäßig nicht.

Es gelten die normalen Grenzen des Textvergleichs: Binärdateien, sehr große
Dateien, nicht unterstützte Kodierungen und übermäßige Unterschiede zeigen eine
Erklärung im Fenster. Die Annahme eines Auftrags garantiert nicht, dass jede
lesbare Datei als Textdiff darstellbar ist. Sie friert Dateien auch nicht gegen
Änderungen anderer Programme ein; Fastra liest die Eingaben nach der Annahme
asynchron.

## Annahme und Fehler

Der Helfer spricht über einen benannten lokalen Mach-Port innerhalb der
aktuellen Benutzersitzung und öffnet keinen Netzwerk-Port. Der Endpunkt ist an
Bundle-ID und Benutzer-ID der App gebunden. Fehlt der Endpunkt, öffnet der
Helfer das enthaltende App-Bundle über macOS LaunchServices und wartet auf
Bereitschaft. Der Endpunkt wird erst nach der Sitzungswiederherstellung aktiv,
damit restaurierte Fenster einem angenommenen Vergleich den Fokus nicht wieder
entziehen. Dauert die Wiederherstellung länger als die Übergabefrist, endet der
Aufruf mit Code 6. Parallele Starts nutzen das normale Existing-Instance-Verhalten
von LaunchServices.

Jede Anfrage trägt eine UUID und eine absolute Frist. Wiederholungsversuche
innerhalb desselben Helfer-Aufrufs verwenden beide weiter. Fastra serialisiert
die Annahme und öffnet je Request-ID genau ein Fenster. Eine wiederholte ID mit
abweichendem Inhalt wird abgewiesen. Bestätigte IDs bleiben bis 60 Sekunden nach
Ablauf der Frist gespeichert; eine später erneut gesendete abgelaufene Anfrage
erzeugt kein zweites Fenster. Ein neuer Helfer-Aufruf ist eine neue Anfrage,
auch bei denselben beiden Dateien. Der private IPC-Umschlag ist keine
öffentliche Integrations-API; verwende immer den gebündelten Helfer.

Die gesamte Übergabefrist beträgt **10 Sekunden**. Exit 0 bestätigt, dass Fastra
die Anfrage angenommen und das Vergleichsfenster angelegt hat; Berechnung und
Zeichnen des Diffs können dabei noch laufen. Der Helfer wartet nicht auf das
Schließen des Fensters. Ein erfolgreicher Normalaufruf schreibt weder auf stdout
noch auf stderr.

| Exit | Bedeutung | Protokoll-Diagnose auf stderr (nach `fastra-diff: `) |
| --- | --- | --- |
| 0 | Angenommen oder erfolgreiche Capabilities-Abfrage | Keine |
| 2 | Ungültige Argumente oder zu große Anfrage | `Expected options followed by -- and exactly two file paths.` |
| 3 | Fehlende, unlesbare oder nicht reguläre Eingabe | `An input is missing, unreadable, or not a regular file.` |
| 4 | Nicht unterstützte Option oder Protokollversion | `Unsupported protocol option or version.` |
| 5 | Ungültiges App-Bundle oder fehlgeschlagener Start | `Fastra could not be started.` |
| 6 | Abgelehnte, nicht erreichbare oder abgelaufene IPC-Übergabe | `Fastra rejected the request or did not confirm it before the deadline.` |

Jeder fehlgeschlagene Normalaufruf schreibt genau eine englische
Protokoll-Diagnosezeile auf stderr und nichts auf stdout. Startet die App, stellt
aber keinen Endpunkt bereit, lautet der Rückgabewert 6. Geht die Bestätigung
nach der Annahme verloren, beweist ein Fehler nicht, dass kein Fenster geöffnet
wurde; Wiederholungen innerhalb desselben Helfer-Aufrufs sind idempotent, ein
neuer Helfer-Aufruf steht jedoch bewusst für einen weiteren Vergleich.

## Fähigkeiten abfragen

```sh
/Applications/Fastra.app/Contents/Helpers/fastra-diff --capabilities --json
```

Genau dieser Aufruf funktioniert ohne App-Start und ohne Fenster. Er schreibt
ein einzelnes JSON-Objekt mit abschließendem Zeilenumbruch:

```json
{"protocol":1,"fileDiff":true,"readOnly":true,"focusDiff":true,"labels":true,"existingInstanceIpc":true}
```

`protocol` versioniert den Aufrufvertrag unabhängig von Fastras Produktversion.
Aufrufer sollten Protokollversion und benötigte Fähigkeiten prüfen.

## Build und Prüfung

`app/build.sh` kompiliert den nativen Helfer und kopiert ihn nach
`Contents/Helpers`. `app/sign-bundle.sh` signiert ihn vor der äußeren App. Die
Portabilitätsprüfung testet Ausführbarkeit und Capabilities-Abfrage. Zum Finden
des umgebenden App-Bundles ist kein maschinenspezifischer Build-Pfad nötig.

Nach dem Build:

```sh
cd app
./test.sh
./selftest.sh externaldiff
./external-diff-test.sh
```

Der Selbsttest prüft den echten Helfer gegen die laufende App, gleichzeitige und
wiederholte Mach-Nachrichten, gerenderte Unterschiede, Labels, Command-Targeting
sowie unveränderte Eingabebytes und normale Fenster. Der Python-Runner nutzt
eine isolierte Bundle-Kopie unter `.build` mit eigener Bundle-ID und eigenen
Einstellungen. Er prüft echte LaunchServices-Kaltstarts (einen und vier
gleichzeitige Aufrufer), stille Annahme, Capabilities ohne startbare App, die
Codes 2–6 und ein Timeout bei fehlendem Endpunkt. Der Runner öffnet kurz
Testfenster und gehört in eine aktive Desktop-Sitzung; ein Test-Bundle wird nie
nach `/Applications` installiert.

## Linux

Linux ab 1.182.0 stellt dieselben Kommandozeilenoptionen, Exit-Codes und
Capabilities-JSON über `fastra-diff` bereit. Das Systempaket installiert
`/usr/bin/fastra-diff`; portable Archive und Benutzerinstallationen liefern
`bin/fastra-diff`. Der Helfer findet das benachbarte `libexec/fastra-linux` auch
in Installationspfaden mit Leer- oder Prozentzeichen. Die Capabilities-Abfrage
funktioniert ohne startbare App. Pfade und Labels müssen gültiges UTF-8 sein;
nicht darstellbare Argumente werden abgewiesen.

Linux nutzt den lokalen Unix-Sitzungs-D-Bus der bestehenden Anwendung statt
eines Mach-Ports. TCP und andere nicht-lokale Bus-Transporte werden abgewiesen.
Anfragen behalten 64-KiB-JSON-Limit, Zehn-Sekunden-Frist, strenge Feldmenge und
UUID-Identität; Groß-/Kleinschreibung erzeugt keine zweite UUID. Die
Bestätigung folgt auf das Erstellen des separaten schreibgeschützten Fensters.
Keine Eingabe wird zum editierbaren Dokument-Tab, Projekt oder Sitzungseintrag.
Dateilesen und Vergleich laufen in begrenzten Hintergrund-Workern. Binäre, nicht
unterstützte oder zu große Eingaben erhalten eine sichtbare Erklärung; Annahme
verspricht keine Darstellbarkeit. Ab Linux 1.243.16 verwendet der Helfer die
normalen Dateivergleichs-Grenzen von 32 MiB Text und 200.000 logischen Zeilen je
Seite; der vollständige Bericht darf bis zu 64 MiB umfassen. Der Vergleicher
begrenzt außerdem Rechenzeit und Speicher — insbesondere darf ein Abschnitt,
der beidseitig verglichen werden muss, höchstens 30.000 Zeilen ohne gemeinsame
Zeilenanker enthalten. Stark unterschiedliche Eingaben können diese Grenzen auch
bei deutlich kleineren Dateien erreichen; das Fenster nennt den Grund und der
Vergleich lässt sich mit kleineren Ausschnitten erneut starten.

Ab Linux 1.214.0 nutzen externe Fenster denselben Vergleichs-Renderer wie
Dokumentvergleichs-Tabs: echte Quellzeilennummern, Intra-Zeilen-Hervorhebungen,
aufklappbare unveränderte Abschnitte, Unterschieds-Navigation, Positionsübersicht
und gemeinsames Scrollen. Kopieren lässt Zeilennummern, Falt-Steuerungen und
Ausrichtungslücken weg. Externe Fenster behalten Soft Wrap unabhängig von der
Dokument-Statusleiste. Sperrbanner und Quelltitel kennzeichnen den
schreibgeschützten Vergleich; Übernahme-Steuerungen und editierbare
Dokumentzuordnungen fehlen. Der Export speichert den vollständigen lokalisierten
Vergleichsbericht atomar. Sowohl ursprüngliche als auch aktuelle Quellpfade,
Symlink-Aliase und erfasste Dateiidentitäten sind dagegen geschützt, als
Berichtsausgabe gewählt zu werden — auch nach einem Umbenennen der Quelle.

Das Schließen des letzten Vergleichs lässt den angenommenen Dienst weiterlaufen.
„Fastra beenden“ im Fenstermenü nutzt die normalen appweiten
Schließentscheidungen einschließlich ungesicherter Editorfenster. Ein
Dienst-Kaltstart ohne angenommene Anfrage läuft nach elf Sekunden ab. Höchstens
vier Datei-Prüfer und vier Vergleichsleser laufen gleichzeitig; 64 offene
Vergleichsfenster und 4.096 gemerkte Request-IDs begrenzen die Ressourcen. Das
Schließen eines Fensters bricht Lesen, Vergleich und Berichtsvorbereitung ab und
gibt die Fensterkapazität frei; ein blockierter Leser hält seinen Worker-Slot
bis zum tatsächlichen Ende.

Nach `./build.sh` startet der passende native Vertragstest auf einem
Entwicklungssystem mit Python, `gdbus`, Xvfb, `xdotool`, ImageMagick und den
vorhandenen C-/GLib-Entwicklungswerkzeugen:

```sh
./linux/external-diff-test.sh /pfad/zu/debug /pfad/zu/neuem-testausgabeordner
```

Das Binary-Verzeichnis muss `fastra-linux` und `fastra-diff` enthalten. Der
Runner richtet ein eigenes Display, einen eigenen D-Bus, ein eigenes Profil und
synthetische Eingabedateien ein und greift nie auf den Benutzerdesktop zu. Private Xvfb-Prüfungen ersetzen keine
echte Compositor-Fokus-, IME- oder Barrierefreiheits-Abnahme.
