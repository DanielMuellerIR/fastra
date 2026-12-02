import AppKit
import SwiftUI
import UniformTypeIdentifiers

enum TabFileDrag {
    static let tabType = UTType(exportedAs: "de.dm0.fastra.tab-reorder")
    static let pasteboardType = NSPasteboard.PasteboardType(tabType.identifier)

    static func fileURL(for tab: EditorTab) -> URL? {
        guard !tab.isLoading, !tab.externalFileUnavailable,
              tab.gitKind == nil, tab.gitSnapshotRequest == nil,
              tab.fileDiffRequest == nil,
              let url = tab.url, url.isFileURL else { return nil }
        return url
    }

    static func hint(for tab: EditorTab) -> String {
        guard tab.supportsWindowTransfer else {
            return L10n.string("Zum Umsortieren in der Tab-Leiste ziehen.")
        }
        guard fileURL(for: tab) != nil else {
            return L10n.string("Zum Umsortieren oder in die Tab-Leiste eines anderen Fensters ziehen.")
        }
        return L10n.string("In eine Tab-Leiste ziehen zum Verschieben. In andere Apps ziehen zum Weitergeben der gespeicherten Datei.")
    }
}

@MainActor
final class TabDragSession: ObservableObject {
    static let shared = TabDragSession()

    @MainActor final class Drag {
        let token = UUID()
        let tabID: UUID
        let documentID: UUID
        weak var source: Workspace?
        weak var window: NSWindow?

        init(tab: EditorTab, source: Workspace, window: NSWindow) {
            tabID = tab.id
            documentID = tab.documentID
            self.source = source
            self.window = window
        }

        func accepts(_ target: Workspace) -> Bool {
            guard let source, let window, window.isVisible,
                  WorkspaceWindowRegistry.workspace(for: window) === source else { return false }
            if source === target {
                return source.tabs.contains { $0.id == tabID && $0.documentID == documentID }
            }
            guard let destinationWindow = CommandTargeting.documentWindow(for: target),
                  Self.windowsAreCurrent(window, destinationWindow, source: source, target: target)
            else { return false }
            return source.canTransferTab(id: tabID, documentID: documentID, to: target)
        }

        func drop(in target: Workspace, before neighbor: UUID?) -> Bool {
            guard let source, accepts(target) else { return false }
            if source === target {
                source.moveTab(id: tabID, before: neighbor)
                return true
            }
            guard let destinationWindow = CommandTargeting.documentWindow(for: target) else { return false }
            return source.transferTab(id: tabID, documentID: documentID, to: target, before: neighbor) {
                [weak window, weak destinationWindow] in
                Self.windowsAreCurrent(window, destinationWindow, source: source, target: target)
            } completion: { [weak destinationWindow] succeeded in
                guard let destinationWindow, destinationWindow.isVisible,
                      WorkspaceWindowRegistry.workspace(for: destinationWindow) === target else { return }
                if succeeded {
                    destinationWindow.makeKeyAndOrderFront(nil)
                } else {
                    target.saveSafetyWarningHandler(
                        L10n.string("Tab konnte nicht verschoben werden"),
                        L10n.string("Der Tab bleibt im bisherigen Fenster. Schließe eine laufende Bearbeitung ab und versuche es erneut.")
                    )
                }
            }
        }

        private static func windowsAreCurrent(_ window: NSWindow?, _ destinationWindow: NSWindow?,
                                              source: Workspace, target: Workspace) -> Bool {
            guard let window, let destinationWindow else { return false }
            return window.isVisible && destinationWindow.isVisible
                && window.attachedSheet == nil && destinationWindow.attachedSheet == nil
                && WorkspaceWindowRegistry.workspace(for: window) === source
                && WorkspaceWindowRegistry.workspace(for: destinationWindow) === target
        }
    }

    @Published private(set) var current: Drag?

    func begin(tabID: UUID, in window: NSWindow?) -> Drag? {
        guard let window, let source = WorkspaceWindowRegistry.workspace(for: window),
              let tab = source.tabs.first(where: { $0.id == tabID }) else { return nil }
        let drag = Drag(tab: tab, source: source, window: window)
        current = drag
        return drag
    }

    func end(_ drag: Drag?) {
        if current === drag { current = nil }
    }
}

struct TabFileDragModifier: ViewModifier {
    let tabID: UUID
    let url: URL?
    let closeAreaWidth: CGFloat
    let help: String
    let onSelect: () -> Void
    let onExtendSelection: () -> Void
    let onPathMenu: () -> Void

    func body(content: Content) -> some View {
        content.overlay {
            TabFileDragSurface(tabID: tabID, url: url, help: help) { flags in
                if flags.contains(.command) { onPathMenu() }
                else if flags.contains(.shift) { onExtendSelection() }
                else { onSelect() }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .padding(.trailing, closeAreaWidth)
        }
    }
}

private struct TabFileDragSurface: NSViewRepresentable {
    let tabID: UUID
    let url: URL?
    let help: String
    let onClick: (NSEvent.ModifierFlags) -> Void

    func makeNSView(context: Context) -> TabFileDragView {
        TabFileDragView(tabID: tabID)
    }

    func updateNSView(_ view: TabFileDragView, context: Context) {
        view.url = url
        view.onClick = onClick
        view.toolTip = help
    }

