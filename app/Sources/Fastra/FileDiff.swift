// FileDiff.swift
//
// UI-freier Zwei-Text-Zeilendiff. Verallgemeinert die
// Zeilen-Ausrichtung aus `ReplacePreview.buildSideBySide` zu einer
// eigenständigen, voll testbaren Komponente: zwei Strings + Optionen hinein,
// ausgerichtete Zeilenpaare (unchanged/changed/removed/added) mit
// Intraline-Bereichen plus eine Differenzen-Liste (Blöcke) heraus. Funktioniert
// komplett ohne Git — Basis ist der eigene, abbrechbare Myers-Diff in
// `MyersDiff.swift`, bei großen Eingaben mit Zeilenankern aus
// `PatienceDiff.swift` (derselbe Algorithmus wie Foundations
// `CollectionDifference`, das die Ersetzungs-Vorschau weiter nutzt). Ehrliche
// Grenzen statt stiller Kappung: zu große oder zu unterschiedliche Eingaben
// liefern eine verständliche `FileDiffLimitation`, die die Ansicht sichtbar
// erklärt — es wird nie ein unvollständiger Diff als vollständig angezeigt
// (Produktinvariante).

import Foundation

/// Vergleichsoptionen — BBEdit-Teilmenge aus „Find Differences"
/// (User Manual 16.0.1, S. 130–134). Voreinstellung: nichts ignorieren.
struct FileDiffOptions: Hashable, Sendable {
    /// Leerraum am Zeilenende ignorieren.
    var ignoreTrailingWhitespace = false
    /// Alle Leerraum-Unterschiede ignorieren (schließt das Zeilenende ein).
    var ignoreAllWhitespace = false
    /// Leerzeilen ignorieren: nur-Leerzeilen-Unterschiede sind kein Unterschied.
    var ignoreBlankLines = false
    /// Groß-/Kleinschreibung ignorieren.
    var ignoreCase = false

    /// `true`, wenn keine Option aktiv ist (Voreinstellung).
    var isDefault: Bool { self == FileDiffOptions() }

    /// Vergleichs-Schlüssel einer Zeile nach den aktiven Optionen. Angezeigt
    /// wird immer die Originalzeile — normalisiert wird nur der Vergleich.
    func normalizedKey(for line: String) -> String {
        var key = line
        if ignoreAllWhitespace {
            key = String(key.filter { !$0.isWhitespace })
        } else if ignoreTrailingWhitespace {
            while let last = key.last, last.isWhitespace { key.removeLast() }
        }
        if ignoreCase { key = key.lowercased() }
        return key
    }
}

/// Rolle einer Vergleichsseite — für verständliche Fehlermeldungen
/// („linke Datei …") ohne den Dateinamen ins Modell zu ziehen.
enum FileDiffSideRole: Hashable, Sendable {
    case left, right
}

/// Eine Vergleichsseite: entweder eine Datei auf der Platte (`url`) oder ein
/// bereits vorliegender Text (`text`, z. B. der ungespeicherte Editor-Inhalt
/// bei „Mit gespeicherter Fassung vergleichen"). Genau eines von beiden ist
/// gesetzt.
struct FileDiffSide: Hashable, Sendable {
    /// Anzeigename im Kopf der Diff-Ansicht (Dateiname bzw. Tab-Titel).
    let name: String
    /// Voller Pfad für den Tooltip; `nil` bei reinem Editor-Inhalt.
    let path: String?
    /// Zu ladende Datei; `nil`, wenn `text` den Inhalt bereits mitbringt.
    let url: URL?
    /// Bereits vorliegender Inhalt; `nil`, wenn aus `url` geladen wird.
    let text: String?
    let documentOrigin: FileDiffDocumentOrigin?

    init(name: String, path: String?, url: URL?, text: String?, documentOrigin: FileDiffDocumentOrigin? = nil) {
        self.name = name; self.path = path; self.url = url; self.text = text; self.documentOrigin = documentOrigin
    }

    /// Seite aus einer Datei auf der Platte.
    static func file(_ url: URL) -> FileDiffSide {
        FileDiffSide(name: url.lastPathComponent, path: url.path, url: url, text: nil)
    }

