import SwiftUI

struct ExternalGitStageLaunch: Identifiable {
    let id = UUID()
    let inputs: [ExternalGitIndex.Input]
    let coordinator: GitOperationsCoordinator
    let isCurrent: @MainActor () -> Bool
    let refresh: () -> Void
}

struct ExternalGitBlockControls: View {
    @ObservedObject var review: ExternalChangesReview
    let block: ExternalChangesReview.GitBlock?
    @Binding var launch: ExternalGitStageLaunch?

    var body: some View {
        if let block, review.isCurrent(block.file) {
            let marks = review.markedBlocks
            let isMarked = marks.contains { $0.matches(block) }
            VStack(alignment: .leading, spacing: 6) {
                HStack(spacing: 8) {
                    Button("Ausgewählten Block für Git prüfen", systemImage: "checklist") {
                        launch = review.stageLaunch(for: block, includeMarked: false)
                    }
                    Button(isMarked ? L10n.string("Vormerkung entfernen")
                           : L10n.string("Block für gemeinsame Git-Prüfung vormerken")) {
                        review.mark(block)
                    }.disabled(!isMarked && marks.count >= ExternalChangesReview.maximumMarkedBlocks)
                    if !marks.isEmpty {
                        Button(marks.count == 1 ? L10n.string("Beide Blöcke für Git prüfen")
                               : L10n.string("Drei Blöcke für Git prüfen")) {
                            launch = review.stageLaunch(for: block, includeMarked: true)
                        }.disabled(!review.canStageJointly(with: block))
                    }
                }
                if !marks.isEmpty {
                    Text(verbatim: marks.map {
                        L10n.format("%@ · Block %d vorgemerkt", review.relativePath($0.file.url), $0.number)
                    }.joined(separator: "\n"))
                        .fastraFont(.small).foregroundStyle(.secondary)
                    Text("Bis zu drei Blöcke aus höchstens drei Dateien.")
                        .fastraFont(.small).foregroundStyle(.secondary)
                }
            }
        }
    }
}

struct ExternalGitStageView: View {
    let launch: ExternalGitStageLaunch

    @Environment(\.dismiss) private var dismiss
    @State private var proposal: ExternalGitIndex.Proposal?
    @State private var undo: ExternalGitIndex.Undo?
    @State private var approved = false
    @State private var applied = false
    @State private var busy = true
    @State private var lease: GitOperationLease?
    @State private var selectedFile = 0
    @State private var visitedFiles: Set<Int> = [0]
    @State private var status = L10n.string("Index-Diff wird vorbereitet …")

    private var blockCount: Int { launch.inputs.reduce(0) { $0 + $1.hunks.count } }
    private var isMultiFile: Bool { launch.inputs.count > 1 }

