// KeyRouting.swift
//
// Reine (UI-freie) Entscheidungs-Logik für globale Tastatur-Shortcuts.
//
// Warum eine eigene Datei mit reiner Logik?
//   Der „Zombie-Find-Bar"-Bug kam mehrfach zurück, weil die Shortcut-
//   Behandlung tief in AppKit-Glue (NSApplication-Subklasse, NSEvent-
//   Monitor) steckte — dort ist sie praktisch nicht automatisiert
//   testbar, und sie existierte in zwei Kopien (sendEvent + Monitor),
//   die auseinanderlaufen konnten.
//
//   Lösung: die Entscheidung „welches Event löst welche Aktion aus" ist
//   hier als reine Funktion gekapselt. Der lokale Monitor in AppDelegate
//   führt die ermittelte Aktion aus; KeyRoutingTests prüfen die Entscheidung.

import AppKit

/// Welche App-Aktion ein Tasten-Event auslöst.
enum KeyRoute: Equatable {
    /// CMD+F — Suchmaske im Datei-Modus zeigen.
    case showSearchFile
    /// ⌥⌘F — explizite Quelltextsuche aus dem formatierten Markdown.
    case showSearchSource
    /// CMD+SHIFT+F — Suchmaske im Ordner-Modus zeigen.
    case showSearchFolder
    /// ESC bei aktiver Suchmaske — ausblenden.
    case hideSearch
    /// CMD+W bei vorderem Hilfe-Fenster — nur die Hilfe schließen.
    case closeHelp
    /// CMD+W bei einem echten vorderen Dokumentfenster — dessen Workspace
    /// direkt schließen, statt das Ziel später aus globalem Zustand zu raten.
    case closeDocument
    /// CMD+G — zum nächsten Treffer springen.
    case gotoNextMatch
    /// CMD+SHIFT+G — zum vorigen Treffer springen.
    case gotoPreviousMatch
    /// CMD+J — „Zu Zeile springen"-Dialog öffnen.
    case showGotoLine
    /// Home bzw. FN+← — an den Anfang des Dokuments springen.
    case moveToBeginningOfDocument(modifySelection: Bool)
    /// End bzw. FN+→ — an das Ende des Dokuments springen.
    case moveToEndOfDocument(modifySelection: Bool)
    /// CMD+SHIFT+←/→ erweitert die Auswahl bis zur sichtbaren Zeilengrenze.
    case extendSelectionToLineBoundary(backward: Bool)
    /// CMD+B wählt einen Klammerblock oder formatiert Markdown fett.
    case selectBracketBlockOrBold
    /// Markdown-Formatkürzel (z. B. ⌘I, ⌥⌘↩), die WKWebView sonst vor dem
    /// Hauptmenü abfängt.
    case markdownFormat(MarkdownFormatCommand)
    /// ⌥⇧F formatiert das Dokument des aktiven Fensters oder der Suchmaske.
    case formatDocument
    /// CMD+<Kürzel> eines 4D-Makros bei aktiver `.4dm`-Datei. Kontextsensitiv
    /// gewinnt das Makro über gleichlautende Menü-Shortcuts (⌘T „Neuer Tab"),
    /// weil die Kürzelmenge nur bei aktiver 4D-Methode überhaupt gefüllt ist.
    case runFourDMacro(Character)
    /// Event nicht abfangen — normal weiterreichen.
    case passThrough
}

enum KeyRouting {
    /// macOS-Keycode der ESC-Taste.
    static let escapeKeyCode: UInt16 = 53
    /// macOS-Keycodes für Return und Numpad-Enter.
    static let returnKeyCode: UInt16 = 36
    static let keypadEnterKeyCode: UInt16 = 76
    /// macOS-Keycodes der echten Home-/End-Tasten. Die eingebaute
    /// MacBook-Tastatur sendet dieselben Codes für FN+← beziehungsweise FN+→.
    static let homeKeyCode: UInt16 = 115
    static let endKeyCode: UInt16 = 119

