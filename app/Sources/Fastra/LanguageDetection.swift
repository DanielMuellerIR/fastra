// LanguageDetection.swift
//
// Inhaltsbasierte Spracherkennung für ungespeicherte,
// endungslose Tabs. Reine, UI-unabhängige Logik: - konservative
// Format-Heuristiken (nur bei hoher Konfidenz ein Ergebnis) - Hysterese (einmal
// Erkanntes flackert beim Tippen nicht zurück) - Auslöser-/Drossel-Entscheidung
// (Paste sofort, sonst Debounce) Debounce, Hintergrundarbeit und Abbruch
// koordiniert der DocumentLanguageDetector; hier ist alles pure Funktion und
// damit direkt unit-testbar.

import Foundation
import cmark_gfm
import cmark_gfm_extensions

enum ContentLanguageDetection {

    /// Analysiert höchstens die ersten 64 KiB UTF-8 — mehr braucht keine der
    /// Heuristiken, und ein einzelner riesiger Graphemcluster darf die Grenze
    /// ebenso wenig umgehen wie ein langer ASCII-Text.
    static let analysisUTF8ByteLimit = 64 * 1024

    /// Begrenzte Parser-Eingabe samt Information, ob sie das vollständige
    /// Dokument enthält. Der zweite Wert ist für strenge Ganzdokument-Parser
    /// wichtig: Eine abgeschnittene XML-Probe darf nicht als vollständiges,
    /// aber ungültiges Dokument fehlgedeutet werden.
    struct AnalysisSample: Equatable, Sendable {
        let text: String
        let isComplete: Bool
    }

    /// Ab dieser Zeichenzahl in einer Änderung gilt sie als Block-Einfügung
    /// (Paste/Drop) → sofort analysieren statt zu warten.
    static let bulkInsertThreshold = 32

    /// Drossel: Eine erneute (debouncte) Analyse lohnt erst, wenn sich der
    /// Inhalt gegenüber der letzten Analyse substanziell geändert hat.
    static let substantialChangeThreshold = 8

    /// Debounce nach normalem Tippen (Spezifikation: 0,8 s).
    static let debounceInterval: TimeInterval = 0.8

    /// Erkennbare Formate — bewusst nur die, für die eine Heuristik mit
    /// hoher Konfidenz möglich ist.
    enum Format: String, CaseIterable, Equatable {
        case json, xml, html, markdown, css, javascript
    }

    // MARK: - Auslöser/Drossel (pure)

    enum Trigger: Equatable {
        case immediate   // Block-Einfügung → sofort analysieren
        case debounced   // normales Tippen → nach 0,8 s Ruhe analysieren
        case none        // Änderung zu klein → gar nicht analysieren
    }

    /// Entscheidet aus Längenänderung und letzter Analyse, ob und wie
    /// analysiert wird. Der Aufrufer meldet nur echte Inhaltsänderungen;
    /// gleiche Länge kann deshalb eine vollständige Ersetzung bedeuten und
    /// darf die bisher erkannte Sprache nicht dauerhaft festhalten.
    static func trigger(oldLength: Int, newLength: Int,
                        lastAnalyzedLength: Int?) -> Trigger {
        let delta = abs(newLength - oldLength)
        if delta >= bulkInsertThreshold { return .immediate }
        if delta == 0 { return .debounced }
        guard let lastAnalyzedLength else { return .debounced }
        return abs(newLength - lastAnalyzedLength) >= substantialChangeThreshold
            ? .debounced : .none
    }

    // MARK: - Hysterese (pure)

    /// Eine gesetzte Erkennung wird nur durch starke Gegenevidenz ersetzt —
    /// also durch ein anderes Format mit hoher Konfidenz. Liefert die
    /// Analyse nichts (`nil`), bleibt die bisherige Erkennung stehen (kein
    /// Hin-und-her-Flackern, während ein Dokument beim Tippen kurzzeitig
    /// „ungültig" ist).
    static func shouldReplace(current: Format?, with new: Format?) -> Bool {
        guard let new else { return false }
        return new != current
    }

    // MARK: - Erkennung (pure)

    /// Baut eine echte Bytegrenze auf einer UTF-8-Skalargrenze. Ein Swift-
    /// `Character` kann aus beliebig vielen kombinierenden Skalaren bestehen;
    /// `String.prefix(64 * 1024)` wäre deshalb keine Speichergrenze.
    static func analysisSample(from fullText: String) -> AnalysisSample {
        let utf8 = fullText.utf8
        guard utf8.count > analysisUTF8ByteLimit else {
            return AnalysisSample(text: fullText, isComplete: true)
        }

        var end = utf8.index(
            utf8.startIndex, offsetBy: analysisUTF8ByteLimit
        )
        // UTF-8-Skalare belegen höchstens vier Bytes. Deshalb läuft diese
        // Schleife höchstens drei Schritte zurück und niemals durch das
        // möglicherweise sehr große letzte Graphem.
        while end.samePosition(in: fullText.unicodeScalars) == nil {
            end = utf8.index(before: end)
        }
        return AnalysisSample(
            text: String(decoding: utf8[..<end], as: UTF8.self),
            isComplete: false
        )
    }

