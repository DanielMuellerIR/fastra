// SidebarUXTests.swift
//
// Tests für die Projektseitenleisten-UX:
// - Save-Dialog-Vorschlagsordner (Sidebar vor Dokumentkontext vor Projekt)
// - Elternordner-Öffnen beim Einzeldatei-Öffnen ohne Projekt
// - Git-Root-Kontext bei Tabwechsel und Tab-Schließen
// - Leere-Ordner-Erkennung (FolderEmptinessCache, gleiche Filterregeln)

import Foundation
import Combine
import Testing
@testable import Fastra

// MARK: - Hilfsfunktionen

private func makeFreshDefaults() -> (UserDefaults, suiteName: String) {
    let suiteName = "fastra-test-sidebarux-\(UUID().uuidString)"
    return (testSuiteDefaults(named: suiteName), suiteName)
}

/// Legt einen temporären Ordner an und gibt seine kanonische URL zurück.
private func makeTmpDirectory(_ name: String = UUID().uuidString) throws -> URL {
    let url = testTemporaryDirectory()
        .appendingPathComponent("fastra-sidebarux-\(name)")
    try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    return url.canonicalFileURL
}

/// Öffnet eine Datei und wartet ereignisbasiert auf die Ladezusage, statt eine
/// Wanduhrfrist abzupollen. `loadFile` lädt über einen Hintergrund-Task, dessen
/// Rücklauf unter voller paralleler Testlast deutlich länger braucht als die
/// frühere Fünf-Sekunden-Schranke — und ein Dauer-`Task.yield()` auf dem Main
/// Actor verzögerte obendrein genau die Zustellung, auf die hier gewartet wird.
/// Die Zusage kommt pro Aufruf genau einmal; bleibt sie ganz aus, greift die
/// Zeitgrenze des jeweiligen Tests.
@MainActor
private func awaitLoadFile(_ workspace: Workspace, _ url: URL) async -> Bool {
    await withCheckedContinuation { continuation in
        workspace.loadFile(at: url) { continuation.resume(returning: $0) }
    }
}

/// Hält den vom Workspace eingeplanten Dateisystemteil zurück. Der Test kann
/// damit belegen, dass ein Tab-Klick die Git-Root-Suche nicht inline ausführt.
private final class ProjectContextProbe: @unchecked Sendable {
    private let lock = NSLock()
    private let target: URL
    private var pending: (@Sendable () -> Void)?
    private var count = 0

    init(target: URL) { self.target = target }

    func schedule(_ work: @escaping @Sendable () -> Void) {
        lock.withLock { pending = work }
    }

    func resolve(_ url: URL, _ currentProject: URL?) -> URL? {
        lock.withLock { count += 1 }
        return target
    }

    var resolveCount: Int { lock.withLock { count } }

    func runPending() {
        let work = lock.withLock { () -> (@Sendable () -> Void)? in
            defer { pending = nil }
            return pending
        }
        work?()
    }
}

// MARK: - Save-Dialog-Vorschlagsordner

@Test("Save-Vorschlag: markierter Sidebar-Ordner gewinnt vor Projektordner")
func saveDirectory_selectedFolderWins() {
    let selected = URL(fileURLWithPath: "/tmp/projekt/unterordner")
    let document = URL(fileURLWithPath: "/tmp/projekt/dokumente")
    let project = URL(fileURLWithPath: "/tmp/projekt")
    #expect(Workspace.suggestedSaveDirectory(
        selectedFolder: selected, documentDirectory: document, projectURL: project
    ) == selected)
}

@Test("Save-Vorschlag: ohne Markierung gewinnt der Dokumentordner")
func saveDirectory_documentFallback() {
    let document = URL(fileURLWithPath: "/tmp/projekt/dokumente")
    let project = URL(fileURLWithPath: "/tmp/projekt")
    #expect(Workspace.suggestedSaveDirectory(
        selectedFolder: nil, documentDirectory: document, projectURL: project
    ) == document)
}

@Test("Save-Vorschlag: ohne Dokumentkontext fällt er auf das Projekt zurück")
func saveDirectory_projectFallback() {
    let project = URL(fileURLWithPath: "/tmp/projekt")
    #expect(Workspace.suggestedSaveDirectory(
        selectedFolder: nil, documentDirectory: nil, projectURL: project
    ) == project)
}

@Test("Save-Vorschlag: ohne beides bleibt es beim Systemverhalten (nil)")
func saveDirectory_systemDefault() {
    #expect(Workspace.suggestedSaveDirectory(
        selectedFolder: nil, documentDirectory: nil, projectURL: nil
    ) == nil)
}

