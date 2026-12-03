// FolderSearchTests.swift
//
// Sichert die Folder-Scope-Suche ab. Reproduzierbarer kleiner Korpus
// pro Test (eigenes Temp-Verzeichnis), damit Tests parallel laufen
// können ohne sich gegenseitig zu sehen.

import Testing
import Foundation
@testable import Fastra

@Test("Ordnersuche und Apply überspringen dieselben Nullbyte-Dateien wie der Editor")
func folderSearchAndApplyRejectBinaryContent() throws {
    let corpus = try FolderCorpus()
    for (index, bytes) in [
        Data("foo".utf8) + Data(repeating: 65, count: 8192) + Data([0]),
        Data([0xEF, 0xBB, 0xBF]) + Data("foo".utf8) + Data([0]),
    ].enumerated() {
        let url = try corpus.writeRaw("binary-\(index).txt", bytes)
        let options = SearchOptions(find: "foo", replace: "bar", isRegex: false)
        let result = FolderSearch.searchOneFile(at: url, options: options)
        #expect(result.skipped == .binary)
        #expect(result.matches.isEmpty)
        #expect(try FileLoader.load(url: url).displayMode == .hex)
        #expect(ApplyEngine.plan(files: [url], options: options).files.first?.skipped == .binary)
    }
}

// MARK: - Mini-Korpus für Folder-Tests

private final class FolderCorpus {
    let root: URL
    init() throws {
        root = testTemporaryDirectory()
            .appendingPathComponent("fastra-folder-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    }
    deinit { try? FileManager.default.removeItem(at: root) }

    @discardableResult
    func write(_ name: String, _ content: String, encoding: String.Encoding = .utf8,
               in subfolder: String? = nil) throws -> URL {
        let dir = subfolder.map { root.appendingPathComponent($0, isDirectory: true) } ?? root
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent(name)
        try content.data(using: encoding)!.write(to: url)
        return url
    }

    @discardableResult
    func writeRaw(_ name: String, _ bytes: Data, in subfolder: String? = nil) throws -> URL {
        let dir = subfolder.map { root.appendingPathComponent($0, isDirectory: true) } ?? root
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent(name)
        try bytes.write(to: url)
        return url
    }
}

private func makeRipgrepStub(_ body: String) throws -> URL {
    let directory = testTemporaryDirectory()
        .appendingPathComponent("fastra-rg-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: directory,
                                            withIntermediateDirectories: true)
    let script = directory.appendingPathComponent("rg-fixture")
    try Data(("#!/bin/sh\n" + body + "\n").utf8).write(to: script)
    try FileManager.default.setAttributes([.posixPermissions: 0o700],
                                          ofItemAtPath: script.path)
    return script
}

private final class CancellationCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var checks = 0
    private let cancelAfter: Int

    init(cancelAfter: Int) { self.cancelAfter = cancelAfter }

    func shouldCancel() -> Bool {
        lock.lock(); defer { lock.unlock() }
        checks += 1
        return checks >= cancelAfter
    }

    var value: Int {
        lock.lock(); defer { lock.unlock() }
        return checks
    }
}

// MARK: - File-Type-Filter

@Test("Filter .all lässt alles durch, auch Endungen wie .bin")
func filter_allAcceptsAnything() {
    let url = URL(fileURLWithPath: "/tmp/test.bin")
    #expect(FolderSearch.passesFilter(url: url, filter: .all) == true)
}

@Test("Filter .knownText lässt bekannte Text-Endungen durch")
func filter_knownTextAcceptsTextExts() {
    for ext in ["txt", "md", "swift", "json", "csv", "yaml"] {
        let url = URL(fileURLWithPath: "/tmp/x.\(ext)")
        #expect(FolderSearch.passesFilter(url: url, filter: .knownText) == true, "\(ext) sollte durchgehen")
    }
}

@Test("Filter .knownText lehnt Binär-Endungen und nackte Dateien ab")
func filter_knownTextRejectsBinary() {
    for ext in ["pdf", "png", "jpg", "zip", "exe", "dmg"] {
        let url = URL(fileURLWithPath: "/tmp/x.\(ext)")
        #expect(FolderSearch.passesFilter(url: url, filter: .knownText) == false, "\(ext) sollte rausfliegen")
    }
    let noExt = URL(fileURLWithPath: "/tmp/Makefile")
    #expect(FolderSearch.passesFilter(url: noExt, filter: .knownText) == false)
}

@Test("Filter ist case-insensitive bei der Endung")
func filter_caseInsensitiveExt() {
    let upper = URL(fileURLWithPath: "/tmp/README.MD")
    #expect(FolderSearch.passesFilter(url: upper, filter: .knownText) == true)
}

// MARK: - Empty / ungültiges Pattern

@Test("Leerer Find-String → leeres Ergebnis")
func find_emptyPatternIsEmpty() throws {
    let c = try FolderCorpus()
    try c.write("a.txt", "foo bar")
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "", replace: "x"))
    #expect(r.perFile.isEmpty)
    #expect(r.invalidPatternMessage == nil)
}

