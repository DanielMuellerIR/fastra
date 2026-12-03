import AppKit
import SwiftUI
import FastraControlProtocol

struct ReviewedProjectFile: Hashable, Sendable {
    let root: URL
    let generation: UInt64
    let url: URL
    let snapshot: FileSnapshot
    let baselineSHA256: String
    let baselineIdentity: FileIdentity?
    var reviewID: UUID? = nil

    static let maximumDisplayBytes = 32 * 1024 * 1024

    @MainActor func jump(to line: Int, from requestID: UUID, in workspace: Workspace) async -> String? {
        let context = GitActionContext(root: root, projectGeneration: generation)
        let stale = L10n.string("Die geprüfte Datei hat sich geändert. Prüfe die externen Änderungen erneut.")
        guard context.isCurrent(in: workspace) else { return stale }
        let reading = Task.detached(priority: .userInitiated) {
            let (path, file) = try ProjectTextFile.read(url, inside: root, limit: ExternalChangesReview.maximumFileBytes)
            guard path == url, file.diskSnapshot == snapshot else { throw ControlFailure.stale }
            let lines = try FileDiffLineMap(file.content, isCancelled: { Task.isCancelled }).lines
            guard lines.indices.contains(line - 1) else { throw ControlFailure.stale }
            return (file.content, lines[line - 1].contentRange)
        }
        let result = await withTaskCancellationHandler(operation: { await reading.result }, onCancel: { reading.cancel() })
        guard !Task.isCancelled, workspace.activeTab?.fileDiffRequest?.id == requestID else { return nil }
        guard case .success(let (text, selection)) = result else { return stale }
        let opened = await ProjectTextFile.jump(in: workspace, to: url, snapshot: snapshot, text: text,
                                                selection: selection) { [weak workspace] in
            guard let workspace else { return false }
            return !Task.isCancelled && context.isCurrent(in: workspace)
                && workspace.tabs.contains { $0.fileDiffRequest?.id == requestID }
        }
        return opened ? nil : L10n.string("Der Editor zeigt einen anderen Dateistand. Der Sprung wurde verworfen.")
    }
}

@MainActor
final class ExternalChangesReview: ObservableObject {
    static let maximumFiles = 8
    static let maximumMarkedBlocks = 2
    nonisolated static let maximumFileBytes: UInt64 = 4 * 1024 * 1024

    struct Source: Identifiable, Sendable {
        let url: URL
        let text: String
        let snapshot: FileSnapshot
        var id: URL { url }
    }

    @Published private(set) var baseline: [Source] = []
    @Published private(set) var changed: [URL: Source] = [:]
    @Published private(set) var status = ""
    @Published private(set) var busy = false
    @Published private(set) var markedBlocks: [GitBlock] = []
    private var reviewID = UUID()

    struct GitBlock: Equatable {
        let requestID: UUID
        let file: ReviewedProjectFile
        let before: String
        let after: String
        let hunk: ExternalGitHunk
        let number: Int

        func matches(_ other: GitBlock) -> Bool {
            file == other.file && hunk == other.hunk
        }

        func input(hunks: [ExternalGitHunk]) -> ExternalGitIndex.Input {
            .init(file: file, before: Data(before.utf8), after: Data(after.utf8), hunks: hunks)
        }
    }
    private weak var workspace: Workspace?
    private var context: GitActionContext?
    private var operation: Task<Void, Never>?

    init(workspace: Workspace) { self.workspace = workspace }

    func prepare(root: URL, generation: UInt64) {
        let next = GitActionContext(root: root, projectGeneration: generation)
        guard context != next else { return }
        cancel()
        resetGitSelection()
        context = next
        baseline = []
        changed = [:]
        status = ""
    }

    func chooseFiles() {
        guard let context, workspace.map(context.isCurrent) == true else { return }
        let panel = NSOpenPanel()
        panel.directoryURL = context.root
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = true
        panel.title = L10n.string("Dateien für den Ausgangsstand wählen")
        panel.begin { [weak self] response in
            guard response == .OK, let self else { return }
            MainActor.assumeIsolated {
                self.capture(panel.urls, context: context)
            }
        }
    }

