import AppKit
import SwiftUI
import Testing
import WebKit
@testable import Fastra

extension MarkdownVisualTests {
    @Test("Tabellen und Speicherhinweise lassen den sichtbaren Ausschnitt unverändert")
    @MainActor
    func visualToolbarGeometry() async throws {
        let workspace = Workspace()
        let filler = String(repeating: "Absatz mit **Fettdruck** und ==Hervorhebung==.\n\n", count: 25)
        let source = filler + "| Titel | Wert |\n| --- | --- |\n| Zeile | Text |\n\n" + "**Eintrag**\n\n  \n\nAbsatz unter der Leerzeile.\n\n" + filler
        var tab = EditorTab(title: "Bericht.md", path: "", content: source)
        tab.markdownVisualOverride = true
        workspace.tabs = [tab]
        workspace.activeTabID = tab.id
        let host = NSHostingView(rootView: EditorView().environmentObject(workspace))
        host.frame = NSRect(x: 0, y: 0, width: 950, height: 600)
        let window = NSWindow(contentRect: host.frame, styleMask: [.titled], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = host
        WorkspaceWindowRegistry.register(workspace, for: window)
        window.alphaValue = 0
        window.setFrameOrigin(NSPoint(x: -10_000, y: -10_000))
        window.orderBack(nil)
        let key = "markdown.tableTools"
        let initial = AppDefaults.store.object(forKey: key)
        defer {
            AppDefaults.store.set(initial, forKey: key)
            WorkspaceWindowRegistry.unregister(window)
            window.close()
        }
        try #require(await waitUntil { workspace.visualMarkdownEditor?.ready == true })
        let web = try #require(workspace.visualMarkdownEditor?.web)
        let diagnostic = workspace.markdownVisualDiagnostics
        func position() async throws -> [Double] {
            host.layoutSubtreeIfNeeded()
            try await Task.sleep(for: .milliseconds(120))
            let rect = web.convert(web.bounds, to: nil)
            let y = try #require(try await web.evaluateJavaScript("window.scrollY") as? Double)
            return [rect.minY, rect.height, y]
        }
        let start = try await position()
        diagnostic.recordLiveCheck(outcome: .breaks, revision: 0, eventCount: 0, redactedReport: nil, fullReport: nil)
        #expect(try await position() == start)
        let first = try #require(try await web.evaluateJavaScript("""
            (() => { const r = document.querySelector('#fastra-visual p').getBoundingClientRect();
              return [r.left + 8, r.top + r.height / 2]; })()
            """) as? [Double])
        let point = web.convert(NSPoint(x: first[0], y: web.isFlipped ? first[1] : web.bounds.height - first[1]), to: nil)
        // Normale Trefferprüfung im gesamten Fenster, nicht direkt im WebView.
        let receiver = try #require(host.hitTest(host.convert(point, from: nil)))
        #expect(receiver === web || receiver.isDescendant(of: web))
        diagnostic.recordLiveCheck(outcome: .ok, revision: 0, eventCount: 0, redactedReport: nil, fullReport: nil)
        _ = try await web.evaluateJavaScript("document.querySelector('table').scrollIntoView({block:'center'})")
        let original = try await position()
        try #require(original[2] > 0)
        _ = try await web.evaluateJavaScript("""
            {const cell = document.querySelector('td'), r = document.createRange();
             r.selectNodeContents(cell); r.collapse(true);
             getSelection().removeAllRanges(); getSelection().addRange(r);}
            """)
        try #require(await waitUntil { workspace.markdownTable.context?.row == 1 })
        #expect(try await position() == original)
        AppDefaults.store.set(true, forKey: key)
        try #require(await waitUntil { AppDefaults.store.bool(forKey: key) })
        #expect(try await position() == original)
        diagnostic.recordLiveCheck(outcome: .format, revision: 1, eventCount: 0, redactedReport: nil, fullReport: nil)
        #expect(try await position() == original)
        if let directory = ProcessInfo.processInfo.environment["FASTRA_MD_TABLE_DIR"] {
            let bitmap = try #require(host.bitmapImageRepForCachingDisplay(in: host.bounds))
            host.cacheDisplay(in: host.bounds, to: bitmap)
            let png = try #require(bitmap.representation(using: .png, properties: [:]))
            try png.write(to: URL(fileURLWithPath: directory).appendingPathComponent("toolbar.png"))
        }
        diagnostic.dismissBanner()
        #expect(try await position() == original)
        // Der Klick trifft eine schon sichtbare Textzeile im unteren Drittel.
        let hit = try #require(try await web.evaluateJavaScript("""
            (() => {
                const r = Array.from(document.querySelectorAll('#fastra-visual p'))
                    .find(p => p.textContent.startsWith('Absatz unter')).getBoundingClientRect();
                return [r.left + 12, r.top + r.height / 2, innerHeight];
            })()
            """) as? [Double])
        try #require(hit[1] > hit[2] * 0.66 && hit[1] < hit[2] * 0.93)
        let target = web.convert(NSPoint(x: hit[0], y: web.isFlipped ? hit[1] : web.bounds.height - hit[1]), to: nil)
        for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
            let event = try #require(NSEvent.mouseEvent(with: type, location: target, modifierFlags: [],
                timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
                context: nil, eventNumber: 1, clickCount: 1, pressure: 1))
            if type == .leftMouseDown { web.mouseDown(with: event) } else { web.mouseUp(with: event) }
        }
        try #require(await waitUntil { workspace.markdownTable.context == nil })
        #expect(try await position() == original)
        #expect(try await web.evaluateJavaScript("getSelection().anchorNode.textContent.startsWith('Absatz unter')") as? Bool == true)
        let arrow = try #require(NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: .function,
            timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
            context: nil, characters: "\u{F700}", charactersIgnoringModifiers: "\u{F700}", isARepeat: false, keyCode: 126))
        web.keyDown(with: arrow)
        try await Task.sleep(for: .milliseconds(200))
        let selection = try await web.evaluateJavaScript("""
            (()=>{const n=getSelection().anchorNode;return (n.nodeType===1?n:n.parentElement).outerHTML.slice(0,200)})()
            """) as? String
        try #require(selection?.contains("fastra-visible-blank-line") == true, Comment(rawValue: selection ?? "nil"))
        let input = try #require(NSEvent.keyEvent(with: .keyDown, location: .zero, modifierFlags: [],
            timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: window.windowNumber,
            context: nil, characters: "x", charactersIgnoringModifiers: "x", isARepeat: false, keyCode: 7))
        web.keyDown(with: input)
        let expected = source.replacingOccurrences(of: "\n\n  \n\n", with: "\n\nx\n\n")
        try #require(await waitUntil { workspace.activeTab?.content == expected })
    }
}
