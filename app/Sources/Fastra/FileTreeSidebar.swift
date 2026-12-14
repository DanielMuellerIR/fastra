import SwiftUI
import Combine
import AppKit

/// Hierarchischer Projekt-Dateibaum in der Seitenleiste. Lädt lazy: jede
/// Ordner-Ebene erst beim Aufklappen (`FileTree.children`), kein rekursiver
/// Vollscan beim Projekt-Öffnen. Klick auf eine Datei lädt sie in einen Tab
/// (derselbe Pfad wie ⌘O — Encoding-Erkennung, Tab-Dedup inklusive).
struct FileTreeSidebar: View {
    let rootURL: URL
    private let defaults: UserDefaults
    @EnvironmentObject var workspace: Workspace

    /// Rekursiver FSEvents-Wächter; seine Generation macht externe Änderungen
    /// zu echten SwiftUI-State-Änderungen und löst damit ein neues Listing aus.
    @StateObject private var watcher: ProjectFileWatcher

    /// Aufgeklappte Ordner (Pfad-Set). Identität über Pfade, damit der
    /// Zustand ein Neuladen der Ebenen überlebt.
    @State private var expanded: Set<String>

    /// Verzeichnis-Listings pro Ordner im Speicher. Der View-Body liest nur
    /// den Cache; FSEvents (`watcher.generation`) invalidieren ihn. Frische
    /// Listings kommen aus dem Hintergrund.
    @State private var childrenCache = FileTreeChildrenCache()

    /// Asynchron festgestellte leere Ordner → deren Zeilen verlieren das
    /// Aufklapp-Chevron.
    @State private var emptiness = FolderEmptinessCache()
    /// Asynchron per `git check-ignore` festgestellte gitignorierte Einträge je
    /// sichtbarer Ordnerebene — ohne rekursiven Scan geschlossener Ordner.
    @State private var gitIgnoreCache: FileTreeGitIgnoreCache
    @State private var listingIncludesHidden = false

    // Das Ergebnis des Dateinamens-Filters liegt in
    // `workspace.fileTreeFilterResult`, nicht als `@State` hier: Ein Wechsel
    // auf einen anderen Seitenleisten-Tab baut diese Ansicht komplett ab. Der
    // Suchtext überlebte das (er lag schon immer am Workspace), das Ergebnis
    // nicht — der Baum kam ungefiltert zurück. Der gespeicherte Aufklappzustand
    // (`expanded`) bleibt während des Filterns unberührt; Escape/X stellt so
    // automatisch den vorigen Zustand wieder her.

    /// Laufender Scan — ein neuer Tastendruck ersetzt ihn (Debounce+Cancel).
    @State private var filterScanTask: Task<Void, Never>?

