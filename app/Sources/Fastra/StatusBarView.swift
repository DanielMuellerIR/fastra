import CodeEditTextView
import SwiftUI

/// Footer / Status Bar (BBEdit-Style). Phase 2: Encoding, Line-Ending und File-Type
/// kommen reaktiv aus dem aktiven `EditorTab`, nicht mehr hartkodiert.
struct StatusBarView: View {
    @EnvironmentObject var workspace: Workspace

    /// Aktiv-Status des Fensters, in dem der Footer steckt (Hauptfenster).
    /// `.key`   = Hauptfenster ist vorn und fokussiert.
    /// `.active`/`.inactive` = Suchmaske oder andere App ist vorn.
    /// Wir dimmen den Footer-Text dann (BBEdit-Verhalten), statt Inhalte
    /// auszublenden — der Editor behält ja seine Cursor-Position.
    @Environment(\.controlActiveState) private var activeState

    private var isFrontmost: Bool { activeState == .key }

    var body: some View {
        HStack(spacing: 14) {
            // Nur die Dateiangaben scrollen. Die Umschalter bleiben rechts
            // erreichbar, ohne den ganzen Fensterinhalt breiter zu drücken.
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 14) {
                    encodingMenu
                        .background(SelfTestMarker(id: "encodingMenu"))
                    languageMenu
                        .background(SelfTestMarker(id: "languageMenu"))
                    formatDocumentButton
                    if !workspace.activeMarkdownIsVisual { softWrapControl }
                    Text(workspace.activeMarkdownIsVisual ? L10n.string("WYSIWYG") : cursorPosition)
                        .fastraFont(.small)
                        .foregroundColor(Theme.textSecondary)
                        .lineLimit(1)
                        .help(Text(verbatim: workspace.activeMarkdownIsVisual ? "WYSIWYG" : cursorPosition))
                    lineEndingMenu
                        .background(SelfTestMarker(id: "lineEndingMenu"))
                    Text(workspace.documentStatsText)
                        .fastraFont(size: 11, design: .monospaced)
                        .foregroundColor(Theme.textSecondary)
                        .lineLimit(1)
                        .help(Text(verbatim: workspace.documentStatsText + "\n"
                                   + (workspace.statsIsSelection
                                      ? L10n.string("Zeichen / Wörter / Zeilen (Selektion)")
                                      : L10n.string("Zeichen / Wörter / Zeilen (ganze Datei)"))))
                    if workspace.statsIsSelection {
                        Text("Sel")
                            .fastraFont(size: 9, weight: .semibold)
                            .foregroundColor(Theme.textSecondary)
                            .padding(.horizontal, 4)
                            .padding(.vertical, 1)
                            .background(Theme.surfaceSand)
                            .clipShape(RoundedRectangle(cornerRadius: 3))
                            .help("Statistik bezieht sich auf die Selektion")
                    }
                }
            }
            .frame(minWidth: 0, maxWidth: .infinity, alignment: .leading)
            HStack(spacing: 12) {
                // Ansichts-Umschalter (Text/Vorschau/Hex) — seit der aktuellen
                // Sprachauswahl hier statt in einer eigenen Zeile über dem
                // Editor. Weiterhin nur sichtbar, wenn die Datei mehr als eine
                // Ansicht bietet; Menüpunkte und Shortcuts unverändert.
                if workspace.availableViewModes.count > 1 {
                    viewModePicker
                }
                if workspace.activeTabIsMarkdown {
                    Button {
                        workspace.toggleMarkdownEditingMode()
                    } label: {
                        Image(systemName: workspace.activeMarkdownIsVisual ? "chevron.left.forwardslash.chevron.right" : "pencil.and.outline")
                    }
                    .buttonStyle(.plain)
                    .help(workspace.activeMarkdownIsVisual
                          ? "Markdown-Quelltext bearbeiten (⌃⇧⌘M)"
                          : "Markdown im WYSIWYG-Modus bearbeiten (⌃⇧⌘M)")
                    .keyboardShortcut("m", modifiers: [.command, .shift, .control])
                    .disabled(workspace.activeTab.map { !workspace.textEditingIsAllowed(for: $0) } ?? true)
                    .accessibilityIdentifier("markdownEditingModeButton")
                    .background(SelfTestMarker(id: "markdownEditingModeButton").frame(width: 0, height: 0))
                }
                if FooterLogic.shouldShowSearchSummary(isWelcomeScreen: workspace.isWelcomeScreen,
                                                       findPattern: workspace.findPattern) {
                    HStack(spacing: 4) {
                        // accentReadable statt accent: 7 px Indikator-Kreis
                        // auf hellem Hintergrund braucht ~4:1 Kontrast;
                        // Goldgelb lieferte dort nur ~1,4:1.
                        Circle().fill(Theme.accentReadable).frame(width: 7, height: 7)
                        Text(footerSummary.text)
                            .fastraFont(.small)
                            .foregroundColor(Theme.textSecondary)
                    }
                }
                Text("⌘F  Suchen")
                    .fastraFont(size: 11, design: .monospaced)
                    .foregroundColor(Theme.textSecondary.opacity(0.7))
                // Scope-Label (Datei / Ordner) aus den echten Workspace-Daten.
                if FooterLogic.shouldShowSearchSummary(isWelcomeScreen: workspace.isWelcomeScreen,
                                                       findPattern: workspace.findPattern) {
                    Text(footerSummary.label)
                        .fastraFont(.small)
                        .foregroundColor(Theme.textSecondary)
                }
            }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 4)
        .background(Theme.surfaceSand.opacity(0.5))
        // Marker für den Fenster-Selbsttest `footerfit`: Er misst an dieser
        // View, ob die Fußzeile vollständig im Fenster liegt. Bewusst ohne
        // Nullgröße — der Marker soll die echte Fußzeilenfläche abbilden.
        .background(SelfTestMarker(id: "footerBar"))
        // Gesamten Footer-Text dimmen, wenn das Hauptfenster nicht vorn ist.
        .opacity(isFrontmost ? 1.0 : 0.45)
    }

    /// Kompakter Ansichts-Umschalter in der Fußzeile. Schreibt die Wahl in
    /// den aktiven Tab — die manuelle Wahl bleibt für dessen Lebensdauer
    /// erhalten (Logik unverändert aus der früheren `viewModeBar`).
    private var viewModePicker: some View {
        Picker("Ansicht", selection: Binding(
            get: { workspace.activeViewMode },
            set: { workspace.setViewMode($0) }
        )) {
            ForEach(workspace.availableViewModes, id: \.self) { mode in
                Text(verbatim: mode.title).tag(mode)
            }
        }
        .pickerStyle(.segmented)
        .labelsHidden()
        .fixedSize()
        .controlSize(.small)
        .help("Ansicht dieser Datei umschalten (Text / Vorschau / Hex)")
        .accessibilityIdentifier("viewModePicker")
        // Marker für den Fenster-Selbsttest `sidebarheader`: existiert nur,
        // solange der Umschalter wirklich in der Fußzeile layoutet wird.
        .background(SelfTestMarker(id: "viewModePickerMarker").frame(width: 0, height: 0))
    }

    /// Zeile/Spalte des primären Cursors, kompakt beschriftet („Z"/„Sp").
    /// Platzhalter „—", solange noch kein Cursor gemeldet wurde. Werte
    /// sind 1-indexed.
    private var cursorPosition: String {
        let line = workspace.cursorLine.map(String.init) ?? "—"
        let col  = workspace.cursorColumn.map(String.init) ?? "—"
        return L10n.format("Z %@ · Sp %@", line, col)
    }

    private var encoding: String {
        workspace.activeTab?.encoding.displayName ?? "UTF-8"
    }

    private var lineEnding: String {
        workspace.activeTab?.lineEnding.rawValue ?? "LF"
    }

    /// Encoding-Chip als Menü: „Neu öffnen mit Encoding" (K6). Lädt den
    /// aktiven Tab mit dem gewählten Encoding neu von der Platte — nur für
    /// gespeicherte Dateien sinnvoll.
    private var encodingMenu: some View {
        Menu {
            if workspace.activeTab?.url == nil {
                Button("Datei erst speichern…") { }.disabled(true)
            } else {
                Section("Neu öffnen mit Encoding") {
                    ForEach(Workspace.reopenEncodings, id: \.self) { enc in
                        Button(enc.displayName) { workspace.reopenActiveTab(withEncoding: enc) }
                    }
                }
            }
        } label: {
            Text(encoding)
                .fastraFont(size: 11, weight: .medium)
                .foregroundColor(Theme.textSecondary)
        }
        .menuStyle(.borderlessButton)
        .menuIndicator(.hidden)
        .disabled(workspace.activeTab?.hexEditSession.isSaving == true
                  || workspace.fileMutationIsInFlight(for: workspace.activeTab?.url))
        .fixedSize()
        .help("Encoding — neu öffnen mit anderem Encoding")
    }

    /// Zeilenenden-Chip als Menü (K7): wählt die Zeilenende-Konvention des
    /// aktiven Tabs. Wirkt beim Speichern (`Workspace.write` konvertiert).
    private var lineEndingMenu: some View {
        Menu {
            ForEach(LineEnding.allCases) { le in
                Button {
                    workspace.setActiveLineEnding(le)
                } label: {
                    // Häkchen am aktuell gewählten Zeilenende.
                    if workspace.activeTab?.lineEnding == le {
                        Label(L10n.string(le.menuLabel), systemImage: "checkmark")
                    } else {
                        Text(verbatim: L10n.string(le.menuLabel))
                    }
                }
            }
        } label: {
            Text(lineEnding)
                .fastraFont(size: 11, weight: .semibold, design: .monospaced)
                .foregroundColor(Theme.textSecondary)
        }
        .menuStyle(.borderlessButton)
        .menuIndicator(.hidden)
        .fixedSize()
        .disabled(!workspace.canChangeActiveLineEnding)
        .help("Zeilenenden — Änderung wirkt beim Speichern")
    }

    /// Berechnet Text und Label für den rechten Footer-Bereich aus den
    /// aktuellen Workspace-Suchdaten. Delegiert an `FooterLogic.searchSummary`,
    /// damit die Logik isoliert unit-testbar bleibt.
    private var footerSummary: FooterLogic.SearchSummary {
        FooterLogic.searchSummary(
            scope: workspace.scope,
            // Echte Gesamtzahl (kann > materialisierte Liste sein, wenn der
            // Cap griff) — konsistent mit dem Trefferzähler in der Suchmaske.
            bufferCount: workspace.bufferTotalMatches,
            // Geöffnet-Scope füttert dieselben Multi-Quellen-Parameter
            // (FooterLogic zeigt „N Treffer · M Dateien" für beide).
            folderTotal: workspace.scope == .open
                ? workspace.openTotalMatches : workspace.folderTotalMatches,
            folderFiles: workspace.scope == .open
                ? workspace.openResults.count : workspace.folderResults.count
        )
    }

    /// Beschriftung des Sprach-Chips aus derselben effektiven Formatidentität,
    /// die auch Grammatik und Soft-Wrap-Profil steuert.
    private var fileType: String {
        workspace.activeDocumentFormat.displayName
    }

    /// Ist dieser Menü-Eintrag die aktuelle manuelle Wahl des aktiven Tabs?
    private func isSelectedEntry(_ entry: LanguageMenuSupport.Entry) -> Bool {
        guard let tab = workspace.activeTab else { return false }
        switch entry {
        case .grammar(let language):
            return tab.languageOverride == language && tab.customLanguageOverrideID == nil
        case .custom(let language):
            return tab.customLanguageOverrideID == language.id
        }
    }

    /// Sprach-Chip als Menü: manueller Sprachumschalter. Die Wahl
    /// gewinnt immer vor Endung und Inhalts-Erkennung; „Automatisch" kehrt zur
    /// Automatik zurück. Enthält auch die
    /// Eigen-Sprachen der Registry (derzeit 4D).
    private var languageMenu: some View {
        Menu {
            Button {
                workspace.setLanguageOverride(nil)
            } label: {
                if workspace.activeTab?.languageOverride == nil
                    && workspace.activeTab?.customLanguageOverrideID == nil {
                    Label("Automatisch", systemImage: "checkmark")
                } else {
                    Text("Automatisch")
                }
            }
            Divider()
            ForEach(LanguageMenuSupport.selectableEntries) { entry in
                Button {
                    switch entry {
                    case .grammar(let language):
                        workspace.setLanguageOverride(language)
                    case .custom(let language):
                        workspace.setCustomLanguageOverride(language)
                    }
                } label: {
                    if isSelectedEntry(entry) {
                        Label(entry.displayName, systemImage: "checkmark")
                    } else {
                        Text(verbatim: entry.displayName)
                    }
                }
            }
        } label: {
            FooterChip(label: fileType)
        }
        .menuStyle(.borderlessButton)
        .menuIndicator(.hidden)
        .fixedSize()
        .help("Sprache/Format — manuelle Wahl gewinnt vor der Automatik")
    }

    /// Sichtbarer Hauptweg für die strukturierte Formatierung. Der Befehl
    /// bleibt auch im Textmodus auffindbar und erklärt dort, dass zuerst JSON
    /// oder XML gewählt werden muss. Menüleiste und Rechtsklick bieten
    /// denselben Vorgang weiterhin zusätzlich an.
    private var formatDocumentButton: some View {
        Button {
            NotificationCenter.default.post(
                name: .fastraFormatDocument,
                object: nil
            )
        } label: {
            Label("Formatieren", systemImage: "text.alignleft")
                .fastraFont(size: 11, weight: .medium)
        }
        .buttonStyle(.borderless)
        .controlSize(.small)
        .fixedSize()
        .disabled(workspace.activeDocumentFormattingID == nil)
        .help(workspace.activeDocumentFormattingID == nil
              ? "JSON oder XML als Format wählen, um das Dokument zu formatieren."
              : "Formatiert JSON oder XML. Eine Auswahl wird einzeln formatiert.")
        .accessibilityIdentifier("formatDocumentButton")
        .background(
            SelfTestMarker(id: "formatDocumentButtonMarker")
                .frame(width: 0, height: 0)
        )
    }

    /// Schneller Hauptschalter plus separater Menüpfeil. Ein Rechtsklick auf
    /// den gesamten Control öffnet denselben echten Optionsinhalt.
    private var softWrapControl: some View {
        HStack(spacing: 0) {
            Button {
                workspace.toggleSoftWrap()
            } label: {
                HStack(spacing: 4) {
                    Image(systemName: "arrow.turn.down.left")
                    Text(verbatim: softWrapStatusText)
                }
                .fastraFont(size: 11, weight: .medium)
                .foregroundColor(workspace.softWrapEnabled
                                 ? Theme.accentReadable : Theme.textSecondary)
                .padding(.leading, 5)
                .padding(.trailing, 3)
                .padding(.vertical, 2)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(softWrapStatusText)
            .accessibilityHint(softWrapControlHelp)

            Menu {
                softWrapOptions
            } label: {
                Image(systemName: "chevron.down")
                    .font(.system(size: 8, weight: .semibold))
                    .foregroundColor(Theme.textSecondary)
                    .padding(.leading, 2)
                    .padding(.trailing, 5)
                    .padding(.vertical, 4)
            }
            .menuStyle(.borderlessButton)
            .menuIndicator(.hidden)
            .fixedSize()
            .accessibilityLabel(L10n.string("Soft-Wrap-Optionen"))
        }
        .background(Theme.surfaceSand.opacity(0.8))
        .clipShape(RoundedRectangle(cornerRadius: 4))
        .fixedSize()
        .help(softWrapControlHelp)
        .contextMenu {
            softWrapOptions
        }
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("softWrapControl")
    }

    private func softWrapIndentationTitle(_ mode: SoftWrapIndentation) -> String {
        switch mode {
        case .flushLeft: L10n.string("Bündig links")
        case .firstLine: L10n.string("Wie erste Zeile")
        case .reverse: L10n.string("Eine Stufe tiefer")
        }
    }

    private var softWrapStatusText: String {
        return L10n.format("Soft Wrap: %@",
                           workspace.softWrapEnabled
                            ? L10n.string("Ein") : L10n.string("Aus"))
    }

    private var softWrapControlHelp: String {
        return L10n.format(
            "Soft Wrap für %@: %@. Hauptklick schaltet um; Pfeil oder Rechtsklick öffnet Optionen.",
            workspace.softWrapScopeName,
            workspace.softWrapEnabled ? L10n.string("Ein") : L10n.string("Aus")
        )
    }

    @ViewBuilder
    private var softWrapOptions: some View {
        Button {
            workspace.toggleSoftWrap()
        } label: {
            if workspace.softWrapEnabled {
                Label(softWrapStatusText, systemImage: "checkmark")
            } else {
                Text(verbatim: softWrapStatusText)
            }
        }
        // Ein Vergleich hat keinen Editor: Umbruchziel, Seitenlinie und
        // Einrückungsprofil wirken dort auf nichts. Statt sie wirkungslos
        // anzubieten, bleibt für den Diff nur der Schalter selbst stehen.
        if !workspace.activeTabShowsDiff {
            softWrapEditorOptions
        }
        Divider()
        Button {
            workspace.resetSoftWrapToFactoryDefault()
        } label: {
            Text(verbatim: L10n.format(
                "Für %@ auf Werkseinstellung zurücksetzen",
                workspace.softWrapScopeName
            ))
        }
        .disabled(!workspace.softWrapHasOverride)
    }

    @ViewBuilder
    private var softWrapEditorOptions: some View {
        Divider()
        Button {
            workspace.selectSoftWrapTarget(.window)
        } label: {
            if workspace.softWrapTarget == .window {
                Label("Fensterbreite", systemImage: "checkmark")
            } else {
                Text("Fensterbreite")
            }
        }
        Button {
            workspace.selectSoftWrapTarget(.pageGuide)
        } label: {
            if workspace.softWrapTarget == .pageGuide {
                Label("Page Guide", systemImage: "checkmark")
            } else {
                Text("Page Guide")
            }
        }
        Menu {
            ForEach([72, 80, 100, 120], id: \.self) { column in
                Button {
                    workspace.setSoftWrapFixedColumn(column)
                } label: {
                    if workspace.softWrapTarget == .fixedColumn,
                       workspace.softWrapFixedColumn == column {
                        Label(L10n.format("Spalte %ld", column),
                              systemImage: "checkmark")
                    } else {
                        Text(verbatim: L10n.format("Spalte %ld", column))
                    }
                }
            }
            Button("Andere …") {
                if let column = SoftWrapColumnInput.prompt(
                    title: L10n.string("Feste Umbruchbreite"),
                    currentValue: workspace.softWrapFixedColumn
                ) {
                    workspace.setSoftWrapFixedColumn(column)
                }
            }
        } label: {
            if workspace.softWrapTarget == .fixedColumn {
                Label(
                    L10n.format("Feste Breite: Spalte %ld",
                                workspace.softWrapFixedColumn),
                    systemImage: "checkmark"
                )
            } else {
                Text("Feste Breite")
            }
        }
        Divider()
        Menu("Folgezeilen einrücken") {
            ForEach(SoftWrapIndentation.allCases, id: \.rawValue) { mode in
                Button {
                    workspace.setSoftWrapIndentation(mode)
                } label: {
                    if workspace.softWrapIndentation == mode {
                        Label(softWrapIndentationTitle(mode), systemImage: "checkmark")
                    } else {
                        Text(verbatim: softWrapIndentationTitle(mode))
                    }
                }
            }
        }
        Divider()
        // Einrückungsprofil: Tab-Taste, Shift-Links/Rechts,
        // Entab/Detab und „Einfügen und Einrückung angleichen" nutzen
        // dieselbe Einstellung. Eine Profiländerung formatiert bestehenden
        // Text nie automatisch um.
        Menu {
            Button {
                workspace.setIndentUsesTabs(true)
            } label: {
                if workspace.activeIndentationProfile.usesTabs {
                    Label("Tabulator", systemImage: "checkmark")
                } else {
                    Text("Tabulator")
                }
            }
            ForEach([2, 3, 4, 8], id: \.self) { width in
                Button {
                    workspace.setIndentWidth(width)
                } label: {
                    if !workspace.activeIndentationProfile.usesTabs,
                       workspace.activeIndentationProfile.indentWidth == width {
                        Label(L10n.format("%ld Leerzeichen", width),
                              systemImage: "checkmark")
                    } else {
                        Text(verbatim: L10n.format("%ld Leerzeichen", width))
                    }
                }
            }
            Divider()
            Menu("Tabbreite") {
                ForEach([2, 3, 4, 8], id: \.self) { width in
                    Button {
                        workspace.setEditorTabWidth(width)
                    } label: {
                        if workspace.activeIndentationProfile.tabWidth == width {
                            Label(L10n.format("%ld Spalten", width),
                                  systemImage: "checkmark")
                        } else {
                            Text(verbatim: L10n.format("%ld Spalten", width))
                        }
                    }
                }
            }
        } label: {
            Text(verbatim: L10n.format(
                "Einrückung: %@",
                workspace.activeIndentationProfile.usesTabs
                    ? L10n.string("Tabulator")
                    : L10n.format("%ld Leerzeichen",
                                  workspace.activeIndentationProfile.indentWidth)
            ))
        }
        Divider()
        Toggle("Seitenlinie anzeigen", isOn: Binding(
            get: { workspace.showPageGuide },
            set: { workspace.setShowPageGuide($0) }
        ))
        Menu("Spalte der Seitenlinie") {
            ForEach([72, 80, 100, 120], id: \.self) { column in
                Button {
                    workspace.setPageGuideColumn(column)
                } label: {
                    if workspace.pageGuideColumn == column {
                        Label(L10n.format("Spalte %ld", column),
                              systemImage: "checkmark")
                    } else {
                        Text(verbatim: L10n.format("Spalte %ld", column))
                    }
                }
            }
            Button("Andere …") {
                if let column = SoftWrapColumnInput.prompt(
                    title: L10n.string("Spalte der Seitenlinie"),
                    currentValue: workspace.pageGuideColumn
                ) {
                    workspace.setPageGuideColumn(column)
                }
            }
        }
    }
}

private struct FooterChip: View {
    let label: String
    var body: some View {
        Text(label)
            .fastraFont(size: 11, weight: .medium)
            .foregroundColor(Theme.textSecondary)
    }
}
