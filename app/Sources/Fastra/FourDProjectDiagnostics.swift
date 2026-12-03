import AppKit
import SwiftUI

struct FourDProjectBasis: Equatable, Sendable {
    static let sourceLimit = 2_000
    static let perFileLimit: UInt64 = 1024 * 1024
    static let totalByteLimit: UInt64 = 64 * 1024 * 1024

    let root: URL
    let files: [URL: FileSnapshot]
    let sources: Set<URL>

    enum Failure: LocalizedError {
        case noProject, noTool, noSources, incomplete(Int, Int), stale, unreadable, unsupported, limit

        var errorDescription: String? {
            switch self {
            case .noProject:
                return L10n.string("Öffne den Ordner eines gespeicherten 4D-Projekts.")
            case .noTool:
                return L10n.string("Wähle zuerst ein installiertes tool4d in den 4D-Einstellungen.")
            case .noSources:
                return L10n.string("Das 4D-Projekt enthält keine gespeicherten Methoden oder Abfragen.")
            case .incomplete(let received, let expected):
                return L10n.format("tool4d lieferte %ld von %ld erwarteten Quellberichten. Das Projekt wurde nicht vollständig geprüft.", received, expected)
            case .stale:
                return L10n.string("Der gespeicherte 4D-Projektstand wurde während der Prüfung geändert. Starte die Prüfung erneut.")
            case .unreadable:
                return L10n.string("Ein Quellstand des 4D-Projekts konnte nicht gelesen werden.")
            case .unsupported:
                return L10n.string("Für die Projektprüfung müssen Methoden und Komponenten lokal ohne symbolische Links vorliegen.")
            case .limit:
                return L10n.string("Projektprüfung begrenzt auf 2.000 Quellen, 4.000 Eingabedateien, 1 MiB pro Datei, 64 MiB Prüfbasis und 200 Befunde.")
            }
        }
    }

    static func read(root: URL) throws -> Self {
        guard let project = Tool4DProjectLocator.projectFile(in: root) else { throw Failure.noProject }
        let projectFolder = project.deletingLastPathComponent()
        let fm = FileManager.default
        let keys: [URLResourceKey] = [.isDirectoryKey, .isRegularFileKey, .isSymbolicLinkKey]
        var files: [URL: FileSnapshot] = [:]
        var sources: Set<URL> = []
        var bytes: UInt64 = 0
        var entries = 0

        func capture(_ url: URL, source: Bool) throws {
            guard let url = projectPath(url, root: root) else { throw Failure.unreadable }
            if source && sources.count >= sourceLimit || files.count >= 4_000 { throw Failure.limit }
            let limit = min(perFileLimit, totalByteLimit - bytes)
            let snapshot: FileSnapshot
            do { snapshot = try ProjectTextFile.snapshot(url, inside: root, limit: limit) }
            catch FileSnapshotReadError.tooLarge { throw Failure.limit }
            files[url] = snapshot
            bytes += UInt64(snapshot.byteCount)
            if source { sources.insert(url) }
        }

        func scan(_ folder: URL, hostSources: Bool) throws {
            guard fm.fileExists(atPath: folder.path) || hostSources else { return }
            let type = try folder.resourceValues(forKeys: [.isDirectoryKey, .isSymbolicLinkKey])
            guard type.isDirectory == true, type.isSymbolicLink != true else { throw Failure.unsupported }
            var directoryFailure: Error?
            guard let stream = fm.enumerator(at: folder, includingPropertiesForKeys: keys, options: [.skipsHiddenFiles],
                                             errorHandler: { _, error in directoryFailure = error; return false }) else {
                throw Failure.unreadable
            }
            for case let child as URL in stream {
                try Task.checkCancellation()
                entries += 1
                guard entries <= 12_000, stream.level <= 32 else { throw Failure.limit }
                let values = try child.resourceValues(forKeys: Set(keys))
                if values.isSymbolicLink == true { throw Failure.unsupported }
                if values.isDirectory == true {
                    if !hostSources && ["Data", "Resources", "Trash"].contains(child.lastPathComponent) {
                        stream.skipDescendants()
                    }
                    continue
                }
                let ext = child.pathExtension.lowercased()
                let source = ext == "4dm" || ext == "4qs"
                if values.isRegularFile == true &&
                    (source || ["4dproject", "4dcatalog", "4dform", "4dsettings", "json", "xml"].contains(ext)) {
                    try capture(child.standardizedFileURL, source: hostSources && source)
                }
            }
            if let directoryFailure { throw directoryFailure }
        }

        try capture(project.standardizedFileURL, source: false)
        try scan(projectFolder.appendingPathComponent("Sources", isDirectory: true), hostSources: true)
        try scan(projectFolder.appendingPathComponent("DerivedData", isDirectory: true), hostSources: false)
        try scan(root.appendingPathComponent("Components", isDirectory: true), hostSources: false)
        guard !sources.isEmpty else { throw Failure.noSources }
        return Self(root: root, files: files, sources: sources)
    }