@Test("Neuer Tab übernimmt den Ordner der zuvor aktiven Datei")
@MainActor
func newTab_inheritsActiveDocumentDirectory() {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    let directory = URL(fileURLWithPath: "/tmp/projekt/dokumente", isDirectory: true)
    let document = directory.appendingPathComponent("vorne.txt")
    let source = EditorTab(title: document.lastPathComponent,
                           path: directory.path, url: document)
    ws.tabs = [source]
    ws.activeTabID = source.id

    ws.openNewTab()

    #expect(ws.activeTab?.url == nil)
    #expect(ws.activeTab?.initialSaveDirectory == directory)

    // Auch mehrere neue Tabs behalten den letzten echten Dateiordner bei.
    ws.openNewTab()
    #expect(ws.activeTab?.initialSaveDirectory == directory)
}

// MARK: - Elternordner beim Einzeldatei-Öffnen

@Test("Einzeldatei ohne Projekt → Elternordner erscheint als Projekt, Fokus bleibt",
      .timeLimit(.minutes(1)))
@MainActor
func loadFile_opensParentFolderWithoutProject() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let dir = try makeTmpDirectory()
    defer { try? FileManager.default.removeItem(at: dir) }
    let file = dir.appendingPathComponent("solo.txt")
    try "Inhalt".write(to: file, atomically: true, encoding: .utf8)

    let ws = Workspace(defaults: defaults)
    let done = await awaitLoadFile(ws, file)

    #expect(done)
    #expect(await waitUntil { ws.projectURL == dir },
            "Elternordner muss als Projekt geöffnet sein")
    #expect(ws.activeTab?.url == file.canonicalFileURL,
            "Der Editor-Fokus muss auf der Datei bleiben")
}

@Test("Fremde Nicht-Git-Datei behält einen ausdrücklich geöffneten Projektkontext",
      .timeLimit(.minutes(1)))
@MainActor
func loadFile_keepsExplicitProjectForNonGitFile() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let projectDir = try makeTmpDirectory("projekt")
    let otherDir = try makeTmpDirectory("woanders")
    defer {
        try? FileManager.default.removeItem(at: projectDir)
        try? FileManager.default.removeItem(at: otherDir)
    }
    let file = otherDir.appendingPathComponent("fremd.txt")
    try "Inhalt".write(to: file, atomically: true, encoding: .utf8)

    let ws = Workspace(defaults: defaults)
    ws.openProject(at: projectDir)
    let done = await awaitLoadFile(ws, file)

    #expect(done)
    #expect(ws.projectURL == projectDir,
            "Nur ein Git-Root darf einen bestehenden Projektkontext automatisch ersetzen")
    #expect(ws.tabs.contains { $0.url == file.canonicalFileURL })
}

// MARK: - Projektwechsel räumt den Seitenleisten-Zustand

@Test("Projektwechsel leert gemerkte Scrollposition und Filterergebnis",
      .timeLimit(.minutes(1)))
@MainActor
func openProject_clearsSidebarPositionAndFilterResult() throws {
    // Projektwechsel muss Scrollpositionen und Filterergebnisse löschen.
    // Die projektübergreifend gleichen Schlüssel dürfen keine Positionen oder
    // Trefferpfade des vorigen Projekts übernehmen.
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ersteWurzel = try makeTmpDirectory("projekt-a")
    let zweiteWurzel = try makeTmpDirectory("projekt-b")
    defer {
        try? FileManager.default.removeItem(at: ersteWurzel)
        try? FileManager.default.removeItem(at: zweiteWurzel)
    }

    let ws = Workspace(defaults: defaults)
    ws.openProject(at: ersteWurzel)
    ws.sidebarScrollMemory.record(820, for: "fileTree")
    ws.sidebarScrollMemory.record(300, for: "gitChanges")
    ws.fileTreeFilterQuery = "test"
    ws.fileTreeFilterResult = FileTreeFilterResult(
        query: "test", matchingFiles: [ersteWurzel.path + "/alt.txt"],
        expandedDirectories: [ersteWurzel.path], matchCount: 1,
        totalFileCount: 1, truncated: false)

    ws.openProject(at: zweiteWurzel)

    #expect(ws.sidebarScrollMemory.offset(for: "fileTree") == nil)
    #expect(ws.sidebarScrollMemory.offset(for: "gitChanges") == nil)
    #expect(ws.fileTreeFilterQuery == "")
    #expect(ws.fileTreeFilterResult == nil)
}

@Test("Implizites Elternordner-Öffnen schließt fremde offene Tabs NICHT",
      .timeLimit(.minutes(1)))
@MainActor
func loadFile_parentFolderKeepsUnrelatedTabs() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let dirA = try makeTmpDirectory("a")
    let dirB = try makeTmpDirectory("b")
    defer {
        try? FileManager.default.removeItem(at: dirA)
        try? FileManager.default.removeItem(at: dirB)
    }
    let fileA = dirA.appendingPathComponent("erste.txt")
    let fileB = dirB.appendingPathComponent("zweite.txt")
    try "A".write(to: fileA, atomically: true, encoding: .utf8)
    try "B".write(to: fileB, atomically: true, encoding: .utf8)

    let ws = Workspace(defaults: defaults)
    let doneA = await awaitLoadFile(ws, fileA)
    #expect(doneA)
    #expect(await waitUntil { ws.projectURL == dirA })

    // Projekt wieder schließen (Seitenleiste ohne Projekt), dann zweite
    // Datei öffnen: deren Elternordner wird Projekt, aber der saubere Tab
    // aus dirA muss offen bleiben (kein ausdrücklicher Projektwechsel).
    ws.closeProject()
    let doneB = await awaitLoadFile(ws, fileB)
    #expect(doneB)
    #expect(await waitUntil { ws.projectURL == dirB })
    #expect(ws.tabs.contains { $0.url == fileA.canonicalFileURL },
            "Fremder sauberer Tab darf nicht stillschweigend schließen")
}

