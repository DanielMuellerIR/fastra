// WorkspaceLoadTests.swift
//
// Tests für das asynchrone Datei-Laden in Workspace.loadFile (v0.9).
// Alle Tests laufen auf dem Main-Thread (@MainActor), weil Workspace ein
// @Published-ObservableObject ist und alle Tab-Mutationen auf Main stattfinden.

import Foundation
import Testing
@testable import Fastra

// MARK: - Hilfsfunktionen

/// Frische, isolierte UserDefaults-Suite — wie in FirstLaunchTests.
private func makeFreshDefaults() -> (UserDefaults, suiteName: String) {
    let suiteName = "fastra-test-wsload-\(UUID().uuidString)"
    return (testSuiteDefaults(named: suiteName), suiteName)
}

/// Schreibt `content` mit UTF-8 in eine temporäre Datei und gibt die URL zurück.
/// Liefert die kanonische Form (`canonicalFileURL`) — genau die trägt der Tab
/// nach `loadFile` (das intern kanonisiert, damit `/var` und `/private/var`
/// nicht als zwei Dateien gelten). Ohne diese Angleichung schlügen die
/// `$0.url == url`-Vergleiche in Temp-Verzeichnissen fehl.
private func writeTmpUTF8(_ content: String) throws -> URL {
    let url = testTemporaryDirectory()
        .appendingPathComponent("fastra-wsload-\(UUID().uuidString).txt")
    try content.write(to: url, atomically: true, encoding: .utf8)
    return url.canonicalFileURL
}

/// Thread-sicherer Zähler für die injizierte Hintergrund-Ladennaht. Der Test
/// liest ihn auf Main, während `initialFileLoader` ihn im detached Task erhöht.
private final class WorkspaceLoadCallCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0

    var value: Int { lock.withLock { count } }

    func increment() {
        lock.withLock { count += 1 }
    }
}

// Der SearchRunner reiht bei Workspace.init einen ersten Suchlauf ein. Vor
// kontrollierten Sprüngen muss er fertig sein, damit er ihre Generation nicht entwertet.
@MainActor
private func waitForInitialSearchTurn() async {
    await withCheckedContinuation { continuation in
        DispatchQueue.main.async { continuation.resume() }
    }
}

// MARK: - Tests: Normaler Ladevorgang

@Test("Textdatei startet den Ladevorgang ohne Warten auf den Importkatalog")
@MainActor
func wsLoad_plainTextOpensDirectly() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    let content = "Test tastatur"
    let url = try writeTmpUTF8(content)
    defer { try? FileManager.default.removeItem(at: url) }

    var opened: URL?
    ws.openFileOrFolder(at: url) { opened = $0 }
    #expect(ws.activeTab?.isLoading == true)
    _ = await waitUntil { opened != nil }
    #expect(opened == url)
    #expect(ws.tabs.count == 1)
    #expect(ws.activeTab?.content == content)
}

@Test("loadFile: Platzhalter-Tab isLoading = true sofort nach dem Aufruf")
@MainActor
func wsLoad_placeholderIsLoadingImmediately() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    let ws = Workspace(defaults: defaults)
    let content = "Hallo Welt\nZweite Zeile\n"
    let url = try writeTmpUTF8(content)
    defer { try? FileManager.default.removeItem(at: url) }

    // loadFile aufrufen — kehrt sofort zurück, bevor der Hintergrund-Task
    // fertig ist. Der Lade-Platzhalter muss sofort da und aktiv sein; der
    // unberührte Start-Tab darf während des Ladens stehen bleiben (sein
    // Willkommens-Platzhalter zeigt sich nur, wenn er selbst aktiv ist).
    var completionCalled = false
    ws.loadFile(at: url) { _ in completionCalled = true }

    // Direkt nach dem Aufruf (noch im selben RunLoop-Tick) prüfen:
    let placeholder = ws.tabs.last
    #expect(placeholder?.isLoading == true,
            "Platzhalter-Tab muss sofort isLoading = true haben")
    #expect(ws.activeTabID == placeholder?.id,
            "Lade-Platzhalter muss sofort aktiv sein")
    #expect(!ws.isWelcomeScreen,
            "während des Ladens darf kein Willkommens-Platzhalter sichtbar sein")

    // Jetzt auf die Completion warten (max. 5 s).
    _ = await waitUntil { completionCalled }
    #expect(completionCalled, "Completion wurde nie aufgerufen")
    // Nach erfolgreichem Laden ist der unberührte Start-Tab abgeräumt.
    #expect(ws.tabs.count == 1, "Start-Tab muss nach dem Laden abgeräumt sein")
}

@Test("loadFile: Nach Completion isLoading = false + Inhalt vorhanden")
@MainActor
func wsLoad_afterCompletionContentLoaded() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    let ws = Workspace(defaults: defaults)
    let content = "Testinhalt für WorkspaceLoad\nZeile 2\n"
    let url = try writeTmpUTF8(content)
    defer { try? FileManager.default.removeItem(at: url) }

    // Completion-Ergebnis aufzeichnen.
    var completionResult: Bool? = nil
    ws.loadFile(at: url) { ok in completionResult = ok }
    let placeholder = try #require(ws.activeTab)
    #expect(placeholder.isLoading)
    // Beim Fensteraufbau kann der Editor seinen Verlauf schon am leeren Platzhalter holen.
    let history = placeholder.undoHistory.manager(for: placeholder.content)
    #expect(!history.canUndo)

    // Auf Completion warten.
    _ = await waitUntil { completionResult != nil }

    // Nach der Completion: Tab fertig geladen.
    #expect(completionResult == true, "Completion soll true liefern")
    let loadedTab = try #require(ws.activeTab)
    #expect(loadedTab.url == url)
    #expect(!loadedTab.isLoading, "isLoading muss nach Completion false sein")
    #expect(loadedTab.content == content, "Inhalt muss mit Datei-Inhalt übereinstimmen")
    let editorHistory = loadedTab.undoHistory.manager(for: loadedTab.content)
    #expect(!editorHistory.canUndo, "Rückgängig darf die geladene Datei nicht leeren")
}

// MARK: - Tests: Dedup