    init(rootURL: URL, defaults: UserDefaults = AppDefaults.store) {
        self.rootURL = rootURL
        self.defaults = defaults
        _watcher = StateObject(wrappedValue: ProjectFileWatcher(rootURL: rootURL))
        _expanded = State(initialValue: FileTreeExpansionStore.load(for: rootURL, defaults: defaults))
        _gitIgnoreCache = State(initialValue: FileTreeGitIgnoreCache(rootURL: rootURL))
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 1) {
            VStack(alignment: .leading, spacing: 5) {
                filterFieldCompact
                Toggle("Unsichtbare anzeigen", isOn: $workspace.showsHiddenProjectFiles)
                    .toggleStyle(.checkbox)
                    .fastraFont(.small)
                    .help("Zeigt versteckte Dateien und Ordner im Dateibaum. (⇧⌘.)")
            }
                .padding(.horizontal, 12)
                .padding(.vertical, 8)

            // Branch-Bereich nur für Git-Projekte mit verfügbarem git anzeigen.
            // Branch und Remote-Vergleich stehen über den Aktionsknöpfen, damit auch
            // lange Branch-Namen Platz haben.
            if let status = workspace.gitStatus {
                VStack(alignment: .leading, spacing: 6) {
                    HStack(spacing: 5) {
                        Image(systemName: "arrow.triangle.branch")
                            .fastraFont(size: 10)
                            .foregroundColor(Theme.accentReadable)
                        Menu {
                            ForEach(workspace.gitBranches) { candidate in
                                Button {
                                    workspace.gitSwitchBranch(candidate.name)
                                } label: {
                                    if candidate.isCurrent {
                                        Label(candidate.name, systemImage: "checkmark")
                                    } else if candidate.blockingWorktree != nil {
                                        // Sichtbar vor dem Klick: Git kann
                                        // denselben Branch nur an einer Stelle
                                        // auschecken. Der Eintrag bleibt
                                        // anklickbar — der gemerkte Stand kann
                                        // veraltet sein, und die Absage
                                        // erklärt dann den Weg zum anderen
                                        // Arbeitsverzeichnis.
                                        Label(L10n.format("%@ (anderes Arbeitsverzeichnis)",
                                                          candidate.name),
                                              systemImage: "arrow.up.forward.app")
                                    } else {
                                        Text(candidate.name)
                                    }
                                }
                                .disabled(candidate.isCurrent)
                            }
                            if workspace.gitBranches.isEmpty {
                                Button("Keine lokalen Branches") { }.disabled(true)
                            }
                        } label: {
                            VStack(alignment: .leading, spacing: 1) {
                                Text(status.branch ?? L10n.string("Detached HEAD"))
                                    .fastraFont(.small)
                                    .foregroundColor(Theme.textPrimary)
                                    .lineLimit(1)
                                    .truncationMode(.middle)
                                Text(status.upstream ?? L10n.string("Kein Upstream"))
                                    .fastraFont(size: 9)
                                    .foregroundColor(Theme.textSecondary)
                                    .lineLimit(1)
                                    .truncationMode(.middle)
                            }
                        }
                        .menuStyle(.borderlessButton)
                        .menuIndicator(.visible)
                        .fixedSize(horizontal: false, vertical: true)
                        .disabled(workspace.gitOperationsAreBusy)
                        // fastraHelp statt .help: der Tooltip muss auch erklären,
                        // was der Knopf tut, während Git beschäftigt (deaktiviert) ist.
                        .fastraHelp(L10n.string("Lokalen Branch auswählen"))
                        Spacer(minLength: 0)
                        if !relevantRemoteTrackingStates.isEmpty {
                            TimelineView(.periodic(from: .now, by: 60)) { context in
                                VStack(alignment: .trailing, spacing: 1) {
                                    ForEach(Self.visibleRemoteComparisons(
                                        relevantRemoteTrackingStates
                                    )) { state in
                                        Text(Self.remoteBadgeText(state, fetch: workspace.gitRepositorySnapshot?.fetch))
                                            .fastraFont(size: 9, design: .monospaced)
                                            .foregroundColor(Self.remoteColor(state.remote))
                                            .lineLimit(1)
                                    }
                                    let additional = Self.additionalRemoteComparisonCount(
                                        relevantRemoteTrackingStates
                                    )
                                    if additional > 0 {
                                        Text(L10n.format(
                                            "+%ld weitere",
                                            additional
                                        ))
                                        .fastraFont(size: 9)
                                        .foregroundColor(Theme.textSecondary)
                                    }
                                }
                                .help(Self.remoteComparisonDescription(
                                    relevantRemoteTrackingStates,
                                    fetch: workspace.gitRepositorySnapshot?.fetch,
                                    now: context.date
                                ))
                                .accessibilityLabel(Self.remoteComparisonText(
                                    relevantRemoteTrackingStates
                                ))
                                .accessibilityHint("Der Vergleich nutzt den zuletzt abgerufenen Remote-Tracking-Stand. Der Server kann bereits neuer sein.")
                            }
                        } else if status.ahead > 0 || status.behind > 0 {
                            Text(Self.aheadBehindText(status))
                                .fastraFont(size: 9)
                                .foregroundColor(Theme.textSecondary)
                                .lineLimit(2)
                        }
                    }

                    // Zweite Zeile: alle Aktions-Knöpfe, rechtsbündig wie bisher,
                    // aber mit Luft zwischen den Symbolen und Platz für künftige
                    // weitere Knöpfe.
                    HStack(spacing: 10) {
                        Spacer(minLength: 0)
                        // Verlauf öffnen (git log --graph als read-only-Tab).
                        Button {
                            workspace.openGitLog()
                        } label: {
                            Image(systemName: "clock.arrow.circlepath")
                                .fastraFont(size: 10)
                                .foregroundColor(Theme.textSecondary)
                        }
                        .buttonStyle(.plain)
                        .fastraHelp(L10n.string("Verlauf anzeigen (git log)"))
                        .accessibilityLabel("Git-Verlauf anzeigen")
                        .accessibilityHint("Öffnet den Commit-Verlauf als schreibgeschützten Tab.")
                        // Diff öffnen (git diff HEAD als read-only-Tab). Nur sinnvoll,
                        // wenn es überhaupt Änderungen gibt — sonst gedimmt lassen,
                        // aber klickbar (zeigt dann „keine Änderungen").
                        Button {
                            workspace.openGitDiff()
                        } label: {
                            Image(systemName: "plusminus")
                                .fastraFont(size: 10)
                                .foregroundColor(status.entries.isEmpty ? Theme.textSecondary.opacity(0.5) : Theme.textSecondary)
                        }
                        .buttonStyle(.plain)
                        .fastraHelp(L10n.string("Änderungen anzeigen (git diff)"))
                        .accessibilityLabel("Git-Änderungen anzeigen")
                        .accessibilityHint("Öffnet den aktuellen Git-Diff als schreibgeschützten Tab.")
                        // Aktions-Menü (Commit/Push/Pull + pfiffige Varianten).
                        // Die dezenten Hilfe-Texte hängen als Tooltip an jedem Punkt.
                        Menu {
                            gitActionMenuItems
                        } label: {
                            Image(systemName: "ellipsis.circle")
                                .fastraFont(size: 10)
                                .foregroundColor(Theme.textSecondary)
                        }
                        .menuStyle(.borderlessButton)
                        .menuIndicator(.hidden)
                        .fixedSize()
                        .fastraHelp(L10n.string("Git-Aktionen"))
                        .accessibilityLabel("Git-Aktionen")
                        .accessibilityHint("Öffnet weitere sichere Git-Befehle.")
                        // Remotes können außerhalb Fastras geändert werden. Jeder
                        // bewusste Menüaufruf liest sie deshalb neu; der aktuelle
                        // Stand bleibt bis zur asynchronen Antwort sichtbar.
                        .simultaneousGesture(TapGesture().onEnded {
                            workspace.refreshGitPushTarget()
                        })

                        TimelineView(.periodic(from: .now, by: 60)) { context in
                            fetchControl(now: context.date)
                        }

                        Button {
                            workspace.gitPull()
                        } label: {
                            Image(systemName: "arrow.down.to.line")
                                .fastraFont(size: 10)
                                .foregroundColor(Theme.textSecondary)
                        }
                        .buttonStyle(.plain)
                        .disabled(workspace.gitOperationsAreBusy)
                        .fastraHelp(L10n.format("Entfernte Commits mit %@ einbinden",
                                                workspace.gitPullStrategyName))
                        .accessibilityLabel("Pull")
                        .accessibilityHint("Wählt Remote und Branch; prüft lokale Änderungen und laufende Git-Vorgänge vor dem Pull.")

                        Button {
                            workspace.refreshGitStatus()
                            // Der Status-Scope behält die Branch-Liste aus dem
                            // letzten vollständigen Snapshot. Ohne diesen
                            // zweiten Aufruf bliebe das Etikett „(anderes
                            // Arbeitsverzeichnis)" auch dann stehen, wenn der
                            // fremde Worktree längst entfernt ist — und für
                            // einen frisch angelegten fehlte es genauso lange.
                            workspace.refreshGitBranches()
                        } label: {
                            Image(systemName: "arrow.clockwise")
                                .fastraFont(size: 9, weight: .semibold)
                                .foregroundColor(Theme.textSecondary)
                        }
                        .buttonStyle(.plain)
                        .fastraHelp(L10n.string("Git-Status neu einlesen"))
                        .accessibilityLabel("Git-Status neu einlesen")
                        .accessibilityHint("Liest Branch, Änderungen und Vorgangsstatus erneut aus Git.")
                    }
                }
                .padding(.horizontal, 14)
                .padding(.bottom, 6)
            }

            if let feedback = workspace.gitFeedback {
                Label(feedback.message, systemImage: "checkmark.circle.fill")
                    .fastraFont(.small)
                    .foregroundColor(Theme.diffAddedFG)
                    .lineLimit(2)
                    .padding(.horizontal, 14)
                    .padding(.bottom, 6)
                    .transition(.opacity)
                    .accessibilityIdentifier("gitSuccessFeedback")
            }

            // Dezenter, nicht-modaler Hinweis — z. B. „Seitenleiste zeigt
            // jetzt …“ nach dem automatischen Ordnerwechsel. Er
            // blendet sich nach wenigen Sekunden von selbst wieder aus.
            if let notice = workspace.sidebarNotice {
                Label(notice, systemImage: "arrow.triangle.2.circlepath")
                    .fastraFont(.small)
                    .foregroundColor(Theme.textSecondary)
                    .lineLimit(2)
                    .padding(.horizontal, 14)
                    .padding(.bottom, 6)
                    .transition(.opacity)
                    .accessibilityIdentifier("sidebarNotice")
            }

            // Der Dateinamensfilter steht dauerhaft in der Kopfzeile
            // (`filterFieldCompact`). Hier erscheint nur der Zähler bei aktiver Filterung.
            filterStatusLine

            if let result = activeFilterResult, result.matchCount == 0,
               !workspace.fileTreeFilterQuery.isEmpty {
                // Leerer Treffer → verständlicher Leerzustand statt leerem
                // Baum, mit Brücke zur Volltextsuche (Ordner-Scope).
                filterEmptyState(result)
            } else {
                ScrollView(.vertical) {
                    LazyVStack(alignment: .leading, spacing: 0) {
                        FileTreeLevel(url: rootURL, depth: 0,
                                      parentIsIgnored: false,
                                      expanded: $expanded,
                                      filter: activeFilterResult,
                                      childrenCache: childrenCache,
                                      emptiness: emptiness,
                                      gitIgnoreCache: gitIgnoreCache,
                                      onMutation: handleTreeMutation)
                            .id(listingIncludesHidden)
                    }
                    .padding(.bottom, 6)
                    // Stelle im Baum über einen Wechsel des Seitenleisten-Tabs
                    // hinweg halten (der Tabwechsel baut diese Ansicht ab).
                    .sidebarScrollRetention(key: "fileTree",
                                            memory: workspace.sidebarScrollMemory)
                }
                // Das Lesen bindet die Published-Generation an diesen View.
                // Jede Änderung baut die sichtbaren Ebenen neu. Bewusst nur
                // am Baum (nicht an Kopf + Filterfeld): FSEvents dürfen dem
                // Nutzer nicht das Filterfeld unter den Fingern zurücksetzen.
                .id(watcher.generation)
            }
        }
        .onChange(of: expanded) {
            FileTreeExpansionStore.save(expanded, for: rootURL, defaults: defaults)
            gitIgnoreCache.prune(keepingActiveDirectories: activeGitIgnoreDirectories)
        }
        // @Published sendet vor der Zuweisung. Erst danach liest prune das neue Listing.
        .onReceive(childrenCache.$entries.dropFirst().receive(on: DispatchQueue.main)) { _ in
            gitIgnoreCache.prune(keepingActiveDirectories: activeGitIgnoreDirectories)
        }
        .onChange(of: activeFilterResult?.expandedDirectories) {
            gitIgnoreCache.prune(keepingActiveDirectories: activeGitIgnoreDirectories)
        }
        .onChange(of: workspace.fileTreeFilterQuery) { _, newValue in
            scheduleFilterScan(query: newValue, debounced: true)
        }
        .onChange(of: workspace.showsHiddenProjectFiles) { _, value in
            updateListing(includesHidden: value)
            scheduleFilterScan(query: workspace.fileTreeFilterQuery, debounced: false)
        }
        .onChange(of: watcher.generation) {
            // Dateiänderung (extern via FSEvents oder eigene Aktion): die
            // gecachten Listings im Hintergrund neu einlesen. Der alte Stand
            // bleibt bis zur Lieferung sichtbar — kein Flackern.
            childrenCache.invalidateAll()
            if workspace.gitStatus != nil {
                gitIgnoreCache.invalidateAll(keepingActiveDirectories: activeGitIgnoreDirectories)
            }
            // Externe Dateiänderungen bei aktivem Filter: denselben Scan
            // idempotent wiederholen — das Ergebnis hängt nur vom aktuellen
            // Plattenstand ab, nie von der Anzahl der Events.
            if !workspace.fileTreeFilterQuery.isEmpty {
                scheduleFilterScan(query: workspace.fileTreeFilterQuery,
                                   debounced: false)
            }
        }
        .onChange(of: workspace.gitStatus) { _, status in
            if status == nil {
                gitIgnoreCache.clear()
            } else {
                gitIgnoreCache.invalidateAll(keepingActiveDirectories: activeGitIgnoreDirectories)
            }
        }
        .onChange(of: workspace.fileMutationRevision) { _, _ in
            watcher.refresh()
        }
        .onAppear {
            updateListing(includesHidden: workspace.showsHiddenProjectFiles)
            // Rückkehr aus einem anderen Seitenleisten-Tab: Der Suchtext steht
            // noch, ein passendes Ergebnis fehlt aber, wenn der Scan beim
            // Verlassen noch lief oder das Projekt sich geändert hat. Dann
            // hier erneut anstoßen — ohne Debounce, es tippt gerade niemand.
            if !workspace.fileTreeFilterQuery.isEmpty,
               activeFilterResult == nil {
                scheduleFilterScan(query: workspace.fileTreeFilterQuery,
                                   debounced: false)
            }
            // Der Befehle-Button braucht laufende Vorgänge und Herkunft der Identität
            // auch ohne Wechsel in den Changes-Tab. Beide Reads bleiben asynchron und
            // repositorykoordiniert.
            //
            // Erst im nächsten Main-Loop-Durchlauf starten: `onAppear` kann während
            // eines SwiftUI-Layouts laufen. Die Erstauflösung von `GitRunner.isAvailable`
            // über `xcode-select` dreht den RunLoop und könnte Layout-Observer erneut
            // aufrufen.
            DispatchQueue.main.async {
                workspace.refreshGitOperationState()
                workspace.refreshGitIdentity()
                // Push-Ziele gehören schon zum normalen Dateien-Tab. Vorher
                // erschienen die getrennten Remote-Aktionen erst, nachdem der
                // Nutzer einmal in den Änderungen-Tab gewechselt hatte.
                workspace.refreshGitPushTarget()
            }
        }
    }

    /// Aktuell sichtbare bzw. vom Stamm aus aufgeklappt erreichbare Verzeichnisebenen
    /// (ohne Platten-I/O). Eingeklappte Teilbäume (einschließlich ihrer Unterordner)
    /// sowie aus aktualisierten Eltern-Listings verschwundene Ordner werden verworfen.
    private var activeGitIgnoreDirectories: Set<String> {
        let rootPath = rootURL.path
        var active: Set<String> = [rootPath]
        let candidates = activeFilterResult?.expandedDirectories ?? expanded
        var queue: [String] = [rootPath]
        var cursor = 0
        while cursor < queue.count {
            let parentPath = queue[cursor]
            cursor += 1
            let parentURL = URL(fileURLWithPath: parentPath, isDirectory: true)
            let parentPrefix = parentPath.hasSuffix("/") ? parentPath : parentPath + "/"
            if let siblings = childrenCache.cachedChildren(of: parentURL) {
                for child in siblings where child.isDirectory {
                    let childPath = child.url.path
                    if candidates.contains(childPath), active.insert(childPath).inserted {
                        queue.append(childPath)
                    }
                }
            } else {
                // Noch kein Listing für `parentPath` im Speicher: direkte Kinder
                // aus `candidates` vorläufig zulassen; sobald das Listing eintrifft,
                // räumt der Empfang des Listings verschwundene Ordner ab.
                for candidate in candidates where candidate.hasPrefix(parentPrefix) {
                    let remainder = candidate.dropFirst(parentPrefix.count)
                    if !remainder.isEmpty, !remainder.contains("/"),
                       active.insert(candidate).inserted {
                        queue.append(candidate)
                    }
                }
            }
        }
        return active
    }

    private func handleTreeMutation() {
        watcher.refresh()
        gitIgnoreCache.invalidateAll(keepingActiveDirectories: activeGitIgnoreDirectories)
        workspace.refreshGitStatus()
    }

    // MARK: - Dateinamens-Filter

    /// Nur ein fertiges Ergebnis zum aktuellen Suchtext filtert den Baum —
    /// veraltete Ergebnisse (Nutzer tippt schneller als der Scan) nie.
    private var activeFilterResult: FileTreeFilterResult? {
        guard !workspace.fileTreeFilterQuery.isEmpty,
              let result = workspace.fileTreeFilterResult,
              result.query == workspace.fileTreeFilterQuery,
              result.includesHidden == workspace.showsHiddenProjectFiles else { return nil }
        return result
    }

    private func updateListing(includesHidden: Bool) {
        guard listingIncludesHidden != includesHidden else { return }
        let listing: @Sendable (URL) -> [FileTreeNode] = {
            FileTree.children(of: $0, includesHidden: includesHidden)
        }
        childrenCache = FileTreeChildrenCache(listChildren: listing)
        emptiness = FolderEmptinessCache(listChildren: listing)
        gitIgnoreCache.invalidateAll(keepingActiveDirectories: activeGitIgnoreDirectories)
        listingIncludesHidden = includesHidden
    }

    /// Der Dateifilter nutzt seine eigene Zeile unter der Tabwahl.
    private var filterFieldCompact: some View {
        HStack(spacing: 5) {
            Image(systemName: "magnifyingglass")
                .fastraFont(size: 10)
                .foregroundColor(Theme.textSecondary)
            TextField(L10n.string("Dateien filtern"),
                      text: $workspace.fileTreeFilterQuery)
                .textFieldStyle(.plain)
                .fastraFont(.small)
                .foregroundColor(Theme.textPrimary)
                // Escape leert den Filter — der Baum zeigt danach wieder
                // seinen alten Aufklappzustand (der blieb unangetastet).
                .onExitCommand { workspace.fileTreeFilterQuery = "" }
                .help("Filtert den Dateibaum nach Dateinamen (Teilstring, Groß-/Kleinschreibung egal). Inhalte durchsucht „In Projekt oder Ordnern suchen…“ (⇧⌘F).")
            if !workspace.fileTreeFilterQuery.isEmpty {
                Button {
                    workspace.fileTreeFilterQuery = ""
                } label: {
                    Image(systemName: "xmark.circle.fill")
                        .fastraFont(size: 10)
                        .foregroundColor(Theme.textSecondary)
                }
                .buttonStyle(.plain)
                .help("Filter leeren (Escape)")
                .accessibilityLabel("Filter leeren")
            }
        }
        .padding(.horizontal, 6)
        .padding(.vertical, 3)
        .background(Theme.surfaceBase)
        .clipShape(RoundedRectangle(cornerRadius: 5))
        .overlay(RoundedRectangle(cornerRadius: 5)
            .strokeBorder(Theme.stroke, lineWidth: 1))
        .frame(minWidth: 60, maxWidth: 220)
    }

    /// Zähler „N von M Dateien" + sichtbare Kappungs-Warnung. Erscheint nur
    /// während einer aktiven Filterung — das Feld selbst sitzt seit dem Umzug
    /// in die Kopfzeile (`filterFieldCompact`).
    @ViewBuilder private var filterStatusLine: some View {
        if let result = activeFilterResult {
            Text(result.truncated
                 ? L10n.format("%ld von %ld Dateien — nur die ersten %ld geprüft",
                               result.matchCount, result.totalFileCount,
                               FileTreeFilter.maximumScannedFiles)
                 : L10n.format("%ld von %ld Dateien",
                               result.matchCount, result.totalFileCount))
                .fastraFont(size: 9)
                .foregroundColor(Theme.textSecondary)
                .accessibilityLabel(L10n.format("%ld von %ld Dateien",
                                                result.matchCount,
                                                result.totalFileCount))
                // Selbsttest `sidebarfilter` liest hier den echt
                // gerenderten Zählerstand ab.
                .background(SelfTestMarker(
                    id: "sidebarFilterState-n\(result.matchCount)-m\(result.totalFileCount)"
                ).frame(width: 0, height: 0))
                .padding(.horizontal, 14)
                .padding(.bottom, 4)
        }
    }

    @ViewBuilder
    private func filterEmptyState(_ result: FileTreeFilterResult) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(L10n.format("Keine Dateinamen passen zu „%@“.",
                             workspace.fileTreeFilterQuery))
                .fastraFont(.small)
                .foregroundColor(Theme.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
            // Brücke zur Volltextsuche: Der Dateibaum filtert nur Namen —
            // wer Inhalte sucht, landet hier richtig.
            Button {
                // Mit Projekt im Projekt-Bereich, sonst in den gemerkten
                // Ordnern — derselbe Einstieg wie ⇧⌘F.
                workspace.presentMultiFileContentSearch()
            } label: {
                Label(L10n.string("Im Inhalt suchen…"), systemImage: "text.magnifyingglass")
                    .fastraFont(.small)
            }
            .buttonStyle(.link)
            .help("Öffnet den Suchdialog für die Volltextsuche im Projekt beziehungsweise in den Ordnern.")
            Spacer()
        }
        .padding(.horizontal, 14)
        .padding(.top, 4)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(SelfTestMarker(id: "sidebarFilterEmpty").frame(width: 0, height: 0))
    }

    /// Startet den asynchronen Filter-Scan. Tippen ist debounced (150 ms),
    /// FSEvents-Wiederholungen laufen sofort; ein neuer Scan bricht den
    /// laufenden ab. Ergebnisse veralteter Suchtexte werden verworfen.
    private func scheduleFilterScan(query: String, debounced: Bool) {
        filterScanTask?.cancel()
        guard !query.isEmpty else {
            filterScanTask = nil
            workspace.fileTreeFilterResult = nil
            return
        }
        let root = rootURL
        let includesHidden = workspace.showsHiddenProjectFiles
        let revision = workspace.fileMutationRevision
        let generation = workspace.projectGeneration
        filterScanTask = Task {
            if debounced {
                try? await Task.sleep(nanoseconds: 150_000_000)
            }
            guard !Task.isCancelled else { return }
            let result = await FileTreeFilter.runCancellableScan {
                FileTreeFilter.scan(rootURL: root, query: query, includesHidden: includesHidden)
            }
            guard let result, !Task.isCancelled else { return }
            await MainActor.run {
                workspace.acceptFileTreeFilterResult(result,
                    projectGeneration: generation, fileMutationRevision: revision)
            }
        }
    }

    static func aheadBehindText(_ status: GitStatusSummary) -> String {
        var parts: [String] = []
        if status.ahead == 1 {
            parts.append(L10n.string("1 lokaler Commit voraus"))
        } else if status.ahead > 1 {
            parts.append(L10n.format("%ld lokale Commits voraus", status.ahead))
        }
        if status.behind == 1 {
            parts.append(L10n.string("1 entfernter Commit fehlt"))
        } else if status.behind > 1 {
            parts.append(L10n.format("%ld entfernte Commits fehlen", status.behind))
        }
        return parts.joined(separator: L10n.string(", "))
    }

    private var relevantRemoteTrackingStates: [GitRemoteTrackingState] {
        GitRemoteTrackingPresentation.relevantStates(
            workspace.gitRepositorySnapshot?.remoteTracking ?? [],
            branch: workspace.gitStatus?.branch,
            upstream: workspace.gitStatus?.upstream
        )
    }

    static func remoteBadgeText(_ state: GitRemoteTrackingState,
                                fetch: GitFetchSnapshot?) -> String {
        "\(state.remote) \(GitRemoteTrackingPresentation.compactCounts(state, fetch: fetch))"
    }

    static func remoteComparisonText(
        _ states: [GitRemoteTrackingState]
    ) -> String {
        states.map { "\($0.shortName): \($0.compactCounts)" }
            .joined(separator: L10n.string(", "))
    }

    static func visibleRemoteComparisons(
        _ states: [GitRemoteTrackingState]
    ) -> [GitRemoteTrackingState] {
        Array(states.prefix(3))
    }

    static func additionalRemoteComparisonCount(
        _ states: [GitRemoteTrackingState]
    ) -> Int {
        max(0, states.count - 3)
    }

    private static func remoteColor(_ remote: String) -> Color {
        Theme.groupColors[GitRemoteColorIndex.index(
            for: remote,
            colorCount: Theme.groupColors.count
        )]
    }

    static func remoteComparisonDescription(
        _ states: [GitRemoteTrackingState],
        fetch: GitFetchSnapshot?,
        now: Date
    ) -> String {
        let comparisons = states.map { state -> String in
            let freshness: String
            if let date = fetch?.lastSuccessByRemote[state.remote] {
                freshness = L10n.format(
                    "zuletzt %@ abgerufen",
                    ageDescription(since: date, now: now)
                )
            } else {
                freshness = L10n.string("für diesen Remote noch nicht abgerufen")
            }
            let problem = fetch?.errorsByRemote[state.remote].map {
                " · " + L10n.format("Letzter Fetch fehlgeschlagen: %@", $0)
            } ?? ""
            return "\(state.shortName): \(state.compactCounts) · \(freshness)\(problem)"
        }.joined(separator: L10n.string(", "))
        let error = fetch?.error.map {
            " " + L10n.format("Letzter Fetch fehlgeschlagen: %@", $0)
        } ?? ""
        return L10n.format(
            "Vergleich je Remote: %@.%@ Der Vergleich nutzt lokale Remote-Tracking-Refs; der Server kann bereits neuer sein.",
            comparisons,
            error
        )
    }

    @ViewBuilder private func fetchControl(now: Date) -> some View {
        if workspace.gitRepositorySnapshot?.fetch.isBusy == true {
            ProgressView()
                .controlSize(.small)
                .accessibilityLabel("Remote-Änderungen werden abgerufen")
        } else {
            Button { workspace.gitFetch() } label: {
                Image(systemName: workspace.gitRepositorySnapshot?.fetch.error == nil
                      ? "arrow.down.circle" : "exclamationmark.arrow.circlepath")
                    .fastraFont(size: 10)
                    .foregroundColor(workspace.gitRepositorySnapshot?.fetch.error == nil
                                     ? Theme.textSecondary : Theme.diffRemovedFG)
            }
            .buttonStyle(.plain)
            .disabled(workspace.gitOperationsAreBusy)
            // fastraHelp statt .help: Der Knopf ist gerade dann deaktiviert,
            // wenn eine andere Git-Operation läuft — und genau dann soll der
            // Tooltip den Fetch-Stand erklären.
            .fastraHelp(Self.fetchDescription(workspace.gitRepositorySnapshot?.fetch, now: now))
            .accessibilityLabel(workspace.gitRepositorySnapshot?.fetch.error == nil
                                ? "Remote-Änderungen abrufen" : "Fetch erneut versuchen")
            .accessibilityValue(Self.fetchDescription(
                workspace.gitRepositorySnapshot?.fetch, now: now
            ))
            .accessibilityHint("Wählt einen Remote oder alle Remotes zum Abrufen. Arbeitsdateien bleiben erhalten.")
        }
    }

    static func comparisonDescription(_ status: GitStatusSummary,
                                      fetch: GitFetchSnapshot?, now: Date) -> String {
        let upstream = status.upstream ?? L10n.string("Kein Upstream")
        return L10n.format("Vergleich mit %@: %@. %@ Der Vergleich nutzt den zuletzt abgerufenen Remote-Tracking-Stand; der Server kann bereits neuer sein.",
                           upstream, aheadBehindText(status),
                           fetchDescription(fetch, now: now))
    }

    static func fetchDescription(_ snapshot: GitFetchSnapshot?, now: Date = Date()) -> String {
        guard let snapshot else { return L10n.string("Noch nie abgerufen") }
        if let error = snapshot.error {
            let success = snapshot.lastSuccess.map { ageDescription(since: $0, now: now) }
                ?? L10n.string("noch nie erfolgreich")
            return L10n.format("Letzter Fetch fehlgeschlagen: %@ · Letzter Erfolg: %@",
                               error, success)
        }
        guard let date = snapshot.lastSuccess else {
            return L10n.string("Noch nie erfolgreich abgerufen")
        }
        return L10n.format("Zuletzt %@ abgerufen", ageDescription(since: date, now: now))
    }

    static func ageDescription(since date: Date, now: Date) -> String {
        let seconds = max(0, Int(now.timeIntervalSince(date)))
        if seconds < 60 { return L10n.string("vor weniger als einer Minute") }
        let minutes = seconds / 60
        if minutes < 60 {
            return minutes == 1 ? L10n.string("vor 1 Minute")
                : L10n.format("vor %ld Minuten", minutes)
        }
        let hours = minutes / 60
        if hours < 48 {
            return hours == 1 ? L10n.string("vor 1 Stunde")
                : L10n.format("vor %ld Stunden", hours)
        }
        let days = hours / 24
        if days < 7 {
            return days == 1 ? L10n.string("vor 1 Tag")
                : L10n.format("vor %ld Tagen", days)
        }
        return DateFormatter.localizedString(from: date, dateStyle: .medium,
                                             timeStyle: .short)
    }

    /// Die Git-Aktions-Einträge — geteilt zwischen Seitenleisten-Popup und dem
    /// „Git"-Menü in der Menüleiste (via `GitActionMenu`).
    @ViewBuilder private var gitActionMenuItems: some View {
        GitActionMenu(workspace: workspace)
    }
}