    /// Konservative Format-Erkennung über den Textanfang (max. 64 KiB).
    /// `nil` = keine Heuristik war sich sicher → Tab bleibt Plaintext.
    static func detect(in fullText: String) -> Format? {
        detect(in: analysisSample(from: fullText))
    }

    /// Fassung für den asynchronen Dokument-Detektor: Er erzeugt die Probe
    /// noch vor dem Scheduler, damit der Worker nie den Volltext festhält.
    static func detect(in sample: AnalysisSample) -> Format? {
        let trimmed = sample.text.trimmingCharacters(in: .whitespacesAndNewlines)
        // Sehr kurze Schnipsel liefern keine hohe Konfidenz.
        guard trimmed.count >= 8 else { return nil }

        if let structured = detectStructured(trimmed: trimmed,
                                             isComplete: sample.isComplete) {
            return structured
        }
        if detectsMarkdown(sample) { return .markdown }

        // CSS und JavaScript können sich oberflächlich ähneln — sind beide
        // Heuristiken überzeugt, ist gar nichts sicher (konservativ).
        let css = looksLikeCSS(trimmed)
        let js = looksLikeJavaScript(trimmed)
        switch (css, js) {
        case (true, false): return .css
        case (false, true): return .javascript
        default: break
        }

        return nil
    }

    /// Für den ersten eingefügten Block steht Markdown schon vor dem
    /// Speichern-Dialog fest. XML/HTML und Code behalten ihre normale Priorität.
    static func detectsPastedMarkdown(_ text: String) -> Bool {
        detectsMarkdown(analysisSample(from: text))
    }

    /// JSON/XML/HTML: Formate mit eindeutigem Anfang bzw. echtem Parser.
    private static func detectStructured(trimmed: String, isComplete: Bool) -> Format? {
        let lowered = trimmed.lowercased()
        if lowered.hasPrefix("<!doctype html") || lowered.hasPrefix("<html") {
            return .html
        }
        if lowered.hasPrefix("<?xml") { return .xml }

        if trimmed.hasPrefix("{") || trimmed.hasPrefix("[") {
            // Vollständig vorliegender Text: der echte Parser ist die höchste
            // Konfidenz, die es gibt.
            if isComplete,
               (try? JSONSerialization.jsonObject(with: Data(trimmed.utf8))) != nil {
                return .json
            }
            // Abgeschnittener Riesen-Paste: typischer JSON-Anfang
            // („{ "schlüssel": …" bzw. „[ { "schlüssel": …") reicht — ein
            // JavaScript-Programm beginnt nie mit einem nackten Objektliteral.
            if trimmed.range(of: #"^[\[{][\s\[{]*"[^"\n]+"\s*:"#,
                             options: .regularExpression) != nil {
                return .json
            }
            return nil
        }

        if trimmed.hasPrefix("<"), isComplete, parsesAsXML(trimmed) {
            return .xml
        }
        return nil
    }

    /// Streng: nur wohlgeformtes XML zählt (XMLParser über den ganzen Text).
    private static func parsesAsXML(_ text: String) -> Bool {
        let parser = XMLParser(data: Data(text.utf8))
        parser.externalEntityResolvingPolicy = .never
        return parser.parse()
    }

    /// CSS: mindestens zwei Regelblöcke `selektor { eigenschaft: wert; }` und
    /// keine JavaScript-Marker.
    private static func looksLikeCSS(_ text: String) -> Bool {
        guard !text.hasPrefix("<") else { return false }
        let rulePattern = #"[^\{\}\n;]+\{[^\{\}]*[a-zA-Z-]+\s*:[^\{\}]+\}"#
        guard countMatches(of: rulePattern, in: text) >= 2 else { return false }
        let jsMarkers = ["function ", "=>", "const ", "let ", "console.", "==="]
        return !jsMarkers.contains(where: text.contains)
    }

    /// JavaScript: mindestens zwei verschiedene starke, JS-typische Marker.
    /// (Ein einzelner Treffer wie `const` käme auch in C/C++ vor.)
    private static func looksLikeJavaScript(_ text: String) -> Bool {
        let markers = [
            "function ", "function(", "=>", "const ", "let ", "console.",
            "===", "!==", "document.", "require(", "export ", "import ",
        ]
        let hits = markers.filter(text.contains).count
        return hits >= 2
    }