@Test("loadFile: Datei bereits offen → kein zweiter Tab, Completion true")
@MainActor
func wsLoad_dedup_noSecondTab() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    let ws = Workspace(defaults: defaults)
    let content = "Dedup-Test\n"
    let url = try writeTmpUTF8(content)
    defer { try? FileManager.default.removeItem(at: url) }

    // Erster Ladevorgang abwarten.
    var firstDone = false
    ws.loadFile(at: url) { _ in firstDone = true }
    await waitUntil { firstDone }

    let countAfterFirst = ws.tabs.count

    // Zweiter Aufruf mit derselben URL — darf keinen neuen Tab anlegen.
    var secondResult: Bool? = nil
    ws.loadFile(at: url) { ok in secondResult = ok }

    // Dedup ist synchron — Completion wird im selben Tick aufgerufen.
    // Kurz yielden, um den Main-RunLoop einmal zu geben.
    await Task.yield()

    #expect(ws.tabs.count == countAfterFirst,
            "Dedup: kein zweiter Tab bei gleicher URL")
    #expect(secondResult == true,
            "Dedup: Completion soll sofort true liefern")
}

// MARK: - Tests: Fehlerfall

@Test("loadFile: Nicht-existierende Datei → Platzhalter entfernt, completion false")
@MainActor
func wsLoad_nonexistentFile_placeholderRemoved() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    let ws = Workspace(defaults: defaults)
    let ghost = URL(fileURLWithPath: "/tmp/fastra-wsload-geistdatei-\(UUID().uuidString).txt")
    let tabsBefore = ws.tabs.count
    let prevID = ws.activeTabID

    var completionResult: Bool? = nil
    var warnings: [Workspace.Warning] = []
    ws.warningHandler = { warnings.append($0) }
    ws.loadFile(at: ghost) { ok in completionResult = ok }

    // Auf Completion warten.
    _ = await waitUntil { completionResult != nil }
    #expect(warnings == [.loadFailed(ghost.canonicalFileURL)])

    #expect(completionResult == false, "Fehlerfall: Completion soll false liefern")
    #expect(ws.tabs.count == tabsBefore,
            "Fehlerfall: Platzhalter-Tab muss nach Fehler entfernt werden")
    // Kein Geister-Tab mit der Geist-URL.
    #expect(ws.tabs.first(where: { $0.url == ghost }) == nil,
            "Fehlerfall: kein Tab mit Fehler-URL in der Liste")
    // Vorherige activeTabID soll wiederhergestellt sein.
    #expect(ws.activeTabID == prevID,
            "Fehlerfall: activeTabID soll nach Fehler wiederhergestellt sein")
}

// MARK: - Tests: Tab vor Lade-Abschluss schließen

@Test("loadFile: Tab vor Completion schließen → completion false, kein Geister-Tab")
@MainActor
func wsLoad_tabClosedBeforeCompletion() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    let ws = Workspace(defaults: defaults)

    let url = try writeTmpUTF8("Datei wird vor der Lade-Completion geschlossen.\n")
    defer { try? FileManager.default.removeItem(at: url) }

    var completions: [Bool] = []
    ws.loadFile(at: url) { completions.append($0) }

    // Laden und Schließen laufen bis zum ersten await im selben Main-Actor-
    // Durchlauf. Die Completion kann hier noch nicht eingreifen; eine große
    // Datei oder künstliche Verzögerung ist dafür nicht nötig.
    let placeholder = try #require(ws.tabs.first(where: { $0.url == url }))
    #expect(placeholder.isLoading)
    ws.closeTab(id: placeholder.id)

    #expect(await waitUntil { !completions.isEmpty },
            "Auch ein geschlossener Tab muss seinen Ladeauftrag abschließen")
    #expect(completions == [false])
    #expect(!ws.tabs.contains(where: { $0.url == url }),
            "Die verspätete Completion darf den geschlossenen Tab nicht wiederherstellen")
}

// MARK: - Tests: Verworfener Platzhalter respektiert die aktuelle Tab-Wahl

@Test("loadFile: verworfener Restore-Platzhalter lässt bewusst gewählten Tab aktiv")
@MainActor
func wsLoad_discardedPlaceholderKeepsUserChosenActiveTab() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }

    let ws = Workspace(defaults: defaults)
    let urlA = try writeTmpUTF8("Datei A\n")
    let urlB = try writeTmpUTF8("Datei B\n")
    let urlC = try writeTmpUTF8("Datei C\n")
    defer {
        try? FileManager.default.removeItem(at: urlA)
        try? FileManager.default.removeItem(at: urlB)
        try? FileManager.default.removeItem(at: urlC)
    }

    // A und B vollständig laden — wie ein Restore mehrerer Dateien, bei dem
    // die ersten beiden schon fertig sind. Danach ist B der aktive Tab.
    for url in [urlA, urlB] {
        var done: Bool? = nil
        ws.loadFile(at: url) { ok in done = ok }
        _ = await waitUntil { done != nil }
        #expect(done == true, "Vorbereitendes Laden muss gelingen")
    }

    // C startet als noch laufender Restore-Ladevorgang; sein gemerkter
    // Vorgängertab ist damit B.
    var accepted = true
    var completionResult: Bool? = nil
    ws.loadFile(at: urlC, acceptance: FileLoadAcceptance { accepted }) { ok in
        completionResult = ok
    }
    #expect(ws.tabs.first(where: { $0.url == urlC })?.isLoading == true,
            "C muss als Lade-Platzhalter sichtbar sein")

    // Der Nutzer wählt während des Ladens bewusst A; anschließend wird der
    // Restore entwertet (wie nach „Projekt schließen“). Beide Schritte laufen
    // synchron auf Main, bevor die Completion drankommt — kein Race.
    let tabA = try #require(ws.tabs.first(where: { $0.url == urlA }))
    ws.activeTabID = tabA.id
    accepted = false

    // Großzügige Frist: Unter paralleler Testlast kann der Hintergrund-Task
    // des Ladevorgangs deutlich später drankommen als auf leerer Maschine.
    _ = await waitUntil(timeout: 30) { completionResult != nil }
    #expect(completionResult == false, "Entwerteter Ladevorgang muss false melden")
    #expect(ws.tabs.first(where: { $0.url == urlC }) == nil,
            "Der verworfene Platzhalter darf nicht zurückbleiben")
    // Kern des Fixes: Die bewusste Wahl A bleibt bestehen; vor dem Fix
    // sprang die Auswahl hier zeitversetzt auf den Vorgängertab B zurück.
    #expect(ws.activeTabID == tabA.id,
            "Die bewusst gewählte Registerkarte darf nicht ersetzt werden")
}

