import AppKit
import FastraControlProtocol
import SwiftUI

@MainActor
final class CommitReviewPlayer: ObservableObject {
    struct Preview: Sendable {
        let request: FileDiffRequest
        let document: FileDiffDocument
        let focus: DiffReviewFocus?
    }

    let package: CommitReviewPackage
    @Published private(set) var finding: Int? = 0
    @Published private(set) var change: Int
    @Published private(set) var preview: Preview?
    @Published private(set) var busy = true
    @Published private(set) var message: String?
    private var task: Task<Void, Never>?
    private var firstVisible: ((Result<Void, ControlFailure>) -> Void)?

    init(package: CommitReviewPackage,
         firstVisible: @escaping (Result<Void, ControlFailure>) -> Void) {
        self.package = package
        self.firstVisible = firstVisible
        change = package.pairs[package.manifest.findings[0].file].change
    }

    func start() { showFinding(0) }

    func showFinding(_ index: Int) {
        guard package.manifest.findings.indices.contains(index) else { return }
        let next = package.manifest.findings[index]
        render(change: package.pairs[next.file].change, finding: index)
    }

    func browse(_ index: Int) {
        guard package.changes.indices.contains(index), !busy else { return }
        if let target = package.manifest.findings.firstIndex(where: { package.pairs[$0.file].change == index }) {
            showFinding(target)
        } else {
            render(change: index, finding: nil)
        }
    }

    func close() {
        firstVisible = nil
        task?.cancel()
        task = nil
    }

    func report(_ failure: ControlFailure?) {
        close()
        busy = false
        message = Self.message(for: failure)
    }

    func confirmed(_ id: UUID, visible: Bool) {
        guard preview?.focus?.id == id else { return }
        busy = false
        let reply = firstVisible
        firstVisible = nil
        if visible {
            reply?(.success(()))
        } else {
            message = Self.message(for: .interrupted)
            reply?(.failure(.interrupted))
        }
    }

    private func render(change nextChange: Int, finding nextFinding: Int?) {
        task?.cancel()
        finding = nextFinding
        change = nextChange
        busy = true
        message = nil
        preview = nil
        let package = self.package
        task = Task { [weak self] in
            let worker = Task.detached(priority: .userInitiated) {
                try await Self.prepare(package, change: nextChange, finding: nextFinding)
            }
            do {
                let built = try await withTaskCancellationHandler {
                    try await worker.value
                } onCancel: { worker.cancel() }
                guard !Task.isCancelled, let self else { return }
                self.preview = built
                if built.focus == nil { self.busy = false }
            } catch {
                guard !Task.isCancelled, let self else { return }
                let failure = error as? ControlFailure ?? .reviewSource
                self.busy = false
                self.message = Self.message(for: failure)
                let reply = self.firstVisible
                self.firstVisible = nil
                reply?(.failure(failure))
            }
        }
    }

    nonisolated static func prepare(_ package: CommitReviewPackage, change index: Int,
                                    finding findingIndex: Int?) async throws -> Preview {
        let pair = try await package.texts(for: index)
        let maps = try pair.map { try FileDiffLineMap($0, isCancelled: { Task.isCancelled }) }
        guard maps.allSatisfy({ $0.lines.count <= 8192 }) else { throw ControlFailure.reviewLimit }
        let change = package.changes[index]
        let request = FileDiffRequest(
            left: .text(pair[0], name: change.old?.name ?? L10n.string("Leere Ausgangsfassung")),
            right: .text(pair[1], name: change.new?.name ?? L10n.string("Gelöschte Datei")),
            options: FileDiffOptions())
        let document: FileDiffDocument
        do {
            document = try TextWorkflowDiff.build(before: pair[0], after: pair[1],
                                                  isCancelled: { Task.isCancelled }).document
        } catch TextWorkflowError.sizeLimit {
            throw ControlFailure.reviewLimit
        }
        guard let result = document.result, document.limitation == nil else { throw ControlFailure.reviewLimit }
        let focus: DiffReviewFocus?
        if let findingIndex {
            let item = package.manifest.findings[findingIndex]
            focus = try project(item.selection, before: item.side == .old, map: maps[item.side.index],
                                rows: result.rows)
        } else { focus = nil }
        return Preview(request: request, document: document, focus: focus)
    }

    nonisolated static func project(_ selection: ControlSelection, before: Bool,
                                    map: FileDiffLineMap, rows: [FileDiff.Row]) throws -> DiffReviewFocus {
        let target = selection.range
        var ranges: [String: NSRange] = [:]
        var first: String?
        for row in rows {
            guard let number = before ? row.beforeLine : row.afterLine,
                  map.lines.indices.contains(number - 1) else { continue }
            let line = map.lines[number - 1]
            let fragment = NSIntersectionRange(target, line.fullRange)
            guard fragment.length > 0 else { continue }
            let exact = before ? row.before : row.after
            guard exact?.utf16.starts(with: map.content(at: number - 1).utf16) == true else {
                throw ControlFailure.reviewSource
            }
            let painted = NSIntersectionRange(target, line.contentRange)
            let id = "row-\(row.id)"
            ranges[id] = painted.length == 0 ? NSRange(location: line.contentRange.length, length: 0)
                : NSRange(location: painted.location - line.contentRange.location, length: painted.length)
            if first == nil { first = id }
        }
        guard let first else { throw ControlFailure.invalidRange }
        return DiffReviewFocus(id: UUID(), before: before, firstRow: first, ranges: ranges)
    }

