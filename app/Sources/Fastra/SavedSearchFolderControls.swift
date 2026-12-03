import SwiftUI

struct SavedSearchFolderControls: View {
    @ObservedObject var workspace: Workspace
    @State private var draft: Draft?
    @State private var error: String?

    private struct Draft: Identifiable {
        let id = UUID()
        let paths: [URL]
        var query: String?
        var generation: UInt64?
    }

    private var canSaveMatches: Bool {
        workspace.scope == .folder && workspace.searchResultsAreCurrent
            && workspace.searchApproval.isComplete && workspace.folderTotalMatches > 0
            && !workspace.folderSearching && !workspace.folderApplying
    }

    var body: some View {
        HStack(spacing: 8) {
            Picker("Gespeicherter Suchbereich", selection: Binding(
                get: { workspace.savedSearchFolders.activeID },
                set: { id in change { try $0.select(id) } }
            )) {
                Text("Aktuelle Ordnerauswahl").tag(nil as UUID?)
                ForEach(workspace.savedSearchFolders.sets) { set in
                    Text(verbatim: set.name).tag(Optional(set.id))
                }
            }
            .pickerStyle(.menu)
            .controlSize(.small)
            if let selected = workspace.savedSearchFolders.selected {
                Button("Suchbereich entfernen", systemImage: "minus.circle") {
                    change { $0.remove(selected.id) }
                }
                .labelStyle(.iconOnly)
            } else {
                Button("Ordnerauswahl speichern…") {
                    draft = Draft(paths: workspace.enabledSearchFolderURLs)
                }
                .controlSize(.small)
                .disabled(workspace.enabledSearchFolderURLs.isEmpty)
            }
            Button("Trefferdateien als Suchbereich speichern", systemImage: "list.bullet.rectangle") {
                guard canSaveMatches else { return }
                let paths = workspace.folderResults.filter { !$0.matches.isEmpty }.map(\.url)
                draft = Draft(paths: paths, query: workspace.findPattern, generation: workspace.searchApproval.generation)
            }
            .labelStyle(.iconOnly)
            .disabled(!canSaveMatches)
        }
        .task {
            do { try workspace.refreshSavedSearchFolders() }
            catch { self.error = error.localizedDescription }
        }
        .sheet(item: $draft) { draft in
            SavedSearchFolderEditor(paths: draft.paths, matchingFiles: draft.query != nil) { name in
                if let query = draft.query {
                    guard canSaveMatches, workspace.searchApproval.generation == draft.generation else {
                        throw SearchApprovalPreview.Failure.stale
                    }
                    try workspace.changeSavedSearchFolders {
                        try $0.addMatches(name: name, query: query, paths: draft.paths)
                    }
                } else {
                    let finder = Task.detached { try SavedSearchFolder.capture(draft.paths) }
                    let members = try await withTaskCancellationHandler { try await finder.value } onCancel: { finder.cancel() }
                    try Task.checkCancellation()
                    try workspace.changeSavedSearchFolders { try $0.add(name: name, members: members) }
                }
            }
        }
        .alert("Gespeicherter Suchbereich", isPresented: Binding(
            get: { error != nil }, set: { if !$0 { error = nil } }
        )) {
            Button("OK", role: .cancel) { error = nil }
        } message: { Text(verbatim: error ?? "") }
    }

    private func change(_ update: (inout SavedSearchFolderConfiguration) throws -> Void) {
        do { try workspace.changeSavedSearchFolders(update) }
        catch { self.error = error.localizedDescription }
    }
}

struct SavedSearchFolderMembers: View {
    let set: SavedSearchFolderSet
    @State private var statusLabels: [String: String] = [:]

    var body: some View {
        LazyVStack(alignment: .leading, spacing: 2) {
            if let query = set.matches?.query {
                let origin = L10n.format("Trefferdateien aus „%@“", query)
                Text(verbatim: origin)
                    .fastraFont(.small)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
                    .help(origin)
            }
            ForEach(set.paths, id: \.self) { path in
                HStack(spacing: 8) {
                    Text(verbatim: path)
                        .lineLimit(1)
                        .truncationMode(.middle)
                        .help(path)
                    Spacer(minLength: 4)
                    if let status = statusLabels[path] {
                        Text(verbatim: status).foregroundStyle(.secondary)
                    }
                }
                .fastraFont(size: 11)
                .padding(.horizontal, 4)
                .padding(.vertical, 2)
            }
        }
        .task(id: set.members) {
            statusLabels = [:]
            let labels = await Task.detached {
                set.members.reduce(into: [String: String]()) { labels, folder in
                    labels[folder.path] = folder.status().label
                }
            }.value
            if !Task.isCancelled { statusLabels = labels }
        }
    }
}

private struct SavedSearchFolderEditor: View {
    let paths: [URL]
    let matchingFiles: Bool
    let save: (String) async throws -> Void

    @Environment(\.dismiss) private var dismiss
    @State private var name = ""
    @State private var error: String?
    @State private var work: Task<Void, Never>?

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Group {
                if matchingFiles { Text("Trefferdateien speichern") }
                else { Text("Ordnerauswahl speichern") }
            }.fastraFont(.headline)
            TextField("Name des Suchbereichs", text: $name)
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 4) {
                    ForEach(paths, id: \.self) { path in
                        Text(verbatim: path.path).textSelection(.enabled)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .frame(maxHeight: 160)
            if let error { Text(verbatim: error).fastraFont(.small).foregroundStyle(.secondary) }
            HStack {
                Spacer()
                Button("Abbrechen") { dismiss() }.keyboardShortcut(.cancelAction)
                Button("Speichern") { submit() }
                    .keyboardShortcut(.defaultAction)
                    .disabled(name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty || work != nil)
            }
        }
        .padding(18)
        .frame(width: 520, height: 300)
        .onDisappear { work?.cancel() }
    }

    private func submit() {
        let enteredName = name.trimmingCharacters(in: .whitespacesAndNewlines)
        work = Task {
            defer { work = nil }
            do {
                try await save(enteredName)
                dismiss()
            } catch is CancellationError {
                return
            } catch {
                self.error = error.localizedDescription
            }
        }
    }
}