// MARK: - Git-Root beim automatischen Ordner-Öffnen

@Test("Tabwechsel plant die Projektauflösung ein, statt den Main-Thread zu blockieren")
@MainActor
func projectContextResolutionIsDeferred() throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let directory = try makeTmpDirectory("aufloesung-im-hintergrund")
    defer { try? FileManager.default.removeItem(at: directory) }
    let file = directory.appendingPathComponent("datei.txt")
    try "Text".write(to: file, atomically: true, encoding: .utf8)
    let probe = ProjectContextProbe(target: directory)
    let workspace = Workspace(
        defaults: defaults,
        resolveProjectContext: { [probe] url, currentProject in
            probe.resolve(url, currentProject)
        },
        scheduleProjectContextWork: { [probe] work in probe.schedule(work) },
        deliverProjectContextResult: { work in
            MainActor.assumeIsolated { work() }
        }
    )
    let tab = EditorTab(title: file.lastPathComponent,
                        path: directory.path, url: file)
    workspace.tabs = [tab]

    workspace.selectTab(id: tab.id)

    #expect(probe.resolveCount == 0)
    #expect(workspace.projectURL == nil)
    probe.runPending()
    #expect(probe.resolveCount == 1)
    #expect(workspace.projectURL == directory)
}

@Test("autoProjectFolder: Datei tief im Repo → Git-Wurzelordner statt Elternordner")
func autoProject_prefersRepositoryRoot() throws {
    let repo = try makeTmpDirectory("repo")
    defer { try? FileManager.default.removeItem(at: repo) }
    let nested = repo.appendingPathComponent("src/deep")
    try FileManager.default.createDirectory(at: nested, withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: repo.appendingPathComponent(".git"),
                                            withIntermediateDirectories: true)
    let file = nested.appendingPathComponent("main.swift")
    try "x".write(to: file, atomically: true, encoding: .utf8)

    #expect(Workspace.autoProjectFolder(for: file)?.path == repo.path)
}

@Test("autoProjectFolder: .git als DATEI (worktree) → ebenfalls Wurzelordner")
func autoProject_acceptsWorktreeGitFile() throws {
    let repo = try makeTmpDirectory("worktree")
    defer { try? FileManager.default.removeItem(at: repo) }
    let nested = repo.appendingPathComponent("sub")
    try FileManager.default.createDirectory(at: nested, withIntermediateDirectories: true)
    try "gitdir: /woanders/.git/worktrees/wt"
        .write(to: repo.appendingPathComponent(".git"), atomically: true, encoding: .utf8)
    let file = nested.appendingPathComponent("notiz.txt")
    try "x".write(to: file, atomically: true, encoding: .utf8)

    #expect(Workspace.autoProjectFolder(for: file)?.path == repo.path)
}

@Test("autoProjectFolder: ohne Repo bleibt es beim unmittelbaren Elternordner")
func autoProject_fallsBackToParent() throws {
    let dir = try makeTmpDirectory("kein-repo")
    defer { try? FileManager.default.removeItem(at: dir) }
    let file = dir.appendingPathComponent("solo.txt")
    try "x".write(to: file, atomically: true, encoding: .utf8)

    #expect(Workspace.autoProjectFolder(for: file)?.path == dir.path)
}

@Test("Projektkontext: ungetrackte tiefe Datei gewinnt mit ihrer Git-Wurzel")
func projectContext_prefersRepositoryRootForUntrackedFile() throws {
    let repo = try makeTmpDirectory("context-repo")
    defer { try? FileManager.default.removeItem(at: repo) }
    try FileManager.default.createDirectory(at: repo.appendingPathComponent(".git"),
                                            withIntermediateDirectories: true)
    let nested = repo.appendingPathComponent("inter/2026/tief")
    try FileManager.default.createDirectory(at: nested, withIntermediateDirectories: true)
    let file = nested.appendingPathComponent("ungetrackt.txt")
    try "x".write(to: file, atomically: true, encoding: .utf8)

    #expect(Workspace.projectContextTarget(
        for: file,
        currentProject: nested
    ) == repo)
}

@Test("Einzeldatei im Repo-Unterordner → Seitenleiste zeigt den Repo-Root",
      .timeLimit(.minutes(1)))