    /// Seite aus einem bereits vorliegenden Text (ungespeicherter Editor).
    static func text(_ text: String, name: String, path: String? = nil,
                     documentOrigin: FileDiffDocumentOrigin? = nil) -> FileDiffSide {
        FileDiffSide(name: name, path: path, url: nil, text: text, documentOrigin: documentOrigin)
    }

    /// Dokumente behalten ihre Identität auch nach Bearbeiten oder Speichern.
    /// Andere Quellen vergleichen Name, Pfad und Datei; Inhalt und Revision
    /// entwerten den Auftrag, erzeugen aber keinen weiteren Vergleichs-Tab.
    func matchesLogically(_ other: FileDiffSide) -> Bool {
        if documentOrigin != nil || other.documentOrigin != nil {
            guard let documentOrigin, let otherOrigin = other.documentOrigin else { return false }
            return documentOrigin.matchesLogically(otherOrigin)
        }
        return name == other.name && path == other.path && url == other.url
            && (text == nil) == (other.text == nil)
    }
}

/// Auftrag für einen Datei-Vergleichs-Tab. `id` unterscheidet Neuberechnungen
/// desselben Vergleichs; inhaltlich gleiche Aufträge erkennt `matches(_:)`.
struct FileDiffRequest: Hashable, Identifiable, Sendable {
    let id: UUID
    let left: FileDiffSide
    let right: FileDiffSide
    let options: FileDiffOptions
    let reviewedFile: ReviewedProjectFile?

    init(left: FileDiffSide, right: FileDiffSide, options: FileDiffOptions,
         reviewedFile: ReviewedProjectFile? = nil) {
        self.id = UUID()
        self.left = left
        self.right = right
        self.options = options
        self.reviewedFile = reviewedFile
    }

    /// Gleicher Vergleich (logische Quellen + Optionen), unabhängig von der
    /// `id` — Basis für „bestehenden Diff-Tab wiederverwenden statt stapeln".
    func matches(_ other: FileDiffRequest) -> Bool {
        left.matchesLogically(other.left) && right.matchesLogically(other.right)
            && options == other.options && (reviewedFile != nil) == (other.reviewedFile != nil)
    }
}

/// Fertig berechneter Inhalt eines Datei-Vergleichs-Tabs: entweder ein
/// Ergebnis oder eine erklärte Grenze (nie beides).
struct FileDiffDocument: Hashable, Sendable {
    let result: FileDiff.Result?
    let limitation: FileDiffLimitation?
    let leftSource: FileDiffSource?
    let rightSource: FileDiffSource?

    init(result: FileDiff.Result?, limitation: FileDiffLimitation?,
         leftSource: FileDiffSource? = nil, rightSource: FileDiffSource? = nil) {
        self.result = result; self.limitation = limitation
        self.leftSource = leftSource; self.rightSource = rightSource
    }

    static func success(_ result: FileDiff.Result,
                        leftSource: FileDiffSource? = nil, rightSource: FileDiffSource? = nil) -> FileDiffDocument {
        FileDiffDocument(result: result, limitation: nil, leftSource: leftSource, rightSource: rightSource)
    }
    static func failure(_ limitation: FileDiffLimitation) -> FileDiffDocument {
        FileDiffDocument(result: nil, limitation: limitation)
    }
}

/// Verständliche Grenzen und Fehler des Datei-Vergleichs (Muster
/// `GitDiffLimitation`). Die Ansicht formuliert daraus Nutzersprache
/// inklusive der betroffenen Dateinamen. `Error`-Konformität erlaubt die
/// Verwendung in `Swift.Result` beim Laden der Vergleichsseiten.
enum FileDiffLimitation: Hashable, Error {
    /// Datei konnte nicht gelesen werden (fehlt, keine Rechte, Kodierung).
    case unreadable(side: FileDiffSideRole)
    /// Binärdatei — ein Zeilendiff wäre irreführend.
    case binary(side: FileDiffSideRole)
    /// Datei über der App-Grenze für vollständiges Laden (32 MiB).
    case tooLarge(side: FileDiffSideRole)
    /// Mehr Zeilen als der Vergleich verarbeitet.
    case tooManyLines(side: FileDiffSideRole, limit: Int)
    /// Auch mit gemeinsamen Zeilenankern überschreiten die verbleibenden
    /// Unterschiedsbereiche das sichere Rechenbudget.
    case tooDifferent(limit: Int)
    case changedFileRepresentation
    case annotatedTextTooLarge
    /// Die Berechnung ist mit einem unerwarteten Fehler abgebrochen. Der
    /// Text ist die Systembeschreibung des Fehlers — besser als ein Tab, der
    /// für immer lädt.
    case failed(message: String)
}

