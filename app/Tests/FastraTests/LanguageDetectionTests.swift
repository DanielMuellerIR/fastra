// LanguageDetectionTests.swift
//
// Tests für die inhaltsbasierte Spracherkennung:
// Positiv-/Negativbeispiele je Format (inklusive absichtlich mehrdeutiger
// Fälle, die Plaintext bleiben müssen), Hysterese sowie die
// Debounce-/Drossel-Entscheidung als pure Funktion.

import Foundation
import Testing
@testable import Fastra

private typealias Detection = ContentLanguageDetection

private func synchronousDocumentLanguageDetector() -> DocumentLanguageDetector {
    DocumentLanguageDetector(
        scheduleWork: { $0() },
        deliverResult: { $0() }
    )
}

@Test("Analyseprobe begrenzt UTF-8-Bytes und merkt abgeschnittenen Inhalt")
func analysisSampleUsesUTF8ByteBoundary() {
    let exact = String(
        repeating: "x", count: Detection.analysisUTF8ByteLimit
    )
    let exactSample = Detection.analysisSample(from: exact)
    #expect(exactSample.text == exact)
    #expect(exactSample.isComplete)

    let oversized = exact + "ä"
    let oversizedSample = Detection.analysisSample(from: oversized)
    #expect(oversizedSample.text.utf8.count == Detection.analysisUTF8ByteLimit)
    #expect(!oversizedSample.isComplete)
}

// MARK: - Positivfälle (hohe Konfidenz)

@Test("JSON: vollständiges Objekt wird erkannt")
func detect_jsonObject() {
    let text = #"{"name": "Fastra", "version": 21, "tags": ["editor", "regex"]}"#
    #expect(Detection.detect(in: text) == .json)
}

@Test("JSON: Array aus Objekten wird erkannt")
func detect_jsonArray() {
    let text = #"[{"id": 1, "wert": "a"}, {"id": 2, "wert": "b"}]"#
    #expect(Detection.detect(in: text) == .json)
}

@Test("JSON: abgeschnittener Riesen-Paste mit typischem Anfang wird erkannt")
func detect_jsonTruncatedStart() {
    // Bewusst nicht parsebar (fehlende Klammern), aber eindeutiger Anfang.
    let text = #"{"records": [{"id": 1, "payload": "..."#
        + String(repeating: "x", count: 100)
    #expect(Detection.detect(in: text) == .json)
}

@Test("XML: Deklaration wird erkannt")
func detect_xmlDeclaration() {
    let text = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<wurzel><kind/></wurzel>"
    #expect(Detection.detect(in: text) == .xml)
}

@Test("XML: wohlgeformtes Dokument ohne Deklaration wird erkannt")
func detect_wellFormedXMLWithoutDeclaration() {
    let text = "<rezepte>\n  <rezept name=\"Brot\"><zutat>Mehl</zutat></rezept>\n</rezepte>"
    #expect(Detection.detect(in: text) == .xml)
}

@Test("HTML: Doctype und <html> werden erkannt")
func detect_html() {
    #expect(Detection.detect(in: "<!DOCTYPE html>\n<html><body>Hi</body></html>") == .html)
    #expect(Detection.detect(in: "<html lang=\"de\"><head></head></html>") == .html)
}

@Test("Markdown: Überschrift + Link/Codezaun werden erkannt")
func detect_markdown() {
    let text = """
    # Projektnotizen

    Siehe [Doku](https://example.org) für Details.

    ## Nächste Schritte
    """
    #expect(Detection.detect(in: text) == .markdown)
}

