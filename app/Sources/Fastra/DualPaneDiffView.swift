// DualPaneDiffView.swift
//
// Gemeinsamer Dual-Pane-Diff-Renderer: eine Optik, eine
// Tastatur-Navigation und eine Differenzen-Liste für den git-losen
// Datei-Vergleich und die Git-Diff-Tabs. Beide Spalten leben in derselben
// LazyVStack und damit in exakt derselben Scrollposition. Die Komponente ist
// bewusst „dumm": Sie rendert vorbereitete `DiffDisplayItem`s und
// `DiffListEntry`s. Wer sie einbettet (FileDiffView, GitDualPaneDiffView),
// besitzt den Falt- und Auswahlzustand und baut die Elemente aus seinem
// jeweiligen Modell — die Zeilen-Ausrichtung selbst bleibt unangetastet in
// `FileDiff` bzw. `GitDiffParser`.

import SwiftUI

// MARK: - Anzeige-Modell

/// Eine ausgerichtete Anzeigezeile — gemeinsame Form für Datei- und Git-Diff.
struct DiffDisplayRow: Hashable, Identifiable {
    /// Stabile Identität (Scroll-Ziel): Git-Row-ID bzw. „row-N" im Datei-Diff.
    let id: String
    /// Position in der vollen (ungefalteten) Zeilenfolge — Basis der
    /// Hervorhebung des gewählten Unterschieds.
    let ordinal: Int
    let kind: FileDiff.RowKind
    let beforeNumber: Int?
    let afterNumber: Int?
    let before: String?
    let after: String?
    let beforeHighlight: Range<Int>?
    let afterHighlight: Range<Int>?
    let beforeMissingFinalNewline: Bool
    let afterMissingFinalNewline: Bool
    let intralineWasLimited: Bool
}

/// Sichtbares Element des Renderers: Zeile, Falt-Knopf oder Git-spezifische
/// Dekoration (Dateikopf, Hunk-Kopf, ausgelassener Bereich, Hinweis).
enum DiffDisplayItem: Hashable, Identifiable {
    case row(DiffDisplayRow)
    case fold(id: String, count: Int, expanded: Bool)
    case fileHeader(id: String, title: String)
    case hunkHeader(id: String, text: String, accessibility: String)
    case gap(id: String, count: Int)
    case note(id: String, title: String, explanation: String)

    var id: String {
        switch self {
        case .row(let row): return row.id
        case .fold(let id, _, _): return id
        case .fileHeader(let id, _): return id
        case .hunkHeader(let id, _, _): return id
        case .gap(let id, _): return id
        case .note(let id, _, _): return id
        }
    }
}

/// Ein Eintrag der Differenzen-Liste unter dem Diff (BBEdit-Vorbild).
struct DiffListEntry: Hashable, Identifiable {
    /// Fortlaufender Index (= Position in der Liste).
    let id: Int
    /// Fertig formulierte Beschreibung („Zeilen 12–14 geändert" …).
    let label: String
    let kind: FileDiff.BlockKind
    /// Item-ID der ersten Zeile des Unterschieds (Scroll-Ziel).
    let scrollTargetID: String
    /// Ordinal-Bereich der zugehörigen Zeilen (Hervorhebung).
    let firstOrdinal: Int
    let lastOrdinal: Int
}

/// Meldet die Fensterpositionen der jeweils ersten Zeile jedes Unterschieds —
/// damit folgt die „Unterschied X von Y"-Anzeige dem Scrollen (gleiches
/// Muster wie die Hunk-Verfolgung des früheren Git-Renderers).
private struct DiffEntryOffsetsKey: PreferenceKey {
    static var defaultValue: [String: CGFloat] = [:]

    static func reduce(value: inout [String: CGFloat],
                       nextValue: () -> [String: CGFloat]) {
        value.merge(nextValue(), uniquingKeysWith: { _, newest in newest })
    }
}

struct DiffReviewFocus: Equatable, Sendable {
    let id: UUID
    let before: Bool
    let firstRow: String
    let ranges: [String: NSRange]
}

// MARK: - Gemeinsamer Renderer

struct DualPaneDiffView<Leading: View>: View {
    let items: [DiffDisplayItem]
    let entries: [DiffListEntry]
    @Binding var expandedFolds: Set<String>
    /// Gewählter Unterschied (Index in `entries`) — der Einbetter besitzt
    /// den Zustand (Selbsttest-Marker, Reconciliation bei Git-Reloads).
    @Binding var currentEntry: Int?
    /// Bricht zu langer Text in seiner Spalte um? Kommt aus der Soft-Wrap-
    /// Einstellung der Fußzeile. Aus heißt: echte Zeilen, am Spaltenrand
    /// abgeschnitten — die linke Seite darf nie in die rechte ragen.
    var softWrapEnabled: Bool = true
    var exportSnapshot: DiffExportSnapshot? = nil
    var reviewMode = false
    var reviewFocus: DiffReviewFocus? = nil
    var onReviewVisible: ((UUID, Bool) -> Void)? = nil
    /// Kopfzeilen-Inhalt links (Dateinamen bzw. Commit-Beschreibung).
    @ViewBuilder let leading: () -> Leading

