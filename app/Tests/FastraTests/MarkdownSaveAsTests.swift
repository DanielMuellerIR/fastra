import Foundation
import Darwin
import Testing
@testable import Fastra

@Suite("Markdown-Speichern-unter")
struct MarkdownSaveAsTests {
    @Test("Erstes Speichern als Markdown erhält Quelltext und Ansicht bei WYSIWYG-Vorgabe", arguments: [false, true])
    @MainActor
    func firstMarkdownSavePreservesSource(recognized: Bool) throws {
        let (root, _, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        let suite = "fastra-tests.\(UUID().uuidString)"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        defaults.set(true, forKey: MarkdownEditingMode.defaultsKey)
        let workspace = Workspace(defaults: defaults)
        let tab = EditorTab(title: "Unbenannt", path: "—")
        workspace.tabs = [tab]
        workspace.activeTabID = tab.id
        let text = recognized
            ? "| Taste | Funktion |\r\n| :--- | ---: |\r\n| ⌘ | `cmd` |\n\n**Hinweis** und [Link](https://example.org)"
            : "Hinweis\r\n\r\n[Link](https://example.org)"
        workspace.activeTabContent.wrappedValue = text
        let format = DocumentFormatResolver.resolve(tab: workspace.activeTab)
        let choice = SavePanelFormatSupport.choice(for: format.id)
        #expect(SavePanelFormatSupport.initialFileName(tab.title, choice: choice)
            == (recognized ? "Unbenannt.md" : "Unbenannt.txt"))
        #expect(!workspace.activeMarkdownIsVisual)

        var saved: Bool?
        workspace.saveTabAs(id: tab.id, to: target, expectedTargetState: .absent, isMarkdown: recognized) { saved = $0 }
        #expect(saved == true)
        #expect(workspace.activeTabIsMarkdown)
        #expect(!workspace.activeMarkdownIsVisual)
        #expect(workspace.activeTab?.content.utf8.elementsEqual(text.utf8) == true)
        #expect(try Data(contentsOf: target) == Data(text.utf8))
    }