@MainActor
func loadFile_opensRepositoryRootWithoutProject() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let repo = try makeTmpDirectory("repo-root")
    defer { try? FileManager.default.removeItem(at: repo) }
    let nested = repo.appendingPathComponent("docs")
    try FileManager.default.createDirectory(at: nested, withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: repo.appendingPathComponent(".git"),
                                            withIntermediateDirectories: true)
    let file = nested.appendingPathComponent("lies-mich.md")
    try "Inhalt".write(to: file, atomically: true, encoding: .utf8)

    let ws = Workspace(defaults: defaults)
    let done = await awaitLoadFile(ws, file)

    #expect(done)
    #expect(await waitUntil { ws.projectURL == repo },
            "Der Git-Root muss als Projekt geöffnet sein, nicht docs/")
}

@Test("Tabwechsel zwischen Repositories folgt immer der Git-Wurzel",
      .timeLimit(.minutes(1)))
@MainActor
func activeTabSwitch_followsRepositoryRootInBothDirections() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let repoA = try makeTmpDirectory("tabwechsel-a")
    let repoB = try makeTmpDirectory("tabwechsel-b")
    defer {
        try? FileManager.default.removeItem(at: repoA)
        try? FileManager.default.removeItem(at: repoB)
    }
    for repo in [repoA, repoB] {
        try FileManager.default.createDirectory(at: repo.appendingPathComponent(".git"),
                                                withIntermediateDirectories: true)
    }
    let fileA = repoA.appendingPathComponent("inter/2026/tief/a.txt")
    let fileB = repoB.appendingPathComponent("src/noch/tiefer/b.txt")
    try FileManager.default.createDirectory(at: fileA.deletingLastPathComponent(),
                                            withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: fileB.deletingLastPathComponent(),
                                            withIntermediateDirectories: true)
    try "A".write(to: fileA, atomically: true, encoding: .utf8)
    try "B".write(to: fileB, atomically: true, encoding: .utf8)

    let ws = Workspace(defaults: defaults)
    #expect(await awaitLoadFile(ws, fileA))
    let tabA = try #require(ws.activeTabID)
    #expect(await waitUntil { ws.projectURL == repoA })
    #expect(await awaitLoadFile(ws, fileB))
    let tabB = try #require(ws.activeTabID)
    #expect(await waitUntil { ws.projectURL == repoB })
    #expect(ws.tabs.count == 2, "Der implizite Projektwechsel darf den fremden Tab nicht schließen")

    ws.selectTab(id: tabA)
    #expect(await waitUntil { ws.projectURL == repoA })

    ws.selectTab(id: tabB)
    #expect(await waitUntil { ws.projectURL == repoB })
    #expect(ws.tabs.count == 2)
}

@Test("Schließen des aktiven Tabs stellt die Git-Wurzel des Vorgängers her",
      .timeLimit(.minutes(1)))
@MainActor
func closeActiveTab_restoresPreviousRepositoryRoot() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let repoA = try makeTmpDirectory("schliessen-a")
    let repoB = try makeTmpDirectory("schliessen-b")
    defer {
        try? FileManager.default.removeItem(at: repoA)
        try? FileManager.default.removeItem(at: repoB)
    }
    for repo in [repoA, repoB] {
        try FileManager.default.createDirectory(at: repo.appendingPathComponent(".git"),
                                                withIntermediateDirectories: true)
    }
    let fileA = repoA.appendingPathComponent("inter/2026/ungetrackt.txt")
    let fileB = repoB.appendingPathComponent("anderes/projekt.txt")
    try FileManager.default.createDirectory(at: fileA.deletingLastPathComponent(),
                                            withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: fileB.deletingLastPathComponent(),
                                            withIntermediateDirectories: true)
    try "A".write(to: fileA, atomically: true, encoding: .utf8)
    try "B".write(to: fileB, atomically: true, encoding: .utf8)

    let ws = Workspace(defaults: defaults)
    #expect(await awaitLoadFile(ws, fileA))
    let tabA = try #require(ws.activeTabID)
    #expect(await awaitLoadFile(ws, fileB))
    let tabB = try #require(ws.activeTabID)
    #expect(await waitUntil { ws.projectURL == repoB })

    // Die Merkliste kennt A nun ausdrücklich als Vorgänger von B.
    ws.selectTab(id: tabA)
    ws.selectTab(id: tabB)
    ws.closeActiveTab()

    #expect(ws.activeTabID == tabA)
    #expect(ws.activeTab?.url == fileA.canonicalFileURL)
    #expect(await waitUntil { ws.projectURL == repoA },
            "Nach dem impliziten Tabwechsel muss der Repo-Root statt inter/2026 erscheinen")
    #expect(!ws.tabs.contains { $0.id == tabB })
}

@Test("Projektkontext wird nach Suche und Live-Vorschau zuverlässig nachgeholt",
      .timeLimit(.minutes(1)))
