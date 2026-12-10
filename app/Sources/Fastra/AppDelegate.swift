import AppKit
import Foundation
import CodeEditTextView
import WebKit
import Sparkle

/// Notifications, die AppDelegate beim Drücken globaler Shortcuts postet.
/// Die SwiftUI-Schicht (`ContentView`) abonniert sie und aktualisiert den
/// `Workspace`-State.
extension Notification.Name {
    /// CMD+F — Suchmaske öffnen im Datei-Modus.
    static let fastraShowSearchFile   = Notification.Name("fastra.show.search.file")
    /// CMD+SHIFT+F — Suchmaske öffnen im Ordner-Modus. Ist bereits eine
    /// befüllte Maske offen, holt der Kurzbefehl sie nur nach vorn und behält
    /// ihren Bereich (siehe `Workspace.searchScopeWhenPresenting`).
    static let fastraShowSearchFolder = Notification.Name("fastra.show.search.folder")
    /// Nur für Selbsttests (`dialoglayout`): öffnet oder schließt eines der
    /// Blätter der Suchmaske. `userInfo["sheet"]` ist "extraction",
    /// "patterns", "example", "fileset" oder "close".
    static let fastraSelfTestSearchSheet = Notification.Name("fastra.selftest.search.sheet")
    /// Menüpunkt „In Projekt oder Ordnern suchen…“ — anders als der Kurzbefehl erzwingt er
    /// den Ordner-Bereich. Ein so beschrifteter Menüpunkt muss auch wirklich
    /// die Ordnersuche zeigen; bisher blieb er bei offener, befüllter Maske im
    /// Datei- oder Projektbereich stehen.
    static let fastraShowSearchFolderForced =
        Notification.Name("fastra.show.search.folder.forced")
    /// Die Suchmaske des in `object` enthaltenen Workspace nach vorn holen und
    /// das Suchfeld fokussieren. Nötig, wenn eine Aktion die Maske bei schon
    /// gesetztem `showSearchDialog` braucht: Das Suchfenster ist kein
    /// Floating-Panel und kann hinter dem Dokumentfenster liegen, und ein
    /// unveränderter Wert löst kein `onChange` aus.
    static let fastraBringSearchToFront = Notification.Name("fastra.bring.search.to.front")
    /// ESC im Suchfenster — Suchmaske ausblenden.
    static let fastraHideSearch       = Notification.Name("fastra.hide.search")
    /// CMD+G — zum nächsten Treffer springen.
    static let fastraGotoNextMatch    = Notification.Name("fastra.goto.next.match")
    /// CMD+SHIFT+G — zum vorigen Treffer springen.
    static let fastraGotoPreviousMatch = Notification.Name("fastra.goto.previous.match")
    /// Return im Suchfeld — zum ersten Treffer springen.
    static let fastraGotoFirstMatch   = Notification.Name("fastra.goto.first.match")
    /// Editor des in `object` enthaltenen Workspace soll zur Range springen.
    /// Die explizite Zieladresse ist bei mehreren Dokumentfenstern zwingend:
    /// eine app-weite Notification ohne Workspace ließe alle Editoren reagieren.
    static let fastraJumpToRange      = Notification.Name("fastra.jump.to.range")
    /// CMD+J — Zu-Zeile-Springen-Dialog öffnen.
    static let fastraShowGotoLine     = Notification.Name("fastra.show.goto.line")
    /// Workspace ist initialisiert (`Workspace.shared` steht) — AppDelegate
    /// darf jetzt per Finder/CLI gepufferte Open-URLs ausliefern (K1).
    static let fastraWorkspaceReady   = Notification.Name("fastra.workspace.ready")

    /// Menüleisten-„Text"-Operation: `object` = `TextOpKind.rawValue` (Int).
    /// Der AppDelegate wendet sie auf den aktiven Editor an (EditorContextMenu).
    static let fastraTextOp           = Notification.Name("fastra.text.op")
    /// Eindeutige Zeilensortierung: `object` =
    /// `LineOperations.SortDirection.rawValue` (Int).
    static let fastraSortLines        = Notification.Name("fastra.sort.lines")
    /// Menüleisten-Formatierung. Der Editor-Kontext führt sie über seine
    /// native TextView aus, damit sie mit ⌘Z rückgängig gemacht werden kann.
    static let fastraFormatDocument   = Notification.Name("fastra.format.document")
    /// „Text → Dokument prüfen": JSON/XML validieren.
    static let fastraLintDocument     = Notification.Name("fastra.lint.document")
    /// „Text → Dokument minifizieren": JSON kompakt, XML konservativ.
    static let fastraMinifyDocument   = Notification.Name("fastra.minify.document")
    /// Sichtbare Rechteck-Befehle aus Menüleiste und Selbsttests.
    static let fastraPasteColumn      = Notification.Name("fastra.column.paste")
    static let fastraPasteMatchingIndentation =
        Notification.Name("fastra.paste.matchIndentation")
    static let fastraSelectColumnUp   = Notification.Name("fastra.column.select.up")
    static let fastraSelectColumnDown = Notification.Name("fastra.column.select.down")
}

/// Autosave-Name unseres Suchfensters. Konstant gehalten an einer
/// Stelle, damit AppDelegate und SearchPanelController denselben Wert
/// kennen.
enum SearchWindow {
    static let frameAutosaveName = "Fastra.SearchWindow"
    static let identifier = NSUserInterfaceItemIdentifier("Fastra.SearchWindow")