@Test("Ordner-Treffer aktiviert keinen dirty Tab mit derselben Datei")
@MainActor
func wsLoad_expectedSnapshotRejectsDirtyOpenTabBeforeActivation() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    let url = try writeTmpUTF8("Suchstand\n")
    defer { try? FileManager.default.removeItem(at: url) }

    var firstLoad: Bool? = nil
    ws.loadFile(at: url) { firstLoad = $0 }
    #expect(await waitUntil { firstLoad != nil })
    #expect(firstLoad == true)
    let canonical = url.canonicalFileURL
    let fileIndex = try #require(ws.tabs.firstIndex(where: { $0.url == canonical }))
    let expected = try #require(ws.tabs[fileIndex].diskSnapshot)
    ws.tabs[fileIndex].content = "ungesicherte Änderung\n"
    ws.tabs[fileIndex].isDirty = true
    let other = EditorTab(title: Workspace.untitledBaseName, path: "—")
    ws.tabs.append(other)
    ws.activeTabID = other.id

    var outcome: FileLoadOutcome? = nil
    ws.loadFile(
        atCanonicalURL: canonical,
        expectedDiskSnapshot: expected
    ) { outcome = $0 }

    // Typisiert: Ein dirty Tab ist kein Beleg für eine veraltete
    // Trefferbasis — die Navigation zeigt dafür einen eigenen Hinweis
    #expect(outcome == .unsavedChanges)
    #expect(ws.activeTabID == other.id)
    #expect(ws.tabs[fileIndex].content == "ungesicherte Änderung\n")
}

@Test("Ordner-Treffer veröffentlicht keinen seit der Suche geänderten Dateistand")
@MainActor
func wsLoad_expectedSnapshotRejectsChangedDiskBeforePublishing() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    let url = try writeTmpUTF8("Suchstand\n")
    defer { try? FileManager.default.removeItem(at: url) }
    let canonical = url.canonicalFileURL
    let expected = try FileSnapshot.read(from: canonical).snapshot
    try Data("neuer Plattenstand\n".utf8).write(to: canonical, options: .atomic)
    let previousActive = try #require(ws.activeTabID)

    var outcome: FileLoadOutcome? = nil
    ws.loadFile(
        atCanonicalURL: canonical,
        expectedDiskSnapshot: expected
    ) { outcome = $0 }

    #expect(ws.activeTabID == previousActive,
            "Der Ladeplatzhalter darf vor dem Snapshot-Abgleich nicht aktiv werden")
    #expect(await waitUntil(timeout: 30) { outcome != nil })
    #expect(outcome == .staleSnapshot)
    #expect(ws.activeTabID == previousActive)
    #expect(!ws.tabs.contains(where: { $0.url == canonical }))
}

@Test("Ordner-Treffer prüft auch bei einem sauberen offenen Tab erneut die Platte")
@MainActor
func wsLoad_expectedSnapshotRechecksCleanOpenTabBeforeActivation() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    let url = try writeTmpUTF8("Suchstand\n")
    defer { try? FileManager.default.removeItem(at: url) }

    var firstLoad: Bool? = nil
    ws.loadFile(at: url) { firstLoad = $0 }
    #expect(await waitUntil { firstLoad != nil })
    #expect(firstLoad == true)
    let canonical = url.canonicalFileURL
    let fileIndex = try #require(ws.tabs.firstIndex(where: { $0.url == canonical }))
    let expected = try #require(ws.tabs[fileIndex].diskSnapshot)
    let other = EditorTab(title: Workspace.untitledBaseName, path: "—")
    ws.tabs.append(other)
    ws.activeTabID = other.id
    try Data("neuer Plattenstand\n".utf8).write(to: canonical, options: .atomic)

    var outcome: FileLoadOutcome? = nil
    ws.loadFile(
        atCanonicalURL: canonical,
        expectedDiskSnapshot: expected
    ) { outcome = $0 }

    #expect(ws.activeTabID == other.id)
    #expect(await waitUntil { outcome != nil })
    #expect(outcome == .staleSnapshot)
    #expect(ws.activeTabID == other.id)
    #expect(ws.tabs[fileIndex].content == "Suchstand\n")
}

@Test("Ordner-Treffer meldet einen noch ladenden Tab getrennt vom Snapshot-Konflikt")
@MainActor
func wsLoad_expectedSnapshotReportsBusyLoadingTab() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    let url = try writeTmpUTF8("Suchstand\n")
    defer { try? FileManager.default.removeItem(at: url) }

    var firstLoad: Bool? = nil
    ws.loadFile(at: url) { firstLoad = $0 }
    #expect(await waitUntil { firstLoad != nil })
    let canonical = url.canonicalFileURL
    let fileIndex = try #require(ws.tabs.firstIndex(where: { $0.url == canonical }))
    let expected = try #require(ws.tabs[fileIndex].diskSnapshot)
    // Zustand „ein früherer Auftrag lädt noch": Der zweite Sprung darf die
    // gültige Trefferbasis dann nicht als veraltet melden.
    ws.tabs[fileIndex].isLoading = true

    var outcome: FileLoadOutcome? = nil
    ws.loadFile(
        atCanonicalURL: canonical,
        expectedDiskSnapshot: expected
    ) { outcome = $0 }

    #expect(outcome == .busyLoading)
    ws.tabs[fileIndex].isLoading = false
}

