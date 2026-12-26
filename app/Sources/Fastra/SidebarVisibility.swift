// SidebarVisibility.swift
//
// Ohne geöffneten Ordner oder Repo keine Seitenleiste, auch bei mehreren
// Tabs. Der Nutzerschalter gilt erst mit Projekt und ausreichend Platz. Bei offenem Projekt bleibt
// die Hierarchie beim Ausblenden montiert und schrumpft auf Breite 0, damit
// Dateibaum, FSEvents-Watcher und Cache nicht neu aufgebaut werden müssen.
// `sidebartoggle` misst Dauer und Speicher über hunderte Umschaltungen.

import Foundation

enum SidebarVisibility {
    static let minimumEditorWidth: CGFloat = 240
    static let minimumPreviewWidth: CGFloat = 260

    static func maximumWidth(_ width: CGFloat) -> CGFloat {
        guard width > 0 else { return CGFloat(SidebarLayout.maximumSidebarWidth) }
        return CGFloat(SplitterSizing.leadingMaximum(
            total: Double(width), splitter: Double(ResizableDivider.thickness),
            minimumLeading: SidebarLayout.minimumSidebarWidth,
            minimumTrailing: Double(minimumEditorWidth),
            absoluteMaximum: SidebarLayout.maximumSidebarWidth))
    }

    static func effectiveWidth(_ requested: Double, in width: CGFloat) -> CGFloat {
        min(CGFloat(max(requested, SidebarLayout.minimumSidebarWidth)), maximumWidth(width))
    }

    static func fitsSidebar(_ width: CGFloat) -> Bool {
        width == 0 || width >= SidebarLayout.minimumSidebarWidth + ResizableDivider.thickness + minimumEditorWidth
    }

    static func fitsPreview(_ width: CGFloat, occupiedLeading: CGFloat) -> Bool {
        width == 0 || width >= occupiedLeading + minimumEditorWidth + ResizableDivider.thickness + minimumPreviewWidth
    }

    /// Titelzeile und Editor reservieren denselben Platz. Vor der ersten
    /// Breitenmessung (0) gilt zunächst die gespeicherte Einstellung.
    static func isVisible(userWantsSidebar: Bool, hasProject: Bool, contentWidth: CGFloat = 0) -> Bool {
        hasProject && userWantsSidebar && fitsSidebar(contentWidth)
    }

    /// Eingehängt, solange ein Projekt offen ist — unabhängig vom Schalter.
    /// Umschalten ist dann nur eine Breitenänderung, kein Neuaufbau.
    static func isMounted(hasProject: Bool) -> Bool {
        hasProject
    }

    /// Der Umschalter im Fenster-Chrome ist nur mit Projekt sinnvoll; ohne
    /// Projekt gäbe es nichts ein- oder auszublenden.
    static func offersToggle(hasProject: Bool) -> Bool {
        hasProject
    }
}