@Test("Ungültige RegEx → invalidPatternMessage, kein perFile-Lauf")
func find_invalidPatternAborts() throws {
    let c = try FolderCorpus()
    try c.write("a.txt", "foo bar")
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "(unbalanced", replace: "x", isRegex: true))
    #expect(r.invalidPatternMessage != nil)
    #expect(r.perFile.isEmpty)
}

// MARK: - Trefferzählung über mehrere Dateien

@Test("Treffer werden über mehrere Dateien gefunden und gezählt")
func find_countsAcrossFiles() throws {
    let c = try FolderCorpus()
    try c.write("a.txt", "foo bar foo")
    try c.write("b.md",  "irgendwas foo hier")
    try c.write("c.json", "{\"x\": \"keine\"}")
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false, caseSensitive: true))
    #expect(r.filesWithMatches.count == 2)
    #expect(r.totalMatches == 3)
}

@Test("Rekursion in Unterordner funktioniert")
func find_recursesIntoSubfolders() throws {
    let c = try FolderCorpus()
    try c.write("top.txt", "foo")
    try c.write("nested.txt", "foo foo", in: "sub1")
    try c.write("deeper.txt", "foo", in: "sub1/sub2")
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false))
    #expect(r.totalMatches == 4)
}

@Test("Gebündeltes ripgrep liefert auch mehr Ausgaben als ein Pipe-Puffer")
func serialRunnerIntegrationRipgrepEnumerationDrainsLargeOutput() throws {
    let c = try FolderCorpus()
    // 2.000 absolute Pfade liegen deutlich über einem üblichen 64-KiB-Puffer.
    // Der Test schützt gegen den früheren Deadlock „Prozess wartet auf Pipe,
    // Aufrufer wartet auf Prozessende“.
    for index in 0..<2_000 {
        try c.write("entry-\(index).txt", "needle", in: "many")
    }
    let files = try RipgrepFileEnumerator.files(in: c.root)
    #expect(files.count == 2_000)
}

@Test("ripgrep leert stdout und stderr gleichzeitig")
func serialRunnerIntegrationRipgrepEnumerationDrainsBothPipes() throws {
    let c = try FolderCorpus()
    let fixture = try makeRipgrepStub("""
    i=0
    while [ "$i" -lt 4000 ]; do
      printf '%s/generated-%s.txt\\0' "$6" "$i"
      printf 'diagnostic-%s-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\\n' "$i" >&2
      i=$((i + 1))
    done
    """)
    defer { try? FileManager.default.removeItem(at: fixture.deletingLastPathComponent()) }

    // Großzügige Frist für 4000 Shell-`printf` unter paralleler Last.
    // Ein echter Pipe-Deadlock überschreitet auch 60 s.
    let files = try RipgrepFileEnumerator.files(in: c.root,
                                                 executableURL: fixture,
                                                 timeout: 60)
    #expect(files.count == 4_000)
}

@Test("ripgrep-Timeout liefert keine partielle Dateiliste")
func serialRunnerIntegrationRipgrepEnumerationTimesOutExplicitly() throws {
    let c = try FolderCorpus()
    let fixture = try makeRipgrepStub("sleep 5")
    defer { try? FileManager.default.removeItem(at: fixture.deletingLastPathComponent()) }

    do {
        _ = try RipgrepFileEnumerator.files(in: c.root,
                                            executableURL: fixture,
                                            timeout: 0.05)
        Issue.record("Timeout wurde fälschlich als vollständige Dateiliste akzeptiert")
    } catch let failure as RipgrepFileEnumerator.Failure {
        #expect(failure == .timedOut)
    }
}

@Test("ripgrep-Exit 1 ohne Ausgabe bedeutet einen gültigen leeren Ordner")
func serialRunnerIntegrationRipgrepEnumerationAcceptsEmptyDirectory() throws {
    let c = try FolderCorpus()
    let fixture = try makeRipgrepStub("exit 1")
    defer { try? FileManager.default.removeItem(at: fixture.deletingLastPathComponent()) }

    let files = try RipgrepFileEnumerator.files(in: c.root,
                                                 executableURL: fixture)
    #expect(files.isEmpty)
}

