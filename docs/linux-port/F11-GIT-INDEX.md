# F11 – Git-Indexänderungen

## Abgleich mit macOS

Die bestehenden Verträge wurden in `GitActions.swift`, `GitChangesView.swift` und `GitRunner.swift` gelesen. Die Mac-App stellt ausgewählte Pfade in einem `git add` bereit, nimmt ausgewählte Indexeinträge zurück und committet mit normalem `git commit`. Editoraufrufe und unerwartete Authentifizierungsdialoge sind unterbunden; Prozessfehler behalten die tatsächliche Ausgabe. Diese CLI-Grenze bleibt erhalten.

Linux ergänzt „Stage / Unstage …“ im Git-Fenster. Die erste Ansicht bleibt lesend. Das getrennte Freigabefenster zeigt Repository, Branch, HEAD, Statusspalten und einzelne auswählbare Dateipfade. Es verwendet weder ein pauschales Add-All noch implizites Speichern ungesicherter Editorinhalte. Pfade bleiben unveränderte Bytefolgen bis zum Git-Argument; ihre Anzeige maskiert Zeilenumbrüche, Steuerzeichen und ungültiges UTF-8 ausdrücklich.

## Vorschau und Veröffentlichung

`Repository::prepare_index(IndexAction, &[RepoPath], Policy, &Cancellation)` erzeugt eine versiegelte `IndexPreview`. Git erhält einen eigenen temporären `GIT_INDEX_FILE`, übernimmt nur die ausdrücklich ausgewählten Pfade und erzeugt daraus den vollständigen Diff der Indexänderung, einschließlich Git-Binärpatches. Umbenennungen zeigen beide betroffenen Pfade. Neue Vorschauobjekte bleiben in einem temporären Objektspeicher. Git liest vorhandene Objekte weiterhin aus dem Repository. `write-tree` arbeitet auf einer separaten Kopie des privaten Index, damit dessen veröffentlichbare Bytes keine Verweise auf temporäre Baumobjekte übernehmen. Der tatsächliche Index und sämtliche Arbeitsdateien bleiben während der Vorbereitung unverändert.

Die Oberfläche zeigt die vollständige Dateiauswahl und den vollständigen scrollbaren Diff. Erst eine neue ausdrückliche Bestätigung aktiviert „Freigegebenen Index übernehmen“. Auswahl-, Repository-, Dokument-, Revisions- und Kontextwechsel verwerfen die Freigabe. Verspätete Worker-Ergebnisse können keine Freigabe für einen anderen Tab erzeugen. Git-Prozesse und Dateibeobachtungen laufen außerhalb von GtkMain.

`apply_index` verbraucht genau diese Vorschau. Es prüft Repositoryidentität, Branch/HEAD, Originalindex einschließlich Dateiidentität und Bytes sowie alle ausgewählten Arbeitsdateien. Es erstellt die reguläre Git-Sperre `index.lock` exklusiv; fremde Sperren bleiben erhalten. Git prüft unter der Sperre den vollständigen vorbereiteten Tree-Diff erneut. Fastra übernimmt nur die fehlenden, bereits normalisierten Blobs aus der Vorschau in den Objektspeicher des Repos und prüft ihre Objekt-IDs vor der Indexveröffentlichung. Die erzeugten Indexbytes bleiben undurchsichtig: Fastra implementiert kein Indexformat und keine Ref-Verwaltung.

Die Pfadbeobachtung öffnet Root und sämtliche Elternkomponenten über gehaltene `openat`-Deskriptoren mit `O_DIRECTORY | O_NOFOLLOW`. Identität, Modus, Größe und Zeitstempel der Verzeichnisvorfahren gehören zur gebundenen Beobachtung. Sie werden vor/nach Git und unmittelbar vor der Veröffentlichung erneut geprüft; ein zwischenzeitlicher Elternaustausch mit anschließender Wiederherstellung darf keine fremden Bytes zur gültigen Vorschau machen. Gemeinsame Verzeichnisdeskriptoren werden geteilt; Tiefe und offene Vorfahren sind begrenzt.

Nach dem Schreiben und Synchronisieren der eigenen Sperrdatei werden die Bindungen erneut geprüft. Erst dann ersetzt die eigene Datei den Index atomar innerhalb des bereits geöffneten Git-Verzeichnisses. Abbruch vor dieser Veröffentlichung verwirft die eigene Sperrdatei. Nach der atomaren Veröffentlichung kann ein Abbruch bereits übernommene Änderungen nicht zurücknehmen; die Oberfläche fordert deshalb zur Prüfung des aktuellen Git-Status auf. Ein Fehler beim abschließenden Verzeichnissync wird als „bereits übernommen, Dauerhaftigkeit unbestätigt“ gemeldet.

Unstage benutzt ausschließlich `restore --staged --source=<gebundene HEAD-OID>` am privaten Index. Vor dem ersten Commit entfernt `rm --cached` nur die gewählten Einträge aus diesem privaten Index. Arbeitsdateien werden in beiden Fällen erhalten. Es gibt keine Reset-, Checkout-, Branchwechsel- oder Netzwerkaktion.

