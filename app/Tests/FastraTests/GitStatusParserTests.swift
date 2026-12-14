import Foundation
import Testing
@testable import Fastra

private func porcelain(_ records: String...) -> Data {
    porcelain(records)
}

private func porcelain(_ records: [String]) -> Data {
    var data = Data()
    for record in records {
        data.append(Data(record.utf8))
        data.append(0)
    }
    return data
}

private func ordinary(_ xy: String, _ path: String) -> String {
    "1 \(xy) N... 100644 100644 100644 aaaaaaa bbbbbbb \(path)"
}

@Suite("Git-Status Porcelain v2")
struct GitStatusParserTests {
    @Test("Argumente fordern NUL-sicheres Porcelain v2 mit Branchdaten")
    func arguments() {
        #expect(GitStatusParser.arguments.contains("--porcelain=v2"))
        #expect(GitStatusParser.arguments.contains("--branch"))
        #expect(GitStatusParser.arguments.contains("--untracked-files=normal"))
        #expect(GitStatusParser.arguments.contains("-z"))
    }

    @Test("Branch, exakter HEAD, Upstream und Ahead/Behind")
    func branchAheadBehind() {
        let summary = GitStatusParser.parse(porcelain(
            "# branch.oid 0123456789abcdef",
            "# branch.head feature/überblick",
            "# branch.upstream origin/feature/überblick",
            "# branch.ab +2 -3"
        ))
        #expect(summary.branch == "feature/überblick")
        #expect(summary.headOID == "0123456789abcdef")
        #expect(summary.upstream == "origin/feature/überblick")
        #expect(summary.ahead == 2)
        #expect(summary.behind == 3)
        #expect(!summary.isDetached)
    }

    @Test("Branch ohne Upstream hat keine erfundenen Zähler")
    func branchWithoutUpstream() {
        let summary = GitStatusParser.parse(porcelain(
            "# branch.oid abc", "# branch.head main"
        ))
        #expect(summary.branch == "main")
        #expect(summary.upstream == nil)
        #expect(summary.ahead == 0)
        #expect(summary.behind == 0)
    }

    @Test("Repository ohne Commit behält Branch und hat keine HEAD-OID")
    func unbornBranch() {
        let summary = GitStatusParser.parse(porcelain(
            "# branch.oid (initial)", "# branch.head main"
        ))
        #expect(summary.branch == "main")
        #expect(summary.headOID == nil)
    }

    @Test("Detached HEAD wird unabhängig von Decorations erkannt")
    func detachedHead() {
        let summary = GitStatusParser.parse(porcelain(
            "# branch.oid deadbeef", "# branch.head (detached)"
        ))
        #expect(summary.branch == nil)
        #expect(summary.isDetached)
        #expect(summary.headOID == "deadbeef")
    }

    @Test("Dateizustände bleiben nach Index und Arbeitsbaum getrennt")
    func fileStates() {
        let summary = GitStatusParser.parse(porcelain(
            ordinary(".M", "app/geändert.swift"),
            "? neu.txt",
            ordinary("A.", "gestaged.swift"),
            ordinary(".D", "gelöscht.swift"),
            ordinary("MM", "beides.swift")
        ))
        #expect(summary.entries["app/geändert.swift"] == .modified)
        #expect(summary.entries["neu.txt"] == .untracked)
        #expect(summary.entries["gestaged.swift"] == .added)
        #expect(summary.entries["gelöscht.swift"] == .deleted)
        #expect(summary.changes.last?.staged == .modified)
        #expect(summary.changes.last?.unstaged == .modified)
    }

