import AppKit
import CodeEditTextView
import SwiftUI

enum FourDIndentation {
    static let maximumBytes = 1024 * 1024

    static func checkedText(_ source: String, proposal: String) throws -> String? {
        guard source.utf8.count <= maximumBytes, proposal.utf8.count <= maximumBytes else { return nil }
        if source.utf8.elementsEqual(proposal.utf8) { return source }
        guard let tokens = FourDTokenizer.tokenize(source, isCancelled: { Task.isCancelled }),
              let proposedTokens = FourDTokenizer.tokenize(proposal, isCancelled: { Task.isCancelled }) else {
            throw CancellationError()
        }
        let protected = tokens.lazy.filter { $0.kind == .string || $0.kind == .comment }.map(\.range)
        let detokenized = FourDTokenTransform.detokenizedTextAndSuffixes(source, tokens: tokens)
        let original = try FileDiffLineMap(source, isCancelled: { Task.isCancelled })
        let plain = try FileDiffLineMap(detokenized.text, isCancelled: { Task.isCancelled })
        let proposed = try FileDiffLineMap(FourDTokenTransform.detokenize(proposal, tokens: proposedTokens),
                                          isCancelled: { Task.isCancelled })
        guard original.lines.count == plain.lines.count, original.lines.count == proposed.lines.count else { return nil }

        var protection = protected.makeIterator()
        var token = protection.next()
        var suffixIndex = 0, bytes = 0
        var inSQL = false
        var result = ""
        for index in original.lines.indices {
            try Task.checkCancellation()
            let line = original.lines[index].contentRange
            let candidate = proposed.content(at: index)
            let stripped = plain.content(at: index)
            guard stripped.utf16.lazy.filter({ !FourDSafeSpacing.blank($0) }).elementsEqual(
                candidate.utf16.lazy.filter({ !FourDSafeSpacing.blank($0) })) else { return nil }

            var protectedRanges: [NSRange] = []
            while let range = token, range.location < NSMaxRange(line) {
                if NSMaxRange(range) > line.location { protectedRanges.append(range) }
                if NSMaxRange(range) > NSMaxRange(line) { break }
                token = protection.next()
            }
            let continuing = protectedRanges.first.map { $0.location < line.location } ?? false
            let start = suffixIndex
            while suffixIndex < detokenized.suffixes.count,
                  detokenized.suffixes[suffixIndex].location < NSMaxRange(line) {
                suffixIndex += 1
            }
            let body = original.content(at: index)
            let code = stripped.trimmingCharacters(in: CharacterSet(charactersIn: " \t"))
            let entersSQL = !continuing && FourDSafeSpacing.sqlBoundary(code, command: "begin")
            let exitsSQL = !continuing && FourDSafeSpacing.sqlBoundary(code, command: "end")
            if entersSQL { inSQL = true }
            let newLine: String
            if inSQL || continuing || code.first == "#" {
                newLine = body
            } else {
                guard let checked = try FourDSafeSpacing.checkedLine(
                    body, proposed: candidate, lineOffset: line.location,
                    suffixes: detokenized.suffixes[start..<suffixIndex], protected: protectedRanges
                ) else { return nil }
                newLine = checked
            }
            if exitsSQL { inSQL = false }
            let ending = original.terminator(at: index)
            bytes += newLine.utf8.count + ending.utf8.count
            guard bytes <= maximumBytes else { return nil }
            result += newLine
            result += ending
        }
        return result
    }
}

@MainActor
final class FourDIndentationSession: ObservableObject, Identifiable {
    struct Preview {
        let text: String
        let request: FileDiffRequest
        let document: FileDiffDocument
    }

    @Published private(set) var status = L10n.string("tool4d prüft Einrückung und Abstände…")
    @Published private(set) var preview: Preview?
    @Published private(set) var busy = true
    private weak var workspace: Workspace?
    private let lease: FourDMacroExecutionLease
    private let snapshot: FileSnapshot
    private let original: String
    private var validation: Tool4DLSPValidation?
    private var task: Task<Void, Never>?
    private var applied = false
    private let stale = L10n.string("Dokument oder Dateistand geändert. Erstelle eine neue Formatierungsvorschau.")