// Zwei schnelle Sprünge in dieselbe noch ladende Funddatei prüfen.
// Der zweite darf weder die Acceptance des ersten Reads entwerten noch dessen
// Platzhalter verlieren. Den Read deterministisch anhalten, um den Zustand
// unabhängig vom Scheduler herzustellen.
@Test("Zwei schnelle Ordner-Treffer derselben neuen Datei teilen den Read und führen den neuesten Sprung aus")
@MainActor
func wsLoad_folderMatchCoalescesLatestRequestForSameFile() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    await waitForInitialSearchTurn()
    let content = "eins TREFFER zwei TREFFER\n"
    let url = try writeTmpUTF8(content)
    defer { try? FileManager.default.removeItem(at: url) }
    let loaded = try FileLoader.load(url: url)
    let expected = try #require(loaded.diskSnapshot)
    let matches = BufferSearch.find(
        in: content,
        options: SearchOptions(find: "TREFFER", replace: "", isRegex: false)
    ).matches
    #expect(matches.count == 2)

    let started = DispatchSemaphore(value: 0)
    let mayFinish = DispatchSemaphore(value: 0)
    let calls = WorkspaceLoadCallCounter()
    ws.initialFileLoader = { _ in
        calls.increment()
        started.signal()
        mayFinish.wait()
        return loaded
    }

    var firstOutcome: FileLoadOutcome?
    let firstGeneration = ws.beginMatchJump()
    ws.noteMatchNavigationTarget(index: 0, generation: firstGeneration)
    ws.loadFolderMatchFile(
        atCanonicalURL: url,
        expectedDiskSnapshot: expected,
        jumpGeneration: firstGeneration
    ) { firstOutcome = $0 }
    #expect(await waitUntil {
        started.wait(timeout: .now()) == .success
    }, "Der kontrollierte Dateiread muss begonnen haben")

    var secondOutcome: FileLoadOutcome?
    var secondPosted: Bool?
    let secondGeneration = ws.beginMatchJump()
    ws.noteMatchNavigationTarget(index: 1, generation: secondGeneration)
    ws.loadFolderMatchFile(
        atCanonicalURL: url,
        expectedDiskSnapshot: expected,
        jumpGeneration: secondGeneration
    ) { outcome in
        secondOutcome = outcome
        guard outcome == .opened else { return }
        secondPosted = NotificationCenter.default.postMatchJump(
            matches[1], for: ws,
            requiring: .file(url: url, snapshot: expected),
            generation: secondGeneration
        )
    }

    #expect(firstOutcome == .cancelled,
            "Der ältere logische Auftrag muss sofort abgeschlossen werden")
    #expect(calls.value == 1,
            "Beide Treffer derselben Datei dürfen nur einen physischen Read starten")
    mayFinish.signal()

    #expect(await waitUntil { secondOutcome != nil })
    #expect(secondOutcome == .opened)
    #expect(secondPosted == true)
    #expect(ws.pendingEditorJump?.range == matches[1].range,
            "Nach dem gemeinsamen Read muss ausschließlich der neueste Treffer springen")
    #expect(ws.tabs.filter { $0.url == url }.count == 1)
}

@Test("Zusammengeführte Ordner-Treffer schließen nach Workspace-Freigabe jeden Auftrag genau einmal ab")
@MainActor
func wsLoad_folderMatchCoalescedRequestsReportOnceAfterWorkspaceDisappears() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    var workspace: Workspace? = Workspace(defaults: defaults)
    weak var releasedWorkspace = workspace
    await waitForInitialSearchTurn()
    let url = try writeTmpUTF8("eins TREFFER zwei TREFFER\n")
    defer { try? FileManager.default.removeItem(at: url) }
    let expected = try FileSnapshot.readSnapshotOnly(from: url)

    let started = DispatchSemaphore(value: 0)
    let mayFinish = DispatchSemaphore(value: 0)
    // Auch eine fehlgeschlagene Vorbedingung muss den echten Read freigeben.
    defer { mayFinish.signal() }
    let calls = WorkspaceLoadCallCounter()
    let finishedReads = WorkspaceLoadCallCounter()
    workspace?.initialFileLoader = { url in
        calls.increment()
        started.signal()
        mayFinish.wait()
        defer { finishedReads.increment() }
        return try FileLoader.load(url: url)
    }

    // Die Outcomes halten ausschließlich ihre Arrays, damit sie die tatsächliche
    // Workspace-Freigabe vor dem Readabschluss nicht selbst verhindern.
    var firstOutcomes: [FileLoadOutcome] = []
    let firstGeneration = try #require(workspace?.beginMatchJump())
    workspace?.noteMatchNavigationTarget(index: 0, generation: firstGeneration)
    workspace?.loadFolderMatchFile(
        atCanonicalURL: url,
        expectedDiskSnapshot: expected,
        jumpGeneration: firstGeneration
    ) { firstOutcomes.append($0) }
    try #require(await waitUntil {
        started.wait(timeout: .now()) == .success
    }, "Der kontrollierte Dateiread muss begonnen haben")

    var secondOutcomes: [FileLoadOutcome] = []
    let secondGeneration = try #require(workspace?.beginMatchJump())
    workspace?.noteMatchNavigationTarget(index: 1, generation: secondGeneration)
    workspace?.loadFolderMatchFile(
        atCanonicalURL: url,
        expectedDiskSnapshot: expected,
        jumpGeneration: secondGeneration
    ) { secondOutcomes.append($0) }
    try #require(firstOutcomes == [.cancelled],
                 "Das Ersetzen muss den ersten logischen Auftrag sofort einmal abschließen")
    try #require(secondOutcomes.isEmpty)
    try #require(calls.value == 1, "Beide Aufträge müssen denselben Read teilen")
    try #require(finishedReads.value == 0)

    workspace = nil
    try #require(await waitUntil { releasedWorkspace == nil },
                 "Ohne echte Workspace-Freigabe wird der Zielpfad nicht geprüft")
    try #require(finishedReads.value == 0,
                 "Der Workspace muss vor dem physischen Readabschluss verschwinden")
    mayFinish.signal()

    try #require(await waitUntil { finishedReads.value == 1 },
                 "Der echte Dateiread muss nach der Freigabe abschließen")
    #expect(await waitUntil { !secondOutcomes.isEmpty },
            "Auch der neueste logische Auftrag muss einen terminalen Abschluss erhalten")
    #expect(firstOutcomes == [.cancelled],
            "Der ersetzte Auftrag darf nach dem Readabschluss nicht erneut melden")
    #expect(secondOutcomes == [.cancelled],
            "Ohne Workspace muss der neueste Auftrag genau einmal cancelled melden")
    #expect(calls.value == 1)
}

