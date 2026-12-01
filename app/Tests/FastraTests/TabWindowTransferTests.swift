import Foundation
import Testing
@testable import Fastra

@MainActor
struct TabWindowTransferTests {
    private func workspace() -> Workspace {
        Workspace(defaults: testSuiteDefaults(named: "fastra-window-transfer-\(UUID().uuidString)"))
    }

    @Test("Eine noch offene zweite Sicht auf dieselbe Datei blockiert den Transfer auch über einen Hardlink")
    func existingHardLink() throws {
        let directory = testTemporaryDirectory().appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let original = directory.appendingPathComponent("Dokument.txt")
        let alias = directory.appendingPathComponent("Alias.txt")
        let saved = "Gespeichert"
        try saved.write(to: original, atomically: true, encoding: .utf8)
        try FileManager.default.linkItem(at: original, to: alias)
        let source = workspace()
        let target = workspace()
        let first = EditorTab(title: "Dokument.txt", path: "", url: original, content: "Geändert",
                              isDirty: true, diskSnapshot: try FileSnapshot.read(from: original).snapshot)
        let second = EditorTab(title: "Alias.txt", path: "", url: alias, content: saved,
                               diskSnapshot: try FileSnapshot.read(from: alias).snapshot)
        source.tabs = [first]
        source.activeTabID = first.id
        target.tabs = [second]
        target.activeTabID = second.id
        #expect(!source.canTransferTab(id: first.id, documentID: first.documentID, to: target))
        #expect(source.activeTab?.content == "Geändert")
        #expect(target.activeTab?.content == saved)
    }

    @Test("Ein vor der Übernahme ungültig gewordenes Zielfenster behält seinen bisherigen Tab")
    func staleTarget() {
        let source = workspace(), target = workspace()
        let draft = EditorTab(title: "Notiz", path: "", content: "Entwurf", isDirty: true)
        source.tabs = [draft]
        source.activeTabID = draft.id
        let initialTarget = target.activeTabID
        var checks = 0
        var result: Bool?
        #expect(source.transferTab(id: draft.id, documentID: draft.documentID, to: target, before: initialTarget) {
            checks += 1
            return checks == 1
        } completion: { result = $0 })
        #expect(result == false)
        #expect(source.tabs.map(\.id) == [draft.id])
        #expect(source.activeTab?.content == "Entwurf")
        #expect(target.activeTabID == initialTarget)
    }

    @Test("Leere Zieltabs mit Undo-Verlauf oder explizit angelegte Tabs bleiben beim Transfer erhalten",
          arguments: [true, false])
    func keepEditedOrExplicitScratch(withUndo: Bool) throws {
        let source = workspace(), target = workspace()
        let draft = EditorTab(title: "Notiz", path: "", content: "Entwurf", isDirty: true)
        source.tabs = [draft]
        source.activeTabID = draft.id
        let scratch = withUndo ? try #require(target.activeTab) : EditorTab(title: "Notiz", path: "—")
        target.tabs = [scratch]
        target.activeTabID = scratch.id
        if withUndo {
            scratch.undoHistory.replace("Entfernte Eingabe", with: "")
            try #require(scratch.undoHistory.hasHistory)
        }
        var result: Bool?
        try #require(source.transferTab(id: draft.id, documentID: draft.documentID, to: target, before: scratch.id) {
            true
        } completion: { result = $0 })
        #expect(result == true)
        #expect(target.tabs.map(\.id) == [draft.id, scratch.id])
        #expect(target.tabs.last?.undoHistory.hasHistory == withUndo)
    }
}
