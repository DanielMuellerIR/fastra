import AppKit

/// Selbsttests für den Git-Änderungen-Tab. Start, Zeitbudget und Abschluss
/// verwenden dieselben Dienste wie die übrigen In-App-Selbsttests.
final class SelfTestGitChanges {
    struct Runtime {
        let currentWorkspace: () -> Workspace?
        let missingWorkspaceMessage: String
        let workspaceDefaults: () -> UserDefaults
        let mainWindowForAXChecks: () -> NSWindow?
        let markerView: (String, NSView) -> NSView?
        let enclosingScrollView: (NSView) -> NSScrollView?
        let scrollChangesList: (NSScrollView, CGFloat) -> Void
        let sendMouseClick: (NSPoint, NSWindow, NSEvent.ModifierFlags, Bool, Int) -> Bool
        let postKey: (String, UInt16, Int, NSEvent.ModifierFlags) -> Void
        let capture: (NSWindow, @escaping (Data?) -> Void) -> Void
        let waitFor: (TimeInterval, TimeInterval, @escaping () -> Bool,
                      @escaping (SelfTestPollBudget) -> Void, @escaping () -> Void) -> Void
        let waitForAsync: (TimeInterval, TimeInterval, @escaping (@escaping (Bool) -> Void) -> Void,
                           @escaping (SelfTestPollBudget) -> Void, @escaping () -> Void) -> Void
        let finish: (SelfTestOutcome, String) -> Never
        let runGitSequence: ([[String]], URL, @escaping (Bool, String) -> Void) -> Void
        let dumpMainWindowThenExit: (String) -> Void
    }

    private let runtime: Runtime

    /// Zeigt bei Klick-Fehlschlägen, welche View das Event angenommen hat.
    private var lastHitTestChain = ""

    init(runtime: Runtime) { self.runtime = runtime }

    private func workspaceDefaults() -> UserDefaults { runtime.workspaceDefaults() }

    private func mainWindowForAXChecks() -> NSWindow? { runtime.mainWindowForAXChecks() }

    private func markerView(id: String, in view: NSView) -> NSView? { runtime.markerView(id, view) }

    private func enclosingScrollView(of view: NSView) -> NSScrollView? { runtime.enclosingScrollView(view) }

    private func scrollGitChangesList(_ scroll: NSScrollView, by points: CGFloat) {
        runtime.scrollChangesList(scroll, points)
    }

    private func sendMouseClick(at point: NSPoint, in window: NSWindow,
                                modifiers: NSEvent.ModifierFlags, viaApp: Bool = false,
                                clickCount: Int = 1) -> Bool {
        runtime.sendMouseClick(point, window, modifiers, viaApp, clickCount)
    }

    private func waitFor(budget: TimeInterval, pause: TimeInterval,
                         condition: @escaping () -> Bool,
                         onTimeout: @escaping (SelfTestPollBudget) -> Void,
                         then body: @escaping () -> Void) {
        runtime.waitFor(budget, pause, condition, onTimeout, body)
    }

    private func waitForAsync(budget: TimeInterval, pause: TimeInterval,
                              check: @escaping (@escaping (Bool) -> Void) -> Void,
                              onTimeout: @escaping (SelfTestPollBudget) -> Void,
                              then body: @escaping () -> Void) {
        runtime.waitForAsync(budget, pause, check, onTimeout, body)
    }

    private func finish(_ ok: Bool, _ message: String) -> Never {
        runtime.finish(ok ? .pass : .fail, message)
    }

    private func finish(_ outcome: SelfTestOutcome, _ message: String) -> Never {
        runtime.finish(outcome, message)
    }

    private func runGitSequence(_ commands: [[String]], in directory: URL,
                                _ completion: @escaping (Bool, String) -> Void) {
        runtime.runGitSequence(commands, directory, completion)
    }

    private func dumpMainWindowThenExit(prefix: String) { runtime.dumpMainWindowThenExit(prefix) }

    /// SwiftUI behält alte Zeilen verborgen im Ansichtsbaum. Beim Wechsel
    /// zwischen Listen- und Baumansicht zählen nur sichtbare Marker.
    private func visibleMarker(_ id: String, in view: NSView) -> NSView? {
        guard !view.isHiddenOrHasHiddenAncestor else { return nil }
        if view.accessibilityIdentifier() == id && !view.visibleRect.isEmpty { return view }
        for child in view.subviews {
            if let matching = self.visibleMarker(id, in: child) { return matching }
        }
        return nil
    }

    func runGitIgnoreFileTest() {
        guard GitRunner.isAvailable else { self.finish(.skip, "git nicht verfügbar") }
        guard let workspace = self.runtime.currentWorkspace() else { self.finish(false, "Workspace fehlt") }
        workspace.gitInteraction.presentsDialogs = false
        let repo = selfTestTemporaryDirectory().appendingPathComponent("fastra-gitignore-\(UUID())")
        let path = ".local[1]*? "
        let sibling = ".local1generatedx "
        let original = "# Lokale Regeln\r\n*.scratch"
        let fm = FileManager.default
        let ignoreFile = repo.appendingPathComponent(".gitignore")
        func complete(_ passed: Bool, _ detail: String) -> Never {
            try? fm.removeItem(at: repo)
            self.finish(passed, detail)
        }
        do {
            try fm.createDirectory(at: repo, withIntermediateDirectories: true)
            try Data(original.utf8).write(to: ignoreFile)
            try Data("behalten".utf8).write(to: repo.appendingPathComponent(path))
            try Data().write(to: repo.appendingPathComponent(sibling))
        } catch {
            complete(false, error.localizedDescription)
        }
        self.runGitSequence([["init", "-q"], ["add", "--", ".gitignore"]], in: repo) { ok, error in
            guard ok else { complete(false, error) }
            DispatchQueue.main.async {
                workspace.openProject(at: repo)
                var target: (NSWindow, NSPoint)?
                self.waitFor(budget: 5, pause: 0.05, condition: {
                    guard let change = workspace.gitStatus?.unstagedChanges.first(where: { $0.path == path }),
                          let window = self.mainWindowForAXChecks(), let content = window.contentView,
                          let marker = self.markerView(id: "gitChangeRow-unstaged-\(change.rawPath.hashValue)",
                                                  in: content) else { return false }
                    target = (window, marker.convert(NSPoint(x: marker.bounds.midX, y: marker.bounds.midY), to: nil))
                    return true
                }, onTimeout: { book in
                    complete(false, "Unversionierte Zeile fehlt — \(book.summary)")
                }, then: {
                    guard let (window, point) = target else { complete(false, "Zeilenposition fehlt") }
                    var selected = false
                    var shownMenu: NSMenu?
                    let observer = NotificationCenter.default.addObserver(
                        forName: NSMenu.didBeginTrackingNotification, object: nil, queue: .main
                    ) { notification in
                        guard let menu = notification.object as? NSMenu else { return }
                        shownMenu = menu
                        let timer = Timer(timeInterval: 0.05, repeats: false) { _ in
                            let index = menu.indexOfItem(withTitle: L10n.string("Datei in .gitignore aufnehmen"))
                            if index >= 0, menu.item(at: index)?.isEnabled == true {
                                selected = true
                                menu.performActionForItem(at: index)
                            }
                            menu.cancelTracking()
                        }
                        RunLoop.main.add(timer, forMode: .eventTracking)
                    }
                    for type in [NSEvent.EventType.rightMouseDown, .rightMouseUp] {
                        guard let event = NSEvent.mouseEvent(
                            with: type, location: point, modifierFlags: [],
                            timestamp: ProcessInfo.processInfo.systemUptime,
                            windowNumber: window.windowNumber, context: nil,
                            eventNumber: 0, clickCount: 1, pressure: type == .rightMouseUp ? 0 : 1
                        ) else { complete(false, "Rechtsklick konnte nicht erzeugt werden") }
                        NSApp.postEvent(event, atStart: false)
                    }
                    self.waitFor(budget: 5, pause: 0.05, condition: {
                        selected && workspace.gitStatus?.unstagedChanges.contains(where: { $0.path == path }) == false
                    }, onTimeout: { book in
                        shownMenu?.cancelTracking()
                        NotificationCenter.default.removeObserver(observer)
                        complete(false, "Kontextmenü=\(shownMenu != nil), Befehl ausgelöst=\(selected) — \(book.summary)")
                    }, then: {
                        NotificationCenter.default.removeObserver(observer)
                        let expected = original + "\r\n/.local\\[1]\\*\\?\\ \r\n"
                        let ignoredOnlyTarget = workspace.gitStatus?.unstagedChanges.contains(where: { $0.path == sibling }) == true
                        let targetPreserved = (try? Data(contentsOf: repo.appendingPathComponent(path))) == Data("behalten".utf8)
                        let ignoreMatches = (try? Data(contentsOf: ignoreFile)) == Data(expected.utf8)
                        complete(ignoredOnlyTarget && targetPreserved && ignoreMatches,
                                 "Kontextmenü, genauer Pfad mit Sonderzeichen, Dateierhalt und bestehende Ignore-Regeln")
                    })
                })
            }
        }
    }