@Test("ripgrep-Ausgabelimit liefert keine gekürzte Dateiliste")
func serialRunnerIntegrationRipgrepEnumerationRejectsTruncatedStdout() throws {
    let c = try FolderCorpus()
    let fixture = try makeRipgrepStub("""
    i=0
    while [ "$i" -lt 100 ]; do
      printf '%s/a-very-long-generated-file-name-%s.txt\\0' "$6" "$i"
      i=$((i + 1))
    done
    """)
    defer { try? FileManager.default.removeItem(at: fixture.deletingLastPathComponent()) }

    do {
        _ = try RipgrepFileEnumerator.files(
            in: c.root, executableURL: fixture,
            outputLimit: GitOutputLimit(stdoutBytes: 64, stderrBytes: 64))
        Issue.record("Gekürztes stdout wurde fälschlich als vollständige Dateiliste akzeptiert")
    } catch let failure as RipgrepFileEnumerator.Failure {
        #expect(failure == .outputLimit)
    }
}

@Test("ripgrep-Abbruch beendet den Prozess ohne Fallback-Vollscan")
func serialRunnerIntegrationRipgrepEnumerationCancelsProcess() throws {
    let c = try FolderCorpus()
    let fixture = try makeRipgrepStub("while :; do sleep 1; done")
    let counter = CancellationCounter(cancelAfter: 3)
    defer { try? FileManager.default.removeItem(at: fixture.deletingLastPathComponent()) }

    do {
        _ = try RipgrepFileEnumerator.files(in: c.root,
                                            executableURL: fixture,
                                            timeout: 5,
                                            shouldCancel: { counter.shouldCancel() })
        Issue.record("Abbruch wurde fälschlich als vollständige Dateiliste akzeptiert")
    } catch let failure as RipgrepFileEnumerator.Failure {
        #expect(failure == .cancelled)
        #expect(counter.value >= 3)
    }
}

@Test("Ordnersuche reicht das Abbruchsignal bis in Enumeration und Dateiloop")
func folderSearchPropagatesCancellation() throws {
    let c = try FolderCorpus()
    try c.write("a.txt", String(repeating: "kein Treffer\n", count: 20_000))
    let counter = CancellationCounter(cancelAfter: 4)

    let result = FolderSearch.find(
        in: [c.root], filter: .knownText,
        options: SearchOptions(find: "NADEL", replace: "", isRegex: false),
        shouldCancel: { counter.shouldCancel() })

    #expect(counter.value >= 4)
    #expect(result == .empty)
}

// MARK: - Binär-Schutz

@Test("Binärdateien werden mit Grund .binary übersprungen, NICHT durchsucht")
func find_skipsBinariesEvenInAllFilter() throws {
    let c = try FolderCorpus()
    // Binärdatei mit ".txt"-Endung, um den Filter zu umgehen — die
    // Binär-Heuristik muss sie trotzdem fangen.
    try c.writeRaw("trojan.txt",
                   Data([0x66, 0x6F, 0x6F, 0x00, 0x66, 0x6F, 0x6F])) // "foo\0foo"
    try c.write("plain.txt", "foo")
    let r = FolderSearch.find(in: [c.root], filter: .all,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false))
    let trojan = r.perFile.first { $0.url.lastPathComponent == "trojan.txt" }
    let plain = r.perFile.first { $0.url.lastPathComponent == "plain.txt" }
    #expect(trojan?.skipped == .binary)
    #expect(trojan?.matches.isEmpty == true)
    #expect(plain?.matches.count == 1)
}

// MARK: - Encoding-Vielfalt

@Test("Latin-1- und UTF-8-Dateien werden gleichermaßen durchsucht")
func find_handlesMultipleEncodings() throws {
    let c = try FolderCorpus()
    try c.write("u.txt", "Müller", encoding: .utf8)
    try c.write("l.txt", "Müller", encoding: .isoLatin1)
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "Müller", replace: "X",
                                                     isRegex: false))
    #expect(r.totalMatches == 2)
}