@Test("Markdown-Tabelle genügt, mehrdeutige Tabellen und Codeblöcke bleiben reiner Text")
func detect_markdownTable() {
    #expect(Detection.detect(in: "| Taste | Funktion |\r\n| :--- | ---: |\r\n| ⌘ | Befehl |") == .markdown)
    #expect(Detection.detect(in: "Taste | Funktion\n--- | ---\n⌘ | Befehl") == .markdown)
    #expect(Detection.detectsPastedMarkdown("| A\\|B | C |\n| --- | --- |"))
    #expect(Detection.detectsPastedMarkdown("# Titel\n\n[Link](https://example.org)"))
    for text in [
        "Taste\tFunktion\n⌘\tBefehl",
        "# Maintainer: Max <max@example.org>",
        "> Siehe <https://example.org>",
        "Taste | Funktion\n- | frei",
        "Taste | Funktion\n--- | --- | ---",
        "Taste | Funktion\n- | -",
        "#!/bin/sh\ncat <<'EOF'\nTaste | Funktion\n--- | ---\nEOF",
        "```text\nTaste | Funktion\n--- | ---\n```",
    ] {
        #expect(Detection.detect(in: text) == nil)
        #expect(!Detection.detectsPastedMarkdown(text))
    }
    let tableWithCode = "| API | Aufruf |\n| --- | --- |\n| `const x` | `console.log(x)` |"
    let indentedHeading = "  # Titel\n\n[Link](https://example.org)"
    let script = "export const t = `\n\n| A | B |\n| --- | --- |\n| a | b |\n\n`;"
    #expect(Detection.detect(in: tableWithCode) == .markdown)
    #expect(Detection.detectsPastedMarkdown(tableWithCode))
    #expect(Detection.detect(in: indentedHeading) == .markdown)
    #expect(Detection.detectsPastedMarkdown(indentedHeading))
    #expect(Detection.detect(in: script) == .javascript)
    #expect(!Detection.detectsPastedMarkdown(script))
    let html = "<html>\n\nA | B\n--- | ---\n\n</html>"
    #expect(Detection.detect(in: html) == .html)
    #expect(!Detection.detectsPastedMarkdown(html))
}

@Test("Markdown-Codebeispiele bleiben bei der Spracherkennung vom umgebenden Text getrennt")
func detect_markdownAndScriptExamples() {
    let table = "| A | B |\n| --- | --- |\n| 1 | 2 |"
    for markdown in [
        "Beispiel:\n\n```js\nimport { x } from './a';\nconst y = x;\n```\n\n" + table,
        "Vergleiche `const x` und `console.log(x)`:\n\n" + table,
        "```x``` | Wert\n--- | ---\n1 | 2",
        "Übersicht:\n" + table,
        "# Titel\n\nSiehe\n  [Doku](https://example.org)",
        "Overview\n========\n\nRead the document.\n\n- First item\n- Second item",
        "Vergleiche `const x = 1;\nlet y = 2;\nconsole.log(x);`:\n\n" + table,
    ] {
        #expect(Detection.detect(in: markdown) == .markdown)
        #expect(Detection.detectsPastedMarkdown(markdown))
    }
    let script = "const t = `\n\n" + table + "\n\n`;\nconsole.log(t);"
    let template = "export const t = `\n\n# Titel\n[Doku](https://example.org)\n\n`;"
    let stylesheet = "/*\n" + table + "\n*/\nbody { color: #000; }\n.card { margin: 0; }"
    #expect(Detection.detect(in: script) == .javascript)
    #expect(Detection.detect(in: template) == .javascript)
    #expect(Detection.detect(in: stylesheet) == .css)
    for program in [
        script, template, stylesheet,
        "import { format } from './fmt';\nconst t = `\n\n" + table + "\n\n`;",
        "export function render() { return `\n\n" + table + "\n\n`; }",
        "export const t = `\n" + table + "\n\n# Titel\n[Doku](https://example.org)\n`;",
        "const t = `\n\n" + table + "\n\n`; console.log(t); const msg = `ok`;",
        "class Report {\n    render() { return `\n\n" + table + "\n\n`; }\n}",
        "@media screen {\n\n    body { color: #000; }\n}\n\n/*\n" + table + "\n*/",
        "body { color: #000; }\n.card { margin: 0; }\n/*\n" + table + "\n*/",
    ] {
        #expect(!Detection.detectsPastedMarkdown(program))
    }
}

@Test("CSS: mehrere Regelblöcke werden erkannt")
func detect_css() {
    let text = """
    body { margin: 0; font-family: sans-serif; }
    .sidebar { width: 240px; background: #eee; }
    """
    #expect(Detection.detect(in: text) == .css)
}

@Test("JavaScript: mehrere starke Marker werden erkannt")
func detect_javascript() {
    let text = """
    const zahlen = [1, 2, 3];
    const doppelt = zahlen.map((n) => n * 2);
    console.log(doppelt);
    """
    #expect(Detection.detect(in: text) == .javascript)
}

// MARK: - Negativfälle (müssen Plaintext bleiben)

@Test("Prosa bleibt Plaintext")
func detect_plainProse() {
    let text = """
    Lieber Herr Müller,

    vielen Dank für Ihre Nachricht. Wir melden uns Anfang nächster Woche
    mit einem Terminvorschlag.
    """
    #expect(Detection.detect(in: text) == nil)
}