/// Die kuratierten Git-Aktionen als Menü-Einträge.
/// Einmal definiert, an zwei Stellen eingehängt: Seitenleisten-Popup und
/// „Git"-Menü in der Menüleiste. Jeder Punkt trägt seinen dezenten Hilfe-Text
/// als Tooltip (`.help`) — sichtbar bei Bedarf, nie aufdringlich.
struct GitActionMenu: View {
    @ObservedObject var workspace: Workspace

    var body: some View {
        Button("Alles committen…") { workspace.gitCommitAll() }
            .help("Alle Änderungen stagen und committen (git add -A + commit).")
            .disabled(workspace.gitOperationsAreBusy)
        Button("Letzten Commit ergänzen") { workspace.gitAmendNoEdit() }
            .help("Aktuelle Änderungen in den letzten Commit aufnehmen, Botschaft bleibt (git commit --amend --no-edit).")
            .disabled(workspace.gitOperationsAreBusy)

        Divider()

        if !workspace.gitPushTargets.isEmpty {
            ForEach(workspace.gitPushTargets, id: \.remote) { target in
                Button(L10n.format("Push zu %@", target.remote)) {
                    workspace.gitPush(to: target)
                }
                .help(L10n.format("Push-Ziel: %@", target.displayAddress))
                .disabled(workspace.gitOperationsAreBusy)
            }
        } else {
            Button("Push") { workspace.gitPush() }
                .help("Konfigurierte Remotes und Push-Adressen prüfen.")
                .disabled(workspace.gitOperationsAreBusy)
        }
        Button("Pull (Fast-Forward)") { workspace.gitPullFastForward() }
            .help("Entfernte Commits nur übernehmen, wenn nichts kollidiert — kein Merge-Commit (git pull --ff-only).")
            .disabled(workspace.gitOperationsAreBusy)
        Button("Pull") { workspace.gitPull() }
            .help("Entfernte Commits mit der in Fastra gewählten expliziten Strategie einbinden.")
            .disabled(workspace.gitOperationsAreBusy)
        Button("Fetch") { workspace.gitFetch() }
            .help("Entfernten Stand holen, ohne lokal etwas zu ändern (git fetch).")
            .disabled(workspace.gitOperationsAreBusy)

        Divider()

        Button("Verlauf durchsuchen…") { workspace.gitPickaxe() }
            .help("Finde den Commit, der eine Textstelle eingeführt oder entfernt hat (git log -S).")
        Button("Zum vorherigen Branch") { workspace.gitSwitchPrevious() }
            .help("Zum zuletzt ausgecheckten Branch zurückspringen (git switch -).")
            .disabled(workspace.gitOperationsAreBusy)

        Button("Neuen Branch erstellen…") { workspace.gitCreateBranch() }
            .help("Erstellt nach Git-Prüfung einen neuen Branch am aktuellen Commit.")
            .disabled(workspace.gitOperationsAreBusy)
        Button("Getrackte Änderungen stashen…") { workspace.gitStash(includeUntracked: false) }
            .help("Legt einen Stash nur für getrackte Änderungen an; nichts wird automatisch gepusht.")
            .disabled(workspace.gitOperationsAreBusy)
        Button("Änderungen inkl. unversionierter Dateien stashen…") {
            workspace.gitStash(includeUntracked: true)
        }
        .help("Legt einen Stash einschließlich unversionierter Dateien an.")
        .disabled(workspace.gitOperationsAreBusy)
        Button("Letzten Stash anwenden…") { workspace.gitStashPop() }
            .help("Nur bei sauberem Arbeitsbaum; kann Konflikte erzeugen.")
            .disabled(workspace.gitOperationsAreBusy)

        if workspace.gitOperationState == .rebase {
            Button("Aktuellen Rebase-Commit überspringen…") { workspace.gitSkipRebase() }
                .help("Warnung: Lässt den aktuellen Commit aus dem neu aufgebauten Verlauf aus.")
                .disabled(workspace.gitOperationsAreBusy)
        }
        if workspace.gitOperationState != nil {
            Button("Git-Vorgang fortsetzen") { workspace.gitContinueOperation() }
                .disabled(!GitOperationControlAvailability.continueEnabled(
                    isBusy: workspace.gitOperationsAreBusy,
                    hasConflicts: !workspace.conflictedGitChanges.isEmpty
                ))
                .help(GitOperationControlText.continueHelp(
                    hasConflicts: !workspace.conflictedGitChanges.isEmpty,
                    isBusy: workspace.gitOperationsAreBusy
                ))
            Button("Git-Vorgang abbrechen…") { workspace.gitAbortOperation() }
                .disabled(!GitOperationControlAvailability.abortEnabled(
                    isBusy: workspace.gitOperationsAreBusy
                ))
                .help(GitOperationControlText.abortHelp(
                    isBusy: workspace.gitOperationsAreBusy
                ))
        }

        Button("Force Push with Lease…") { workspace.gitForcePushWithLease() }
            .help("Erzwingt nur mit --force-with-lease und eigener Bestätigung; niemals blindes --force.")
            .disabled(workspace.gitOperationsAreBusy)

        Divider()
        Button("Git-Identität konfigurieren…") { workspace.gitConfigureIdentity() }
            .help(workspace.gitIdentity?.sourceDescription
                  ?? L10n.string("Repository-lokale und globale Git-Identität prüfen oder konfigurieren."))
            .disabled(workspace.gitOperationsAreBusy)

        Divider()
        Button("Terminal im aktuellen Ordner …") { workspace.openTerminal() }
            .disabled(workspace.terminalDirectory == nil)
            .help(workspace.terminalDirectory == nil
                  ? workspace.terminalUnavailableReason
                  : L10n.string("Öffnet Terminal.app nativ im Projektordner."))
    }
}

