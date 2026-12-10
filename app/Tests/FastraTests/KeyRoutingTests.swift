// KeyRoutingTests.swift
//
// Deckt die reine Shortcut-Entscheidungslogik ab (CMD+F, CMD+SHIFT+F,
// ESC). Diese Tests sind der Regressions-Schutz gegen den wiederkehrenden
// „Zombie-Find-Bar"-Bug: Der lokale Monitor fängt CMD+F anhand
// von `KeyRouting.route` vor der NSTextView ab.

import Testing
import AppKit
@testable import Fastra

@Test("CMD+F → Datei-Suche")
func cmdF_showsFileSearch() {
    let route = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [.command],
        charactersIgnoringModifiers: "f",
        keyCode: 3,
        isSearchWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(route == .showSearchFile)
    #expect(KeyRouting.notificationName(for: route) == .fastraShowSearchFile)
}

@Test("CMD+SHIFT+F → Ordner-Suche")
func cmdShiftF_showsFolderSearch() {
    let route = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [.command, .shift],
        charactersIgnoringModifiers: "f",
        keyCode: 3,
        isSearchWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(route == .showSearchFolder)
    #expect(KeyRouting.notificationName(for: route) == .fastraShowSearchFolder)
}

@Test("Großbuchstabe F wird wie f behandelt")
func cmdF_uppercase() {
    let route = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [.command],
        charactersIgnoringModifiers: "F",
        keyCode: 3,
        isSearchWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(route == .showSearchFile)
}

@Test("⌥⇧F erreicht den Formatierbefehl aus Dokument und Suchmaske",
      arguments: [false, true])
func optionShiftF_routesFromDocumentOrSearch(searchIsKey: Bool) {
    let route = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [.option, .shift],
        charactersIgnoringModifiers: "F",
        keyCode: 3,
        isSearchWindowKey: searchIsKey,
        isDocumentWindowKey: !searchIsKey
    )
    #expect(route == .formatDocument)
}

@Test("⌥⇧F bleibt bei einem Hilfsfenster frei")
func optionShiftF_passesThroughForHelp() {
    let route = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [.option, .shift],
        charactersIgnoringModifiers: "F",
        keyCode: 3,
        isSearchWindowKey: false,
        isHelpWindowKey: true
    )
    #expect(route == .passThrough)
}

@Test("CMD+CTRL+F wird NICHT gekapert")
func cmdCtrlF_passesThrough() {
    let route = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [.command, .control],
        charactersIgnoringModifiers: "f",
        keyCode: 3,
        isSearchWindowKey: false
    )
    #expect(route == .passThrough)
    #expect(KeyRouting.notificationName(for: route) == nil)
}

@Test("CMD+OPT+F wird NICHT gekapert")
func cmdOptF_passesThrough() {
    let route = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [.command, .option],
        charactersIgnoringModifiers: "f",
        keyCode: 3,
        isSearchWindowKey: false
    )
    #expect(route == .passThrough)
}

@Test("F ohne CMD läuft normal durch (Tippen)")
func plainF_passesThrough() {
    let route = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [],
        charactersIgnoringModifiers: "f",
        keyCode: 3,
        isSearchWindowKey: false
    )
    #expect(route == .passThrough)
}

@Test("Nicht-keyDown (z.B. keyUp) wird nie abgefangen")
func nonKeyDown_passesThrough() {
    let route = KeyRouting.route(
        isKeyDown: false,
        modifierFlags: [.command],
        charactersIgnoringModifiers: "f",
        keyCode: 3,
        isSearchWindowKey: false
    )
    #expect(route == .passThrough)
}

@Test("Home/FN+← springt im Editor an den Dokumentanfang")
func home_movesToBeginningOfDocument() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.function],
        charactersIgnoringModifiers: nil, keyCode: KeyRouting.homeKeyCode,
        isSearchWindowKey: false
    )
    #expect(route == .moveToBeginningOfDocument(modifySelection: false))
}

@Test("Shift+End/FN+⇧→ erweitert die Auswahl bis zum Dokumentende")
func shiftEnd_movesToEndOfDocumentAndModifiesSelection() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.function, .shift],
        charactersIgnoringModifiers: nil, keyCode: KeyRouting.endKeyCode,
        isSearchWindowKey: false
    )
    #expect(route == .moveToEndOfDocument(modifySelection: true))
}

@Test("CMD+Home bleibt ein System-Shortcut")
func cmdHome_passesThrough() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: nil, keyCode: KeyRouting.homeKeyCode,
        isSearchWindowKey: false
    )
    #expect(route == .passThrough)
}