    /// Starke Tabellen oder zwei verschiedene Markdown-Merkmale genügen.
    private static func detectsMarkdown(_ sample: AnalysisSample) -> Bool {
        let start = sample.text.drop(while: \.isWhitespace)
        guard !["<", "{", "#!", "/*", "//"].contains(where: start.hasPrefix),
              !startsWithProgramDeclaration(start.prefix(while: { !$0.isNewline })),
              sample.text.utf8.contains(where: { "|#`~[>-*+.)=".utf8.contains($0) }) else { return false }

        var lines = sample.text.split(omittingEmptySubsequences: false, whereSeparator: \.isNewline)
        if !sample.isComplete { lines.removeLast() }
        let normalized = lines.joined(separator: "\n")
        // Die gepinnte cmark-Version registriert die Erweiterungen mit einem Once-Guard.
        cmark_gfm_core_extensions_ensure_registered()
        guard let parser = cmark_parser_new(CMARK_OPT_SOURCEPOS) else { return false }
        defer { cmark_parser_free(parser) }
        if let table = cmark_find_syntax_extension("table") {
            cmark_parser_attach_syntax_extension(parser, table)
        }
        normalized.withCString { cmark_parser_feed(parser, $0, normalized.utf8.count) }
        guard let document = cmark_parser_finish(parser) else { return false }
        defer { cmark_node_free(document) }
        guard let iterator = cmark_iter_new(document) else { return false }
        defer { cmark_iter_free(iterator) }

        var markers: UInt8 = 0
        var listItems = 0
        while cmark_iter_next(iterator) != CMARK_EVENT_DONE {
            guard cmark_iter_get_event_type(iterator) == CMARK_EVENT_ENTER,
                  let node = cmark_iter_get_node(iterator) else { continue }
            let columns = Int(cmark_gfm_extensions_get_table_columns(node))
            if columns >= 2 {
                // cmark kann eine Absatzzeile vor der Tabelle in den Bereich aufnehmen.
                let first = max(0, Int(cmark_node_get_start_line(node)) - 1)
                let firstBodyRow = cmark_node_next(cmark_node_first_child(node))
                let delimiterEnd = firstBodyRow.map { Int(cmark_node_get_start_line($0)) - 1 }
                    ?? Int(cmark_node_get_end_line(node))
                let end = min(lines.count, delimiterEnd)
                if first < end, lines[first..<end].contains(where: { isStrongTableDelimiter($0, columns: columns) }) {
                    return true
                }
            }
            switch cmark_node_get_type(node) {
            case CMARK_NODE_HEADING: markers |= 1
            case CMARK_NODE_CODE_BLOCK:
                var length: Int32 = 0
                var offset: Int32 = 0
                var marker: CChar = 0
                if cmark_node_get_fenced(node, &length, &offset, &marker) != 0 { markers |= 2 }
            case CMARK_NODE_LINK:
                let line = Int(cmark_node_get_start_line(node)) - 1
                if lines.indices.contains(line),
                   lines[line].range(of: #"\[[^\]\n]+\]\([^)\n]+\)"#, options: .regularExpression) != nil {
                    markers |= 4
                }
            case CMARK_NODE_BLOCK_QUOTE: markers |= 8
            case CMARK_NODE_ITEM:
                listItems += 1
                if listItems >= 2 { markers |= 16 }
            default: break
            }
            if markers.nonzeroBitCount >= 2 { return true }
        }
        return false
    }

    /// Eindeutige Programmanfänge abweisen, auch wenn sie später Markdown enthalten.
    /// Entspricht der Erkennung für den ersten Paste unter Linux.
    private static func startsWithProgramDeclaration(_ firstLine: Substring) -> Bool {
        if firstLine.hasPrefix("import ") {
            let rest = firstLine.dropFirst("import ".count).drop(while: \.isWhitespace)
            if rest.hasPrefix("\"") || rest.hasPrefix("'")
                || (rest.contains(" from ") && (rest.contains("\"") || rest.contains("'"))) {
                return true
            }
        }
        let line = ["export default ", "export "].first(where: firstLine.hasPrefix)
            .map { firstLine.dropFirst($0.count) } ?? firstLine
        if ["const ", "let ", "var "].contains(where: line.hasPrefix), line.contains("=") {
            return true
        }
        guard let brace = line.firstIndex(of: "{"), brace != line.startIndex else { return false }
        let head = line[..<brace].trimmingCharacters(in: .whitespaces)
        let body = line[line.index(after: brace)...].trimmingCharacters(in: .whitespaces)
        if ["class ", "function ", "async function ", "@media ", "@supports "].contains(where: head.hasPrefix) {
            return true
        }
        return !head.isEmpty && !head.contains(where: \.isWhitespace) && body.contains(":") && body.contains(";")
    }

    private static func isStrongTableDelimiter(_ line: Substring, columns: Int) -> Bool {
        var cells = line.split(separator: "|", omittingEmptySubsequences: false)
            .map { $0.trimmingCharacters(in: .whitespaces) }
        if cells.first == "" { cells.removeFirst() }
        if cells.last == "" { cells.removeLast() }
        return cells.count == columns && cells.allSatisfy {
            let dashes = $0.trimmingCharacters(in: CharacterSet(charactersIn: ":"))
            return dashes.count >= 3 && dashes.allSatisfy { $0 == "-" }
        }
    }

    private static func countMatches(of pattern: String, in text: String) -> Int {
        guard let regex = try? NSRegularExpression(pattern: pattern) else { return 0 }
        return regex.numberOfMatches(in: text,
                                     range: NSRange(text.startIndex..., in: text))
    }
}