    private static func projectPath(_ url: URL, root: URL) -> URL? {
        guard url.isFileURL, (url.host ?? "").isEmpty || url.host == "localhost",
              !url.pathComponents.contains(where: { $0 == "." || $0 == ".." }) else { return nil }
        let parent = root.standardizedFileURL.pathComponents
        let path = url.standardizedFileURL.pathComponents
        guard path.count > parent.count, path.starts(with: parent) else { return nil }
        // Foundation-Listings können /private/tmp als /tmp ausgeben. Den relativen
        // Namen am kanonischen Projekt verankern, ohne Links im Projekt aufzulösen.
        return path.dropFirst(parent.count).reduce(root) { $0.appendingPathComponent($1, isDirectory: false) }
    }

    func bind(_ reports: [Tool4DWorkspaceReport]) throws -> [Tool4DWorkspaceReport] {
        let bound = reports.compactMap { report in
            Self.projectPath(report.url, root: root).map { Tool4DWorkspaceReport(url: $0, diagnostics: report.diagnostics) }
        }
        let paths = bound.map(\.url)
        guard bound.count == reports.count, Set(paths) == sources, paths.count == sources.count else {
            throw Failure.incomplete(Set(paths).intersection(sources).count, sources.count)
        }
        return bound.filter { !$0.diagnostics.isEmpty }.sorted { $0.url.path < $1.url.path }
    }
}

@MainActor
final class FourDProjectDiagnosticsSession: ObservableObject, Identifiable {
    @Published private(set) var status = ""
    @Published private(set) var busy = false
    @Published private(set) var findings: [Tool4DWorkspaceReport] = []
    private weak var workspace: Workspace?
    private let context: GitActionContext
    private let selectedMethod: URL?
    private var basis: FourDProjectBasis?
    private var task: Task<Void, Never>?
    private var validation: Tool4DLSPValidation?
    private var generation = 0

    init(workspace: Workspace, root: URL) {
        selectedMethod = workspace.activeTab?.url?.canonicalFileURL
        self.workspace = workspace
        context = GitActionContext(root: root, projectGeneration: workspace.projectGeneration)
    }

    private func isCurrent(generation: Int) -> Bool {
        guard let workspace else { return false }
        return generation == self.generation && workspace.fourDProjectDiagnosticsSession === self
            && context.isCurrent(in: workspace)
    }

    func relativePath(_ url: URL) -> String {
        url.pathComponents.dropFirst(context.root.pathComponents.count).joined(separator: "/")
    }

    func run() {
        cancel()
        busy = true
        status = L10n.string("Gespeicherte Quellen des 4D-Projekts werden geprüft…")
        let currentGeneration = generation
        let root = context.root
        task = Task { [weak self] in
            guard let self else { return }
            do {
                let (basis, anchor, text, executable) = try await Self.prepare(root: root, selected: self.selectedMethod)
                try Task.checkCancellation()
                guard self.isCurrent(generation: currentGeneration) else { throw FourDProjectBasis.Failure.stale }
                let validation = Tool4DLSPValidation()
                self.validation = validation
                let reports = try await withCheckedThrowingContinuation { continuation in
                    validation.projectDiagnostics(executable: executable, workspaceRoot: root, documentURL: anchor, text: text) {
                        continuation.resume(with: $0)
                    }
                }
                try Task.checkCancellation()
                guard self.isCurrent(generation: currentGeneration) else { throw FourDProjectBasis.Failure.stale }
                self.validation = nil
                let verified = try await Self.verify(basis, reports: reports)
                try Task.checkCancellation()
                guard self.isCurrent(generation: currentGeneration) else { throw FourDProjectBasis.Failure.stale }
                self.basis = basis
                self.findings = verified
                let count = verified.reduce(0) { $0 + $1.diagnostics.count }
                self.status = L10n.format("Gespeicherte Quellen geprüft: %ld · Befunde: %ld", basis.sources.count, count)
            } catch {
                guard self.generation == currentGeneration else { return }
                self.status = error.localizedDescription
            }
            guard self.generation == currentGeneration else { return }
            self.busy = false
            self.task = nil
        }
    }

    private nonisolated static func prepare(root: URL, selected: URL?) async throws -> (FourDProjectBasis, URL, String, URL) {
        try await performProjectRead {
            guard let tool = Tool4DAssist.installedTool() else { throw FourDProjectBasis.Failure.noTool }
            let basis = try FourDProjectBasis.read(root: root)
            let first = basis.sources.min(by: { $0.path < $1.path })
            guard let anchor = selected.flatMap({ basis.sources.contains($0) ? $0 : nil }) ?? first else {
                throw FourDProjectBasis.Failure.noSources
            }
            let (_, source) = try ProjectTextFile.read(anchor, inside: root, limit: FourDProjectBasis.perFileLimit)
            guard source.diskSnapshot == basis.files[anchor], source.encoding == .utf8 else { throw FourDProjectBasis.Failure.unreadable }
            return (basis, anchor, source.content, tool.executableURL)
        }
    }

