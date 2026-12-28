import AppKit
import SwiftUI
import WebKit
import UniformTypeIdentifiers

enum MarkdownEditingMode {
    static let defaultsKey = "markdown.visualEditing"
    static var choiceOwner: ObjectIdentifier?
    @MainActor
    static func setDefault(_ visual: Bool) {
        let editors = Workspace.allLive.compactMap(\.visualMarkdownEditor).filter(\.ready)
        let group = DispatchGroup()
        var success = true
        var holds: [MarkdownVisualCoordinator.ActionHold] = []
        for editor in editors {
            group.enter()
            editor.synchronize(holdingInput: true) { succeeded, hold in
                success = success && succeeded
                if let hold { holds.append(hold) }
                group.leave()
            }
        }
        group.notify(queue: .main) {
            if success { AppDefaults.store.set(visual, forKey: defaultsKey) }
            for hold in holds { hold.finish() }
        }
    }
}

struct MarkdownEditingModeChoice: View {
    let choose: (Bool) -> Void
    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Text("Wie möchtest du Markdown bearbeiten?").fastraFont(size: 17, weight: .semibold)
            Text("Im WYSIWYG-Modus arbeitest du direkt in der formatierten Ansicht, ohne Markdown-Kürzel zu sehen. Im Quelltext-Modus stehen Text und Vorschau nebeneinander.")
                .fastraFont(.ui)
            Text("Mit dem Button rechts vom Text/Hex-Umschalter wechselst du den Modus für das aktuelle Dokument (⌃⇧⌘M). Den Standard änderst du jederzeit in den Einstellungen.")
                .fastraFont(.ui).foregroundStyle(Theme.textSecondary)
            HStack {
                Button("Quelltext und Vorschau") { choose(false) }
                    .background(SelfTestMarker(id: "markdownChooseSource").frame(width: 0, height: 0))
                    .keyboardShortcut(.return, modifiers: .option)
                    .help("Markdown-Quelltext mit separater Vorschau als Standard verwenden (⌥↩).")
                Spacer()
                Button("WYSIWYG verwenden") { choose(true) }
                    .background(SelfTestMarker(id: "markdownChooseVisual").frame(width: 0, height: 0))
                    .keyboardShortcut(.defaultAction)
                    .help("Direkt in der formatierten Markdown-Ansicht schreiben (↩).")
            }
        }.padding(24).frame(width: 470)
        .interactiveDismissDisabled()
        .background(SelfTestMarker(id: "markdownModeChoice").frame(width: 0, height: 0))
    }
}

struct MarkdownVisualEditorView: View {
    @ObservedObject var workspace: Workspace
    let tab: EditorTab
    @AppStorage(DocumentZoom.defaultsKey, store: AppDefaults.store) private var zoom = 0
    @AppStorage(PreviewFonts.defaultsKey, store: AppDefaults.store) private var fontName = PreviewFonts.systemName
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        MarkdownVisualWebView(workspace: workspace, tab: tab,
                              fontName: fontName, fontSize: 14 * DocumentZoom.scale(for: zoom),
                              darkMode: colorScheme == .dark)
            .background(Theme.surfaceRaised)
            .background(SelfTestMarker(id: "markdownVisualEditor").frame(width: 0, height: 0))
            .onAppear { updateDocumentStats() }
            .onChange(of: tab.contentRevision) { _, _ in updateDocumentStats() }
    }

    private func updateDocumentStats() {
        // Die Quelltext-View ist hier unmontiert und zählt geladene Dateien nicht.
        workspace.selectionRange = nil
        workspace.recomputeDocumentStats(fullText: tab.content, selectionNSRange: nil)
    }
}

struct MarkdownVisualWebView: NSViewRepresentable {
    let workspace: Workspace
    let tab: EditorTab
    let fontName: String
    let fontSize: CGFloat
    let darkMode: Bool

    func makeCoordinator() -> MarkdownVisualCoordinator { MarkdownVisualCoordinator() }
    func makeNSView(context: Context) -> MarkdownVisualWKWebView {
        let web = Self.makeWebView(coordinator: context.coordinator)
        updateNSView(web, context: context)
        return web
    }

    static func makeWebView(coordinator: MarkdownVisualCoordinator,
                            preferences: WKPreferences? = nil) -> MarkdownVisualWKWebView {
        let configuration = WKWebViewConfiguration()
        if let preferences { configuration.preferences = preferences }
        configuration.websiteDataStore = .nonPersistent()
        configuration.setURLSchemeHandler(coordinator.assets, forURLScheme: MarkdownPreviewAssets.scheme)
        configuration.userContentController.add(coordinator, name: "visualMarkdown")
        configuration.userContentController.add(coordinator, name: "markdownCopy")
        configuration.userContentController.add(coordinator, name: "markdownCodeCopy")
        for name in ["visual-editor.js"] {
            if let url = AppResources.bundle.url(forResource: name, withExtension: nil, subdirectory: "MarkdownVendor")
                ?? AppResources.bundle.url(forResource: name, withExtension: nil),
               let source = try? String(contentsOf: url, encoding: .utf8) {
                configuration.userContentController.addUserScript(WKUserScript(source: source, injectionTime: .atDocumentEnd, forMainFrameOnly: true))
            }
        }
        let web = MarkdownVisualWKWebView(frame: .zero, configuration: configuration)
        web.visualCoordinator = coordinator
        web.navigationDelegate = coordinator
        coordinator.web = web
        return web
    }
    func updateNSView(_ web: MarkdownVisualWKWebView, context: Context) {
        let coordinator = context.coordinator
        coordinator.workspace = workspace
        coordinator.tabID = tab.id
        workspace.visualMarkdownEditor = coordinator
        let style = "\(fontName)|\(fontSize)|\(darkMode)|\(tab.url?.path ?? "")"
        let sameContent = coordinator.markdown.utf8.elementsEqual(tab.content.utf8)
        guard !sameContent || coordinator.style != style else { return }
        if coordinator.ready, sameContent, coordinator.documentURL == tab.url {
            coordinator.updateStyle(fontName: fontName, fontSize: fontSize, darkMode: darkMode, style: style)
            return
        }
        coordinator.load(tab.content, documentURL: tab.url,
                         fontName: fontName, fontSize: fontSize, darkMode: darkMode, style: style)
    }
    static func dismantleNSView(_ web: MarkdownVisualWKWebView, coordinator: MarkdownVisualCoordinator) {
        // Schließen und Ansichtswechsel synchronisieren vor der Entscheidung.
        // Danach darf ein abgebauter Editor verworfene Eingaben nicht nachtragen.
        coordinator.invalidateForSourceReplacement()
        web.configuration.userContentController.removeAllScriptMessageHandlers()
        web.navigationDelegate = nil
        if coordinator.workspace?.visualMarkdownEditor === coordinator {
            coordinator.workspace?.visualMarkdownEditor = nil
        }
    }
}

private final class MarkdownVisualUndoManager: UndoManager {
    weak var coordinator: MarkdownVisualCoordinator?

    override var canUndo: Bool { coordinator?.historyState.canUndo ?? false }
    override var canRedo: Bool { coordinator?.historyState.canRedo ?? false }

    override func undo() {
        coordinator?.performHistoryUndo()
    }

    override func redo() {
        coordinator?.performHistoryRedo()
    }

    override func registerUndo(withTarget target: Any, selector: Selector, object anObject: Any?) {
        // WebKit registriert interne native Edit-Commands an WKWebView.undoManager;
        // ProseMirror verwaltet die eigentliche Historie selbst.
    }
}

final class MarkdownVisualWKWebView: WKWebView {
    weak var visualCoordinator: MarkdownVisualCoordinator? {
        didSet { visualUndoManager.coordinator = visualCoordinator }
    }
    private lazy var visualUndoManager: MarkdownVisualUndoManager = {
        let manager = MarkdownVisualUndoManager()
        manager.coordinator = visualCoordinator
        return manager
    }()

    override var undoManager: UndoManager? { visualUndoManager }

    @objc func undo(_ sender: Any?) {
        visualCoordinator?.performHistoryUndo()
    }

    @objc func redo(_ sender: Any?) {
        visualCoordinator?.performHistoryRedo()
    }

    override func validateUserInterfaceItem(_ item: NSValidatedUserInterfaceItem) -> Bool {
        if item.action == #selector(undo(_:)) {
            return visualCoordinator?.ready == true && (visualCoordinator?.historyState.canUndo ?? false)
        }
        if item.action == #selector(redo(_:)) {
            return visualCoordinator?.ready == true && (visualCoordinator?.historyState.canRedo ?? false)
        }
        return super.validateUserInterfaceItem(item)
    }

    override func draggingEntered(_ sender: NSDraggingInfo) -> NSDragOperation {
        if sender.draggingPasteboard.types?.contains(TabFileDrag.pasteboardType) == true { return [] }
        return super.draggingEntered(sender)
    }

    override func draggingUpdated(_ sender: NSDraggingInfo) -> NSDragOperation {
        if sender.draggingPasteboard.types?.contains(TabFileDrag.pasteboardType) == true { return [] }
        return super.draggingUpdated(sender)
    }

    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        guard sender.draggingPasteboard.types?.contains(TabFileDrag.pasteboardType) != true else { return false }
        guard let urls = sender.draggingPasteboard.readObjects(forClasses: [NSURL.self]) as? [URL] else {
            return super.performDragOperation(sender)
        }
        let images = MarkdownImageStore.partitionDroppedURLs(urls).insert
        guard !images.isEmpty else { return super.performDragOperation(sender) }
        let point = convert(sender.draggingLocation, from: nil)
        let y = isFlipped ? point.y : bounds.height - point.y
        callAsyncJavaScript("return window.fastraVisual.caret(x, y);", arguments: ["x": point.x, "y": y],
                            in: nil, in: .page) { [weak self] result in
            if case .success(let value) = result, let bookmark = value as? String {
                self?.visualCoordinator?.insertImages(images, bookmark: bookmark)
            }
        }
        return true
    }
}

struct MarkdownVisualViewport: Equatable {
    let documentID: UUID
    let revision: UInt64
    let offset: CGPoint
}

/// Alle Eingaben sind an Tab, Navigationsgeneration und vorherigen Inhalt
/// gebunden. Ein verspätetes WebKit-Ereignis darf keinen neu geöffneten Tab
/// oder eine externe Änderung überschreiben.
final class MarkdownVisualCoordinator: NSObject, WKNavigationDelegate, WKScriptMessageHandler {
    weak var workspace: Workspace?
    weak var web: WKWebView?
    var tabID: UUID?
    private var loadedDocumentID: UUID?
    private var documentIdentityMatches: Bool {
        // Ohne Workspace kann die WebView weiterhin lesen und kopieren;
        // jeder schreibende Commit benötigt zusätzlich seinen Workspace.
        guard let workspace else { return true }
        guard let tabID, let loadedDocumentID else { return false }
        return workspace.tabs.contains { $0.id == tabID && $0.documentID == loadedDocumentID }
    }
    /// Die Gültigkeit für neue Arbeit und das Ende der eigenen DOM-Sperre sind
    /// getrennt: Relocate darf die Generation ändern, ohne fremde Holds zu lösen.
    final class ActionHold {
        fileprivate let coordinator: MarkdownVisualCoordinator
        fileprivate let id = UUID().uuidString
        fileprivate let session: String
        fileprivate let generation: UInt64
        fileprivate let tabID: UUID?
        fileprivate let documentID: UUID?
        fileprivate let url: URL?
        fileprivate var prepared = false
        private(set) var isActive = true