    @Test("Abgebrochene Bildkopien melden entfernte Bilder, private Reste und den ursprünglichen Fehler")
    @MainActor
    func rollbackReportsPartialRemoval() async throws {
        let (root, _, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        let images = try (0..<2).map { index in
            try MarkdownImageStore.storePastedData(.init(data: Data("image-\(index)".utf8), fileExtension: "png"),
                                                   documentURL: target, reserveForTransaction: true)
        }
        let prepared = MarkdownSaveAs.Prepared(content: "unchanged", createdImages: images)
        var claim: URL?
        let hooks = MarkdownImageRemoval.Hooks(afterClaim: { original, temporary in
            if original.lastPathComponent == images[1].fileURL.lastPathComponent { claim = temporary }
        }, beforeUnlink: { index in
            if index == 1 {
                try Data("foreign".utf8).write(to: images[1].fileURL)
                throw POSIXError(.EIO)
            }
        })
        var completed = false
        var warnings: [String] = []
        prepared.rollbackReporting(warningHandler: { _, message in warnings.append(message) }, hooks: hooks) { completed = true }
        try #require(await waitUntil { completed })
        try #require(warnings.count == 1)
        #expect(warnings[0].contains(images[0].fileURL.lastPathComponent))
        let retained = try #require(claim)
        #expect(warnings[0].contains(retained.path))
        #expect(warnings[0].contains(POSIXError(.EIO).localizedDescription))
        #expect(!FileManager.default.fileExists(atPath: images[0].fileURL.path))
        #expect(try Data(contentsOf: images[1].fileURL) == Data("foreign".utf8))
        #expect(try Data(contentsOf: retained) == Data("image-1".utf8))
        #expect(prepared.content == "unchanged")
        #expect(images.allSatisfy { !MarkdownImageStore.isReserved($0.fileURL) })
        let original = POSIXError(.ENOSPC)
        let combined = prepared.rollback(after: original)
        #expect(combined.localizedDescription.contains(original.localizedDescription))
        #expect(combined is MarkdownSaveAs.PreparationFailure)
    }

    @Test("Speichern-unter-Abbruch meldet gescheiterte Bildrücknahme über den Workspace")
    @MainActor
    func workspaceForwardsRollbackFailure() async throws {
        let (root, source, target) = try fixture()
        let protectedImage = target.deletingLastPathComponent().appendingPathComponent("images/2.png")
        defer {
            if let empty = acl_init(0) {
                _ = acl_set_file(protectedImage.path, ACL_TYPE_EXTENDED, empty)
                acl_free(UnsafeMutableRawPointer(empty))
            }
            try? FileManager.default.removeItem(at: root)
        }
        let content = "![A](images/a.png)\n\n![B](images/b.png)"
        try Data(content.utf8).write(to: source)
        for name in ["a", "b"] {
            try Data(name.utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/\(name).png"))
        }
        let workspace = Workspace()
        var tab = EditorTab(title: "protocol.md", path: source.path, content: content)
        tab.url = source
        workspace.tabs = [tab]; workspace.activeTabID = tab.id
        var warnings: [(String, String)] = []
        workspace.saveSafetyWarningHandler = { warnings.append(($0, $1)) }
        workspace.saveBeforeCoordinateHandler = { _ in
            let acl = acl_from_text("!#acl 1\ngroup:ABCDEFAB-CDEF-ABCD-EFAB-CDEF0000000C:everyone:12:deny:delete\n")
            if let acl {
                defer { acl_free(UnsafeMutableRawPointer(acl)) }
                #expect(acl_set_file(protectedImage.path, ACL_TYPE_EXTENDED, acl) == 0)
            } else { Issue.record("Test-ACL fehlt") }
            workspace.activeTabContent.wrappedValue += " changed"
        }
        var completed: Bool?
        workspace.saveTabAs(id: tab.id, to: target, expectedTargetState: .absent, isMarkdown: true) { completed = $0 }
        try #require(await waitUntil { completed != nil })
        #expect(completed == false)
        #expect(workspace.activeTab?.content == content + " changed")
        #expect(!FileManager.default.fileExists(atPath: target.path))
        let cleanup = warnings.filter { $0.0 == L10n.string("Bilddateien konnten nicht vollständig entfernt werden") }
        try #require(cleanup.count == 1)
        #expect(cleanup[0].1.contains("1.png"))
        #expect(try Data(contentsOf: protectedImage) == Data("b".utf8))
        #expect(try Data(contentsOf: target.deletingLastPathComponent().appendingPathComponent("images/1.png")) == Data("a".utf8))
    }

    @Test("Eine vorbereitete Speicherung darf keinen wiederverwendeten Tabplatz übernehmen", arguments: [false, true])
    @MainActor
    func reusedTabDuringPreparation(_ duringCommit: Bool) async throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("Alter Stand\n".utf8).write(to: source)
        let workspace = Workspace()
        workspace.saveSafetyWarningHandler = { _, _ in }
        var original = EditorTab(title: "protocol.md", path: source.path, content: "Alter Stand\n")
        original.url = source
        workspace.tabs = [original]
        workspace.activeTabID = original.id
        var replacement = EditorTab(id: original.id, title: "protocol.md", path: source.path,
                                    content: duringCommit ? original.content : "Neuer Stand\n")
        replacement.url = source
        #expect(replacement.documentID != original.documentID)
        #expect(replacement.contentRevision == original.contentRevision)
        if duringCommit {
            workspace.saveBeforeCoordinateHandler = { _ in workspace.tabs = [replacement] }
        }
        var completed: Bool?
        workspace.saveTabAs(id: original.id, to: target, expectedTargetState: .absent, isMarkdown: true) { completed = $0 }
        // Die Main-Completion kann erst nach diesem Turn laufen. Ein neu
        // geladenes Dokument darf dieselbe Tab-ID, URL und Revision besitzen.
        if !duringCommit { workspace.tabs = [replacement] }
        try #require(await waitUntil { completed != nil })
        #expect(completed == false)
        #expect(workspace.activeTab?.content == replacement.content)
        #expect(workspace.activeTab?.url == source)
        #expect(!FileManager.default.fileExists(atPath: target.path))
    }

    @Test("Speichern unter übernimmt den neuen Ordner und kopiert verwendete Bilder")
    @MainActor
    func saveAsFollowsSingleFileDirectory() async throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        let content = "![A](images/1.png)\n\n![B](images/2.png)\n"
        let sourceImages = source.deletingLastPathComponent().appendingPathComponent("images")
        let targetImages = target.deletingLastPathComponent().appendingPathComponent("images")
        try FileManager.default.removeItem(at: targetImages)
        let imageBytes = ["1.png": Data("first".utf8), "2.png": Data("second".utf8)]
        for (name, bytes) in imageBytes {
            try bytes.write(to: sourceImages.appendingPathComponent(name))
        }
        try Data("unused".utf8).write(to: sourceImages.appendingPathComponent("unused.png"))
        try content.write(to: source, atomically: true, encoding: .utf8)
        let workspace = Workspace()
        var loaded = false
        workspace.loadFile(at: source) { loaded = $0 }
        try #require(await waitUntil { loaded && workspace.projectURL == source.deletingLastPathComponent().canonicalFileURL })
        var saved: Bool?
        workspace.saveTabAs(id: workspace.activeTab!.id, to: target, expectedTargetState: .absent, isMarkdown: true) { saved = $0 }
        try #require(await waitUntil { saved != nil })
        #expect(saved == true)
        #expect(await waitUntil { workspace.projectURL == target.deletingLastPathComponent().canonicalFileURL })
        #expect(workspace.activeTab?.url == target.canonicalFileURL)
        #expect(try String(contentsOf: target, encoding: .utf8) == content)
        #expect(try String(contentsOf: source, encoding: .utf8) == content)
        #expect(Set(try FileManager.default.contentsOfDirectory(atPath: targetImages.path)) == Set(imageBytes.keys))
        for (name, bytes) in imageBytes {
            #expect(try Data(contentsOf: targetImages.appendingPathComponent(name)) == bytes)
            #expect(try Data(contentsOf: sourceImages.appendingPathComponent(name)) == bytes)
        }
    }

