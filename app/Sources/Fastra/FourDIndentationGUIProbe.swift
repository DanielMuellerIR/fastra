import AppKit
import CodeEditTextView

@MainActor
enum FourDIndentationGUIProbe {
    private struct Failure: LocalizedError {
        let errorDescription: String?
        init(_ text: String) { errorDescription = text }
    }

    private static func wait(_ description: @autoclosure () -> String, until: () -> Bool) async throws {
        let end = Date().addingTimeInterval(12)
        while !until() {
            if Date() >= end { throw Failure(description()) }
            try await Task.sleep(for: .milliseconds(20))
        }
    }

    static func run(workspace: Workspace, window: NSWindow) async -> (Bool, String) {
        guard let tool = ProcessInfo.processInfo.environment["FASTRA_INDENTATION_TEST_TOOL4D"],
              FileManager.default.isExecutableFile(atPath: tool) else {
            return (false, "FASTRA_INDENTATION_TEST_TOOL4D braucht eine lokale ausführbare tool4d-Runtime")
        }
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("fastra-4d-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let project = root.appendingPathComponent("Project")
        let methods = project.appendingPathComponent("Sources/Methods")
        AppDefaults.store.set(tool, forKey: Tool4DAssist.rememberedPathKey)
        do {
            try FileManager.default.createDirectory(at: methods, withIntermediateDirectories: true)
            try Data("{}\n".utf8).write(to: project.appendingPathComponent("Probe.4DProject"))
            workspace.openProject(at: root)
            let cases = [("Tokenized.4dm", 80, true), ("Larger.4dm", 320, true), ("Plain.4dm", 1, false)]
            for (file, sections, tokenized) in cases {
                let path = methods.appendingPathComponent(file)
                var before = "var $label : Text\n", after = before
                for index in 0..<sections {
                    let condition = tokenized ? "If (True:C214)" : "If (True)"
                    let command = tokenized ? "String:C10" : "String"
                    let comment = "// Grüß dich 🚀. Literal String:C10 bleibt Kommentar. Messabschnitt \(index)."
                    let line = "$label:=\(command)(\(index + 7))"
                    let spaced = "$label    :=    \(command)( \(index + 7) )"
                    let literal = "\"  absichtlicher Leerraum  \""
                    before += "\(condition)\n  \(comment)\n \(spaced)\nElse \n   $label := \(literal)\nEnd if\n"
                    after += "\(condition)\n\t\(comment)\n\t\(line)\nElse \n\t$label:=\(literal)\nEnd if\n"
                }
                let disk = Data(before.utf8)
                try disk.write(to: path)
                workspace.loadFile(at: path)
                try await wait("Methode \(file) fehlt im Editor") {
                    workspace.activeTab?.content == before && CommandTargeting.editorTextView(for: workspace)?.string == before
                }
                let started = ProcessInfo.processInfo.systemUptime
                workspace.presentFourDIndentation()
                try await wait("Vorschau fehlt für \(file): \(workspace.fourDIndentationSession?.status ?? "–")") {
                    workspace.fourDIndentationSession?.preview?.text == after && window.attachedSheet != nil
                }
                print("\(file) · \(sections * 6 + 1) Zeilen · Vorschau nach \(ProcessInfo.processInfo.systemUptime - started) s")
                workspace.fourDIndentationSession?.apply()
                try await wait("Übernahme fehlt für \(file)") {
                    workspace.activeTab?.content == after && window.attachedSheet == nil
                        && CommandTargeting.editorTextView(for: workspace)?.string == after
                }
                guard let editor = CommandTargeting.editorTextView(for: workspace),
                      let manager = editor.undoManager as? CEUndoManager, manager.undoCount == 1, manager.canUndo,
                      try Data(contentsOf: path) == disk else {
                    throw Failure("Undo fehlt oder Datei geschrieben: \(file)")
                }
                let action = NSSelectorFromString("undo:")
                guard NSApp.sendAction(action, to: editor, from: nil) else {
                    throw Failure("Quelltexteditor nimmt die native Undo-Aktion nicht an: \(file)")
                }
                try await wait("Rückgängig stellt \(file) nicht wieder her") {
                    workspace.activeTab?.content == before
                        && CommandTargeting.editorTextView(for: workspace)?.string == before
                        && workspace.activeTab?.isDirty == false
                }
                if !tokenized {
                    workspace.presentFourDIndentation()
                    try await wait("Zweite Vorschau fehlt für \(file)") {
                        workspace.fourDIndentationSession?.preview?.text == after && window.attachedSheet != nil
                    }
                    let updated = Data((before + "// Zwischenzeitlich gespeichert\n").utf8)
                    try updated.write(to: path)
                    workspace.fourDIndentationSession?.apply()
                    try await wait("Entwertete Vorschau wurde nicht verworfen") {
                        guard let session = workspace.fourDIndentationSession else { return false }
                        return !session.busy && session.preview == nil
                    }
                    guard workspace.activeTab?.content != after, try Data(contentsOf: path) == updated else {
                        throw Failure("Entwertete Vorschau hat den Puffer oder die Datei überschrieben")
                    }
                    workspace.fourDIndentationSession = nil
                }
            }
            return (true, "tool4d-Ausgabe mit und ohne Tokens im Diff, je ein Undo im nativen Quelltexteditor und Sperre nach Dateiänderung")
        } catch {
            return (false, error.localizedDescription)
        }
    }
}