@Test("Shell-Kommentare sind KEIN Markdown (nur eine Marker-Art)")
func detect_hashCommentsStayPlain() {
    let text = """
    # Konfiguration laden
    # Danach den Dienst neu starten
    wert=42
    """
    #expect(Detection.detect(in: text) == nil)
}

@Test("Einzelnes const ist KEIN JavaScript (C-Code bleibt Plaintext)")
func detect_cCodeStaysPlain() {
    let text = """
    static const int limit = 42;
    int main(void) { return limit; }
    """
    #expect(Detection.detect(in: text) == nil)
}

@Test("Kaputtes Pseudo-XML bleibt Plaintext")
func detect_brokenXMLStaysPlain() {
    let text = "<wurzel><offen>ohne Ende</wurzel>"
    #expect(Detection.detect(in: text) == nil)
}

@Test("Zu kurze Schnipsel bleiben Plaintext")
func detect_tooShortStaysPlain() {
    #expect(Detection.detect(in: "{}") == nil)
    #expect(Detection.detect(in: "# x") == nil)
}

@Test("Ungültige Klammer-Anfänge sind KEIN JSON")
func detect_nonJSONBraceStart() {
    // Sieht klammerig aus, ist aber weder parsebar noch typischer JSON-Start.
    #expect(Detection.detect(in: "{ dies ist nur eine geschweifte Notiz }") == nil)
}

// MARK: - Hysterese

@Test("Hysterese: nil ersetzt eine bestehende Erkennung nicht")
func hysteresis_nilKeepsCurrent() {
    #expect(!Detection.shouldReplace(current: .json, with: nil))
}

@Test("Hysterese: gleiches Format ändert nichts")
func hysteresis_sameFormatNoChange() {
    #expect(!Detection.shouldReplace(current: .json, with: .json))
}

@Test("Hysterese: anderes Format mit hoher Konfidenz ersetzt")
func hysteresis_strongCounterEvidenceReplaces() {
    #expect(Detection.shouldReplace(current: .json, with: .xml))
    #expect(Detection.shouldReplace(current: nil, with: .css))
}

// MARK: - Auslöser/Drossel

@Test("Block-Einfügung (Paste) → sofortige Analyse")
func trigger_bulkInsertIsImmediate() {
    #expect(Detection.trigger(oldLength: 0, newLength: 500,
                              lastAnalyzedLength: nil) == .immediate)
    #expect(Detection.trigger(oldLength: 100, newLength: 700,
                              lastAnalyzedLength: 100) == .immediate)
}

@Test("Normales Tippen → Debounce")
func trigger_typingIsDebounced() {
    #expect(Detection.trigger(oldLength: 100, newLength: 101,
                              lastAnalyzedLength: nil) == .debounced)
    #expect(Detection.trigger(oldLength: 100, newLength: 101,
                              lastAnalyzedLength: 80) == .debounced)
}

@Test("Drossel: minimale Änderung seit letzter Analyse → keine Analyse")
func trigger_throttleSkipsTinyChanges() {
    #expect(Detection.trigger(oldLength: 100, newLength: 101,
                              lastAnalyzedLength: 100) == .none)
    #expect(Detection.trigger(oldLength: 101, newLength: 100,
                              lastAnalyzedLength: 98) == .none)
}

@Test("Gleich lange vollständige Ersetzung wird erneut analysiert")
func trigger_equalLengthReplacementIsDebounced() {
    // Der Binding-Setter ruft `trigger` nur bei tatsächlich geändertem
    // Inhalt auf. Gleiche Länge bedeutet hier deshalb nicht „unverändert“:
    // Eine vollständige Ersetzung kann z. B. JSON durch XML austauschen.
    #expect(Detection.trigger(oldLength: 100, newLength: 100,
                              lastAnalyzedLength: 100) == .debounced)
}

// MARK: - Workspace-Integration (Eignung + manuelle Wahl)

@Test("Eignung: nur ungespeicherte, endungslose Tabs ohne manuelle Wahl")
func eligibility_rules() {
    let plain = EditorTab(title: "Ohne Titel", path: "—")
    #expect(Workspace.isEligibleForContentDetection(plain))

    var withExtension = plain
    withExtension.title = "notizen.txt"
    #expect(!Workspace.isEligibleForContentDetection(withExtension))

    var saved = plain
    saved.url = URL(fileURLWithPath: "/tmp/x")
    #expect(!Workspace.isEligibleForContentDetection(saved))

    var manual = plain
    manual.languageOverride = .json
    #expect(!Workspace.isEligibleForContentDetection(manual))

    var gitTab = plain
    gitTab.gitKind = .log
    #expect(!Workspace.isEligibleForContentDetection(gitTab))
}