@Test("Ein neuer erfolgreicher Ordner-Sprung löscht den Hinweis des vorherigen Dirty-Tabs")
@MainActor
func wsLoad_successfulFolderMatchClearsPreviousUnsavedNotice() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    let dirtyURL = try writeTmpUTF8("alter Suchstand\n")
    let cleanURL = try writeTmpUTF8("anderer Treffer\n")
    defer {
        try? FileManager.default.removeItem(at: dirtyURL)
        try? FileManager.default.removeItem(at: cleanURL)
    }

    var openedDirty: Bool?
    ws.loadFile(at: dirtyURL) { openedDirty = $0 }
    #expect(await waitUntil { openedDirty != nil })
    #expect(openedDirty == true)
    let dirtyIndex = try #require(ws.tabs.firstIndex(where: { $0.url == dirtyURL }))
    let dirtySnapshot = try #require(ws.tabs[dirtyIndex].diskSnapshot)
    ws.tabs[dirtyIndex].content += "ungesichert\n"
    ws.tabs[dirtyIndex].isDirty = true

    let dirtyGeneration = ws.beginMatchJump()
    ws.loadFolderMatchFile(
        atCanonicalURL: dirtyURL,
        expectedDiskSnapshot: dirtySnapshot,
        jumpGeneration: dirtyGeneration
    ) { outcome in
        if outcome != .opened {
            ws.handleFolderMatchLoadDenial(outcome,
                                           jumpGeneration: dirtyGeneration)
        }
    }
    #expect(ws.folderNavigationNotice == L10n.string(
        "Die Funddatei ist mit ungesicherten Änderungen geöffnet. Ohne Speichern schließen und erneut springen – oder speichern und danach erneut suchen."))

    let cleanSnapshot = try FileSnapshot.readSnapshotOnly(from: cleanURL)
    var cleanOutcome: FileLoadOutcome?
    let cleanGeneration = ws.beginMatchJump()
    ws.loadFolderMatchFile(
        atCanonicalURL: cleanURL,
        expectedDiskSnapshot: cleanSnapshot,
        jumpGeneration: cleanGeneration
    ) { outcome in
        cleanOutcome = outcome
        if outcome != .opened {
            ws.handleFolderMatchLoadDenial(outcome,
                                           jumpGeneration: cleanGeneration)
        }
    }

    #expect(ws.folderNavigationNotice == nil,
            "Schon der neue Versuch darf den alten Dirty-Hinweis nicht weiter anzeigen")
    #expect(await waitUntil { cleanOutcome != nil })
    #expect(cleanOutcome == .opened)
    #expect(ws.folderNavigationNotice == nil)
}

@Test("Ein veralteter Folgeauftrag löscht den Hinweis des neuesten Sprungs nicht")
@MainActor
func wsLoad_staleRecursiveFolderMatchKeepsNewestNotice() async throws {
    // Drei überlappende Aufträge:
    //   A  liest die Funddatei, der Read wird künstlich angehalten.
    //   A' springt zur selben Datei mit einem anderen Snapshot — ersetzt den
    //      wartenden Auftrag; die Read-Completion startet dafür später einen
    //      Folgeauftrag B mit A's Generation.
    //   C  springt zu einer dirty geöffneten Datei und setzt den Hinweis.
    // Läuft A's Read danach aus, darf der veraltete Folgeauftrag B den
    // Hinweis von C nicht löschen — vorher stand das Löschen vor dem
    // Generations-Guard.
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    let content = "eins TREFFER\n"
    let url = try writeTmpUTF8(content)
    let dirtyURL = try writeTmpUTF8("alter Suchstand\n")
    defer {
        try? FileManager.default.removeItem(at: url)
        try? FileManager.default.removeItem(at: dirtyURL)
    }
    let loaded = try FileLoader.load(url: url)
    let snapshotA = try #require(loaded.diskSnapshot)
    // Zweiter, abweichender Snapshot derselben Datei — als hätte ein neuer
    // Suchlauf die Datei in geändertem Zustand gelesen.
    try (content + "zwei\n").write(to: url, atomically: true, encoding: .utf8)
    let snapshotAPrime = try FileSnapshot.readSnapshotOnly(from: url)
    #expect(snapshotA != snapshotAPrime)

    // Dirty-Tab für Auftrag C vorbereiten.
    var openedDirty: Bool?
    ws.loadFile(at: dirtyURL) { openedDirty = $0 }
    #expect(await waitUntil { openedDirty != nil })
    let dirtyIndex = try #require(ws.tabs.firstIndex(where: { $0.url == dirtyURL }))
    let dirtySnapshot = try #require(ws.tabs[dirtyIndex].diskSnapshot)
    ws.tabs[dirtyIndex].content += "ungesichert\n"
    ws.tabs[dirtyIndex].isDirty = true

    let started = DispatchSemaphore(value: 0)
    let mayFinish = DispatchSemaphore(value: 0)
    ws.initialFileLoader = { _ in
        started.signal()
        mayFinish.wait()
        return loaded
    }

    var outcomeA: FileLoadOutcome?
    let generationA = ws.beginMatchJump()
    ws.loadFolderMatchFile(atCanonicalURL: url, expectedDiskSnapshot: snapshotA,
                           jumpGeneration: generationA) { outcomeA = $0 }
    #expect(await waitUntil { started.wait(timeout: .now()) == .success })

    var outcomeAPrime: FileLoadOutcome?
    let generationAPrime = ws.beginMatchJump()
    ws.loadFolderMatchFile(atCanonicalURL: url, expectedDiskSnapshot: snapshotAPrime,
                           jumpGeneration: generationAPrime) { outcomeAPrime = $0 }
    #expect(outcomeA == .cancelled)

    let generationC = ws.beginMatchJump()
    ws.loadFolderMatchFile(atCanonicalURL: dirtyURL, expectedDiskSnapshot: dirtySnapshot,
                           jumpGeneration: generationC) { outcome in
        if outcome != .opened {
            ws.handleFolderMatchLoadDenial(outcome, jumpGeneration: generationC)
        }
    }
    let unsavedNotice = L10n.string(
        "Die Funddatei ist mit ungesicherten Änderungen geöffnet. Ohne Speichern schließen und erneut springen – oder speichern und danach erneut suchen.")
    #expect(ws.folderNavigationNotice == unsavedNotice)

    // A's Read ausläufen lassen → Folgeauftrag B (Generation A') startet und
    // muss als veraltet abgewiesen werden, ohne den Hinweis anzufassen.
    mayFinish.signal()
    #expect(await waitUntil { outcomeAPrime != nil })
    #expect(outcomeAPrime == .cancelled)
    #expect(ws.folderNavigationNotice == unsavedNotice,
            "Der Hinweis des neuesten Sprungs muss den Abschluss älterer Aufträge überleben")
}