    @Test("Rename hält NUL-getrennten Ziel- und Quellpfad")
    func renamed() {
        let summary = GitStatusParser.parse(porcelain(
            "2 R. N... 100644 100644 100644 aaaaaaa bbbbbbb R100 neu\tname.swift",
            "alt\nname.swift"
        ))
        #expect(summary.entries["neu\tname.swift"] == .renamed)
        #expect(summary.entries["alt\nname.swift"] == nil)
        #expect(summary.changes == [GitChange(path: "neu\tname.swift",
                                             originalPath: "alt\nname.swift",
                                             staged: .renamed, unstaged: nil)])
    }

    @Test("Unmerged-Datensatz wird als Konflikt erkannt")
    func conflict() {
        let record = "u UU N... 100644 100644 100644 100644 aaaaaaa bbbbbbb ccccccc streit.swift"
        let summary = GitStatusParser.parse(porcelain(record))
        #expect(summary.entries["streit.swift"] == .conflicted)
        #expect(summary.changes[0].unstaged == .conflicted)
    }

    @Test("Leerzeichen, Nicht-ASCII, Tab und Zeilenumbruch bleiben unverändert")
    func unusualPaths() {
        let paths = ["ordner/mit leer.txt", "grüße/東京.txt", "tab\tdatei", "zeile\ndatei"]
        let summary = GitStatusParser.parse(porcelain(paths.map { ordinary(".M", $0) }))
        #expect(Set(summary.entries.keys) == Set(paths))
        #expect(summary.changes.map(\.path) == paths)
    }

    @Test("Leere Ausgabe ergibt leeren Summary")
    func empty() {
        #expect(GitStatusParser.parse(Data()) == GitStatusSummary.empty)
    }

    @Test("Ungültige UTF-8-Pfade bleiben roh eindeutig und sind nicht adressierbar")
    func invalidUTF8Paths() {
        let prefix = Data("1 .M N... 100644 100644 100644 aaaaaaa bbbbbbb ".utf8)
        var output = Data()
        output.append(prefix); output.append(contentsOf: [0xff]); output.append(0)
        output.append(prefix); output.append(contentsOf: [0xfe]); output.append(0)

        let summary = GitStatusParser.parse(output)
        #expect(summary.changes.count == 2)
        #expect(summary.changes[0].path == summary.changes[1].path)
        #expect(summary.changes[0].id != summary.changes[1].id)
        #expect(summary.changes.allSatisfy { !$0.isPathActionable })
        #expect(summary.changes.allSatisfy { $0.actionPath == nil })
        #expect(summary.entries.isEmpty)
    }

    @Test("Ordner-Rollup wählt höchste Priorität und vererbt unversionierte Ordner ohne Ignorierte")
    func folderRollupAndUntrackedDirectory() {
        let summary = GitStatusParser.parse(porcelain(
            ordinary(".M", "src/ui/view.swift"),
            "? src/ui/neu.txt",
            ordinary(".D", "src/removed.swift"),
            "u UU N... 100644 100644 100644 100644 aaaaaaa bbbbbbb ccccccc conflict/a.swift",
            ordinary(".M", "conflict/b.swift"),
            "? neuordner/"
        ))

        // src/ui hat Modified + Untracked → Modified (höher als Untracked)
        #expect(summary.treeRowStyle(forRelativePath: "src/ui", isDirectory: true) == .state(.modified))
        // src hat Modified (aus src/ui) + Deleted → Deleted (höher als Modified)
        #expect(summary.treeRowStyle(forRelativePath: "src", isDirectory: true) == .state(.deleted))
        // conflict hat Conflicted + Modified → Conflicted
        #expect(summary.treeRowStyle(forRelativePath: "conflict", isDirectory: true) == .state(.conflicted))

        // Unveränderte getrackte Einträge → normal (Primärtext)
        #expect(summary.treeRowStyle(forRelativePath: "README.md", isDirectory: false) == .normal)
        #expect(summary.treeRowStyle(forRelativePath: "docs", isDirectory: true) == .normal)

        // Ignorierte Einträge und .git-Metadaten → ignored (Grau)
        #expect(summary.treeRowStyle(forRelativePath: "build", isDirectory: true, isIgnored: true) == .ignored)
        #expect(summary.treeRowStyle(forRelativePath: "build/app.o", isDirectory: false, isIgnored: true) == .ignored)
        #expect(summary.treeRowStyle(forRelativePath: ".git", isDirectory: true) == .ignored)
        #expect(summary.treeRowStyle(forRelativePath: ".git/HEAD", isDirectory: false) == .ignored)

        // Unversionierter Ordner `? neuordner/` vererbt Untracked an Unterordner und Dateien —
        // aber nicht an ignorierte Einträge innerhalb dieses Ordners.
        #expect(summary.treeRowStyle(forRelativePath: "neuordner", isDirectory: true) == .state(.untracked))
        #expect(summary.treeRowStyle(forRelativePath: "neuordner/sub", isDirectory: true) == .state(.untracked))
        #expect(summary.treeRowStyle(forRelativePath: "neuordner/sub/datei.txt", isDirectory: false) == .state(.untracked))
        #expect(summary.treeRowStyle(forRelativePath: "neuordner/sub/debug.log", isDirectory: false, isIgnored: true) == .ignored)
        #expect(summary.treeRowStyle(forRelativePath: "neuordner/ignored_sub", isDirectory: true, isIgnored: true) == .ignored)

        // Geändertes Submodul (Gitlink ohne Slash) färbt sowohl die Submodul-Zeile als auch den Elternordner.
        let submodule = GitStatusParser.parse(porcelain(
            "1 .M S.M. 160000 160000 160000 aaaaaaa bbbbbbb deps/submod"
        ))
        #expect(submodule.treeRowStyle(forRelativePath: "deps/submod", isDirectory: true) == .state(.modified))
        #expect(submodule.treeRowStyle(forRelativePath: "deps", isDirectory: true) == .state(.modified))

        // Nicht-UTF-8-Dateiname unter gültigem UTF-8-Elternordner färbt den Elternordner weiterhin.
        var nonUTF8 = Data("1 .M N... 100644 100644 100644 aaaaaaa bbbbbbb valid_dir/".utf8)
        nonUTF8.append(0xff)
        nonUTF8.append(0)
        let rawSummary = GitStatusParser.parse(nonUTF8)
        #expect(rawSummary.treeRowStyle(forRelativePath: "valid_dir", isDirectory: true) == .state(.modified))
    }

    @Test("GitIgnoreChecker kodiert mit ./-Schutz, überspringt .git und parst NUL-Antworten")
    func ignoreCheckerEncodingAndParsing() {
        let input = GitIgnoreChecker.encodeInput(relativePaths: [
            ".git", ".git/HEAD", ":colon.log", "build", "sub/a b.log",
        ])
        #expect(input == Data("./:colon.log\0./build\0./sub/a b.log\0".utf8))

        let parsed = GitIgnoreChecker.parseOutput(
            Data("./:colon.log\0./build/\0./sub/a b.log\0".utf8)
        )
        #expect(parsed == [":colon.log", "build", "sub/a b.log"])
    }

    @Test("GitIgnoreChecker prüft echtes Repo inkl. Negation, Unterordner und git add -f")
    func ignoreCheckerRealRepo() async throws {
        guard GitRunner.isAvailable else { return }
        let repo = testTemporaryDirectory()
            .appendingPathComponent("fastra-ignore-check-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: repo, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: repo) }

        func git(_ args: String...) throws {
            let process = Process()
            process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
            process.arguments = ["git"] + args
            process.currentDirectoryURL = repo
            let pipe = Pipe()
            process.standardOutput = pipe
            process.standardError = pipe
            try process.run()
            process.waitUntilExit()
            #expect(process.terminationStatus == 0)
        }

        try git("init", "-q", "-b", "main")
        try "*.log\n!keep.log\nbuild/\nforced_dir/\n:colon.txt\n"
            .write(to: repo.appendingPathComponent(".gitignore"), atomically: true, encoding: .utf8)
        try FileManager.default.createDirectory(at: repo.appendingPathComponent("build/nested"),
                                                withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: repo.appendingPathComponent("forced_dir"),
                                                withIntermediateDirectories: true)
        try "x".write(to: repo.appendingPathComponent("tracked.txt"), atomically: true, encoding: .utf8)
        try "x".write(to: repo.appendingPathComponent("debug.log"), atomically: true, encoding: .utf8)
        try "x".write(to: repo.appendingPathComponent("keep.log"), atomically: true, encoding: .utf8)
        try "x".write(to: repo.appendingPathComponent(":colon.txt"), atomically: true, encoding: .utf8)
        try "x".write(to: repo.appendingPathComponent("build/nested/out.o"), atomically: true, encoding: .utf8)
        try "x".write(to: repo.appendingPathComponent("forced_dir/kept.txt"), atomically: true, encoding: .utf8)
        try "x".write(to: repo.appendingPathComponent("forced_dir/other.txt"), atomically: true, encoding: .utf8)
        try git("add", ".gitignore", "tracked.txt")
        try git("add", "-f", "forced_dir/kept.txt")

        let ignored = await withCheckedContinuation { continuation in
            GitIgnoreChecker.checkIgnored(
                relativePaths: [
                    "tracked.txt", "debug.log", "keep.log", ":colon.txt",
                    "build", "build/nested", "build/nested/out.o",
                    "forced_dir", "forced_dir/kept.txt", "forced_dir/other.txt",
                ],
                in: repo
            ) { result in
                continuation.resume(returning: result)
            }
        }
        #expect(ignored == [
            "debug.log", ":colon.txt",
            "build", "build/nested", "build/nested/out.o",
            "forced_dir/other.txt",
        ])
    }

    @Test("FileTreeGitIgnoreCache bündelt Abfragen, behält Altstand bis Reload und leert sauber")
    @MainActor
    func ignoreCacheLifecycle() {
        let root = URL(fileURLWithPath: "/tmp/projekt", isDirectory: true)
        let build = root.appendingPathComponent("build", isDirectory: true)
        let keep = root.appendingPathComponent("keep.swift")
        let children = [
            FileTreeNode(url: build, isDirectory: true),
            FileTreeNode(url: keep, isDirectory: false),
        ]

        var calls: [[String]] = []
        var pending: [(@Sendable (Set<String>?) -> Void)] = []
        let cache = FileTreeGitIgnoreCache(
            rootURL: root,
            runCheck: { paths, completion in
                calls.append(paths)
                pending.append(completion)
                return nil
            },
            deliverResult: { work in work() }
        )

        // Vor erstem Ergebnis greift der Eltern-Fallback (verhindert Flackern beim Aufklappen).
        #expect(cache.isIgnored(url: build, in: root, fallbackWhenUnchecked: true))
        #expect(!cache.isIgnored(url: build, in: root, fallbackWhenUnchecked: false))

        cache.ensureChecked(directory: root, children: children)
        // Doppelter Aufruf während laufender Prüfung wird gebündelt.
        cache.ensureChecked(directory: root, children: children)
        #expect(calls.count == 1)
        #expect(calls[0] == ["build", "keep.swift"])

        pending.removeFirst()(["build"])
        #expect(cache.isIgnored(url: build, in: root))
        #expect(!cache.isIgnored(url: keep, in: root))

        // Erneuter Aufruf ohne Änderung erzeugt keine zweite Abfrage.
        cache.ensureChecked(directory: root, children: children)
        #expect(calls.count == 1)

        // Invalidierung behält bisherigen Stand bis zur Antwort und prüft neu.
        cache.invalidateAll()
        #expect(calls.count == 2)
        #expect(cache.isIgnored(url: build, in: root))

        pending.removeFirst()([])
        #expect(!cache.isIgnored(url: build, in: root))

        cache.clear()
        #expect(cache.ignoredByDirectory.isEmpty)

        // Veraltete Antwort nach `clear()` darf eine neu gestartete Anfrage weder
        // überschreiben noch aus der In-Flight-Verwaltung löschen.
        cache.ensureChecked(directory: root, children: children)
        let staleCompletion = pending.removeFirst()
        cache.clear()
        cache.ensureChecked(directory: root, children: children)
        let freshCompletion = pending.removeFirst()
        staleCompletion(["build"])
        #expect(cache.ignoredByDirectory.isEmpty)
        freshCompletion(["keep.swift"])
        #expect(!cache.isIgnored(url: build, in: root))
        #expect(cache.isIgnored(url: keep, in: root))
    }

    @Test("FileTreeGitIgnoreCache begrenzt Parallelität, räumt eingeklappte Ordner ab, bricht ab und behält Stand bei Fehler")
    @MainActor
    func ignoreCachePruneConcurrencyAndCancellation() {
        let root = URL(fileURLWithPath: "/tmp/projekt", isDirectory: true)
        let dirA = root.appendingPathComponent("a", isDirectory: true)
        let dirB = root.appendingPathComponent("b", isDirectory: true)
        let dirC = root.appendingPathComponent("c", isDirectory: true)
        let fileA = dirA.appendingPathComponent("one.log")
        let fileB = dirB.appendingPathComponent("two.log")
        let fileC = dirC.appendingPathComponent("three.log")

        final class Counter: @unchecked Sendable {
            var cancelled = 0
        }
        let cancelled = Counter()
        var started: [[String]] = []
        var pending: [(@Sendable (Set<String>?) -> Void)] = []
        let cache = FileTreeGitIgnoreCache(
            rootURL: root,
            maxConcurrentChecks: 2,
            runCheck: { paths, completion in
                started.append(paths)
                pending.append(completion)
                return { cancelled.cancelled += 1 }
            },
            deliverResult: { work in work() }
        )

        cache.ensureChecked(directory: dirA, children: [FileTreeNode(url: fileA, isDirectory: false)])
        cache.ensureChecked(directory: dirB, children: [FileTreeNode(url: fileB, isDirectory: false)])
        cache.ensureChecked(directory: dirC, children: [FileTreeNode(url: fileC, isDirectory: false)])
        // Maximal 2 gleichzeitige Subprozesse; dirC wartet in der Queue.
        #expect(started.count == 2)

        // Einklappen von dirA bricht dessen laufende Abfrage ab und zieht dirC nach.
        cache.prune(keepingActiveDirectories: [root.path, dirB.path, dirC.path])
        #expect(cancelled.cancelled == 1)
        #expect(started.count == 3)
        #expect(started[2] == ["c/three.log"])

        // Antwort für dirA (veraltet), dirB (ignoriert), dirC (ignoriert).
        pending[0](["a/one.log"])
        pending[1](["b/two.log"])
        pending[2](["c/three.log"])
        #expect(!cache.isIgnored(url: fileA, in: dirA))
        #expect(cache.isIgnored(url: fileB, in: dirB))
        #expect(cache.isIgnored(url: fileC, in: dirC))

        // Invalidierung mit transientem Fehler (`nil`) behält den letzten gültigen Stand.
        cache.invalidateAll(keepingActiveDirectories: [root.path, dirB.path])
        #expect(started.count == 4)
        #expect(started[3] == ["b/two.log"])
        pending[3](nil)
        cache.ensureChecked(directory: dirB, children: [FileTreeNode(url: fileB, isDirectory: false)])
        #expect(started.count == 4)
        #expect(cache.isIgnored(url: fileB, in: dirB))

        // `clear()` bricht noch laufende Abfragen aktiv ab.
        cache.invalidateAll()
        #expect(started.count == 5)
        cache.clear()
        #expect(cancelled.cancelled == 2)
    }

    @Test("GitIgnoreChecker meldet Exit 1 (keine Treffer) als leere Menge statt nil")
    func ignoreCheckerExitOneReturnsEmptySet() async throws {
        guard GitRunner.isAvailable else { return }
        let repo = testTemporaryDirectory()
            .appendingPathComponent("fastra-ignore-exit1-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: repo, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: repo) }

        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        process.arguments = ["git", "init", "-q"]
        process.currentDirectoryURL = repo
        try process.run()
        process.waitUntilExit()
        #expect(process.terminationStatus == 0)
        try "tracked\n".write(to: repo.appendingPathComponent("clean.txt"), atomically: true, encoding: .utf8)

        let result: Set<String>? = await withCheckedContinuation { continuation in
            _ = GitIgnoreChecker.checkIgnoredDetailed(relativePaths: ["clean.txt"], in: repo) { ignored in
                continuation.resume(returning: ignored)
            }
        }
        #expect(result == Set<String>())
    }
}