        fileprivate init(_ coordinator: MarkdownVisualCoordinator) {
            precondition(Thread.isMainThread)
            self.coordinator = coordinator
            session = coordinator.session
            generation = coordinator.generation
            tabID = coordinator.tabID
            documentID = coordinator.loadedDocumentID
            url = coordinator.documentURL
        }

        func isCurrent(for editor: MarkdownVisualCoordinator) -> Bool {
            precondition(Thread.isMainThread)
            return isActive && prepared && coordinator === editor && editor.ready
                && editor.activeActionIDs.contains(id) && editor.session == session
                && editor.generation == generation && editor.tabID == tabID
                && editor.loadedDocumentID == documentID && editor.documentURL == url
                && editor.documentIdentityMatches
        }

        func finish() {
            precondition(Thread.isMainThread)
            guard isActive else { return }
            isActive = false
            coordinator.finishAction(self)
        }
    }

    private var activeActionIDs: Set<String> = []
    private var pendingClipboardCutCount = 0
    private var clipboardCutWaiters: [() -> Void] = []

    private func finishPendingClipboardCut() {
        guard pendingClipboardCutCount > 0 else { return }
        pendingClipboardCutCount -= 1
        if pendingClipboardCutCount == 0 {
            let waiters = clipboardCutWaiters
            clipboardCutWaiters.removeAll()
            waiters.forEach { $0() }
        }
    }

    private func resetPendingClipboardCuts() {
        pendingClipboardCutCount = 0
        guard !clipboardCutWaiters.isEmpty else { return }
        let waiters = clipboardCutWaiters
        clipboardCutWaiters.removeAll()
        waiters.forEach { $0() }
    }
    enum SaveCheck: String {
        case ok, text, format, breaks, unavailable
    }
    private struct VerifiedAppearance {
        let generation: UInt64
        let documentID: UUID
        let revision: UInt64
        let candidate: String
        let outcome: SaveCheck
    }
    private var saveChecks: [String: VerifiedAppearance] = [:]

    func saveCheck(for tab: EditorTab, candidate: String) -> SaveCheck? {
        guard ready, tabID == tab.id, loadedDocumentID == tab.documentID else { return nil }
        return saveChecks.values.first {
            $0.generation == generation && $0.documentID == tab.documentID && $0.revision == tab.contentRevision
                && $0.candidate.utf8.elementsEqual(candidate.utf8)
        }?.outcome
    }
    let assets = MarkdownPreviewSchemeHandler()
    private var imageSources: [String: String] = [:]
    private var unresolvedImageSources: [String] = []
    var markdown = ""
    var style = ""
    private(set) var documentURL: URL?
    var pasteboard: NSPasteboard = .general
    var openSystemURL: (URL) -> Bool = { NSWorkspace.shared.open($0) }
    var clipboardQueue = DispatchQueue.global(qos: .userInitiated)
    var imageIOQueue = MarkdownImageUndoSideEffect.ioQueue
    var imageRemovalHooks = MarkdownImageRemoval.Hooks()
    static let clipboardType = NSPasteboard.PasteboardType("application/x-fastra-markdown")
    var generation: UInt64 = 0
    private var session = UUID().uuidString
    private var pending: MarkdownVisualDocument?
    private var currentNavigation: WKNavigation?
    private(set) var ready = false
    private var acceptedInputRevision = 0
    private struct ImageTransaction {
        let effect: MarkdownImageUndoSideEffect
        var visible = true
        var insertionUndone = false
    }
    private var imageTransactions: [String: ImageTransaction] = [:]
    private var initialImageTransactions: [String: String] = [:]
    private var reconcilingImageRevision: Int?
    private var reconcilingImages: Bool { reconcilingImageRevision != nil }
    private var rejectedImageRevision: Int?
    private var imageReconciliationWaiters: [(UInt64, String, Bool) -> Void] = []
    private var imageHistoryResetPending = false
    private var currentFontName = PreviewFonts.systemName
    private var currentFontSize: CGFloat = 14
    private var currentDarkMode = false
    struct HistoryState: Equatable {
        var canUndo = false
        var canRedo = false
    }
    private(set) var historyState = HistoryState()

    private struct StateSnapshot {
        let generation: UInt64
        let session: String
        let revision: Int
        let tabID: UUID
        let documentID: UUID
    }

    private func captureCurrentState() -> StateSnapshot? {
        guard ready, let tabID, let loadedDocumentID else { return nil }
        return StateSnapshot(
            generation: generation,
            session: session,
            revision: acceptedInputRevision,
            tabID: tabID,
            documentID: loadedDocumentID
        )
    }

    private func isCurrentState(_ snapshot: StateSnapshot) -> Bool {
        guard ready,
              generation == snapshot.generation,
              session == snapshot.session,
              acceptedInputRevision == snapshot.revision,
              tabID == snapshot.tabID,
              loadedDocumentID == snapshot.documentID,
              let workspace,
              workspace.activeTabID == snapshot.tabID,
              let tab = workspace.tabs.first(where: { $0.id == snapshot.tabID }),
              tab.documentID == snapshot.documentID else {
            return false
        }
        return true
    }

    private func updateHistoryState(_ value: Any?) {
        guard let raw = value as? [String: Any] else { return }
        let dict = (raw["historyState"] as? [String: Any]) ?? raw
        guard dict["canUndo"] != nil || dict["canRedo"] != nil else { return }
        historyState = HistoryState(
            canUndo: dict["canUndo"] as? Bool ?? historyState.canUndo,
            canRedo: dict["canRedo"] as? Bool ?? historyState.canRedo
        )
    }

    /// Wartezeit nach der letzten Eingabe vor der automatischen Live-Prüfung.
    var liveCheckDelay: TimeInterval = 1.0
    private var liveCheckWorkItem: DispatchWorkItem?
    private var lastLiveCheckedState: (generation: UInt64, revision: Int)?
    private struct SwiftDiagnosticEvent {
        let redacted: [String: Any]
        let full: [String: Any]
    }
    private var swiftDiagnosticEvents: [SwiftDiagnosticEvent] = []
    private var previousSessionSummary: [String: Any]?

    private func recordSwiftEvent(_ kind: String, details: [String: Any] = [:], fullOnlyDetails: [String: Any] = [:]) {
        var redactedEntry: [String: Any] = [
            "ts": ISO8601DateFormatter().string(from: Date()),
            "kind": kind,
            "generation": generation,
            "revision": acceptedInputRevision
        ]
        for (key, value) in details { redactedEntry[key] = value }
        var fullEntry = redactedEntry
        for (key, value) in fullOnlyDetails { fullEntry[key] = value }
        swiftDiagnosticEvents.append(SwiftDiagnosticEvent(redacted: redactedEntry, full: fullEntry))
        if swiftDiagnosticEvents.count > 120 { swiftDiagnosticEvents.removeFirst() }
    }

    func scheduleLiveAppearanceCheck() {
        liveCheckWorkItem?.cancel()
        liveCheckWorkItem = nil
        guard ready, liveCheckDelay >= 0 else { return }
        let request = generation
        let requestSession = session
        let expectedRevision = acceptedInputRevision
        let item = DispatchWorkItem { [weak self] in
            self?.runLiveAppearanceCheck(generation: request, session: requestSession, revision: expectedRevision)
        }
        liveCheckWorkItem = item
        DispatchQueue.main.asyncAfter(deadline: .now() + liveCheckDelay, execute: item)
    }

    private func runLiveAppearanceCheck(generation request: UInt64, session requestSession: String, revision expectedRevision: Int) {
        guard let state = captureCurrentState(),
              state.generation == request, state.session == requestSession,
              state.revision == expectedRevision, isCurrentState(state),
              !reconcilingImages, activeActionIDs.isEmpty,
              let workspace,
              let tab = workspace.tabs.first(where: { $0.id == state.tabID }),
              tab.content.utf8.elementsEqual(markdown.utf8),
              let web else { return }
        if let last = lastLiveCheckedState, last.generation == request, last.revision == expectedRevision {
            return
        }
        let candidate = tab.textForSaving(tab.content)
        let url = tab.url
        let contentRevision = tab.contentRevision
        DispatchQueue.global(qos: .utility).async { [weak self] in
            let html = MarkdownVisualDocument.render(candidate, documentURL: url).fragment.html
            DispatchQueue.main.async {
                guard let self, self.isCurrentState(state),
                      self.activeActionIDs.isEmpty, !self.reconcilingImages,
                      let workspace = self.workspace,
                      workspace.tabs.contains(where: { $0.id == state.tabID && $0.documentID == state.documentID && $0.contentRevision == contentRevision && $0.content.utf8.elementsEqual(self.markdown.utf8) })
                else { return }
                web.callAsyncJavaScript(
                    "return window.fastraVisual.inspectAppearance(session, revision, html);",
                    arguments: ["session": requestSession, "revision": expectedRevision, "html": html],
                    in: nil, in: .page
                ) { [weak self] result in
                    guard let self, self.isCurrentState(state),
                          let workspace = self.workspace,
                          let currentTab = workspace.tabs.first(where: { $0.id == state.tabID && $0.documentID == state.documentID && $0.contentRevision == contentRevision && $0.content.utf8.elementsEqual(self.markdown.utf8) })
                    else { return }
                    guard case .success(let value) = result, let body = value as? [String: Any],
                          let rawOutcome = body["outcome"] as? String,
                          let outcome = SaveCheck(rawValue: rawOutcome),
                          let mutationVersion = body["mutationVersion"] as? Int else { return }
                    self.lastLiveCheckedState = (request, expectedRevision)
                    var eventDetails: [String: Any] = ["outcome": outcome.rawValue]
                    if let diff = body["diff"] as? [String: Any] {
                        for key in ["kind", "offset", "liveAtOffset", "savedAtOffset", "liveLength", "savedLength", "liveBlockCount", "savedBlockCount", "liveCount", "savedCount"] {
                            if let v = diff[key] { eventDetails[key] = v }
                        }
                    }
                    self.recordSwiftEvent("liveCheck", details: eventDetails)
                    if outcome == .ok {
                        if let existing = workspace.visualSaveCheck(for: currentTab, candidate: candidate), existing != .ok {
                            workspace.clearVisualSaveCheck(for: state.tabID)
                        }
                        self.collectDiagnosticReport(includeContent: false) { [weak self] redacted, eventCount in
                            guard let self, self.isCurrentState(state), let workspace = self.workspace else { return }
                            MainActor.assumeIsolated {
                                workspace.markdownVisualDiagnostics.recordLiveCheck(
                                    outcome: outcome, revision: expectedRevision,
                                    eventCount: eventCount ?? 0,
                                    redactedReport: redacted, fullReport: nil
                                )
                            }
                        }
                    } else {
                        self.captureFrozenDiagnostics { [weak self] redacted, full, eventCount in
                            guard let self, self.isCurrentState(state),
                                  let workspace = self.workspace,
                                  workspace.tabs.contains(where: { $0.id == state.tabID && $0.documentID == state.documentID && $0.contentRevision == contentRevision })
                            else { return }
                            workspace.recordVisualSaveCheck(
                                tabID: state.tabID,
                                documentID: state.documentID,
                                contentRevision: contentRevision,
                                candidate: candidate,
                                outcome: outcome,
                                session: state.session, inputRevision: state.revision,
                                mutationVersion: mutationVersion,
                                redactedDiagnostic: redacted,
                                fullDiagnostic: full
                            )
                            MainActor.assumeIsolated {
                                workspace.markdownVisualDiagnostics.recordLiveCheck(
                                    outcome: outcome, revision: expectedRevision,
                                    eventCount: eventCount,
                                    redactedReport: redacted, fullReport: full
                                )
                            }
                        }
                    }
                }
            }
        }
    }

