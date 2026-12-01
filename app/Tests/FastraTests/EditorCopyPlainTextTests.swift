// EditorCopyPlainTextTests.swift
//
// Regressionstest für den build.sh-Patch 4o („Plain-Text-Copy"). Upstream legt
// beim Kopieren einen attributierten Text aufs Clipboard; oberster Flavor ist
// dann RTF. Programme mit Rich-Text-Vorrang übernehmen so nicht nur
// Editorschrift und -farbe — ihr Weg über RTF/HTML verliert außerdem den
// Emoji-Variantenselektor U+FE0F, aus ⏸️ wird ⏸.
//
// Der Test prüft das reale Verhalten, nicht die Patch-Zeile: Was landet nach
// einem echten `copy(_:)` auf dem Pasteboard?

import AppKit
import Testing
import CodeEditTextView
@testable import Fastra

@MainActor
func withEditorTestPasteboard(for textView: CodeEditTextView.TextView, _ body: (NSPasteboard) -> Void) {
    let pasteboard = NSPasteboard.withUniqueName()
    textView.fastraPasteboardOverride = pasteboard
    defer {
        textView.fastraPasteboardOverride = nil
        pasteboard.releaseGlobally()
    }
    body(pasteboard)
}

@Test("Editor-Copy legt reinen Text ohne RTF aufs Clipboard")
@MainActor
func editorCopyWritesPlainText() {
    let textView = CodeEditTextView.TextView(string: "Pause ⏸️ Ende\n")
    textView.frame = NSRect(x: 0, y: 0, width: 400, height: 200)
    textView.layoutManager.layoutLines()
    textView.selectionManager.setSelectedRange(NSRange(location: 6, length: 2))

    withEditorTestPasteboard(for: textView) { pasteboard in
        textView.copy(textView)
        let types = pasteboard.types ?? []
        #expect(!types.contains(.rtf), "Ein Plaintext-Editor darf kein RTF anbieten")
        #expect(pasteboard.string(forType: .string) == "\u{23F8}\u{FE0F}")
    }
}

@Test("Mehrere Einfügemarken kommen zeilenweise verbunden an")
@MainActor
func editorCopyJoinsMultipleSelections() {
    let textView = CodeEditTextView.TextView(string: "alpha\nbeta\ngamma\n")
    textView.frame = NSRect(x: 0, y: 0, width: 400, height: 200)
    textView.layoutManager.layoutLines()
    textView.selectionManager.setSelectedRanges([
        NSRange(location: 0, length: 5),    // alpha
        NSRange(location: 11, length: 5)    // gamma
    ])

    withEditorTestPasteboard(for: textView) { pasteboard in
        textView.copy(textView)
        // Upstream schrieb hier zwei getrennte Pasteboard-Objekte; beim
        // Einfügen kam nur das erste an.
        #expect(pasteboard.string(forType: .string) == "alpha\ngamma")
    }
}

@Test("Copy ohne Auswahl lässt das Clipboard unangetastet")
@MainActor
func editorCopyKeepsClipboardWithoutSelection() {
    let textView = CodeEditTextView.TextView(string: "alpha\n")
    textView.frame = NSRect(x: 0, y: 0, width: 400, height: 200)
    textView.layoutManager.layoutLines()
    textView.selectionManager.setSelectedRange(NSRange(location: 2, length: 0))

    withEditorTestPasteboard(for: textView) { pasteboard in
        pasteboard.clearContents()
        pasteboard.setString("vorher", forType: .string)
        let countBeforeCopy = pasteboard.changeCount
        textView.copy(textView)
        #expect(pasteboard.changeCount == countBeforeCopy)
        #expect(pasteboard.string(forType: .string) == "vorher")
    }
}

@Test("Quelltext-Copy und Paste erhalten Protokolllisten mit Gleichheitszeichen bytegenau")
@MainActor
func editorCopyPastePreservesProtocolEquals() {
    let source = "- Weitere Funktionen =\n    - Kopierte Feldinhalte = OK\n    - Export als CSV =\n"
    let textView = CodeEditTextView.TextView(string: source)
    textView.frame = NSRect(x: 0, y: 0, width: 700, height: 400)
    textView.layoutManager.layoutLines()
    textView.selectionManager.setSelectedRange(NSRange(location: 0, length: (source as NSString).length))

    withEditorTestPasteboard(for: textView) { pasteboard in
        textView.copy(textView)
        #expect(pasteboard.string(forType: .string) == source)
        textView.selectionManager.setSelectedRange(NSRange(location: (source as NSString).length, length: 0))
        textView.paste(textView)
        #expect(textView.string == source + source)
    }
}
