# Gespeichertes Commit-Review

Ein Review führt durch Befunde in einem fest gebundenen Git-Vergleich. Das
Paket kann ein Agent erstellen. Fastra lädt den Vergleich in einem eigenen
schreibgeschützten Fenster und zeigt die Befunde in der gespeicherten
Reihenfolge. Der Dateiauswahlschalter enthält alle Änderungen derselben
Parent→Commit-Basis. Die geprüfte alte oder neue Seite lässt sich über
**Zurück** und **Weiter** wiederfinden.

## Paket erstellen

Das folgende Beispiel nutzt ein Repository, dessen geprüfter Commit die Datei
`Dispatch policy.py` ändert. Das Beispiel liest die aktuelle Spitze nur beim
Erstellen des Pakets. Es trägt danach die vollständigen Objekt-IDs ein.

```sh
repository="/pfad/zum/checkout"
work="$(mktemp -d)"
commit="$(git -C "$repository" rev-parse --verify 'HEAD^{commit}')"
parent="$(git -C "$repository" rev-parse --verify "$commit^1")"

cat > "$work/findings.json" <<'JSON'
[
  {
    "path": "Dispatch policy.py",
    "side": "new",
    "needle": "🚀 no shared deadline",
    "title": "Frist für den zusätzlichen Versuch",
    "text": "Den zusätzlichen Versuch an die Gesamtfrist binden."
  },
  {
    "path": "Dispatch policy.py",
    "side": "old",
    "needle": "max(configured_timeout, 15)",
    "title": "Bisherige Untergrenze",
    "text": "Die alte Fassung wartete auch bei kürzerer Konfiguration mindestens 15 Sekunden."
  }
]
JSON

python3 tools/fastra-review-package.py \
  --repository "$repository" --commit "$commit" --parent "$parent" \
  --title "Dispatch prüfen" --findings "$work/findings.json" \
  --output "$work/review.json"
```

Der Text in `needle` muss auf der gewählten Seite genau einmal vorkommen.
Der Helfer berechnet daraus einen absoluten UTF-16-Bereich. Ein Root-Commit
erfordert `--parent empty`. Bei einem Merge den gewünschten Parent ausdrücklich
auflösen, etwa mit `git rev-parse "$commit^2"`. Bei einer Umbenennung bezeichnet
der Pfad auf der alten Seite den alten Namen und auf der neuen Seite den neuen
Namen. Bei einer Löschung liegt jeder Befund der gelöschten Datei auf `old`.

## Öffnen und Bereitschaft prüfen

In Fastra steht **Datei → Commit-Review öffnen…** auf macOS und
**Werkzeuge → Commit-Review öffnen …** unter Linux zur Verfügung. Derselbe
Pfad lässt sich von einem Agenten über den vorhandenen lokalen Steuerungsvertrag
öffnen. `FASTRA_CONTROL` zeigt auf den Helfer des gewünschten Pakets.

```sh
FASTRA_CONTROL=/Applications/Fastra.app/Contents/Helpers/fastra-control
# Bei Linux-Systeminstallation stattdessen /usr/bin/fastra-control verwenden.
# Im Linux-TAR-Paket liegt der Einstieg unter bin/fastra-control.

python3 - "$FASTRA_CONTROL" "$work/review.json" <<'PY'
import json
from pathlib import Path
import subprocess
import sys
import time
import uuid

helper, path = sys.argv[1:]
manifest_path = Path(path).resolve()
manifest = json.loads(manifest_path.read_bytes())

def request(operation, **fields):
    payload = dict(version=1, id=str(uuid.uuid4()), deadline=time.time()+9,
                   operation=operation, **fields)
    child = subprocess.run([helper, "--request", "-"],
                           input=json.dumps(payload).encode(),
                           capture_output=True, timeout=12)
    reply = json.loads(child.stdout)
    if child.returncode or reply.get("error"):
        raise SystemExit(reply.get("error") or "Local control failed")
    return reply

reply = request("commitReview", path=str(manifest_path))
job_id, runtime = reply["job"]["id"], reply["runtimeID"]
print("Auftrag angenommen", job_id)
deadline = time.monotonic() + 35
while time.monotonic() < deadline:
    job = request("status", jobID=job_id, runtimeID=runtime)["job"]
    if job["state"] in ("failed", "cancelled"):
        raise SystemExit(job.get("error", job["state"]))
    if job["state"] == "ready":
        first = manifest["findings"][0]
        source = manifest["files"][first["file"]][first["side"]]
        position = job["reviewPosition"]
        assert position["finding"] == 1
        assert position["commitOID"] == manifest["commitOID"]
        assert position.get("parentOID") == manifest["parentOID"]
        assert position["path"] == source["path"] and position["side"] == first["side"]
        assert position["blobOID"] == source["blobOID"] and job["sha256"] == source["sha256"]
        assert job["selection"] == dict(location=first["location"], length=first["length"])
        print("Erster Befund sichtbar", position["path"], position["side"])
        break
    time.sleep(0.15)
else:
    request("cancel", jobID=job_id, runtimeID=runtime)
    raise SystemExit("Keine bestätigte Bereitschaft")
PY
```