@MainActor
func projectContext_followsTabAfterSearchCloses() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let repoA = try makeTmpDirectory("suche-a")
    let repoB = try makeTmpDirectory("suche-b")
    defer {
        try? FileManager.default.removeItem(at: repoA)
        try? FileManager.default.removeItem(at: repoB)
    }
    for repo in [repoA, repoB] {
        try FileManager.default.createDirectory(at: repo.appendingPathComponent(".git"),
                                                withIntermediateDirectories: true)
    }
    let fileA = repoA.appendingPathComponent("inter/2026/a.txt")
    let fileB = repoB.appendingPathComponent("tief/b.txt")
    try FileManager.default.createDirectory(at: fileA.deletingLastPathComponent(),
                                            withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: fileB.deletingLastPathComponent(),
                                            withIntermediateDirectories: true)
    try "A".write(to: fileA, atomically: true, encoding: .utf8)
    try "B".write(to: fileB, atomically: true, encoding: .utf8)

    let ws = Workspace(defaults: defaults)
    #expect(await awaitLoadFile(ws, fileA))
    let tabA = try #require(ws.activeTabID)
    #expect(await awaitLoadFile(ws, fileB))
    #expect(await waitUntil { ws.projectURL == repoB })

    // Beide Sperren bilden den schärfsten Fall: Das Schließen nur einer
    // Oberfläche darf den Kontext noch nicht wechseln. Erst wenn Suche und
    // Live-Vorschau beendet sind, wird der aktive Tab nachgezogen.
    ws.showSearchDialog = true
    ws.livePreview = true
    ws.selectTab(id: tabA)
    #expect(ws.projectURL == repoB,
            "Der Suchbereich bleibt während der geöffneten Suche eingefroren")
    ws.showSearchDialog = false
    #expect(ws.projectURL == repoB,
            "Die noch aktive Live-Vorschau hält den Projektkontext weiter fest")
    ws.livePreview = false
    #expect(await waitUntil { ws.projectURL == repoA },
            "Nach dem Schließen beider Sperren muss der aktive Repo-Root erscheinen")
}

// MARK: - Leere-Ordner-Erkennung

@Test("FileTree.children: Ordner nur mit versteckten Einträgen zählt als leer")
func fileTree_hiddenOnlyFolderIsEmpty() throws {
    let dir = try makeTmpDirectory("hidden-only")
    defer { try? FileManager.default.removeItem(at: dir) }
    try Data().write(to: dir.appendingPathComponent(".versteckt"))

    #expect(FileTree.children(of: dir).isEmpty,
            "Versteckte Einträge zählen nicht als sichtbarer Inhalt")
}

@Test("FolderEmptinessCache: leerer Ordner wird asynchron erkannt")
@MainActor
func emptinessCache_detectsEmptyFolder() throws {
    let empty = try makeTmpDirectory("leer")
    let filled = try makeTmpDirectory("voll")
    defer {
        try? FileManager.default.removeItem(at: empty)
        try? FileManager.default.removeItem(at: filled)
    }
    try "x".write(to: filled.appendingPathComponent("datei.txt"),
                  atomically: true, encoding: .utf8)

    let cache = FolderEmptinessCache(
        scheduleProbe: { $0() },
        deliverProbeResult: { work in MainActor.assumeIsolated { work() } }
    )
    // Erst Chevron, dann ggf. entfernen: vor der Probe gilt nichts als leer.
    #expect(!cache.isKnownEmpty(empty))
    cache.probe(empty)
    cache.probe(filled)

    #expect(cache.isKnownEmpty(empty))
    #expect(!cache.isKnownEmpty(filled))
}

@Test("FolderEmptinessCache: gefüllter Ordner verliert den Leer-Status wieder")
@MainActor
func emptinessCache_isIdempotentAcrossRefreshes() throws {
    let dir = try makeTmpDirectory("wechselnd")
    defer { try? FileManager.default.removeItem(at: dir) }

    let cache = FolderEmptinessCache(
        scheduleProbe: { $0() },
        deliverProbeResult: { work in MainActor.assumeIsolated { work() } }
    )
    cache.probe(dir)
    #expect(cache.isKnownEmpty(dir))

    // Ordner bekommt Inhalt (wie ein FSEvents-Nachzügler) → erneute Probe
    // muss den Leer-Status idempotent wieder aufheben.
    try "x".write(to: dir.appendingPathComponent("neu.txt"),
                  atomically: true, encoding: .utf8)
    cache.probe(dir)
    #expect(!cache.isKnownEmpty(dir))
}

// MARK: - Verzeichnis-Cache des Dateibaums

/// Zählt Verzeichnis-Listings threadsicher — belegt, dass wiederholte
/// Body-Zugriffe nicht erneut von der Platte lesen (der eigentliche Bug).
private final class ListingCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func increment() { lock.lock(); count += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return count }
}

/// Cache mit synchronen Test-Schedulern: Laden und Lieferung laufen sofort,
/// die Zustandslogik ist exakt die produktive.
@MainActor
private func makeSyncChildrenCache(counter: ListingCounter) -> FileTreeChildrenCache {
    FileTreeChildrenCache(
        listChildren: { url in
            counter.increment()
            return FileTree.children(of: url)
        },
        scheduleLoad: { $0() },
        deliverResult: { work in MainActor.assumeIsolated { work() } }
    )
}