enum FileDiff {

    // MARK: - Ergebnistypen

    enum RowKind: Hashable, Sendable {
        case unchanged, changed, removed, added
    }

    /// Eine ausgerichtete Anzeigezeile: links Vorher, rechts Nachher.
    /// `nil` auf einer Seite = dort existiert keine Gegenzeile.
    struct Row: Hashable, Identifiable, Sendable {
        /// Fortlaufender Index — stabile ForEach-Identität und Scroll-Ziel.
        let id: Int
        /// 1-basierte Zeilennummern (wie im Editor-Gutter).
        let beforeLine: Int?
        let afterLine: Int?
        let before: String?
        let after: String?
        let kind: RowKind
        /// Zeichen-Offsets des unterschiedlichen Mittelteils (nur `.changed`).
        let beforeHighlight: Range<Int>?
        let afterHighlight: Range<Int>?
        /// `true`, wenn die Zeile für die Intraline-Markierung zu lang war.
        let intralineWasLimited: Bool
        /// `true` = Leerzeile, die nur wegen „Leerzeilen ignorieren" kein
        /// Unterschied ist. Sie bleibt sichtbar (keine stille Auslassung),
        /// zählt aber nicht als Differenz.
        let isIgnoredBlank: Bool
    }

    enum BlockKind: Hashable, Sendable {
        /// Zeilen auf beiden Seiten verändert.
        case changed
        /// Zeilen existieren nur links (entfernt).
        case onlyLeft
        /// Zeilen existieren nur rechts (hinzugefügt).
        case onlyRight
    }

    /// Ein Eintrag der Differenzen-Liste: ein zusammenhängender Lauf
    /// veränderter Zeilen („Zeilen 12–14 geändert", „Zeile 30 nur links").
    struct Block: Hashable, Identifiable, Sendable {
        let id: Int
        /// Erste/letzte Zeile des Blocks im `rows`-Array (Scroll-Ziel und
        /// Hervorhebung des gewählten Blocks).
        let firstRowID: Int
        let lastRowID: Int
        let kind: BlockKind
        /// Betroffene 1-basierte Zeilennummern je Seite (`nil` = Seite leer).
        let beforeLines: ClosedRange<Int>?
        let afterLines: ClosedRange<Int>?
    }

    struct Result: Hashable, Sendable {
        let rows: [Row]
        let blocks: [Block]
        /// Zeilenanzahl beider Eingaben (für „N Zeilen identisch").
        let leftLineCount: Int
        let rightLineCount: Int
        /// Keine Blöcke = keine Unterschiede (unter den aktiven Optionen).
        var isIdentical: Bool { blocks.isEmpty }
    }

    /// Entweder ein vollständiges Ergebnis oder eine erklärte Grenze —
    /// nie ein stilles Teilergebnis.
    enum Outcome: Hashable {
        case result(Result)
        case limitation(FileDiffLimitation)
    }

    // MARK: - Grenzen

    /// Maximale Zeilenzahl je Seite. Schützt Speicher und Laufzeit; mehr
    /// Zeilen lehnt der Vergleich mit sichtbarer Erklärung ab.
    static let maximumLineCount = 200_000
    /// Budget je Myers-Bereich nach Abzug gemeinsamer Randzeilen. Große
    /// Vergleiche werden an eindeutigen gemeinsamen Zeilen aufgeteilt;
    /// auch ihre gesamte quadratische Arbeitsgrenze bleibt begrenzt.
    static let maximumDiffInputLines = 30_000