@Test("CMD+W schließt Suchmaske nur, wenn sie Key-Window ist")
func cmdW_hidesOnlyWhenSearchKey() {
    let whenKey = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "w", keyCode: 13,
        isSearchWindowKey: true
    )
    #expect(whenKey == .hideSearch)

    let whenNotKey = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "w", keyCode: 13,
        isSearchWindowKey: false
    )
    #expect(whenNotKey == .passThrough)
}

@Test("CMD+W schließt nur ein vorderes Hilfe-Fenster")
func cmdW_closesOnlyWhenHelpIsKey() {
    let help = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "w", keyCode: 13,
        isSearchWindowKey: false, isHelpWindowKey: true
    )
    #expect(help == .closeHelp)

    let document = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "w", keyCode: 13,
        isSearchWindowKey: false, isHelpWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(document == .closeDocument)

    let unknown = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "w", keyCode: 13,
        isSearchWindowKey: false, isHelpWindowKey: false,
        isDocumentWindowKey: false
    )
    #expect(unknown == .passThrough)
}

@Test("CMD+SHIFT+W wird nicht als Maske-Schließen behandelt")
func cmdShiftW_passesThrough() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command, .shift],
        charactersIgnoringModifiers: "w", keyCode: 13,
        isSearchWindowKey: true
    )
    #expect(route == .passThrough)
}

@Test("ESC schließt Suchmaske nur, wenn sie Key-Window ist")
func esc_hidesOnlyWhenSearchKey() {
    let whenKey = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [],
        charactersIgnoringModifiers: nil,
        keyCode: KeyRouting.escapeKeyCode,
        isSearchWindowKey: true
    )
    #expect(whenKey == .hideSearch)

    let whenNotKey = KeyRouting.route(
        isKeyDown: true,
        modifierFlags: [],
        charactersIgnoringModifiers: nil,
        keyCode: KeyRouting.escapeKeyCode,
        isSearchWindowKey: false
    )
    #expect(whenNotKey == .passThrough)
}

// MARK: - CMD+G / CMD+SHIFT+G — Treffer-Navigation

@Test("CMD+G → gotoNextMatch")
func cmdG_gotoNextMatch() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "g", keyCode: 5,
        isSearchWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(route == .gotoNextMatch)
    #expect(KeyRouting.notificationName(for: route) == .fastraGotoNextMatch)
}

@Test("CMD+SHIFT+G → gotoPreviousMatch")
func cmdShiftG_gotoPreviousMatch() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command, .shift],
        charactersIgnoringModifiers: "g", keyCode: 5,
        isSearchWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(route == .gotoPreviousMatch)
    #expect(KeyRouting.notificationName(for: route) == .fastraGotoPreviousMatch)
}

@Test("CMD+CTRL+G wird NICHT gekapert")
func cmdCtrlG_passesThrough() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command, .control],
        charactersIgnoringModifiers: "g", keyCode: 5,
        isSearchWindowKey: false
    )
    #expect(route == .passThrough)
}

@Test("CMD+G greift unabhängig davon, ob Suchmaske vorne ist")
func cmdG_worksRegardlessOfKeyWindow() {
    let inSearch = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "g", keyCode: 5,
        isSearchWindowKey: true
    )
    let inEditor = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "g", keyCode: 5,
        isSearchWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(inSearch == .gotoNextMatch)
    #expect(inEditor == .gotoNextMatch)
}

@Test("CMD+J → showGotoLine")
func cmdJ_showsGotoLine() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "j", keyCode: 38,
        isSearchWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(route == .showGotoLine)
    #expect(KeyRouting.notificationName(for: route) == .fastraShowGotoLine)
}

@Test("CMD+SHIFT+J wird NICHT als showGotoLine gewertet")
func cmdShiftJ_passesThrough() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command, .shift],
        charactersIgnoringModifiers: "j", keyCode: 38,
        isSearchWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(route == .passThrough)
}

@Test("Dokumentbefehle bleiben bei einem Hilfsfenster im Vordergrund wirkungslos")
func documentCommands_passThroughForUtilityWindow() {
    for key in ["f", "g", "j"] {
        let route = KeyRouting.route(
            isKeyDown: true, modifierFlags: [.command],
            charactersIgnoringModifiers: key, keyCode: 0,
            isSearchWindowKey: false,
            isHelpWindowKey: true,
            isDocumentWindowKey: false
        )
        #expect(route == .passThrough)
    }
}

@Test("CMD+T mit 4D-Makro-Kürzel wird zum Makro geroutet")
func cmdT_runsFourDMacroWhenShortcutExists() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "t", keyCode: 17,
        isSearchWindowKey: false,
        isDocumentWindowKey: true,
        fourDMacroShortcuts: ["t", "#"]
    )
    #expect(route == .runFourDMacro("t"))
}