@Test("ChildrenCache: erster Zugriff lädt asynchron, danach nur noch Speicher")
@MainActor
func childrenCache_loadsOnceThenServesMemory() throws {
    let dir = try makeTmpDirectory("cache-basis")
    defer { try? FileManager.default.removeItem(at: dir) }
    try "x".write(to: dir.appendingPathComponent("a.txt"),
                  atomically: true, encoding: .utf8)

    // Verzögerte Lieferung: der Ladeauftrag wird eingesammelt statt sofort
    // ausgeführt — wie die echte Hintergrund-Queue.
    var pending: [@Sendable () -> Void] = []
    let counter = ListingCounter()
    let cache = FileTreeChildrenCache(
        listChildren: { url in
            counter.increment()
            return FileTree.children(of: url)
        },
        scheduleLoad: { pending.append($0) },
        deliverResult: { work in MainActor.assumeIsolated { work() } }
    )

    // Vor der Lieferung: leer, aber genau ein Ladeauftrag geplant — auch
    // bei wiederholten Body-Zugriffen (Bündelung).
    #expect(cache.children(of: dir).isEmpty)
    #expect(cache.children(of: dir).isEmpty)
    #expect(pending.count == 1)

    // Erst entnehmen, dann ausführen — work() darf neue Aufträge anhängen,
    // ohne mit einer laufenden Array-Mutation zu kollidieren.
    while !pending.isEmpty { pending.removeFirst()() }

    // Nach der Lieferung: Inhalt da — und weitere Zugriffe lesen nur noch
    // Speicher (kein weiteres Listing; genau das war der Main-Thread-Fresser).
    #expect(cache.children(of: dir).map(\.name) == ["a.txt"])
    _ = cache.children(of: dir)
    _ = cache.children(of: dir)
    #expect(counter.value == 1)
}

@Test("ChildrenCache: Invalidierung zeigt alten Stand weiter und liest neu")
@MainActor
func childrenCache_invalidateKeepsStaleUntilReload() throws {
    let dir = try makeTmpDirectory("cache-invalidierung")
    defer { try? FileManager.default.removeItem(at: dir) }
    try "x".write(to: dir.appendingPathComponent("alt.txt"),
                  atomically: true, encoding: .utf8)

    let counter = ListingCounter()
    let cache = makeSyncChildrenCache(counter: counter)
    // Erster Zugriff stößt das (hier synchrone) Laden an und liefert noch [];
    // ab dem zweiten kommt der Inhalt aus dem Speicher.
    _ = cache.children(of: dir)
    #expect(cache.children(of: dir).map(\.name) == ["alt.txt"])

    // Datei kommt dazu (wie eine externe Änderung); erst die FSEvents-
    // Invalidierung liest neu — synchrone Test-Scheduler liefern sofort.
    try "y".write(to: dir.appendingPathComponent("neu.txt"),
                  atomically: true, encoding: .utf8)
    #expect(cache.children(of: dir).map(\.name) == ["alt.txt"],
            "Ohne Invalidierung bleibt der gecachte Stand stehen")
    cache.invalidateAll()
    #expect(cache.children(of: dir).map(\.name) == ["alt.txt", "neu.txt"])
    #expect(counter.value == 2)
}

@Test("ChildrenCache: Invalidierung während laufender Ladung liest erneut")
@MainActor
func childrenCache_reloadsWhenInvalidatedMidFlight() throws {
    let dir = try makeTmpDirectory("cache-rennen")
    defer { try? FileManager.default.removeItem(at: dir) }

    var pending: [@Sendable () -> Void] = []
    let counter = ListingCounter()
    let cache = FileTreeChildrenCache(
        listChildren: { url in
            counter.increment()
            return FileTree.children(of: url)
        },
        scheduleLoad: { pending.append($0) },
        deliverResult: { work in MainActor.assumeIsolated { work() } }
    )

    _ = cache.children(of: dir)          // Ladung läuft (noch nicht geliefert)
    cache.invalidateAll()                // FSEvent überholt die Ladung

    // Zwischen Start der Ladung und Lieferung ändert sich der Ordner —
    // genau das Rennen, das FSEvents-Bündelung real erzeugt.
    try "x".write(to: dir.appendingPathComponent("spät.txt"),
                  atomically: true, encoding: .utf8)

    // Entnehmen-dann-Ausführen: die 1. Lieferung (veraltet) plant dabei
    // automatisch die Nachladung ein, die Schleife arbeitet auch die ab.
    while !pending.isEmpty { pending.removeFirst()() }

    #expect(cache.children(of: dir).map(\.name) == ["spät.txt"],
            "Das überholte Ergebnis muss automatisch ersetzt werden")
    #expect(counter.value == 2)
}