    // MARK: - Vergleich

    /// Vergleicht zwei Texte zeilenweise ohne Abbruchquelle — für Tests und
    /// Aufrufer, die ohnehin synchron auf das Ergebnis warten. Der
    /// Produktpfad nutzt die abbrechbare Fassung darunter.
    static func compare(left: String, right: String,
                        options: FileDiffOptions = FileDiffOptions()) -> Outcome {
        do {
            return try compare(left: left, right: right, options: options,
                               isCancelled: { false })
        } catch {
            // Der Kern wirft ausschließlich bei gemeldetem Abbruch — mit
            // einer Quelle, die nie `true` liefert, ist das unerreichbar.
            preconditionFailure("FileDiff.compare ohne Abbruchquelle darf nicht werfen: \(error)")
        }
    }

    /// Alle paar Zeilen einmal nachfragen, ob abgebrochen wurde: oft genug
    /// für eine Reaktion im Millisekundenbereich, selten genug, dass die
    /// Abfrage in Messungen nicht auffällt.
    static let cancellationCheckStride = 2_048

    /// Vergleicht zwei Texte zeilenweise. Reine Funktion ohne UI — die
    /// Berechnung gehört auf einen Hintergrund-Task (kann bei großen Dateien
    /// spürbar dauern), das Ergebnis zurück auf den Main-Thread.
    ///
    /// `isCancelled` wird in jeder Phase befragt: Zeilenzerlegung,
    /// Schlüsselbildung, Myers-Diff, Zeilen-Ausrichtung und Blockbildung.
    /// Meldet es `true`, wirft der Vergleich `CancellationError` — es gibt
    /// nie ein halbes Ergebnis, das eine Ansicht für vollständig halten
    /// könnte (Produktinvariante).
    static func compare(left: String, right: String,
                        options: FileDiffOptions = FileDiffOptions(),
                        isCancelled: () -> Bool) throws -> Outcome {
        func checkCancellation() throws {
            if isCancelled() { throw CancellationError() }
        }
        let leftLines: [String], rightLines: [String]
        do {
            leftLines = try logicalLines(in: left, side: .left, isCancelled: isCancelled)
            rightLines = try logicalLines(in: right, side: .right, isCancelled: isCancelled)
        } catch let limitation as FileDiffLimitation {
            return .limitation(limitation)
        }

        // Vergleichs-Schlüssel je Zeile (Optionen); Anzeige bleibt Original.
        let leftKeys = try mapCancellable(leftLines, isCancelled: isCancelled) {
            options.normalizedKey(for: $0)
        }
        let rightKeys = try mapCancellable(rightLines, isCancelled: isCancelled) {
            options.normalizedKey(for: $0)
        }
        let leftBlank = try mapCancellable(leftLines, isCancelled: isCancelled, isBlank)
        let rightBlank = try mapCancellable(rightLines, isCancelled: isCancelled, isBlank)

        // Bei „Leerzeilen ignorieren" nehmen Leerzeilen nicht am Diff teil —
        // sie werden später als ignorierte Zeilen wieder eingefügt.
        // `leftIndex[k]` = Original-Zeilenindex des k-ten Diff-Teilnehmers.
        var leftIndex: [Int] = []
        var rightIndex: [Int] = []
        if options.ignoreBlankLines {
            leftIndex = leftLines.indices.filter { !leftBlank[$0] }
            rightIndex = rightLines.indices.filter { !rightBlank[$0] }
        } else {
            leftIndex = Array(leftLines.indices)
            rightIndex = Array(rightLines.indices)
        }

        // Gleiche Schlüssel bekommen dieselbe Ganzzahl — der Myers-Diff
        // vergleicht dann Ganzzahlen statt Strings (deutlich schneller).
        var aliasByKey: [String: Int] = [:]
        func alias(_ key: String) -> Int {
            if let existing = aliasByKey[key] { return existing }
            let next = aliasByKey.count
            aliasByKey[key] = next
            return next
        }
        let leftAliases = try mapCancellable(leftIndex, isCancelled: isCancelled) {
            alias(leftKeys[$0])
        }
        let rightAliases = try mapCancellable(rightIndex, isCancelled: isCancelled) {
            alias(rightKeys[$0])
        }
        try checkCancellation()

        // Gemeinsamen Anfang und gemeinsames Ende abziehen — der teure Diff
        // läuft nur über den tatsächlich unterschiedlichen Mittelteil.
        var prefix = 0
        while prefix < min(leftAliases.count, rightAliases.count),
              leftAliases[prefix] == rightAliases[prefix] {
            prefix += 1
        }
        var suffix = 0
        while suffix < min(leftAliases.count, rightAliases.count) - prefix,
              leftAliases[leftAliases.count - 1 - suffix]
                == rightAliases[rightAliases.count - 1 - suffix] {
            suffix += 1
        }
        let leftMid = leftAliases[prefix..<(leftAliases.count - suffix)]
        let rightMid = rightAliases[prefix..<(rightAliases.count - suffix)]
        // Kleine Mittelteile behalten exakt den bisherigen Myers-Diff.
        // Große nutzen geordnete eindeutige Zeilen als Anker. Offsets bleiben
        // relativ zum Mittelteil; die Indizes führen zurück zu Originalzeilen.
        guard let changes = try PatienceDiff.changes(
            from: Array(leftMid), to: Array(rightMid),
            maximumInputLines: maximumDiffInputLines, isCancelled: isCancelled
        ) else {
            return .limitation(.tooDifferent(limit: maximumDiffInputLines))
        }
        var removedLeft = Set<Int>()    // Original-Zeilenindizes links
        var insertedRight = Set<Int>()  // Original-Zeilenindizes rechts
        removedLeft.reserveCapacity(changes.removedOffsets.count)
        insertedRight.reserveCapacity(changes.insertedOffsets.count)
        for offset in changes.removedOffsets {
            removedLeft.insert(leftIndex[prefix + offset])
        }
        for offset in changes.insertedOffsets {
            insertedRight.insert(rightIndex[prefix + offset])
        }
        try checkCancellation()

        let rows = try alignedRows(
            leftLines: leftLines, rightLines: rightLines,
            leftBlank: leftBlank, rightBlank: rightBlank,
            removedLeft: removedLeft, insertedRight: insertedRight,
            options: options, isCancelled: isCancelled
        )
        let blocks = try blocks(for: rows, isCancelled: isCancelled)
        return .result(Result(rows: rows, blocks: blocks,
                              leftLineCount: leftLines.count,
                              rightLineCount: rightLines.count))
    }