    /// Teilungsverhältnis des Splitters, gemerkt über Tabs und Neustarts
    /// hinweg. `store:` ist Pflicht — ohne ihn läse ein Selbsttest die echten
    /// Einstellungen des Nutzers (siehe AppStorageIsolationTests).
    @AppStorage(DiffColumnLayout.splitRatioDefaultsKey,
                store: AppDefaults.store)
    private var savedSplitRatio: Double = Double(DiffColumnLayout.defaultRatio)
    @State private var reviewSplitRatio = Double(DiffColumnLayout.defaultRatio)
    private var splitRatio: Double { reviewMode ? reviewSplitRatio : savedSplitRatio }

    private func setSplitRatio(_ ratio: Double) {
        if reviewMode { reviewSplitRatio = ratio }
        else { savedSplitRatio = ratio }
    }


    /// Nach einer bewussten Auswahl (Klick/Taste) darf die Scroll-Verfolgung
    /// sie nicht sofort wieder überschreiben: Das Zentrieren des Ziels lässt
    /// den vorigen Eintrag „oben passieren", was die Verfolgung sonst als
    /// neuen aktuellen Eintrag deutete. Kurzes Zeitfenster statt Dauer-Flag —
    /// echtes Weiterscrollen von Hand übernimmt danach wieder.
    @State private var suppressFollowUntil: Date? = nil
    @StateObject private var textSelection = DiffTextSelection()

    /// Schnelle Zuordnung „Zeilen-ID → Eintrag-Index" für Scroll-Verfolgung.
    private var entryIndexByTargetID: [String: Int] {
        Dictionary(uniqueKeysWithValues: entries.map { ($0.scrollTargetID, $0.id) })
    }

    var body: some View {
        GeometryReader { available in
            ScrollViewReader { proxy in
                VStack(spacing: 0) {
                    toolbar(proxy: proxy)
                    Divider().opacity(0.6)
                    HStack(spacing: 0) {
                        GeometryReader { geometry in
                            // Die Spaltenbreiten stehen fest, bevor die Zeilen
                            // gebaut werden — beide Seiten und alle Zeilen nutzen
                            // dieselben Werte, sonst versetzte sich die Trennlinie.
                            let content = DiffColumnLayout.contentWidth(
                                availableWidth: geometry.size.width)
                            let leadingColumn = DiffColumnLayout.leadingWidth(
                                contentWidth: content, ratio: CGFloat(splitRatio))
                            let trailingColumn = DiffColumnLayout.trailingWidth(
                                contentWidth: content, ratio: CGFloat(splitRatio))
                            ScrollView([.vertical, .horizontal]) {
                                LazyVStack(alignment: .leading, spacing: 0) {
                                    ForEach(items) { item in
                                        itemView(item, leadingWidth: leadingColumn,
                                                 trailingWidth: trailingColumn,
                                                 contentWidth: content)
                                            .id(item.id)
                                    }
                                }
                                .frame(minWidth: content,
                                       minHeight: geometry.size.height,
                                       alignment: .topLeading)
                                // Der Griff liegt im gescrollten Inhalt, nicht
                                // über dem Sichtfenster: In einem schmalen Fenster
                                // ist die Fläche breiter als der Ausschnitt, und
                                // ein Griff am Sichtfenster stünde dann nicht mehr
                                // auf der Spaltengrenze.
                                .overlay(alignment: .topLeading) {
                                    splitter(contentWidth: content)
                                }
                            }
                            .coordinateSpace(name: "dualPaneDiffScroll")
                            .task(id: reviewFocus?.id) {
                                guard let focus = reviewFocus else { return }
                                await Task.yield()
                                guard !Task.isCancelled else { return }
                                proxy.scrollTo(focus.firstRow, anchor: .center)
                            }
                            .onPreferenceChange(DiffEntryOffsetsKey.self) { offsets in
                                if let until = suppressFollowUntil, Date() < until {
                                    return
                                }
                                let positions = offsets.mapValues(Double.init)
                                if let visible = GitDiffViewModel.currentHunkIndex(
                                    positions: positions,
                                    orderedIDs: entries.map(\.scrollTargetID)
                                ) {
                                    currentEntry = visible
                                }
                            }
                        }
                        .accessibilityLabel("Vergleich beider Dateien")

                        Divider().opacity(0.6)
                        overviewRuler(proxy: proxy)
                            .frame(width: 20)
                    }
                    .background(SelfTestMarker(id: "dualPaneDiffViewport"))
                    Divider().opacity(0.6)
                    // In eingebetteten Vorschauen darf die Liste den eigentlichen
                    // Vergleich nicht verdrängen; weitere Einträge bleiben scrollbar.
                    differencesList(proxy: proxy, height: min(132, max(24, available.size.height / 4)))
                }
            }
        }
        .onChange(of: items) {
            textSelection.update(items: items)
            // Nach einem Reload (Git-Refresh) darf die Auswahl nicht auf
            // einen nicht mehr existierenden Eintrag zeigen.
            if let current = currentEntry, current >= entries.count {
                currentEntry = entries.isEmpty ? nil : entries.count - 1
            }
        }
        .onAppear {
            textSelection.update(items: items)
            // Start beim ersten Unterschied — wie der frühere Git-Renderer
            // („Änderung 1 von N"); die Verfolgung übernimmt beim Scrollen.
            if currentEntry == nil, !entries.isEmpty { currentEntry = 0 }
        }
    }