@Test("ChildrenCache: unverändertes Listing publiziert nicht erneut")
@MainActor
func childrenCache_unchangedListingDoesNotPublish() throws {
    let dir = try makeTmpDirectory("cache-still")
    defer { try? FileManager.default.removeItem(at: dir) }
    try "x".write(to: dir.appendingPathComponent("a.txt"),
                  atomically: true, encoding: .utf8)

    let counter = ListingCounter()
    let cache = makeSyncChildrenCache(counter: counter)
    _ = cache.children(of: dir)

    var publishCount = 0
    let subscription = cache.objectWillChange.sink { publishCount += 1 }
    defer { subscription.cancel() }

    // FSEvents ohne sichtbare Änderung (z. B. atomarer Save-Zwischenschritt):
    // neu gelesen wird zwar, aber ohne Render-Kaskade.
    cache.invalidateAll()
    #expect(counter.value == 2)
    #expect(publishCount == 0,
            "Unveränderte Listings dürfen keine Neu-Render auslösen")
}

// MARK: - Splitter-Breiten sind pro Fenster

@Test("Splitter-Breiten: Ziehen in einem Fenster verschiebt kein anderes, seedet aber neue")
@MainActor
func splitterWidths_arePerWindowButSeedNewWindows() {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    // Erstes Fenster bei leerer Suite → die Standardbreiten.
    let first = Workspace(defaults: defaults)
    #expect(first.sidebarWidth == SidebarLayout.defaultSidebarWidth)
    #expect(first.markdownPreviewWidth == SidebarLayout.defaultPreviewWidth)

    // Splitter im ersten Fenster ziehen (der persistente Wert wird gemerkt).
    first.sidebarWidth = 300
    first.markdownPreviewWidth = 500

    // Ein danach geöffnetes zweites Fenster erbt diese Breite als Startwert.
    let second = Workspace(defaults: defaults)
    #expect(second.sidebarWidth == 300)
    #expect(second.markdownPreviewWidth == 500)

    // Kernregel: Weiteres Ziehen im ersten Fenster darf das zweite nicht
    // mitbewegen — genau das war der gemeldete Fehler.
    first.sidebarWidth = 250
    first.markdownPreviewWidth = 460
    #expect(second.sidebarWidth == 300,
            "Der Seitenleisten-Splitter darf nur sein eigenes Fenster verändern")
    #expect(second.markdownPreviewWidth == 500,
            "Der Vorschau-Splitter darf nur sein eigenes Fenster verändern")

    // Und umgekehrt: Ziehen im zweiten Fenster lässt das erste unberührt.
    second.sidebarWidth = 400
    #expect(first.sidebarWidth == 250, "Kein Fenster darf ein anderes mitziehen")
}

// MARK: - Seitenleisten-Sichtbarkeit ist pro Fenster und erbt vom zuletzt benutzten

@Test("Seitenleisten-Sichtbarkeit: Umschalten wirkt nur pro Fenster und neue Fenster erben vom zuletzt benutzten")
@MainActor
func sidebarVisibility_isPerWindowAndInheritsFromLastUsedWindow() {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    // Erstes Fenster bei leerer Suite startet mit sichtbarer Seitenleiste,
    // ohne die Defaults-Suite grundlos zu beschreiben.
    let first = Workspace(defaults: defaults)
    #expect(first.showSidebar == true)
    #expect(defaults.object(forKey: SidebarLayout.sidebarVisibleKey) == nil)

    // Zweites Fenster erbt zunächst true.
    let second = Workspace(defaults: defaults)
    #expect(second.showSidebar == true)

    // Umschalten im zweiten Fenster darf das erste nicht mit umschalten.
    second.showSidebar = false
    #expect(first.showSidebar == true,
            "Der Seitenleisten-Schalter darf nur das eigene Fenster umschalten")
    #expect(second.showSidebar == false)

    // Ein danach geöffnetes drittes Fenster erbt false vom zuletzt benutzten
    // (und zuletzt umgeschalteten) zweiten Fenster.
    let third = Workspace(defaults: defaults)
    #expect(third.showSidebar == false)

    // Wechselt der Nutzer zurück zum ersten Fenster (dort ist die Seitenleiste
    // offen), übernimmt das nächste neue Fenster dessen Zustand (true) — nicht
    // den des früher umgeschalteten zweiten Fensters.
    first.rememberSidebarVisibilityAsLastUsed()
    let fourth = Workspace(defaults: defaults)
    #expect(fourth.showSidebar == true,
            "Neue Fenster sollen die Einstellung des zuletzt benutzten Fensters erben")
    #expect(second.showSidebar == false,
            "Bestehende andere Fenster bleiben dabei unverändert")
    #expect(third.showSidebar == false)
}