    /// `map` mit Abbruchprüfung alle `cancellationCheckStride` Elemente.
    private static func mapCancellable<T, U>(
        _ elements: [T], isCancelled: () -> Bool, _ transform: (T) -> U
    ) throws -> [U] {
        var result: [U] = []
        result.reserveCapacity(elements.count)
        for (index, element) in elements.enumerated() {
            if index % cancellationCheckStride == 0, isCancelled() {
                throw CancellationError()
            }
            result.append(transform(element))
        }
        return result
    }

    /// Leerzeile = leer oder nur Leerraum (Basis der Option
    /// „Leerzeilen ignorieren").
    static func isBlank(_ line: String) -> Bool {
        line.allSatisfy { $0.isWhitespace }
    }

    /// Zerlegt Text in logische Zeilen, ohne CRLF in zwei Trenner zu teilen.
    /// `NSString.getLineStart` versteht LF, CR, CRLF und die Unicode-
    /// Zeilentrenner. Ein abschließender Terminator erzeugt ausdrücklich eine
    /// letzte Leerzeile, damit dieser Dateiunterschied sichtbar bleibt.
    private static func logicalLines(in text: String, side: FileDiffSideRole,
                                     isCancelled: () -> Bool) throws -> [String] {
        let map = try FileDiffLineMap(text, side: side, isCancelled: isCancelled)
        let ns = text as NSString
        return try mapCancellable(map.lines, isCancelled: isCancelled) { ns.substring(with: $0.contentRange) }
    }