@Test("UTF-32 LE/BE werden mit Vierbyte-BOM symmetrisch durchsucht")
func find_handlesUtf32BothEndiannesses() throws {
    let c = try FolderCorpus()
    let variants: [(String.Encoding, Data, String)] = [
        (.utf32LittleEndian, Data([0xFF, 0xFE, 0x00, 0x00]), "le.txt"),
        (.utf32BigEndian, Data([0x00, 0x00, 0xFE, 0xFF]), "be.txt"),
    ]
    for (encoding, bom, name) in variants {
        var bytes = bom
        bytes.append(try #require("Hallo UTF-32".data(using: encoding)))
        try c.writeRaw(name, bytes)
    }
    let result = FolderSearch.find(
        in: [c.root], filter: .knownText,
        options: SearchOptions(find: "UTF-32", replace: "Unicode",
                               isRegex: false, caseSensitive: true))
    #expect(result.totalMatches == 2)
    #expect(result.filesWithMatches.count == 2)
    #expect(result.filesWithMatches.allSatisfy { $0.skipped == nil })
}

@Test("Windows-1252-Anführungszeichen sind in der Ordnersuche erreichbar")
func find_detectsWindows1252BeforeLatin1() throws {
    let c = try FolderCorpus()
    try c.write("cp1252.txt", "„Treffer“ und 10 €", encoding: .windowsCP1252)
    let result = FolderSearch.find(
        in: [c.root], filter: .knownText,
        options: SearchOptions(find: "„Treffer“", replace: "gefunden",
                               isRegex: false, caseSensitive: true))
    #expect(result.totalMatches == 1)
    #expect(result.filesWithMatches.first?.matches.first?.matchText == "„Treffer“")
}

// MARK: - Filter wirkt vorm Lesen

@Test("Dateien mit nicht-erlaubter Endung tauchen nicht im Ergebnis auf")
func find_filterDropsFilesPreLoad() throws {
    let c = try FolderCorpus()
    try c.write("y.txt", "foo")
    try c.write("z.pdf", "foo")  // Pseudo-PDF, würde sonst gematched
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false))
    #expect(r.perFile.count == 1)
    #expect(r.perFile.first?.url.lastPathComponent == "y.txt")
}

// MARK: - maxMatches-Kappung (pro Datei)

@Test("maxResultsPerFile kappt die Trefferliste pro Datei")
func find_capsMatchesPerFile() throws {
    let c = try FolderCorpus()
    try c.write("many.txt", String(repeating: "foo\n", count: 100))
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false),
                              maxResultsPerFile: 10)
    #expect(r.perFile.first?.matches.count == 10)
}

// MARK: - Gesamt-Cap (maxTotalMatches)

@Test("Gesamt-Cap löst aus wenn Treffer > cap → wasCapped == true, Anzahl ≤ cap")
func find_totalCap_triggers() throws {
    // Corpus: eine einzige Datei mit 50 "foo"-Vorkommen, Cap auf 10 gesetzt.
    // Der Cap muss greifen, da die eine Datei 50 > 10 Treffer liefert.
    let c = try FolderCorpus()
    try c.write("many.txt", String(repeating: "foo\n", count: 50))
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false),
                              maxResultsPerFile: 5000,
                              maxTotalMatches: 10)
    // Cap muss ausgelöst haben.
    #expect(r.wasCapped == true)
    // Materialisiert wird höchstens der Cap (Speicher-/Arbeitsschutz).
    #expect(r.perFile.reduce(0) { $0 + $1.matches.count } <= 10)
    // `totalMatches` zählt alle 50 Treffer der Datei, auch bei gekappter
    // materialisierter Liste. `wasCapped` meldet deren Unvollständigkeit.
    #expect(r.totalMatches == 50)
    // Pattern-Fehler darf nicht gesetzt sein.
    #expect(r.invalidPatternMessage == nil)
}

@Test("Per-Datei-Cap: totalMatches zählt alle Treffer, Liste bleibt gekappt")
func find_perFileCap_reportsTrueTotal() throws {
    // Eine Datei mit 8000 Treffern, Pro-Datei-Cap 5000, Gesamt-Cap weit darüber.
    // Vor dem Fix zeigte totalMatches die materialisierten 5000 (Undercount);
    // jetzt den wahren Count 8000. matches bleibt auf 5000 begrenzt (UI-Speicher).
    let c = try FolderCorpus()
    try c.write("many.txt", String(repeating: "foo\n", count: 8000))
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false),
                              maxResultsPerFile: 5000,
                              maxTotalMatches: 100_000)
    #expect(r.perFile.first?.matches.count == 5000)
    #expect(r.perFile.first?.totalMatches == 8000)
    #expect(r.totalMatches == 8000)
    #expect(r.wasCapped == false)  // Gesamt-Cap nicht ausgelöst
}

@Test("Gesamt-Cap löst NICHT aus wenn Treffer ≤ cap → wasCapped == false")
func find_totalCap_doesNotTriggerBelowCap() throws {
    // Corpus: fünf Treffer insgesamt, Cap auf 100 gesetzt → kein Kappen.
    let c = try FolderCorpus()
    try c.write("a.txt", "foo foo foo")   // 3 Treffer
    try c.write("b.txt", "foo foo")       // 2 Treffer
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false),
                              maxResultsPerFile: 5000,
                              maxTotalMatches: 100)
    #expect(r.wasCapped == false)
    #expect(r.totalMatches == 5)
}