/// Eine Ordner-Ebene mit rekursiv aufgeklappten Unterordnern.
/// Der `body` liest ausschließlich den `FileTreeChildrenCache`, damit
/// Enumeration und Sortierung großer Ordner den Main-Thread nicht blockieren.
/// Der Cache lädt fehlende Einträge im Hintergrund und publiziert sie.
private struct FileTreeLevel: View {
    let url: URL
    let depth: Int
    /// Vorläufiger Hinweis für Kinder eines bereits als ignoriert erkannten
    /// Ordners, bis `git check-ignore` für diese Ebene abgeschlossen ist.
    let parentIsIgnored: Bool
    @Binding var expanded: Set<String>
    /// Aktiver Dateinamens-Filter: blendet Nicht-Treffer aus und
    /// klappt Treffer-Pfade zwangsweise auf — ohne `expanded` anzufassen,
    /// damit Escape/X den vorigen Zustand unverändert wiederherstellt.
    let filter: FileTreeFilterResult?
    /// Gecachte Verzeichnis-Listings; Published-Updates rendern die Ebene neu,
    /// sobald ein Hintergrund-Listing eintrifft.
    @ObservedObject var childrenCache: FileTreeChildrenCache
    @ObservedObject var emptiness: FolderEmptinessCache
    @ObservedObject var gitIgnoreCache: FileTreeGitIgnoreCache
    @EnvironmentObject var workspace: Workspace
    let onMutation: () -> Void