    // MARK: - Zeilen-Ausrichtung

    /// Baut aus den Diff-Mengen die ausgerichteten Anzeigezeilen. Gleicher
    /// Zwei-Zeiger-Lauf wie `ReplacePreview.buildSideBySide`, erweitert um
    /// ignorierte Leerzeilen und Intraline-Hervorhebung: aufeinanderfolgende
    /// entfernte und eingefügte Zeilen werden paarweise als `.changed`
    /// ausgerichtet, Überhänge bleiben `.removed`/`.added`.
    static func alignedRows(
        leftLines: [String], rightLines: [String],
        leftBlank: [Bool], rightBlank: [Bool],
        removedLeft: Set<Int>, insertedRight: Set<Int>,
        options: FileDiffOptions, isCancelled: () -> Bool
    ) throws -> [Row] {
        var rows: [Row] = []
        var i = 0
        var j = 0
        let leftCount = leftLines.count
        let rightCount = rightLines.count
        // Jede Runde der Schleife erzeugt mindestens eine Zeile; die Abbruch-
        // prüfung an der Zeilenzahl trifft deshalb regelmäßig.
        var nextCancellationCheck = 0

        // Ignorierte Leerzeilen nehmen nicht am Diff teil; sie tauchen hier
        // als eigene, nicht als Unterschied gezählte Zeilen wieder auf.
        func isIgnoredLeft(_ index: Int) -> Bool {
            options.ignoreBlankLines && leftBlank[index]
        }
        func isIgnoredRight(_ index: Int) -> Bool {
            options.ignoreBlankLines && rightBlank[index]
        }

        while i < leftCount || j < rightCount {
            if rows.count >= nextCancellationCheck {
                if isCancelled() { throw CancellationError() }
                nextCancellationCheck = rows.count + cancellationCheckStride
            }
            // Ignorierte Leerzeilen zuerst — wo beide Seiten gerade eine
            // haben, teilen sie sich eine Anzeigezeile.
            if i < leftCount, isIgnoredLeft(i) {
                if j < rightCount, isIgnoredRight(j) {
                    rows.append(Row(id: rows.count, beforeLine: i + 1, afterLine: j + 1,
                                    before: leftLines[i], after: rightLines[j],
                                    kind: .unchanged, beforeHighlight: nil,
                                    afterHighlight: nil, intralineWasLimited: false,
                                    isIgnoredBlank: true))
                    i += 1; j += 1
                } else {
                    rows.append(Row(id: rows.count, beforeLine: i + 1, afterLine: nil,
                                    before: leftLines[i], after: nil,
                                    kind: .unchanged, beforeHighlight: nil,
                                    afterHighlight: nil, intralineWasLimited: false,
                                    isIgnoredBlank: true))
                    i += 1
                }
                continue
            }
            if j < rightCount, isIgnoredRight(j) {
                rows.append(Row(id: rows.count, beforeLine: nil, afterLine: j + 1,
                                before: nil, after: rightLines[j],
                                kind: .unchanged, beforeHighlight: nil,
                                afterHighlight: nil, intralineWasLimited: false,
                                isIgnoredBlank: true))
                j += 1
                continue
            }

            // Zusammenhängende Läufe entfernter (links) und eingefügter
            // (rechts) Zeilen einsammeln. Ignorierte Leerzeilen stehen nie
            // in den Diff-Mengen — sie beenden einen Lauf automatisch.
            var removedRun: [Int] = []
            while i + removedRun.count < leftCount,
                  removedLeft.contains(i + removedRun.count) {
                removedRun.append(i + removedRun.count)
            }
            var insertedRun: [Int] = []
            while j + insertedRun.count < rightCount,
                  insertedRight.contains(j + insertedRun.count) {
                insertedRun.append(j + insertedRun.count)
            }

            if removedRun.isEmpty, insertedRun.isEmpty {
                // Beide Seiten stehen auf einer gematchten Zeile → Paar.
                // (Der Diff matcht in Reihenfolge, daher sind hier immer
                // beide Indizes im Bereich.)
                guard i < leftCount, j < rightCount else { break }
                rows.append(Row(id: rows.count, beforeLine: i + 1, afterLine: j + 1,
                                before: leftLines[i], after: rightLines[j],
                                kind: .unchanged, beforeHighlight: nil,
                                afterHighlight: nil, intralineWasLimited: false,
                                isIgnoredBlank: false))
                i += 1; j += 1
                continue
            }

            // Entfernt+eingefügt paarweise als „geändert" ausrichten;
            // Überhänge bleiben einseitig.
            // Ein einzelner Block kann tausende lange Zeilen enthalten.
            // Deshalb auch innerhalb des Blocks abbrechen, bevor die nächste
            // Zeile ausgerichtet oder ihre Zeichen hervorgehoben werden.
            let pairCount = min(removedRun.count, insertedRun.count)
            for k in 0..<pairCount {
                if isCancelled() { throw CancellationError() }
                let li = removedRun[k]
                let rj = insertedRun[k]
                let highlights = GitDiffParser.intraline(leftLines[li], rightLines[rj])
                rows.append(Row(id: rows.count, beforeLine: li + 1, afterLine: rj + 1,
                                before: leftLines[li], after: rightLines[rj],
                                kind: .changed,
                                beforeHighlight: highlights.before,
                                afterHighlight: highlights.after,
                                intralineWasLimited: highlights.wasLimited,
                                isIgnoredBlank: false))
            }
            for k in pairCount..<removedRun.count {
                if isCancelled() { throw CancellationError() }
                rows.append(Row(id: rows.count, beforeLine: removedRun[k] + 1,
                                afterLine: nil, before: leftLines[removedRun[k]],
                                after: nil, kind: .removed, beforeHighlight: nil,
                                afterHighlight: nil, intralineWasLimited: false,
                                isIgnoredBlank: false))
            }
            for k in pairCount..<insertedRun.count {
                if isCancelled() { throw CancellationError() }
                rows.append(Row(id: rows.count, beforeLine: nil,
                                afterLine: insertedRun[k] + 1, before: nil,
                                after: rightLines[insertedRun[k]], kind: .added,
                                beforeHighlight: nil, afterHighlight: nil,
                                intralineWasLimited: false, isIgnoredBlank: false))
            }
            i += removedRun.count
            j += insertedRun.count
        }
        return rows
    }