    // MARK: Kopfzeile

    private func toolbar(proxy: ScrollViewProxy) -> some View {
        HStack(spacing: 8) {
            leading()
            Spacer()
            if let exportSnapshot {
                DiffExportButton(snapshot: exportSnapshot)
                    .frame(width: 26, height: 26)
            }
            Text(L10n.format("Unterschied %ld von %ld",
                             (currentEntry ?? 0) + 1, entries.count))
                .fastraFont(size: 10)
                .foregroundColor(Theme.textSecondary)
            Button { navigate(-1, proxy: proxy) } label: {
                Image(systemName: "chevron.up")
            }
            .buttonStyle(.borderless)
            .keyboardShortcut(.upArrow, modifiers: .option)
            .disabled(entries.isEmpty || currentEntry == 0)
            .help("Voriger Unterschied (⌥↑)")
            .accessibilityLabel("Voriger Unterschied")
            Button { navigate(1, proxy: proxy) } label: {
                Image(systemName: "chevron.down")
            }
            .buttonStyle(.borderless)
            .keyboardShortcut(.downArrow, modifiers: .option)
            .disabled(entries.isEmpty || currentEntry == entries.count - 1)
            .help("Nächster Unterschied (⌥↓)")
            .accessibilityLabel("Nächster Unterschied")
            // Die alten Git-Diff-Shortcuts ⌥⌘[/⌥⌘] bleiben als stille
            // Zweitbelegung erhalten (eingeübte Hände brechen nicht).
            Button { navigate(-1, proxy: proxy) } label: { EmptyView() }
                .buttonStyle(.plain)
                .keyboardShortcut("[", modifiers: [.command, .option])
                .frame(width: 0, height: 0)
                .accessibilityHidden(true)
            Button { navigate(1, proxy: proxy) } label: { EmptyView() }
                .buttonStyle(.plain)
                .keyboardShortcut("]", modifiers: [.command, .option])
                .frame(width: 0, height: 0)
                .accessibilityHidden(true)
        }
        .padding(.horizontal, 12)
        .frame(height: 34)
        // Fenster-Selbsttests beobachten hier echt gerenderten Zustand:
        // Anzahl der Unterschiede + aktuelle Auswahl.
        .background(SelfTestMarker(
            id: "diffState-b\(entries.count)-c\(currentEntry ?? -1)"
        ).frame(width: 0, height: 0))
    }

    /// Springt relativ zum aktuellen Unterschied (⌥↑/⌥↓, ⌥⌘[/⌥⌘]).
    private func navigate(_ direction: Int, proxy: ScrollViewProxy) {
        guard !entries.isEmpty else { return }
        let next = max(0, min(entries.count - 1, (currentEntry ?? -1) + direction))
        select(entryIndex: next, proxy: proxy)
    }

    /// Wählt einen Unterschied und scrollt beide Spalten dorthin (eine
    /// LazyVStack → ein Scroll genügt für beide Seiten).
    private func select(entryIndex: Int, proxy: ScrollViewProxy) {
        guard entries.indices.contains(entryIndex) else { return }
        currentEntry = entryIndex
        suppressFollowUntil = Date().addingTimeInterval(0.35)
        withAnimation(.easeOut(duration: 0.16)) {
            proxy.scrollTo(entries[entryIndex].scrollTargetID, anchor: .center)
        }
    }

    // MARK: Differenzen-Liste (unten, BBEdit-Vorbild)