@Test("Gesamt-Cap zeigt sieben Treffer aus zwei vollständig gezählten Dateien",
      arguments: [false, true])
func find_totalCap_breaksAcrossFiles(_ directFiles: Bool) throws {
    let c = try FolderCorpus()
    let files = try ["a.txt", "b.txt", "c.txt"].map {
        try c.write($0, "foo foo foo foo foo")
    }
    // Gleicher Vertrag für einen Ordner und ein Set einzelner Dateien.
    // Die letzte gelesene Datei wird vollständig gezählt, ihre sichtbare
    // Liste erhält aber nur die zwei noch verfügbaren Plätze.
    let r = FolderSearch.find(in: directFiles ? files : [c.root], filter: .knownText,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false),
                              maxResultsPerFile: 5000,
                              maxTotalMatches: 7)
    #expect(r.wasCapped)
    #expect(r.totalMatches == 10)
    #expect(r.filesWithMatches.count == 2)
    #expect(r.filesWithMatches.map { $0.matches.count } == [5, 2])
    #expect(r.filesWithMatches.allSatisfy { $0.totalMatches == 5 })
}

@Test("Gesamt-Cap zählt alle Per-Datei-Treffer statt der gekappten Liste")
func find_totalCap_usesTrueCountAcrossFiles() throws {
    // Zwei Dateien mit je 6 echten Treffern, Pro-Datei-Cap 3, Gesamt-Cap 5.
    // Die erste Datei überschreitet mit ihrem wahren Count (6) bereits den
    // Gesamt-Cap (5) → die zweite Datei darf nie gelesen werden.
    // Vor dem Fix zählte der Cap nur die materialisierten 3 Treffer
    // (3 < 5) und las die zweite Datei fälschlich noch mit.
    let c = try FolderCorpus()
    try c.write("a.txt", "foo foo foo foo foo foo")  // 6 echte Treffer
    try c.write("b.txt", "foo foo foo foo foo foo")  // 6 echte Treffer
    let r = FolderSearch.find(in: [c.root], filter: .knownText,
                              options: SearchOptions(find: "foo", replace: "X",
                                                     isRegex: false),
                              maxResultsPerFile: 3,
                              maxTotalMatches: 5)
    #expect(r.wasCapped == true)
    // Nur eine Datei im Ergebnis — egal welche die Enumeration zuerst
    // liefert (beide sind identisch aufgebaut, der Test ist reihenfolge-fest).
    #expect(r.perFile.count == 1)
    // Der wahre Count der einen gelesenen Datei wird gemeldet …
    #expect(r.totalMatches == 6)
    // … materialisiert bleibt die Liste auf den Pro-Datei-Cap begrenzt.
    #expect(r.perFile.first?.matches.count == 3)
}

@Test("Ordnersuche meldet Dateien über der navigierbaren Editorgrenze als zu groß")
func folderSearchRejectsFilesThatOnlyChunkedEditorCouldOpen() throws {
    let url = testTemporaryDirectory().appendingPathComponent(
        "fastra-folder-large-\(UUID().uuidString).txt")
    FileManager.default.createFile(atPath: url.path, contents: Data("Nadel".utf8))
    defer { try? FileManager.default.removeItem(at: url) }
    let handle = try FileHandle(forWritingTo: url)
    try handle.truncate(atOffset: FileLoader.largeFileThreshold + 1)
    try handle.close()

    let result = FolderSearch.searchOneFile(
        at: url,
        options: SearchOptions(find: "Nadel", replace: "", isRegex: false))

    #expect(result.skipped == .tooLarge)
    #expect(result.matches.isEmpty)
    #expect(result.snapshot == nil)
}

@Test("Projekt-Globs schließen Ordner rekursiv und Dateimuster aus")
func folderSearch_projectExclusions() throws {
    let c = try FolderCorpus()
    try c.write("artifact.txt", "NADEL", in: "build")
    try c.write("foo.generated.swift", "NADEL")
    try c.write("keep.swift", "NADEL")
    let result = FolderSearch.find(
        in: [c.root], filter: .knownText,
        options: SearchOptions(find: "NADEL", replace: "", isRegex: false),
        excludedPatterns: ["build", "*.generated.swift"], relativeTo: c.root
    )
    #expect(result.filesWithMatches.map { $0.url.lastPathComponent } == ["keep.swift"])
}

// MARK: - Projekt-Ausschlüsse