    // MARK: - Differenzen-Liste

    /// Fasst aufeinanderfolgende veränderte Zeilen zu Blöcken zusammen —
    /// die Einträge der Differenzen-Liste unter dem Diff (BBEdit-Vorbild).
    static func blocks(for rows: [Row]) -> [Block] {
        do {
            return try blocks(for: rows, isCancelled: { false })
        } catch {
            // Wie `compare(left:right:options:)`: Der Kern wirft nur bei
            // gemeldetem Abbruch — mit einer Quelle, die nie `true` liefert,
            // ist das unerreichbar. Ein stilles `[]` würde eine vorhandene
            // Differenz verschweigen.
            preconditionFailure("FileDiff.blocks ohne Abbruchquelle darf nicht werfen: \(error)")
        }
    }

    /// Wie `blocks(for:)`, prüft aber alle `cancellationCheckStride` Zeilen
    /// die Abbruchquelle und wirft dann `CancellationError`.
    static func blocks(for rows: [Row], isCancelled: () -> Bool) throws -> [Block] {
        var blocks: [Block] = []
        var runStart: Int? = nil

        func flush(upTo end: Int) {
            guard let start = runStart else { return }
            runStart = nil
            let run = rows[start..<end]
            let beforeNumbers = run.compactMap(\.beforeLine)
            let afterNumbers = run.compactMap(\.afterLine)
            let kinds = Set(run.map(\.kind))
            let kind: BlockKind
            if kinds == [.added] { kind = .onlyRight }
            else if kinds == [.removed] { kind = .onlyLeft }
            else { kind = .changed }
            blocks.append(Block(
                id: blocks.count,
                firstRowID: rows[start].id,
                lastRowID: rows[end - 1].id,
                kind: kind,
                beforeLines: beforeNumbers.isEmpty
                    ? nil : beforeNumbers.min()!...beforeNumbers.max()!,
                afterLines: afterNumbers.isEmpty
                    ? nil : afterNumbers.min()!...afterNumbers.max()!
            ))
        }

        for (index, row) in rows.enumerated() {
            if index % cancellationCheckStride == 0, isCancelled() {
                throw CancellationError()
            }
            if row.kind == .unchanged {
                flush(upTo: index)
            } else if runStart == nil {
                runStart = index
            }
        }
        flush(upTo: rows.count)
        return blocks
    }