    private func differencesList(proxy: ScrollViewProxy, height: CGFloat) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack {
                Text(L10n.format("Unterschiede: %ld", entries.count))
                    .fastraFont(size: 10)
                    .foregroundColor(Theme.textSecondary)
                Spacer()
            }
            .padding(.horizontal, 12)
            .frame(height: 22)
            .background(Theme.surfaceBase)
            Divider().opacity(0.4)
            ScrollViewReader { listProxy in
                ScrollView(.vertical) {
                    LazyVStack(alignment: .leading, spacing: 0) {
                        ForEach(entries) { entry in
                            entryRow(entry, proxy: proxy)
                                .id("entry-\(entry.id)")
                        }
                    }
                }
                .onChange(of: currentEntry) { _, newValue in
                    // Tastatur-Navigation hält den gewählten Eintrag sichtbar.
                    if let newValue {
                        listProxy.scrollTo("entry-\(newValue)", anchor: nil)
                    }
                }
            }
            .frame(height: height)
        }
        .accessibilityLabel("Liste der Unterschiede")
    }

    private func entryRow(_ entry: DiffListEntry, proxy: ScrollViewProxy) -> some View {
        let selected = currentEntry == entry.id
        return Button {
            select(entryIndex: entry.id, proxy: proxy)
        } label: {
            HStack(spacing: 8) {
                Image(systemName: entryIcon(entry.kind))
                    .fastraFont(size: 10)
                    .foregroundColor(entryColor(entry.kind))
                    .frame(width: 14)
                Text(entry.label)
                    .fastraFont(.small)
                    .foregroundColor(selected ? Theme.textPrimary : Theme.textSecondary)
                    .lineLimit(1)
                    .truncationMode(.middle)
                Spacer()
            }
            .padding(.horizontal, 12)
            .frame(height: 24)
            .background(selected ? Theme.accent.opacity(0.18) : .clear)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(entry.label)
        .accessibilityAddTraits(selected ? .isSelected : [])
        // Selbsttest-Anker: reale Fensterposition der Zeile für einen
        // synthetischen Klick (der 0×0-Marker sitzt in der Zeilenmitte).
        .background(SelfTestMarker(id: "diffListRow-\(entry.id)")
            .frame(width: 0, height: 0))
    }

    private func entryIcon(_ kind: FileDiff.BlockKind) -> String {
        switch kind {
        case .changed: return "pencil"
        case .onlyLeft: return "minus.circle"
        case .onlyRight: return "plus.circle"
        }
    }

    private func entryColor(_ kind: FileDiff.BlockKind) -> Color {
        switch kind {
        case .changed: return Theme.gitModified
        case .onlyLeft: return Theme.diffRemovedFG
        case .onlyRight: return Theme.diffAddedFG
        }
    }

    // MARK: Elemente

    private func itemView(_ item: DiffDisplayItem,
                          leadingWidth: CGFloat,
                          trailingWidth: CGFloat,
                          contentWidth: CGFloat) -> some View {
        // Dekorationszeilen (Dateikopf, Hunk, Lücke, Hinweis) spannen sich über
        // beide Spalten samt Trenner, damit ihr Hintergrund nicht mitten in der
        // Diff-Fläche endet.
        let rowWidth = contentWidth
        return Group {
            switch item {
            case .row(let row):
                alignedRow(row, leadingWidth: leadingWidth,
                           trailingWidth: trailingWidth,
                           contentWidth: contentWidth)
            case .fold(let id, let count, let expanded):
                Button {
                    if expanded { expandedFolds.remove(id) }
                    else { expandedFolds.insert(id) }
                } label: {
                    HStack(spacing: 6) {
                        Image(systemName: expanded ? "chevron.up" : "ellipsis")
                        Text(expanded
                             ? L10n.format("%ld unveränderte Zeilen wieder einklappen", count)
                             : L10n.format("%ld unveränderte Zeilen einblenden", count))
                        Spacer()
                    }
                    .fastraFont(size: 10)
                    .foregroundColor(Theme.textSecondary)
                    .padding(.horizontal, 10)
                    .frame(minWidth: rowWidth, minHeight: 23, alignment: .leading)
                    .background(Theme.surfaceSand.opacity(0.22))
                }
                .buttonStyle(.plain)
                .accessibilityValue(expanded
                                    ? L10n.string("ausgeklappt")
                                    : L10n.string("eingeklappt"))
            case .fileHeader(_, let title):
                HStack(spacing: 8) {
                    Image(systemName: "doc.text")
                    Text(title)
                        .lineLimit(1)
                        .truncationMode(.middle)
                    Spacer()
                }
                .fastraFont(.small)
                .foregroundColor(Theme.textPrimary)
                .padding(.horizontal, 10)
                .frame(minWidth: rowWidth, minHeight: 30, alignment: .leading)
                .background(Theme.surfaceBase)
                .accessibilityElement(children: .combine)
            case .hunkHeader(_, let text, let accessibility):
                HStack {
                    Text(text)
                        .fastraFont(.monoSmall)
                        .foregroundColor(Theme.tokenCharClass)
                        .textSelection(.enabled)
                    Spacer()
                }
                .padding(.horizontal, 10)
                .frame(minWidth: rowWidth, minHeight: 24, alignment: .leading)
                .background(Theme.surfaceSand.opacity(0.38))
                .accessibilityLabel(accessibility)
            case .gap(_, let count):
                HStack(spacing: 6) {
                    Image(systemName: "ellipsis")
                    Text(L10n.format("%ld weitere unveränderte Zeilen (nicht geladen)", count))
                    Spacer()
                }
                .fastraFont(size: 10)
                .foregroundColor(Theme.textSecondary)
                .padding(.horizontal, 10)
                .frame(minWidth: rowWidth, minHeight: 23, alignment: .leading)
                .background(Theme.surfaceSand.opacity(0.16))
                .help("Git hat diesen unveränderten Bereich außerhalb des kontrollierten Kontexts ausgelassen.")
                .accessibilityElement(children: .combine)
            case .note(_, let title, let explanation):
                HStack(alignment: .top, spacing: 8) {
                    Image(systemName: "doc.badge.ellipsis")
                        .foregroundColor(Theme.textSecondary)
                    VStack(alignment: .leading, spacing: 3) {
                        Text(title)
                            .foregroundColor(Theme.textPrimary)
                        Text(explanation)
                            .foregroundColor(Theme.textSecondary)
                            .textSelection(.enabled)
                    }
                    Spacer()
                }
                .fastraFont(.small)
                .padding(10)
                .frame(minWidth: rowWidth, alignment: .leading)
                .background(Theme.surfaceSand.opacity(0.22))
                .accessibilityElement(children: .combine)
            }
        }
    }

    // MARK: Splitter

    /// Ziehbarer Trenner zwischen beiden Spalten. Er verschiebt nur das
    /// Teilungsverhältnis; die Zeilen rechnen im nächsten Layout mit den
    /// neuen Breiten. Als AppKit-View statt SwiftUI-`DragGesture`: Eine
    /// SwiftUI-Geste in einer ScrollView konkurriert mit deren eigener
    /// Zieherkennung und reagiert im Fenster-Selbsttest nicht verlässlich
    /// auf zugestellte Maus-Ereignisse (gleiche Lehre wie bei den
    /// Änderungen-Zeilen, die deshalb Buttons sind).
    private func splitter(contentWidth: CGFloat) -> some View {
        DiffSplitterHandle(contentWidth: contentWidth,
                           ratio: splitRatio) { newRatio in
            setSplitRatio(newRatio)
        }
        .frame(width: DiffColumnLayout.splitterHitWidth)
        .frame(maxHeight: .infinity)
        .offset(x: DiffColumnLayout.splitterCenterX(contentWidth: contentWidth,
                                                    ratio: CGFloat(splitRatio))
                    - DiffColumnLayout.splitterHitWidth / 2)
        .help("Trenner ziehen: verteilt die Breite zwischen linker und rechter Seite. Doppelklick stellt die Werksteilung wieder her.")
        .accessibilityLabel("Breite der Vergleichsspalten")
        // Vorgelesen wird die sichtbare Teilung, nicht der gespeicherte
        // Rohwert: Ein Zug bis an den Anschlag merkt sich 0 beziehungsweise 1,
        // stehen bleiben aber 96 pt. „Linke Seite 0 Prozent" wäre schlicht
        // falsch, und die 5-%-Schritte unten wirkten im geklemmten Bereich
        // scheinbar gar nicht.
        .accessibilityValue(L10n.format(
            "Linke Seite %ld Prozent",
            DiffColumnLayout.visibleLeadingPercent(contentWidth: contentWidth,
                                                   ratio: CGFloat(splitRatio))))
        .accessibilityAdjustableAction { direction in
            // VoiceOver-Bedienung: Der Trenner ist sonst nur mit der Maus
            // erreichbar. Der Schritt geht vom sichtbaren Stand aus — vom
            // gespeicherten Rohwert aus verpufften die ersten Betätigungen im
            // geklemmten Bereich.
            let step: CGFloat = 0.05
            func adjusted(_ delta: CGFloat) -> Double {
                Double(DiffColumnLayout.adjustedRatio(contentWidth: contentWidth,
                                                      ratio: CGFloat(splitRatio),
                                                      by: delta))
            }
            switch direction {
            case .increment: setSplitRatio(adjusted(step))
            case .decrement: setSplitRatio(adjusted(-step))
            @unknown default: break
            }
        }
    }

    // MARK: Zeilen

    /// Gehört die Zeile zum gewählten Unterschied? (Hervorhebung)
    private func isInCurrentEntry(_ row: DiffDisplayRow) -> Bool {
        guard let currentEntry, entries.indices.contains(currentEntry) else {
            return false
        }
        let entry = entries[currentEntry]
        return row.ordinal >= entry.firstOrdinal && row.ordinal <= entry.lastOrdinal
    }

    private func alignedRow(_ row: DiffDisplayRow,
                            leadingWidth: CGFloat,
                            trailingWidth: CGFloat,
                            contentWidth: CGFloat) -> some View {
        let tallRow = row.beforeMissingFinalNewline || row.afterMissingFinalNewline
            || row.intralineWasLimited
        // `.top`: Bricht eine Seite über mehrere Zeilen um, bleiben beide
        // Zeilennummern oben auf derselben Höhe stehen.
        return HStack(alignment: .top, spacing: 0) {
            cell(number: row.beforeNumber, text: row.before,
                 highlight: row.beforeHighlight, before: true, kind: row.kind,
                 missingFinalNewline: row.beforeMissingFinalNewline,
                 width: leadingWidth, rowID: row.id)
            Divider().opacity(0.5)
            cell(number: row.afterNumber, text: row.after,
                 highlight: row.afterHighlight, before: false, kind: row.kind,
                 missingFinalNewline: row.afterMissingFinalNewline,
                 width: trailingWidth, rowID: row.id)
        }
        .frame(minWidth: contentWidth, maxWidth: contentWidth,
               minHeight: tallRow ? 38 : 22, alignment: .leading)
        .overlay(alignment: .bottom) {
            if row.intralineWasLimited {
                Text("Intra-Zeilen-Markierung wegen Zeilenlänge ausgelassen.")
                    .fastraFont(size: 9)
                    .foregroundColor(Theme.textSecondary)
            }
        }
        .overlay(alignment: .leading) {
            if isInCurrentEntry(row) {
                // Dezente Markierung des gewählten Unterschieds.
                Rectangle()
                    .fill(Theme.accentReadable)
                    .frame(width: 2)
            }
        }
        .background {
            // Nur die jeweils erste Zeile eines Unterschieds meldet ihre
            // Position — die Anzeige „Unterschied X von Y" folgt dem Scrollen.
            if let entryIndex = entryIndexByTargetID[row.id] {
                GeometryReader { geometry in
                    Color.clear.preference(
                        key: DiffEntryOffsetsKey.self,
                        value: [entries[entryIndex].scrollTargetID:
                                    geometry.frame(in: .named("dualPaneDiffScroll")).minY]
                    )
                }
            }
        }
        .contentShape(Rectangle())
        .onTapGesture {
            // Klick auf eine veränderte Zeile wählt ihren Unterschied.
            if let index = entries.firstIndex(where: {
                row.ordinal >= $0.firstOrdinal && row.ordinal <= $0.lastOrdinal
            }) {
                currentEntry = index
            }
        }
        .accessibilityElement(children: .contain)
    }

    private func cell(number: Int?, text: String?, highlight: Range<Int>?,
                      before: Bool, kind: FileDiff.RowKind,
                      missingFinalNewline: Bool, width: CGFloat,
                      rowID: String) -> some View {
        let mark = reviewFocus.flatMap { $0.before == before ? $0.ranges[rowID] : nil }
        let reveal: DiffSelectableText.ReviewReveal? = {
            guard let focus = reviewFocus, focus.firstRow == rowID, let mark, let onReviewVisible else { return nil }
            return .init(id: focus.id, range: mark, completion: onReviewVisible)
        }()
        return VStack(alignment: .leading, spacing: 1) {
            HStack(alignment: .top, spacing: DiffColumnLayout.numberSpacing) {
                Text(number.map(String.init) ?? "")
                    .fastraFont(size: 9, design: .monospaced)
                    .foregroundColor(Theme.textSecondary)
                    .frame(width: DiffColumnLayout.numberWidth, alignment: .trailing)
                    .accessibilityHidden(true)
                DiffSelectableText(text: text ?? "", highlight: highlight, reviewHighlight: mark, reviewReveal: reveal,
                                   color: textColor(before: before, kind: kind,
                                                    sideEmpty: text == nil),
                                   highlightColor: before ? Theme.diffRemovedFG : Theme.diffAddedFG,
                                   before: before, rowID: rowID, wraps: softWrapEnabled,
                                   selection: textSelection)
                    .frame(maxWidth: .infinity, alignment: .leading)
                Spacer(minLength: DiffColumnLayout.trailingGap)
            }
            if missingFinalNewline {
                Text("Kein Zeilenumbruch am Dateiende")
                    .fastraFont(size: 9)
                    .foregroundColor(Theme.textSecondary)
                    .padding(.leading, DiffColumnLayout.numberWidth)
            }
        }
        .padding(.horizontal, DiffColumnLayout.cellPadding)
        // `maxHeight: .infinity` dehnt die Zelle auf die Höhe der ganzen Zeile.
        // Ohne das endete der Hintergrund der kürzeren Seite mitten in einer
        // Zeile, deren andere Seite über mehrere Zeilen umbricht.
        .frame(minWidth: width, maxWidth: width, minHeight: 22,
               maxHeight: .infinity, alignment: .topLeading)
        // Schneidet ab, was ohne Soft Wrap über die Spalte hinausragt. Mit
        // Soft Wrap gibt es nichts abzuschneiden; der Schnitt bleibt trotzdem
        // stehen, weil er dann nur die Zellgrenze nachzieht.
        .clipped()
        .background(cellBackground(before: before, kind: kind))
        .overlay(alignment: .leading) {
            if mark != nil {
                Rectangle().fill(Theme.accentReadable).frame(width: 3)
                    .accessibilityHidden(true)
            }
        }
        .background {
            // Anker für den `diffwide`-Selbsttest: Er messt an diesen Frames,
            // ob die Spalten gleich breit bleiben und langer Text in seiner
            // Spalte umbricht, statt über die Grenze zu laufen.
            SelfTestMarker(id: "diffCell-\(before ? "before" : "after")-\(rowID)")
        }
        .accessibilityLabel(L10n.format("%@ Zeile %@: %@",
                                       before ? L10n.string("Vorher") : L10n.string("Nachher"),
                                       number.map(String.init) ?? L10n.string("leer"), text ?? ""))
    }

    private func textColor(before: Bool, kind: FileDiff.RowKind,
                           sideEmpty: Bool) -> Color {
        guard !sideEmpty else { return Theme.textSecondary }
        switch kind {
        case .unchanged: return Theme.textSecondary
        case .added: return before ? Theme.textSecondary : Theme.diffAddedFG
        case .removed: return before ? Theme.diffRemovedFG : Theme.textSecondary
        case .changed: return before ? Theme.diffRemovedFG : Theme.diffAddedFG
        }
    }

    private func cellBackground(before: Bool, kind: FileDiff.RowKind) -> Color {
        switch kind {
        case .unchanged: return .clear
        case .added:
            return before ? Theme.surfaceSand.opacity(0.15) : Theme.diffAddedBG.opacity(0.7)
        case .removed:
            return before ? Theme.diffRemovedBG.opacity(0.7) : Theme.surfaceSand.opacity(0.15)
        case .changed:
            return before ? Theme.diffRemovedBG.opacity(0.7) : Theme.diffAddedBG.opacity(0.7)
        }
    }

    // MARK: Übersichts-Leiste rechts

    private func overviewRuler(proxy: ScrollViewProxy) -> some View {
        GeometryReader { geometry in
            let positions = GitDiffViewModel.rulerPositions(hunkCount: entries.count)
            let markerIndices = GitDiffViewModel.rulerMarkerIndices(
                hunkCount: entries.count, currentHunk: currentEntry
            )
            ZStack(alignment: .top) {
                Theme.surfaceBase
                ForEach(markerIndices, id: \.self) { index in
                    Button {
                        select(entryIndex: index, proxy: proxy)
                    } label: {
                        RoundedRectangle(cornerRadius: 1)
                            .fill(index == currentEntry
                                  ? Theme.accentReadable : Theme.gitModified)
                            .frame(width: index == currentEntry ? 12 : 8, height: 5)
                    }
                    .buttonStyle(.plain)
                    .position(x: geometry.size.width / 2,
                              y: max(4, min(geometry.size.height - 4,
                                            CGFloat(positions[index]) * geometry.size.height)))
                    .help(L10n.format("Zu Unterschied %ld springen", index + 1))
                    .accessibilityLabel(L10n.format("Unterschied %ld von %ld",
                                                    index + 1, entries.count))
                }
            }
        }
        .help("Übersicht der Unterschiede; die hervorgehobene Markierung ist der aktuelle.")
        .accessibilityLabel("Übersicht der Unterschiede")
    }
}


