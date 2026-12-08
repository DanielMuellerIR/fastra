import Foundation
import Darwin
import cmark_gfm
import cmark_gfm_extensions
import FastraMarkdownMark

/// Originale bleiben pro Block erhalten. Nur tatsächlich bearbeitete Blöcke
/// werden aus dem DOM neu geschrieben; Referenzdefinitionen und fremde
/// Erweiterungen dürfen beim Bearbeiten eines anderen Absatzes nicht verschwinden.
struct MarkdownVisualDocument {
    struct Block: Codable {
        let id: Int
        let source: String
        let html: String
        let hidden: Bool
        let bulletMarkers: [String?]?
        let orderedDelimiters: [String]?
    }
    let blocks: [Block]
    let opaqueSources: [String: String]
    let fragment: MarkdownRenderedFragment

    static func render(_ markdown: String, documentURL: URL?) -> Self {
        MarkdownRichText.renderQueue.sync { renderOnQueue(markdown, documentURL: documentURL) }
    }

    private static func renderOnQueue(_ markdown: String, documentURL: URL?) -> Self {
        let math = MarkdownMath.extract(from: normalizedLines(markdown))
        cmark_gfm_core_extensions_ensure_registered()
        guard let parser = cmark_parser_new(CMARK_OPT_DEFAULT),
              let mark = fastra_mark_extension_new() else {
            return fallback(markdown, documentURL: documentURL)
        }
        defer { cmark_parser_free(parser); fastra_mark_extension_free(mark) }
        cmark_parser_attach_syntax_extension(parser, mark)
        for name in ["autolink", "strikethrough", "tagfilter", "tasklist", "table"] {
            name.withCString {
                if let ext = cmark_find_syntax_extension($0) {
                    cmark_parser_attach_syntax_extension(parser, ext)
                }
            }
        }
        math.markdown.withCString { cmark_parser_feed(parser, $0, math.markdown.utf8.count) }
        guard let document = cmark_parser_finish(parser) else {
            return fallback(markdown, documentURL: documentURL)
        }
        defer { cmark_node_free(document) }
        var opaqueSources: [String: String] = [:]
        var opaqueInlineHTML: [String: String] = [:]
        guard let opaquePattern = try? NSRegularExpression(pattern: "FASTRAOPAQUE[0-9A-F]{32}TOKEN"),
              let tablePattern = try? NSRegularExpression(pattern: "<table(?=[\\s>])"),
              let diagrams = try? NSRegularExpression(pattern: #"(?s)<pre><code class="language-mermaid">(.*?)</code></pre>"#) else {
            return fallback(markdown, documentURL: documentURL)
        }
        if let iterator = cmark_iter_new(document) {
            var replacements: [(UnsafeMutablePointer<cmark_node>, String)] = []
            while cmark_iter_next(iterator) != CMARK_EVENT_DONE {
                guard cmark_iter_get_event_type(iterator) == CMARK_EVENT_ENTER,
                      let node = cmark_iter_get_node(iterator),
                      cmark_node_get_type(node) == CMARK_NODE_HTML_INLINE,
                      let literal = cmark_node_get_literal(node) else { continue }
                let raw = String(cString: literal)
                let lower = raw.lowercased()
                if lower.hasPrefix("<!--") || lower.hasPrefix("<script") || lower.hasPrefix("</script") {
                    replacements.append((node, raw))
                }
            }
            cmark_iter_free(iterator)
            for (node, raw) in replacements {
                // GFM-Zellen erlauben keinen CUSTOM_INLINE-Knoten. Ein
                // geprüfter Textplatzhalter funktioniert in allen Inline-
                // Containern; das feste HTML folgt erst nach der Bereinigung.
                guard let atom = cmark_node_new(CMARK_NODE_TEXT) else { return fallback(markdown, documentURL: documentURL) }
                let key = UUID().uuidString
                opaqueSources[key] = raw
                let token = "FASTRAOPAQUE" + key.replacingOccurrences(of: "-", with: "") + "TOKEN"
                let html = "<span data-md-opaque=\"\(key)\" contenteditable=\"false\" class=\"fastra-preserved-content\">⋯</span>"
                guard token.withCString({ cmark_node_set_literal(atom, $0) }) == 1,
                      cmark_node_replace(node, atom) == 1 else {
                    cmark_node_free(atom)
                    return fallback(markdown, documentURL: documentURL)
                }
                opaqueInlineHTML[token] = html
                cmark_node_free(node)
            }
        }
        guard MarkdownHTMLSanitizing.apply(to: document, linkRenderer: mark) else {
            return fallback(markdown, documentURL: documentURL)
        }
        // Erlaubtes Inline-HTML kann ebenfalls h1–h6 erzeugen. Solche Tags
        // sind keine Markdown-Überschriften und verschieben sonst DOM-Sprungziele.
        if let iterator = cmark_iter_new(document) {
            while cmark_iter_next(iterator) != CMARK_EVENT_DONE {
                guard cmark_iter_get_event_type(iterator) == CMARK_EVENT_ENTER,
                      let node = cmark_iter_get_node(iterator), cmark_node_get_type(node) == CMARK_NODE_HTML_INLINE,
                      let literal = cmark_node_get_literal(node) else { continue }
                var raw = String(cString: literal)
                if let tag = raw.range(of: #"^<h[1-6](?=[\s>])"#, options: [.regularExpression, .caseInsensitive]) {
                    raw.insert(contentsOf: " data-md-outline-ignore=\"true\"", at: tag.upperBound)
                    raw.withCString { _ = cmark_node_set_literal(node, $0) }
                }
            }
            cmark_iter_free(iterator)
        }
        // Zwischenräume außerhalb der Blöcke übernimmt appendGap. Innerhalb
        // einer Liste muss derselbe AST-Pfad wie in der Vorschau arbeiten.
        var originalNodes: [UnsafeMutablePointer<cmark_node>] = []
        var originalNode = cmark_node_first_child(document)
        while let current = originalNode {
            originalNodes.append(current)
            originalNode = cmark_node_next(current)
        }
        let ranges = originalNodes.map { Int(cmark_node_get_start_line($0))...Int(cmark_node_get_end_line($0)) }
        MarkdownVisibleBlankLines.insert(into: document, markdown: math.markdown, extraction: math,
                                        includingLine: { line in ranges.contains { $0.contains(line) } })
        let lines = sourceLines(markdown)
        var blocks: [Block] = []
        var images: [String: URL] = [:]
        var imageSources: [String: String] = [:]
        var cursor = 0
        func append(_ source: String, html: String, hidden: Bool, bulletMarkers: [String?] = [],
                    orderedDelimiters: [String] = []) {
            let resolved = MarkdownImages.resolve(in: html, relativeTo: documentURL,
                                                  preservingSource: true)
            images.merge(resolved.imageURLs) { _, new in new }
            imageSources.merge(resolved.imageSources) { _, new in new }
            blocks.append(Block(id: blocks.count, source: source,
                                html: resolved.html, hidden: hidden,
                                bulletMarkers: bulletMarkers.isEmpty ? nil : bulletMarkers,
                                orderedDelimiters: orderedDelimiters.isEmpty ? nil : orderedDelimiters))
        }
        func source(_ start: Int, _ end: Int) -> String {
            guard start < end else { return "" }
            return lines[start..<end].joined()
        }
        func appendGap(_ raw: String) {
            for line in sourceLines(raw) where !line.isEmpty {
                let content = line.trimmingCharacters(in: .newlines)
                let visible = content.count >= 2 && content.allSatisfy { $0 == " " }
                append(line, html: visible ? "<div class=\"\(MarkdownVisibleBlankLines.cssClass)\"><br></div>" : "", hidden: !visible)
            }
        }
        for current in originalNodes {
            let start = max(cursor, min(lines.count, math.originalLine(for: Int(cmark_node_get_start_line(current))) - 1))
            let after = math.originalLine(for: Int(cmark_node_get_end_line(current)) + 1) - 1
            let end = max(start, min(lines.count, after))
            if cursor < start { appendGap(source(cursor, start)); cursor = start }
            guard start < end else { continue }
            var html: String
            if let rendered = cmark_render_html(current, CMARK_OPT_UNSAFE,
                                                cmark_parser_get_syntax_extensions(parser)) {
                html = math.insertingHTML(into: String(cString: rendered))
                if !opaqueInlineHTML.isEmpty {
                    let mutable = NSMutableString(string: html)
                    for match in opaquePattern.matches(in: html, range: NSRange(location: 0, length: html.utf16.count)).reversed() {
                        let token = (html as NSString).substring(with: match.range)
                        if let replacement = opaqueInlineHTML[token] { mutable.replaceCharacters(in: match.range, with: replacement) }
                    }
                    html = mutable as String
                }
                free(rendered)
            } else {
                html = "<p>" + escaped(source(start, end)) + "</p>"
            }
            // cmark ordnet nachlaufende Leerzeilen noch dem letzten
            // Listeneintrag zu; die sichtbaren Knoten stehen hinter der Liste.
            var trailing = cmark_node_next(current)
            while let blank = trailing, cmark_node_get_type(blank) == CMARK_NODE_CUSTOM_BLOCK {
                if let rendered = cmark_render_html(blank, CMARK_OPT_UNSAFE, cmark_parser_get_syntax_extensions(parser)) {
                    html += String(cString: rendered)
                    free(rendered)
                }
                trailing = cmark_node_next(blank)
            }
            var tableCount = 0
            var bulletMarkers: [String?] = []
            var orderedDelimiters: [String] = []
            if let iterator = cmark_iter_new(current) {
                while cmark_iter_next(iterator) != CMARK_EVENT_DONE {
                    guard cmark_iter_get_event_type(iterator) == CMARK_EVENT_ENTER,
                          let node = cmark_iter_get_node(iterator) else { continue }
                    if cmark_node_get_type(node) == CMARK_NODE_LIST,
                       cmark_node_get_list_type(node) == CMARK_BULLET_LIST {
                        let line = math.originalLine(for: Int(cmark_node_get_start_line(node))) - 1
                        let column = Int(cmark_node_get_start_column(node)) - 1
                        bulletMarkers.append(lines.indices.contains(line)
                            ? bulletMarker(in: lines[line], at: column)
                            : nil)
                    }
                    if cmark_node_get_type(node) == CMARK_NODE_LIST,
                       cmark_node_get_list_type(node) == CMARK_ORDERED_LIST {
                        orderedDelimiters.append(cmark_node_get_list_delim(node) == CMARK_PAREN_DELIM ? ")" : ".")
                    }
                    if let type = cmark_node_get_type_string(node), String(cString: type) == "table" {
                        tableCount += 1
                    }
                }
                cmark_iter_free(iterator)
            }
            // Nur vom GFM-Parser erkannte Tabellen bekommen Strukturwerkzeuge.
            // Gemischtes Inline-HTML bleibt bei mehrdeutiger Zuordnung geschützt.
            let tableTags = tablePattern.numberOfMatches(in: html, range: NSRange(location: 0, length: html.utf16.count))
            if tableCount > 0 && tableCount == tableTags {
                html = html.replacingOccurrences(of: "<table>", with: "<table data-md-table=\"gfm\">")
            }
            let isMermaid = cmark_node_get_type(current) == CMARK_NODE_CODE_BLOCK
                && cmark_node_get_fence_info(current).map { String(cString: $0).trimmingCharacters(in: .whitespacesAndNewlines) == "mermaid" } == true
            let renderedHTML: String
            if cmark_node_get_type(current) == CMARK_NODE_HTML_BLOCK || isMermaid {
                let key = UUID().uuidString
                opaqueSources[key] = source(start, end)
                renderedHTML = "<section data-md-opaque=\"\(key)\" contenteditable=\"false\">\(html.isEmpty ? "⋯" : html)</section>"
            } else {
                var enhancedHTML = html
                for match in diagrams.matches(in: html, range: NSRange(location: 0, length: html.utf16.count)).reversed() {
                    let code = (html as NSString).substring(with: match.range(at: 1))
                        .replacingOccurrences(of: "&lt;", with: "<").replacingOccurrences(of: "&gt;", with: ">")
                        .replacingOccurrences(of: "&quot;", with: "\"").replacingOccurrences(of: "&amp;", with: "&")
                    let key = UUID().uuidString
                    let width = code.split(whereSeparator: { $0 != "`" }).map(\.count).max() ?? 0
                    let fence = String(repeating: "`", count: max(3, width + 1))
                    let separator = code.hasSuffix("\n") ? "" : "\n"
                    opaqueSources[key] = "\(fence)mermaid\n\(code)\(separator)\(fence)"
                    let original = (html as NSString).substring(with: match.range)
                    enhancedHTML = (enhancedHTML as NSString).replacingCharacters(in: match.range,
                        with: "<section data-md-opaque=\"\(key)\" contenteditable=\"false\">\(original)</section>")
                }
                renderedHTML = enhancedHTML
            }
            append(source(start, end), html: renderedHTML,
                   hidden: renderedHTML.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
                   bulletMarkers: bulletMarkers, orderedDelimiters: orderedDelimiters)
            cursor = end
        }
        if cursor < lines.count { appendGap(source(cursor, lines.count)) }
        let html = blocks.filter { !$0.hidden }.map { "<div data-md-block=\"\($0.id)\">\($0.html)</div>" }.joined()
        return Self(blocks: blocks, opaqueSources: opaqueSources, fragment: MarkdownRenderedFragment(html: html, imageURLs: images, imageSources: imageSources))
    }