    // MARK: - Falten unveränderter Bereiche

    /// Sichtbares Element der Diff-Ansicht: echte Zeile oder Falt-Knopf.
    /// Gleiche Mechanik wie `GitDiffVisibleItem` — lange unveränderte Läufe
    /// werden eingeklappt, damit auch große Dateien flüssig rendern.
    enum VisibleItem: Hashable, Identifiable {
        case row(Row)
        case fold(Fold)

        var id: String {
            switch self {
            case .row(let row): return "row-\(row.id)"
            case .fold(let fold): return fold.id
            }
        }
    }

    /// Ein eingeklappter Lauf unveränderter Zeilen.
    struct Fold: Hashable, Identifiable {
        /// Stabil über Neuberechnungen mit gleichem Ergebnis: erste Zeile.
        let id: String
        let count: Int
        /// Row-IDs des eingeklappten Bereichs (halb-offen).
        let rowIDs: Range<Int>
    }

    /// Sichtbare Kontextzeilen an jedem Rand eines unveränderten Laufs.
    static let contextEdge = 3
    /// Erst ab so vielen einklappbaren Zeilen lohnt ein Falt-Knopf.
    static let minimumFoldSize = 5

    /// Berechnet die sichtbaren Elemente: unveränderte Läufe werden bis auf
    /// `contextEdge` Zeilen an den Rändern eingeklappt. Läufe am Datei-
    /// Anfang/-Ende behalten nur den Rand, der an eine Änderung grenzt.
    /// (Identische Dateien rendern gar keine Zeilenliste — die Ansicht zeigt
    /// dann die „Keine Unterschiede"-Meldung und ruft dies nicht auf.)
    static func visibleItems(rows: [Row], expandedFolds: Set<String>) -> [VisibleItem] {
        var result: [VisibleItem] = []
        var index = 0
        while index < rows.count {
            guard rows[index].kind == .unchanged else {
                result.append(.row(rows[index]))
                index += 1
                continue
            }
            // Lauf unveränderter Zeilen [index, runEnd) einsammeln.
            var runEnd = index
            while runEnd < rows.count, rows[runEnd].kind == .unchanged { runEnd += 1 }
            let touchesStart = index == 0
            let touchesEnd = runEnd == rows.count
            // Kontext nur an Rändern, die an eine Änderung grenzen.
            let keepHead = touchesStart ? 0 : contextEdge
            let keepTail = touchesEnd ? 0 : contextEdge
            let foldable = (runEnd - index) - keepHead - keepTail
            if foldable >= minimumFoldSize {
                for k in index..<(index + keepHead) { result.append(.row(rows[k])) }
                let foldStart = index + keepHead
                let foldEnd = runEnd - keepTail
                let fold = Fold(id: "fold-\(rows[foldStart].id)",
                                count: foldEnd - foldStart,
                                rowIDs: rows[foldStart].id..<(rows[foldEnd - 1].id + 1))
                // Ausgeklappt bleibt der Knopf vor den Zeilen stehen
                // (zum Wieder-Einklappen) — gleiches Verhalten wie der
                // Git-Diff (`GitDiffViewModel.fold`).
                result.append(.fold(fold))
                if expandedFolds.contains(fold.id) {
                    for k in foldStart..<foldEnd { result.append(.row(rows[k])) }
                }
                for k in foldEnd..<runEnd { result.append(.row(rows[k])) }
            } else {
                for k in index..<runEnd { result.append(.row(rows[k])) }
            }
            index = runEnd
        }
        return result
    }
}