    private func capture(_ urls: [URL], context: GitActionContext) {
        guard self.context == context, workspace.map(context.isCurrent) == true else {
            status = L10n.string("Das Projekt wurde gewechselt. Erfasse einen neuen Ausgangsstand.")
            return
        }
        guard (1...Self.maximumFiles).contains(urls.count) else {
            status = L10n.string("Wähle eine bis acht Projektdateien.")
            return
        }
        resetGitSelection()
        run(urls, context: context) { sources in
            self.baseline = sources
            self.changed = [:]
            self.status = L10n.format("Ausgangsstand für %d Dateien erfasst.", sources.count)
        }
    }

    func compare() {
        guard let context, !baseline.isEmpty, workspace.map(context.isCurrent) == true else {
            status = L10n.string("Das Projekt wurde gewechselt. Erfasse einen neuen Ausgangsstand.")
            return
        }
        resetGitSelection()
        changed = [:]
        run(baseline.map(\.url), context: context) { current in
            guard self.baseline.map(\.url) == current.map(\.url) else {
                self.status = L10n.string("Die Dateipfade haben sich geändert. Erfasse einen neuen Ausgangsstand.")
                return
            }
            self.changed = Dictionary(uniqueKeysWithValues: zip(self.baseline, current).compactMap { before, after in
                before.snapshot.sha256 == after.snapshot.sha256 ? nil : (before.url, after)
            })
            self.status = L10n.format("%d von %d Dateien seit dem Ausgangsstand geändert.",
                                      self.changed.count, current.count)
        }
    }

    private func run(_ urls: [URL], context: GitActionContext, receive: @escaping ([Source]) -> Void) {
        cancel()
        busy = true
        status = L10n.string("Projektdateien werden geprüft…")
        let root = context.root
        operation = Task { [weak self] in
            let worker = Task.detached(priority: .userInitiated) { try Self.readAll(urls, root: root) }
            let result = await withTaskCancellationHandler(operation: { await worker.result },
                                                           onCancel: { worker.cancel() })
            guard !Task.isCancelled, let self else { return }
            self.operation = nil
            self.busy = false
            guard self.workspace.map(context.isCurrent) == true else {
                self.status = L10n.string("Das Projekt wurde gewechselt. Erfasse einen neuen Ausgangsstand.")
                return
            }
            switch result {
            case .success(let sources): receive(sources)
            case .failure(let error) where (error as? ControlFailure) == .stale:
                self.status = L10n.string("Dateien wurden während der Prüfung geändert. Starte die Prüfung erneut.")
            case .failure:
                self.status = L10n.string("Wähle lesbare Textdateien im Projekt mit höchstens 4 MiB je Datei.")
            }
        }
    }

    nonisolated private static func readAll(_ urls: [URL], root: URL) throws -> [Source] {
        let sources = try urls.map { url in
            try Task.checkCancellation()
            let (path, loaded) = try ProjectTextFile.read(url, inside: root, limit: maximumFileBytes)
            guard loaded.displayMode == .text, let snapshot = loaded.diskSnapshot,
                  loaded.fileSize <= maximumFileBytes else { throw ControlFailure.source }
            return Source(url: path, text: loaded.content, snapshot: snapshot)
        }
        guard Set(sources.map(\.url)).count == sources.count else { throw ControlFailure.invalidRequest }
        for source in sources {
            try Task.checkCancellation()
            let (path, current) = try ProjectTextFile.read(source.url, inside: root, limit: maximumFileBytes)
            guard path == source.url, current.diskSnapshot == source.snapshot else { throw ControlFailure.stale }
        }
        return sources
    }

    func request(for source: Source) -> FileDiffRequest? {
        guard let context, workspace.map(context.isCurrent) == true, let after = changed[source.url] else { return nil }
        return FileDiffRequest(
            left: .text(source.text, name: L10n.format("Ausgangsstand: %@", source.url.lastPathComponent), path: source.url.path),
            right: .text(after.text, name: L10n.format("Geprüfter Stand: %@", after.url.lastPathComponent), path: after.url.path),
            options: FileDiffOptions(),
            reviewedFile: ReviewedProjectFile(root: context.root, generation: context.projectGeneration,
                                              url: after.url, snapshot: after.snapshot,
                                              baselineSHA256: source.snapshot.sha256,
                                              baselineIdentity: source.snapshot.identity, reviewID: reviewID))
    }