    /// Effektiver Aufklappzustand: beim Filtern erzwungen, sonst gespeichert.
    private func isExpanded(_ node: FileTreeNode) -> Bool {
        if let filter {
            return filter.expandedDirectories.contains(node.url.path)
        }
        return expanded.contains(node.id)
    }

    private func rowStyle(for node: FileTreeNode) -> GitTreeRowStyle {
        let ignored = gitIgnoreCache.isIgnored(
            url: node.url,
            in: url,
            fallbackWhenUnchecked: parentIsIgnored
        )
        return workspace.gitTreeRowStyle(for: node.url,
                                         isDirectory: node.isDirectory,
                                         isIgnored: ignored)
    }

    var body: some View {
        ForEach(visibleChildren) { node in
            let style = rowStyle(for: node)
            FileTreeRow(node: node,
                        depth: depth,
                        isExpanded: isExpanded(node),
                        filterActive: filter != nil,
                        isActive: workspace.activeTab?.url == node.url,
                        isSelected: node.isDirectory
                            && workspace.selectedFileTreeFolder == node.url,
                        // Erst Chevron zeigen, dann ggf. entfernen: bis die
                        // Hintergrund-Prüfung fertig ist, gilt der Ordner als
                        // aufklappbar (kein Blockieren auf langsamen Volumes).
                        showsChevron: !emptiness.isKnownEmpty(node.url),
                        gitRowStyle: style,
                        onMutation: onMutation) {
                if node.isDirectory {
                    openDirectory(node)
                } else {
                    // Datei-Klick hebt die Ordner-Markierung wieder auf.
                    workspace.selectedFileTreeFolder = nil
                    workspace.openFileOrFolder(at: node.url)
                }
            }
            .onAppear {
                if node.isDirectory { emptiness.probe(node.url) }
            }
            if node.isDirectory && isExpanded(node) {
                FileTreeLevel(url: node.url, depth: depth + 1,
                              parentIsIgnored: style.isIgnored,
                              expanded: $expanded, filter: filter,
                              childrenCache: childrenCache,
                              emptiness: emptiness,
                              gitIgnoreCache: gitIgnoreCache,
                              onMutation: onMutation)
            }
        }
    }

    private func openDirectory(_ node: FileTreeNode) {
        guard !node.url.pathExtension.isEmpty else {
            toggleDirectory(node)
            return
        }
        let project = workspace.projectURL
        MarkdownImportService.shared.withCatalog { _ in
            guard workspace.projectURL == project else { return }
            toggleDirectory(node)
        }
    }

    private func toggleDirectory(_ node: FileTreeNode) {
        // Ein Dokumentpaket (`.rtfd`) liegt auf der Platte als
        // Ordner, ist aber ein Dokument. Ohne diese Abzweigung
        // klappte ein Klick es nur auf — die Umwandlung war im
        // Dateibaum nur über das Rechtsklickmenü erreichbar.
        if let format = workspace.markdownImportPackageFormat(at: node.url) {
            switch workspace.markdownImportDecisions.askPackageChoice(for: node.url,
                                                            format: format) {
            case .convert:
                workspace.selectedFileTreeFolder = nil
                workspace.convertToMarkdown(node.url)
                return
            case .cancel:
                return
            case .openAsFolder:
                break   // unten wie ein gewöhnlicher Ordner aufklappen
            }
        }
        // Ordner-Klick markiert den Ordner (Save-Dialog-Vorschlag,
        // Etappe 1); leere Ordner bleiben selektierbar, klappen
        // aber nichts auf.
        workspace.selectedFileTreeFolder = node.url
        if emptiness.isKnownEmpty(node.url) { return }
        // Beim Filtern ist die Aufklappung erzwungen — der
        // gespeicherte Zustand darf sich nicht still ändern.
        if filter != nil { return }
        if expanded.contains(node.id) {
            expanded.remove(node.id)
        } else {
            expanded.insert(node.id)
        }
    }

    /// Kinder dieser Ebene — unter aktivem Filter nur Treffer-Dateien und
    /// Ordner auf dem Weg zu Treffern. Reiner Speicherzugriff; ein fehlendes
    /// Listing stößt das Hintergrund-Laden an und liefert vorerst [].
    private var visibleChildren: [FileTreeNode] {
        let children = childrenCache.children(of: url)
        if workspace.gitStatus != nil, !children.isEmpty {
            gitIgnoreCache.ensureChecked(directory: url, children: children)
        }
        guard let filter else { return children }
        return children.filter { FileTreeFilter.isVisible(node: $0, result: filter) }
    }
}

/// Eine Zeile im Dateibaum: Einrückung nach Tiefe, Chevron nur bei Ordnern,
/// aktive Datei hervorgehoben (gleiche Sprache wie `FileRow` der
/// „GEÖFFNET"-Liste).
private struct FileTreeRow: View {
    let node: FileTreeNode
    let depth: Int
    let isExpanded: Bool
    /// `true`, während der Dateinamens-Filter aktiv ist — Teil der
    /// Selbsttest-Marker-ID (siehe unten).
    let filterActive: Bool
    let isActive: Bool
    /// Ordner in der Seitenleiste markiert (Save-Dialog-Vorschlag, Etappe 1).
    let isSelected: Bool
    /// `false`, sobald die Hintergrund-Prüfung den Ordner als leer erkannt
    /// hat — dann Ordnersymbol ohne Aufklapp-Chevron, weiter selektierbar.
    let showsChevron: Bool
    /// Visueller Git-Zustand der Zeile (normal = Primärtext, ignoriert = Grau,
    /// geändert/unversioniert/Ordner-Rollup = Fastra-Git-Farbe).
    let gitRowStyle: GitTreeRowStyle
    let onMutation: () -> Void
    let action: () -> Void