    private func fixture() throws -> (URL, URL, URL) {
        let root = testTemporaryDirectory().appendingPathComponent("fastra-save-images-\(UUID().uuidString)")
        let source = root.appendingPathComponent("source/protocol.md")
        let target = root.appendingPathComponent("target/copy.md")
        for directory in [source.deletingLastPathComponent(), target.deletingLastPathComponent()] {
            try FileManager.default.createDirectory(at: directory.appendingPathComponent("images"), withIntermediateDirectories: true)
        }
        return (root, source, target)
    }

    @Test("Nur benutzte Bilder mitkopieren; Codebeispiele und fremde Protokolle auslassen")
    func copyOnlyUsedImages() throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        for name in ["first.png", "unused.png", "other.png"] {
            try Data(name.utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/\(name)"))
        }
        let content = "# 😀 Protokoll\n\n![Ergebnis][bild]\n\n[bild]: images/first.png \"Ergebnis\"\n[unbenutzt]: images/unused.png\n\n```md\n![anderes](images/other.png)\n```\n"
        let prepared = try MarkdownSaveAs.prepare(content: content, sourceURL: source, targetURL: target)
        #expect(try FileManager.default.contentsOfDirectory(atPath: target.deletingLastPathComponent().appendingPathComponent("images").path) == ["1.png"])
        #expect(try Data(contentsOf: target.deletingLastPathComponent().appendingPathComponent("images/1.png")) == Data("first.png".utf8))
        #expect(prepared.content.contains("![Ergebnis](images/1.png \"Ergebnis\")"))
        #expect(prepared.content.contains("![anderes](images/other.png)"))
        #expect(prepared.content.contains("[unbenutzt]: images/unused.png"))
        #expect(prepared.createdImages.count == 1)
    }