    private func resetGitSelection() {
        reviewID = UUID()
        markedBlocks = []
    }

    func isCurrent(_ file: ReviewedProjectFile) -> Bool {
        guard let context else { return false }
        return file.reviewID == reviewID && workspace.map(context.isCurrent) == true
    }

    func mark(_ block: GitBlock) {
        guard isCurrent(block.file) else { return }
        if let index = markedBlocks.firstIndex(where: { $0.matches(block) }) {
            markedBlocks.remove(at: index)
        } else if markedBlocks.count < Self.maximumMarkedBlocks {
            markedBlocks.append(block)
        }
    }

    func canStageJointly(with block: GitBlock) -> Bool {
        !markedBlocks.isEmpty
            && !markedBlocks.contains(where: { $0.matches(block) })
            && Set((markedBlocks + [block]).map(\.file.url)).count <= ExternalGitIndex.maximumFiles
    }

    func stageLaunch(for block: GitBlock, includeMarked: Bool) -> ExternalGitStageLaunch? {
        guard isCurrent(block.file), let workspace else { return nil }
        guard !includeMarked || canStageJointly(with: block) else { return nil }
        let blocks = includeMarked ? markedBlocks + [block] : [block]
        var inputs: [ExternalGitIndex.Input] = []
        for selected in blocks {
            guard isCurrent(selected.file) else { return nil }
            if inputs.contains(where: { $0.file.url == selected.file.url }) { continue }
            let group = blocks.filter { $0.file.url == selected.file.url }
            guard group.allSatisfy({ $0.file == selected.file }) else { return nil }
            inputs.append(selected.input(hunks: group.map(\.hunk)))
        }
        let file = block.file
        let requestID = block.requestID
        return ExternalGitStageLaunch(
            inputs: inputs, coordinator: workspace.gitOperationsCoordinator,
            isCurrent: { [weak self, weak workspace] in
                self?.isCurrent(file) == true && workspace?.activeTab?.fileDiffRequest?.id == requestID
            },
            refresh: { [weak workspace] in workspace?.refreshGitStatus() }
        )
    }

    func relativePath(_ url: URL) -> String {
        url.pathComponents.dropFirst(context?.root.pathComponents.count ?? 0).joined(separator: "/")
    }

    func cancel() {
        operation?.cancel()
        operation = nil
        if busy { status = L10n.string("Prüfung abgebrochen.") }
        busy = false
    }
}

struct ExternalChangesReviewView: View {
    @ObservedObject var review: ExternalChangesReview
    let openComparison: (FileDiffRequest) -> Void
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Externe Änderungen prüfen").fastraFont(.headline)
            Text("Erfasse bis zu acht gespeicherte Textdateien vor der Änderung. Prüfe danach dieselben Dateien erneut.")
                .fastraFont(.small)
            if !review.baseline.isEmpty {
                List(review.baseline) { file in
                    HStack {
                        Text(verbatim: review.relativePath(file.url)).lineLimit(1).truncationMode(.middle)
                        Spacer()
                        if let request = review.request(for: file) {
                            Button("Diff öffnen") { dismiss(); openComparison(request) }
                                .help(file.url.path)
                        }
                    }
                }
                .frame(minHeight: 140)
            }
            if !review.status.isEmpty { Text(verbatim: review.status).fastraFont(.small) }
            HStack {
                Button("Dateien wählen…", action: review.chooseFiles).disabled(review.busy)
                Button("Änderungen prüfen", action: review.compare).disabled(review.busy || review.baseline.isEmpty)
                Spacer()
                if review.busy {
                    Button("Abbrechen", action: review.cancel)
                } else {
                    Button("Schließen") { dismiss() }.keyboardShortcut(.cancelAction)
                }
            }
        }
        .padding(18)
        .frame(minWidth: 560)
        .onDisappear { review.cancel() }
    }
}