## Bewusste Grenzen

- Für einen Commit das Fenster „Stage / Unstage“ schließen und in „Git · Lesen“
  dasselbe Repository wählen. „Commit erstellen …“ öffnet die eigene Vorschau
  des vollständigen Index. Der [Commit-Dialog](F11-GIT-COMMIT.md) verwendet
  Gits native Ref-Transaktion und prüft den bestätigten Commit vor der
  Veröffentlichung.
- Konfigurierte externe Clean-/Process-Filter und ausführbare `post-index-change`-Hooks werden für diesen Indexpfad ausdrücklich abgewiesen, bevor sie bei der Vorbereitung laufen könnten. Es gibt keine still abgeschalteten Ersatzpfade. Bereits vorhandene lesende APIs bleiben unverändert.
- Die Liste erlaubt höchstens 500 Statusänderungen, die Freigabe höchstens 128 Pfade einschließlich der beiden Seiten von Umbenennungen. Verzeichnisse werden nicht rekursiv bereitgestellt. Submodule, ungelöste Indexkonflikte, Spezialdateien und Pfade durch Symlink-Verzeichnisse benötigen das Git-CLI. Einzelne Symlinks selbst bleiben echte Git-Symlinks; ihr Ziel wird nicht als Dateiinhalte übernommen.
- Grenzen: 32 MiB je Datei und Index, 64 MiB ausgewählte Dateiinhalte insgesamt, 2 MiB vollständige Vorschauausgabe, 64 Pfadkomponenten und 256 gemeinsam gehaltene Verzeichnisvorfahren je Beobachtungsbasis. Überschreitungen sind Fehler; gekürzte Diffs lassen sich nicht freigeben. FIFOs werden vor dem Lesen abgewiesen; Dateideskriptoren folgen keinem letzten Symlink. Die enthaltenen Git-CLI-Prozesse behalten Zeitlimit und abbrechbare Prozessgruppen.
- Die Sperre koordiniert normale Git-Indexschreiber. Ein fremdes Programm, das Git-Sperren ignoriert oder während einer Veröffentlichung aggressiv Objektdateien entfernt, bietet keinen erweiterten Transaktionsvertrag. Fehlende Objekte und geänderte Bindungen werden bei der Vorprüfung abgewiesen.

## Prüfungen am 2026-11-05

Die Tests verwenden ausschließlich synthetische temporäre lokale Repositories. Kein echtes Arbeitsrepository wurde als Fixture geändert. Die bisherigen neun Lesetests bestehen weiter. Dazu kommen Tests für ausgewähltes Stage/Unstage, unveränderte Arbeitsbytes, Rohpfade und nicht-UTF-8-Repositorynamen, Binärdaten, Symlinks, Löschungen, Umbenennungen, Branch vor dem ersten Commit, Split-Index, getrennte Indizes verknüpfter Worktrees, Repositorytausch, veränderte Indizes, gleichen HEAD-OID auf anderem Branch, identische Bytes unter neuer Inode, fremde Sperren, Abbruch, Filter-/Hook-Abweisung, Ausgabegrenzen, entfernte Vorschauobjekte und FIFOs. Zwei deterministische Zusatzfälle tauschen ein Elternverzeichnis während des nativen `git add` bzw. nach der ersten Apply-Prüfung aus und zurück. Die Enddatei behält dabei Inode und Zeitstempel; die Ancestrybindung weist beide Fälle ab und erhält den echten Index.

Die echte GTK-Oberfläche wurde unter privatem Xvfb/D-Bus mit dem Ubuntu-24.04-Git geprüft. Der sichtbare Stage-/Unstage-Einstieg öffnet das Freigabefenster. Deutsch und Englisch, schmal/hell und breit/dunkel durchlaufen Stage, gezieltes Unstage, fehlende Erstfreigabe, verbrauchte Freigabe, gleiche Bytes unter neuer Inode, Tabwechsel während der Vorbereitung, verspätete Antworten und Auswahländerungen. Ein zusätzlicher echter Git-Diff mit 66.000 Zeichen in einer Quellzeile wird ohne freigebbare Vorschau und ohne Indexänderung abgewiesen. Die Arbeitsdateien bleiben bytegleich; nicht ausgewählte Indexeinträge bleiben erhalten. Aufnahmen aller betroffenen Zustände wurden visuell geprüft.

Build, Backendtests, Clippy für alle Targets und Release-Check laufen mit Rust 1.99.1. Die genauen letzten Ergebnisse und Quellidentitäten gehören zum Handoff. Ein später zusammengeführter Stand muss erneut geprüft werden.

Die neuen Abhängigkeiten sind nur die bereits im Workspace gepinnten `libc` und `tempfile`; die bestehenden Git-Lesesignaturen bleiben erhalten. Maßgeblich sind die nativen Verträge von [Git add](https://git-scm.com/docs/git-add), [Git restore](https://git-scm.com/docs/git-restore), [Git commit](https://git-scm.com/docs/git-commit) und [Git hooks](https://git-scm.com/docs/githooks).