// MARK: - Splitter-Griff (AppKit)

/// Der eigentliche Greifbereich des Splitters. AppKit statt SwiftUI, weil
/// diese View drei Dinge braucht, die eine SwiftUI-Geste hier nicht
/// verlässlich liefert: den Größenänderungs-Zeiger über `resetCursorRects`,
/// eine Zieherkennung, die nicht mit der umgebenden ScrollView um dasselbe
/// Ereignis streitet, und Erreichbarkeit für synthetische Maus-Ereignisse im
/// Fenster-Selbsttest.
private struct DiffSplitterHandle: NSViewRepresentable {
    let contentWidth: CGFloat
    let ratio: Double
    let onRatioChange: (Double) -> Void

    func makeNSView(context: Context) -> HandleView {
        let view = HandleView()
        view.setAccessibilityIdentifier("diffSplitter")
        view.apply(contentWidth: contentWidth, ratio: ratio,
                   onRatioChange: onRatioChange)
        return view
    }

    func updateNSView(_ nsView: HandleView, context: Context) {
        nsView.apply(contentWidth: contentWidth, ratio: ratio,
                     onRatioChange: onRatioChange)
    }

    final class HandleView: NSView {
        private var contentWidth: CGFloat = 0
        private var ratio: Double = Double(DiffColumnLayout.defaultRatio)
        private var onRatioChange: (Double) -> Void = { _ in }
        /// Zustand beim Anfassen. Der Zug rechnet gegen diese Werte, nicht
        /// gegen die laufend aktualisierten — sonst summierte sich die
        /// Verschiebung mit jedem Ereignis auf.
        private var dragStartRatio: Double?
        private var dragStartX: CGFloat = 0
        private var dragStartContentWidth: CGFloat = 0
        private var hovering = false
        private var tracking: NSTrackingArea?