    /// Reproduziert den gemeldeten realen Bedienfall: `git status` fasst einen
    /// vollständig unversionierten Ordner als `material/` zusammen. Der echte
    /// Plus-Knopf dieser SwiftUI-Zeile muss den Ordnerinhalt stagen; der
    /// umgebende Ein-/Doppelklickpfad darf den Ordner nicht als Datei öffnen.
    func runGitStageFolderTest() {
        guard ProcessInfo.processInfo.environment["FASTRA_SIDEBAR"] == "changes" else {
            self.finish(false, "Launch-Fixture FASTRA_SIDEBAR=changes fehlt")
        }
        guard let ws = self.runtime.currentWorkspace() else { self.finish(false, self.runtime.missingWorkspaceMessage) }
        guard GitRunner.isAvailable else {
            self.finish(.skip, "git nicht verfügbar — Git-Ansicht bleibt erwartungsgemäß verborgen")
        }
        ws.gitInteraction.presentsDialogs = false

        let fm = FileManager.default
        let base = selfTestTemporaryDirectory()
            .appendingPathComponent("fastra-gitstagefolder-\(UUID().uuidString)")
        let repo = base.appendingPathComponent("working-copy")
        do {
            try fm.createDirectory(at: repo, withIntermediateDirectories: true)
            try "Basis\n".write(to: repo.appendingPathComponent("README.md"),
                                atomically: true, encoding: .utf8)
        } catch {
            self.finish(false, "(setup) \(error.localizedDescription)")
        }

        let setup: [[String]] = [
            ["init", "-b", "main"],
            ["config", "user.email", "t@t"],
            ["config", "user.name", "T"],
            ["config", "status.showUntrackedFiles", "normal"],
            ["add", "--", "README.md"],
            ["commit", "-m", "init"],
        ]
        self.runGitSequence(setup, in: repo) { ok, error in
            guard ok else {
                try? fm.removeItem(at: base)
                self.finish(false, "(setup git) \(error)")
            }
            let material = repo.appendingPathComponent("material", isDirectory: true)
            do {
                try fm.createDirectory(at: material, withIntermediateDirectories: true)
                try "Notizen\n".write(to: material.appendingPathComponent("chat.txt"),
                                      atomically: true, encoding: .utf8)
                try Data("Bilddaten".utf8).write(
                    to: material.appendingPathComponent("portrait.jpg"))
            } catch {
                try? fm.removeItem(at: base)
                self.finish(false, "(material setup) \(error.localizedDescription)")
            }
            DispatchQueue.main.async {
                ws.openProject(at: repo)
                self.pollGitStageFolderRow(ws, base: base, repo: repo,
                                      material: material)
            }
        }
    }