@Test("Punkt-Suffix .json ist exakt so wirksam wie *.json")
func pathExclusion_dotSuffixMatchesExtension() {
    let root = URL(fileURLWithPath: "/tmp/fastra-project")
    let json = root.appendingPathComponent("Project/Sources/folders.json")
    let text = root.appendingPathComponent("Project/Sources/folders.txt")

    #expect(PathExclusion.matches(json, patterns: [".json"], relativeTo: root))
    #expect(PathExclusion.matches(json, patterns: ["*.json"], relativeTo: root))
    #expect(!PathExclusion.matches(text, patterns: [".json"], relativeTo: root))
}

@Test(".git und userPreferences.* schließen passende Ordner samt Nachfahren aus")
func pathExclusion_componentPatternsExcludeTrees() {
    let root = URL(fileURLWithPath: "/tmp/fastra-project")
    let gitConfig = root.appendingPathComponent(".git/config")
    let preferenceFile = root.appendingPathComponent(
        "Project/Sources/userPreferences.4D/settings/value.txt"
    )

    #expect(PathExclusion.matches(gitConfig, patterns: [".git"], relativeTo: root))
    #expect(PathExclusion.matches(
        preferenceFile, patterns: ["userPreferences.*"], relativeTo: root
    ))
}

@Test("DerivedData, Slash-, Fragezeichen- und Doppelstern-Semantik bleiben erhalten")
func pathExclusion_pathGlobSemantics() {
    let root = URL(fileURLWithPath: "/tmp/fastra-project")
    let derived = root.appendingPathComponent(
        "Components/UTIL.4dbase/Contents/Project/DerivedData/methodAttributes.json"
    )
    let matching = root.appendingPathComponent("Project/Sources/deep/file1.txt")
    let wrongDigitCount = root.appendingPathComponent("Project/Sources/deep/file12.txt")

    #expect(PathExclusion.matches(
        derived, patterns: ["DerivedData"], relativeTo: root
    ))
    #expect(PathExclusion.matches(
        matching, patterns: ["Project/**/file?.txt"], relativeTo: root
    ))
    #expect(!PathExclusion.matches(
        wrongDigitCount, patterns: ["Project/**/file?.txt"], relativeTo: root
    ))
    #expect(!PathExclusion.matches(
        matching, patterns: ["Components/**"], relativeTo: root
    ))
}

@Test("Sichere Komponenten-Ausschlüsse reduzieren bereits die ripgrep-Dateiliste")
func serialRunnerIntegrationRipgrepEnumerationPushesDownSafeExclusions() throws {
    let c = try FolderCorpus()
    try c.write("keep.txt", "NADEL", in: "Sources")
    try c.write("generated.txt", "NADEL", in: "Project/DerivedData/cache")
    try c.write("folders.json", "NADEL", in: "Project/Sources")
    try c.write("setting.txt", "NADEL", in: "Project/userPreferences.4D/nested")

    let all = try RipgrepFileEnumerator.files(in: c.root)
    let reduced = try RipgrepFileEnumerator.files(
        in: c.root,
        excludedPatterns: ["DerivedData", ".json", "userPreferences.*"]
    )

    #expect(all.count == 4)
    #expect(reduced.map(\.lastPathComponent) == ["keep.txt"])
}

@Test("Unsichere ripgrep-Globs bleiben Kandidaten; Fastras Nachfilter entscheidet")
func folderSearchKeepsAuthoritativePostFilter() throws {
    let c = try FolderCorpus()
    try c.write("literal[.txt", "NADEL")
    try c.write("keep.txt", "NADEL")

    // `[` ist für Fastra ein Literal, für ripgrep aber Glob-Syntax. Das
    // Muster darf deshalb nicht vorab an rg gehen und dort mehr verwerfen
    // als Fastras verbindlicher Matcher.
    let enumerated = try RipgrepFileEnumerator.files(
        in: c.root, excludedPatterns: ["literal[.txt"]
    )
    #expect(enumerated.count == 2)

    let result = FolderSearch.find(
        in: [c.root], filter: .knownText,
        options: SearchOptions(find: "NADEL", replace: "", isRegex: false),
        excludedPatterns: ["literal[.txt"], relativeTo: c.root
    )
    #expect(result.filesWithMatches.map(\.url.lastPathComponent) == ["keep.txt"])
}