    static func normalizedLines(_ source: String) -> String {
        source.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
    }

    private static func bulletMarker(in line: String, at column: Int) -> String? {
        let bytes = line.utf8
        guard column >= 0,
              let index = bytes.index(bytes.startIndex, offsetBy: column, limitedBy: bytes.endIndex),
              index != bytes.endIndex else { return nil }
        let marker = String(UnicodeScalar(bytes[index]))
        return ["+", "-", "*"].contains(marker) ? marker : nil
    }

    static func sourceLines(_ source: String) -> [String] {
        // cmark zählt ausschließlich CR, LF und CRLF als Zeilenende.
        // NSString würde auch Unicode-Zeilentrenner als neue Quellzeile zählen.
        let bytes = Array(source.utf8)
        var result: [String] = []
        var start = 0
        var offset = 0
        while offset < bytes.count {
            let byte = bytes[offset]
            offset += 1
            guard byte == 13 || byte == 10 else { continue }
            if byte == 13, offset < bytes.count, bytes[offset] == 10 { offset += 1 }
            result.append(String(decoding: bytes[start..<offset], as: UTF8.self))
            start = offset
        }
        result.append(String(decoding: bytes[start...], as: UTF8.self))
        return result
    }

    private static func fallback(_ markdown: String, documentURL: URL?) -> Self {
        let html = "<p>" + escaped(markdown).replacingOccurrences(of: "\n", with: "<br>") + "</p>"
        return Self(blocks: [Block(id: 0, source: markdown, html: html, hidden: false, bulletMarkers: nil, orderedDelimiters: nil)],
                    opaqueSources: [:], fragment: MarkdownRenderedFragment(html: "<div data-md-block=\"0\">\(html)</div>", imageURLs: [:]))
    }

    private static func escaped(_ text: String) -> String {
        text.replacingOccurrences(of: "&", with: "&amp;")
            .replacingOccurrences(of: "<", with: "&lt;")
            .replacingOccurrences(of: ">", with: "&gt;")
    }
}