@Test("Umbenennen während des ersten Reads lädt den Platzhalter unter dem neuen Pfad fertig")
@MainActor
func wsLoad_renameDuringInitialReadRestartsLoadForNewPath() async throws {
    // `handleFileTreeMoveLocally` benennt den Ladeplatzhalter während des Reads
    // um. Der Read muss dem neuen Pfad folgen, statt den Tab im Ladezustand zu lassen.
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    let original = try writeTmpUTF8("Inhalt vor dem Umbenennen\n")
    let renamed = original.deletingLastPathComponent()
        .appendingPathComponent("fastra-wsload-renamed-\(UUID().uuidString).txt")
        .canonicalFileURL
    defer {
        try? FileManager.default.removeItem(at: original)
        try? FileManager.default.removeItem(at: renamed)
    }

    // Der erste Read hält an, bis der Test die Umbenennung erledigt hat. Die
    // gelesenen URLs zeigen, dass danach ein zweiter Read am neuen Pfad läuft.
    let started = DispatchSemaphore(value: 0)
    let mayFinish = DispatchSemaphore(value: 0)
    let readURLs = WorkspaceLoadURLRecorder()
    ws.initialFileLoader = { url in
        readURLs.append(url)
        if readURLs.count == 1 {
            started.signal()
            mayFinish.wait()
        }
        return try FileLoader.load(url: url)
    }

    var outcome: FileLoadOutcome?
    ws.loadFile(atCanonicalURL: original) { outcome = $0 }
    #expect(await waitUntil { started.wait(timeout: .now()) == .success })
    let tabID = try #require(ws.tabs.first(where: { $0.url == original })?.id)

    // Umbenennen wie die Seitenleiste: erst die Platte, dann die Tabs.
    try FileManager.default.moveItem(at: original, to: renamed)
    ws.handleFileTreeMove(from: original, to: renamed)
    #expect(ws.tabs.first(where: { $0.id == tabID })?.url == renamed)
    #expect(outcome == nil, "Vor Abschluss des Reads darf nichts gemeldet werden")

    mayFinish.signal()
    #expect(await waitUntil { outcome != nil })
    #expect(outcome == .opened)
    let tab = try #require(ws.tabs.first(where: { $0.id == tabID }))
    #expect(!tab.isLoading, "Der umbenannte Tab darf nicht im Ladezustand hängen bleiben")
    #expect(tab.url == renamed)
    #expect(tab.content == "Inhalt vor dem Umbenennen\n")
    #expect(readURLs.urls == [original, renamed],
            "Nach der Umbenennung muss genau ein zweiter Read am neuen Pfad laufen")
    #expect(ws.tabs.filter { $0.id == tabID }.count == 1)
}

/// Thread-sicherer Mitschnitt der gelesenen Pfade; der Test liest ihn auf
/// Main, während `initialFileLoader` ihn im detached Task füllt.
private final class WorkspaceLoadURLRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [URL] = []

    var urls: [URL] { lock.withLock { recorded } }
    var count: Int { lock.withLock { recorded.count } }

    func append(_ url: URL) {
        lock.withLock { recorded.append(url) }
    }
}

@Test("Der auf den neuen Pfad umgehängte Read bedient keinen Ordner-Sprung des alten Pfads")
@MainActor
func wsLoad_renamedReadDoesNotServeFolderMatchJumpOfOldPath() async throws {
    // Nach Umbenennen während des Reads einen Treffer des alten Pfads erneut
    // anklicken. Dessen wartender Auftrag darf nicht `.opened` mit dem Ergebnis
    // der umbenannten Datei erhalten; URL und Completion müssen zusammengehören.
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    await waitForInitialSearchTurn()
    let original = try writeTmpUTF8("Inhalt vor dem Umbenennen\n")
    let renamed = original.deletingLastPathComponent()
        .appendingPathComponent("fastra-wsload-renamed-\(UUID().uuidString).txt")
        .canonicalFileURL
    defer {
        try? FileManager.default.removeItem(at: original)
        try? FileManager.default.removeItem(at: renamed)
    }
    let snapshot = try FileSnapshot.readSnapshotOnly(from: original)

    // Nur der erste Read hält an; er deckt die Umbenennung und den zweiten
    // Trefferklick ab. Alle weiteren Reads laufen normal durch.
    let started = DispatchSemaphore(value: 0)
    let mayFinish = DispatchSemaphore(value: 0)
    let readURLs = WorkspaceLoadURLRecorder()
    ws.initialFileLoader = { url in
        readURLs.append(url)
        if readURLs.count == 1 {
            started.signal()
            mayFinish.wait()
        }
        return try FileLoader.load(url: url)
    }

    var warnings: [Workspace.Warning] = []
    ws.warningHandler = { warnings.append($0) }
    var firstOutcomes: [FileLoadOutcome] = []
    let firstGeneration = ws.beginMatchJump()
    ws.loadFolderMatchFile(atCanonicalURL: original,
                           expectedDiskSnapshot: snapshot,
                           jumpGeneration: firstGeneration) { firstOutcomes.append($0) }
    #expect(await waitUntil { started.wait(timeout: .now()) == .success },
            "Der kontrollierte Dateiread muss begonnen haben")
    let placeholderID = try #require(ws.tabs.first(where: { $0.url == original })?.id)

    // Umbenennen wie die Seitenleiste: erst die Platte, dann die Tabs.
    try FileManager.default.moveItem(at: original, to: renamed)
    ws.handleFileTreeMove(from: original, to: renamed)
    #expect(ws.tabs.first(where: { $0.id == placeholderID })?.url == renamed)

    // Zweiter Klick auf den noch sichtbaren Treffer des alten Pfads.
    var secondOutcomes: [FileLoadOutcome] = []
    let secondGeneration = ws.beginMatchJump()
    ws.loadFolderMatchFile(atCanonicalURL: original,
                           expectedDiskSnapshot: snapshot,
                           jumpGeneration: secondGeneration) { secondOutcomes.append($0) }
    #expect(firstOutcomes == [.cancelled],
            "Der ältere logische Auftrag muss durch den neueren abgelöst werden")

    mayFinish.signal()
    #expect(await waitUntil { !secondOutcomes.isEmpty })

    // Der neueste Auftrag zeigt auf den alten Pfad; dort liegt seit der
    // Umbenennung nichts mehr. Er muss das melden statt den Erfolg der
    // umbenannten Datei zu übernehmen.
    #expect(secondOutcomes == [.failed],
            "Der Sprung zum alten Pfad darf nicht das Ergebnis der umbenannten Datei bekommen")
    #expect(readURLs.urls.contains(original),
            "Der neueste Auftrag braucht einen eigenen Read auf seinem eigenen Pfad")
    #expect(readURLs.urls.contains(renamed),
            "Der umgehängte Read muss den neuen Pfad zu Ende lesen")

    // Der umbenannte Platzhalter darf davon unberührt fertig laden.
    #expect(await waitUntil {
        ws.tabs.first(where: { $0.id == placeholderID })?.isLoading == false
    }, "Der umbenannte Tab muss den Ladezustand verlassen")
    let renamedTab = try #require(ws.tabs.first(where: { $0.id == placeholderID }))
    #expect(renamedTab.url == renamed)
    #expect(renamedTab.content == "Inhalt vor dem Umbenennen\n")
    // Erst nach Abschluss beider Reads zählen: Auch die Completion des
    // umbenannten Platzhalters darf keinen Auftrag ein zweites Mal melden.
    #expect(firstOutcomes == [.cancelled])
    #expect(secondOutcomes == [.failed])
    #expect(warnings == [.loadFailed(original)])
    #expect(ws.tabs.filter { $0.url == original }.isEmpty,
            "Für den verschwundenen alten Pfad darf kein Platzhalter zurückbleiben")
}