    func sizeThatFits(_ proposal: ProposedViewSize, nsView: TabFileDragView,
                     context: Context) -> CGSize? {
        proposal.replacingUnspecifiedDimensions(by: .zero)
    }
}

/// Die Fläche bildet den sichtbaren Auswahlbereich des Tabs ab. SwiftUIs nativer
/// Button bleibt für Darstellung, Tastatur und Bedienungshilfen erhalten.
private final class TabFileDragView: NSView, NSDraggingSource {
    private let tabID: UUID
    var url: URL?
    var onClick: ((NSEvent.ModifierFlags) -> Void)?
    private var drag: TabDragSession.Drag?
    private var press: (point: NSPoint, url: URL?)?
    private var exportsFile = false
    var onDragStart: (() -> Void)?

    init(tabID: UUID) {
        self.tabID = tabID
        super.init(frame: .zero)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError("init(coder:) wurde nicht implementiert") }

    override var mouseDownCanMoveWindow: Bool { false }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        if window != nil { TabFileDragRouting.shared.register(self) }
    }

    override func mouseDown(with event: NSEvent) {
        diagnose("mouseDown")
        press = (event.locationInWindow, url)
    }

    override func mouseDragged(with event: NSEvent) {
        diagnose("mouseDragged")
        guard let press,
              hypot(event.locationInWindow.x - press.point.x,
                    event.locationInWindow.y - press.point.y) >= 4 else { return }
        self.press = nil
        onDragStart?()
        // Die Tableiste akzeptiert nur den Tab-Typ. Finder und andere
        // Dateiziele erhalten weiterhin die URL des gespeicherten Dokuments.
        let payload = NSPasteboardItem()
        drag = TabDragSession.shared.begin(tabID: tabID, in: window)
        if let drag {
            payload.setString(drag.token.uuidString, forType: TabFileDrag.pasteboardType)
        }
        if let url = press.url { payload.setString(url.absoluteString, forType: .fileURL) }
        exportsFile = press.url != nil
        let item = NSDraggingItem(pasteboardWriter: payload)
        let point = convert(event.locationInWindow, from: nil)
        let icon = NSImage(systemSymbolName: "doc.text", accessibilityDescription: nil)
        item.setDraggingFrame(NSRect(x: point.x - 12, y: point.y - 12, width: 24, height: 24),
                              contents: icon)
        beginDraggingSession(with: [item], event: event, source: self)
        diagnose("session started")
    }

    override func mouseUp(with event: NSEvent) {
        diagnose("mouseUp")
        guard press != nil else { return }
        press = nil
        if bounds.contains(convert(event.locationInWindow, from: nil)) {
            onClick?(event.modifierFlags)
        }
    }

    func draggingSession(_ session: NSDraggingSession,
                         sourceOperationMaskFor context: NSDraggingContext) -> NSDragOperation {
        if context == .withinApplication, drag != nil { return exportsFile ? [.move, .copy] : .move }
        return exportsFile ? .copy : []
    }

    func draggingSession(_ session: NSDraggingSession, endedAt screenPoint: NSPoint,
                         operation: NSDragOperation) {
        TabDragSession.shared.end(drag)
        drag = nil
    }

    private func diagnose(_ event: String) {
        guard AppDefaults.launch.requestedSelfTest == "tabfiledrag" else { return }
        FileHandle.standardError.write(Data("TABDRAG \(event)\n".utf8))
    }
}

/// AppKit trifft in der SwiftUI-Leiste den darunterliegenden Button auch
/// über einer nativen Overlay-View. Ein gemeinsamer Monitor übernimmt daher
/// nur Mausfolgen im sichtbaren Auswahlbereich; Schließen und leere Flächen bleiben
/// beim normalen Routing. Weitere Drag-Ereignisse gehören sofort wieder AppKit.
@MainActor
private final class TabFileDragRouting {
    static let shared = TabFileDragRouting()
    private let surfaces = NSHashTable<TabFileDragView>.weakObjects()
    private weak var pressed: TabFileDragView?
    private var monitor: Any?

    private init() {
        monitor = NSEvent.addLocalMonitorForEvents(matching: [.leftMouseDown, .leftMouseDragged, .leftMouseUp]) {
            [weak self] event in
            MainActor.assumeIsolated {
                guard let self else { return event }
                return self.route(event)
            }
        }
    }

    func register(_ view: TabFileDragView) {
        surfaces.add(view)
        view.onDragStart = { [weak self] in self?.pressed = nil }
    }

    private func route(_ event: NSEvent) -> NSEvent? {
        switch event.type {
        case .leftMouseDown:
            pressed = surfaces.allObjects.first { view in
                guard view.window === event.window, !view.isHiddenOrHasHiddenAncestor else { return false }
                let point = view.convert(event.locationInWindow, from: nil)
                // Seit macOS 14 kann visibleRect über die eigenen bounds
                // reichen. Sonst fängt ein Tab auch Klicks auf andere Tabs ab.
                return view.bounds.contains(point) && view.visibleRect.contains(point)
            }
            guard let view = pressed else { return event }
            event.window?.makeKeyAndOrderFront(nil)
            view.mouseDown(with: event)
            return nil
        case .leftMouseDragged:
            guard let view = pressed else { return event }
            view.mouseDragged(with: event)
            return nil
        case .leftMouseUp:
            guard let view = pressed else { return event }
            pressed = nil
            view.mouseUp(with: event)
            return nil
        default: return event
        }
    }
}