@Test("Seitenleisten-Sichtbarkeit: Sitzungswiederherstellung erhält getrennte Fensterzustände")
@MainActor
func sidebarVisibility_sessionRestorationPreservesPerWindowState() throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    let tempDir = FileManager.default.temporaryDirectory
        .appendingPathComponent("fastra-sidebar-restore-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: tempDir) }
    let fileURL = tempDir.appendingPathComponent("a.txt")
    try "hallo\n".write(to: fileURL, atomically: true, encoding: .utf8)

    let openSidebar = Workspace(defaults: defaults)
    openSidebar.showSidebar = true
    openSidebar.tabs = [EditorTab(title: "a.txt", path: fileURL.path, url: fileURL, content: "hallo\n")]
    openSidebar.activeTabID = openSidebar.tabs[0].id

    let closedSidebar = Workspace(defaults: defaults)
    closedSidebar.showSidebar = false
    closedSidebar.tabs = [EditorTab(title: "a.txt", path: fileURL.path, url: fileURL, content: "hallo\n")]
    closedSidebar.activeTabID = closedSidebar.tabs[0].id

    let openState = try #require(openSidebar.restorableWindowState(frame: nil))
    let closedState = try #require(closedSidebar.restorableWindowState(frame: nil))
    #expect(openState.showSidebar == true)
    #expect(closedState.showSidebar == false)

    // Roundtrip über Codable (auch ältere v1-Snapshots ohne showSidebar bleiben dekodierbar).
    let encoded = try JSONEncoder().encode(RestorableSessionState(windows: [openState, closedState]))
    let decoded = try JSONDecoder().decode(RestorableSessionState.self, from: encoded)
    #expect(decoded.windows.map(\.showSidebar) == [true, false])

    let legacyJSON = Data("""
    {"version":1,"windows":[{"documentPaths":["\(fileURL.path)"]}]}
    """.utf8)
    let legacyDecoded = try JSONDecoder().decode(RestorableSessionState.self, from: legacyJSON)
    #expect(legacyDecoded.windows.first?.showSidebar == nil)

    // Hintergrund-Restore überschreibt nicht den gespeicherten Startwert.
    openSidebar.rememberSidebarVisibilityAsLastUsed()
    #expect(defaults.object(forKey: SidebarLayout.sidebarVisibleKey) as? Bool == true)
    let restoredBackground = Workspace(defaults: defaults, initialShowSidebar: closedState.showSidebar)
    #expect(restoredBackground.showSidebar == false)
    #expect(defaults.object(forKey: SidebarLayout.sidebarVisibleKey) as? Bool == true)

    // Primärfenster-Restore wendet die gespeicherte Sichtbarkeit tatsächlich an,
    // ohne den gespeicherten Startwert dabei zu überschreiben.
    let restoredPrimary = Workspace(defaults: defaults)
    #expect(restoredPrimary.showSidebar == true)
    restoredPrimary.restore(closedState)
    #expect(restoredPrimary.showSidebar == false)
    #expect(defaults.object(forKey: SidebarLayout.sidebarVisibleKey) as? Bool == true)
}

@Test("Seitenleisten-Sichtbarkeit: Startwert-Priorität und Fokus-Persistenz")
@MainActor
func sidebarVisibility_initialPrecedenceAndPersistenceRules() {
    // Reine Prioritätskette: explicit → inherited → persisted → Standard (true).
    #expect(SidebarLayout.resolvedInitialVisibility(
        explicit: false, inherited: true, persisted: true) == false)
    #expect(SidebarLayout.resolvedInitialVisibility(
        explicit: true, inherited: false, persisted: false) == true)
    #expect(SidebarLayout.resolvedInitialVisibility(
        explicit: nil, inherited: false, persisted: true) == false)
    #expect(SidebarLayout.resolvedInitialVisibility(
        explicit: nil, inherited: true, persisted: false) == true)
    #expect(SidebarLayout.resolvedInitialVisibility(
        explicit: nil, inherited: nil, persisted: false) == false)
    #expect(SidebarLayout.resolvedInitialVisibility(
        explicit: nil, inherited: nil, persisted: nil) == SidebarLayout.defaultSidebarVisible)

    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    // Fokuswechsel auf frischem Standardfenster lässt unberührte Suite leer.
    let fresh = Workspace(defaults: defaults)
    fresh.rememberSidebarVisibilityAsLastUsed()
    #expect(defaults.object(forKey: SidebarLayout.sidebarVisibleKey) == nil)

    // Geerbtes `false` schlägt persistiertes `true`; explizites `false` schlägt beides.
    defaults.set(true, forKey: SidebarLayout.sidebarVisibleKey)
    let inheritedFalse = Workspace(defaults: defaults, inheritedShowSidebar: false)
    #expect(inheritedFalse.showSidebar == false)
    let explicitFalse = Workspace(defaults: defaults, initialShowSidebar: false, inheritedShowSidebar: true)
    #expect(explicitFalse.showSidebar == false)

    // Explizite Zuweisung bei unverändertem Fensterwert korrigiert abweichende Defaults;
    // `setShowSidebar(..., persist: false)` lässt Defaults unberührt.
    defaults.set(false, forKey: SidebarLayout.sidebarVisibleKey)
    fresh.showSidebar = true
    #expect(defaults.object(forKey: SidebarLayout.sidebarVisibleKey) as? Bool == true)

    fresh.setShowSidebar(false, persist: false)
    #expect(fresh.showSidebar == false)
    #expect(defaults.object(forKey: SidebarLayout.sidebarVisibleKey) as? Bool == true)
}