@Test("Ein erneut aus dem Abbruchcallback gestarteter Ordner-Sprung bleibt der neueste Auftrag")
@MainActor
func wsLoad_folderMatchReplacementKeepsReentrantRequest() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let ws = Workspace(defaults: defaults)
    await waitForInitialSearchTurn()
    let url = try writeTmpUTF8("Treffer\n")
    defer { try? FileManager.default.removeItem(at: url) }
    let expected = try FileSnapshot.readSnapshotOnly(from: url)
    let started = DispatchSemaphore(value: 0)
    let mayFinish = DispatchSemaphore(value: 0)
    defer { mayFinish.signal() }
    let calls = WorkspaceLoadCallCounter()
    ws.initialFileLoader = { url in
        calls.increment()
        started.signal()
        mayFinish.wait()
        return try FileLoader.load(url: url)
    }

    var firstOutcomes: [FileLoadOutcome] = []
    var secondOutcomes: [FileLoadOutcome] = []
    var reentrantOutcomes: [FileLoadOutcome] = []
    ws.loadFolderMatchFile(
        atCanonicalURL: url, expectedDiskSnapshot: expected,
        jumpGeneration: ws.beginMatchJump()
    ) { [weak ws] outcome in
        firstOutcomes.append(outcome)
        guard outcome == .cancelled, let ws else { return }
        ws.loadFolderMatchFile(
            atCanonicalURL: url, expectedDiskSnapshot: expected,
            jumpGeneration: ws.beginMatchJump()
        ) { reentrantOutcomes.append($0) }
    }
    try #require(await waitUntil { started.wait(timeout: .now()) == .success })
    ws.loadFolderMatchFile(
        atCanonicalURL: url, expectedDiskSnapshot: expected,
        jumpGeneration: ws.beginMatchJump()
    ) { secondOutcomes.append($0) }

    try #require(firstOutcomes == [.cancelled])
    try #require(secondOutcomes == [.cancelled],
                 "Der Rückruf des ersten Auftrags muss den zweiten bereits ablösen können")
    try #require(reentrantOutcomes.isEmpty)
    try #require(calls.value == 1)
    mayFinish.signal()
    #expect(await waitUntil { !reentrantOutcomes.isEmpty })
    #expect(firstOutcomes == [.cancelled])
    #expect(secondOutcomes == [.cancelled])
    #expect(reentrantOutcomes == [.opened])
    #expect(calls.value == 1)
    #expect(ws.tabs.first(where: { $0.url == url })?.content == "Treffer\n")
}

@Test("Ein Ordner-Sprung mit neuem Snapshot schließt nach Readneustart und Workspace-Freigabe einmal ab")
@MainActor
func wsLoad_folderMatchSnapshotRestartReportsAfterWorkspaceDisappears() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    var workspace: Workspace? = Workspace(defaults: defaults)
    weak var releasedWorkspace = workspace
    await waitForInitialSearchTurn()
    let url = try writeTmpUTF8("alter Treffer\n")
    defer { try? FileManager.default.removeItem(at: url) }
    let originalSnapshot = try FileSnapshot.readSnapshotOnly(from: url)
    let firstStarted = DispatchSemaphore(value: 0)
    let firstMayFinish = DispatchSemaphore(value: 0)
    let nextStarted = DispatchSemaphore(value: 0)
    let nextMayFinish = DispatchSemaphore(value: 0)
    defer {
        firstMayFinish.signal()
        nextMayFinish.signal()
    }
    let calls = WorkspaceLoadCallCounter()
    let finishedReads = WorkspaceLoadCallCounter()
    workspace?.initialFileLoader = { url in
        calls.increment()
        if calls.value == 1 {
            firstStarted.signal()
            firstMayFinish.wait()
        } else {
            nextStarted.signal()
            nextMayFinish.wait()
        }
        defer { finishedReads.increment() }
        return try FileLoader.load(url: url)
    }

    var firstOutcomes: [FileLoadOutcome] = []
    let firstGeneration = try #require(workspace?.beginMatchJump())
    workspace?.loadFolderMatchFile(
        atCanonicalURL: url, expectedDiskSnapshot: originalSnapshot,
        jumpGeneration: firstGeneration
    ) { firstOutcomes.append($0) }
    try #require(await waitUntil { firstStarted.wait(timeout: .now()) == .success })
    try "neuer Treffer mit geändertem Snapshot\n".write(to: url, atomically: true, encoding: .utf8)
    let newSnapshot = try FileSnapshot.readSnapshotOnly(from: url)
    try #require(newSnapshot != originalSnapshot)
    var latestOutcomes: [FileLoadOutcome] = []
    let latestGeneration = try #require(workspace?.beginMatchJump())
    workspace?.loadFolderMatchFile(
        atCanonicalURL: url, expectedDiskSnapshot: newSnapshot,
        jumpGeneration: latestGeneration
    ) { latestOutcomes.append($0) }
    try #require(firstOutcomes == [.cancelled])
    firstMayFinish.signal()
    try #require(await waitUntil { nextStarted.wait(timeout: .now()) == .success },
                 "Der neue Snapshot muss einen eigenen Read erhalten")
    try #require(calls.value == 2 && finishedReads.value == 1)
    try #require(latestOutcomes.isEmpty)

    workspace = nil
    try #require(await waitUntil { releasedWorkspace == nil })
    try #require(finishedReads.value == 1)
    nextMayFinish.signal()
    #expect(await waitUntil { !latestOutcomes.isEmpty })
    #expect(firstOutcomes == [.cancelled])
    #expect(latestOutcomes == [.cancelled])
    #expect(calls.value == 2 && finishedReads.value == 2)
}