    init(workspace: Workspace, tab: EditorTab, lease: FourDMacroExecutionLease, snapshot: FileSnapshot) {
        self.workspace = workspace
        self.lease = lease
        self.snapshot = snapshot
        original = tab.content
    }

    private var current: Bool {
        guard let workspace else { return false }
        return lease.isCurrent(in: workspace) && workspace.activeDocumentLintMode == .fourD
            && workspace.fourDIndentationSession === self
    }

    private func fail(_ message: String) {
        busy = false
        preview = nil
        status = message
    }

    func start() {
        guard let root = lease.projectRoot, task == nil else { return }
        let url = lease.documentURL
        let expected = snapshot
        let input = original
        guard input.utf8.count <= FourDIndentation.maximumBytes else {
            fail(L10n.string("Die 4D-Methode überschreitet 1 MiB UTF-8.")); return
        }
        task = Task { [weak self] in
            let prepared = await Task.detached(priority: .userInitiated) {
                let present = (try? ProjectTextFile.read(url, inside: root, limit: UInt64(FourDIndentation.maximumBytes)).1.diskSnapshot) == expected
                return (present, Tool4DProjectLocator.projectFile(in: root) != nil, Tool4DAssist.installedTool())
            }.value
            guard !Task.isCancelled, let self else { return }
            guard self.current else { self.fail(self.stale); return }
            guard prepared.0, prepared.1 else {
                self.fail(L10n.string("Öffne eine gespeicherte 4D-Methode im zugehörigen Projekt und prüfe sie erneut.")); return
            }
            guard let finding = prepared.2 else {
                self.fail(L10n.string("Wähle zuerst ein installiertes tool4d in den 4D-Einstellungen.")); return
            }
            let validation = Tool4DLSPValidation()
            self.validation = validation
            let response = await withCheckedContinuation { continuation in
                validation.format(executable: finding.executableURL, workspaceRoot: root, documentURL: url, text: input) {
                    continuation.resume(returning: $0)
                }
            }
            guard !Task.isCancelled else { return }
            self.validation = nil
            guard self.current else { self.fail(self.stale); return }
            guard case .success(let proposed) = response else {
                if case .failure(let error) = response { self.fail(error.localizedDescription) }
                return
            }
            let result = await Task.detached(priority: .userInitiated) { () -> Result<Preview?, Error> in
                Result {
                    guard let checked = try FourDIndentation.checkedText(input, proposal: proposed) else {
                        throw Tool4DLSPValidation.ValidationError.noFormattingResult
                    }
                    guard !input.utf8.elementsEqual(checked.utf8) else { return nil }
                    let request = FileDiffRequest(left: .text(input, name: L10n.string("Aktueller Puffer")),
                                                  right: .text(checked, name: L10n.string("Formatierter Puffer")),
                                                  options: FileDiffOptions())
                    let document = Workspace.computeFileDiffDocument(request: request)
                    if let limitation = document.limitation { throw limitation }
                    return Preview(text: checked, request: request, document: document)
                }
            }.value
            guard !Task.isCancelled else { return }
            guard self.current else { self.fail(self.stale); return }
            switch result {
            case .success(let preview?):
                self.preview = preview
                self.status = L10n.string("Formatierung prüfen. Übernehmen ändert den Puffer in einem Rücknahmeschritt.")
                self.busy = false
            case .success(nil):
                self.fail(L10n.string("Keine Änderungen an der Formatierung."))
            case .failure(let error):
                self.fail(error.localizedDescription)
            }
            self.task = nil
        }
    }