@Test("Sofortige Erkennung nach Block-Einfügung setzt die Tab-Sprache")
@MainActor
func workspace_detectsAfterBulkInsert() throws {
    let suite = "fastra-langdetect-\(UUID().uuidString)"
    let defaults = testSuiteDefaults(named: suite)
    defer { defaults.removePersistentDomain(forName: suite) }

    let ws = Workspace(
        defaults: defaults,
        documentLanguageDetector: synchronousDocumentLanguageDetector()
    )
    let tab = EditorTab(title: Workspace.untitledBaseName, path: "—")
    ws.tabs = [tab]
    ws.activeTabID = tab.id

    // Simuliertes Paste über das echte Content-Binding (Block-Einfügung).
    ws.activeTabContent.wrappedValue =
        #"{"name": "Fastra", "version": 21, "aktiv": true}"#

    #expect(ws.tabs[0].contentDetectedLanguage == .json)
    #expect(ws.tabs[0].contentDetectedFormat == .json)
    #expect(ws.activeDocumentFormat.id == .grammar(.json))
}

@Test("Direkte Ersetzungen im Geöffnet-Scope erkennen das neue Dokumentformat")
@MainActor
func workspace_openReplacementsRescheduleLanguageDetection() throws {
    let json = #"{"name":"Fastra","enabled":true,"count":21}"#
    let html = "<!DOCTYPE html><html><body>Fastra</body></html>"

    func preparedWorkspace(_ suffix: String) -> (Workspace, UserDefaults, String) {
        let suite = "fastra-langdetect-open-replace-\(suffix)-\(UUID().uuidString)"
        let defaults = testSuiteDefaults(named: suite)
        let workspace = Workspace(
            defaults: defaults,
            documentLanguageDetector: synchronousDocumentLanguageDetector())
        let tab = EditorTab(
            title: Workspace.untitledBaseName, path: "—", content: json)
        workspace.tabs = [tab]
        workspace.activeTabID = tab.id
        workspace.scope = .open
        workspace.scheduleLanguageDetection(
            tabID: tab.id, oldLength: 0, newLength: json.count)
        workspace.findPattern = json
        workspace.replacePattern = html
        workspace.useRegex = false
        workspace.caseSensitive = true
        let found = OpenTabsSearch.find(
            tabs: [OpenTabsSearch.TabInput(
                id: tab.id, title: tab.title, content: tab.content)],
            options: workspace.currentSearchOptions)
        workspace.openResults = found.perTab
        workspace.openTotalMatches = found.totalMatches
        publishPreparedSearchResults(workspace)
        return (workspace, defaults, suite)
    }

    let (allWorkspace, allDefaults, allSuite) = preparedWorkspace("all")
    defer { allDefaults.removePersistentDomain(forName: allSuite) }
    #expect(allWorkspace.tabs[0].contentDetectedFormat == .json)
    #expect(allWorkspace.applyAllInOpenTabs() == 1)
    #expect(allWorkspace.tabs[0].content == html)
    #expect(allWorkspace.tabs[0].contentDetectedFormat == .html)

    let (singleWorkspace, singleDefaults, singleSuite) = preparedWorkspace("single")
    defer { singleDefaults.removePersistentDomain(forName: singleSuite) }
    #expect(singleWorkspace.tabs[0].contentDetectedFormat == .json)
    singleWorkspace.replaceActiveMatch()
    #expect(singleWorkspace.tabs[0].content == html)
    #expect(singleWorkspace.tabs[0].contentDetectedFormat == .html)
}

@Test("Shebang-Inhalt nutzt die Upstream-Erkennung (bash)")
@MainActor
func workspace_detectsShebang() throws {
    let suite = "fastra-langdetect-\(UUID().uuidString)"
    let defaults = testSuiteDefaults(named: suite)
    defer { defaults.removePersistentDomain(forName: suite) }

    let ws = Workspace(
        defaults: defaults,
        documentLanguageDetector: synchronousDocumentLanguageDetector()
    )
    let tab = EditorTab(title: Workspace.untitledBaseName, path: "—")
    ws.tabs = [tab]
    ws.activeTabID = tab.id

    ws.activeTabContent.wrappedValue = """
    #!/bin/bash
    set -euo pipefail
    echo "Sicherung läuft"
    """

    #expect(ws.tabs[0].contentDetectedLanguage?.id == .bash)
}

