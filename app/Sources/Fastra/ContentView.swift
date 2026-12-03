import SwiftUI
import UniformTypeIdentifiers

/// Dokumentfenster mit Tabs, Editor und Statusleiste. Die Quelltextsuche
/// steht in einem eigenen Fenster; die formatierte Textsuche bleibt im Dokument.
struct ContentView: View {
    @EnvironmentObject var workspace: Workspace
    @Environment(\.uiScale) private var uiScale

    /// Lebenszeit des Panel-Controllers an die ContentView gebunden.
    /// `@State` reicht — der Controller selbst ist keine ObservableObject,
    /// nur ein Halter für das NSPanel.
    @State private var searchPanel: SearchPanelController?
    /// Schwebende XPath-Leiste — gleiche Lebenszeit-Logik.
    @State private var xpathPanel: XPathPanelController?
    /// SwiftUI entfernt das Sheet bereits aus seinem Zustand, während AppKit
    /// es noch am Fenster hält. Die Sitzung lebt bis zum AppKit-Abschluss.
    @State private var presentedTextWorkflowSession: TextWorkflowSession?
    @State private var presentedFourDIndentation: FourDIndentationSession?

    /// Sichtbarkeit des dezenten Donation-Banners (Donationware-Modell).
    /// Entscheidung beim Erscheinen über die pure DonationPrompt-Logik
    /// (ab dem 10. Start, 90 Tage Ruhe nach „Später").
    @State private var showDonationBanner = false
    /// Gemeinsames Drop-Ziel des ganzen Dokumentfensters — gilt dadurch auch
    /// auf der Willkommen-Seite, auf der noch kein `EditorView` existiert.
    @State private var isDropTargeted = false