    /// Textfarbe des Namens: Git-Farbe vor ignoriertem Grau vor Primärtext.
    /// Aktiv-Hervorhebung kommt über den Zeilenhintergrund und das blaue Icon.
    private var nameColor: Color {
        switch gitRowStyle {
        case .state(let state): return Theme.gitColor(for: state)
        case .ignored:          return Theme.textSecondary
        case .normal:           return Theme.textPrimary
        }
    }

    private var mutedIconColor: Color {
        gitRowStyle.isIgnored ? Theme.textSecondary.opacity(0.65) : Theme.textSecondary
    }

    var body: some View {
        Button(action: action) {
            HStack(spacing: 5) {
                if node.isDirectory {
                    if showsChevron {
                        Image(systemName: isExpanded ? "chevron.down" : "chevron.right")
                            .fastraFont(size: 8, weight: .semibold)
                            .foregroundColor(mutedIconColor)
                            .frame(width: 10)
                    } else {
                        // Leerer Ordner: Platz bleibt reserviert, damit die
                        // Einrückung aller Zeilen bündig bleibt.
                        Spacer().frame(width: 10)
                    }
                    Image(systemName: isExpanded ? "folder.fill" : "folder")
                        .fastraFont(size: 11)
                        .foregroundColor(mutedIconColor)
                } else {
                    Spacer().frame(width: 10)
                    Image(systemName: "doc")
                        .fastraFont(size: 11)
                        .foregroundColor(isActive ? Theme.accentReadable : mutedIconColor)
                }
                Text(node.name)
                    .fastraFont(.small)
                    .foregroundColor(nameColor)
                    .lineLimit(1)
                    .truncationMode(.middle)
                Spacer(minLength: 0)
                // Git-Indikator rechts: Datei-Kürzel (M/U/A/…) oder farbiger
                // Rollup-Punkt am Ordner mit Änderungen im Unterbaum.
                if case .state(let state) = gitRowStyle {
                    if node.isDirectory {
                        Circle()
                            .fill(Theme.gitColor(for: state))
                            .frame(width: 5, height: 5)
                            .help(state.tooltip)
                    } else {
                        Text(state.badge)
                            .fastraFont(size: 10, weight: .semibold, design: .monospaced)
                            .foregroundColor(Theme.gitColor(for: state))
                            .help(state.tooltip)
                    }
                }
            }
            .padding(.leading, 14 + CGFloat(depth) * 12)
            .padding(.trailing, 8)
            .padding(.vertical, 3)
            .background(isActive || isSelected ? Theme.surfaceRaised : Color.clear)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .contextMenu {
            FileTreeContextMenu(directory: node.isDirectory
                                ? node.url : node.url.deletingLastPathComponent(),
                                node: node,
                                onMutation: onMutation)
        }
        // Selbsttests (`sidebarfilter`) prüfen über diesen Marker, welche
        // Zeilen wirklich gerendert sind — nicht bloß den Modellzustand.
        // Die Filterphase steckt mit in der ID: LazyVStack hält NSViews
        // entfernter Zeilen in einem Wiederverwendungs-Pool, eine bloße
        // „Marker weg?"-Prüfung wäre deshalb unzuverlässig. Gepoolte
        // Alt-Views tragen aber nie die ID der aktuellen Phase.
        .background(SelfTestMarker(
            id: "fileTreeRow-\(node.name)-\(filterActive ? "gefiltert" : "voll")"
        ).frame(width: 0, height: 0))
    }
}

/// Native Dateiaktionen am Baum. Löschen bedeutet bewusst „in den Papierkorb“
/// statt unwiderruflichem `removeItem`; Umbenennen und Neu validieren Namen
/// zentral über `FileTreeOperations`.
struct FileTreeContextMenu: View {
    let directory: URL
    let node: FileTreeNode?
    /// `false` nur am gemeinsamen Seitenleisten-Kopf: Dort zeigt bereits der
    /// Kopf selbst „Im Finder zeigen…“ — der Punkt wäre sonst doppelt.
    var includeFinderReveal: Bool = true
    let onMutation: () -> Void
    @EnvironmentObject var workspace: Workspace

    var body: some View {
        Button("Neue Datei…") { create(isDirectory: false) }
        Button("Neuer Ordner…") { create(isDirectory: true) }

        Divider()
        if includeFinderReveal {
            Button("Im Finder zeigen…") { revealInFinder() }
            Button("Pfad kopieren") { FilePathClipboard.copy(node?.url ?? directory) }
        }
        Button("Terminal hier öffnen …") { workspace.openTerminal(at: directory) }
            .help("Öffnet Terminal.app nativ in diesem Ordner.")

        if let node {
            // Verlauf genau dieser Datei im Graph-Tab der Seitenleiste. Nur
            // bei Git-Repo und nur für Dateien: `git log --follow` verlangt
            // genau einen Pfad und verfolgt damit auch Umbenennungen.
            if !node.isDirectory, workspace.canShowGitHistory(for: node.url) {
                Divider()
                Button("Git-Historie anzeigen") { workspace.showGitHistory(for: node.url) }
                    .help("Zeigt im Graph-Tab der Seitenleiste nur die Commits dieser Datei.")
            }
            // Umwandeln, ohne die Datei vorher zu öffnen. Nur sichtbar, wenn
            // das externe Werkzeug dieses Format gerade wirklich beherrscht —
            // ein Punkt, der immer scheitert, wäre schlimmer als keiner.
            if workspace.canConvertToMarkdown(node.url) {
                Divider()
                Button("In Markdown umwandeln…") { workspace.convertToMarkdown(node.url) }
            }
            Divider()
            // AppKit kann die Aktion erst nach einem zwischenzeitlichen Tabwechsel zustellen.
            let openingContext = workspace.fileTreeDuplicateContext()
            Button("Duplizieren") { duplicate(node, openingContext: openingContext) }
            Button("Umbenennen…") { rename(node) }
            Button("In den Papierkorb legen…", role: .destructive) { trash(node) }
        }
    }

    /// Zeigt den angeklickten Eintrag im Finder. Beim Kontextmenü der
    /// Projektüberschrift gibt es keinen einzelnen Knoten; dort wird stattdessen
    /// der Projektordner selbst ausgewählt.
    private func revealInFinder() {
        NSWorkspace.shared.activateFileViewerSelecting([node?.url ?? directory])
    }

    private func create(isDirectory: Bool) {
        let kindKey = isDirectory ? "Ordner" : "Datei"
        let kind = L10n.string(kindKey)
        guard let name = Workspace.promptForText(
            title: L10n.format("Neu: %@", kind),
            info: L10n.format("Name im Ordner „%@“:", directory.lastPathComponent),
            placeholder: L10n.string(isDirectory ? "Neuer Ordner" : "Neue Datei.txt")
        ) else { return }
        do {
            let created = try FileTreeOperations.create(named: name, in: directory,
                                                        isDirectory: isDirectory)
            onMutation()
            if !isDirectory { workspace.loadFile(at: created) }
        } catch {
            showError(title: L10n.format("%@ konnte nicht angelegt werden", kind), error: error)
        }
    }

    private func rename(_ node: FileTreeNode) {
        guard let name = Workspace.promptForText(
            title: L10n.string("Umbenennen"),
            info: L10n.format("Neuer Name für „%@“:", node.name),
            placeholder: node.name,
            initialValue: node.name
        ) else { return }
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard trimmed != node.name else { return }
        workspace.renameFileTreeItem(at: node.url, to: trimmed) { result in
            switch result {
            case .success:
                onMutation()
            case .failure(let error):
                guard !(error is CancellationError) else { return }
                showError(title: L10n.format("„%@“ konnte nicht umbenannt werden", node.name), error: error)
            }
        }
    }

    private func duplicate(_ node: FileTreeNode, openingContext: Workspace.FileTreeDuplicateContext) {
        workspace.duplicateFileTreeItem(at: node.url, isDirectory: node.isDirectory,
                                        openingContext: openingContext) { result in
            switch result {
            case .success:
                onMutation()
            case .failure(let error):
                showError(title: L10n.format("„%@“ konnte nicht dupliziert werden", node.name),
                          error: error)
            }
        }
    }

    private func trash(_ node: FileTreeNode) {
        // Ab hier bis zur NSWorkspace-Rückmeldung sperrt der Workspace neue
        // Hex-Eingaben am betroffenen Pfad. Textpuffer kann Fastra nach dem
        // Verschieben als unbenannten Tab retten; eine Byteänderung braucht
        // dagegen zwingend die noch vorhandene Originaldatei.
        guard let operation = workspace.beginFileTreeTrash(node.url) else { return }
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = L10n.format("„%@“ in den Papierkorb legen?", node.name)
        alert.informativeText = L10n.string("Der Eintrag kann über den Finder wiederhergestellt werden.")
        alert.addButton(withTitle: L10n.string("In den Papierkorb"))
        alert.addButton(withTitle: L10n.string("Abbrechen"))
        guard alert.runModal() == .alertFirstButtonReturn else {
            workspace.finishFileTreeTrash(operation)
            return
        }

        NSWorkspace.shared.recycle([node.url]) { _, error in
            DispatchQueue.main.async {
                if let error {
                    workspace.finishFileTreeTrash(operation)
                    showError(title: L10n.format("„%@“ konnte nicht verschoben werden", node.name),
                              error: error)
                } else {
                    workspace.handleFileTreeTrash(node.url, operation: operation)
                    workspace.finishFileTreeTrash(operation)
                    onMutation()
                }
            }
        }
    }