@Test("Manuelle Sprachwahl gewinnt und beendet die Automatik")
@MainActor
func workspace_manualOverrideStopsAutomatic() async throws {
    let suite = "fastra-langdetect-\(UUID().uuidString)"
    let defaults = testSuiteDefaults(named: suite)
    defer { defaults.removePersistentDomain(forName: suite) }

    let ws = Workspace(defaults: defaults)
    let tab = EditorTab(title: Workspace.untitledBaseName, path: "—")
    ws.tabs = [tab]
    ws.activeTabID = tab.id

    ws.setLanguageOverride(.swift)
    #expect(ws.tabs[0].languageOverride == .swift)
    #expect(!Workspace.isEligibleForContentDetection(ws.tabs[0]))

    // Ein JSON-Paste darf die manuelle Wahl nicht mehr ändern.
    ws.activeTabContent.wrappedValue =
        #"{"name": "Fastra", "version": 21, "aktiv": true}"#
    try await Task.sleep(nanoseconds: 300_000_000)
    #expect(ws.tabs[0].contentDetectedLanguage == nil)
    #expect(ws.tabs[0].languageOverride == .swift)
}

// Programmgesteuerte Ersetzungen müssen die Formatanalyse erzwingen.
// Die Tipp-Drossel kann bei ähnlich langen Inhalten `.none` liefern und
// würde Sprache und Hervorhebung trotz vollständigem Formatwechsel beibehalten.
@Test("Dateibezogene Ersetzungen erkennen das neue Dokumentformat")
@MainActor
func workspace_bufferReplacementsForceLanguageDetection() throws {
    let json = #"{"name":"Fastra","enabled":true,"count":21}"#
    let html = "<!DOCTYPE html><html><body>Fastra21</body></html>"
    // Vorbedingung des Regressionsfalls: kleine Längenänderung ungleich null.
    // Nur dafür lieferte die Tipp-Drossel `.none`; bei größerem Unterschied
    // hätte auch der ungezwungene Weg analysiert.
    let delta = abs(html.count - json.count)
    try #require(delta > 0 && delta < Detection.substantialChangeThreshold)

    func preparedWorkspace(_ suffix: String) -> (Workspace, UserDefaults, String) {
        let suite = "fastra-langdetect-buffer-replace-\(suffix)-\(UUID().uuidString)"
        let defaults = testSuiteDefaults(named: suite)
        let workspace = Workspace(
            defaults: defaults,
            documentLanguageDetector: synchronousDocumentLanguageDetector())
        let tab = EditorTab(
            title: Workspace.untitledBaseName, path: "—", content: json)
        workspace.tabs = [tab]
        workspace.activeTabID = tab.id
        workspace.scope = .file
        workspace.scheduleLanguageDetection(
            tabID: tab.id, oldLength: 0, newLength: json.count)
        workspace.findPattern = json
        workspace.replacePattern = html
        workspace.useRegex = false
        workspace.caseSensitive = true
        let found = BufferSearch.find(
            in: json, options: workspace.currentSearchOptions)
        workspace.bufferMatches = found.matches
        workspace.bufferTotalMatches = found.totalMatches
        workspace.bufferResultsWereCapped = found.wasCapped
        publishPreparedSearchResults(workspace)
        return (workspace, defaults, suite)
    }

    // „Alle ersetzen" im Datei-Scope.
    let (allWorkspace, allDefaults, allSuite) = preparedWorkspace("all")
    defer { allDefaults.removePersistentDomain(forName: allSuite) }
    #expect(allWorkspace.tabs[0].contentDetectedFormat == .json)
    #expect(allWorkspace.applyAllInActiveBuffer())
    #expect(allWorkspace.tabs[0].content == html)
    #expect(allWorkspace.tabs[0].contentDetectedFormat == .html)

    // Einzel-Ersetzen des aktiven Treffers.
    let (singleWorkspace, singleDefaults, singleSuite) = preparedWorkspace("single")
    defer { singleDefaults.removePersistentDomain(forName: singleSuite) }
    #expect(singleWorkspace.tabs[0].contentDetectedFormat == .json)
    singleWorkspace.replaceActiveMatch()
    #expect(singleWorkspace.tabs[0].content == html)
    #expect(singleWorkspace.tabs[0].contentDetectedFormat == .html)
}