    /// Der Autosave-Name ist bei mehreren gleichzeitigen Suchfenstern nicht
    /// eindeutig verfügbar: AppKit akzeptiert ihn nur für eine Instanz. Die
    /// feste Fenster-ID klassifiziert deshalb auch den zweiten Dialog sicher.
    static func isSearchWindow(_ window: NSWindow) -> Bool {
        window.identifier == identifier
            || window.frameAutosaveName == frameAutosaveName
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {

    /// Isolierte GUI-Läufe und Selbsttests dürfen weder Sparkle-Preferences
    /// schreiben noch einen echten Appcast-Abruf auslösen.
    static func shouldStartUpdater(isSelfTestRun: Bool, isIsolated: Bool = false) -> Bool {
        !isSelfTestRun && !isIsolated
    }

    /// Schon das Erzeugen des Sparkle-Controllers aktualisiert Host-Defaults.
    /// Isolierte Prozesse brauchen ihn ausschließlich für den gezielten
    /// `updates`-Verdrahtungstest; die normale isolierte GUI erzeugt ihn nicht.
    static func shouldCreateUpdater(isSelfTestRun: Bool,
                                    requestedTest: String?, isIsolated: Bool = false) -> Bool {
        (!isSelfTestRun && !isIsolated) || (isSelfTestRun && requestedTest == "updates")
    }

    /// Sparkle verwaltet Suche, Download, Signaturprüfung, Austausch der App
    /// und Neustart. Der Controller lebt exakt einmal für die App-Laufzeit.
    private let updaterController: SPUStandardUpdaterController? = {
        guard AppDelegate.shouldCreateUpdater(
            isSelfTestRun: AppDefaults.launch.isSelfTestRun,
            requestedTest: AppDefaults.launch.requestedSelfTest,
            isIsolated: AppDefaults.isIsolated
        ) else { return nil }
        return SPUStandardUpdaterController(
            startingUpdater: AppDelegate.shouldStartUpdater(
                isSelfTestRun: AppDefaults.launch.isSelfTestRun,
                isIsolated: AppDefaults.isIsolated
            ),
            updaterDelegate: nil,
            userDriverDelegate: nil
        )
    }()
    /// SwiftUI baut das App-Menü nach `applicationDidFinishLaunching` noch
    /// einmal neu. Mehrere Menü-Notifications werden in einen Main-Runloop-
    /// Durchlauf zusammengefasst, damit der Sparkle-Eintrag danach erhalten bleibt.
    private var updateMenuInstallScheduled = false
    /// Gleiches Coalescing für den checkbaren Soft-Wrap-Menüpunkt.
    private var softWrapMenuSyncScheduled = false
    /// Gleiches Coalescing für den Umzug der Tab-Untermenüs in ein neu
    /// aufgebautes „Fenster"-Menü (`WindowsMenuTabs`).
    private var windowsMenuTabsSyncScheduled = false

    /// Hält den Local-Event-Monitor am Leben — sonst wird er deinitialisiert.
    private var keyMonitor: Any?
    /// Einmal-Beobachter für die Kaltstart-Auslieferung gepufferter
    /// Open-URLs — meldet sich nach getaner Arbeit ab (siehe Registrierung).
    private var workspaceReadyObserver: NSObjectProtocol?
    /// Monitor auf Modifier-Änderungen — siehe installFlagsMonitor.
    private var flagsMonitor: Any?
    /// Rechtsklick-Menü des Editors (Zeilen sortieren, Duplikate,
    /// Smart-Paste) — eigener Monitor, siehe EditorContextMenu.swift.
    private let editorContextMenu = EditorContextMenu()
    /// Alt-Doppelklick „Gehe zum Ziel".
    private let goToTargetGesture = GoToTargetGesture()

    /// Eingangskorb für Dateien, die per Finder-Doppelklick / `open -a`
    /// hereinkommen (K1). Puffert beim Kaltstart, bis der Workspace bereit
    /// ist — siehe `OpenFilesInbox` und `deliverPendingOpenFiles`.
    private var openFilesInbox = OpenFilesInbox()

    func applicationDidFinishLaunching(_ notification: Notification) {
        // Den git-Pfad sofort im Hintergrund auflösen (startet einmalig
        // `xcode-select -p`). Der erste Git-Guard aus einem SwiftUI-Layout
        // (z. B. Sidebar-onAppear → refreshGitOperationState) trifft dadurch
        // auf ein fertiges Ergebnis, statt auf einen Kindprozess warten zu
        // müssen (siehe GitRunner.resolvedPath / BackgroundOnceResolver).
        GitRunner.prewarmPathResolution()
        // Erscheinungsbild anwenden (Einstellungen → Erscheinungsbild):
        // automatisch dem System folgen oder manuell Hell/Dunkel. Ersetzt das
        // v1.0-Erzwingen von .aqua — damals hatten alle Theme-Farben feste
        // helle Werte und der System-Dark-Mode erzeugte weiß-auf-weiß. Seit
        // v1.1 sind alle `Theme`-Tokens dynamisch (hell + dunkel), ein echtes
        // Dark-Theme existiert (Theme.swift, EditorView.fastraThemeDark).
        AppearanceSetting.current(defaults: AppDefaults.store).apply()
        NSWindow.allowsAutomaticWindowTabbing = false
        installKeyMonitor()
        installFlagsMonitor()
        editorContextMenu.install()
        goToTargetGesture.install()
        // Formatkatalog für „In Markdown umwandeln" vorwärmen. Der Aufruf
        // kostet rund 10 ms im Hintergrund; danach steht die Antwort, bevor
        // der Nutzer die erste Datei öffnet, und das Öffnen bleibt unverzögert.
        MarkdownImportService.shared.warmCatalog()
        // SwiftUI hat die App-Menüleiste erst nach dem Scene-Aufbau vollständig
        // erzeugt. Die Synchronisierung läuft deshalb im nächsten Main-Runloop
        // und erneut, wenn SwiftUI später Menüpunkte ergänzt oder ersetzt.
        scheduleUpdateMenuInstallation()
        // Donation-Logik: App-Starts zählen (nur echte Starts — Selbsttest-
        // Läufe nutzen die isolierte Defaults-Suite und verfälschen den
        // Zähler des Nutzers nicht).
        DonationPrompt.recordLaunch(defaults: AppDefaults.store)
        SelfTest.runIfRequested()

        // Beim Kaltstart gepufferte Finder-/CLI-URLs ausliefern, sobald
        // `Workspace.init` die Bereitschaft meldet (K1). Nach der ersten Auslieferung
        // nach Kaltstart-Ende den Beobachter entfernen: Spätere Fenster dürfen keine
        // bereits abgearbeiteten Öffnungen erneut auslösen.
        workspaceReadyObserver = NotificationCenter.default.addObserver(
            forName: .fastraWorkspaceReady,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            guard let self else { return }
            self.deliverPendingOpenFiles()
            if self.openFilesInbox.launchDidFinish,
               let observer = self.workspaceReadyObserver {
                NotificationCenter.default.removeObserver(observer)
                self.workspaceReadyObserver = nil
            }
        }

        // Menüleisten-„Text"-Operationen (BBEdit-Basics) auf den aktiven Editor
        // anwenden. Der Rechtsklick-Pfad nutzt dieselbe Logik im EditorContextMenu.
        NotificationCenter.default.addObserver(
            forName: .fastraTextOp,
            object: nil,
            queue: .main
        ) { [weak self] note in
            guard let raw = note.object as? Int,
                  let kind = TextOpKind(rawValue: raw) else { return }
            self?.editorContextMenu.applyToActiveEditor(kind)
        }
        NotificationCenter.default.addObserver(
            forName: .fastraSortLines,
            object: nil,
            queue: .main
        ) { [weak self] note in
            guard let raw = note.object as? Int,
                  let direction = LineOperations.SortDirection(rawValue: raw) else {
                return
            }
            self?.editorContextMenu.sortActiveDocument(direction)
        }
        NotificationCenter.default.addObserver(
            forName: .fastraFormatDocument,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.editorContextMenu.formatActiveDocument()
        }
        // Markdown-Formatbefehle aus Menüleiste und Toolbar auf den aktiven
        // Editor anwenden.
        NotificationCenter.default.addObserver(
            forName: .fastraMarkdownFormat,
            object: nil,
            queue: .main
        ) { [weak self] note in
            guard let raw = note.object as? Int,
                  let command = MarkdownFormatCommand(rawValue: raw) else { return }
            self?.editorContextMenu.applyMarkdownFormatToActiveEditor(command)
        }
        NotificationCenter.default.addObserver(
            forName: .fastraLintDocument,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.editorContextMenu.lintActiveDocument()
        }
        NotificationCenter.default.addObserver(
            forName: .fastraMinifyDocument,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.editorContextMenu.minifyActiveDocument()
        }
        NotificationCenter.default.addObserver(
            forName: .fastraPasteColumn,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.editorContextMenu.pasteColumnInActiveEditor()
        }
        NotificationCenter.default.addObserver(
            forName: .fastraPasteMatchingIndentation,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.editorContextMenu.pasteMatchingIndentationInActiveEditor()
        }
        NotificationCenter.default.addObserver(
            forName: .fastraSelectColumnUp,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.editorContextMenu.selectColumnInActiveEditor(upwards: true)
        }
        NotificationCenter.default.addObserver(
            forName: .fastraSelectColumnDown,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.editorContextMenu.selectColumnInActiveEditor(upwards: false)
        }
        NotificationCenter.default.addObserver(
            forName: .fastraReplaceConflictText,
            object: nil,
            queue: .main
        ) { [weak self] note in
            guard let request = note.object as? ConflictEditorReplacementRequest else { return }
            self?.editorContextMenu.replaceConflictText(request)
        }

        // Wichtig (Zombie-Find-Bar): CodeEditSourceEditor installiert beim
        // Laden seines Editors einen eigenen lokalen keyDown-Monitor, der
        // CMD+F abfängt und sein internes Find-Panel zeigt (siehe
        // TextViewController.handleCommand). Lokale Monitore werden in
        // umgekehrter Reihenfolge der Registrierung aufgerufen — der zuletzt
        // hinzugefügte zuerst. Da der Editor später lädt als unser Monitor
        // aus `applicationDidFinishLaunching`, gewann bisher der Editor.
        //
        // Lösung: unseren Monitor neu installieren, sobald ein Fenster Key
        // wird (da ist der Editor längst geladen) — dann ist unser Monitor
        // der neueste und fängt CMD+F zuerst ab. Zusätzlich (Gürtel +
        // Hosenträger) schalten wir den NSTextView-Find-Bar aus.
        NotificationCenter.default.addObserver(
            forName: NSWindow.didBecomeKeyNotification,
            object: nil,
            queue: .main
        ) { [weak self] note in
            self?.installKeyMonitor()
            if let window = note.object as? NSWindow {
                // Dokument-, Such- und Vorschaufenster sind ihrem Workspace
                // zentral zugeordnet. So routen alle globalen Commands nach
                // jedem Fokuswechsel in das richtige Dokument.
                if let workspace = WorkspaceWindowRegistry.workspace(for: window) {
                    Workspace.shared = workspace
                    if !SearchWindow.isSearchWindow(window) && !HelpWindow.isHelpWindow(window) {
                        workspace.rememberSidebarVisibilityAsLastUsed()
                    }
                } else {
                    ActiveDocumentContext.shared.commandTargetDidChange()
                }
                if let root = window.contentView {
                    Self.disableFindBars(in: root)
                }
            }
        }
        // Schließt der Nutzer das vorderste oder letzte Dokumentfenster,
        // darf der globale Soft-Wrap-Menüpunkt keinen alten Tab behalten.
        // Nach AppKits Schließdurchlauf wählen wir das nächste sichtbare
        // Dokument oder einen stabilen „kein Dokument"-Zustand.
        NotificationCenter.default.addObserver(
            forName: NSWindow.willCloseNotification,
            object: nil,
            queue: .main
        ) { note in
            guard let window = note.object as? NSWindow,
                  !SearchWindow.isSearchWindow(window),
                  let closingWorkspace = WorkspaceWindowRegistry.workspace(for: window),
                  Workspace.shared === closingWorkspace else { return }
            DispatchQueue.main.async {
                Workspace.shared = DocumentWindowController.frontmostVisibleWorkspace()
            }
        }
        NotificationCenter.default.addObserver(
            forName: .fastraActiveDocumentContextChanged,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.scheduleSoftWrapMenuSynchronization()
        }
        // Auch bei App-Aktivierung neu installieren (App-Wechsel zurück).
        NotificationCenter.default.addObserver(
            forName: NSApplication.didBecomeActiveNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.installKeyMonitor()
            GitAutoFetchController.shared.setActive(true)
            // Extern-Änderungs-Erkennung (BBEdit „Automatically refresh
            // documents", Kap. 3 S. 59): beim Zurückwechseln in die App alle
            // offenen Tabs gegen die Platte prüfen — sauber → still neu
            // laden, dirty → Rückfrage. Der dominante Fall „woanders
            // editiert" ist genau dieser App-Wechsel.
            // Bei mehreren Dokumentfenstern jede Datei prüfen, nicht nur den
            // Workspace des vordersten Fensters.
            Workspace.allLive.forEach { $0.checkExternalChanges() }
            // Gleicher Anlass, gleiche Geste: der Git-Status kann
            // sich außerhalb geändert haben (Terminal-Commit, Branch-Wechsel).
            // Beim Zurückwechseln still auffrischen.
            Workspace.allLive.forEach { $0.refreshGitStatus() }
            Workspace.allLive.forEach { $0.refreshGitIdentity(force: true) }
        }
        NotificationCenter.default.addObserver(
            forName: NSApplication.willResignActiveNotification,
            object: nil,
            queue: .main
        ) { _ in
            GitAutoFetchController.shared.setActive(false)
        }
        NotificationCenter.default.addObserver(
            forName: .fastraGitPreferencesChanged,
            object: nil,
            queue: .main
        ) { _ in
            GitAutoFetchController.shared.preferencesDidChange()
        }

        // Hinweis zum Zombie-Find-Bar: Der Editor (CodeEditSourceEditor) hat
        // einen eigenen CMD+F-Monitor, der bei fokussiertem Editor sein Find-
        // Panel öffnet. Die Reihenfolge konkurrierender NSEvent-Monitore ist
        // nicht zuverlässig steuerbar — deshalb verlassen wir uns nicht aufs
        // „Gewinnen" des Monitors, sondern schließen ein doch geöffnetes
        // Editor-Find-Panel deterministisch wieder (siehe EditorView:
        // onChange(of: editorState.findPanelVisible)). Unser Monitor hier
        // deckt CMD+F bei nicht fokussiertem Editor sowie CMD+SHIFT+F/ESC ab.

        // Standard-Find-Menüpunkte aus der Edit-Menü-Hierarchie löschen.
        // SwiftUIs `CommandGroup(replacing: .textEditing)` reicht nicht,
        // weil das Find-Untermenü von AppKit direkt eingehängt wird.
        // Wir warten kurz, bis das Menü gebaut ist, und entfernen
        // dann die Items mit dem find-bezogenen Action-Selektor.
        DispatchQueue.main.async {
            Self.purgeFindMenuItems()
        }
        // Manche AppKit-Wege bauen die Find-Items asynchron wieder ein
        // (z.B. wenn der erste NSTextView in den Fokus kommt). Daher
        // zusätzlich nach NSMenu.didChange entfernen.
        NotificationCenter.default.addObserver(
            forName: NSMenu.didAddItemNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            Self.purgeFindMenuItems()
            self?.scheduleUpdateMenuInstallation()
            self?.scheduleSoftWrapMenuSynchronization()
            self?.scheduleWindowsMenuTabsSynchronization()
        }

        // Ab jetzt mitschreiben, welche Fenster der Nutzer selbst zieht. Das
        // muss vor der Wiederherstellung stehen: Sie kann lange dauern, ihre
        // Fenster sind aber schon sichtbar, und die einmalige Höhenkorrektur
        // am Ende darf ein bewusst kleiner gezogenes Fenster nicht wieder
        // aufziehen.
        MainWindowHeightNormalization.observeUserResizes(
            defaults: AppDefaults.store
        )

        // Eigene, inhaltlich begrenzte Wiederherstellung statt AppKits
        // undurchsichtiger Fensterarchive: nur gespeicherte Dateipfade,
        // Projektordner und Fensterrahmen. Finder-Dateien sind ein zusätzlicher
        // Öffnungswunsch: erst den Restore vollständig abschließen, danach über
        // dasselbe Projekt-/Fenster-Routing wie beim Warmstart ausliefern. Ist
        // die Wiederherstellung deaktiviert, ruft der Coordinator die Completion
        // sofort auf und nur die Finder-Datei bleibt offen.
        if let primaryWorkspace = Workspace.shared {
            SessionRestorationCoordinator.restoreLastSession(
                into: primaryWorkspace,
                defaults: AppDefaults.store
            ) { [weak self] in
                // Auch Open-Ereignisse, die AppKit erst während des asynchronen
                // Restores zustellt, müssen bis zu dessen Ende im Puffer bleiben.
                self?.openFilesInbox.finishLaunching()
                self?.deliverPendingOpenFiles()
                // Erst jetzt stehen alle wiederhergestellten Rahmen; die
                // einmalige Höhenkorrektur würde sonst gegen den Restore
                // arbeiten.
                Self.normalizeWindowHeightsOnce()
                Self.startExternalDiffService()
            }
        } else {
            // Sollte SwiftUI seinen Workspace ausnahmsweise erst im nächsten
            // Runloop erzeugen, übernimmt dessen Ready-Notification den Drain.
            openFilesInbox.finishLaunching()
            deliverPendingOpenFiles()
            Self.normalizeWindowHeightsOnce()
            Self.startExternalDiffService()
        }
    }

    /// Erst nach dem Restore bereit melden: Dessen abschließendes Aktivieren
    /// des Hauptfensters darf einem bereits angenommenen Diff nicht den Fokus nehmen.
    private static func startExternalDiffService() {
        if !AppDefaults.launch.isSelfTestRun || AppDefaults.launch.requestedSelfTest == "controlhost" {
            LocalControlService.shared.start()
        }
        if !AppDefaults.launch.isSelfTestRun || AppDefaults.launch.requestedSelfTest?.hasPrefix("externaldiff") == true {
            externalDiffServiceRequested = true
            ExternalDiffService.shared.start()
        }
    }

    /// Erst `true`, wenn der Restore den Dienst freigegeben hat. Vorher darf
    /// auch ein Aktivieren den Port nicht öffnen (siehe oben).
    private static var externalDiffServiceRequested = false

    private static var presentedRecoveryJournals: Set<URL> = []

    /// Alte Journale gehören nicht zum App-Start oder zu einer beliebigen
    /// Dokumentkopie. Nur ein belegter Tausch der geöffneten Datei wird gezeigt.
    static func inspectRecovery(forOpenedDocument url: URL) {
        guard !AppDefaults.launch.isSelfTestRun else { return }
        DispatchQueue.global(qos: .utility).async {
            let store = AtomicCommitRecovery.Store.standard
            guard let pending = try? store.inspectPending(for: url, includeActiveProcesses: false) else { return }
            let relevant = pending.filter { $0.concernsOpenedDocument(url) }
            guard !relevant.isEmpty else { return }
            DispatchQueue.main.async {
                let unseen = relevant.filter { presentedRecoveryJournals.insert($0.journalURL).inserted }
                guard !unseen.isEmpty else { return }
                presentAtomicCommitRecovery(unseen, journalDirectory: store.directoryURL)
            }
        }
    }

    /// Baut die konkrete Pfadliste getrennt von NSAlert, damit Unit-Tests die
    /// Nutzerinformation ohne Fenster und ohne Finder-Fokus prüfen können.
    static func atomicCommitRecoveryText(
        _ inspections: [AtomicCommitRecovery.Inspection],
        journalDirectory: URL
    ) -> String {
        let shown = inspections.prefix(8).map { inspection -> String in
            let additionalPath = inspection.additionalURL.map {
                L10n.format("\nWeiterer Pfad: %@", $0.path)
            } ?? ""
            switch inspection.state {
            case .beforeExchange:
                return L10n.format(
                    "Der Namenstausch hat noch nicht stattgefunden.\nZiel: %@\nVorbereitete Fassung: %@",
                    inspection.targetURL?.path ?? L10n.string("nicht erreichbar"),
                    inspection.preparedURL?.path ?? L10n.string("nicht erreichbar"))
                    + additionalPath
            case .afterExchange:
                return L10n.format(
                    "Der Namenstausch hat stattgefunden; die Abschlussprüfung wurde unterbrochen.\nZiel: %@\nVerdrängte Fassung: %@",
                    inspection.targetURL?.path ?? L10n.string("nicht erreichbar"),
                    inspection.preparedURL?.path ?? L10n.string("nicht erreichbar"))
                    + additionalPath
            case .changed:
                return L10n.format(
                    "Die erreichbaren Pfade weichen inzwischen vom Recovery-Journal ab.\nZiel: %@\nZweite Fassung: %@",
                    inspection.targetURL?.path ?? L10n.string("nicht erreichbar"),
                    inspection.preparedURL?.path ?? L10n.string("nicht erreichbar"))
                    + additionalPath
            case .missingTarget:
                return L10n.format(
                    "Der Zielpfad fehlt.\nZiel: %@\nZweite Fassung: %@",
                    inspection.targetURL?.path ?? L10n.string("nicht erreichbar"),
                    inspection.preparedURL?.path ?? L10n.string("nicht erreichbar"))
                    + additionalPath
            case .invalidJournal:
                return L10n.format(
                    "Ein Recovery-Journal ist beschädigt oder stammt aus einem unbekannten Format: %@",
                    inspection.journalURL.path) + additionalPath
            }
        }
        var blocks = Array(shown)
        if inspections.count > shown.count {
            blocks.append(L10n.format(
                "%@ weitere Recovery-Einträge liegen unter %@.",
                String(inspections.count - shown.count), journalDirectory.path))
        }
        blocks.append(L10n.format(
            "Fastra hat keine der genannten Fassungen gelöscht. Prüfe beide Pfade und entferne danach die nicht benötigte zweite Fassung. Das Recovery-Journal liegt unter %@.",
            journalDirectory.path))
        return blocks.joined(separator: "\n\n")
    }

    @MainActor
    private static func presentAtomicCommitRecovery(
        _ inspections: [AtomicCommitRecovery.Inspection],
        journalDirectory: URL
    ) {
        let alert = NSAlert()
        alert.messageText = L10n.string("Unterbrochener Dateiaustausch")
        alert.informativeText = atomicCommitRecoveryText(
            inspections, journalDirectory: journalDirectory)
        alert.alertStyle = .warning
        alert.addButton(withTitle: L10n.string("OK"))
        alert.addButton(withTitle: L10n.string("Im Finder zeigen"))
        if alert.runModal() == .alertSecondButtonReturn {
            let reachableFiles = inspections.flatMap {
                [$0.preparedURL, $0.additionalURL].compactMap { $0 }
            }
            NSWorkspace.shared.activateFileViewerSelecting(
                reachableFiles.isEmpty ? [journalDirectory] : reachableFiles)
        }
    }

    /// Einmalige Korrektur zu flach gespeicherter Fensterhöhen.
    ///
    /// Selbsttestläufe bleiben außen vor: Sie bekommen eine frische
    /// Defaults-Suite, würden die Korrektur also bei jedem Lauf ausführen —
    /// mitten in Fenstertests, die ihre Größen selbst setzen. Der Selbsttest
    /// `windowheight` ruft sie stattdessen gezielt mit eigener Suite auf.
    @MainActor
    private static func normalizeWindowHeightsOnce() {
        guard !AppDefaults.launch.isSelfTestRun else { return }
        MainWindowHeightNormalization.runOnce(defaults: AppDefaults.store)
    }

    func applicationDidBecomeActive(_ notification: Notification) {
        // Beim ersten Aktivieren ist der SwiftUI-Menüaufbau sicher abgeschlossen.
        // Spätere Aktivierungen reparieren einen von macOS neu aufgebauten Block.
        scheduleUpdateMenuInstallation()
        scheduleSoftWrapMenuSynchronization()
        scheduleWindowsMenuTabsSynchronization()
        // War der Diff-Endpunkt beim Start von einer zweiten Instanz belegt,
        // übernimmt diese Instanz ihn beim nächsten Aktivieren (idempotent).
        if Self.externalDiffServiceRequested { Self.startExternalDiffService() }
    }

    /// Baut den nativen Update-Menüpunkt. Sparkle selbst bleibt das Target,
    /// damit es den Eintrag während Suche und Installation korrekt validiert.
    static func makeUpdateMenuItem(target: AnyObject) -> NSMenuItem {
        let item = NSMenuItem(
            title: L10n.string("Nach Updates suchen …"),
            action: #selector(SPUStandardUpdaterController.checkForUpdates(_:)),
            keyEquivalent: ""
        )
        item.identifier = NSUserInterfaceItemIdentifier("Fastra.CheckForUpdates")
        item.target = target
        return item
    }

    /// Fügt den Eintrag idempotent in ein fertiges App-Menü ein. Diese getrennte
    /// Funktion macht auch den Wiederaufbau durch SwiftUI direkt testbar.
    @discardableResult
    static func synchronizeUpdateMenuItem(
        in appMenu: NSMenu,
        target: AnyObject
    ) -> NSMenuItem {
        let identifier = NSUserInterfaceItemIdentifier("Fastra.CheckForUpdates")
        if let existing = appMenu.items.first(where: { $0.identifier == identifier }) {
            existing.target = target
            existing.action = #selector(SPUStandardUpdaterController.checkForUpdates(_:))
            return existing
        }

        let item = Self.makeUpdateMenuItem(target: target)
        // Das erste Trennzeichen folgt im Standard-App-Menü direkt auf den
        // Info-Block. Ohne Trennzeichen bleibt ein sicherer append-Fallback.
        if let separatorIndex = appMenu.items.firstIndex(where: \.isSeparatorItem) {
            appMenu.insertItem(item, at: separatorIndex)
        } else {
            appMenu.addItem(item)
        }
        return item
    }

    private func scheduleUpdateMenuInstallation() {
        guard !updateMenuInstallScheduled else { return }
        updateMenuInstallScheduled = true
        DispatchQueue.main.async { [weak self] in
            guard let self else { return }
            self.updateMenuInstallScheduled = false
            guard let appMenu = NSApp.mainMenu?.items.first?.submenu,
                  let updaterController = self.updaterController else { return }
            Self.synchronizeUpdateMenuItem(in: appMenu, target: updaterController)
        }
    }

    /// Zieht Tab-Untermenüs in ein neu aufgebautes „Fenster“-Menü um, ohne auf
    /// ein weiteres Titel-Update zu warten. Benachrichtigungen bündeln und den
    /// Umzug asynchron ausführen: Er fügt selbst Menüpunkte ein und würde sich
    /// bei synchroner Verarbeitung erneut aufrufen.
    private func scheduleWindowsMenuTabsSynchronization() {
        guard !windowsMenuTabsSyncScheduled else { return }
        windowsMenuTabsSyncScheduled = true
        DispatchQueue.main.async { [weak self] in
            guard let self else { return }
            self.windowsMenuTabsSyncScheduled = false
            WindowsMenuTabs.shared.synchronizeWithCurrentWindowsMenu()
        }
    }

    private func scheduleSoftWrapMenuSynchronization() {
        guard !softWrapMenuSyncScheduled else { return }
        softWrapMenuSyncScheduled = true
        DispatchQueue.main.async { [weak self] in
            guard let self else { return }
            self.softWrapMenuSyncScheduled = false
            guard let mainMenu = NSApp.mainMenu else { return }
            let workspace = CommandTargeting.targetWorkspace()
            _ = Self.synchronizeSoftWrapMenuState(
                in: mainMenu,
                isOn: workspace?.softWrapEnabled ?? false,
                hasDocument: workspace?.activeTab != nil,
                canToggle: true
            )
        }
    }

    /// SwiftUI-`Toggle`-Commands behalten bei einem Formatwechsel den alten
    /// Haken, bis SwiftUI die Commands-Struktur neu baut. Ein normaler Button
    /// mit nativ gesetztem `state` ist deterministisch und behält zugleich
    /// SwiftUIs Action/Shortcut. Rekursiv, weil „Darstellung" ein Submenü ist.
    @discardableResult
    static func synchronizeSoftWrapMenuState(
        in menu: NSMenu,
        isOn: Bool,
        hasDocument: Bool,
        canToggle: Bool = true
    ) -> NSMenuItem? {
        for item in menu.items {
            if item.title == L10n.string("Soft Wrap") {
                item.state = isOn ? .on : .off
                item.isEnabled = hasDocument && canToggle
                return item
            }
            if let submenu = item.submenu,
               let found = synchronizeSoftWrapMenuState(
                   in: submenu, isOn: isOn, hasDocument: hasDocument,
                   canToggle: canToggle
               ) {
                return found
            }
        }
        return nil
    }

    /// Entfernt alle find-bezogenen Menüpunkte (Selektoren
    /// `performFindPanelAction:` und `performTextFinderAction:`)
    /// aus der gesamten Menüleiste. Auch das Find-Untermenü selbst
    /// wird gelöscht, wenn es leer wird.
    private static func purgeFindMenuItems() {
        guard let main = NSApp.mainMenu else { return }
        purge(menu: main)
    }

    /// Action-Selektoren, die eine NSTextView-Find-Leiste / das Find-Panel
    /// auslösen. An einer Stelle definiert, damit Menü-Purge und Tests
    /// dieselbe Liste nutzen.
    static let findMenuSelectors: Set<Selector> = [
        #selector(NSResponder.performTextFinderAction(_:)),
        Selector(("performFindPanelAction:"))
    ]

    /// `true`, wenn ein Menüpunkt eine find-bezogene Aktion auslöst.
    static func isFindRelated(_ item: NSMenuItem) -> Bool {
        guard let action = item.action else { return false }
        return findMenuSelectors.contains(action)
    }

    static func purge(menu: NSMenu) {
        // Erst Submenüs säubern (rekursiv).
        for item in menu.items {
            if let sub = item.submenu {
                purge(menu: sub)
            }
        }
        // Items entfernen, deren Selector find-bezogen ist.
        menu.items
            .filter { isFindRelated($0) }
            .forEach { menu.removeItem($0) }

        // Items entfernen, deren Submenu nur noch find-bezogene
        // Einträge hatte und jetzt leer ist (z.B. "Find"-Submenu).
        menu.items
            .filter { item in
                guard let sub = item.submenu else { return false }
                let titleLower = item.title.lowercased()
                return sub.items.isEmpty
                    && (titleLower == "find" || titleLower == "suchen"
                        || titleLower == "finden")
            }
            .forEach { menu.removeItem($0) }
    }

    /// Rekursiv jede NSTextView in `view` finden und ihren Find-Bar
    /// abschalten — damit CMD+F dort nicht mehr konsumiert wird.
    @discardableResult
    static func disableFindBars(in view: NSView) -> Int {
        var count = 0
        if let textView = view as? NSTextView {
            textView.usesFindBar = false
            textView.usesFindPanel = false
            count += 1
        }
        for sub in view.subviews {
            count += disableFindBars(in: sub)
        }
        return count
    }

    /// Default: Nach dem Schließen des letzten Fensters
    /// bleibt die App aktiv — Fenster-schließen ≠ App-beenden. Fortgeschrittene
    /// Nutzer wollen oft die letzte Datei schließen und dann eine neue öffnen,
    /// ohne die App neu zu starten. Über UserDefaults „app.quitOnLastWindowClose"
    /// umschaltbar (später als Einstellungs-Dialog-Option); unbelegt = false =
    /// aktiv bleiben.
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        AppDefaults.store.bool(forKey: "app.quitOnLastWindowClose")
    }

    /// AppKits allgemeines Saved-State-Archiv bleibt aus. Es könnte
    /// SwiftUI-/AppKit-Fenster unabhängig von Fastras Dokumentmodell
    /// duplizieren. Die kontrollierte Wiederherstellung übernimmt
    /// `SessionRestorationCoordinator`.
    func applicationShouldSaveSecureApplicationState(
        _ app: NSApplication
    ) -> Bool {
        false
    }

    func applicationShouldRestoreSecureApplicationState(
        _ app: NSApplication
    ) -> Bool {
        false
    }

    /// Klick aufs Dock-Icon (oder Reopen), wenn kein Fenster offen ist: ein
    /// neues, leeres Dokumentfenster öffnen — sonst wäre die aktive App ohne
    /// Fenster nicht mehr bedienbar (Gegenstück zum „nicht beenden"-Default).
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !flag {
            DocumentWindowController.openNewDocument()
        }
        return true
    }