    private func showError(title: String, error: Error) {
        NSAlert.runWarning(title: title, text: error.localizedDescription)
    }
}

/// Hält die Verzeichnis-Listings des Dateibaums pro Ordnerpfad im Speicher
///: `FileTreeLevel.body` las die Kinder
/// bisher bei jedem SwiftUI-Durchlauf synchron von der Platte und sortierte
/// sie — bei sehr großen Ordnern (z. B. dem System-Temp-Ordner) verbrachte
/// der Main-Thread praktisch die gesamte Zeit in Enumeration+Sortierung.
///
/// Grundsätze:
/// - Der View-Body liest ausschließlich aus diesem Cache (reiner
///   Speicherzugriff). Fehlt ein Eintrag, wird er auf einer Hintergrund-
///   Queue geladen; das Published-Update rendert die Ebene danach von selbst.
/// - Invalidierung kommt vom bestehenden FSEvents-Wächter
///   (`ProjectFileWatcher.generation`). Der alte Stand bleibt dabei bis zur
///   Lieferung sichtbar (kein Flackern des Baums).
/// - Idempotent gegenüber gebündelten FSEvents: unveränderte Listings werden
///   nicht erneut publiziert, doppelte Ladeaufträge pro Pfad gebündelt.
@MainActor
final class FileTreeChildrenCache: ObservableObject {
    typealias LoadScheduler = (@escaping @Sendable () -> Void) -> Void
    typealias ResultScheduler = (@escaping @MainActor @Sendable () -> Void) -> Void

    /// Fertige Listings pro Ordnerpfad. Published, damit eintreffende
    /// Hintergrund-Ergebnisse die sichtbaren Ebenen neu rendern.
    @Published private(set) var entries: [String: [FileTreeNode]] = [:]
    /// Pfade mit laufendem Ladeauftrag — bündelt doppelte Anforderungen.
    private var inFlight: Set<String> = []
    /// Zählt Invalidierungen. Ein Ladeergebnis, das eine Invalidierung
    /// überholt hat (Lesen begann davor), wird zwar angezeigt, aber sofort
    /// durch ein frisches Listing ersetzt.
    private var generation = 0
    /// Verzeichnis-Listing, für Tests injizierbar; Default sind die echten
    /// Filter- und Sortierregeln des Dateibaums.
    private let listChildren: @Sendable (URL) -> [FileTreeNode]
    /// Getrennte Scheduler halten die Hintergrund-/Main-Thread-Grenze
    /// sichtbar und erlauben synchrone Tests (gleiches Muster wie
    /// `FolderEmptinessCache`).
    private let scheduleLoad: LoadScheduler
    private let deliverResult: ResultScheduler

    init(listChildren: @escaping @Sendable (URL) -> [FileTreeNode]
            = { FileTree.children(of: $0) },
         scheduleLoad: @escaping LoadScheduler = {
             DispatchQueue.global(qos: .userInitiated).async(execute: $0)
         },
         deliverResult: @escaping ResultScheduler = { work in
             DispatchQueue.main.async { work() }
         }) {
        self.listChildren = listChildren
        self.scheduleLoad = scheduleLoad
        self.deliverResult = deliverResult
    }

    /// Kinder eines Ordners aus dem Speicher. Noch nie geladene Ordner
    /// liefern vorerst [] und stoßen das Hintergrund-Laden an — darf deshalb
    /// gefahrlos im View-Body aufgerufen werden (keine Platten-I/O, keine
    /// Published-Änderung während des Renderns).
    func children(of url: URL) -> [FileTreeNode] {
        let path = url.path
        if let cached = entries[path] { return cached }
        load(url)
        return []
    }

    /// Nur aus dem Speicher lesen, ohne ein fehlendes Listing nachzuladen.
    func cachedChildren(of url: URL) -> [FileTreeNode]? {
        entries[url.path]
    }

    /// FSEvents-Invalidierung: alle bekannten Listings im Hintergrund neu
    /// einlesen. Die alten Werte bleiben bis zur Lieferung stehen.
    func invalidateAll() {
        generation &+= 1
        for path in entries.keys {
            load(URL(fileURLWithPath: path, isDirectory: true))
        }
    }

    private func load(_ url: URL) {
        let path = url.path
        guard !inFlight.contains(path) else { return }
        inFlight.insert(path)
        let expected = generation
        let list = listChildren
        let deliver = deliverResult
        scheduleLoad {
            let result = list(url)
            deliver { [weak self] in
                guard let self else { return }
                self.inFlight.remove(path)
                // Unveränderte Listings nicht erneut publizieren — erspart
                // Render-Kaskaden bei FSEvents ohne sichtbare Änderung.
                if self.entries[path] != result {
                    self.entries[path] = result
                }
                // Kam während des Lesens eine neue Invalidierung, kann das
                // Ergebnis schon wieder veraltet sein → sofort neu lesen.
                if self.generation != expected {
                    self.load(url)
                }
            }
        }
    }
}

/// Merkt sich asynchron festgestellte leere Ordner (der aktuellen
/// Sprachauswahl: Ordner ohne sichtbaren Inhalt zeigen kein Aufklapp-Chevron).
/// Grundsätze: - Erst Chevron zeigen, dann ggf. entfernen: bis das Ergebnis da
/// ist, gilt der Ordner als aufklappbar. Die Prüfung läuft auf einer
/// Hintergrund- Queue und blockiert auf langsamen Volumes niemals den
/// Main-Thread. - Gleiche Filterregeln wie beim Aufklappen: `FileTree.children`
/// (versteckte Einträge zählen nicht als Inhalt). - Idempotent gegenüber
/// gebündelten FSEvents: Ergebnisse landen als Set-Insert/-Remove; doppelte
/// Proben desselben Pfads werden gebündelt.
@MainActor
final class FolderEmptinessCache: ObservableObject {
    typealias ProbeScheduler = (@escaping @Sendable () -> Void) -> Void
    typealias ResultScheduler = (@escaping @MainActor @Sendable () -> Void) -> Void

    @Published private(set) var emptyFolders: Set<String> = []
    private var inFlight: Set<String> = []
    /// Verzeichnis-Listing, für Tests injizierbar; Default sind die echten
    /// Filterregeln des Dateibaums.
    private let listChildren: @Sendable (URL) -> [FileTreeNode]
    /// Getrennte Scheduler halten die produktive Hintergrund-/Main-Thread-
    /// Grenze sichtbar und erlauben Tests ohne Wartefristen. Die Tests führen
    /// beide Schritte synchron aus, prüfen aber exakt dieselbe Zustandslogik.
    private let scheduleProbe: ProbeScheduler
    private let deliverProbeResult: ResultScheduler

    init(listChildren: @escaping @Sendable (URL) -> [FileTreeNode]
            = { FileTree.children(of: $0) },
         scheduleProbe: @escaping ProbeScheduler = {
             DispatchQueue.global(qos: .utility).async(execute: $0)
         },
         deliverProbeResult: @escaping ResultScheduler = { work in
             DispatchQueue.main.async { work() }
         }) {
        self.listChildren = listChildren
        self.scheduleProbe = scheduleProbe
        self.deliverProbeResult = deliverProbeResult
    }

    func isKnownEmpty(_ url: URL) -> Bool {
        emptyFolders.contains(url.path)
    }

    /// Stößt die Hintergrund-Prüfung für einen Ordner an. Läuft für denselben
    /// Pfad bereits eine Probe, passiert nichts (die laufende liefert das
    /// Ergebnis); nach ihrem Abschluss darf erneut geprüft werden.
    func probe(_ url: URL) {
        let path = url.path
        guard !inFlight.contains(path) else { return }
        inFlight.insert(path)
        let list = listChildren
        let deliver = deliverProbeResult
        scheduleProbe {
            let isEmpty = list(url).isEmpty
            deliver { [weak self] in
                guard let self else { return }
                self.inFlight.remove(path)
                if isEmpty {
                    self.emptyFolders.insert(path)
                } else {
                    self.emptyFolders.remove(path)
                }
            }
        }
    }
}

/// Merkt sich pro sichtbarer Ordnerebene asynchron per `git check-ignore`,
/// welche Einträge gitignoriert sind.
///
/// Grundsätze (analog zu `FileTreeChildrenCache` und `FolderEmptinessCache`):
/// - Nur sichtbare bzw. aufgeklappte Ebenen werden geprüft — geschlossene
///   Ordner wie `node_modules` oder `target` verursachen keine Arbeit.
/// - Der View-Body liest nur aus dem Speicher; fehlende/veraltete Prüfungen
///   laufen im Hintergrund und publizieren erst bei wirklicher Änderung.
/// - Invalidierung behält den letzten bekannten Stand bis zur Antwort (kein Flackern).
@MainActor
final class FileTreeGitIgnoreCache: ObservableObject {
    typealias CancelHandle = @Sendable () -> Void
    typealias IgnoreRunner = @Sendable (_ relativePaths: [String],
                                        _ completion: @escaping @Sendable (Set<String>?) -> Void) -> CancelHandle?
    typealias ResultScheduler = (@escaping @MainActor @Sendable () -> Void) -> Void