        func apply(contentWidth: CGFloat, ratio: Double,
                   onRatioChange: @escaping (Double) -> Void) {
            self.contentWidth = contentWidth
            self.ratio = ratio
            self.onRatioChange = onRatioChange
        }

        /// Dokumentfenster setzen `isMovableByWindowBackground`. Ohne diese
        /// Zusage deutete AppKit einen Klick auf den Trenner als Griff an den
        /// Fensterhintergrund und verschöbe das ganze Fenster, statt die
        /// Spalten zu verteilen — dieselbe Begründung wie bei
        /// `SplitterDragView` in `ResizableDivider.swift`.
        override var mouseDownCanMoveWindow: Bool { false }

        override func resetCursorRects() {
            addCursorRect(bounds, cursor: .resizeLeftRight)
        }

        /// Der Trenner nimmt den ersten Klick auch in einem inaktiven Fenster an,
        /// damit sich die Spaltenbreite direkt ziehen lässt. Andernfalls würde der
        /// Klick nur das Fenster aktivieren.
        override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

        override func updateTrackingAreas() {
            super.updateTrackingAreas()
            if let tracking { removeTrackingArea(tracking) }
            let area = NSTrackingArea(
                rect: bounds,
                options: [.mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect],
                owner: self
            )
            addTrackingArea(area)
            tracking = area
        }