    /// ⌘Q / „Beenden": Bevor die App endet, bei ungespeicherten Änderungen
    /// nachfragen (BBEdit-Stil: Sichern / Nicht sichern / Abbrechen) — sonst gingen
    /// getippte Inhalte stillschweigend verloren. Die
    /// eigentliche Rückfrage-Logik liegt im Workspace (geteilt mit dem Tab-Schließen).
    private var terminationRequested = false

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        guard !terminationRequested else { return .terminateLater }
        terminationRequested = true
        let histories = DispatchGroup()
        for workspace in Workspace.allLive {
            for tab in workspace.tabs where tab.undoHistory.isPerformingAction {
                histories.enter()
                tab.undoHistory.whenIdle { histories.leave() }
            }
        }
        histories.notify(queue: .main) {
            // Einfügen, Save-Cleanup und verworfene Redo-Zweige gehören ebenfalls
            // zum Abschluss; sie besitzen nicht immer einen laufenden CE-Befehl.
            MarkdownImageUndoSideEffect.pendingIO.notify(queue: .main) {
                let editors = DocumentWindowController.restorableDocumentWindows().compactMap {
                    WorkspaceWindowRegistry.workspace(for: $0)?.visualMarkdownEditor
                }.filter { $0.ready }
                let group = DispatchGroup()
                var successful = true
                var holds: [MarkdownVisualCoordinator.ActionHold] = []
                for editor in editors {
                    group.enter()
                    editor.synchronize(holdingInput: true, checkingSave: true) { succeeded, hold in
                        successful = successful && succeeded
                        if let hold { holds.append(hold) }
                        group.leave()
                    }
                }
                group.notify(queue: .main) {
                    let terminate = successful && self.finishTerminationChecks() == .terminateNow
                    guard terminate else {
                        for hold in holds { hold.finish() }
                        self.terminationRequested = false
                        sender.reply(toApplicationShouldTerminate: false)
                        return
                    }
                    // Die Rückfragen sind abgeschlossen. Ungespeicherte Links
                    // dürfen nun keine eigenen, sonst verwaisten Kopien schützen.
                    MarkdownImageUndo.applicationIsClosing = true
                    for workspace in Workspace.allLive {
                        workspace.visualMarkdownEditor?.discardForTermination()
                        for tab in workspace.tabs { tab.undoHistory.reset(to: tab.content) }
                    }
                    for hold in holds { hold.finish() }
                    MarkdownImageUndoSideEffect.pendingIO.notify(queue: .main) {
                        sender.reply(toApplicationShouldTerminate: true)
                    }
                }
            }
        }
        return .terminateLater
    }

    @MainActor
    private func finishTerminationChecks() -> NSApplication.TerminateReply {
        // Jedes Dokumentfenster besitzt einen eigenen Workspace. Erst beenden,
        // wenn alle ungesicherten Tabs geklärt sind; „Abbrechen“ in einem Fenster
        // stoppt ⌘Q für die ganze App.
        //
        // Nur Workspaces mit zugehörigem Fenster befragen und dieses zuvor zeigen.
        // `Workspace.allLive` enthält auch noch lebende Workspaces ohne Fenster;
        // deren Dokumente wären in einer Rückfrage nicht erreichbar.
        // Die Fensterliste vor den Rückfragen einfrieren, weil das Vorholen ihre
        // Reihenfolge verändert. Die Sitzung erst danach erfassen: „Sichern unter…“
        // kann einem unbenannten Tab während der Rückfrage seine Datei-URL geben.
        let orderedWindows = DocumentWindowController.restorableDocumentWindows()
        for documentWindow in orderedWindows {
            guard let workspace = WorkspaceWindowRegistry.workspace(for: documentWindow) else {
                continue
            }
            guard let window = CommandTargeting.registeredWindow(for: workspace) else {
                continue   // verwaist: gehört zu keinem Fenster mehr
            }
            // Saubere Fenster nicht vorholen: Ohne Dialog gäbe es keinen Grund
            // dafür, und ein späterer Abbruch soll die Z-Reihenfolge erhalten.
            if workspace.hasTabsRequiringSaveBeforeClosing {
                window.makeKeyAndOrderFront(nil)
            }
            guard workspace.performWithSynchronizedVisualMarkdown({ workspace.confirmCloseAllDirtyForQuit() }) else { return .terminateCancel }
        }
        SessionRestorationCoordinator.captureCurrentSession(
            defaults: AppDefaults.store,
            windows: orderedWindows
        )
        LocalControlController.shared.closeAllSessions()
        return .terminateNow
    }

    // MARK: - Datei-Öffnen von außen (Finder / `open -a Fastra <datei>`)
    //
    // AppKit ruft `application(_:open:)` für Doppelklick im Finder, das
    // Services-Menü und `open -a` auf. Beim kalten Start kommt der Aufruf
    // u.U. vor der Workspace-Erzeugung → puffern und ausliefern, sobald
    // `Workspace.shared` steht (`Workspace.init` ruft `deliverPendingOpenFiles`).

    func application(_ application: NSApplication, open urls: [URL]) {
        // Finder, Dock und `open -a` dürfen Dateien und Ordner liefern.
        // Ordner werden später über denselben Router als Projekt geladen.
        let openableURLs = DropHandling.openableItems(from: urls)
        guard !openableURLs.isEmpty else { return }
        // Erst `applicationDidFinishLaunching` trennt Kalt- und Warmstart
        // zuverlässig. Beim Warmstart kommen die URLs direkt zurück; beim
        // Kaltstart bleiben sie gepuffert, bis ein optionaler Restore fertig ist.
        let immediateURLs = openFilesInbox.receive(openableURLs)
        guard !immediateURLs.isEmpty else { return }
        DocumentWindowController.openFinderItems(immediateURLs)
    }

    /// Liefert gepufferte Open-URLs an den Workspace, sofern er schon bereit
    /// ist. Sonst bleiben sie im Puffer und werden vom nächsten Aufruf (aus
    /// `Workspace.init`) ausgeliefert. Idempotent.
    func deliverPendingOpenFiles() {
        guard openFilesInbox.launchDidFinish,
              Workspace.shared != nil else { return }   // noch nicht bereit
        // SwiftUIs Startfenster und seine Registry-Brücke dürfen zunächst
        // ihren aktuellen Main-Loop abschließen. Bei einer bereits laufenden
        // App ist dadurch zugleich sicher erkennbar, ob wirklich kein Fenster
        // mehr sichtbar ist.
        DispatchQueue.main.async { [weak self] in
            guard let self else { return }
            let urls = self.openFilesInbox.drain()
            guard !urls.isEmpty else { return }
            // Dateien im am besten passenden Fenster desselben Projekts/Repos öffnen
            // und dieses vorholen; falls keines passt, ein neues Fenster erzeugen.
            DocumentWindowController.openFinderItems(urls)
        }
    }

    // MARK: - Globale Tastatur-Abkürzungen
    //
    // `CodeEditSourceEditor` installiert beim Laden einen eigenen lokalen
    // keyDown-Monitor, der CMD+F abfängt und sein internes Find-Panel zeigt.
    // Lokale Monitore feuern LIFO (neuester zuerst). Damit unser Monitor
    // gewinnt, installieren wir ihn neu, sobald ein Fenster Key wird (siehe
    // applicationDidFinishLaunching) — dann ist er der neueste.
    //
    // Idempotent: ein evtl. vorhandener Monitor wird zuerst entfernt, damit
    // sich bei wiederholtem Aufruf keine Monitore stapeln.

    /// Sobald die Command-Taste gedrückt wird (flagsChanged kommt vor dem
    /// folgenden F-keyDown), installieren wir unseren keyDown-Monitor neu.
    /// Damit ist er garantiert der neueste, wenn gleich darauf CMD+F kommt,
    /// und fängt es vor dem Editor-eigenen Monitor ab — das Editor-Find-Panel
    /// öffnet gar nicht erst (verhindert das kurze Aufblitzen). Die
    /// Reconciliation in EditorView bleibt als Sicherheitsnetz.
    private func installFlagsMonitor() {
        if let existing = flagsMonitor {
            NSEvent.removeMonitor(existing)
            flagsMonitor = nil
        }
        flagsMonitor = NSEvent.addLocalMonitorForEvents(matching: .flagsChanged) { [weak self] event in
            if event.modifierFlags.contains(.command) {
                self?.installKeyMonitor()
            }
            return event
        }
    }

    private func installKeyMonitor() {
        if let existing = keyMonitor {
            NSEvent.removeMonitor(existing)
            keyMonitor = nil
        }
        keyMonitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            // Reine `KeyRouting`-Logik (auch in KeyRoutingTests abgedeckt).
            let keyWindow = NSApp.keyWindow
            let isSearchKey = keyWindow.map(SearchWindow.isSearchWindow) ?? false
            let isHelpKey = HelpWindow.isHelpWindow(keyWindow)
            let routedWorkspace = keyWindow.flatMap {
                WorkspaceWindowRegistry.workspace(for: $0)
            }
            let keyWorkspace: Workspace? = keyWindow.flatMap { window in
                guard !isSearchKey, !isHelpKey else { return nil }
                return routedWorkspace
            }
            // Makro-Kürzel der aktiven `.4dm`-Datei (⌘#, ⌘T …). Die Menge ist
            // nur bei aktiver 4D-Methode gefüllt; überall sonst behalten die
            // normalen Menü-Shortcuts (⌘T „Neuer Tab") ihre Bedeutung.
            let macroShortcuts: Set<Character> = MainActor.assumeIsolated {
                guard let keyWorkspace else { return [] }
                return Set(keyWorkspace.fourDMacros.compactMap(\.shortcutKey))
            }
            let route = KeyRouting.route(
                isKeyDown: event.type == .keyDown,
                modifierFlags: event.modifierFlags,
                charactersIgnoringModifiers: event.charactersIgnoringModifiers,
                keyCode: event.keyCode,
                isSearchWindowKey: isSearchKey,
                isHelpWindowKey: isHelpKey,
                isDocumentWindowKey: keyWorkspace != nil,
                isMarkdownVisual: MainActor.assumeIsolated { keyWorkspace?.activeMarkdownIsVisual ?? false },
                fourDMacroShortcuts: macroShortcuts
            )

            // FN+←/FN+→ (Home/End) sind nur im echten Code-Editor sinnvoll.
            // Suchfelder und andere AppKit-Steuerelemente behalten deshalb ihr
            // normales Verhalten. CodeEditTextView erledigt Auswahl, Cursor-
            // Aktualisierung und Scrollen in seinen vorhandenen Aktionen selbst.
            switch route {
            case .selectBracketBlockOrBold:
                let handled = MainActor.assumeIsolated { BracketSelectionCommands.performCommandB() }
                return handled ? nil : event

            case .markdownFormat(let command):
                guard let keyWorkspace else { return event }
                let handled = MainActor.assumeIsolated {
                    guard keyWorkspace.activeTabIsMarkdown,
                          let responder = keyWindow?.firstResponder,
                          (responder as? NSTextView)?.isFieldEditor != true else {
                        return false
                    }
                    // Nur wenn tatsächlich der aktive Markdown-Editor den Fokus hat
                    // (nicht z. B. Seitenleiste, Toolbar oder ein anderes Steuerelement).
                    if keyWorkspace.activeMarkdownIsVisual {
                        var currentView = responder as? NSView
                        var insideWebView = false
                        while let view = currentView {
                            if view is WKWebView {
                                insideWebView = true
                                break
                            }
                            currentView = view.superview
                        }
                        guard insideWebView else { return false }
                    } else {
                        guard let target = CommandTargeting.target(),
                              responder === target.textView else { return false }
                    }
                    NotificationCenter.default.post(
                        name: .fastraMarkdownFormat,
                        object: command.rawValue
                    )
                    return true
                }
                return handled ? nil : event

            case .formatDocument:
                // Das Menü zeigt das Kürzel, macOS kann ⌥⇧F aber als Text
                // zustellen. Ohne formatierbaren Editor bleibt es Texteingabe.
                let handled = MainActor.assumeIsolated {
                    guard let self, let target = CommandTargeting.target(),
                          target.workspace.activeDocumentFormattingID != nil else { return false }
                    self.editorContextMenu.format(on: target.textView)
                    return true
                }
                return handled ? nil : event

            case .closeHelp:
                MainActor.assumeIsolated { HelpWindow.close() }
                return nil

            case .closeDocument:
                // Das konkrete Key-Window und sein Workspace wurden aus
                // demselben Event ermittelt. So kann ⌘W selbst bei mehreren
                // Fenstern nie über einen späteren Fallback im Hintergrund
                // landen. Verschwindet die Bindung wider Erwarten, bleibt das
                // Event unangetastet statt ein anderes Fenster zu schließen.
                guard let keyWorkspace else { return event }
                MainActor.assumeIsolated { keyWorkspace.closeActiveTab() }
                return nil

            case .runFourDMacro(let key):
                // 4D-Makro per Kürzel — nur, wenn der Workspace des
                // Key-Windows es wirklich kennt; sonst Event weiterreichen.
                guard let keyWorkspace else { return event }
                let handled = MainActor.assumeIsolated {
                    keyWorkspace.runFourDMacro(shortcut: key)
                }
                return handled ? nil : event

            case .extendSelectionToLineBoundary(let backward):
                guard let keyWindow else { return event }
                if let textView = keyWindow.firstResponder as? TextView {
                    if backward { textView.moveToLeftEndOfLineAndModifySelection(nil) }
                    else { textView.moveToRightEndOfLineAndModifySelection(nil) }
                    return nil
                }
                if let web = keyWorkspace?.visualMarkdownEditor?.web,
                   let focusedView = keyWindow.firstResponder as? NSView,
                   focusedView === web || focusedView.isDescendant(of: web) {
                    web.callAsyncJavaScript("""
                        const root=document.getElementById('fastra-visual'),s=getSelection();
                        if(!root || !s?.rangeCount || !root.contains(s.anchorNode) || !root.contains(s.focusNode))return false;
                        s.modify('extend',backward?'backward':'forward','lineboundary');return true;
                        """, arguments: ["backward": backward], in: nil, in: .page) { _ in }
                    return nil
                }
                return event

            case .moveToBeginningOfDocument(let modifySelection):
                guard let textView = NSApp.keyWindow?.firstResponder as? TextView else {
                    return event
                }
                if modifySelection {
                    textView.moveToBeginningOfDocumentAndModifySelection(nil)
                } else {
                    textView.moveToBeginningOfDocument(nil)
                }
                return nil

            case .moveToEndOfDocument(let modifySelection):
                guard let textView = NSApp.keyWindow?.firstResponder as? TextView else {
                    return event
                }
                if modifySelection {
                    textView.moveToEndOfDocumentAndModifySelection(nil)
                } else {
                    textView.moveToEndOfDocument(nil)
                }
                return nil

            default:
                break
            }

            // ⌘V mit Bildinhalt in einem Markdown-Editor: Bild als Datei
            // ablegen + verlinken. Bilddaten haben definierten Vorrang vor dem
            // normalen Text-Einfügen; ⌘⇧V bleibt die explizite Rich-Text-
            // Konvertierung (SmartPaste).
            if event.modifierFlags.intersection([.command, .shift, .option, .control]) == .command,
               event.charactersIgnoringModifiers?.lowercased() == "v",
               MainActor.assumeIsolated({ MarkdownAssist.handlePasteCommand() }) {
                return nil     // Event verbraucht — Bild wurde eingefügt
            }

            guard let name = KeyRouting.notificationName(for: route) else {
                return event   // nicht abfangen
            }
            // Die app-weite Notification trägt ihr bereits bestimmtes Ziel.
            // Sonst würden bei mehreren Dokumenten auch fremde ContentViews
            // und Suchlisten auf denselben Tastendruck reagieren.
            NotificationCenter.default.post(name: name, object: routedWorkspace,
                                             userInfo: route == .showSearchSource ? ["source": true] : nil)
            return nil         // Event verbrauchen
        }
    }
}