    @Test("Kollisionen am Ziel bewahren fremde Dateien und passen jede Referenz an", arguments: ["\n", "\r\n", "\r"])
    func collision(_ eol: String) throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("original".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/a%23.png"))
        let existing = target.deletingLastPathComponent().appendingPathComponent("images/1.png")
        try Data("foreign".utf8).write(to: existing)
        let markdown = "# 😀\(eol)\(eol)![A](images/a%2523.png)\(eol)\(eol)![B](images/a%2523.png)\(eol)"
        let prepared = try MarkdownSaveAs.prepare(content: markdown, sourceURL: source, targetURL: target)
        #expect(prepared.content.contains("![A](images/2.png)"))
        #expect(prepared.content.contains("![B](images/2.png)"))
        #expect(prepared.createdImages.count == 1)
        #expect(try Data(contentsOf: existing) == Data("foreign".utf8))
        prepared.rollback()
        #expect(!FileManager.default.fileExists(atPath: target.deletingLastPathComponent().appendingPathComponent("images/2.png").path))
        #expect(FileManager.default.fileExists(atPath: existing.path))
    }

    @Test("Formelgrenzen erhalten sichtbare Bilder bei allen Zeilenenden", arguments: ["\n", "\r\n", "\r"])
    func formulaLineEndings(_ eol: String) throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        let bytes = try #require(Data(base64Encoded:
            "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="))
        try bytes.write(to: source.deletingLastPathComponent().appendingPathComponent("images/1.png"))
        let content = "one $a\(eol)![A](images/1.png)\(eol)b$ end"
        #expect(MarkdownVisualDocument.render(content, documentURL: source).fragment.imageURLs.count == 1)
        let prepared = try MarkdownSaveAs.prepare(content: content, sourceURL: source, targetURL: target)
        defer { prepared.rollback() }
        #expect(prepared.createdImages.count == 1)
        #expect(prepared.content == content)
        #expect(try Data(contentsOf: target.deletingLastPathComponent().appendingPathComponent("images/1.png")) == bytes)
        let images = try MarkdownSaveAs.clipboardImages(content: content, sourceURL: source)
        try FileManager.default.removeItem(at: source.deletingLastPathComponent().appendingPathComponent("images/1.png"))
        let pasted = try MarkdownSaveAs.prepareClipboard(content: content, sourceURL: source, targetURL: target,
            encodedImages: JSONEncoder().encode(images).base64EncodedString())
        defer { pasted.rollback() }
        #expect(pasted.createdImages.count == 1)
        #expect(pasted.content == content.replacingOccurrences(of: "images/1.png", with: "images/2.png"))
    }

    @Test("Formelbereiche bilden CRLF und Unicode auf Originalpositionen ab", arguments: ["\n", "\r\n", "\r"])
    func formulaOriginalOffsets(_ eol: String) {
        let formula = "$$\(eol)x\(eol)$$"
        let content = "😀\(eol)\(eol)" + formula + "\(eol)\(eol)Ende"
        let ranges = MarkdownMath.formulaRanges(in: content)
        #expect(ranges.count == 1)
        #expect(ranges.map { (content as NSString).substring(with: $0).trimmingCharacters(in: .whitespacesAndNewlines) } == [formula])
        #expect(MarkdownMath.formulaRanges(in: "```\(eol)" + formula + "\(eol)```").isEmpty)
    }

    @Test("Eine benannte Pipe wird ohne Schreiber unmittelbar abgelehnt")
    func namedPipeImage() throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        let pipe = source.deletingLastPathComponent().appendingPathComponent("images/fifo.png")
        try #require(mkfifo(pipe.path, 0o600) == 0)
        #expect(throws: MarkdownImageStore.StoreError.unreadableImage) {
            try MarkdownSaveAs.prepare(content: "![A](images/fifo.png)", sourceURL: source, targetURL: target)
        }
    }

    @Test("Fehlendes benötigtes Bild bricht ohne liegengebliebene Kopien ab")
    func missingImageRollsBack() throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("one".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/one.png"))
        #expect(throws: (any Error).self) {
            try MarkdownSaveAs.prepare(content: "![1](images/one.png)\n\n![2](images/missing.png)", sourceURL: source, targetURL: target)
        }
        #expect(try FileManager.default.contentsOfDirectory(atPath: target.deletingLastPathComponent().appendingPathComponent("images").path).isEmpty)
    }
    @Test("Bildspalten bleiben neben Formeln und in verschachtelten Alt-Texten korrekt", arguments: [
        "Vorher $x$ ![Bild](images/a.png) danach",
        "![outer ![inner](images/veryverylonginnername.png)](images/a.png)",
        "![Formel $x$](images/a.png)"
    ])
    func parserPositions(_ content: String) throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("one".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/a.png"))
        let prepared = try MarkdownSaveAs.prepare(content: content, sourceURL: source, targetURL: target)
        #expect(prepared.content.hasSuffix(content.hasSuffix("danach") ? " danach" : ")"))
        #expect(prepared.content.contains("images/1.png"))
        #expect(prepared.createdImages.count == 1)
        if content.hasPrefix("Vorher") { #expect(prepared.content == "Vorher $x$ ![Bild](images/1.png) danach") }
        prepared.commit()
    }

    @Test("HTML-Bildspalten erhalten echte Zeilenenden; Kommentare sind keine Bilder", arguments: ["\n", "\r\n", "\r"])
    func htmlImages(_ eol: String) throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("one".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/a.png"))
        let content = "<div>\(eol)<img src=\"images/a.png\">\(eol)<!-- src=\"images/missing.png\" -->\(eol)</div>\(eol)"
        let prepared = try MarkdownSaveAs.prepare(content: content, sourceURL: source, targetURL: target)
        #expect(prepared.content == content.replacingOccurrences(of: "images/a.png", with: "images/1.png"))
        prepared.commit()
    }

    @Test("Eine abgebrochene Vorbereitung löscht kein Bild einer zweiten Speicherung")
    func simultaneousPreparations() throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("one".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/a.png"))
        let first = try MarkdownSaveAs.prepare(content: "![A](images/a.png)", sourceURL: source, targetURL: target)
        let second = try MarkdownSaveAs.prepare(content: "![B](images/a.png)", sourceURL: source, targetURL: target)
        second.commit()
        first.rollback()
        let file = try #require(second.createdImages.first?.fileURL)
        #expect(try Data(contentsOf: file) == Data("one".utf8))
    }

    @Test("Unicode-Zeilentrenner verschieben keine Bildreferenz", arguments: ["\n", "\r\n", "\r"])
    func unicodeSeparators(_ eol: String) throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("one".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/a.png"))
        let content = "prefix\u{2028}😀\u{2029}\u{0085}![A](images/a.png) suffix\(eol)\(eol)Ende\(eol)"
        let prepared = try MarkdownSaveAs.prepare(content: content, sourceURL: source, targetURL: target)
        defer { prepared.rollback() }
        #expect(prepared.content == content.replacingOccurrences(of: "images/a.png", with: "images/1.png"))
        #expect(prepared.createdImages.count == 1)
    }

    @Test("HTML-Bilder in Formeln bleiben unverändert", arguments: [false, true])
    func formulaImages(_ exists: Bool) throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        if exists {
            try Data("formula".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/formula.png"))
        }
        try Data("real".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/real.png"))
        for content in [
            "$x + <img src=\"images/formula.png\">$",
            "$$\nx + <img src=\"images/formula.png\">\n$$",
            "<div>\n$x + <img src=\"images/formula.png\">$\n<img src=\"images/real.png\">\n</div>\n",
            "<div>\n$$\nx + <img src=\"images/formula.png\">\n$$\n<img src=\"images/real.png\">\n</div>\n"
        ] {
            let prepared = try MarkdownSaveAs.prepare(content: content, sourceURL: source, targetURL: target)
            #expect(prepared.content == content.replacingOccurrences(of: "images/real.png", with: "images/1.png"))
            #expect(prepared.createdImages.count == (content.contains("images/real.png") ? 1 : 0))
            prepared.rollback()
        }
    }

    @Test("Bildtitel und Alt-Text dürfen dem internen Platzhalter gleichen", arguments: [
        "FASTRA_IMAGE_DESTINATION_TOKEN", "&#70;ASTRA_IMAGE_DESTINATION_TOKEN",
        "FASTRA_IMAGE_DESTINATION_TOKEN_"
    ])
    func destinationTokenInTitle(_ title: String) throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("one".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/a.png"))
        let content = "![FASTRA_IMAGE_DESTINATION_TOKEN](images/a.png \"\(title)\")"
        let prepared = try MarkdownSaveAs.prepare(content: content, sourceURL: source, targetURL: target)
        defer { prepared.rollback() }
        let expectedTitle = title.replacingOccurrences(of: "&#70;", with: "F")
        #expect(prepared.content.contains("(images/1.png \"\(expectedTitle)\")"))
        #expect(MarkdownRichText.htmlFragment(markdown: prepared.content).contains("alt=\"FASTRA_IMAGE_DESTINATION_TOKEN\""))
    }

    @Test("Nach einem echten Dateicommit bleiben Bilder trotz neuer Tabänderung erhalten")
    @MainActor
    func changedAfterCommit() async throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        let content = "![A](images/a.png)"
        try content.write(to: source, atomically: true, encoding: .utf8)
        try "old".write(to: target, atomically: true, encoding: .utf8)
        try Data("one".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/a.png"))
        let ws = Workspace()
        var tab = EditorTab(title: "protocol.md", path: source.path, content: content)
        tab.url = source
        ws.tabs = [tab]; ws.activeTabID = tab.id
        ws.saveSafetyWarningHandler = { _, _ in }
        ws.saveBeforeAtomicReplaceHandler = { _ in ws.activeTabContent.wrappedValue += " neu" }
        var completed: Bool?
        ws.saveTabAs(id: tab.id, to: target, expectedTargetState: .present(try FileSnapshot.read(from: target).snapshot),
                     isMarkdown: true) { completed = $0 }
        try #require(await waitUntil { completed != nil })
        #expect(completed == false)
        #expect(try String(contentsOf: target, encoding: .utf8).contains("images/1.png"))
        #expect(FileManager.default.fileExists(atPath: target.deletingLastPathComponent().appendingPathComponent("images/1.png").path))
        #expect(ws.activeTab?.content.hasSuffix(" neu") == true)
        #expect(ws.activeTab?.isDirty == true)
    }

    @Test("Symlink-Zielordner schreibt Bildpfade um statt verwaiste Kopien zu hinterlassen")
    func symlinkTargetDirectoryRewritesLinks() throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("one".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/a.png"))
        let symlinkDir = root.appendingPathComponent("target-link")
        try FileManager.default.createSymbolicLink(at: symlinkDir, withDestinationURL: target.deletingLastPathComponent())
        let linkedTarget = symlinkDir.appendingPathComponent("copy.md")
        let prepared = try MarkdownSaveAs.prepare(content: "![A](images/a.png)", sourceURL: source, targetURL: linkedTarget)
        defer { prepared.rollback() }
        #expect(prepared.content == "![A](images/1.png)")
        #expect(prepared.createdImages.count == 1)
    }

    @Test("Verschachteltes HTML-img im Alt-Text eines Markdown-Bildes stürzt nicht ab")
    func nestedHtmlImgInsideMarkdownImageAltDoesNotCrash() throws {
        let (root, source, target) = try fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        try Data("inner".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/very-long-inner-name.png"))
        try Data("outer".utf8).write(to: source.deletingLastPathComponent().appendingPathComponent("images/b.png"))
        let content = "![<img src=\"images/very-long-inner-name.png\">](images/b.png)"
        let prepared = try MarkdownSaveAs.prepare(content: content, sourceURL: source, targetURL: target)
        defer { prepared.rollback() }
        #expect(prepared.content.contains("images/1.png"))
        #expect(prepared.createdImages.count == 1)
    }

    @Test("Lokale Bildverweise in Textbausteinen werden ohne Ziel-URL erkannt")
    func hasLocalImageReferencesDetectsRelativeImagesOnly() {
        #expect(MarkdownSaveAs.hasLocalImageReferences("Text ![Bild](images/a.png)"))
        #expect(MarkdownSaveAs.hasLocalImageReferences("<img src=\"images/a.png\">"))
        #expect(!MarkdownSaveAs.hasLocalImageReferences("Text ![Extern](https://example.com/a.png)"))
        #expect(!MarkdownSaveAs.hasLocalImageReferences("```md\n![Code](images/a.png)\n```"))
        #expect(!MarkdownSaveAs.hasLocalImageReferences("Nur Text ohne Bilder"))
    }

}