    private nonisolated static func verify(_ basis: FourDProjectBasis, reports: [Tool4DWorkspaceReport]) async throws -> [Tool4DWorkspaceReport] {
        try await performProjectRead {
            guard try FourDProjectBasis.read(root: basis.root) == basis else { throw FourDProjectBasis.Failure.stale }
            return try basis.bind(reports)
        }
    }

    private nonisolated static func performProjectRead<T: Sendable>(
        _ body: @escaping @Sendable () throws -> T
    ) async throws -> T {
        let worker = Task.detached(priority: .userInitiated, operation: body)
        return try await withTaskCancellationHandler {
            try await worker.value
        } onCancel: {
            worker.cancel()
        }
    }

    func cancel() {
        generation += 1
        task?.cancel()
        task = nil
        validation?.cancel()
        validation = nil
        busy = false
        basis = nil
        findings = []
    }

    func stop() {
        cancel()
        status = L10n.string("Projektprüfung abgebrochen.")
    }

    func jump(to report: Tool4DWorkspaceReport, finding: Tool4DDiagnostic) {
        let url = report.url
        guard !busy, let basis, let expected = basis.files[url], let workspace else { return }
        busy = true
        let currentGeneration = generation
        task = Task { [weak self] in
            guard let self else { return }
            let loaded = try? await Self.performProjectRead { () -> (String, NSRange)? in
                guard let (_, file) = try? ProjectTextFile.read(url, inside: basis.root, limit: FourDProjectBasis.perFileLimit),
                      file.diskSnapshot == expected,
                      let map = try? FileDiffLineMap(file.content), map.lines.indices.contains(finding.line - 1) else { return nil }
                let line = map.lines[finding.line - 1].contentRange
                guard finding.column > 0, finding.column - 1 <= line.length else { return nil }
                let location = line.location + finding.column - 1
                let text = file.content as NSString
                if location < text.length, (0xDC00...0xDFFF).contains(text.character(at: location)) {
                    return nil
                }
                return (file.content, NSRange(location: location, length: 0))
            }
            guard self.isCurrent(generation: currentGeneration) else { return }
            if let (text, selection) = loaded, await ProjectTextFile.jump(in: workspace, to: url, snapshot: expected,
                    text: text, selection: selection, current: { self.isCurrent(generation: currentGeneration) }) {
                workspace.fourDProjectDiagnosticsSession = nil
            } else {
                self.status = L10n.string("Die Methode oder die Befundposition weicht vom geprüften Stand ab. Prüfe das Projekt erneut.")
            }
            self.busy = false
            self.task = nil
        }
    }
}

struct FourDProjectDiagnosticsSheet: View {
    @ObservedObject var session: FourDProjectDiagnosticsSession
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Gespeichertes 4D-Projekt prüfen").fastraFont(.headline)
            Text("tool4d liest die gespeicherten Quellen und lokal enthaltene Komponenten. Bis 2.000 Quellen, 1 MiB je Datei, 64 MiB Prüfbasis und 200 Befunde.")
                .fixedSize(horizontal: false, vertical: true)
            Text(session.status).textSelection(.enabled).fixedSize(horizontal: false, vertical: true)
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 8) {
                    ForEach(session.findings, id: \.url) { file in
                        VStack(alignment: .leading, spacing: 6) {
                            Text(session.relativePath(file.url)).fastraFont(.headline)
                            ForEach(Array(file.diagnostics.enumerated()), id: \.offset) { _, finding in
                                Button {
                                    session.jump(to: file, finding: finding)
                                } label: {
                                    Text("\(finding.line):\(finding.column) · \(finding.message)")
                                        .frame(maxWidth: .infinity, alignment: .leading)
                                }
                                .accessibilityLabel(L10n.format("%@, Zeile %ld, Spalte %ld: %@",
                                    file.url.lastPathComponent, finding.line, finding.column, finding.message))
                                .disabled(session.busy)
                            }
                        }
                    }
                }
            }.frame(minHeight: 160)
            HStack {
                Spacer()
                if session.busy {
                    Button("Prüfung abbrechen") { session.stop() }
                } else {
                    Button("Erneut prüfen") { session.run() }
                }
                Button("Schließen") { dismiss() }
                    .keyboardShortcut(.cancelAction)
            }
        }
        .padding(16)
        .frame(minWidth: 650, idealWidth: 800, minHeight: 430, idealHeight: 570)
        .onAppear { session.run() }
        .onDisappear { session.cancel() }
    }
}

@MainActor
extension Workspace {
    func presentFourDProjectDiagnostics() {
        guard let projectURL else { return }
        fourDProjectDiagnosticsSession = FourDProjectDiagnosticsSession(workspace: self, root: projectURL.canonicalFileURL)
    }
}