    /// Wartet auf die wirklich gerenderte, zusammengefasste `material/`-Zeile
    /// und klickt deren Plus über AppKits Fenster-Hit-Testing.
    private func pollGitStageFolderRow(_ ws: Workspace, base: URL,
                                              repo: URL, material: URL) {
        // Zwei Stufen in einer Frist (wie zuvor der gemeinsame Tick-Zähler):
        // erst die zusammengefasste Zeile, dann ihre Hover-Knöpfe.
        var stage = 0
        var found: (window: NSWindow, content: NSView, stage: NSView, discard: NSView)?
        self.waitFor(budget: 5, pause: 0.05,
                condition: {
                    guard let change = ws.gitStatus?.unstagedChanges.first(where: {
                        $0.path == "material/" && $0.unstaged == .untracked
                    }), let window = self.mainWindowForAXChecks(),
                          let content = window.contentView else {
                        stage = 0
                        return false
                    }
                    stage = 1
                    let stageMarkerID = "gitStageAction-\(change.rawPath.hashValue)"
                    let discardMarkerID = "gitDiscardAction-\(change.rawPath.hashValue)"
                    guard let stageMarker = self.markerView(id: stageMarkerID, in: content),
                          let discardMarker = self.markerView(id: discardMarkerID, in: content) else {
                        return false
                    }
                    found = (window, content, stageMarker, discardMarker)
                    return true
                },
                onTimeout: { book in
                    try? FileManager.default.removeItem(at: base)
                    if stage == 0 {
                        let shown = ws.gitStatus?.unstagedChanges.map(\.path) ?? []
                        self.finish(false, "zusammengefasste Ordnerzeile material/ fehlt "
                            + "(sichtbar: \(shown)) — \(book.summary)")
                    }
                    self.finish(false, "Hover-Knöpfe der material/-Zeile fehlen im AppKit-Baum — \(book.summary)")
                },
                then: {
                    guard let found else { self.finish(false, "material/-Zeile nach Erfolg verschwunden") }
                    let (window, content, stageMarker, discardMarker) = found
                    window.layoutIfNeeded()
                    guard stageMarker.bounds.width > 0, stageMarker.bounds.height > 0,
                          discardMarker.bounds.width > 0, discardMarker.bounds.height > 0 else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Hover-Knöpfe besitzen keinen klickbaren Bereich")
                    }
                    let stageFrame = stageMarker.convert(stageMarker.bounds, to: content)
                    let discardFrame = discardMarker.convert(discardMarker.bounds, to: content)
                    guard discardFrame.maxX <= stageFrame.minX else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Verwerfen und Plus liegen noch übereinander "
                            + "(Verwerfen: \(discardFrame), Plus: \(stageFrame))")
                    }
                    let point = stageMarker.convert(
                        NSPoint(x: stageMarker.bounds.midX, y: stageMarker.bounds.midY),
                        to: nil
                    )
                    guard self.sendMouseClick(at: point, in: window, modifiers: []) else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Mausklick auf Plus nicht erzeugbar")
                    }
                    self.pollGitStageFolderResult(ws, base: base, repo: repo, material: material)
                })
    }

    /// Prüft gegen Gits echten Index. Parallel bleibt der Workspace unter
    /// Beobachtung: Öffnet die Zeilengeste `material/` als Datei, erscheint
    /// synchron ein Lade-Tab — genau der vom Nutzer gehörte Warnton-Pfad.
    private func pollGitStageFolderResult(_ ws: Workspace, base: URL,
                                                 repo: URL, material: URL) {
        var names: [String] = []
        var gitError = "nil"
        self.waitForAsync(
            budget: 5, pause: 0.05,
            check: { answer in
                if !FileManager.default.fileExists(atPath: material.path) {
                    try? FileManager.default.removeItem(at: base)
                    self.finish(false, "Plus-Klick traf stattdessen die überlagerte "
                        + "Verwerfen-Aktion und löschte das temporäre material/")
                }
                if ws.tabs.contains(where: {
                    $0.url?.standardizedFileURL == material.standardizedFileURL
                }) {
                    try? FileManager.default.removeItem(at: base)
                    self.finish(false, "Plus-Klick wurde von der Zeilengeste abgefangen "
                        + "und versuchte material/ als Datei zu öffnen")
                }
                GitRunner.run(["diff", "--cached", "--name-only", "-z"], in: repo) { result in
                    names = result?.stdoutData.split(separator: 0).map {
                        String(decoding: $0, as: UTF8.self)
                    } ?? []
                    gitError = result?.stderr ?? "nil"
                    let expected = Set(["material/chat.txt", "material/portrait.jpg"])
                    answer(result?.ok == true && Set(names) == expected)
                }
            },
            onTimeout: { book in
                try? FileManager.default.removeItem(at: base)
                self.finish(false, "Plus-Klick staged material/ nicht "
                    + "(Index: \(names), git: \(gitError)) — \(book.summary)")
            },
            then: {
                self.checkMissingCommitMessage(ws, base: base)
            }
        )
    }

    /// Im echten Änderungen-Tab nach dem Bereitstellen beide Eingabewege
    /// prüfen. Ein gültiger Text wird nur eingetippt, nicht abgeschickt.
    private func checkMissingCommitMessage(_ ws: Workspace, base: URL) {
        var step = 0
        var captured = false
        var captureFailure: String?
        self.waitFor(budget: 8, pause: 0.05, condition: {
            if let failure = captureFailure {
                try? FileManager.default.removeItem(at: base)
                self.finish(.environment, failure)
            }
            guard NSApp.isActive, let window = self.mainWindowForAXChecks(), window.isKeyWindow,
                  let content = window.contentView,
                  ws.gitStatus?.stagedChanges.count == 2,
                  let button = self.markerView(id: "gitPrimaryCommit", in: content) else { return false }
            let hint = self.markerView(id: "gitMissingCommitMessage", in: content)
            switch step {
            case 0:
                let point = button.convert(NSPoint(x: button.bounds.midX, y: button.bounds.midY), to: nil)
                guard self.sendMouseClick(at: point, in: window, modifiers: []) else { return false }
                step = 1
            case 1:
                guard hint != nil, window.firstResponder is NSTextView else { return false }
                step = 2
                if let path = ProcessInfo.processInfo.environment["FASTRA_GIT_COMMIT_DIR"] {
                    let directory = URL(fileURLWithPath: path)
                    do {
                        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
                    } catch {
                        captureFailure = "Commit-Snapshot-Ordner konnte nicht angelegt werden: \(error.localizedDescription)"
                        return false
                    }
                    self.runtime.capture(window) { data in
                        guard let data else {
                            captureFailure = "Commit-Snapshot lieferte keine Bilddaten"
                            return
                        }
                        let url = directory.appendingPathComponent("commit-message.png")
                        do {
                            try data.write(to: url, options: .atomic)
                            captured = true
                        } catch {
                            captureFailure = "Commit-Snapshot konnte nicht geschrieben werden: \(error.localizedDescription)"
                        }
                    }
                } else { captured = true }
            case 2:
                guard captured else { return false }
                self.runtime.postKey("x", 7, window.windowNumber, [])
                step = 3
            case 3:
                guard ws.commitMessage == "x", hint == nil else { return false }
                ws.commitMessage = "   "
                // Fokus vor ⌘Enter explizit vom Commit-Feld lösen, damit Schritt 5 die echte Fokus-Rückkehr belegt.
                window.makeFirstResponder(nil)
                step = 4
            case 4:
                guard !(window.firstResponder is NSTextView) else { return false }
                self.runtime.postKey("\r", 36, window.windowNumber, .command)
                step = 5
            case 5:
                guard hint != nil, window.firstResponder is NSTextView, !ws.gitOperationsAreBusy else { return false }
                ws.commitMessage = ""
                self.runtime.postKey("y", 16, window.windowNumber, [])
                step = 6
            default:
                return ws.commitMessage == "y" && !ws.gitOperationsAreBusy
            }
            return false
        }, onTimeout: { book in
            try? FileManager.default.removeItem(at: base)
            if !NSApp.isActive {
                self.finish(.environment, "Fastra verlor Vordergrundfokus in Schritt \(step) — \(book.summary)")
            }
            let key = NSApp.keyWindow
            let focus = "Key=\(key?.windowNumber ?? -1), Dokument=\(self.mainWindowForAXChecks()?.windowNumber ?? -1), Modal=\(NSApp.modalWindow != nil), Sheet=\(key?.sheetParent != nil)"
            self.finish(false, "Commit-Hinweis oder Fokus fehlt in Schritt \(step) — \(focus) — \(book.summary)")
        }, then: {
            try? FileManager.default.removeItem(at: base)
            self.finish(true, "Ordner vollständig bereitgestellt. Leere Commit-Nachricht bei Klick und ⌘Enter erklärt, Fokus und Eingabe geprüft.")
        })
    }

    /// Der Abschnittskopf „ÄNDERUNGEN“ mit Sammelknöpfen bleibt beim Scrollen
    /// oben sichtbar. Ein echtes Repo ausreichend füllen, die NSScrollView
    /// scrollen und danach die Geometrie von Kopf und Knöpfen prüfen.
    func runGitStickyHeaderTest() {
        guard ProcessInfo.processInfo.environment["FASTRA_SIDEBAR"] == "changes" else {
            self.finish(false, "Launch-Fixture FASTRA_SIDEBAR=changes fehlt")
        }
        guard let ws = self.runtime.currentWorkspace() else { self.finish(false, self.runtime.missingWorkspaceMessage) }
        guard GitRunner.isAvailable else {
            self.finish(.skip, "git nicht verfügbar — Git-Ansicht bleibt erwartungsgemäß verborgen")
        }
        ws.gitInteraction.presentsDialogs = false

        let fm = FileManager.default
        let base = selfTestTemporaryDirectory()
            .appendingPathComponent("fastra-gitsticky-\(UUID().uuidString)")
        let repo = base.appendingPathComponent("working-copy")
        do {
            try fm.createDirectory(at: repo, withIntermediateDirectories: true)
            // Die feste Anzahl prüft zugleich die Zahl im Tab-Badge.
            for index in 1...60 {
                try "Basis \(index)\n".write(
                    to: repo.appendingPathComponent(String(format: "datei-%02d.txt", index)),
                    atomically: true, encoding: .utf8)
            }
        } catch {
            self.finish(false, "(setup) \(error.localizedDescription)")
        }
        let setup: [[String]] = [
            ["init", "-b", "main"],
            ["config", "user.email", "t@t"],
            ["config", "user.name", "T"],
            ["add", "-A"],
            ["commit", "-m", "init"],
        ]
        self.runGitSequence(setup, in: repo) { ok, error in
            guard ok else {
                try? fm.removeItem(at: base)
                self.finish(false, "(setup git) \(error)")
            }
            do {
                for index in 1...60 {
                    try "Geändert \(index)\n".write(
                        to: repo.appendingPathComponent(String(format: "datei-%02d.txt", index)),
                        atomically: true, encoding: .utf8)
                }
            } catch {
                try? fm.removeItem(at: base)
                self.finish(false, "(working tree) \(error.localizedDescription)")
            }
            DispatchQueue.main.async {
                // Ein geerbtes hohes Fenster kann alle 60 Zeilen auf einmal
                // zeigen. Vor dem Laden Platz für den echten Scrollweg lassen.
                if let window = self.mainWindowForAXChecks(), window.frame.height > 900 {
                    var frame = window.frame
                    frame.origin.y = frame.maxY - 900
                    frame.size.height = 900
                    window.setFrame(frame, display: true, animate: false)
                }
                ws.openProject(at: repo)
                self.pollGitStickyHeader(ws, base: base)
            }
        }
    }

    private func pollGitStickyHeader(_ ws: Workspace, base: URL) {
        var found: (window: NSWindow, content: NSView, header: NSView, discard: NSView)?
        self.waitFor(budget: 6, pause: 0.05,
                condition: {
                    guard let window = self.mainWindowForAXChecks(),
                          let content = window.contentView,
                          let header = self.markerView(id: "gitSectionHeader-unstaged", in: content),
                          let discard = self.markerView(id: "gitHeaderDiscardAll", in: content),
                          // Seit 1.114.0 zeigt der Änderungen-Tab die Anzahl geänderter
                          // Dateien als Badge — bei genau 60 geänderten Dateien muss dort
                          // „60" stehen (der Marker trägt die angezeigte Zahl im Namen).
                          self.markerView(id: "sidebarChangesBadge-60", in: content) != nil,
                          // Seit 1.115.0 tragen (auch deaktivierbare) Knöpfe ihre
                          // Tooltips über die AppKit-Overlay-Brücke; mindestens der
                          // Commit-Knopf dieser Ansicht muss so einen Tooltip montieren.
                          self.fastraTooltipExists(in: content),
                          (ws.gitStatus?.unstagedChanges.count ?? 0) >= 60 else { return false }
                    found = (window, content, header, discard)
                    return true
                },
                onTimeout: { book in
                    try? FileManager.default.removeItem(at: base)
                    self.finish(false, "Abschnittskopf, Knopf oder Tab-Badge fehlt "
                        + "(Änderungen: \(ws.gitStatus?.unstagedChanges.count ?? 0)) — \(book.summary)")
                },
                then: {
                    guard let found else { self.finish(false, "Abschnittskopf nach Erfolg verschwunden") }
                    let (window, content, header, discard) = found
                    self.runGitStickyHeaderMeasurement(window: window, content: content,
                                                  header: header, discard: discard, base: base)
                })
    }

    /// Der Messteil von `pollGitStickyHeader`, sobald Kopf, Knopf, Badge und
    /// Tooltip im Fenster stehen.
    private func runGitStickyHeaderMeasurement(window: NSWindow, content: NSView,
                                                      header: NSView, discard: NSView,
                                                      base: URL) {
        window.layoutIfNeeded()
        // Die NSScrollView, in der der Kopf liegt — dieselbe, die der Nutzer
        // mit dem Trackpad bewegt.
        var scroll: NSScrollView?
        var view: NSView? = header.superview
        while let current = view {
            if let candidate = current as? NSScrollView { scroll = candidate; break }
            view = current.superview
        }
        guard let scroll else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Keine NSScrollView über dem Abschnittskopf gefunden")
        }
        // Die Fixture beginnt oben, unabhängig von einem gespeicherten Offset.
        self.scrollGitChangesList(scroll, by: 0)
        let initialScrollY = scroll.contentView.bounds.origin.y
        let before = header.convert(header.bounds, to: content)
        let heightBefore = scroll.documentView?.bounds.height ?? 0
        guard heightBefore > scroll.contentView.bounds.height + 100 else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Liste ist nicht scrollbar (Inhalt \(Int(heightBefore)) pt, "
                + "Sichtfenster \(Int(scroll.contentView.bounds.height)) pt)")
        }
        // Scrollen über den regulären AppKit-Weg der gefundenen ScrollView.
        let target: CGFloat = 400
        self.scrollGitChangesList(scroll, by: target)

        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) {
            // Kein `defer`: Jeder Ausgang dieses Blocks geht über `finish`,
            // und das endet in `exit()` — der Stack wird nicht abgewickelt.
            func cleanUp() { try? FileManager.default.removeItem(at: base) }
            guard let contentNow = window.contentView,
                  let headerNow = self.markerView(id: "gitSectionHeader-unstaged",
                                             in: contentNow),
                  let discardNow = self.markerView(id: "gitHeaderDiscardAll",
                                              in: contentNow),
                  let scrollNow = self.enclosingScrollView(of: headerNow) else {
                cleanUp()
                self.finish(false, "Abschnittskopf ist nach dem Scrollen verschwunden — "
                    + "er scrollt mit statt oben zu bleiben")
            }
            let after = headerNow.convert(headerNow.bounds, to: contentNow)
            // Offset und Kopf im selben Callback an der aktuellen Hierarchie
            // messen. SwiftUI kann den vorherigen Scrollstand zurückgesetzt
            // oder sogar die alte ScrollView ersetzt haben.
            let scrolled = scrollNow.contentView.bounds.origin.y - initialScrollY
            let viewport = scrollNow.contentView.convert(scrollNow.contentView.bounds,
                                                         to: contentNow)
            _ = discard
            // (a) Es wurde wirklich gescrollt. Ohne diese Prüfung bestünde der
            // Test auch dann, wenn die Liste stillstand — der Kopf sitzt ja
            // ungescrollt ohnehin oben.
            guard scrolled > 100 else {
                cleanUp()
                self.finish(false, "Die Liste hat sich nicht dauerhaft bewegt (Scroll-Differenz "
                    + "\(Int(scrolled)) pt) — die Zusage ist so nicht prüfbar")
            }
            // (b) Der Kopf ist trotz des Scrollens an derselben Stelle im
            // Fenster geblieben. Genau das ist das Festpinnen.
            guard abs(after.minY - before.minY) < 2 else {
                cleanUp()
                self.finish(false, "Der Abschnittskopf ist mitgescrollt "
                    + "(vorher y=\(Int(before.minY)), nachher y=\(Int(after.minY)))")
            }
            // (c) Und er sitzt an der Oberkante der Liste. Welche Kante „oben"
            // ist, hängt am Koordinatensystem: SwiftUIs Hosting-Views sind
            // geflippt (y wächst nach unten), AppKit-Views nicht.
            let listTop = contentNow.isFlipped ? viewport.minY : viewport.maxY
            let headerTop = contentNow.isFlipped ? after.minY : after.maxY
            guard abs(headerTop - listTop) < 2 else {
                cleanUp()
                self.finish(false, "Der Abschnittskopf klebt nicht an der Oberkante "
                    + "(Kopf \(Int(headerTop)), Listenoberkante \(Int(listTop)))")
            }
            // (d) Die Knöpfe sind mitgekommen und liegen im stehenden Kopf.
            let button = discardNow.convert(discardNow.bounds, to: contentNow)
            guard button.width > 0, button.height > 0,
                  button.midY >= after.minY - 1, button.midY <= after.maxY + 1 else {
                cleanUp()
                self.finish(false, "Der Verwerfen-Knopf sitzt nicht im stehenden Kopf "
                    + "(Knopf \(Int(button.minY))–\(Int(button.maxY)), "
                    + "Kopf \(Int(after.minY))–\(Int(after.maxY)))")
            }
            // (e) Auch der letzte Knopf ist vollständig sichtbar. In einer
            // schmalen Seitenleiste schnitt der Titel ihn vorher ab, weil er
            // auf seiner Idealbreite bestand.
            guard let stageNow = self.markerView(id: "gitHeaderStageAll",
                                            in: contentNow) else {
                cleanUp()
                self.finish(false, "Der Bereitstellen-Knopf fehlt im Kopf")
            }
            let stageFrame = stageNow.convert(stageNow.bounds, to: contentNow)
            guard stageFrame.width > 0,
                  stageFrame.maxX <= viewport.maxX + 1 else {
                cleanUp()
                self.finish(false, "Der letzte Kopf-Knopf ist abgeschnitten "
                    + "(Knopf endet bei \(Int(stageFrame.maxX)), Seitenleiste "
                    + "bei \(Int(viewport.maxX)))")
            }
            cleanUp()
            self.finish(true, "60 Änderungen, Liste um \(Int(scrolled)) pt gescrollt: "
                + "der Abschnittskopf bleibt an der Listenoberkante stehen "
                + "(y=\(Int(after.minY)) vor und nach dem Scrollen) und die "
                + "Sammel-Knöpfe sitzen weiter darin")
        }
    }

    func runGitChangesDualStatusTest() {
        guard ProcessInfo.processInfo.environment["FASTRA_SIDEBAR"] == "changes" else {
            self.finish(false, "Launch-Fixture FASTRA_SIDEBAR=changes fehlt")
        }
        guard let ws = self.runtime.currentWorkspace() else { self.finish(false, self.runtime.missingWorkspaceMessage) }
        guard GitRunner.isAvailable else { self.finish(.skip, "git nicht verfügbar") }
        self.workspaceDefaults().set(GitChangesLayoutMode.flat.rawValue, forKey: "git.changesLayout")
        let fm = FileManager.default
        let root = selfTestTemporaryDirectory().appendingPathComponent("fastra-gitdual-\(UUID().uuidString)")
        let modified = "added-modified.txt", deleted = "added-deleted.txt"

        func end(_ passed: Bool, _ message: String) -> Never {
            try? fm.removeItem(at: root)
            self.finish(passed, message)
        }

        let rowMarkers = ["staged", "unstaged"].flatMap { section in
            [modified, deleted].map { "gitChangeRow-\(section)-\(Data($0.utf8).hashValue)" }
        }
        let stages: [GitChangesLayoutMode] = [.flat, .tree, .flat]
        func check(_ step: Int) {
            let expected = stages[step]
            var missing = rowMarkers
            self.waitFor(budget: 5, pause: 0.05, condition: {
                guard let content = self.mainWindowForAXChecks()?.contentView else { return false }
                missing = rowMarkers.filter { self.visibleMarker($0, in: content) == nil }
                return self.workspaceDefaults().string(forKey: "git.changesLayout") == expected.rawValue
                    && missing.isEmpty
            }, onTimeout: { book in
                end(false, "\(expected.rawValue): AM/AD-Zeilen fehlen (\(missing)) — \(book.summary)")
            }, then: {
                guard step + 1 < stages.count else {
                    end(true, "AM und AD in beiden Abschnitten sichtbar: Liste → Baum → Liste")
                }
                guard let window = self.mainWindowForAXChecks(), let content = window.contentView,
                      let toggle = self.visibleMarker("gitChangesLayoutToggle", in: content) else {
                    end(false, "Umschalter der Änderungen-Liste fehlt")
                }
                window.layoutIfNeeded()
                let center = toggle.convert(NSPoint(x: toggle.bounds.midX, y: toggle.bounds.midY), to: nil)
                guard self.sendMouseClick(at: center, in: window, modifiers: [], viaApp: true) else {
                    end(false, "Umschalter der Änderungen-Liste ist nicht klickbar")
                }
                check(step + 1)
            })
        }

        do {
            try fm.createDirectory(at: root, withIntermediateDirectories: true)
            for name in [modified, deleted] {
                try "Index\n".write(to: root.appendingPathComponent(name), atomically: true, encoding: .utf8)
            }
        } catch { end(false, error.localizedDescription) }
        let setup = [
            ["init", "-b", "main"], ["config", "user.name", "Fastra Test"],
            ["config", "user.email", "test@example.invalid"], ["config", "commit.gpgsign", "false"],
            ["commit", "--allow-empty", "-m", "Initial"], ["add", "--", modified, deleted]
        ]
        self.runGitSequence(setup, in: root) { ok, error in
            guard ok else { end(false, error) }
            do {
                try "Arbeitsdatei\n".write(to: root.appendingPathComponent(modified), atomically: true, encoding: .utf8)
                try fm.removeItem(at: root.appendingPathComponent(deleted))
            } catch { end(false, error.localizedDescription) }
            DispatchQueue.main.async {
                ws.openProject(at: root)
                check(0)
            }
        }
    }

    /// Mehrfachauswahl über echte Zeilenklicks prüfen: Klick auf die M-Zeile,
    /// Shift-Klick bis zur letzten Zeile, Cmd-Klick zum Abwählen der unversionierten
    /// Datei. Verwerfen über den Hover-Knopf soll nur die zwei gewählten
    /// versionierten Dateien zurücksetzen.
    func runGitMultiDiscardTest() {
        guard ProcessInfo.processInfo.environment["FASTRA_SIDEBAR"] == "changes" else {
            self.finish(false, "Launch-Fixture FASTRA_SIDEBAR=changes fehlt")
        }
        guard let ws = self.runtime.currentWorkspace() else { self.finish(false, self.runtime.missingWorkspaceMessage) }
        guard GitRunner.isAvailable else {
            self.finish(.skip, "git nicht verfügbar — Git-Ansicht bleibt erwartungsgemäß verborgen")
        }
        ws.gitInteraction.presentsDialogs = false
        // Der erste Klick soll ausdrücklich von flach nach Baum wechseln.
        self.workspaceDefaults().set(GitChangesLayoutMode.flat.rawValue, forKey: "git.changesLayout")

        let fm = FileManager.default
        let base = selfTestTemporaryDirectory()
            .appendingPathComponent("fastra-gitmultidiscard-\(UUID().uuidString)")
        let repo = base.appendingPathComponent("working-copy")
        do {
            try fm.createDirectory(at: repo, withIntermediateDirectories: true)
            try fm.createDirectory(at: repo.appendingPathComponent("a-files"),
                                   withIntermediateDirectories: false)
            try "Original A\n".write(to: repo.appendingPathComponent("a-files/a-modified.txt"),
                                     atomically: true, encoding: .utf8)
            try "Original M\n".write(to: repo.appendingPathComponent("m-deleted.txt"),
                                     atomically: true, encoding: .utf8)
        } catch {
            self.finish(false, "(setup) \(error.localizedDescription)")
        }

        let setup: [[String]] = [
            ["init", "-b", "main"],
            ["config", "user.email", "t@t"],
            ["config", "user.name", "T"],
            ["config", "status.showUntrackedFiles", "normal"],
            ["add", "-A"],
            ["commit", "-m", "init"],
        ]
        self.runGitSequence(setup, in: repo) { ok, error in
            guard ok else {
                try? fm.removeItem(at: base)
                self.finish(false, "(setup git) \(error)")
            }
            do {
                // Drei Zustände: geändert (M), gelöscht (D), unversioniert (U).
                // Die Namen sortieren in jeder von git gelieferten Reihenfolge
                // gleich: a… vor m… vor z… — die z-Zeile ist sicher die letzte.
                try "Geändert A\n".write(to: repo.appendingPathComponent("a-files/a-modified.txt"),
                                         atomically: true, encoding: .utf8)
                try fm.removeItem(at: repo.appendingPathComponent("m-deleted.txt"))
                try "Neu Z\n".write(to: repo.appendingPathComponent("z-untracked.txt"),
                                    atomically: true, encoding: .utf8)
            } catch {
                try? fm.removeItem(at: base)
                self.finish(false, "(working tree setup) \(error.localizedDescription)")
            }
            DispatchQueue.main.async {
                ws.openProject(at: repo)
                self.pollGitMultiDiscardRows(ws, base: base, repo: repo)
            }
        }
    }

    /// Wartet, bis alle drei ungestageten Zeilen samt Klick-Markern wirklich
    /// im Fenster stehen, und startet dann die Klick-Folge.
    private func pollGitMultiDiscardRows(_ ws: Workspace, base: URL, repo: URL) {
        let wanted = ["a-files/a-modified.txt", "m-deleted.txt", "z-untracked.txt"]
        var rows: [GitChange] = []
        self.waitFor(budget: 5, pause: 0.05,
                condition: {
                    let unstaged = ws.gitStatus?.unstagedChanges ?? []
                    rows = wanted.compactMap { name in
                        unstaged.first(where: { $0.path == name })
                    }
                    let content = self.mainWindowForAXChecks()?.contentView
                    return rows.count == wanted.count && content.map { view in
                        rows.allSatisfy {
                            self.markerView(id: "gitChangeRow-unstaged-\($0.rawPath.hashValue)",
                                       in: view) != nil
                        } && self.markerView(id: "gitDiscardAction-\(rows[0].rawPath.hashValue)",
                                        in: view) != nil
                    } == true
                },
                onTimeout: { book in
                    try? FileManager.default.removeItem(at: base)
                    let shown = ws.gitStatus?.unstagedChanges.map(\.path) ?? []
                    self.finish(false, "Änderungszeilen oder Marker fehlen im Fenster "
                        + "(sichtbar: \(shown)) — \(book.summary)")
                },
                then: {
                    self.runGitLayoutToggleCheck(
                        ws, base: base, repo: repo,
                        deletedHash: rows[1].rawPath.hashValue,
                        rowHashes: (first: rows[0].rawPath.hashValue,
                                    last: rows[2].rawPath.hashValue)
                    )
                })
    }

    /// Der echte Kopfknopf muss flach → Baum → flach umschalten und dabei
    /// ausschließlich die isolierte Selbsttest-Einstellung verändern.
    private func runGitLayoutToggleCheck(
        _ ws: Workspace, base: URL, repo: URL, deletedHash: Int,
        rowHashes: (first: Int, last: Int)
    ) {
        guard let window = self.mainWindowForAXChecks(), let content = window.contentView,
              let marker = self.markerView(id: "gitChangesLayoutToggle", in: content) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Umschalter für flache/Baum-Ansicht fehlt")
        }
        window.layoutIfNeeded()
        let point = marker.convert(
            NSPoint(x: marker.bounds.midX, y: marker.bounds.midY), to: nil)
        guard self.sendMouseClick(at: point, in: window, modifiers: [], viaApp: true) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Umschalter zur Baumansicht nicht klickbar")
        }
        self.pollGitLayoutToggle(ws, base: base, repo: repo,
                            deletedHash: deletedHash, rowHashes: rowHashes,
                            expected: .tree)
    }

    private func pollGitLayoutToggle(
        _ ws: Workspace, base: URL, repo: URL, deletedHash: Int,
        rowHashes: (first: Int, last: Int),
        expected: GitChangesLayoutMode, treeFolderOpened: Bool = false
    ) {
        var raw: String?
        var folder: NSView?
        var child: NSView?
        self.waitFor(budget: 3, pause: 0.05,
                condition: {
                    raw = self.workspaceDefaults().string(forKey: "git.changesLayout")
                    let content = self.mainWindowForAXChecks()?.contentView
                    folder = content.flatMap { self.visibleMarker("gitChangeFolder-unstaged-a-files", in: $0) }
                    child = content.flatMap {
                        self.visibleMarker("gitChangeRow-unstaged-\(rowHashes.first)", in: $0)
                    }
                    let hierarchyMatches = expected == .tree
                        ? folder != nil && (child != nil) == treeFolderOpened
                        : folder == nil && child != nil
                    return raw == expected.rawValue && hierarchyMatches
                },
                onTimeout: { book in
                    try? FileManager.default.removeItem(at: base)
                    self.finish(false, "Ansicht „\(expected.rawValue)“ nicht vollständig angekommen "
                        + "(Einstellung=\(raw ?? "nil"), Ordner=\(folder != nil), "
                        + "Dateizeile=\(child != nil), aufgeklappt erwartet=\(treeFolderOpened), "
                        + "Dateizeile verborgen=\(child?.isHiddenOrHasHiddenAncestor.description ?? "nil"), "
                        + "Dateizeile frame=\(child.map { NSStringFromRect($0.frame) } ?? "nil"), "
                        + "Dateizeile sichtbar=\(child.map { NSStringFromRect($0.visibleRect) } ?? "nil")) "
                        + "— \(book.summary)")
                },
                then: {
                    guard expected == .tree else {
                        self.runGitDeletedPreviewCheck(ws, base: base, repo: repo,
                                                  deletedHash: deletedHash,
                                                  rowHashes: rowHashes)
                        return
                    }
                    guard let window = self.mainWindowForAXChecks(),
                          let content = window.contentView,
                          let marker = self.markerView(id: "gitChangesLayoutToggle", in: content) else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Umschalter verschwand in der Baumansicht")
                    }
                    if !treeFolderOpened {
                        guard let folder else { self.finish(false, "Baumordner verschwand vor dem Klick") }
                        let point = folder.convert(
                            NSPoint(x: folder.bounds.midX, y: folder.bounds.midY), to: nil)
                        guard self.sendMouseClick(at: point, in: window, modifiers: [], viaApp: true) else {
                            self.finish(false, "Ordner der Baumansicht nicht klickbar")
                        }
                        self.pollGitLayoutToggle(ws, base: base, repo: repo,
                                            deletedHash: deletedHash, rowHashes: rowHashes,
                                            expected: .tree, treeFolderOpened: true)
                        return
                    }
                    window.layoutIfNeeded()
                    let point = marker.convert(
                        NSPoint(x: marker.bounds.midX, y: marker.bounds.midY), to: nil)
                    guard self.sendMouseClick(at: point, in: window,
                                         modifiers: [], viaApp: true) else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Rückschalten zur flachen Ansicht nicht klickbar")
                    }
                    self.pollGitLayoutToggle(ws, base: base, repo: repo,
                                        deletedHash: deletedHash, rowHashes: rowHashes,
                                        expected: .flat)
                })
    }

    /// Vor der Mehrfachauswahl prüft derselbe echte Fensterlauf den gemeldeten
    /// Löschfall: Ein Doppelklick darf nicht piepen, sondern muss die
    /// Index-Fassung als auswählbaren read-only Tab laden — dauerhaft, und
    /// anstelle der Diff-Vorschau, die sein erster Klick angelegt hat.
    private func runGitDeletedPreviewCheck(
        _ ws: Workspace, base: URL, repo: URL, deletedHash: Int,
        rowHashes: (first: Int, last: Int)
    ) {
        guard let window = self.mainWindowForAXChecks(), let content = window.contentView,
              let marker = self.markerView(id: "gitChangeRow-unstaged-\(deletedHash)",
                                      in: content) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Gelöschte Dateizeile fehlt für die read-only Prüfung")
        }
        window.layoutIfNeeded()
        let point = marker.convert(
            NSPoint(x: marker.bounds.midX, y: marker.bounds.midY), to: nil)
        // Ein echter Doppelklick besteht aus zwei Klickpaaren; das zweite
        // trägt clickCount 2. Der erste öffnet die Diff-Vorschau, der zweite
        // ersetzt sie durch die Datei.
        guard self.sendMouseClick(at: point, in: window, modifiers: [], viaApp: true),
              self.sendMouseClick(at: point, in: window, modifiers: [], viaApp: true,
                             clickCount: 2) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Doppelklick auf die gelöschte Dateizeile nicht erzeugbar")
        }
        self.pollGitDeletedPreview(ws, base: base, repo: repo,
                              rowHashes: rowHashes)
    }

    private func pollGitDeletedPreview(
        _ ws: Workspace, base: URL, repo: URL,
        rowHashes: (first: Int, last: Int)
    ) {
        var tab: EditorTab?
        self.waitFor(budget: 5, pause: 0.05,
                condition: {
                    let editorVisible = self.mainWindowForAXChecks()?.contentView.map {
                        self.markerView(id: "gitDeletedReadOnlyEditor", in: $0) != nil
                    } == true
                    guard let candidate = ws.activeTab, !candidate.isLoading,
                          candidate.gitSnapshotRequest?.path == "m-deleted.txt", editorVisible else {
                        return false
                    }
                    tab = candidate
                    return true
                },
                onTimeout: { book in
                    try? FileManager.default.removeItem(at: base)
                    self.finish(false, "Read-only Editor der gelöschten Datei erschien nicht — \(book.summary)")
                },
                then: {
                    guard let tab, tab.content == "Original M\n", !tab.isPreview,
                          tab.readOnlyReason != nil else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Gelöschte Datei wurde nicht als dauerhafter read-only Tab geladen")
                    }
                    guard !ws.tabs.contains(where: {
                        $0.gitDiffRequest?.source.changeListPath == "m-deleted.txt"
                    }) else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Die Diff-Vorschau des ersten Klicks blieb neben dem read-only Tab stehen")
                    }
                    self.performGitMultiDiscardClicks(ws, base: base, repo: repo,
                                                 rowHashes: rowHashes, step: 0)
                })
    }

    /// Führt die vier Klicks nacheinander aus. Nach jedem Auswahl-Klick
    /// wartet der Test über den `gitChangesSelCount`-Marker auf die erwartete
    /// Auswahlgröße. Jeder Marker wird vor seinem Klick frisch aufgelöst,
    /// weil SwiftUI die Zeilen nach jeder Auswahl-Änderung neu rendert.
    private func performGitMultiDiscardClicks(
        _ ws: Workspace, base: URL, repo: URL,
        rowHashes: (first: Int, last: Int), step: Int
    ) {
        // Erwartete Auswahlgrößen: Klick auf M → 1; Shift-Klick auf die
        // letzte Zeile → Bereich aus 3; Cmd-Klick auf die U-Zeile → 2.
        let steps: [(markerID: String, flags: NSEvent.ModifierFlags,
                     expectedCount: Int?, name: String)] = [
            ("gitChangeRow-unstaged-\(rowHashes.first)", [], 1,
             "Klick auf die M-Zeile"),
            ("gitChangeRow-unstaged-\(rowHashes.last)", [.shift], 3,
             "Shift-Klick auf die U-Zeile"),
            ("gitChangeRow-unstaged-\(rowHashes.last)", [.command], 2,
             "Cmd-Klick auf die U-Zeile"),
            ("gitDiscardAction-\(rowHashes.first)", [], nil,
             "Klick auf Verwerfen"),
        ]
        guard step < steps.count else {
            self.pollGitMultiDiscardResult(base: base, repo: repo)
            return
        }
        guard let window = self.mainWindowForAXChecks(),
              let content = window.contentView else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Hauptfenster verschwand während der Klick-Folge")
        }
        let current = steps[step]
        guard let marker = self.markerView(id: current.markerID, in: content) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Marker \(current.markerID) fehlt vor: \(current.name)")
        }
        window.layoutIfNeeded()
        guard marker.bounds.width > 0, marker.bounds.height > 0 else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Marker ohne klickbare Fläche vor: \(current.name)")
        }
        // Zeilenmitte treffen — die im Test dauerhaft eingeblendeten
        // Hover-Knöpfe überlagern nur das rechte Zeilenende.
        let local = NSPoint(x: marker.bounds.midX, y: marker.bounds.midY)
        let point = marker.convert(local, to: nil)
        // Diagnose: Welche AppKit-View nimmt den Klick an dieser Stelle an?
        if let superview = content.superview {
            let hit = content.hitTest(superview.convert(point, from: nil))
            var chain: [String] = []
            var view: NSView? = hit
            while let v = view, chain.count < 4 {
                chain.append(String(describing: type(of: v)))
                view = v.superview
            }
            self.lastHitTestChain = chain.joined(separator: " < ")
        }
        guard self.sendMouseClick(at: point, in: window, modifiers: current.flags,
                             viaApp: true) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "\(current.name) nicht erzeugbar")
        }
        guard let expected = current.expectedCount else {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) {
                self.performGitMultiDiscardClicks(ws, base: base, repo: repo,
                                             rowHashes: rowHashes, step: step + 1)
            }
            return
        }
        self.pollGitMultiDiscardSelection(ws, base: base, repo: repo,
                                     rowHashes: rowHashes, step: step,
                                     expected: expected, name: current.name)
    }

    /// Wartet nach einem Auswahl-Klick auf die erwartete Auswahlgröße und
    /// meldet bei Timeout präzise, welcher Klick nicht ankam und welcher
    /// Zählerstand stattdessen sichtbar ist.
    private func pollGitMultiDiscardSelection(
        _ ws: Workspace, base: URL, repo: URL,
        rowHashes: (first: Int, last: Int), step: Int,
        expected: Int, name: String
    ) {
        self.waitFor(budget: 3, pause: 0.05,
                condition: {
                    let content = self.mainWindowForAXChecks()?.contentView
                    return content.map {
                        self.markerView(id: "gitChangesSelCount-\(expected)", in: $0) != nil
                    } == true
                },
                onTimeout: { book in
                    // Zur Diagnose den tatsächlich sichtbaren Zählerstand suchen.
                    let content = self.mainWindowForAXChecks()?.contentView
                    let actual = content.flatMap { view in
                        (0...8).first(where: {
                            self.markerView(id: "gitChangesSelCount-\($0)", in: view) != nil
                        })
                    }
                    try? FileManager.default.removeItem(at: base)
                    self.finish(false, "\(name) kam nicht in der Auswahl an "
                        + "(erwartet \(expected), sichtbar \(actual.map(String.init) ?? "kein Marker"), "
                        + "HitTest: \(self.lastHitTestChain)) — \(book.summary)")
                },
                then: {
                    self.performGitMultiDiscardClicks(ws, base: base, repo: repo,
                                                 rowHashes: rowHashes, step: step + 1)
                })
    }

    /// Erwartung nach dem Sammel-Verwerfen: beide getrackten Dateien stehen
    /// wieder auf dem Commit-Stand, die per Cmd-Klick abgewählte untracked
    /// Datei existiert weiter — und git meldet als einzigen Eintrag
    /// `?? z-untracked.txt`.
    private func pollGitMultiDiscardResult(base: URL, repo: URL) {
        let fm = FileManager.default
        let aURL = repo.appendingPathComponent("a-files/a-modified.txt")
        let mURL = repo.appendingPathComponent("m-deleted.txt")
        let zURL = repo.appendingPathComponent("z-untracked.txt")
        var entries: [String] = []
        var aContent = ""
        self.waitForAsync(
            budget: 7, pause: 0.05,
            check: { answer in
                guard fm.fileExists(atPath: zURL.path) else {
                    try? fm.removeItem(at: base)
                    self.finish(false, "Cmd-Klick nahm die untracked Datei nicht aus der "
                        + "Auswahl — das Sammel-Verwerfen hat sie mitgelöscht")
                }
                GitRunner.run(["status", "--porcelain", "-z"], in: repo) { result in
                    entries = result?.stdoutData.split(separator: 0).map {
                        String(decoding: $0, as: UTF8.self)
                    } ?? []
                    aContent = (try? String(contentsOf: aURL, encoding: .utf8)) ?? ""
                    answer(result?.ok == true
                        && entries == ["?? z-untracked.txt"]
                        && aContent == "Original A\n"
                        && fm.fileExists(atPath: mURL.path))
                }
            },
            onTimeout: { book in
                try? fm.removeItem(at: base)
                self.finish(false, "Sammel-Verwerfen unvollständig (Status: \(entries), "
                    + "a-modified: \(aContent.debugDescription)) — \(book.summary)")
            },
            then: {
                DispatchQueue.main.async {
                    self.runGitMultiDiscardDoubleClick(base: base, repo: repo)
                }
            }
        )
    }

    /// Nachspiel zum Klickpfad-Umbau (Zeilen-Button statt Tap-Gesten): Der
    /// Einzelklick aus Schritt 1 muss den Diff der M-Datei als Vorschau
    /// geöffnet haben. Der Doppelklick auf die verbliebene z-Zeile ersetzt
    /// diese Vorschau (erst durch den z-Diff, dann durch die Datei) und
    /// steckt genau den neuen Datei-Tab dauerhaft fest.
    private func runGitMultiDiscardDoubleClick(base: URL, repo: URL) {
        guard let ws = self.runtime.currentWorkspace(), let window = self.mainWindowForAXChecks(),
              let content = window.contentView else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Fenster für die Doppelklick-Prüfung verschwunden")
        }
        guard ws.tabs.contains(where: {
            $0.gitDiffRequest?.source.changeListPath == "a-files/a-modified.txt"
                && $0.isPreview
        }) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Der Einzelklick auf die M-Zeile öffnete keine Diff-Vorschau")
        }
        guard let zChange = ws.gitStatus?.unstagedChanges.first(where: {
            $0.path == "z-untracked.txt"
        }), let marker = self.markerView(
            id: "gitChangeRow-unstaged-\(zChange.rawPath.hashValue)", in: content
        ) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "z-Zeile fehlt für die Doppelklick-Prüfung")
        }
        window.layoutIfNeeded()
        let point = marker.convert(
            NSPoint(x: marker.bounds.midX, y: marker.bounds.midY), to: nil)
        // Ein echter Doppelklick besteht aus zwei Klickpaaren; das zweite
        // trägt clickCount 2.
        guard self.sendMouseClick(at: point, in: window, modifiers: [], viaApp: true),
              self.sendMouseClick(at: point, in: window, modifiers: [], viaApp: true,
                             clickCount: 2) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Doppelklick nicht erzeugbar")
        }
        self.pollGitMultiDiscardPinnedTab(ws, base: base, repo: repo)
    }

    private func pollGitMultiDiscardPinnedTab(_ ws: Workspace, base: URL, repo: URL) {
        let zURL = repo.appendingPathComponent("z-untracked.txt")
        var zTab: EditorTab?
        self.waitFor(budget: 5, pause: 0.05,
                condition: {
                    let zTabs = ws.tabs.filter {
                        $0.url?.standardizedFileURL == zURL.standardizedFileURL
                    }
                    guard zTabs.count == 1, zTabs[0].isLoading == false else { return false }
                    zTab = zTabs[0]
                    return true
                },
                onTimeout: { book in
                    try? FileManager.default.removeItem(at: base)
                    self.finish(false, "Der Doppelklick öffnete keinen dauerhaften Datei-Tab — \(book.summary)")
                },
                then: {
                    guard let zTab, zTab.isPreview == false else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Der Doppelklick ließ den Datei-Tab nur als Vorschau offen")
                    }
                    // Der erste Klick des Doppelklicks öffnete den z-Diff als
                    // Vorschau; die Datei muss genau diesen Platz übernommen haben.
                    guard !ws.tabs.contains(where: {
                        $0.gitDiffRequest?.source.changeListPath == "z-untracked.txt"
                    }) else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Die Diff-Vorschau des ersten Klicks blieb neben dem Datei-Tab stehen")
                    }
                    guard !ws.tabs.contains(where: {
                        $0.gitDiffRequest?.source.changeListPath == "a-files/a-modified.txt"
                    }) else {
                        try? FileManager.default.removeItem(at: base)
                        self.finish(false, "Die neue Vorschau ersetzte die vorherige Diff-Vorschau nicht")
                    }
                    self.runGitMultiDiscardHeaderPhase(ws, base: base, repo: repo)
                })
    }

    /// Kopf-Aktionen der ÄNDERUNGEN-Sektion:
    /// Der Diff-Knopf öffnet den Gesamt-Diff-Tab (`git diff HEAD`), der
    /// Verwerfen-Knopf verwirft die komplette Sektion — hier die letzte
    /// verbliebene untracked Datei.
    private func runGitMultiDiscardHeaderPhase(_ ws: Workspace,
                                                      base: URL, repo: URL) {
        guard let window = self.mainWindowForAXChecks(),
              let content = window.contentView,
              let marker = self.markerView(id: "gitHeaderOpenDiff", in: content) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Kopf-Knopf für den Gesamt-Diff fehlt")
        }
        window.layoutIfNeeded()
        let point = marker.convert(NSPoint(x: marker.bounds.midX,
                                           y: marker.bounds.midY), to: nil)
        guard self.sendMouseClick(at: point, in: window, modifiers: [], viaApp: true) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Klick auf den Gesamt-Diff-Knopf nicht erzeugbar")
        }
        self.pollGitMultiDiscardOverallDiff(ws, base: base, repo: repo)
    }

    private func pollGitMultiDiscardOverallDiff(_ ws: Workspace, base: URL, repo: URL) {
        self.waitFor(budget: 5, pause: 0.05,
                condition: {
                    ws.tabs.contains { $0.gitDiffRequest?.source == .workingTree(path: nil) }
                },
                onTimeout: { book in
                    try? FileManager.default.removeItem(at: base)
                    self.finish(false, "Der Gesamt-Diff-Tab erschien nicht — \(book.summary)")
                },
                then: {
                    self.runGitMultiDiscardHeaderDiscard(base: base, repo: repo)
                })
    }

    /// Letzter Schritt: „Alle Änderungen verwerfen“ im Abschnitts-Kopf muss
    /// die verbliebene untracked Datei löschen und das Repo sauber hinterlassen.
    private func runGitMultiDiscardHeaderDiscard(base: URL, repo: URL) {
        guard let window = self.mainWindowForAXChecks(),
              let content = window.contentView,
              let marker = self.markerView(id: "gitHeaderDiscardAll", in: content) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Kopf-Knopf „Alle Änderungen verwerfen“ fehlt")
        }
        window.layoutIfNeeded()
        let point = marker.convert(NSPoint(x: marker.bounds.midX,
                                           y: marker.bounds.midY), to: nil)
        guard self.sendMouseClick(at: point, in: window, modifiers: [], viaApp: true) else {
            try? FileManager.default.removeItem(at: base)
            self.finish(false, "Klick auf „Alle Änderungen verwerfen“ nicht erzeugbar")
        }
        self.pollGitMultiDiscardFinal(base: base, repo: repo)
    }

    private func pollGitMultiDiscardFinal(base: URL, repo: URL) {
        var entries: [String] = []
        self.waitForAsync(
            budget: 7, pause: 0.05,
            check: { answer in
                GitRunner.run(["status", "--porcelain", "-z"], in: repo) { result in
                    entries = result?.stdoutData.split(separator: 0).map {
                        String(decoding: $0, as: UTF8.self)
                    } ?? []
                    answer(result?.ok == true && entries.isEmpty)
                }
            },
            onTimeout: { book in
                try? FileManager.default.removeItem(at: base)
                self.finish(false, "„Alle Änderungen verwerfen“ räumte nicht auf "
                    + "(Status: \(entries)) — \(book.summary)")
            },
            then: {
                try? FileManager.default.removeItem(at: base)
                self.finish(true, "Klick + Shift-Klick markieren den Bereich, Cmd-Klick "
                    + "nimmt die untracked Zeile heraus, Verwerfen setzt genau die "
                    + "zwei getrackten Dateien in einem Zug zurück; Einzelklick "
                    + "zeigt den Diff als Vorschau, Doppelklick öffnet die Datei an "
                    + "dessen Platz; die Kopf-Knöpfe öffnen den Gesamt-Diff und "
                    + "verwerfen den Rest der Sektion")
            }
        )
    }

    /// Diagnose (`-selftest gitstickyshot`): Änderungen-Liste mit 60 Dateien,
    /// bereits nach unten gescrollt. Die Aufnahme zeigt, ob der Abschnittskopf
    /// samt Sammel-Knöpfen oben stehen bleibt.
    func runGitStickyShot() {
        guard let ws = self.runtime.currentWorkspace() else { self.finish(false, self.runtime.missingWorkspaceMessage) }
        ws.gitInteraction.presentsDialogs = false
        let fm = FileManager.default
        let base = selfTestTemporaryDirectory()
            .appendingPathComponent("fastra-gitstickyshot-\(UUID().uuidString)")
        let repo = base.appendingPathComponent("working-copy")
        do {
            try fm.createDirectory(at: repo, withIntermediateDirectories: true)
            for index in 1...60 {
                try "Basis \(index)\n".write(
                    to: repo.appendingPathComponent(String(format: "datei-%02d.txt", index)),
                    atomically: true, encoding: .utf8)
            }
        } catch {
            self.finish(false, "(setup) \(error.localizedDescription)")
        }
        self.runGitSequence([["init", "-b", "main"], ["config", "user.email", "t@t"],
                        ["config", "user.name", "T"], ["add", "-A"],
                        ["commit", "-m", "init"]], in: repo) { ok, error in
            guard ok else { self.finish(false, "(setup git) \(error)") }
            do {
                for index in 1...60 {
                    try "Geändert \(index)\n".write(
                        to: repo.appendingPathComponent(String(format: "datei-%02d.txt", index)),
                        atomically: true, encoding: .utf8)
                }
            } catch {
                self.finish(false, "(working tree) \(error.localizedDescription)")
            }
            DispatchQueue.main.async {
                ws.openProject(at: repo)
                self.pollGitStickyShot(ws)
            }
        }
    }

    private func pollGitStickyShot(_ ws: Workspace) {
        var header: NSView?
        self.waitFor(budget: 6, pause: 0.05,
                condition: {
                    guard let window = self.mainWindowForAXChecks(),
                          let content = window.contentView,
                          let candidate = self.markerView(id: "gitSectionHeader-unstaged", in: content),
                          (ws.gitStatus?.unstagedChanges.count ?? 0) >= 60 else { return false }
                    header = candidate
                    return true
                },
                onTimeout: { book in
                    self.finish(false, "(gitstickyshot) Liste nicht bereit — \(book.summary)")
                },
                then: {
                    guard let header else { self.finish(false, "(gitstickyshot) Kopf nach Erfolg verschwunden") }
                    if let scroll = self.enclosingScrollView(of: header) {
                        self.scrollGitChangesList(scroll, by: 400)
                    }
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.6) {
                        self.dumpMainWindowThenExit(prefix: "GITSTICKYSHOT-WINDOW")
                    }
                })
    }

    /// Sucht eine `fastraHelp`-Tooltip-Overlay-NSView mit nicht-leerem
    /// AppKit-`toolTip` im Fensterbaum. Belegt, dass die Tooltip-Brücke für
    /// (auch deaktivierte) Bedienelemente wirklich montiert ist.
    private func fastraTooltipExists(in view: NSView) -> Bool {
        if String(describing: type(of: view)).contains("PassthroughView"),
           let tip = view.toolTip, !tip.isEmpty { return true }
        return view.subviews.contains { self.fastraTooltipExists(in: $0) }
    }
}