    private func captureFrozenDiagnostics(completion: @escaping (String?, String?, Int) -> Void) {
        collectDiagnosticReport(includeContent: false) { [weak self] redacted, countRedacted in
            guard let self else { completion(redacted, nil, countRedacted ?? 0); return }
            self.collectDiagnosticReport(includeContent: true) { full, countFull in
                completion(redacted, full, countFull ?? countRedacted ?? 0)
            }
        }
    }

    func collectDiagnosticReport(includeContent: Bool, completion: @escaping (String?, Int?) -> Void) {
        let swiftLog = swiftDiagnosticEvents.map { includeContent ? $0.full : $0.redacted }
        let build = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? ""
        let contextInfo: [String: Any] = [
            "appVersion": AppInfo.version,
            "build": build,
            "osVersion": ProcessInfo.processInfo.operatingSystemVersionString,
            "includeContent": includeContent,
            "generation": generation,
            "saveWarningBannersSinceLaunch": MainActor.assumeIsolated { MarkdownVisualDiagnosticsController.warningCounts },
            "acceptedInputRevision": acceptedInputRevision,
            "markdownLength": markdown.count,
            "hasDocumentURL": documentURL != nil
        ]
        guard let web else {
            var payload: [String: Any] = ["fastra": contextInfo, "swiftEvents": swiftLog]
            if let previousSessionSummary { payload["previousSession"] = previousSessionSummary }
            completion(Self.prettyJSONString(payload), swiftLog.count)
            return
        }
        web.callAsyncJavaScript(
            "return window.fastraVisual?.diagnosticReport ? window.fastraVisual.diagnosticReport(includeContent) : null;",
            arguments: ["includeContent": includeContent],
            in: nil, in: .page
        ) { [weak self] result in
            var payload: [String: Any] = ["fastra": contextInfo, "swiftEvents": swiftLog]
            if let previous = self?.previousSessionSummary { payload["previousSession"] = previous }
            var eventCount = swiftLog.count
            if case .success(let value) = result, let jsReport = value as? [String: Any] {
                payload["editor"] = jsReport
                if let events = jsReport["events"] as? [Any] { eventCount += events.count }
            }
            completion(Self.prettyJSONString(payload), eventCount)
        }
    }

    private static func prettyJSONString(_ object: Any) -> String? {
        guard JSONSerialization.isValidJSONObject(object),
              let data = try? JSONSerialization.data(withJSONObject: object, options: [.prettyPrinted, .sortedKeys]) else {
            return nil
        }
        return String(data: data, encoding: .utf8)
    }

    @discardableResult
    private static func reportImageRemovalFailures(_ result: MarkdownImageUndo.ReferenceWorkResult,
                                                    warningHandler: ((String, String) -> Void)?) -> Bool {
        guard let message = result.removalWarning, let warningHandler else { return false }
        warningHandler(L10n.string("Bilddateien konnten nicht vollständig entfernt werden"), message)
        return true
    }

    private func discardImageUndo() {
        let effects = imageTransactions.values.map(\.effect)
        guard !effects.isEmpty else { initialImageTransactions.removeAll(); return }
        let url = documentURL
        let warningHandler = workspace?.saveSafetyWarningHandler
        imageTransactions.removeAll()
        initialImageTransactions.removeAll()
        MarkdownImageUndo.performWithReferences(buffer: .shared, work: { opened, gate in
            let references = effects.first?.savedReferences(documentURL: url, opened: opened)
            for effect in effects { effect.discard(unusedBy: references, gate: gate) }
            return .capture(true, effects: effects)
        }, completion: { result in
            defer { withExtendedLifetime(effects) {} }
            Self.reportImageRemovalFailures(result, warningHandler: warningHandler)
        })
    }

    deinit {
        liveCheckWorkItem?.cancel()
        discardImageUndo()
    }

    /// Der Browser hält Bildaktionen kurz an, bis die Dateiseite abgeschlossen
    /// ist. Text und Dateien werden dadurch in derselben Reihenfolge bestätigt.
    private func reconcileImageUndo(_ visibleIDs: [String], previous: String, inputType: String, revision: Int,
                                    newEdit: Bool, attemptsRemaining: Int = 3,
                                    accept: @escaping () -> Bool,
                                    completion: @escaping (Bool) -> Void) {
        let visible = Set(visibleIDs)
        let changes = imageTransactions.filter { $0.value.visible != visible.contains($0.key) }
        let discardedRedo = newEdit && inputType != "historyUndo" && inputType != "historyRedo"
            ? imageTransactions.filter { !$0.value.visible && $0.value.insertionUndone }.map(\.key) : []
        if changes.isEmpty {
            let discarded = discardedRedo.compactMap { imageTransactions.removeValue(forKey: $0)?.effect }
            if !discarded.isEmpty {
                MarkdownImageUndoSideEffect.perform({
                    discarded.forEach { $0.discard() }
                    return MarkdownImageUndoSideEffect.WorkResult.capture(true, effects: discarded)
                }, completion: { [weak workspace] result in
                    // Dateibesitzer wie bisher bis zum Main-Reporterabschluss halten.
                    defer { withExtendedLifetime(discarded) {} }
                    Self.reportImageRemovalFailures(.init(outcome: .completed(result.success), files: result),
                                                    warningHandler: workspace?.saveSafetyWarningHandler)
                })
            }
            completion(accept())
            return
        }
        guard !reconcilingImages else { completion(false); return }
        reconcilingImageRevision = revision
        let request = generation
        let expectedSession = session
        let url = documentURL
        let documentID = loadedDocumentID
        let queue = imageIOQueue
        let knownImageSources = imageSources
        let requestIsCurrent = { [self] in
            generation == request && session == expectedSession && loadedDocumentID == documentID
                && documentURL == url && documentIdentityMatches
        }
        var opened: [URL: [String]] = [:]
        for owner in Workspace.allLive {
            for tab in owner.tabs where !(owner === workspace && tab.id == tabID) {
                if let url = tab.url { opened[url, default: []].append(tab.content) }
            }
        }
        let referenceCheck = MarkdownImageRemovalCheck()
        let gate = MarkdownImageUndo.detailedRemovalGate(for: opened, tabID: tabID, workspace: workspace,
            allow: { [weak self] in self?.generation == request && self?.session == expectedSession },
            onStale: { referenceCheck.markStale() })
        MarkdownImageUndoSideEffect.pendingIO.enter()
        queue.async { [self] in
            var restored: [MarkdownImageUndoSideEffect] = []
            var success = true
            for (id, transaction) in changes where visible.contains(id) {
                let prepared = transaction.effect.prepareRedo()
                if prepared == .restoredFromMemory { restored.append(transaction.effect) }
                else if prepared == .failed { success = false; break }
            }
            if success {
                let protected = changes.first?.value.effect.savedReferences(documentURL: url, opened: opened)
                for (id, transaction) in changes where !visible.contains(id) {
                    if let protected {
                        transaction.effect.protectSavedReferences(protected)
                        // Eine fremd veränderte Bilddatei bleibt erhalten. Das
                        // Entfernen ihres Links braucht keinen Dateirücktausch.
                        _ = transaction.effect.undo(gate: gate)
                    }
                }
            } else {
                for effect in restored.reversed() { _ = effect.undo() }
            }
            var refreshedURLs: [String: URL] = [:]
            var refreshedSources: [String: String] = [:]
            var refreshedAddresses: [String: String] = [:]
            if success {
                let targetURLs = changes.filter { visible.contains($0.key) }
                    .reduce(into: Set<URL>()) { $0.formUnion($1.value.effect.currentURLs) }
                for (oldToken, source) in knownImageSources {
                    guard let image = MarkdownImages.resolveSource(source, relativeTo: url),
                          targetURLs.contains(image.url.canonicalFileURL) else { continue }
                    let token = image.token
                    refreshedURLs[token] = image.url
                    refreshedSources[token] = source
                    refreshedAddresses["fastra-preview://image/" + oldToken] = "fastra-preview://image/" + token
                }
            }
            let refreshedImages = (urls: refreshedURLs, sources: refreshedSources, addresses: refreshedAddresses)
            let result = MarkdownImageUndoSideEffect.WorkResult.capture(success, effects: changes.map { $0.value.effect })
            let referenceRejections = changes.compactMapValues { $0.effect.referenceRejectionID }
            let invalidations = MarkdownImageUndoBuffer.shared.takeInvalidations()
            DispatchQueue.main.async { [self] in
                var awaitingFileFinalization = false
                defer { if !awaitingFileFinalization { MarkdownImageUndoSideEffect.pendingIO.leave() } }
                let finish: (Bool) -> Void = { [self] accepted in
                    reconcilingImageRevision = nil
                    let waiters = imageReconciliationWaiters
                    imageReconciliationWaiters.removeAll()
                    completion(accepted && requestIsCurrent())
                    waiters.forEach { $0(request, expectedSession, accepted) }
                    invalidations.forEach { $0() }
                }
                guard requestIsCurrent() else {
                    Self.reportImageRemovalFailures(.init(outcome: .completed(result.success), files: result),
                                                    warningHandler: workspace?.saveSafetyWarningHandler)
                    finish(false)
                    return
                }
                if referenceCheck.isStale, attemptsRemaining > 1 {
                    reconcilingImageRevision = nil
                    reconcileImageUndo(visibleIDs, previous: previous, inputType: inputType, revision: revision, newEdit: newEdit,
                                       attemptsRemaining: attemptsRemaining - 1, accept: accept) { accepted in
                        completion(accepted)
                        invalidations.forEach { $0() }
                    }
                    return
                }
                if result.success {
                    // Benötigte Zielbilder sind bereits wiederhergestellt. Bei
                    // instabilen Referenzen nur die Restbereinigung beenden.
                    let reported = Self.reportImageRemovalFailures(.init(outcome: referenceCheck.isStale ? .notSettled : .completed(result.success), files: result),
                                                    warningHandler: workspace?.saveSafetyWarningHandler)
                    // Warnungen können einen modalen RunLoop betreten. Erst danach
                    // dürfen genau diese Sitzung und ihre Basis den Text annehmen.
                    guard requestIsCurrent(), accept() else { finish(false); return }
                    let redone = changes.filter { visible.contains($0.key) }.map { $0.value.effect }
                    if !refreshedImages.addresses.isEmpty {
                        assets.addImageURLs(refreshedImages.urls)
                        imageSources.merge(refreshedImages.sources) { _, new in new }
                        // History stellt alte Bild-Tokens wieder her. Nur src über
                        // die ProseMirror-Brücke mit den regulären Datei-Tokens erneuern.
                        web?.callAsyncJavaScript(
                            "return window.fastraVisual.refreshImageSources(addresses, transactions);",
                            arguments: ["addresses": refreshedImages.addresses, "transactions": Array(visible)],
                            in: nil,
                            in: .page
                        ) { _ in }
                    }
                    for (id, _) in changes {
                        imageTransactions[id]?.visible = visible.contains(id)
                        imageTransactions[id]?.insertionUndone = !visible.contains(id) && inputType == "historyUndo"
                    }
                    let discarded = discardedRedo.filter { !visible.contains($0) }
                        .compactMap { imageTransactions.removeValue(forKey: $0)?.effect }
                    if !discarded.isEmpty {
                        MarkdownImageUndoSideEffect.perform({
                            discarded.forEach { $0.discard() }
                            return MarkdownImageUndoSideEffect.WorkResult.capture(true, effects: discarded)
                        }, completion: { [weak workspace] result in
                            defer { withExtendedLifetime(discarded) {} }
                            Self.reportImageRemovalFailures(.init(outcome: .completed(result.success), files: result),
                                                            warningHandler: workspace?.saveSafetyWarningHandler)
                        })
                    }
                    let retireRejections = referenceCheck.isStale && reported
                    if !redone.isEmpty || (retireRejections && !referenceRejections.isEmpty) {
                        // Eingaben erst freigeben, wenn der Dateizustand zum angenommenen Text passt.
                        awaitingFileFinalization = true
                        queue.async {
                            for effect in redone { effect.commitRedo() }
                            if retireRejections {
                                for (id, rejectionID) in referenceRejections {
                                    changes[id]?.effect.retireReferenceRejection(rejectionID)
                                }
                            }
                            DispatchQueue.main.async {
                                defer { MarkdownImageUndoSideEffect.pendingIO.leave() }
                                finish(true)
                            }
                        }
                        return
                    }
                    finish(true)
                } else {
                    rejectedImageRevision = revision
                    web?.callAsyncJavaScript("return window.fastraVisual.rollbackImageChange(revision, previous);",
                        arguments: ["revision": revision, "previous": previous], in: nil, in: .page) { [weak self] result in
                            guard let self, generation == request else { return }
                            if case .success(let value) = result, value as? Bool == true { return }
                            load(previous, documentURL: documentURL, fontName: currentFontName,
                                 fontSize: currentFontSize, darkMode: currentDarkMode, style: style)
                        }
                    let details = result.restoreFailures
                    let message = details.isEmpty
                        ? L10n.string("Der Bildpfad ist inzwischen belegt oder nicht beschreibbar. Der Text blieb unverändert. Gib den ursprünglichen Bildpfad frei und versuche Wiederholen erneut.")
                        : L10n.string("Der Text blieb unverändert. Die Wiederherstellung der Bilder wurde nicht abgeschlossen.") + "\n\n" + details.joined(separator: "\n\n")
                    workspace?.saveSafetyWarningHandler(L10n.string("Bild konnte nicht wiederhergestellt werden"), message)
                    finish(false)
                }
            }
        }
    }