    /// Entscheidet rein anhand der Event-Eigenschaften, welche Aktion ein
    /// Tasten-Event auslöst. Keine Seiteneffekte, kein AppKit-State außer
    /// den übergebenen Werten — dadurch vollständig unit-testbar.
    ///
    /// - Parameters:
    ///   - isKeyDown: `true`, wenn es sich um ein `keyDown`-Event handelt.
    ///   - modifierFlags: Modifier des Events.
    ///   - charactersIgnoringModifiers: Zeichen ohne Modifier-Einfluss.
    ///   - keyCode: Hardware-Keycode (für ESC).
    ///   - isSearchWindowKey: Ob die Suchmaske gerade Key-Window ist.
    ///   - isHelpWindowKey: Ob das Hilfe-Fenster gerade Key-Window ist.
    static func route(
        isKeyDown: Bool,
        modifierFlags: NSEvent.ModifierFlags,
        charactersIgnoringModifiers: String?,
        keyCode: UInt16,
        isSearchWindowKey: Bool,
        isHelpWindowKey: Bool = false,
        isDocumentWindowKey: Bool = false,
        isMarkdownVisual: Bool = false,
        fourDMacroShortcuts: Set<Character> = []
    ) -> KeyRoute {
        guard isKeyDown else { return .passThrough }

        // CodeEditTextView kennt die AppKit-Aktionen „zum Dokumentanfang/-ende",
        // ordnet die Home-/End-Keycodes aber nicht selbst zuverlässig zu.
        // Shift erweitert dabei – wie in nativen Editoren üblich – die Auswahl.
        // Command, Option und Control bleiben ausdrücklich unangetastet, damit
        // bestehende System- und Nutzer-Shortcuts weiterhin durchgereicht werden.
        let navigationModifiers = modifierFlags.intersection([.command, .option, .control])
        if navigationModifiers.isEmpty {
            let modifiesSelection = modifierFlags.contains(.shift)
            if keyCode == homeKeyCode {
                return .moveToBeginningOfDocument(modifySelection: modifiesSelection)
            }
            if keyCode == endKeyCode {
                return .moveToEndOfDocument(modifySelection: modifiesSelection)
            }
        }

        if isDocumentWindowKey,
           modifierFlags.intersection([.command, .shift, .option, .control]) == [.command, .shift],
           keyCode == 123 || keyCode == 124 {
            return .extendSelectionToLineBoundary(backward: keyCode == 123)
        }

        // ESC blendet die Suchmaske aus — aber nur, wenn sie vorn ist.
        // Sonst nicht abfangen (würde andere Dialoge/Menüs stören).
        if keyCode == escapeKeyCode {
            return isSearchWindowKey ? .hideSearch : .passThrough
        }

        // CMD+W bei vorderer Suchmaske → ausblenden (wie roter Knopf/ESC),
        // bei der Hilfe → nur deren eigenes Fenster schließen. Sonst
        // durchreichen, damit CMD+W im Hauptfenster den aktiven Tab schließt.
        if modifierFlags.contains(.command),
           charactersIgnoringModifiers?.lowercased() == "w" {
            let extra = modifierFlags.intersection([.option, .control, .shift])
            guard extra.isEmpty else { return .passThrough }
            if isHelpWindowKey { return .closeHelp }
            if isSearchWindowKey { return .hideSearch }
            return isDocumentWindowKey ? .closeDocument : .passThrough
        }

        // Dokumentbefehle dürfen kein dahinterliegendes Editorfenster treffen,
        // während Hilfe, Einstellungen oder „Über Fastra“ vorn sind. Die
        // Suchmaske bleibt ein erlaubtes Ziel desselben Workspace.
        guard isDocumentWindowKey || isSearchWindowKey else {
            return .passThrough
        }

        if charactersIgnoringModifiers?.lowercased() == "f",
           modifierFlags.intersection([.command, .option, .control, .shift]) == [.option, .shift] {
            return .formatDocument
        }

        // CMD+<Kürzel> eines 4D-Makros (z. B. ⌘# „Methode analysieren und
        // ergänzen", ⌘T „Kürzel und Datum einsetzen"). Nur im echten
        // Dokumentfenster; die Kürzelmenge ist ausschließlich bei aktiver
        // `.4dm`-Datei gefüllt — überall sonst behalten ⌘T & Co. ihre
        // normale Bedeutung. Shift bleibt erlaubt (auf US-Layouts liegt „#"
        // auf ⇧3), Option/Control brechen bewusst ab.
        if isDocumentWindowKey, !fourDMacroShortcuts.isEmpty,
           modifierFlags.contains(.command),
           let characters = charactersIgnoringModifiers?.lowercased(),
           characters.count == 1,
           let key = characters.first,
           fourDMacroShortcuts.contains(key) {
            let extra = modifierFlags.intersection([.option, .control])
            if extra.isEmpty {
                return .runFourDMacro(key)
            }
        }

        if isDocumentWindowKey,
           charactersIgnoringModifiers?.lowercased() == "b",
           modifierFlags.intersection([.command, .option, .control, .shift]) == .command {
            return .selectBracketBlockOrBold
        }

        if isDocumentWindowKey,
           charactersIgnoringModifiers?.lowercased() == "i",
           modifierFlags.intersection([.command, .option, .control, .shift]) == .command {
            return .markdownFormat(.italic)
        }

        if isDocumentWindowKey,
           (keyCode == returnKeyCode || keyCode == keypadEnterKeyCode || charactersIgnoringModifiers == "\r"),
           modifierFlags.intersection([.command, .option, .control, .shift]) == [.command, .option] {
            return .markdownFormat(.hardBreak)
        }

        if isDocumentWindowKey, isMarkdownVisual,
           charactersIgnoringModifiers?.lowercased() == "f",
           modifierFlags.intersection([.command, .option, .control, .shift]) == [.command, .option] {
            return .showSearchSource
        }

        // CMD+G / CMD+SHIFT+G — Treffer-Navigation.
        if modifierFlags.contains(.command),
           charactersIgnoringModifiers?.lowercased() == "g" {
            let extra = modifierFlags.intersection([.option, .control])
            guard extra.isEmpty else { return .passThrough }
            return modifierFlags.contains(.shift) ? .gotoPreviousMatch : .gotoNextMatch
        }

        // CMD+J — Zu-Zeile-Springen.
        if modifierFlags.contains(.command),
           charactersIgnoringModifiers?.lowercased() == "j" {
            let extra = modifierFlags.intersection([.option, .control, .shift])
            guard extra.isEmpty else { return .passThrough }
            return .showGotoLine
        }

        // Ab hier nur noch CMD+F / CMD+SHIFT+F.
        guard modifierFlags.contains(.command),
              charactersIgnoringModifiers?.lowercased() == "f" else {
            return .passThrough
        }

        // Weitere Modifier (Option, Control) ausschließen — damit wir
        // z.B. CMD+CTRL+F nicht versehentlich kapern.
        let extra = modifierFlags.intersection([.option, .control])
        guard extra.isEmpty else { return .passThrough }

        return modifierFlags.contains(.shift) ? .showSearchFolder : .showSearchFile
    }

    /// Notification, die für eine abzufangende Route gepostet wird, oder
    /// `nil` bei `.passThrough`.
    static func notificationName(for route: KeyRoute) -> Notification.Name? {
        switch route {
        case .showSearchFile, .showSearchSource: return .fastraShowSearchFile
        case .showSearchFolder:   return .fastraShowSearchFolder
        case .hideSearch:         return .fastraHideSearch
        case .gotoNextMatch:      return .fastraGotoNextMatch
        case .gotoPreviousMatch:  return .fastraGotoPreviousMatch
        case .showGotoLine:       return .fastraShowGotoLine
        case .closeHelp, .closeDocument,
             .moveToBeginningOfDocument, .moveToEndOfDocument, .extendSelectionToLineBoundary,
             .runFourDMacro, .selectBracketBlockOrBold, .markdownFormat, .formatDocument:
            // Diese Aktionen gehen direkt an die fokussierte Editor-TextView
            // bzw. den Workspace des Key-Windows; eine globale Notification
            // würde Suchfelder oder fremde Fenster versehentlich erfassen.
            return nil
        case .passThrough:        return nil
        }
    }
}