    private var documentContent: some View {
        VStack(spacing: 0) {
            TabBarView()
                .frame(height: 36 * uiScale)

            // Der Editor bleibt auch im unberührten leeren Tab montiert. Die Starthilfe
            // liegt als Overlay darüber (`WelcomeLogic`/`EditorView`); der Cursor ist in
            // Zeile 1 tippbereit. Treffer stehen in der Suchmaske, die ausführliche
            // Vorher-/Nachher-Vorschau erscheint als Sheet über dem Hauptfenster.
            EditorView()
                .frame(maxWidth: .infinity, maxHeight: .infinity)

            Divider().opacity(0.5)

            // Dezenter Donation-Aufruf (AGENTS.md → Monetarisierung):
            // kein Modal, kein Nag — eine schmale Zeile über dem Footer,
            // nur wenn die DonationPrompt-Regeln es erlauben.
            if showDonationBanner {
                DonationBannerView(onDismiss: {
                    DonationPrompt.recordDismiss(defaults: AppDefaults.store)
                    showDonationBanner = false
                })
            }

            // Mindest-, keine Festhöhe: Die Fußzeile ist mal höher als 24 pt —
            // der Ansichts-Umschalter (Text/Hex) erscheint nur bei einer
            // gespeicherten Datei und ist als Segmentregler höher als reiner
            // Text. Eine feste Höhe ließ den Inhalt über den Rahmen
            // hinauswachsen; unten schnitt ihn der Fensterrand ab, sodass die
            // Fußzeile beim Öffnen einer vorhandenen Datei nur halb zu sehen
            // war.
            if workspace.activeTab?.folderComparison == nil {
                StatusBarView()
                    .frame(minHeight: 24 * uiScale)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .background(Theme.surfaceBase)
        .foregroundColor(Theme.textPrimary)
        // Dateien → Tabs, Ordner → Projekt. Der Hook sitzt an der gemeinsamen
        // Fensterwurzel und funktioniert in jedem Inhaltszustand.
        .onDrop(of: [.fileURL], isTargeted: $isDropTargeted) { providers in
            // Ein Tab-Drag dieses Prozesses gehört der Tableiste, auch wenn
            // diese den Tab wegen eines Konflikts ablehnt.
            guard TabDragSession.shared.current == nil else { return false }
            loadDroppedItems(from: providers)
            return true
        }
        .overlay(
            RoundedRectangle(cornerRadius: 4, style: .continuous)
                .stroke(Theme.accentReadable, lineWidth: 2)
                .opacity(isDropTargeted ? 1 : 0)
                .allowsHitTesting(false)
                .animation(.easeOut(duration: 0.12), value: isDropTargeted)
        )
        // Der eigene Chrome darf bis hinter die transparente macOS-Titelleiste
        // reichen. Die oberen 38 Punkte lassen dabei den Ampelknöpfen Platz.
        .ignoresSafeArea(.container, edges: .top)
        // Zero-Size-AppKit-Brücke: synchronisiert die aktive Datei mit dem
        // nativen Fenster. AppKit baut daraus das CMD-Klick-Pfadmenü und kann
        // dessen Ordner direkt im Finder öffnen.
        .background(
            MainWindowTitleBridge(metadata: .from(workspace.activeTab,
                                                  welcomeActive: workspace.isWelcomeScreen),
                                  workspace: workspace,
                                  chromeHeight: 36 * uiScale)
                .frame(width: 0, height: 0)
        )
        // „Vorschau der Änderungen“ zeigt den Vorher-/Nachher-Diff des aktiven
        // Buffers als Sheet. Die Suchmaske löst es über `livePreview` aus.
        // EnvironmentObject ausdrücklich weiterreichen: Sheets erben es nicht
        // zuverlässig.
        .sheet(isPresented: $workspace.livePreview) {
            ReplacePreviewView()
                .environmentObject(workspace)
        }
        // 4D-Makro-Vorschau (Idee #28): Diff „aktueller Puffer → Makro-
        // Ergebnis" mit Anwenden/Abbrechen. Ohne diese Vorschau schreibt kein
        // Makrolauf in den Puffer.
        .sheet(item: $workspace.fourDMacroPreview) { state in
            FourDMacroPreviewSheet(state: state)
                .environmentObject(workspace)
        }
        .sheet(item: $workspace.fourDIndentationSession, onDismiss: {
            presentedFourDIndentation?.restoreEditorFocus()
            presentedFourDIndentation = nil
        }) { session in
            FourDIndentationSheet(session: session)
                .onAppear { presentedFourDIndentation = session }
        }
        .sheet(item: $workspace.fourDProjectDiagnosticsSession) { session in
            FourDProjectDiagnosticsSheet(session: session)
        }
        .sheet(item: $workspace.textWorkflowSession) { session in
            TextWorkflowSheet(session: session)
                .onAppear {
                    if workspace.textWorkflowSession === session {
                        presentedTextWorkflowSession = session
                    }
                }
        }
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.didEndSheetNotification)) { notification in
            guard let session = presentedTextWorkflowSession,
                  let window = notification.object as? NSWindow,
                  session.finishEditorFocusAfterSheetEnd(in: window) else { return }
            presentedTextWorkflowSession = nil
        }
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.didBecomeKeyNotification)) { notification in
            if let window = notification.object as? NSWindow {
                presentedTextWorkflowSession?.cancelEditorFocusIfKeyWindowChanged(to: window)
            }
        }
        .onReceive(NotificationCenter.default.publisher(for: NSApplication.didResignActiveNotification)) { _ in
            presentedTextWorkflowSession?.cancelEditorFocusAfterApply()
        }
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.willCloseNotification)) { notification in
            guard let session = presentedTextWorkflowSession,
                  let window = notification.object as? NSWindow,
                  ObjectIdentifier(window) == session.snapshot.windowID else { return }
            session.cancelEditorFocusAfterApply()
            presentedTextWorkflowSession = nil
        }
        .sheet(item: $workspace.textSnippetSession) { session in
            TextSnippetSheet(session: session)
        }
        // „Dateien vergleichen…": Sheet mit Links/Rechts-Auswahl und
        // Vergleichsoptionen; das Ergebnis öffnet als eigener Diff-Tab.
        .sheet(isPresented: $workspace.showCompareFilesDialog) {
            CompareFilesDialog(
                workspace: workspace,
                preselectedTabIDs: workspace.compareDialogPrefillTabIDs
            )
        }
        .sheet(isPresented: $workspace.showFolderComparisonDialog) {
            FolderComparisonDialog(workspace: workspace)
        }
        .sheet(isPresented: $workspace.showExternalChangesReview) {
            ExternalChangesReviewView(review: workspace.externalChangesReview) { request in
                workspace.openFileDiffTab(request: request)
            }
        }
        .background(MarkdownReferencePresentation(workspace: workspace, controller: workspace.markdownReferences))
    }

    var body: some View {
        documentContent
        .onAppear {
            // Beim ersten Erscheinen Controller anlegen und — falls per
            // Default sichtbar — gleich öffnen.
            let controller = SearchPanelController(workspace: workspace)
            self.searchPanel = controller
            if workspace.showSearchDialog {
                controller.show()
            }
            // `isEnabled` steuert die Anzeige des Spendenbanners; die Anzeigeregel
            // bleibt unabhängig davon prüfbar.
            let state = DonationPrompt.currentState(defaults: AppDefaults.store)
            showDonationBanner = DonationPrompt.isEnabled
                && DonationPrompt.shouldShow(launchCount: state.launchCount,
                                             dismissedAt: state.dismissedAt)
        }
        .onChange(of: workspace.showSearchDialog) { _, newValue in
            if newValue {
                searchPanel?.show()
            } else {
                searchPanel?.close()
            }
        }
        // Auf die globalen CMD+F / CMD+SHIFT+F-Shortcuts reagieren
        // (siehe AppDelegate.installKeyMonitor). Eine bereits offene,
        // befüllte Suche wird nur nach vorn geholt und behält ihren Scope.
        .onReceive(NotificationCenter.default.publisher(for: .fastraShowSearchFile)) { note in
            guard notificationTargetsThisWorkspace(note) else { return }
            if workspace.activeMarkdownIsVisual, !workspace.showSearchDialog,
               note.userInfo?["source"] as? Bool != true {
                workspace.markdownVisualFind.present(in: workspace)
                return
            }
            workspace.markdownVisualFind.close(in: workspace, focusEditor: false)
            // „Nur in Auswahl" (K3) automatisch einschalten, wenn beim Öffnen
            // eine mehrzeilige Selektion im Editor steht (BBEdit-Verhalten).
            workspace.presentSearch(requestedScope: .file, captureSelection: true)
            searchPanel?.show()
        }
        // ⇧⌘F: Mehrdatei-Suche. Hat das Fenster ein Projekt, ist der Bereich
        // „Projekt" (der Ordner, in dem gearbeitet wird); nur ohne Projekt
        // die gespeicherten Ordner.
        .onReceive(NotificationCenter.default.publisher(for: .fastraShowSearchFolder)) { note in
            guard notificationTargetsThisWorkspace(note) else { return }
            workspace.markdownVisualFind.close(in: workspace, focusEditor: false)
            workspace.presentSearch(requestedScope: workspace.preferredMultiFileSearchScope)
            searchPanel?.show()
        }
        // Menüpunkt „In Projekt oder Ordnern suchen…": Sein sichtbarer Text
        // verspricht die Mehrdatei-Suche, deshalb wird der Bereich hier
        // erzwungen — anders als beim bereichserhaltenden Kurzbefehl darüber.
        .onReceive(NotificationCenter.default.publisher(for: .fastraShowSearchFolderForced)) { note in
            guard notificationTargetsThisWorkspace(note) else { return }
            workspace.markdownVisualFind.close(in: workspace, focusEditor: false)
            workspace.presentSearch(requestedScope: workspace.preferredMultiFileSearchScope,
                                    forceScope: true)
            searchPanel?.show()
        }
        .onReceive(NotificationCenter.default.publisher(for: .fastraBringSearchToFront)) { note in
            guard notificationTargetsThisWorkspace(note) else { return }
            workspace.markdownVisualFind.close(in: workspace, focusEditor: false)
            searchPanel?.show()
        }
        .onReceive(NotificationCenter.default.publisher(for: .fastraHideSearch)) { note in
            guard notificationTargetsThisWorkspace(note) else { return }
            workspace.showSearchDialog = false
            workspace.markdownVisualFind.close(in: workspace)
        }
        // CMD+G / CMD+SHIFT+G: durch die Treffer im aktiven Buffer
        // navigieren. Wir bewegen `activeMatchIndex` und schicken
        // einen Range-Sprung an den Editor.
        .onReceive(NotificationCenter.default.publisher(for: .fastraGotoNextMatch)) { note in
            guard notificationTargetsThisWorkspace(note) else { return }
            if workspace.activeMarkdownIsVisual, workspace.markdownVisualFind.isPresented {
                workspace.markdownVisualFind.find(in: workspace)
                return
            }
            navigateMatch(action: .move(.next, wrapAround: workspace.wrapAround))
        }
        .onReceive(NotificationCenter.default.publisher(for: .fastraGotoPreviousMatch)) { note in
            guard notificationTargetsThisWorkspace(note) else { return }
            if workspace.activeMarkdownIsVisual, workspace.markdownVisualFind.isPresented {
                workspace.markdownVisualFind.find(in: workspace, backwards: true)
                return
            }
            navigateMatch(action: .move(.previous, wrapAround: workspace.wrapAround))
        }
        .onReceive(NotificationCenter.default.publisher(for: .fastraGotoFirstMatch)) { note in
            guard notificationTargetsThisWorkspace(note) else { return }
            navigateMatch(action: .first)
        }
        .onReceive(NotificationCenter.default.publisher(for: .fastraShowGotoLine)) { note in
            guard notificationTargetsThisWorkspace(note) else { return }
            showGotoLineDialog()
        }
        // ⇧⌘X — XPath-Leiste über dem Editor öffnen. Nur für
        // XML-artige Dokumente; das Menü ist sonst bereits deaktiviert.
        .onReceive(NotificationCenter.default.publisher(for: .fastraShowXPathBar)) { note in
            guard notificationTargetsThisWorkspace(note),
                  workspace.activeTabSupportsXPath else { return }
            if xpathPanel == nil {
                xpathPanel = XPathPanelController(workspace: workspace)
            }
            xpathPanel?.show(over: CommandTargeting.documentWindow(for: workspace))
        }
    }

    /// Neuere Befehle tragen den beim Tastendruck oder Menüklick bestimmten
    /// Workspace direkt in der Notification. Ziellose Nachrichten bleiben für
    /// bestehende Selbsttests und interne Aufrufer kompatibel und folgen dann
    /// dem bisherigen `Workspace.shared`-Verhalten.
    private func notificationTargetsThisWorkspace(_ notification: Notification) -> Bool {
        if let target = notification.object as? Workspace {
            return target === workspace
        }
        return Workspace.shared === workspace
    }

    /// Holt die Datei-URLs asynchron aus den Drag-Providern und routet sie auf
    /// dem Main-Thread über denselben Einstieg wie ⌘O.
    private func loadDroppedItems(from providers: [NSItemProvider]) {
        for provider in providers {
            _ = provider.loadObject(ofClass: URL.self) { url, _ in
                guard let url else { return }
                DispatchQueue.main.async {
                    for item in DropHandling.openableItems(from: [url]) {
                        workspace.openFileOrFolder(at: item)
                    }
                }
            }
        }
    }

    /// Modaler Mini-Dialog für CMD+J. NSAlert + NSTextField reicht — ein
    /// eigenes SwiftUI-Sheet wäre für diesen einen Eingabe-Slot Overkill.
    private func showGotoLineDialog() {
        let alert = NSAlert()
        alert.messageText = L10n.string("Zu Zeile springen")
        alert.informativeText = L10n.string("Eingabe: Zeile oder Zeile:Spalte")
        alert.addButton(withTitle: L10n.string("Springen"))
        alert.addButton(withTitle: L10n.string("Abbrechen"))
        let field = NSTextField(frame: NSRect(x: 0, y: 0, width: 220, height: 24))
        field.placeholderString = L10n.string("z.B. 42 oder 42:8")
        alert.accessoryView = field
        // Initial-Fokus aufs Textfeld setzen, damit der Nutzer direkt
        // tippen kann; sonst müsste er erst klicken.
        DispatchQueue.main.async { field.window?.makeFirstResponder(field) }

        guard alert.runModal() == .alertFirstButtonReturn else { return }
        guard let (line, col) = GotoLineParse.parse(field.stringValue) else {
            NSSound.beep()
            return
        }
        let text = workspace.activeTabContent.wrappedValue
        let range = BufferSearch.nsRange(forLine: line, column: col, in: text)
        // Wie postMatchJump: zusätzlich konsumierbar hinterlegen, damit ein
        // gerade neu erzeugter Editor den Sprung nicht verliert. Der Sprung
        // ist eine Navigation und entwertet ältere, noch laufende Aufträge.
        _ = workspace.beginMatchJump()
        workspace.pendingEditorJump = PendingEditorJump(
            documentID: workspace.activeTab?.documentID,
            startLine: nil, startColumn: nil, endLine: nil, endColumn: nil,
            range: range)
        NotificationCenter.default.post(name: .fastraJumpToRange,
                                        object: workspace,
                                        userInfo: ["range": NSValue(range: range)])
    }

    /// Wendet eine pure Auswahlaktion auf die aktuelle Workspace-Liste an und
    /// führt nur das daraus gelieferte Ziel aus. Return im Suchfeld verwendet
    /// `.first`; Chevron, Pfeiltasten und ⌘G verwenden `.move`.
    private func navigateMatch(action: SearchMatchSelection.Action) {
        let matches = workspace.navMatches
        // Basis ist der vorgemerkte Index einer noch laufenden Navigation,
        // nicht nur der bestätigte: `activeMatchIndex` wird bei Ordner-
        // Treffern erst in der asynchronen Snapshot-Completion fortgeschrieben.
        // Mehrere schnelle ⌘G-/Pfeil-Eingaben berechneten sonst alle denselben
        // Nachfolger aus dem alten Index und bewegten die Auswahl nur um
        // einen Treffer.
        let transition = SearchMatchSelection.transition(
            activeIndex: workspace.matchNavigationBaseIndex,
            matches: matches,
            action: action
        )
        guard case .activate(let target) = transition.output else { return }
        // Ein Ordner-Treffer ohne seinen im Worker gelesenen Snapshot besitzt
        // keine belastbare Navigationsbasis. Er darf weder eine Datei öffnen
        // noch auf den inzwischen möglicherweise anderen Inhalt springen.
        guard target.url == nil || target.fileSnapshot != nil else { return }
        // Diskrete Such-Aktion → ins Such-History-Popup aufnehmen (K4).
        workspace.recordSearchHistory()
        let previousIndex = workspace.activeMatchIndex
        let nextIndex = transition.state.index
        // Diese Navigation entwertet alle älteren, noch verzögerten Sprünge.
        let jumpGeneration = workspace.beginMatchJump()
        func commitIndexIfPosted(_ posted: Bool) {
            guard let index = MatchJumpCommit.index(
                previous: previousIndex, current: workspace.activeMatchIndex,
                next: nextIndex, posted: posted
            ) else { return }
            workspace.activeMatchIndex = index
        }
        if let tabID = target.tabID {
            // Geöffnet-Scope: Erst nach bestätigter WebKit-Übernahme wechseln
            // und springen; ein einzelner Main-Queue-Tick genügt dafür nicht.
            guard let documentID = workspace.tabs.first(where: { $0.id == tabID })?.documentID
            else { return }
            workspace.noteMatchNavigationTarget(index: nextIndex,
                                                generation: jumpGeneration)
            workspace.navigateToMatch(target.match, tabID: tabID,
                                      requiring: .document(documentID),
                                      generation: jumpGeneration) { posted in
                defer {
                    workspace.resolveMatchNavigationTarget(generation: jumpGeneration)
                }
                commitIndexIfPosted(posted)
            }
        } else if let url = target.url,
                  let snapshot = target.fileSnapshot {
            // Datei laden oder einen offenen Tab gegen den aktuellen
            // Plattenstand prüfen. Auch der bereits aktive Tab durchläuft
            // diesen Pfad, damit ein noch nicht zugestelltes Fremdänderungs-
            // Ereignis keinen veralteten Ordner-Sprung freigibt.
            workspace.noteMatchNavigationTarget(index: nextIndex,
                                                generation: jumpGeneration)
            workspace.loadFolderMatchFile(
                atCanonicalURL: url,
                expectedDiskSnapshot: snapshot,
                jumpGeneration: jumpGeneration
            ) { outcome in
                guard outcome.isOpened else {
                    workspace.resolveMatchNavigationTarget(generation: jumpGeneration)
                    workspace.handleFolderMatchLoadDenial(outcome,
                                                          jumpGeneration: jumpGeneration)
                    return
                }
                DispatchQueue.main.async {
                    workspace.navigateToMatch(target.match,
                                              requiring: .file(url: url, snapshot: snapshot),
                                              generation: jumpGeneration) { posted in
                        defer {
                            workspace.resolveMatchNavigationTarget(generation: jumpGeneration)
                        }
                        commitIndexIfPosted(posted)
                        if !posted, workspace.isCurrentMatchJump(jumpGeneration) {
                            workspace.folderMatchNavigationBecameStale()
                        }
                    }
                }
            }
        } else {
            // Ein bereits sichtbarer Quelltexteditor übernimmt Sprung und
            // Index synchron. Eine zusätzliche Main-Queue-Runde verliert
            // schnelle Folgeeingaben: Mehrere ⌘G-/Pfeil-Befehle sähen alle
            // denselben alten Index und bewegten die Auswahl nur einmal.
            // Der Dokument-ID-Guard bindet den Sprung trotzdem an den jetzt
            // aktiven Tab; ein späterer Scrollauftrag verdrängt über seine
            // Generation lediglich den vorherigen Scroll, nicht die Auswahl.
            let requiredTarget: MatchJumpTarget?
            if let url = target.url, let snapshot = target.fileSnapshot {
                requiredTarget = .file(url: url, snapshot: snapshot)
            } else {
                requiredTarget = workspace.activeDocumentID.map {
                    MatchJumpTarget.document($0)
                }
            }
            workspace.noteMatchNavigationTarget(index: nextIndex, generation: jumpGeneration)
            workspace.navigateToMatch(target.match, requiring: requiredTarget,
                                      generation: jumpGeneration) { posted in
                workspace.resolveMatchNavigationTarget(generation: jumpGeneration)
                commitIndexIfPosted(posted)
                if !posted, target.url != nil,
                   workspace.isCurrentMatchJump(jumpGeneration) {
                    workspace.folderMatchNavigationBecameStale()
                }
            }
        }
    }
}

// (#Preview-Block entfernt, weil er beim `swift build` von Kommandozeile aus
//  einen Xcode-eigenen Macro-Plugin braucht. Beim Öffnen in Xcode 16+ funktionieren
//  normale SwiftUI-Previews automatisch.)