`accepted` bestätigt den Auftragsbeginn. `ready` bestätigt die geladene und
sichtbar positionierte erste Markierung im Vergleich. `reviewPosition` nennt
dann die vollständigen Commit- und Blob-IDs, Dateipfad, Seite und die
einsbasierte Befundnummer. Beim Root-Vergleich fehlt `parentOID` in der
Antwort. `selection` nennt den absoluten UTF-16-Bereich. Ein Job mit
`failed` enthält `error.code` und `error.message`. Das bestehende
`close` schließt mit der `sessionID` nur dieses Fenster.

Nach einem App-Neustart beginnt ein neuer `commitReview`-Aufruf mit derselben
Paketdatei wieder beim ersten Befund. Ein älterer Commit bleibt überprüfbar,
solange seine Objekte und die des gewählten Parents verfügbar sind. Der
Aufruf braucht keine externe Sitzung. Laufzeit-IDs gehören jeweils zur
laufenden App.

## Manifestschema 1

Das Manifest ist UTF-8-JSON. Die Felder in der Tabelle sind vollständig.
Nullable Felder stehen ausdrücklich als `null` im Manifest.

| Feld | Inhalt |
| --- | --- |
| `schemaVersion` | `1` |
| `title` | Sichtbarer Titel, höchstens 800 UTF-8-Bytes |
| `repository` | Objekt mit `workTree`, `gitDirectory`, `device`, `inode` und `objectFormat`. Die ersten beiden sind kanonische absolute Pfade zum Checkout und gemeinsamen Git-Verzeichnis. `device` und `inode` sind Dezimalstrings für dieses Git-Verzeichnis. |
| `commitOID` | Vollständige kleingeschriebene ID des zu prüfenden Commits |
| `parentOID` | Vollständige kleingeschriebene ID eines echten Parents oder `null` beim Root-Commit |
| `files` | Dateipaare mit `old` und `new`. Jede vorhandene Seite enthält `path`, `blobOID` und `sha256`. Eine fehlende Seite ist `null`. |
| `findings` | Geordnete Liste aus `file`, `side`, `title`, `text`, `location` und `length` |

`objectFormat` ist `sha1` mit 40 Hexzeichen oder `sha256` mit 64. `path`
bezeichnet einen relativen UTF-8-Pfad im jeweiligen Git-Baum. `sha256`
bindet die exakten Blobbytes einschließlich einer optionalen UTF-8-BOM.
Ein Befund verweist in `file` nullbasiert auf das Dateipaar. `side` ist
`old` oder `new`. Der Titel hat höchstens 800 UTF-8-Bytes und der Befundtext
höchstens 16.384. Der Text wird als Klartext angezeigt.

`location` und `length` zählen UTF-16-Einheiten ab null im dekodierten Text
ohne UTF-8-BOM. Der Anfang gehört zur Markierung, das Ende ist exklusiv.
Die Markierung ist mindestens eine Einheit lang und muss an ganzen Zeichen
beginnen und enden. Bei einem Bereich über mehrere Zeilen zeigt Fastra den
Beginn und zeichnet die Markierungen auf der gewählten Seite.

Fastra prüft das Manifest gegen den lokalen Checkout, den wirklichen Parent
und die Blob-IDs des Git-Vergleichs. Für jedes im Manifest gebundene Paar
werden beide vorhandenen Seiten vor der Ansicht gelesen und gehasht.
Normaler Fortschritt des Branches hat keinen Einfluss auf diese Bindung.
Ein Paket ist lokal an den Checkout gebunden. Ein Klon oder neu angelegtes
Git-Verzeichnis braucht ein neu gebundenes Paket.

### Grenzen und Fehler

- Manifest bis 64 KiB, bis zu zwölf Befunde, acht im Paket gebundene
  Dateipaare und 128 geänderte Dateien je Vergleich.
- Reguläre UTF-8-Blobs bis 256 KiB und 8.192 logische Zeilen pro Seite.
  Für die im Paket gebundenen Fassungen gilt zusätzlich ein Gesamtlimit
  von 2 MiB. Bei der Auswahl weiterer Dateien gelten die Einzelgrenzen.
  Die Zeilengrenze und die Rechen- und Anzeigegrenzen des nativen Diffs
  prüft Fastra beim Anzeigen des jeweiligen Dateipaars.
  Die Textansicht macht abweichende Zeilenenden und Unicode-Schreibweisen
  kenntlich. Umbenennungen stehen mit beiden Pfaden in der Dateiauswahl.
  Git-Dateimodi wie das Ausführungsbit stehen in der Git-Zusammenfassung
  (`git diff --summary`).
- Ein falscher Checkout meldet `reviewRepository`, ein falscher Parent
  `reviewParent`. Fehlende oder ungeeignete Quellen melden `reviewSource`.
  Abweichende geprüfte Bytes melden `stale`, unzulässige Textpositionen
  `invalidRange`, ein Paket außerhalb der Grenzen `reviewLimit`.
- Fehlende Objekte müssen bereits lokal verfügbar sein. Der Reviewpfad
  verwendet Git lesend und arbeitet außerhalb normaler Arbeitsfenster.

Der Vergleich belegt die Quellenbindung und die Position. Die Erklärung
ist der gespeicherte Befund des Autors. Sie wird beim Öffnen nicht neu
erzeugt.