    private var heading: String {
        if launch.inputs.count == 3 { return L10n.string("Git-Blöcke aus drei Dateien bereitstellen") }
        if isMultiFile { return L10n.string("Git-Blöcke aus zwei Dateien bereitstellen") }
        switch blockCount {
        case 3: return L10n.string("Drei Git-Blöcke bereitstellen")
        case 2: return L10n.string("Zwei Git-Blöcke bereitstellen")
        default: return L10n.string("Git-Block bereitstellen")
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(verbatim: heading)
                .fastraFont(.headline)
            Text(verbatim: status).fastraFont(.small)
            if let proposal {
                if isMultiFile {
                    Picker("Datei im Index-Diff", selection: $selectedFile) {
                        ForEach(proposal.files.indices, id: \.self) { index in
                            Text(verbatim: proposal.files[index].path).tag(index)
                        }
                    }
                    .pickerStyle(.segmented)
                    .onChange(of: selectedFile) { visitedFiles.insert(selectedFile) }
                } else {
                    Text(verbatim: proposal.files[0].path).fastraFont(.small).foregroundStyle(.secondary)
                }
                let file = proposal.files[selectedFile]
                FileDiffView(request: file.request, document: file.diff, allowsExport: false)
                    .id(file.path)
            } else {
                VStack {
                    if busy { ProgressView() }
                }.frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            if let proposal, !applied {
                let allFilesOpened = visitedFiles.count == proposal.files.count
                Toggle("Vollständigen Index-Diff geprüft", isOn: $approved).disabled(busy || !allFilesOpened)
                if !allFilesOpened {
                    Text("Öffne den Index-Diff für jede Datei.").fastraFont(.small)
                }
            }
            HStack {
                Spacer()
                Button("Schließen") { dismiss() }.disabled(lease != nil).keyboardShortcut(.cancelAction)
                if lease != nil {
                    Button("Abbrechen") { lease?.cancel() }
                } else if let undo {
                    Button("Bereitstellung zurücknehmen") { transact(binding: undo.binding, undoOIDs: undo.oldOIDs) }
                } else if let proposal, !applied {
                    Button {
                        transact(binding: proposal.binding, replacements: proposal.files.map(\.proposed))
                    } label: {
                        if blockCount == 3 { Text("Drei Blöcke bereitstellen") }
                        else if blockCount == 2 { Text("Beide Blöcke bereitstellen") }
                        else { Text("Block bereitstellen") }
                    }.disabled(!approved || busy).keyboardShortcut(.defaultAction)
                }
            }
        }
        .padding(14)
        .frame(minWidth: 720, idealWidth: 930, minHeight: 540, idealHeight: 650)
        .interactiveDismissDisabled(lease != nil)
        .task {
            do {
                guard launch.isCurrent() else { throw ExternalGitIndex.Failure.stale }
                let result = try await ExternalGitIndex.prepare(launch.inputs)
                guard launch.isCurrent() else { throw ExternalGitIndex.Failure.stale }
                proposal = result
                status = L10n.string("Prüfe den vollständigen Diff des vorgesehenen Indexstands.")
            } catch { status = Self.message(error) }
            busy = false
        }
        .onDisappear { lease?.cancel() }
    }

    private func transact(binding: ExternalGitIndex.Binding, replacements: [Data]? = nil, undoOIDs: [String]? = nil) {
        guard launch.isCurrent(), !busy else {
            status = ExternalGitIndex.Failure.stale.message
            return
        }
        busy = true
        status = L10n.string("Git-Index wird erneut geprüft …")
        lease = ExternalGitIndex.run(launch.inputs, binding: binding, replacements: replacements, undoOIDs: undoOIDs,
                                    coordinator: launch.coordinator, isCurrent: launch.isCurrent) { result in
            lease = nil
            busy = false
            switch result {
            case .success(let receipt):
                launch.refresh()
                if undoOIDs != nil {
                    undo = nil
                    status = L10n.string("Vorheriger Index wiederhergestellt.")
                } else {
                    applied = true
                    undo = receipt
                    if blockCount == 3 {
                        status = receipt == nil
                            ? L10n.string("Drei Blöcke bereitgestellt. Der Index hat sich danach erneut geändert.")
                            : L10n.string("Drei Blöcke bereitgestellt.")
                    } else if blockCount == 2 {
                        status = receipt == nil
                            ? L10n.string("Beide Blöcke bereitgestellt. Der Index hat sich danach erneut geändert.")
                            : L10n.string("Beide Blöcke bereitgestellt.")
                    } else {
                        status = receipt == nil
                            ? L10n.string("Ausgewählter Block bereitgestellt. Der Index hat sich danach erneut geändert.")
                            : L10n.string("Ausgewählter Block bereitgestellt.")
                    }
                }
            case .failure(let error):
                status = Self.message(error)
                approved = false
            }
        }
    }

    private static func message(_ error: Error) -> String {
        if let failure = error as? ExternalGitIndex.Failure { return failure.message }
        switch error {
        case is CancellationError: return L10n.string("Git-Aufruf abgebrochen")
        case ExternalGitHunk.Failure.unsupportedText:
            return L10n.string("Die Git-Freigabe benötigt UTF-8 mit LF, höchstens 256 KiB und 8.192 Zeilen je Fassung.")
        case ExternalGitHunk.Failure.ambiguousContext:
            return L10n.string("Die Blockauswahl lässt sich im Index nicht eindeutig und unverändert zuordnen. Die vorhandenen Änderungen bleiben erhalten.")
        case is ExternalGitHunk.Failure:
            return L10n.string("Die ausgewählten Blöcke ergeben keine geprüfte Indexänderung.")
        default: return ExternalGitIndex.Failure.stale.message
        }
    }
}