@Test("CMD+T ohne aktives 4D-Dokument (leere Kürzelmenge) läuft normal durch")
func cmdT_passesThroughWithoutMacroShortcuts() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "t", keyCode: 17,
        isSearchWindowKey: false,
        isDocumentWindowKey: true
    )
    #expect(route == .passThrough)
}

@Test("CMD+# erreicht das Makro auch mit Shift (US-Layout: ⇧3)")
func cmdHash_allowsShift() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command, .shift],
        charactersIgnoringModifiers: "#", keyCode: 20,
        isSearchWindowKey: false,
        isDocumentWindowKey: true,
        fourDMacroShortcuts: ["#"]
    )
    #expect(route == .runFourDMacro("#"))
}

@Test("CMD+OPT+T wird trotz Makro-Kürzel NICHT gekapert")
func cmdOptT_passesThroughDespiteMacro() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command, .option],
        charactersIgnoringModifiers: "t", keyCode: 17,
        isSearchWindowKey: false,
        isDocumentWindowKey: true,
        fourDMacroShortcuts: ["t"]
    )
    #expect(route == .passThrough)
}

@Test("Makro-Kürzel greifen nicht, wenn nur die Suchmaske vorn ist")
func macroShortcut_requiresDocumentWindow() {
    let route = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "t", keyCode: 17,
        isSearchWindowKey: true,
        isDocumentWindowKey: false,
        fourDMacroShortcuts: ["t"]
    )
    #expect(route == .passThrough)
}

@Test("⌥⌘F öffnet ausschließlich im formatierten Dokument die Quelltextsuche")
func markdownSourceSearchShortcut() {
    let route = KeyRouting.route(isKeyDown: true, modifierFlags: [.command, .option],
        charactersIgnoringModifiers: "f", keyCode: 3, isSearchWindowKey: false,
        isDocumentWindowKey: true, isMarkdownVisual: true)
    #expect(route == .showSearchSource)
    #expect(KeyRouting.notificationName(for: route) == .fastraShowSearchFile)
    let background = KeyRouting.route(isKeyDown: true, modifierFlags: [.command, .option],
        charactersIgnoringModifiers: "f", keyCode: 3, isSearchWindowKey: false,
        isDocumentWindowKey: false, isMarkdownVisual: true)
    #expect(background == .passThrough)
}

@Test("Command-Shift-Pfeile gelten nur im Dokumentfenster", arguments: [123, 124])
func lineBoundaryShortcutRouting(_ keyCode: UInt16) {
    let characters = keyCode == 123 ? "\u{F702}" : "\u{F703}"
    for document in [false, true] {
        let route = KeyRouting.route(isKeyDown: true, modifierFlags: [.command, .shift],
            charactersIgnoringModifiers: characters, keyCode: keyCode,
            isSearchWindowKey: false, isDocumentWindowKey: document)
        #expect(route == (document ? .extendSelectionToLineBoundary(backward: keyCode == 123) : .passThrough))
    }
    let otherModifiers: [NSEvent.ModifierFlags] = [[.option, .shift], [.command, .shift, .option], [.command, .shift, .control]]
    for modifiers in otherModifiers {
        #expect(KeyRouting.route(isKeyDown: true, modifierFlags: modifiers,
            charactersIgnoringModifiers: characters, keyCode: keyCode,
            isSearchWindowKey: false, isDocumentWindowKey: true) == .passThrough)
    }
}

@Test("⌘I und ⌥⌘↩ werden im Dokumentfenster als Markdown-Formatkürzel geroutet")
func markdownItalicAndHardBreakRouting() {
    let italic = KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "i", keyCode: 34,
        isSearchWindowKey: false, isDocumentWindowKey: true
    )
    #expect(italic == .markdownFormat(.italic))
    #expect(KeyRouting.notificationName(for: italic) == nil)

    for keyCode in [KeyRouting.returnKeyCode, KeyRouting.keypadEnterKeyCode] {
        let hardBreak = KeyRouting.route(
            isKeyDown: true, modifierFlags: [.command, .option],
            charactersIgnoringModifiers: "\r", keyCode: keyCode,
            isSearchWindowKey: false, isDocumentWindowKey: true
        )
        #expect(hardBreak == .markdownFormat(.hardBreak))
        #expect(KeyRouting.notificationName(for: hardBreak) == nil)
    }

    // Such- und Hilfefenster bleiben unberührt.
    #expect(KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command],
        charactersIgnoringModifiers: "i", keyCode: 34,
        isSearchWindowKey: true, isDocumentWindowKey: false
    ) == .passThrough)
    #expect(KeyRouting.route(
        isKeyDown: true, modifierFlags: [.command, .option],
        charactersIgnoringModifiers: "\r", keyCode: KeyRouting.returnKeyCode,
        isSearchWindowKey: true, isDocumentWindowKey: false
    ) == .passThrough)
}