@Test("Datei-Set darf eine einzelne Datei als Suchwurzel enthalten")
func folderSearch_directFileRoot() throws {
    let c = try FolderCorpus()
    let file = try c.write("single.txt", "EINZEL")
    let result = FolderSearch.find(
        in: [file], filter: .knownText,
        options: SearchOptions(find: "EINZEL", replace: "", isRegex: false)
    )
    #expect(result.totalMatches == 1)
    // Der kanonische Ergebnis-Pfad löst Symlinks und `/var` auf, damit Apply
    // auf die echte Zieldatei schreibt.
    #expect(result.filesWithMatches.first?.url == file.canonicalFileURL)
}

@Test("Rekursive Ordnersuche veröffentlicht bereits die kanonische Datei-URL")
func folderSearch_recursiveResultCarriesCanonicalURL() throws {
    let c = try FolderCorpus()
    let file = try c.write("nested.txt", "KANONISCH", in: "Unterordner")

    let result = FolderSearch.find(
        in: [c.root], filter: .knownText,
        options: SearchOptions(find: "KANONISCH", replace: "", isRegex: false)
    )

    let found = try #require(result.filesWithMatches.first)
    #expect(found.url == file.canonicalFileURL)
    #expect(found.snapshot?.identity != nil,
            "Der UI-Guard braucht die im Worker gelesene Dateibasis")
}

@Test("Vorbereiteter SearchPlan gilt unverändert für alle Dateien eines Ordnerlaufs")
func folderSearch_reusesPreparedPlanAcrossFiles() throws {
    let c = try FolderCorpus()
    try c.write("first.txt", "ring, The")
    try c.write("second.txt", "book, the", in: "nested")
    let options = SearchOptions(
        find: "*, the", replace: "The *",
        isRegex: false, caseSensitive: false
    )
    let plan = try SearchPlan(options: options)

    let result = FolderSearch.find(
        in: [c.root], filter: .knownText, plan: plan
    )

    #expect(result.totalMatches == 2)
    #expect(result.filesWithMatches.flatMap(\.matches).map(\.replacedText).sorted()
            == ["The book", "The ring"])
    #expect(result.filesWithMatches.allSatisfy { $0.searchOptions == options })
}

@Test("Überlappende Datei-Set-Wurzeln liefern jede Datei nur einmal")
func folderSearch_deduplicatesOverlappingRoots() throws {
    let c = try FolderCorpus()
    let sources = c.root.appendingPathComponent("Sources")
    let file = try c.write("main.swift", "EINMAL", in: "Sources")
    let result = FolderSearch.find(
        in: [c.root, sources, file], filter: .knownText,
        options: SearchOptions(find: "EINMAL", replace: "", isRegex: false)
    )
    #expect(result.totalMatches == 1)
    #expect(result.filesWithMatches.count == 1)
}

@Test("Paketinhalt bleibt rekursiv verborgen, aber als explizite Datei suchbar")
func folderSearch_explicitFileDoesNotInheritPackageExclusion() throws {
    let c = try FolderCorpus()
    let file = try c.write("source.txt", "NADEL", in: "Fixture.app/Contents")
    let options = SearchOptions(find: "NADEL", replace: "", isRegex: false)
    let recursive = FolderSearch.find(in: [c.root], filter: .knownText, options: options)
    #expect(recursive.filesWithMatches.isEmpty)
    let explicit = FolderSearch.find(in: [file], filter: .knownText, options: options)
    #expect(explicit.totalMatches == 1)
    #expect(explicit.filesWithMatches.first?.url == file.canonicalFileURL)
}

@Test("Typfilter, Projekt-Ausschluss, Pakete und neue Binärdateien bleiben bei der Freigabe ausgeschlossen")
func folderSearchBasisRespectsExclusions() throws {
    let corpus = try FolderCorpus()
    try corpus.write("hit.txt", "foo")
    let options = SearchOptions(find: "foo", replace: "bar", isRegex: false)
    let result = FolderSearch.find(in: [corpus.root], filter: .knownText, options: options,
                                   excludedPatterns: ["Excluded"], relativeTo: corpus.root)
    let basis = try #require(result.sourceBasis)
    try corpus.write("extension.bin", "foo")
    try corpus.write("ignored.txt", "foo", in: "Excluded")
    try corpus.write("packaged.txt", "foo", in: "Fixture.app/Contents")
    let binary = try corpus.writeRaw("binary.txt", Data([0, 1, 2]))
    try basis.validate(shouldCancel: { false })

    try Data("foo".utf8).write(to: binary, options: .atomic)
    #expect(throws: FolderSearch.SourceBasis.Failure.changed) {
        try basis.validate(shouldCancel: { false })
    }
}