    static func message(for failure: ControlFailure?) -> String {
        switch failure?.code {
        case "reviewRepository": return L10n.string("Das lokale Git-Repository stimmt nicht mit dem Review-Paket überein.")
        case "reviewParent": return L10n.string("Der gewählte Ausgangs-Commit ist kein Parent des geprüften Commits.")
        case "reviewSource": return L10n.string("Eine geprüfte Git-Dateifassung fehlt oder ist kein unterstützter UTF-8-Text.")
        case "reviewLimit": return L10n.string("Das Review überschreitet eine Ladegrenze. Hilfe → Commit-Review nennt die Grenzen.")
        case "stale": return L10n.string("Eine Git-Dateifassung stimmt nicht mit der gespeicherten Prüfsumme überein.")
        case "invalidRange": return L10n.string("Eine Markierung liegt außerhalb des Texts oder teilt ein Zeichen.")
        case "expired": return L10n.string("Das Commit-Review hat seine Zeitgrenze überschritten.")
        case "capacity": return L10n.string("Zu viele Steuerungsaufträge oder Quellen. Bitte später erneut versuchen.")
        case nil, "interrupted": return L10n.string("Commit-Review abgebrochen.")
        default: return L10n.string("Das Commit-Review-Paket hat ein ungültiges Format.")
        }
    }

    static func openPackage() {
        let panel = NSOpenPanel()
        panel.directoryURL = CommandTargeting.targetWorkspace().flatMap(CodeExplanationOrigin.init)?.root
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = false
        panel.title = L10n.string("Commit-Review öffnen…")
        panel.begin { response in
            guard response == .OK, let url = panel.url else { return }
            MainActor.assumeIsolated {
                do {
                    _ = try LocalControlController.shared.execute(
                        ControlRequest(operation: "commitReview", path: url.path))
                } catch {
                    let alert = NSAlert()
                    alert.messageText = Self.message(for: error as? ControlFailure)
                    alert.runModal()
                }
            }
        }
    }
}

struct CommitReviewView: View {
    @ObservedObject var player: CommitReviewPlayer
    private var manifest: CommitReviewManifest { player.package.manifest }

    var body: some View {
        VStack(spacing: 0) {
            VStack(alignment: .leading, spacing: 8) {
                Text("Schreibgeschütztes Commit-Review").fastraFont(.headline)
                HStack(spacing: 6) {
                    if let parent = manifest.parentOID {
                        Text(verbatim: String(parent.prefix(12))).help(parent)
                    } else { Text("Leerer Baum") }
                    Image(systemName: "arrow.right").accessibilityHidden(true)
                    Text(verbatim: String(manifest.commitOID.prefix(12))).help(manifest.commitOID)
                    Spacer(minLength: 12)
                    Picker("Datei", selection: Binding(get: { player.change }, set: player.browse)) {
                        ForEach(player.package.changes.indices, id: \.self) { index in
                            Text(verbatim: player.package.changes[index].name).tag(index)
                        }
                    }.frame(maxWidth: 350).disabled(player.busy)
                }.fastraFont(.small)
                HStack(spacing: 8) {
                    Button("Zurück") { player.showFinding((player.finding ?? 1) - 1) }
                        .disabled(player.busy || player.finding == 0)
                    Picker("Befund", selection: Binding(
                        get: { player.finding ?? -1 }, set: player.showFinding)) {
                        if player.finding == nil { Text("Dateiübersicht").tag(-1) }
                        ForEach(manifest.findings.indices, id: \.self) { index in
                            Text(verbatim: "\(index + 1). \(manifest.findings[index].title)").tag(index)
                        }
                    }.disabled(player.busy)
                    Button("Weiter") { player.showFinding((player.finding ?? -1) + 1) }
                        .disabled(player.busy || player.finding == manifest.findings.count - 1)
                }
                if let index = player.finding {
                    let item = manifest.findings[index]
                    let location = manifest.files[item.file].source(item.side)
                    Text(verbatim: "\(location?.path ?? "") · " + (item.side == .old ? L10n.string("Vorher") : L10n.string("Nachher")))
                        .fastraFont(.small).foregroundStyle(.secondary)
                    ViewThatFits(in: .vertical) {
                        Text(verbatim: item.text).fixedSize(horizontal: false, vertical: true)
                        ScrollView { Text(verbatim: item.text).frame(maxWidth: .infinity, alignment: .leading) }
                    }.frame(maxHeight: 100).fastraFont(.small)
                }
            }.padding(.horizontal, 12).padding(.vertical, 10)
            Divider()
            if let message = player.message {
                Text(verbatim: message).padding().frame(maxWidth: .infinity, maxHeight: .infinity)
            } else if let preview = player.preview {
                FileDiffView(request: preview.request, document: preview.document, allowsExport: false,
                             reviewMode: true, reviewFocus: preview.focus, onReviewVisible: player.confirmed)
            } else {
                ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }.background(Theme.surfaceRaised)
    }
}