@Test("Nach Umbenennen und Workspace-Freigabe meldet der verspätete umgehängte Read keinen alten Auftrag")
@MainActor
func wsLoad_folderMatchTransferredReadReportsAfterWorkspaceDisappears() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    var workspace: Workspace? = Workspace(defaults: defaults)
    weak var releasedWorkspace = workspace
    await waitForInitialSearchTurn()
    let original = try writeTmpUTF8("Treffer vor dem Umbenennen\n")
    let renamed = original.deletingLastPathComponent()
        .appendingPathComponent("fastra-wsload-renamed-\(UUID().uuidString).txt")
        .canonicalFileURL
    defer {
        try? FileManager.default.removeItem(at: original)
        try? FileManager.default.removeItem(at: renamed)
    }
    let snapshot = try FileSnapshot.readSnapshotOnly(from: original)
    let firstStarted = DispatchSemaphore(value: 0)
    let firstMayFinish = DispatchSemaphore(value: 0)
    let transferredStarted = DispatchSemaphore(value: 0)
    let transferredMayFinish = DispatchSemaphore(value: 0)
    let movedStarted = DispatchSemaphore(value: 0)
    let movedMayFinish = DispatchSemaphore(value: 0)
    defer {
        firstMayFinish.signal()
        transferredMayFinish.signal()
        movedMayFinish.signal()
    }
    let calls = WorkspaceLoadCallCounter()
    let finishedReads = WorkspaceLoadCallCounter()
    workspace?.initialFileLoader = { url in
        calls.increment()
        if calls.value == 1 {
            firstStarted.signal()
            firstMayFinish.wait()
        } else if url == original {
            transferredStarted.signal()
            transferredMayFinish.wait()
        } else {
            movedStarted.signal()
            movedMayFinish.wait()
        }
        defer { finishedReads.increment() }
        return try FileLoader.load(url: url)
    }

    var firstOutcomes: [FileLoadOutcome] = []
    let firstGeneration = try #require(workspace?.beginMatchJump())
    workspace?.loadFolderMatchFile(
        atCanonicalURL: original, expectedDiskSnapshot: snapshot,
        jumpGeneration: firstGeneration
    ) { firstOutcomes.append($0) }
    try #require(await waitUntil { firstStarted.wait(timeout: .now()) == .success })
    try FileManager.default.moveItem(at: original, to: renamed)
    workspace?.handleFileTreeMove(from: original, to: renamed)
    var latestOutcomes: [FileLoadOutcome] = []
    let latestGeneration = try #require(workspace?.beginMatchJump())
    workspace?.loadFolderMatchFile(
        atCanonicalURL: original, expectedDiskSnapshot: snapshot,
        jumpGeneration: latestGeneration
    ) { latestOutcomes.append($0) }
    try #require(firstOutcomes == [.cancelled])
    firstMayFinish.signal()
    try #require(await waitUntil { transferredStarted.wait(timeout: .now()) == .success })
    try #require(await waitUntil { movedStarted.wait(timeout: .now()) == .success })
    try #require(calls.value == 3 && finishedReads.value == 1)
    try #require(latestOutcomes.isEmpty)

    workspace = nil
    try #require(await waitUntil { releasedWorkspace == nil })
    // Erst den umgehängten Read beenden. Sein alter Wartender wurde bereits
    // übertragen und darf weder den ersetzten noch den neuesten Auftrag melden.
    movedMayFinish.signal()
    try #require(await waitUntil { finishedReads.value == 2 })
    await waitForInitialSearchTurn()
    #expect(firstOutcomes == [.cancelled])
    #expect(latestOutcomes.isEmpty)
    transferredMayFinish.signal()
    #expect(await waitUntil { !latestOutcomes.isEmpty })
    await waitForInitialSearchTurn()
    #expect(firstOutcomes == [.cancelled])
    #expect(latestOutcomes == [.cancelled])
    #expect(calls.value == 3 && finishedReads.value == 3)
}

@Test("Normale Loadernähte lesen außerhalb Main, auch nach Encodingwechsel und Plattenmutation")
@MainActor
func wsLoad_loaderSeamsStayOffMain() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let url = try writeTmpUTF8("Hintergrund-Read\n")
    defer { try? FileManager.default.removeItem(at: url) }
    let ws = Workspace(defaults: defaults)
    let reads = WorkspaceLoadCallCounter()
    ws.initialFileLoader = { url in
        #expect(!Thread.isMainThread)
        reads.increment()
        return try FileLoader.load(url: url)
    }
    ws.reloadFileLoader = { url in
        #expect(!Thread.isMainThread)
        reads.increment()
        return try FileLoader.load(url: url)
    }
    ws.reopenFileLoader = { url, encoding in
        #expect(!Thread.isMainThread)
        reads.increment()
        return try FileLoader.load(url: url, forcedEncoding: encoding)
    }
    var opened = false
    ws.loadFile(at: url) { opened = $0 }
    #expect(await waitUntil { opened })
    let tabID = try #require(ws.tabs.first(where: { $0.url == url })?.id)
    ws.reloadTabFromDisk(id: tabID)
    #expect(await waitUntil { ws.tabs.first(where: { $0.id == tabID })?.isLoading == false })
    ws.reopenActiveTab(withEncoding: .utf8)
    #expect(await waitUntil { ws.tabs.first(where: { $0.id == tabID })?.isLoading == false })
    ws.reloadOpenTabs(for: [url])
    #expect(await waitUntil { ws.tabs.first(where: { $0.id == tabID })?.isLoading == false })
    #expect(reads.value == 4)
    #expect(ws.tabs.first(where: { $0.id == tabID })?.content == "Hintergrund-Read\n")
}

@Test("Ein begonnener Mainabschluss hält den Workspace durch eine reentrante Acceptance bis zur Rückmeldung")
@MainActor
func wsLoad_acceptanceCanReleaseLastWorkspaceReferenceDuringCompletion() async throws {
    let (defaults, suite) = makeFreshDefaults()
    defer { defaults.removePersistentDomain(forName: suite) }
    let url = try writeTmpUTF8("Angenommener Inhalt\n")
    defer { try? FileManager.default.removeItem(at: url) }
    var workspace: Workspace? = Workspace(defaults: defaults)
    weak var releasedWorkspace: Workspace?
    releasedWorkspace = workspace
    var acceptanceCalls = 0
    var outcomes: [Bool] = []
    var contentAtOutcome: String?
    workspace?.loadFile(at: url, acceptance: FileLoadAcceptance {
        acceptanceCalls += 1
        if acceptanceCalls == 2 { workspace = nil }
        return true
    }) { opened in
        outcomes.append(opened)
        contentAtOutcome = releasedWorkspace?.tabs.first(where: { $0.url == url })?.content
    }
    #expect(await waitUntil { !outcomes.isEmpty })
    #expect(acceptanceCalls == 2)
    #expect(outcomes == [true])
    #expect(contentAtOutcome == "Angenommener Inhalt\n")
    #expect(releasedWorkspace == nil)
}