    func apply() {
        guard !busy, let preview, let root = lease.projectRoot else { return }
        let url = lease.documentURL
        let expected = snapshot
        busy = true
        task = Task { [weak self] in
            let unchanged = await Task.detached(priority: .userInitiated) {
                (try? ProjectTextFile.read(url, inside: root, limit: UInt64(FourDIndentation.maximumBytes)).1.diskSnapshot) == expected
            }.value
            guard !Task.isCancelled, let self else { return }
            guard unchanged, self.current, let workspace = self.workspace,
                  let tab = workspace.activeTab, workspace.textEditingIsAllowed(for: tab),
                  tab.content.utf8.elementsEqual(self.original.utf8),
                  let window = self.lease.originWindow(in: workspace),
                  let editor = CommandTargeting.editorTextView(for: workspace), editor.window === window,
                  editor.string.utf8.elementsEqual(self.original.utf8) else {
                self.fail(self.stale); return
            }
            editor.fastraApplyTextOperation(replacing: NSRange(location: 0, length: editor.textStorage.length),
                                            with: preview.text)
            self.applied = true
            workspace.fourDIndentationSession = nil
        }
    }

    func restoreEditorFocus() {
        guard applied else { return }
        applied = false
        DispatchQueue.main.async { [self] in
            guard let workspace, workspace.fourDIndentationSession == nil,
                  let tab = workspace.activeTab, tab.id == lease.tabID, tab.documentID == lease.documentID,
                  workspace.textEditingIsAllowed(for: tab),
                  let window = lease.originWindow(in: workspace), NSApp.isActive, NSApp.keyWindow === window,
                  window.attachedSheet == nil,
                  let editor = CommandTargeting.editorTextView(for: workspace), editor.window === window else { return }
            window.makeFirstResponder(editor)
        }
    }

    func cancel() {
        task?.cancel()
        task = nil
        validation?.cancel()
        validation = nil
    }
}

struct FourDIndentationSheet: View {
    @ObservedObject var session: FourDIndentationSession
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text("4D-Code formatieren").fastraFont(.headline)
                Spacer()
            }.padding(.horizontal, 14).padding(.vertical, 10)
            Divider()
            if let preview = session.preview {
                FileDiffView(request: preview.request, document: preview.document, allowsExport: false)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                Group {
                    if session.busy { ProgressView() }
                    else { Text(verbatim: session.status).padding(20) }
                }.frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            Divider()
            HStack {
                if session.preview != nil || session.busy {
                    Text(verbatim: session.status).fastraFont(.small).foregroundStyle(.secondary)
                }
                Spacer()
                Button(session.preview != nil || session.busy ? L10n.string("Abbrechen") : L10n.string("Schließen")) {
                    dismiss()
                }.keyboardShortcut(.cancelAction)
                if session.preview != nil {
                    Button("Übernehmen", action: session.apply)
                        .disabled(session.busy)
                        .keyboardShortcut(.defaultAction)
                }
            }.padding(.horizontal, 14).padding(.vertical, 10)
        }
        .frame(minWidth: 780, idealWidth: 940, minHeight: 460, idealHeight: 610)
        .background(Theme.surfaceRaised)
        .onAppear { session.start() }
        .onDisappear { session.cancel() }
    }
}

@MainActor
extension Workspace {
    var canFormatFourDIndentation: Bool {
        guard projectURL != nil, let tab = activeTab else { return false }
        return activeDocumentLintMode?.canUseTool4D(for: tab) == true
            && tab.diskSnapshot != nil && textEditingIsAllowed(for: tab)
    }

    func presentFourDIndentation() {
        guard canFormatFourDIndentation, let tab = activeTab, let snapshot = tab.diskSnapshot,
              let window = CommandTargeting.documentWindow(for: self),
              let lease = FourDMacroExecutionLease(tab: tab, projectRoot: projectURL,
                                                  projectGeneration: projectGeneration, originWindow: window) else { return }
        fourDIndentationSession = FourDIndentationSession(workspace: self, tab: tab, lease: lease, snapshot: snapshot)
    }
}