@Test("Explizite Datei-Set-Links bleiben an ihr aufgelöstes Ziel gebunden")
func folderSearchBasisRejectsChangedFileSetLink() throws {
    let corpus = try FolderCorpus()
    let first = try corpus.write("first.txt", "foo")
    let second = try corpus.write("second.txt", "foo")
    let link = corpus.root.appendingPathComponent("explicit.txt")
    try FileManager.default.createSymbolicLink(at: link, withDestinationURL: first)
    let options = SearchOptions(find: "foo", replace: "bar", isRegex: false)
    let result = FolderSearch.find(in: [link], filter: .knownText, options: options)
    #expect(result.filesWithMatches.first?.snapshot?.identity == FileIdentity(url: first))
    #expect(result.totalMatches == 1)
    let basis = try #require(result.sourceBasis)
    try basis.validate(shouldCancel: { false })

    try FileManager.default.removeItem(at: link)
    try FileManager.default.createSymbolicLink(at: link, withDestinationURL: second)
    #expect(throws: FolderSearch.SourceBasis.Failure.changed) {
        try basis.validate(shouldCancel: { false })
    }
}

@Test("Auch Binärdateien nutzen das Lesebudget. Frist und Abbruch stoppen die Prüfung")
func folderSearchBasisValidationBounds() throws {
    let corpus = try FolderCorpus()
    try corpus.write("hit.txt", "foo")
    let options = SearchOptions(find: "foo", replace: "bar", isRegex: false)
    let result = FolderSearch.find(in: [corpus.root], filter: .knownText, options: options)
    let basis = try #require(result.sourceBasis)
    for name in ["bin-a.txt", "bin-b.txt"] {
        let url = try corpus.writeRaw(name, Data([0]))
        let handle = try FileHandle(forWritingTo: url)
        defer { try? handle.close() }
        try handle.truncate(atOffset: FileLoader.largeFileThreshold / 2 + 128)
    }
    #expect(throws: FolderSearch.SourceBasis.Failure.limit) {
        try basis.validate(shouldCancel: { false })
    }
    #expect(throws: FolderSearch.SourceBasis.Failure.timedOut) {
        try basis.validate(deadline: 0, shouldCancel: { false })
    }
    #expect(throws: CancellationError.self) {
        try basis.validate(shouldCancel: { true })
    }
}

@Test("Gespeicherte Ordnersuche sperrt einen gleichnamigen Austausch auch nach der Vorschau")
func savedFolderSelectionRejectsReplacedMember() throws {
    let corpus = try FolderCorpus()
    let hit = try corpus.write("a.txt", "cat\n", in: "first")
    let neutral = try corpus.write("b.txt", "neutral\n", in: "second")
    let first = hit.deletingLastPathComponent()
    let second = neutral.deletingLastPathComponent()
    let members = try SavedSearchFolder.capture([first, second])
    let plan = try SearchPlan(options: SearchOptions(find: "cat", replace: "dog", isRegex: false))
    func search() -> FolderSearch.Result {
        FolderSearch.find(in: members.map(\.url), filter: .knownText, plan: plan, savedFolders: members)
    }
    let initial = search()
    #expect(initial.totalMatches == 1)
    let basis = try #require(initial.sourceBasis)
    try basis.validate(shouldCancel: { false })

    try FileManager.default.moveItem(at: second, to: corpus.root.appendingPathComponent("moved"))
    #expect(search().invalidPatternMessage != nil)
    try corpus.write("b.txt", "neutral\n", in: "second")
    let replaced = search()
    #expect(replaced.invalidPatternMessage != nil)
    #expect(replaced.perFile.isEmpty)
    #expect(throws: FolderSearch.SourceBasis.Failure.changed) {
        try basis.validate(shouldCancel: { false })
    }
    #expect(try String(contentsOf: hit, encoding: .utf8) == "cat\n")
}

@Test("Gespeicherte Trefferdateien weiten eine Folgesuche nie auf den Ordner aus")
func savedMatchingFilesKeepTheirExactPaths() throws {
    let corpus = try FolderCorpus()
    let selected = try corpus.write("a.txt", "cat\n")
    try corpus.write("later.txt", "cat\n")
    let plan = try SearchPlan(options: SearchOptions(find: "cat", replace: "dog", isRegex: false))
    let canonical = selected.canonicalFileURL
    func search() -> FolderSearch.Result {
        FolderSearch.find(in: [canonical], filter: .knownText, plan: plan, requiresSavedFiles: true)
    }
    #expect(search().filesWithMatches.map(\.url) == [canonical])
    try FileManager.default.moveItem(at: selected, to: corpus.root.appendingPathComponent("moved.txt"))
    try corpus.write("new.txt", "cat\n", in: "a.txt")
    #expect(search().invalidPatternMessage != nil)
    #expect(search().perFile.isEmpty)
}