    private struct QuerySignature: Equatable {
        let generation: Int
        let relativePaths: [String]
    }

    private struct InFlightEntry {
        let id: Int
        let cancel: CancelHandle?
    }

    nonisolated static let defaultMaxConcurrentChecks = 3

    /// Ignorierte projekt-relative Pfade je Verzeichnispfad.
    @Published private(set) var ignoredByDirectory: [String: Set<String>] = [:]
    private var checkedSignatures: [String: QuerySignature] = [:]
    private var latestRelativePaths: [String: [String]] = [:]
    /// Aktive Anfrage-ID, Signatur und Abbruch-Handle je Verzeichnis; veraltete Antworten
    /// (z. B. nach `clear()` oder `prune(...)`) werden anhand der ID verworfen.
    private var inFlightRequests: [String: InFlightEntry] = [:]
    /// Warteschlange zur Begrenzung gleichzeitiger `git check-ignore`-Subprozesse.
    private var pendingQueue: [String] = []
    private var pendingSet: Set<String> = []
    private var nextRequestID = 0
    private var generation = 0

    private let rootPath: String
    private let rootPrefix: String
    private let maxConcurrentChecks: Int
    private let runCheck: IgnoreRunner
    private let deliverResult: ResultScheduler

    init(rootURL: URL,
         maxConcurrentChecks: Int = FileTreeGitIgnoreCache.defaultMaxConcurrentChecks,
         runCheck: IgnoreRunner? = nil,
         deliverResult: @escaping ResultScheduler = { work in
             DispatchQueue.main.async { work() }
         }) {
        let path = rootURL.path
        self.rootPath = path
        self.rootPrefix = path.hasSuffix("/") ? path : path + "/"
        self.maxConcurrentChecks = max(1, maxConcurrentChecks)
        self.runCheck = runCheck ?? { relativePaths, completion in
            let handle = GitIgnoreChecker.checkIgnoredDetailed(relativePaths: relativePaths,
                                                               in: rootURL,
                                                               completion: completion)
            return { handle.cancel() }
        }
        self.deliverResult = deliverResult
    }

    func relativePath(for url: URL) -> String? {
        guard url.path.hasPrefix(rootPrefix) else { return nil }
        let relative = String(url.path.dropFirst(rootPrefix.count))
        return relative.isEmpty ? nil : relative
    }

    func isIgnored(url: URL, in directoryURL: URL, fallbackWhenUnchecked: Bool = false) -> Bool {
        guard let relative = relativePath(for: url) else { return false }
        if GitIgnoreChecker.isGitMetadataPath(relative) { return true }
        let dirPath = directoryURL.path
        if let ignored = ignoredByDirectory[dirPath] {
            return ignored.contains(relative)
        }
        return fallbackWhenUnchecked
    }

    /// Stößt bei Bedarf die Hintergrund-Prüfung für die direkten Kinder eines
    /// Ordners an. Darf im View-Body aufgerufen werden: keine Platten-I/O und
    /// keine synchrone `@Published`-Mutation.
    func ensureChecked(directory: URL, children: [FileTreeNode]) {
        let dirPath = directory.path
        let relativePaths = children.compactMap { relativePath(for: $0.url) }
            .filter { !GitIgnoreChecker.isGitMetadataPath($0) }
        latestRelativePaths[dirPath] = relativePaths

        let desired = QuerySignature(generation: generation, relativePaths: relativePaths)
        if checkedSignatures[dirPath] == desired || inFlightRequests[dirPath] != nil {
            return
        }
        enqueue(dirPath)
        drainQueue()
    }

    /// Entfernt eingeklappte oder gelöschte Ebenen und bricht deren laufende
    /// `git check-ignore`-Aufrufe sofort ab.
    func prune(keepingActiveDirectories activeDirectories: Set<String>) {
        var keep = activeDirectories
        keep.insert(rootPath)

        let staleDirs = Set(latestRelativePaths.keys)
            .union(checkedSignatures.keys)
            .union(ignoredByDirectory.keys)
            .union(inFlightRequests.keys)
            .union(pendingSet)
            .subtracting(keep)
        guard !staleDirs.isEmpty else { return }

        pendingSet.subtract(staleDirs)
        pendingQueue.removeAll { staleDirs.contains($0) }
        var updatedIgnored = ignoredByDirectory
        for dirPath in staleDirs {
            latestRelativePaths.removeValue(forKey: dirPath)
            checkedSignatures.removeValue(forKey: dirPath)
            if let entry = inFlightRequests.removeValue(forKey: dirPath) {
                entry.cancel?()
            }
            updatedIgnored.removeValue(forKey: dirPath)
        }
        if updatedIgnored.count != ignoredByDirectory.count {
            ignoredByDirectory = updatedIgnored
        }
        drainQueue()
    }

    /// Invalidiert aktive Ebenen (z. B. nach FSEvents oder Git-Status-Update)
    /// mit begrenzter Parallelität. Bisherige Ergebnisse bleiben bis zur Antwort sichtbar.
    func invalidateAll(keepingActiveDirectories activeDirectories: Set<String>? = nil) {
        if let activeDirectories {
            prune(keepingActiveDirectories: activeDirectories)
        }
        generation &+= 1
        for dirPath in latestRelativePaths.keys.sorted() {
            if inFlightRequests[dirPath] == nil {
                enqueue(dirPath)
            }
        }
        drainQueue()
    }

    /// Verwirft alle Ergebnisse und bricht laufende Prüfungen ab
    /// (z. B. wenn das Projekt kein Git-Repo mehr ist).
    func clear() {
        generation &+= 1
        let activeEntries = Array(inFlightRequests.values)
        inFlightRequests.removeAll()
        pendingQueue.removeAll()
        pendingSet.removeAll()
        checkedSignatures.removeAll()
        latestRelativePaths.removeAll()
        for entry in activeEntries {
            entry.cancel?()
        }
        if !ignoredByDirectory.isEmpty {
            ignoredByDirectory.removeAll()
        }
    }

    private func enqueue(_ dirPath: String) {
        guard latestRelativePaths[dirPath] != nil else { return }
        if pendingSet.insert(dirPath).inserted {
            pendingQueue.append(dirPath)
        }
    }

    private func drainQueue() {
        while inFlightRequests.count < maxConcurrentChecks, !pendingQueue.isEmpty {
            let dirPath = pendingQueue.removeFirst()
            pendingSet.remove(dirPath)
            guard inFlightRequests[dirPath] == nil,
                  let relativePaths = latestRelativePaths[dirPath] else {
                continue
            }
            let desired = QuerySignature(generation: generation, relativePaths: relativePaths)
            if checkedSignatures[dirPath] == desired {
                continue
            }
            startCheck(dirPath: dirPath, relativePaths: relativePaths, expectedGeneration: generation)
        }
    }

    private func startCheck(dirPath: String, relativePaths: [String], expectedGeneration: Int) {
        nextRequestID &+= 1
        let requestID = nextRequestID
        inFlightRequests[dirPath] = InFlightEntry(id: requestID, cancel: nil)
        let deliver = deliverResult
        if relativePaths.isEmpty {
            deliver { [weak self] in
                self?.finishCheck(dirPath: dirPath,
                                  relativePaths: relativePaths,
                                  expectedGeneration: expectedGeneration,
                                  requestID: requestID,
                                  ignored: [])
            }
            return
        }
        let cancel = runCheck(relativePaths) { [weak self] ignored in
            deliver {
                self?.finishCheck(dirPath: dirPath,
                                  relativePaths: relativePaths,
                                  expectedGeneration: expectedGeneration,
                                  requestID: requestID,
                                  ignored: ignored)
            }
        }
        if inFlightRequests[dirPath]?.id == requestID {
            inFlightRequests[dirPath] = InFlightEntry(id: requestID, cancel: cancel)
        } else {
            cancel?()
        }
    }

    private func finishCheck(dirPath: String,
                             relativePaths: [String],
                             expectedGeneration: Int,
                             requestID: Int,
                             ignored: Set<String>?) {
        // Veraltete Antwort (nach `clear()`, `prune(...)` oder überholter Anfrage) still verwerfen.
        guard inFlightRequests[dirPath]?.id == requestID else { return }
        inFlightRequests.removeValue(forKey: dirPath)
        defer { drainQueue() }

        guard let currentPaths = latestRelativePaths[dirPath] else { return }
        let needsFollowUp = generation != expectedGeneration || currentPaths != relativePaths
        if !needsFollowUp {
            // Auch nach einem Fehler erst bei neuer Generation oder geänderten Pfaden erneut starten.
            checkedSignatures[dirPath] = QuerySignature(generation: expectedGeneration,
                                                        relativePaths: relativePaths)
            if let ignored, ignoredByDirectory[dirPath] != ignored {
                ignoredByDirectory[dirPath] = ignored
            }
        }
        if needsFollowUp {
            enqueue(dirPath)
        }
    }
}