    private func completeImageAction(revision: Int, session: String, generation: UInt64) {
        guard self.generation == generation, self.session == session else { return }
        web?.callAsyncJavaScript("window.fastraVisual.completeImageAction(session, revision);",
            arguments: ["session": session, "revision": revision], in: nil, in: .page) { _ in }
    }

    private func resetImageUndoHistory() {
        guard !imageHistoryResetPending, ready else { return }
        imageHistoryResetPending = true
        synchronize(holdingInput: true) { [weak self] success, hold in
            defer { hold?.finish() }
            guard let self else { return }
            imageHistoryResetPending = false
            guard success, let workspace, let tabID,
                  let index = workspace.tabs.firstIndex(where: { $0.id == tabID }) else { return }
            let content = workspace.tabs[index].content
            workspace.tabs[index].undoHistory.reset(to: content)
            load(content, documentURL: documentURL, fontName: currentFontName,
                 fontSize: currentFontSize, darkMode: currentDarkMode, style: style)
        }
    }

    func discardForTermination() {
        invalidateForSourceReplacement()
    }

    func adoptInitialDocumentURL(_ url: URL) {
        guard ready, documentURL == nil else { return }
        documentURL = url
        style = "\(currentFontName)|\(currentFontSize)|\(currentDarkMode)|\(url.path)"
        recordSwiftEvent("adoptURL")
        let sources = unresolvedImageSources
        unresolvedImageSources.removeAll()
        let request = generation, expectedSession = session
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            var urls: [String: URL] = [:]
            var sourcesByToken: [String: String] = [:]
            var addresses: [String: String] = [:]
            for source in sources {
                guard let image = MarkdownImages.resolveSource(source, relativeTo: url) else { continue }
                let token = image.token
                urls[token] = image.url
                sourcesByToken[token] = source
                addresses[source] = "\(MarkdownPreviewAssets.scheme)://image/\(token)"
            }
            let resolved = (urls: urls, sources: sourcesByToken, addresses: addresses)
            DispatchQueue.main.async {
                guard let self, self.generation == request, self.session == expectedSession,
                      self.documentURL == url, self.documentIdentityMatches else { return }
                self.assets.addImageURLs(resolved.urls)
                self.imageSources.merge(resolved.sources) { _, new in new }
                self.web?.callAsyncJavaScript(
                    "return window.fastraVisual.adoptDocumentURL(addresses, session);",
                    arguments: ["addresses": resolved.addresses, "session": expectedSession],
                    in: nil, in: .page
                ) { _ in }
            }
        }
    }

    func relocateDocument(from previous: URL, to url: URL) {
        guard documentURL == previous else { return }
        documentURL = url
        generation &+= 1
        let oldDirectory = previous.deletingLastPathComponent().standardizedFileURL
        let newDirectory = url.deletingLastPathComponent().standardizedFileURL
        guard oldDirectory != newDirectory else { return }
        // Die ursprünglichen Quellen gelten auch für ../ und für Bilder in
        // Undo-Schritten. DOM-Tokens bleiben bestehen, damit WebKit sein Undo behält.
        assets.setImageURLs(imageSources.compactMapValues { source in
            MarkdownImages.localImageURL(from: source, documentURL: url)
        })
    }

    func documentSaved(at url: URL) {
        guard ready, documentURL == url else { return }
        let transactions = Array(imageTransactions.values)
        guard !transactions.isEmpty else { return }
        let content = markdown
        let warningHandler = workspace?.saveSafetyWarningHandler
        MarkdownImageUndo.performWithReferences(buffer: .shared, work: { opened, gate in
            guard let protected = transactions.first?.effect.savedReferences(documentURL: url, opened: opened) else {
                return .capture(true, effects: transactions.map(\.effect))
            }
            let visible = MarkdownImageCleanup.references(content, documentURL: url)
            for transaction in transactions {
                _ = transaction.effect.documentSaved(visible: MarkdownImageCleanup.protects(transaction.effect.currentURLs, in: visible.union(protected)), gate: gate)
            }
            return .capture(true, effects: transactions.map(\.effect))
        }, completion: { result in
            defer { withExtendedLifetime(transactions) {} }
            Self.reportImageRemovalFailures(result, warningHandler: warningHandler)
        })
    }

    private func clearDiagnostics(deferred: Bool = false) {
        let workspace = self.workspace
        let request = generation
        let tab = tabID
        if deferred || !Thread.isMainThread {
            DispatchQueue.main.async { [weak self, weak workspace] in
                guard let workspace else { return }
                if let self, self.generation != request { return }
                if let tab, workspace.activeTabID != tab { return }
                MainActor.assumeIsolated { workspace.markdownVisualDiagnostics.clear() }
            }
        } else {
            MainActor.assumeIsolated { workspace?.markdownVisualDiagnostics.clear() }
        }
    }

    func load(_ source: String, documentURL: URL?, fontName: String,
              fontSize: CGFloat, darkMode: Bool, style: String) {
        liveCheckWorkItem?.cancel()
        liveCheckWorkItem = nil
        lastLiveCheckedState = nil
        resetPendingClipboardCuts()
        historyState = HistoryState()
        clearDiagnostics()
        discardImageUndo()
        currentFontName = fontName
        currentFontSize = fontSize
        currentDarkMode = darkMode
        markdown = source
        unresolvedImageSources.removeAll()
        loadedDocumentID = workspace?.tabs.first(where: { $0.id == tabID })?.documentID
        self.documentURL = documentURL
        self.style = style
        generation &+= 1
        let request = generation
        session = UUID().uuidString
        ready = false
        rejectedImageRevision = nil
        recordSwiftEvent("load", details: ["length": source.count, "hasURL": documentURL != nil])
        scheduleTableReset()
        pending = nil
        currentNavigation = nil
        acceptedInputRevision = 0
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let document = MarkdownVisualDocument.render(source, documentURL: documentURL)
            var existing: [URL: MarkdownImageStore.StoredImage] = [:]
            if let documentURL {
                let directory = documentURL.deletingLastPathComponent().appendingPathComponent("images").standardizedFileURL
                for url in Set(document.fragment.imageURLs.values) where url.deletingLastPathComponent() == directory {
                    if let image = try? MarkdownImageStore.captureExisting(url) { existing[url] = image }
                }
            }
            DispatchQueue.main.async {
                guard let self, self.generation == request, self.documentIdentityMatches, let web = self.web else { return }
                self.pending = document
                for (url, image) in existing {
                    let id = UUID().uuidString
                    self.imageTransactions[id] = ImageTransaction(
                        effect: MarkdownImageUndoSideEffect(images: [image], alreadySaved: true, historyLost: { [weak self] in self?.resetImageUndoHistory() }, removalHooks: self.imageRemovalHooks))
                    for (token, imageURL) in document.fragment.imageURLs where imageURL == url {
                        self.initialImageTransactions[token] = id
                    }
                }
                self.assets.setImageURLs(document.fragment.imageURLs)
                self.imageSources = document.fragment.imageSources
                let fragment = MarkdownRenderedFragment(
                    html: "<main id=\"fastra-visual\">\(document.fragment.html)</main>",
                    imageURLs: document.fragment.imageURLs)
                // Absatzränder bleiben im Bearbeitungsbereich. Unsichtbare
                // Undo-Grenzen dürfen den ersten sichtbaren Block nicht verschieben.
                let html = MarkdownRichText.htmlDocument(fragment: fragment, fontName: fontName,
                                                         fontSize: fontSize, darkMode: darkMode, blockUpdates: false)
                    .replacingOccurrences(of: "</style>", with: "#fastra-visual { display: flow-root; outline: none; min-height: calc(100vh - 40px); } #fastra-visual > :nth-child(1 of :not([data-md-edit-boundary])) > :first-child { margin-top: 0; } #fastra-visual [contenteditable=false]:not(input[type=checkbox]) { user-select: all; } #fastra-visual input[type=checkbox] { user-select: none; cursor: pointer; } #fastra-visual table[data-md-table=gfm] :is(td,th) { white-space: pre-wrap; } #fastra-visual img[data-md-selected-image] { outline: 3px solid -apple-system-control-accent; outline-offset: 2px; }</style>")
                web.underPageBackgroundColor = darkMode ? NSColor(srgbRed: 0.09, green: 0.09, blue: 0.09, alpha: 1) : .white
                self.currentNavigation = web.loadHTMLString(html, baseURL: nil)
            }
        }
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        guard navigation === currentNavigation, let pending else { return }
        let request = generation
        let data = try? JSONEncoder().encode(pending.blocks)
        guard let data,
              let blocks = try? JSONSerialization.jsonObject(with: data) else { return }
        var configuration: [String: Any] = ["blocks": blocks, "opaqueSources": pending.opaqueSources, "markdown": markdown, "session": session, "imageTransactions": initialImageTransactions]
        configuration["trackUnresolvedImages"] = documentURL == nil
        if let tab = workspace?.tabs.first(where: { $0.id == tabID }),
           let saved = tab.markdownVisualViewport, saved.documentID == tab.documentID,
           saved.revision == tab.contentRevision, tab.content.utf8.elementsEqual(markdown.utf8) {
            configuration["viewport"] = ["x": saved.offset.x, "y": saved.offset.y]
        }
        webView.callAsyncJavaScript("return await window.fastraVisual.start(configuration);",
            arguments: ["configuration": configuration],
            in: nil, in: .page) { [weak self] result in
                guard let self, self.generation == request, self.documentIdentityMatches else { return }
                let started: Bool
                if case .success(let value) = result {
                    started = value as? Bool == true
                } else {
                    started = false
                }
                if started {
                    self.ready = true
                    self.recordSwiftEvent("ready")
                    self.scheduleLiveAppearanceCheck()
                    self.reportOutlinePosition()
                    self.reportTableContext()
                    Task { @MainActor [weak self] in
                        guard let self, let workspace = self.workspace, self.ready,
                              workspace.visualMarkdownEditor === self else { return }
                        workspace.markdownVisualFind.editorBecameReady(in: workspace)
                    }
                } else {
                    self.ready = false
                    self.web?.evaluateJavaScript("window.fastraVisual?.setFailed()")
                    self.workspace?.saveSafetyWarningHandler(L10n.string("Markdown-Ansicht konnte nicht gestartet werden"),
                        L10n.string("Der Dokumentinhalt blieb erhalten. Bitte öffne das Dokument erneut oder wechsle mit dem Umschalter zur Quelltext-Ansicht."))
                }
            }
    }

    func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
        guard message.frameInfo.isMainFrame, documentIdentityMatches,
              let body = message.body as? [String: Any] else { return }
        if message.name == "markdownCodeCopy" {
            MarkdownPresentation.copyCode(body, in: message.webView, pasteboard: pasteboard)
            return
        }
        if message.name == "markdownCopy", let plain = body["plain"] as? String,
           let html = body["html"] as? String {
            guard body["session"] as? String == session else { return }
            guard let copied = body["markdown"] as? String else { return }
            copySelection(plain: plain, html: html, copied: copied,
                          bookmark: body["bookmark"] as? String ?? "", cut: body["cut"] as? Bool == true)
            return
        }
        guard body["session"] as? String == session,
              let workspace, let tabID else { return }
        handleVisualMessage(body, workspace: workspace, tabID: tabID)
    }

    func handleVisualMessage(_ body: [String: Any], workspace: Workspace, tabID: UUID) {
        guard body["session"] as? String == session else { return }
        switch body["kind"] as? String {
        case "retryExternalCheck":
            guard ready else { return }
            workspace.checkExternalChanges(only: tabID)
        case "viewport":
            guard body["revision"] as? Int == acceptedInputRevision else { return }
            rememberViewport(body["viewport"])
        case "tableContext":
            guard workspace.activeTabID == tabID, workspace.visualMarkdownEditor === self,
                  body["revision"] as? Int == acceptedInputRevision else { return }
            workspace.markdownTable.update(body["context"] as? [String: Any])
        case "tableError":
            guard workspace.activeTabID == tabID, workspace.visualMarkdownEditor === self else { return }
            workspace.markdownTable.showError(body["reason"] as? String ?? "stale")
        case "protectedFormat":
            guard workspace.activeTabID == tabID, workspace.visualMarkdownEditor === self else { return }
            workspace.saveSafetyWarningHandler(L10n.string("Geschützter Markdown-Bereich"),
                L10n.string("Dieser Bereich kann im WYSIWYG-Modus nicht bearbeitet werden. Bitte zum Ändern in den Markdown-Quelltext wechseln. Es wurde nichts verändert."))
        case "outlinePosition":
            guard workspace.activeTabID == tabID, body["revision"] as? Int == acceptedInputRevision,
                  let index = body["index"] as? Int else { return }
            workspace.documentOutline.followVisualHeading(index)
        case "historyState":
            updateHistoryState(body["historyState"] ?? body)
        case "change":
            guard ready, let base = body["base"] as? String,
                  let value = body["markdown"] as? String,
                  let tab = workspace.tabs.first(where: { $0.id == tabID && $0.content.utf8.elementsEqual(base.utf8) }) else { return }
            let revision = body["revision"] as? Int ?? acceptedInputRevision
            // Das Snapshot-Ergebnis und die Änderungsmeldung können dieselbe Bildrevision liefern.
            guard reconcilingImageRevision != revision, rejectedImageRevision != revision else { return }
            let request = generation, capturedSession = session
            let documentID = loadedDocumentID, url = documentURL
            guard workspace.textEditingIsAllowed(for: tab) else {
                completeImageAction(revision: revision, session: capturedSession, generation: request)
                return
            }
            reconcileImageUndo(body["imageTransactions"] as? [String] ?? [], previous: base,
                               inputType: body["inputType"] as? String ?? "", revision: revision, newEdit: true, accept: { [self] in
                guard generation == request, session == capturedSession, loadedDocumentID == documentID,
                      documentURL == url, documentIdentityMatches,
                      workspace.acceptVisualMarkdown(value, previous: base, tabID: tabID) else { return false }
                markdown = value
                acceptedInputRevision = revision
                updateHistoryState(body["historyState"])
                reportTableContext()
                scheduleLiveAppearanceCheck()
                return true
            }, completion: { [self] _ in
                completeImageAction(revision: revision, session: capturedSession, generation: request)
            })
        case "diagnosticAnomaly":
            guard let state = captureCurrentState(), isCurrentState(state) else { return }
            let code = body["code"] as? String ?? "unknown"
            let summary = body["summary"] as? String ?? ""
            let rev = body["revision"] as? Int ?? acceptedInputRevision
            // Veraltete Anomalie-Meldungen einer früheren Eingabe-Revision verwerfen (Astra #19).
            guard rev == state.revision else { return }
            recordSwiftEvent(
                "anomaly",
                details: ["code": code, "summaryLength": summary.count],
                fullOnlyDetails: summary.isEmpty ? [:] : ["summary": summary]
            )
            captureFrozenDiagnostics { [weak self] redacted, full, eventCount in
                guard let self, self.isCurrentState(state),
                      let workspace = self.workspace,
                      workspace.visualMarkdownEditor === self else { return }
                MainActor.assumeIsolated {
                    workspace.markdownVisualDiagnostics.recordAnomaly(
                        code: code, revision: rev, eventCount: eventCount,
                        redactedReport: redacted, fullReport: full
                    )
                }
            }
        case "linkMenu":
            guard ready, workspace.activeTabID == tabID, workspace.visualMarkdownEditor === self, let web,
                  let href = body["href"] as? String, !href.isEmpty,
                  let x = body["x"] as? Double, let y = body["y"] as? Double else { return }
            let menu = linkMenu(href)
            menu.popUp(positioning: nil, at: NSPoint(x: x, y: web.isFlipped ? y : web.bounds.height - y), in: web)
        case "imageMenu":
            guard let web, let x = body["x"] as? Double, let y = body["y"] as? Double else { return }
            let menu = NSMenu()
            let item = NSMenuItem(title: L10n.string("Löschen"), action: #selector(deleteSelectedImage), keyEquivalent: "")
            item.target = self
            menu.addItem(item)
            menu.popUp(positioning: nil, at: NSPoint(x: x, y: web.isFlipped ? y : web.bounds.height - y), in: web)
        case "pasteImage", "pasteMarkdown": _ = pasteImages(bookmark: body["bookmark"] as? String)
        default: break
        }
    }

    func revealHeading(_ index: Int) {
        guard ready else { return }
        web?.callAsyncJavaScript("return window.fastraVisual.revealHeading(index);",
                                 arguments: ["index": index], in: nil, in: .page) { _ in }
    }

    func reportOutlinePosition() {
        guard ready, let workspace, workspace.activeTabID == tabID else { return }
        let request = generation
        let source = markdown
        web?.callAsyncJavaScript("return window.fastraVisual.outlinePosition();", arguments: [:], in: nil, in: .page) { [weak self, weak workspace] result in
            guard let self, let workspace, self.generation == request, workspace.activeTabID == self.tabID,
                  self.markdown == source, workspace.activeTab?.content == source,
                  case .success(let value) = result, let index = value as? Int else { return }
            workspace.documentOutline.followVisualHeading(index)
        }
    }

    @objc private func deleteSelectedImage() {
        guard ready else { return }
        web?.evaluateJavaScript("window.fastraVisual.command('deleteImage');", completionHandler: nil)
    }

    func copySelection(plain: String, html: String, copied: String, bookmark: String, cut: Bool) {
        let sourceURL = documentURL, request = generation, capturedSession = session
        let imageURLs = assets.imageURLSnapshot()
        let clipboardRequest = MarkdownPasteboard.beginCopy(to: pasteboard)
        if cut { pendingClipboardCutCount += 1 }
        clipboardQueue.async { [self] in
            let result = Result { () -> (Data, MarkdownClipboardImages.Transport) in
                let images = try sourceURL.map { try MarkdownSaveAs.clipboardImages(content: copied, sourceURL: $0) } ?? [:]
                // String-Werte erhalten das bisherige private Paketformat.
                // Ohne Slash-Escaping bleibt die doppelte Base64-Expansion deterministisch <= 16/9x.
                let encoder = JSONEncoder()
                encoder.outputFormatting = .withoutEscapingSlashes
                let encodedImages = try encoder.encode(images).base64EncodedString()
                let data = try JSONSerialization.data(withJSONObject: ["markdown": copied, "url": sourceURL?.absoluteString ?? "", "images": encodedImages])
                let transport = MarkdownClipboardImages.prepare(html, imageURLs: imageURLs, loadImages: true, imageData: images)
                return (data, transport)
            }
            DispatchQueue.main.async { [self] in
                var published = false
                switch result {
                case .success(let (data, transport)):
                    published = MarkdownPasteboard.write(plain: plain, htmlFragment: html, to: pasteboard,
                        additionalData: [Self.clipboardType: data], imageTransport: transport,
                        copyRequest: clipboardRequest)
                case .failure(let error):
                    MarkdownPasteboard.finishCopy(clipboardRequest)
                    workspace?.saveSafetyWarningHandler(L10n.string("Bild einfügen"), error.localizedDescription)
                }
                // Die Kopie gehört der Zwischenablage; nur das Ausschneiden
                // bleibt an den noch gültigen Quell-DOM gebunden.
                guard generation == request, session == capturedSession else {
                    if cut { finishPendingClipboardCut() }
                    return
                }
                if let web {
                    web.callAsyncJavaScript("return window.fastraVisual.completeClipboard(bookmark, cut, succeeded);",
                        arguments: ["bookmark": bookmark, "cut": cut, "succeeded": published], in: nil, in: .page) { [weak self] _ in
                        if cut { self?.finishPendingClipboardCut() }
                    }
                } else if cut {
                    finishPendingClipboardCut()
                }
            }
        }
    }

    /// WebKit liefert Eingaben asynchron. Speichern und Ansichtswechsel warten
    /// deshalb auf den aktuellen DOM-Stand, bevor sie den nativen Tab benutzen.
    func synchronize(_ completion: @escaping (Bool) -> Void) {
        synchronize(holdingInput: false) { succeeded, _ in completion(succeeded) }
    }

    func synchronize(holdingInput: Bool, checkingSave: Bool = false, relocatedMarkdown: String? = nil,
                     warnOnComposition: Bool = true,
                     _ completion: @escaping (Bool, ActionHold?) -> Void) {
        if pendingClipboardCutCount > 0 {
            let request = generation, capturedSession = session
            clipboardCutWaiters.append { [weak self] in
                guard let self, self.generation == request, self.session == capturedSession else {
                    completion(false, nil)
                    return
                }
                self.synchronize(holdingInput: holdingInput, checkingSave: checkingSave,
                                 relocatedMarkdown: relocatedMarkdown, warnOnComposition: warnOnComposition, completion)
            }
            return
        }
        if reconcilingImages {
            let request = generation, capturedSession = session
            imageReconciliationWaiters.append { [weak self] originGeneration, originSession, accepted in
                guard let self else { completion(false, nil); return }
                guard generation == request, session == capturedSession else { completion(false, nil); return }
                // Eine abgelehnte Übernahme darf dieselbe wartende Aktion nicht
                // erneut an Dateien ausführen. Eine neue Sitzung hat ihren eigenen Auftrag.
                guard accepted || request != originGeneration || capturedSession != originSession else {
                    completion(false, nil)
                    return
                }
                synchronize(holdingInput: holdingInput, checkingSave: checkingSave,
                            relocatedMarkdown: relocatedMarkdown, warnOnComposition: warnOnComposition, completion)
            }
            return
        }
        guard ready, let web else { completion(true, nil); return }
        guard documentIdentityMatches else { completion(false, nil); return }
        let request = generation
        let requestSession = session
        let documentID = loadedDocumentID, url = documentURL
        let hold = ActionHold(self)
        activeActionIDs.insert(hold.id)
        if checkingSave, let tabID {
            workspace?.beginVisualSaveCheck(tabID: tabID, holdID: hold.id)
        }
        var responded = false
        func respond(_ succeeded: Bool) {
            guard !responded else { return }
            responded = true
            if !succeeded { hold.finish() }
            completion(succeeded, succeeded && holdingInput ? hold : nil)
            if succeeded && !holdingInput { hold.finish() }
        }
        web.callAsyncJavaScript("return window.fastraVisual.prepareAction(session, actionID, retryAfterComposition);",
                                arguments: ["session": requestSession, "actionID": hold.id,
                                            "retryAfterComposition": !warnOnComposition], in: nil, in: .page) { [self] result in
            guard ready, generation == request, session == requestSession else { respond(false); return }
            if case .success(let value) = result, let snapshot = value as? [String: Any], snapshot["composing"] as? Bool == true {
                if warnOnComposition {
                    workspace?.saveSafetyWarningHandler(L10n.string("Texteingabe noch nicht abgeschlossen"),
                        L10n.string("Bitte schließe die aktuelle Zeicheneingabe ab und führe den Befehl danach erneut aus."))
                }
                respond(false)
                return
            }
            guard generation == request, documentIdentityMatches, let workspace, let tabID,
                  case .success(let value) = result, let snapshot = value as? [String: Any],
                  snapshot["session"] as? String == requestSession, snapshot["actionID"] as? String == hold.id,
                  let content = snapshot["markdown"] as? String,
                  let revision = snapshot["revision"] as? Int, revision >= acceptedInputRevision else {
                respond(false)
                return
            }
            if reconcilingImages {
                hold.finish()
                synchronize(holdingInput: holdingInput, checkingSave: checkingSave, relocatedMarkdown: relocatedMarkdown,
                            warnOnComposition: warnOnComposition, completion)
                return
            }
            if let imageFence = snapshot["imageFenceRevision"] as? Int, imageFence == rejectedImageRevision {
                respond(false)
                return
            }
            guard let tab = workspace.tabs.first(where: { $0.id == tabID && $0.content.utf8.elementsEqual(markdown.utf8) }) else {
                warnUnacceptedInput()
                respond(false); return
            }
            guard workspace.textEditingIsAllowed(for: tab) else {
                warnUnacceptedInput()
                completeImageAction(revision: revision, session: requestSession, generation: request)
                respond(false)
                return
            }
            let base = markdown
            reconcileImageUndo(snapshot["imageTransactions"] as? [String] ?? [], previous: base,
                               inputType: snapshot["inputType"] as? String ?? "", revision: revision,
                               newEdit: revision > acceptedInputRevision, accept: { [self] in
                guard generation == request, session == requestSession, loadedDocumentID == documentID,
                      documentURL == url, documentIdentityMatches,
                      workspace.acceptVisualMarkdown(content, previous: base, tabID: tabID) else { return false }
                markdown = content; acceptedInputRevision = revision
                unresolvedImageSources = snapshot["unresolvedImageSources"] as? [String] ?? []
                updateHistoryState(snapshot["historyState"])
                rememberViewport(snapshot["viewport"])
                return true
            }, completion: { [self] accepted in
                let current = ready && generation == request && session == requestSession
                    && loadedDocumentID == documentID && documentURL == url && documentIdentityMatches
                if !accepted, current {
                    warnUnacceptedInput()
                }
                completeImageAction(revision: revision, session: requestSession, generation: request)
                hold.prepared = accepted && current
                guard hold.prepared, checkingSave else { respond(hold.prepared); return }
                guard let tab = workspace.tabs.first(where: { $0.id == tabID }),
                      tab.content.utf8.elementsEqual(content.utf8),
                      let mutationVersion = snapshot["mutationVersion"] as? Int else { respond(false); return }
                checkSaveAppearance(tab: tab, candidate: tab.textForSaving(relocatedMarkdown ?? content),
                                    inputRevision: revision, mutationVersion: mutationVersion, hold: hold, completion: respond)
            })
        }
    }

    private func checkSaveAppearance(tab: EditorTab, candidate: String, inputRevision: Int, mutationVersion: Int,
                                     hold: ActionHold, completion: @escaping (Bool) -> Void) {
        guard let state = captureCurrentState(),
              state.revision == inputRevision,
              isCurrentState(state),
              hold.isCurrent(for: self) else {
            completion(false)
            return
        }
        let url = tab.url, documentID = tab.documentID, contentRevision = tab.contentRevision
        DispatchQueue.global(qos: .userInitiated).async {
            let html = MarkdownVisualDocument.render(candidate, documentURL: url).fragment.html
            DispatchQueue.main.async { [self] in
                guard hold.isCurrent(for: self), isCurrentState(state), let web else { completion(false); return }
                web.callAsyncJavaScript("return window.fastraVisual.compareSaveAppearance(session, actionID, revision, html, mutationVersion);",
                    arguments: ["session": hold.session, "actionID": hold.id, "revision": inputRevision,
                                "html": html, "mutationVersion": mutationVersion],
                    in: nil, in: .page) { [self] result in
                        guard hold.isCurrent(for: self), isCurrentState(state),
                              workspace?.tabs.contains(where: { $0.id == tab.id && $0.documentID == documentID && $0.contentRevision == contentRevision }) == true
                        else { completion(false); return }
                        let body: [String: Any]?
                        switch result {
                        case .success(let value):
                            guard let check = value as? [String: Any],
                                  check["mutationVersion"] as? Int == mutationVersion else { completion(false); return }
                            body = check
                        case .failure:
                            body = nil
                        }
                        let outcome = (body?["outcome"] as? String).flatMap(SaveCheck.init(rawValue:)) ?? .unavailable
                        let checkedMutationVersion = body == nil ? nil : mutationVersion
                        saveChecks[hold.id] = VerifiedAppearance(generation: hold.generation, documentID: documentID, revision: contentRevision,
                                                                 candidate: candidate, outcome: outcome)
                        recordSwiftEvent("saveCheck", details: ["outcome": outcome.rawValue])
                        if outcome == .ok {
                            workspace?.recordVisualSaveCheck(
                                tabID: tab.id,
                                documentID: documentID,
                                contentRevision: contentRevision,
                                candidate: candidate,
                                outcome: .ok,
                                session: state.session, inputRevision: state.revision,
                                mutationVersion: checkedMutationVersion,
                                redactedDiagnostic: nil
                            )
                            workspace?.endVisualSaveCheck(tabID: tab.id, holdID: hold.id)
                            completion(true)
                        } else {
                            captureFrozenDiagnostics { [weak self] redacted, full, eventCount in
                                guard let self,
                                      hold.isCurrent(for: self),
                                      self.isCurrentState(state),
                                      let workspace = self.workspace,
                                      workspace.tabs.contains(where: { $0.id == tab.id && $0.documentID == documentID && $0.contentRevision == contentRevision })
                                else {
                                    completion(false)
                                    return
                                }
                                workspace.recordVisualSaveCheck(
                                    tabID: tab.id,
                                    documentID: documentID,
                                    contentRevision: contentRevision,
                                    candidate: candidate,
                                    outcome: outcome,
                                    session: state.session, inputRevision: state.revision,
                                    mutationVersion: checkedMutationVersion,
                                    redactedDiagnostic: redacted,
                                    fullDiagnostic: full
                                )
                                workspace.endVisualSaveCheck(tabID: tab.id, holdID: hold.id)
                                MainActor.assumeIsolated {
                                    workspace.markdownVisualDiagnostics.recordLiveCheck(
                                        outcome: outcome, revision: inputRevision,
                                        eventCount: eventCount,
                                        redactedReport: redacted, fullReport: full
                                    )
                                }
                                completion(true)
                            }
                        }
                    }
            }
        }
    }

    private func rememberViewport(_ value: Any?) {
        guard documentIdentityMatches, let workspace, workspace.visualMarkdownEditor === self,
              workspace.activeTabID == tabID,
              let index = workspace.tabs.firstIndex(where: { $0.id == tabID }),
              workspace.tabs[index].content.utf8.elementsEqual(markdown.utf8),
              let viewport = value as? [String: Any], let x = viewport["x"] as? Double,
              let y = viewport["y"] as? Double,
              [x, y].allSatisfy({ $0.isFinite && $0 >= 0 && $0 <= 100_000_000 }) else { return }
        let saved = MarkdownVisualViewport(documentID: workspace.tabs[index].documentID,
            revision: workspace.tabs[index].contentRevision, offset: CGPoint(x: x, y: y))
        if workspace.tabs[index].markdownVisualViewport != saved { workspace.tabs[index].markdownVisualViewport = saved }
    }

    private func warnUnacceptedInput() {
        workspace?.saveSafetyWarningHandler(L10n.string("Markdown-Eingabe noch nicht übernommen"),
            L10n.string("Das Dokument wurde gleichzeitig geändert. Bitte sichere deine sichtbare Eingabe, bevor du die Ansicht schließt."))
    }

    private func finishAction(_ hold: ActionHold) {
        guard activeActionIDs.remove(hold.id) != nil else { return }
        saveChecks.removeValue(forKey: hold.id)
        if let tabID = hold.tabID {
            workspace?.endVisualSaveCheck(tabID: tabID, holdID: hold.id)
        }
        // ready=false lässt den alten DOM bis zum wirklichen Ersatz gesperrt.
        // Bei Relocate derselben bereiten Session darf nur dieses Token enden.
        guard ready, session == hold.session else { return }
        web?.callAsyncJavaScript("window.fastraVisual.completeAction(session, actionID);",
            arguments: ["session": hold.session, "actionID": hold.id], in: nil, in: .page) { _ in }
    }

    /// Nach einem neuen Speicherziel darf der alte DOM nicht wieder Eingaben
    /// annehmen, während seine Bildpfade und Dokumentbasis ersetzt werden.
    func invalidateForSourceReplacement() {
        liveCheckWorkItem?.cancel()
        liveCheckWorkItem = nil
        resetPendingClipboardCuts()
        if ready {
            previousSessionSummary = [
                "generation": generation,
                "acceptedInputRevision": acceptedInputRevision,
                "markdownLength": markdown.count,
                "hadDocumentURL": documentURL != nil
            ]
        }
        // Zuerst Generation erhöhen, damit verzögerte Diagnostik-Leerung und
        // asynchrone Callbacks exakt gegen dieselbe neue Generation prüfen.
        generation &+= 1
        recordSwiftEvent("invalidate")
        clearDiagnostics(deferred: true)
        discardImageUndo()
        ready = false
        historyState = HistoryState()
        scheduleTableReset()
        pending = nil
        currentNavigation = nil
    }

    func updateStyle(fontName: String, fontSize: CGFloat, darkMode: Bool, style: String) {
        self.style = style
        currentFontName = fontName
        currentFontSize = fontSize
        currentDarkMode = darkMode
        web?.callAsyncJavaScript("window.fastraVisual.updateStyle(font, size, dark);",
            arguments: ["font": fontName == PreviewFonts.systemName ? "System" : fontName,
                        "size": fontSize, "dark": darkMode], in: nil, in: .page) { _ in }
        web?.underPageBackgroundColor = darkMode ? NSColor(srgbRed: 0.09, green: 0.09, blue: 0.09, alpha: 1) : .white
    }

    func performHistoryUndo() {
        performHistoryStep("undo")
    }

    func performHistoryRedo() {
        performHistoryStep("redo")
    }

    private func performHistoryStep(_ step: String) {
        guard ready, documentIdentityMatches,
              workspace == nil || workspace?.activeTabID == tabID,
              let web else { return }
        let request = generation
        let capturedSession = session
        recordSwiftEvent("historyStep", details: ["step": step])
        web.callAsyncJavaScript(
            "window.fastraVisual.\(step)(); return window.fastraVisual.historyState();",
            arguments: [:],
            in: nil,
            in: .page
        ) { [weak self] result in
            guard let self, self.ready, self.generation == request, self.session == capturedSession else { return }
            if case .success(let value) = result {
                self.updateHistoryState(value)
            }
        }
    }

    func format(_ command: MarkdownFormatCommand) {
        guard ready, let workspace, workspace.activeTabID == tabID else { return }
        let commandName: String
        switch command {
        case .bold:           commandName = "bold"
        case .italic:         commandName = "italic"
        case .code:           commandName = "code"
        case .heading1:       commandName = "heading1"
        case .heading2:       commandName = "heading2"
        case .heading3:       commandName = "heading3"
        case .plainParagraph: commandName = "plainParagraph"
        case .bulletList:     commandName = "bulletList"
        case .orderedList:    commandName = "orderedList"
        case .taskList:       commandName = "taskList"
        case .quote:          commandName = "quote"
        case .link:           commandName = "link"
        case .insertTable:    commandName = "insertTable"
        case .highlight:      commandName = "highlight"
        case .hardBreak:      commandName = "hardBreak"
        }
        var value: Any = ""
        if command == .link {
            let alert = NSAlert()
            alert.messageText = L10n.string("Link einfügen")
            let field = NSTextField(string: "https://")
            field.frame = NSRect(x: 0, y: 0, width: 340, height: 24)
            alert.accessoryView = field
            alert.window.initialFirstResponder = field
            alert.addButton(withTitle: L10n.string("Einfügen"))
            alert.addButton(withTitle: L10n.string("Abbrechen"))
            guard alert.runModal() == .alertFirstButtonReturn else { return }
            let rawLink = field.stringValue
            let link = rawLink.trimmingCharacters(in: .whitespaces)
            guard rawLink.rangeOfCharacter(from: .controlCharacters) == nil,
                  MarkdownHTMLWhitelist.isSafeLink(link) else { return }
            value = link
        } else if command == .insertTable {
            guard let configuration = MarkdownAssist.promptForTable() else { return }
            value = ["rows": configuration.header ? 2 : 3, "columns": configuration.columns]
        }
        execute(commandName, value: value)
        MarkdownAssist.noteFirstUse(in: workspace)
    }

    func execute(_ command: String, value: Any) {
        let request = generation
        let capturedSession = session
        recordSwiftEvent("execute", details: ["command": command])
        web?.callAsyncJavaScript("return window.fastraVisual.command(command, value);",
                                 arguments: ["command": command, "value": value], in: nil, in: .page) { [weak self] _ in
            guard let self, self.ready, self.generation == request, self.session == capturedSession else { return }
            self.scheduleLiveAppearanceCheck()
        }
    }

    func reportTableContext() {
        guard ready, let web else { return }
        let request = generation
        web.evaluateJavaScript("window.fastraVisual.tableState()") { [weak self] value, _ in
            guard let self, self.ready, self.generation == request, let workspace = self.workspace,
                  workspace.activeTabID == self.tabID, workspace.visualMarkdownEditor === self,
                  let state = value as? [String: Any], state["revision"] as? Int == self.acceptedInputRevision,
                  let content = workspace.activeTab?.content, content.utf8.elementsEqual(self.markdown.utf8) else { return }
            workspace.markdownTable.update(state["context"] as? [String: Any])
        }
    }

    private func scheduleTableReset() {
        let request = generation, tab = tabID
        // dismantleNSView läuft auch während der Zerstörung des SwiftUI-Graphen.
        // Ein Publisher darf diesen Graphen erst im nächsten Durchlauf ändern.
        DispatchQueue.main.async { [weak self, weak workspace] in
            guard let workspace, workspace.activeTabID == tab else { return }
            if let editor = workspace.visualMarkdownEditor, editor !== self { return }
            if let self, self.generation != request { return }
            workspace.markdownTable.clear()
        }
    }

    func editTable(_ command: String, value: String, token: String, completion: @escaping (String?) -> Void) {
        guard ready, let workspace, workspace.activeMarkdownIsVisual, workspace.activeTabID == tabID,
              workspace.visualMarkdownEditor === self, let content = workspace.activeTab?.content,
              content.utf8.elementsEqual(markdown.utf8) else { completion("stale"); return }
        let request = generation
        web?.callAsyncJavaScript("return window.fastraVisual.tableCommand(command, value, token);",
            arguments: ["command": command, "value": value, "token": token], in: nil, in: .page) { [weak self] result in
                guard let self, self.generation == request, self.ready else { completion("stale"); return }
                if case .success(let value) = result, let body = value as? [String: Any], body["ok"] as? Bool == true {
                    completion(nil)
                } else if case .success(let value) = result, let body = value as? [String: Any] {
                    completion(body["reason"] as? String ?? "stale")
                } else { completion("stale") }
            }
    }

    @discardableResult
    func pasteImages(bookmark: String? = nil) -> Bool {
        if let data = pasteboard.data(forType: Self.clipboardType),
           let package = try? JSONSerialization.jsonObject(with: data) as? [String: String],
           let source = package["markdown"] {
            let sourceURL = package["url"].flatMap { $0.isEmpty ? nil : URL(string: $0) }
            insertPrepared(bookmark: bookmark) { target in
                try MarkdownSaveAs.prepareClipboard(content: source, sourceURL: sourceURL,
                                                    targetURL: target, encodedImages: package["images"])
            }
            return true
        }
        if let urls = pasteboard.readObjects(forClasses: [NSURL.self]) as? [URL] {
            let images = MarkdownImageStore.partitionDroppedURLs(urls).insert
            if !images.isEmpty { insertImages(images, bookmark: bookmark); return true }
        }
        guard let (data, type) = MarkdownAssist.readImageData(from: pasteboard),
              let prepared = MarkdownImageStore.prepare(imageData: data, typeIdentifier: type) else { return false }
        storeImages(bookmark: bookmark) { url in [try MarkdownImageStore.storePastedData(prepared, documentURL: url, reserveForTransaction: true)] }
        return true
    }

    func insertImages(_ urls: [URL], bookmark: String? = nil) {
        storeImages(bookmark: bookmark) { documentURL in
            var images: [MarkdownImageStore.StoredImage] = []
            do {
                for url in urls { images.append(try MarkdownImageStore.storeImageFile(url, documentURL: documentURL, reserveForTransaction: true)) }
                return images
            } catch {
                throw MarkdownSaveAs.Prepared(content: "", createdImages: images.filter(\.createdByInsertion)).rollback(after: error)
            }
        }
    }

    struct InsertionBookmark {
        fileprivate let key: String
        fileprivate let generation: UInt64
        fileprivate let session: String
        fileprivate let tabID: UUID
        fileprivate let documentID: UUID
        fileprivate let url: URL?
    }

    @MainActor
    func captureInsertionBookmark(_ completion: @escaping (Result<InsertionBookmark, Error>) -> Void) {
        guard ready, let workspace, let web, let tabID, workspace.activeTabID == tabID,
              let documentID = workspace.activeDocumentID, workspace.activeMarkdownIsVisual else {
            completion(.failure(TextSnippetError.unavailable)); return
        }
        let request = generation, capturedSession = session, url = workspace.activeTab?.url
        func current() -> Bool {
            self.ready && self.generation == request && self.session == capturedSession
                && workspace.visualMarkdownEditor === self && workspace.activeTabID == tabID
                && workspace.activeDocumentID == documentID && workspace.activeTab?.url == url
                && workspace.activeMarkdownIsVisual
        }
        synchronize(holdingInput: true) { [weak self] success, hold in
            guard self != nil else { hold?.finish(); completion(.failure(TextSnippetError.staleTarget)); return }
            guard success, current() else {
                hold?.finish()
                completion(.failure(TextSnippetError.staleTarget)); return
            }
            web.callAsyncJavaScript("return window.fastraVisual.bookmark();", arguments: [:], in: nil, in: .page) { result in
                defer { hold?.finish() }
                guard current(), case .success(let value) = result, let key = value as? String else {
                    completion(.failure(TextSnippetError.staleTarget)); return
                }
                completion(.success(InsertionBookmark(key: key, generation: request, session: capturedSession,
                    tabID: tabID, documentID: documentID, url: url)))
            }
        }
    }

    @MainActor
    func ownsInsertionBookmark(_ bookmark: InsertionBookmark) -> Bool {
        guard let workspace else { return false }
        return ready && generation == bookmark.generation && session == bookmark.session
            && workspace.visualMarkdownEditor === self && workspace.activeTabID == bookmark.tabID
            && workspace.activeDocumentID == bookmark.documentID && workspace.activeTab?.url == bookmark.url
            && workspace.activeMarkdownIsVisual
    }

    @MainActor
    func discardInsertionBookmark(_ bookmark: InsertionBookmark) {
        guard generation == bookmark.generation, session == bookmark.session else { return }
        web?.callAsyncJavaScript("return window.fastraVisual.discardBookmark(bookmark);",
            arguments: ["bookmark": bookmark.key], in: nil, in: .page) { _ in }
    }

    @MainActor
    func insertTextSnippet(_ source: String, at bookmark: InsertionBookmark, completion: @escaping (Bool) -> Void) {
        guard ownsInsertionBookmark(bookmark) else { completion(false); return }
        insertMarkdown(source, bookmark: bookmark.key,
            actionTitle: L10n.string("Textbaustein einfügen"), completion: { [weak self] inserted in
                guard inserted, let self else { completion(false); return }
                self.synchronize { accepted in completion(accepted) }
            })
    }

    private func storeImages(bookmark: String?, _ operation: @escaping (URL) throws -> [MarkdownImageStore.StoredImage]) {
        insertPrepared(bookmark: bookmark) { url in
            guard let url else { throw MarkdownImageStore.StoreError.documentNotSaved }
            let images = try operation(url)
            return MarkdownSaveAs.Prepared(content: images.map(\.link).joined(separator: "\n\n"),
                                           createdImages: images.filter(\.createdByInsertion))
        }
    }

    private func insertMarkdown(_ source: String, bookmark: String?,
                                actionTitle: String = L10n.string("Bild einfügen"), completion: @escaping (Bool) -> Void = { _ in }) {
        insertPrepared(bookmark: bookmark, actionTitle: actionTitle, completion: completion) { target in
            if target == nil, MarkdownSaveAs.hasLocalImageReferences(source) {
                throw MarkdownImageStore.StoreError.documentNotSaved
            }
            return MarkdownSaveAs.Prepared(content: source, createdImages: [])
        }
    }

    func insertPrepared(bookmark: String?, actionTitle: String = L10n.string("Bild einfügen"),
                                completion: @escaping (Bool) -> Void = { _ in },
                                _ operation: @escaping (URL?) throws -> MarkdownSaveAs.Prepared) {
        guard ready, documentIdentityMatches, let workspace, workspace.activeTabID == tabID,
              let web else {
            self.workspace?.saveSafetyWarningHandler(actionTitle, MarkdownImageStore.StoreError.documentNotSaved.localizedDescription)
            completion(false); return
        }
        guard let tab = workspace.activeTab, workspace.textEditingIsAllowed(for: tab) else {
            completion(false); return
        }
        let url = workspace.activeTab?.url
        let capturedSession = session
        let request = generation
        func isCurrent() -> Bool {
            self.ready && self.documentIdentityMatches && self.generation == request && self.session == capturedSession
                && workspace.visualMarkdownEditor === self
                && workspace.activeTabID == self.tabID && workspace.activeTab?.url == url
                && workspace.activeTab.map { workspace.textEditingIsAllowed(for: $0) } == true
                && workspace.activeMarkdownIsVisual
        }
        web.callAsyncJavaScript("return window.fastraVisual.bookmark(bookmark);", arguments: ["bookmark": bookmark ?? ""], in: nil, in: .page) { [weak self] bookmarkResult in
            guard self != nil, isCurrent() else { completion(false); return }
            guard case .success(let bookmark) = bookmarkResult, let bookmark = bookmark as? String else {
                workspace.saveSafetyWarningHandler(L10n.string("Einfügen abgebrochen"),
                    L10n.string("Die Einfügestelle konnte nicht festgehalten werden. Bitte versuche es erneut."))
                completion(false); return
            }
            MarkdownImageUndoSideEffect.pendingIO.enter()
            func finish(_ success: Bool) {
                defer { MarkdownImageUndoSideEffect.pendingIO.leave() }
                completion(success)
            }
            DispatchQueue.global(qos: .userInitiated).async {
                let result = Result { () -> (MarkdownSaveAs.Prepared, MarkdownVisualDocument) in
                    let prepared = try operation(url)
                    return (prepared, MarkdownVisualDocument.render(prepared.content, documentURL: url))
                }
                DispatchQueue.main.async {
                    guard let self, isCurrent() else {
                        switch result {
                        case .success(let (prepared, _)):
                            prepared.rollbackReporting(warningHandler: workspace.saveSafetyWarningHandler) { finish(false) }
                        case .failure(let error):
                            workspace.saveSafetyWarningHandler(actionTitle, error.localizedDescription)
                            finish(false)
                        }
                        return
                    }
                    switch result {
                    case .success(let (prepared, visual)):
                        self.assets.addImageURLs(visual.fragment.imageURLs)
                        self.imageSources.merge(visual.fragment.imageSources) { _, new in new }
                        // Neue IDs sind von den Originalblöcken unabhängig.
                        // Der Einfügeschritt selbst bleibt ein WebKit-Undo-Schritt.
                        let html = visual.blocks.map(\.html).joined()
                        let created = prepared.createdImages
                        let transactionID: String?
                        if !created.isEmpty {
                            let id = UUID().uuidString
                            self.imageTransactions[id] = ImageTransaction(effect: MarkdownImageUndoSideEffect(images: created, historyLost: { [weak self] in self?.resetImageUndoHistory() }, removalHooks: self.imageRemovalHooks))
                            transactionID = id
                        } else {
                            transactionID = nil
                        }
                        let createdURLs = Set(created.map(\.fileURL))
                        let imageSources = visual.fragment.imageURLs.filter { createdURLs.contains($0.value) }
                            .map { "fastra-preview://image/" + $0.key }
                        web.callAsyncJavaScript("return window.fastraVisual.insertBookmarked(bookmark, html, atoms, transaction, imageSources, singleLine);",
                            arguments: ["bookmark": bookmark, "html": html, "atoms": visual.opaqueSources, "transaction": transactionID ?? NSNull(), "imageSources": imageSources, "singleLine": !prepared.content.contains("\n") && !prepared.content.contains("\r")], in: nil, in: .page) { result in
                                if case .success(let inserted) = result, inserted as? Bool == true {
                                    prepared.commit(); finish(true)
                                }
                                else {
                                    if let transactionID {
                                        self.imageTransactions.removeValue(forKey: transactionID)?.effect.discard()
                                    }
                                    prepared.rollbackReporting(warningHandler: workspace.saveSafetyWarningHandler) {
                                        if isCurrent() {
                                            workspace.saveSafetyWarningHandler(L10n.string("Einfügen abgebrochen"),
                                                L10n.string("Das Dokument wurde während des Einfügens bearbeitet. Die vorhandene Eingabe blieb erhalten; bitte füge erneut ein."))
                                        }
                                        finish(false)
                                    }
                                }
                            }
                    case .failure(let error):
                        workspace.saveSafetyWarningHandler(actionTitle, error.localizedDescription)
                        finish(false)
                    }
                }
            }
        }
    }

    func linkMenu(_ href: String) -> NSMenu {
        let menu = NSMenu()
        func add(_ title: String, _ action: Selector, _ target: Any) {
            let item = menu.addItem(withTitle: title, action: action, keyEquivalent: "")
            item.target = self
            item.representedObject = target
        }
        let trimmed = href.trimmingCharacters(in: .whitespaces)
        if MarkdownHTMLWhitelist.isSafeLink(trimmed),
           href.rangeOfCharacter(from: .controlCharacters) == nil {
            // Ein Doppelpunkt vor `/`, `?` oder `#` kennzeichnet ein URI-Schema und darf nie lokal aufgelöst werden.
            let hasScheme = trimmed.firstIndex(of: ":").map { colon in
                !trimmed[..<colon].contains(where: { $0 == "/" || $0 == "?" || $0 == "#" })
            } ?? false
            if let url = URL(string: trimmed), let scheme = url.scheme?.lowercased(),
               ["http", "https"].contains(scheme), url.host?.isEmpty == false {
                add(L10n.string("Im Standardbrowser öffnen"), #selector(openExternalLink), url)
            } else if trimmed.lowercased().hasPrefix("mailto:"), let url = URL(string: trimmed), !url.path.isEmpty {
                add(L10n.string("Im Mailprogramm öffnen"), #selector(openExternalLink), url)
            } else if !hasScheme, !trimmed.hasPrefix("#"),
                      case let .local(url?, _) = MarkdownReferences.destination(trimmed, documentURL: documentURL),
                      MarkdownReferences.markdownExtensions.contains(url.pathExtension.lowercased()) {
                add(L10n.string("Als separate Datei öffnen"), #selector(openMarkdownLink), url)
            }
        }
        add(L10n.string("Link kopieren"), #selector(copyLink), href)
        return menu
    }

    @objc private func copyLink(_ item: NSMenuItem) {
        guard let href = item.representedObject as? String else { return }
        pasteboard.clearContents()
        pasteboard.setString(href, forType: .string)
    }

    @objc private func openExternalLink(_ item: NSMenuItem) {
        guard let url = item.representedObject as? URL else { return }
        if !openSystemURL(url) {
            workspace?.saveSafetyWarningHandler(L10n.string("Link konnte nicht geöffnet werden"), url.absoluteString)
        }
    }

    @objc private func openMarkdownLink(_ item: NSMenuItem) {
        guard let url = item.representedObject as? URL, let workspace else { return }
        let origin = documentURL
        synchronize { [weak self] success in
            guard success, let self, self.documentIdentityMatches,
                  self.tabID == workspace.activeTabID, self.documentURL == origin else { return }
            workspace.loadFile(at: url)
        }
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                 decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        decisionHandler(action.navigationType == .other && action.request.url?.scheme == "about" ? .allow : .cancel)
    }
}
