import AppKit
import FastraControlProtocol

/// Eine über das Dateimenü geöffnete Erklärung gehört zum damaligen Projekt.
/// Der relative Paketpfad ist nur ein Name im Snapshot und bestimmt kein Arbeitsziel.
@MainActor
final class CodeExplanationOrigin {
    private weak var workspace: Workspace?
    let root: URL
    private let generation: UInt64

    init?(_ workspace: Workspace) {
        guard let root = workspace.projectURL else { return nil }
        self.workspace = workspace
        self.root = root
        generation = workspace.projectGeneration
    }

    var isCurrent: Bool {
        guard let workspace else { return false }
        return workspace.projectGeneration == generation
            && workspace.projectURL == root
            && CommandTargeting.documentWindow(for: workspace) != nil
    }

    func open(_ selected: URL, frozen: FileLoader.LoadedFile, selection: NSRange,
              current: @escaping () -> Bool) async -> String? {
        let project = root
        let reading = Task.detached(priority: .userInitiated) {
            try ProjectTextFile.read(selected, inside: project, limit: UInt64(ControlProtocol.maximumSnapshotBytes))
        }
        let result = await reading.result
        guard current() else { return nil }
        guard isCurrent, let workspace, let window = CommandTargeting.documentWindow(for: workspace) else {
            return L10n.string("Das Projekt wurde gewechselt. Öffne die Erklärung im aktuellen Projekt erneut.")
        }
        if case .failure(let error) = result, error as? ControlFailure == .invalidID {
            return L10n.string("Wähle eine Datei aus dem Projekt, in dem du die Erklärung geöffnet hast.")
        }
        guard case .success(let (url, loaded)) = result, loaded.displayMode == .text,
              loaded.fileSize <= ControlProtocol.maximumSnapshotBytes,
              let snapshot = loaded.diskSnapshot else {
            return L10n.string("Die Projektdatei muss eine lesbare Textdatei mit höchstens 256 KiB sein.")
        }
        if snapshot.sha256 != frozen.diskSnapshot?.sha256 {
            workspace.openFileDiffTab(request: FileDiffRequest(
                left: .text(frozen.content, name: L10n.string("Erklärter Snapshot")),
                right: .text(loaded.content, name: L10n.format("Gespeichert: %@", url.lastPathComponent), path: url.path),
                options: FileDiffOptions()))
            window.makeKeyAndOrderFront(nil)
            return nil
        }
        let opened = await ProjectTextFile.jump(in: workspace, to: url, snapshot: snapshot,
                                                text: frozen.content, selection: selection) { [weak self] in
            self?.isCurrent == true && current()
        }
        guard current() else { return nil }
        return opened ? nil : L10n.string("Der Editor zeigt einen anderen Dateistand. Der Sprung wurde verworfen.")
    }
}