        override func mouseEntered(with event: NSEvent) {
            hovering = true
            needsDisplay = true
        }

        override func mouseExited(with event: NSEvent) {
            hovering = false
            needsDisplay = true
        }

        override func mouseDown(with event: NSEvent) {
            // Doppelklick stellt die Werksteilung wieder her. Ohne diesen
            // Rückweg träfe man die exakte Hälfte nach dem ersten Zug nur noch
            // zufällig — und zwar dauerhaft, weil die Teilung für alle
            // Vergleiche gemerkt wird. `clickCount` ist hier gültig: Das ist
            // ein echtes Maus-Ereignis, nicht `NSApp.currentEvent`.
            if event.clickCount >= 2 {
                dragStartRatio = nil
                needsDisplay = true
                onRatioChange(Double(DiffColumnLayout.defaultRatio))
                return
            }
            dragStartRatio = ratio
            dragStartX = screenX(for: event)
            dragStartContentWidth = contentWidth
            needsDisplay = true
        }

        override func mouseDragged(with event: NSEvent) {
            guard let dragStartRatio else { return }
            // Bildschirmkoordinaten, nicht Fensterkoordinaten: Zöge AppKit das
            // Fenster mit, bliebe die fensterrelative Position konstant und der
            // Unterschied wäre immer 0 (erprobt in `SplitterDragView`).
            let delta = screenX(for: event) - dragStartX
            let startWidth = DiffColumnLayout.leadingWidth(
                contentWidth: dragStartContentWidth,
                ratio: CGFloat(dragStartRatio)
            )
            let updated = DiffColumnLayout.ratio(
                forLeadingWidth: startWidth + delta,
                contentWidth: dragStartContentWidth
            )
            onRatioChange(Double(updated))
        }

        override func mouseUp(with event: NSEvent) {
            dragStartRatio = nil
            needsDisplay = true
        }

        /// Fällt auf Fensterkoordinaten zurück, solange die View noch in
        /// keinem Fenster hängt — dann gibt es nichts zu verschieben.
        private func screenX(for event: NSEvent) -> CGFloat {
            window?.convertPoint(toScreen: event.locationInWindow).x
                ?? event.locationInWindow.x
        }

        override func draw(_ dirtyRect: NSRect) {
            // Unauffällig, solange niemand hinzeigt: Die Trennlinie zeichnen
            // die Zeilen selbst. Beim Zeigen und Ziehen zeigt ein kräftiger
            // Strich, wo der Trenner gerade steht.
            guard hovering || dragStartRatio != nil else { return }
            let line = NSRect(x: (bounds.width - 2) / 2, y: 0,
                              width: 2, height: bounds.height)
            NSColor.controlAccentColor.withAlphaComponent(0.75).setFill()
            line.fill()
        }
    }
}
