# Fastra — verifizierte Build- und Editor-Fallen

Diese Notiz bewahrt technische Befunde, deren Ursachen und die verifizierten
Gegenmaßnahmen. Die historische Abschnittsnummer `F` bleibt erhalten, weil
Code-Kommentare gezielt auf einzelne Unterpunkte verweisen.

---

## A · SPM- und Build-Gotchas (überraschend & ärgerlich)

### A.1 `Info.plist` als SPM-Resource ist verboten
**Beobachtung:** Die natürliche Annahme war, `Info.plist` in `Sources/Fastra/Resources/` zu legen und über `.process("Resources")` einzubinden. SPM bricht dann mit einem harten Fehler ab:
> error: resource 'Resources/Info.plist' in target 'Fastra' is forbidden; Info.plist is not supported as a top-level resource file in the resources bundle

**Lösung, die funktioniert (ohne Warnung):** `Info.plist` an den **Package-Root** legen (neben `Package.swift`) und per Linker-Section in die Binary einbetten:

```swift
.executableTarget(
    name: "Fastra",
    resources: [.process("Resources")],
    linkerSettings: [
        .unsafeFlags([
            "-Xlinker", "-sectcreate",
            "-Xlinker", "__TEXT",
            "-Xlinker", "__info_plist",
            "-Xlinker", "Info.plist"
        ])
    ]
)
```

Das funktioniert sowohl mit `swift build` als auch beim Öffnen in Xcode. Wenn `Info.plist` irgendwo unter `Sources/` liegt — selbst mit `exclude: ["Info.plist"]` — gibt es eine "unhandled file"-Warnung.

### A.2 `#Preview { … }` killt `swift build`
**Beobachtung:** Der praktische SwiftUI-Macro `#Preview { ContentView() }` braucht `PreviewsMacros` von Xcode. Bei `swift build` aus dem Terminal kommt:
> error: external macro implementation type 'PreviewsMacros.SwiftUIView' could not be found

**Lösung:** `#Preview`-Blöcke in den Sources weglassen, **wenn der Workflow CLI-Builds einschließt**. Stattdessen Previews erst nach dem Öffnen in Xcode hinzufügen, oder via `#if DEBUG && canImport(SwiftUI) && canImport(PreviewsMacros)` einklammern (umständlich).

### A.3 `Assets.xcassets` funktioniert ohne Xcode
Anders als befürchtet wird `Assets.xcassets` (inkl. `AppIcon.appiconset`) vom SPM-Build sauber kompiliert. Ergebnis ist `Assets.car` neben der Binary. Das App-Icon erscheint allerdings nur, wenn `Info.plist` `CFBundleIconName=AppIcon` und `CFBundleIconFile=AppIcon` enthält und die App in einer richtigen `.app`-Bundle-Struktur läuft (siehe A.4).

### A.4 `swift run` ≠ "richtige Mac-App"
**Beobachtung:** `swift run` startet die Binary im Terminal-Kontext. Das Fenster erscheint, aber:
- Dock-Icon fehlt
- Menüleiste integriert nicht vollständig
- App quittiert nicht über ⌘Q (Terminal fängt es ab)
- LSUIElement-Verhalten ist seltsam

**Lösung für volle Mac-App-Erfahrung:** `open -a Xcode Package.swift`, dann ▶. Xcode produziert ein echtes `.app`-Bundle. Alternativ manuelles Bundling per Skript.

### A.5 `Bundle.module` kann einen kaputten Release auf dem Build-Mac kaschieren

**Beobachtung:** SwiftPMs generierter `resource_bundle_accessor.swift` sucht ein
Ressourcenbundle zuerst direkt unter `Bundle.main.bundleURL`. Als zweiten Pfad
kompiliert SwiftPM den absoluten lokalen `.build/<Konfiguration>`-Pfad ein.
Fastra legte die Bundles fälschlich unter `Contents/Resources` ab. Auf dem
Build-Mac startete die App trotzdem über den absoluten Fallback; auf einem
anderen Mac crashte sie sofort in `Bundle.module`.

**Verbindliche Lösung:** In Fastra und betroffenen Fremdmodulen eigene Locator
verwenden, die in einer gepackten App zuerst `Bundle.main.resourceURL` prüfen,
und SwiftPM-`.bundle`-Verzeichnisse unter `Contents/Resources` kopieren.
Bundles direkt in der `.app`-Wurzel sind keine Alternative: Codesign lehnt sie
als „unsealed contents" ab. Danach `verify-portable-app.sh` ausführen: Das
Skript blendet alle lokalen Build-Bundles kurz aus und verlangt einen echten
fensterlosen `localization`-Start sowie eine Ordnersuche mit dem gebündelten
ripgrep aus der gepackten App. Der zweite Lauf ist nötig, weil ein einzelner
später Pfad (konkret 2026-08-05: `RipgrepFileEnumerator`) beim Start noch
unberührt bleiben und erst beim ersten Suchlauf in `Bundle.module` crashen
kann. `build.sh` und `install.sh` rufen dieses Gate automatisch auf. Codesign,
Notarisierung, Stapler und Gatekeeper prüfen Integrität und Vertrauen, aber
nicht, ob die App ihre Laufzeitressourcen findet.

### A.6 Swift 6.4 baut mit `swiftbuild` und verschiebt das Test-Layout (2026-09-19)

**Beobachtung:** Ab Swift 6.4 (Xcode-Update) ist `--build-system swiftbuild`
der Default. `.build/debug` zeigt dann auf `.build/out/Products/Debug`, und
`swift test` kopiert `Fastra_Fastra.bundle` zusätzlich nach
`FastraTests.xctest/Contents/Resources/`. `Bundle.module` zeigt im Test auf
diese Kopie. Der Prozesslauncher (`GitRunner.processGroupLauncherURL`) suchte
das Fastra-Binary nur neben dem Ressourcenbundle und fand es nicht mehr. Folge:
Jeder Git-, ripgrep- und Runner-Test scheiterte mit „The secure Git process
launcher is missing." bzw. `unavailable` — auf unverändertem Code.

**Lösung:** `GitRunner.launcherCandidates` prüft beide Layouts: neben dem
Ressourcenbundle (altes Build-System `native`) und neben dem `.xctest`-Bundle
(`swiftbuild`). Die App selbst ist nicht betroffen; dort ist der Launcher
`Bundle.main.executableURL`. Weitere Pfadannahmen der Form
`.build/<arch>/debug/...` (etwa in `build.sh`) gelten unter `swiftbuild` nicht
mehr automatisch und brauchen eine eigene Prüfung.

**Geprüft 2026-09-19 — Checkout-Invalidierung in `build.sh`:** Die Zeilen
`rm -rf .build/*/debug/<Modul>.build` finden unter `swiftbuild` nichts, weil die
Zwischenstände jetzt unter `.build/out/Intermediates.noindex/<Modul>.build`
liegen. Sie werden dort aber auch nicht gebraucht: `swiftbuild` erkennt
geänderte Dateien in `.build/checkouts/` und übersetzt sie neu. Probe: In
`TextLayoutManager+Public.swift` (CodeEditTextView-Checkout) eine öffentliche
Funktion mit Marker-String ergänzt und den Marker dreimal geändert; nach jedem
`swift build` ohne Invalidierung stand der neue Marker im Fastra-Binary, das
`-v`-Log zeigte `Compiling TextLayoutManager+Public.swift`. Messfalle: Eine
angehängte `#warning`-Zeile erzeugt keinen Code; das Objekt bleibt
inhaltsgleich und behält seinen Zeitstempel, und SwiftPM unterdrückt Warnungen
aus Abhängigkeiten. Eine solche Probe sieht wie „nicht neu übersetzt" aus.
Die `rm`-Zeilen bleiben für Toolchains vor 6.4 und `--build-system native`
stehen.

### A.7 Unveränderte Vendor-Bundles und `git diff --check` (2026-07-14)

**Beobachtung:** Das offizielle minifizierte Mermaid-Bundle (11.16.0) enthält
nachgestellte Leerzeichen, teilweise innerhalb eingebetteter Template-Strings,
sodass `git diff --check` daran abbricht.

**Konsequenz:** Die Upstream-Datei muss wegen ihrer Hash-Bindung im JS-Inventar
bytegleich bleiben; Whitespace-Prüfungen vor dem Commit gezielt auf eigene
Projektdateien beschränken.

## F · CodeEdit-Build-Realität und Checkout-Patches

Mehrere voneinander unabhängige Probleme der gepinnten Abhängigkeiten treffen
aufeinander, sobald Fastra über die Kommandozeile gebaut wird. `build.sh`
kapselt und verifiziert die weiterhin benötigten Gegenmaßnahmen.

### F.1 API-Drift in CodeEditSourceEditor 0.15.0 → 0.15.2

In 0.15.2 (gepinnt in `Package.resolved`) heißt der öffentliche Typ
`SourceEditor` und nimmt:

```swift
SourceEditor(
    $text,
    language: CodeLanguage.detectLanguageFrom(url: someURL),   // oder .default
    configuration: SourceEditorConfiguration(
        appearance: .init(
            theme: editorTheme,
            font: NSFont.monospacedSystemFont(ofSize: 13, weight: .regular),
            wrapLines: false,
            tabWidth: 4
        )
    ),
    state: $editorState        // SourceEditorState mit cursorPositions etc.
)
```

`EditorTheme` hat upstream 16 obligatorische Felder (text, insertionPoint,
invisibles, background, lineHighlight, selection, plus 10 Token-Attribute)
und nimmt jeweils `EditorTheme.Attribute(color:bold:italic:)`-Werte mit
`NSColor`, nicht `Color`. Fastras Patch 4m ergänzt nur für Fastra ein
optionales Feld `methods`, das standardmäßig `commands` übernimmt. Dadurch
bleiben alle fremden Themes quellkompatibel; die 4D-Themes in
`EditorView.swift` können trotzdem die eigene Methodenfarbe setzen.

### F.2 SwiftLint-Build-Plugin macht jeden CLI-Build kaputt

Sowohl `CodeEditSourceEditor` als auch `CodeEditTextView` deklarieren ein `BuildToolPlugin` für SwiftLint (`lukepistrol/SwiftLintPlugin`). Das prebuilt SwiftLint-Binary unter `.build/artifacts/swiftlintplugin/SwiftLintBinary/SwiftLintBinary.artifactbundle/macos/swiftlint` wirft beim Start:

```
SourceKittenFramework/library_wrapper.swift:58:
Fatal error: Loading sourcekitdInProc.framework/Versions/A/sourcekitdInProc failed
```

Das `sourcekitdInProc.framework` existiert sowohl in CommandLineTools (`/Library/Developer/CommandLineTools/usr/lib/`) als auch in Xcode (`/Applications/Xcode.app/.../XcodeDefault.xctoolchain/usr/lib/`). `DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer` allein und auch `--disable-sandbox` reichen nicht — das prebuilt Binary findet das Framework über `@rpath` nicht.

**Workaround:** Lokal die `plugins: [.plugin(name: "SwiftLint", …)]`-Blöcke und die `SwiftLintPlugin`-Dependency aus den `Package.swift`-Dateien im `.build/checkouts/`-Ordner herauskommentieren. Das Build-Skript `build.sh` macht das automatisch via `perl -i -0pe`-Patches und re-applied sie nach jedem `swift package update`. Für kalte Checkouts bleibt der Pin `swiftlintplugin` in `app/Package.resolved` bewusst eingecheckt und wird beim ersten `swift package resolve --disable-automatic-resolution` vor den Patches geprüft; warme Neuauflösungen gegen gepatchte Manifeste dürfen diesen Pin nicht aus `Package.resolved` entfernen.

### F.3 CodeEditSymbols vergisst seine eigenen Resources

`CodeEditSymbols/Package.swift` deklariert das Target ohne `resources:`-Block, der Source-Code referenziert aber `Bundle.module.image(forResource:)`. Build-Fehler: `type 'Bundle' has no member 'module'`. **Workaround:** `resources: [.process("Symbols.xcassets")]` ergänzen (auch im build.sh automatisiert). Sollte als Issue beim Upstream gemeldet werden.

### F.4 `#Preview`-Macro-Plugin braucht Xcode-Toolchain

In `CodeEditSourceEditor/Sources/CodeEditSourceEditor/Find/PanelView/` stehen `#Preview` (Xcode-SwiftUI-Preview-Macro)-Blöcke in produktiven Sources, nicht in Test-Targets. Das Macro-Plugin `PreviewsMacros` ist nur in Xcode-Toolchains enthalten, nicht in CommandLineTools. Build-Fehler: `external macro implementation type 'PreviewsMacros.SwiftUIView' could not be found`.

**Workaround:** Build über Xcode-Toolchain treiben:

```bash
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
xcrun --toolchain XcodeDefault swift build
```

`xcrun --toolchain XcodeDefault` wechselt `swift` selbst auf die Xcode-Variante; `DEVELOPER_DIR` zusätzlich, damit Sub-Tools (sourcekitd, swift-frontend-Plugins) die Xcode-Pfade finden. Beides ist nötig — eines allein reicht nicht.

### F.5 Konsequenz: build.sh

`build.sh` kapselt die hier beschriebenen Checkout-Patches vollständig. Aufruf:

```bash
./build.sh           # debug
./build.sh release   # release
```

Die Patches sind idempotent und ändern den `.build/checkouts/`-Inhalt, nicht den
Produktcode. Nach `swift package update` muss das Skript erneut laufen.

### F.6 Kosmetische Linker-Warnungen sind harmlos

Beim Linkschritt erscheinen viele Warnungen der Form

```
warning: (arm64) /Users/Khan/Developer/CodeEditLanguages/DerivedData/.../parser.o
        unable to open object file: No such file or directory
```

Das sind Debug-Info-Pfade aus den prebuilt TreeSitter-Static-Libraries, die auf den Build-Host des Library-Autors zeigen. Sie betreffen nur DWARF-Symbolisierung, nicht die Funktion. Wenn das langfristig stört: TreeSitter selbst bauen statt prebuilt.

### F.6b CodeEditSourceEditor.MinimapView crasht auf Gray-Colorspace-Farben

Beim ersten Start kracht der Editor mit `NSInvalidArgumentException` im AppKit-Layout:

```
*** -getHue:saturation:brightness:alpha: not valid for the NSColor
    Generic Gray Profile Gamma 2,2 colorspace; need to first convert colorspace.
```

Ursache: `MinimapView.setTheme()` ruft auf jeder Theme-Farbe `brightnessComponent` auf, was nur im RGB-Colorspace funktioniert. `NSColor.white` und `NSColor(white:alpha:)` liegen im **Generic-Gray-Profile** — die exception fliegt sofort beim Initial-Layout (lange bevor man die Minimap überhaupt sieht).

**Lösung:** Alle Farben im `EditorTheme` konsequent über `NSColor(srgbRed:green:blue:alpha:)` erzeugen. Helper in `EditorView.swift`:

```swift
private static func rgb(_ r: Int, _ g: Int, _ b: Int, _ a: CGFloat = 1) -> NSColor {
    NSColor(srgbRed: CGFloat(r)/255, green: CGFloat(g)/255, blue: CGFloat(b)/255, alpha: a)
}
```

Diagnose via `lldb -o "b objc_exception_throw" -o "run"` — ohne den Breakpoint sieht man im Stderr nichts, weil SwiftUI die Exception schluckt und der Stack-Trace ein generischer QuartzCore-CA::Transaction-Crash ist.

### F.9 CMD+F-Zombie-Patch — Editor-eigenes Find-Panel an der Quelle abschalten (2026-06-03)

`CodeEditSourceEditor` installiert beim Laden einen eigenen `keyDown`-Monitor (`TextViewController.handleCommand`), der bei fokussiertem Editor CMD+F abfängt und sein internes Find-Panel via `showFindPanel()` zeigt. Fastra verwendet stattdessen seine eigene Suchmaske. Das Rennen der konkurrierenden `NSEvent`-Local-Monitore (LIFO) ist **nicht zuverlässig gewinnbar** — das Panel blitzte trotz Write-back-Reconcile (`EditorView.onChange(findPanelVisible)`) noch kurz auf, weil `showFindPanel()` 0,15 s einanimiert.

**Workaround (vierter build.sh-Patch):** Im resolved Checkout `…/Controller/TextViewController+Lifecycle.swift` den CMD+F-Zweig von

```swift
case (commandKey, "f"):
    _ = self.textView.resignFirstResponder()
    self.findViewController?.showFindPanel()
    return nil
```

auf `return event` umbiegen (CMD+F durchreichen statt Panel zeigen). Damit fängt CMD+F ausschließlich unser App-Monitor ab — deterministisch, unabhängig von der Monitor-Reihenfolge.

**Zwei Stolpersteine:**
1. SPM trackt Quell-Änderungen **innerhalb** von `.build/checkouts/` nicht (Dependencies gelten als immutable). Der Patch landet sonst nicht im Binary. → build.sh verwirft nach dem Patchen die CESE-Build-Artefakte (`.build/*/{debug,release}/CodeEditSourceEditor.build` + `.swiftmodule`), damit SPM neu übersetzt. Gilt für das Build-System `native`; `swiftbuild` (Default ab Swift 6.4) erkennt die Änderung selbst, siehe A.6.
2. Der Patch **verifiziert sich selbst** (`grep` nach `showFindPanel()` muss danach leer sein, sonst `exit 1`) — nach einem Versions-Bump mit geänderter Quelle kehrt der Zombie sonst lautlos zurück.

Verifikation: `./selftest.sh findbar` pollt auf transientes Aufblitzen. Volle
Begründung und verbotene Irrwege stehen in
`../docs/BUILD-AND-TEST.md` unter „QA-Strategie“.

### F.10 Toter cursorPositions-Reconcile — Treffer-Sprung an der Quelle reparieren (2026-06-04)

Der Treffer-Sprung (CMD+G / Listen-Klick / Voriger-Nächster) setzt `editorState.cursorPositions`; CodeEditSourceEditor soll daraus die Editor-Selektion ableiten und in Sicht scrollen. Tat es nie. Grund ist ein Bug in CESE 0.15.x: `SourceEditor.updateControllerWithState` prüft

```swift
if let cursorPositions = state.cursorPositions, cursorPositions != state.cursorPositions {
    controller.setCursorPositions(cursorPositions)
}
```

Die Bedingung vergleicht die frisch gebundene Variable **mit sich selbst** → immer `false`. `setCursorPositions()` läuft dadurch nur einmal in `makeNSViewController` (Editor-Erzeugung); jede spätere Änderung von außen verpufft. Reine Unit-Tests sahen das nicht — sie durchlaufen das CESE-Zeile/Spalte→Selektion-Mapping nicht.

**Workaround (fünfter build.sh-Patch):** Im resolved Checkout `…/SourceEditor/SourceEditor.swift` die Bedingung auf den Ist-Stand des Controllers umbiegen und beim Anwenden in Sicht scrollen:

```swift
if let cursorPositions = state.cursorPositions, cursorPositions != controller.cursorPositions {
    controller.setCursorPositions(cursorPositions, scrollToVisible: true)
}
```

Gleiche zwei Stolpersteine wie F.9 (SPM trackt Checkout-Änderungen nicht → CESE-Artefakte verwerfen; Patch verifiziert sich selbst via `grep`). Zusätzlich nötig: `CodeEditTextView` explizit als Dependency deklariert (war transitiv, 0.12.1), damit der Selbsttest die echte Editor-Selektion typsicher zurücklesen kann.

Aufgedeckt und verifiziert durch `./selftest.sh jump`: Der Test lädt Text mit
unterschiedlich langen Vorzeilen einschließlich Emoji-Surrogatpaar, postet
einen Sprung exakt wie die GUI und liest `TextView.selectedRange()` zurück.
Der selektierte Text muss exakt der Treffer sein; damit ist auch der Offset-Fix
(Zeile/Spalte statt absoluter Range) Ende-zu-Ende belegt.

### F.11 Abgebrochene Vervollständigung darf keinen unsichtbaren Zustand behalten (2026-07-19)

`CodeEditSourceEditor` setzt in `SuggestionViewModel.showCompletions` vor der
asynchronen Delegate-Anfrage `activeTextView`. Fastras 4D-Delegate antwortet
beim ersten Buchstaben absichtlich mit `nil`, weil die automatische
Vervollständigung erst ab zwei Zeichen erscheinen soll. Upstream kehrte dann
sofort zurück, ohne den bereits gesetzten Zustand zu schließen. Die zweite
Anfrage hielt `activeTextView` deshalb für aktiv und aktualisierte lediglich
eine nicht sichtbare Liste.

**Workaround (Patch 4c1 in `build.sh`):** Im `nil`-Zweig
`self.willClose()` aufrufen und erst dann zurückkehren. Das ist enger als ein
neuer Trigger oder ein eigener Popup-Controller: Es räumt nur die unvollständige
Upstream-Anfrage auf und lässt die bestehende CESE-Bedienung unverändert.

**Regressionstest:** `./selftest.sh completion4d` erzeugt eine echte
`.4dm`-Fixture, lädt sie in den laufenden Editor und fügt `AL` über die
öffentliche TextView-Eingabe ein. Er beobachtet danach das echte Child-Window
mit seiner `NSTableView`. Anschließend öffnet er die Liste über ⌃Leertaste und
prüft ↓, gezielten Klick sowie Doppelklick bis zur Einfügung von `ALERT`.
Der kurze Wait vor ↓ ist kein Produkt-Delay: CESE befüllt die Tabelle über
einen asynchronen Publisher; ohne abgeschlossenen Reload konnte eine korrekte
Auswahl direkt wieder auf die Startzeile zurückspringen.

### F.12 Feste Soft-Wrap-Spalten brauchen eine gemeinsame Layoutgeometrie (2026-07-19)

CodeEditTextView begrenzt Soft Wrap upstream ausschließlich auf die
Viewportbreite. CodeEditSourceEditors vorhandene Reformatting-Linie berechnete
ihre Position zugleich mit `font.charWidth / 2` und
`textViewInsets.left / 2`. Damit lag sie weder an der konfigurierten Textspalte
noch an einer reproduzierbaren Umbruchgrenze. Zusätzlich zeichnete die bereits
nach rechts versetzte Guide-View mit ihrem `frame`; dieser liegt im
Koordinatensystem des Eltern-Views und verschob Linie und Schattierung beim
Zeichnen ein zweites Mal.

**Workaround (Patch 4n in `build.sh`):**

- `TextLayoutManager.maximumWrapWidth` begrenzt die vorhandene
  Viewport-Layoutbreite optional; der Viewport bleibt immer die harte
  Obergrenze.
- `SourceEditorConfiguration.Behavior.wrapAtColumn` transportiert das
  Spaltenziel. Controller und Guide berechnen beide
  `Spalte × (reale Schriftbreite + Kern)` ab dem tatsächlichen linken
  Layout-Inset und reagieren auf Font-/Kernwechsel.
- `ReformattingGuideView` zeichnet in lokalen `bounds`.
- Liefert CoreText bei extrem schmaler Breite keinen Fortschritt, fällt der
  Typesetter auf genau ein vollständiges zusammengesetztes Zeichen zurück.
- Beim Wechsel von Soft Wrap darf nicht der absolute Y-Scrollwert erhalten
  bleiben: Durch die neue Zahl der Umbruchfragmente zeigt er auf eine andere
  logische Zeile. Zeitversetzte Nachkorrekturen sind ebenfalls falsch: CodeEdits
  Lazy-Layout verschiebt den Anker danach erneut und lässt den Ausschnitt
  sichtbar zwischen zwei Positionen pendeln. Der Patch merkt die tatsächlich
  oberste Textzeile, konvergiert in höchstens 24 Layoutschritten innerhalb
  desselben Runloops und setzt nur die stabile Endposition sichtbar. Ein
  vollständiges Layout aller vorherigen Zeilen bleibt unnötig.

**Regressionen:** `SoftWrapLayoutTests` verwenden den realen
`TextViewController`, beobachten dessen maximale Layoutbreite, Viewport-Minimum,
Guide-Geometrie samt Gutter und Fontwechsel, rendern die versetzte Guide-View in
ein Bitmap und prüfen Unicode-Fortschritt. `./selftest.sh softwrapmodes` prüft
zusätzlich im echten Fenster Fensterbreite, Page Guide und feste Spalte sowie
Resize, Zoom, Auswahl, Text, Dirty-Zustand und Undo-Stack.
`./selftest.sh softwrapanchor` scrollt in einem Dokument mit 2.400 langen Zeilen
tief nach unten und beobachtet alle 20 ms unabhängig, dass beim Aus- und
Einschalten dieselbe logische Textzeile ohne Zwischenabweichung oben bleibt.

### F.13 Rechteckzeilen dürfen keine Umbruchfragmente sein (2026-07-19)

CodeEditTextView erzeugt upstream die Spaltenauswahl aus allen sichtbaren
`lineFragments`. Unter Soft Wrap wird eine lange logische Zeile deshalb
mehrfach ausgewählt. Eine bloße Filterung der Fragmente reicht nicht: Tabs,
kurze Zeilen und zusammengesetzte Unicode-Zeichen brauchen weiterhin eine
eindeutige Spalten- und UTF-16-Abbildung.

**Workaround (Patch 4o in `build.sh`):** Die versionierte Ersatzdatei unter
`Patches/CodeEditTextView/` bildet jeden Drag-Punkt zuerst auf logische
NSString-Zeile und visuelle Spalte ab. Sie iteriert Swift-`Character`, zählt
Tabs bis zum nächsten Tabstopp und setzt pro logischer Zeile genau einen
graphem-sicheren UTF-16-Bereich. Copy/Paste, Paste Column und Zeichen-
Transformationen teilen diesen Zustand. Mehrfachänderungen werden im
`CEUndoManager` ausdrücklich gruppiert.

Zwei Randfälle brauchen eigene Wächter:

- Ein Nullbereich auf einer kurzen Zeile darf bei Backspace/Delete nicht in
  Upstreams „Zeichen am Cursor löschen“-Pfad fallen; er bleibt unverändert.
- Eine Zeichen-Transformation darf einen Nullbereich nicht als „keine Auswahl
  = ganzes Dokument“ interpretieren.

`./selftest.sh colsel colselwrap colpaste` prüft diese Fälle zusammen mit
echtem Soft Wrap, Vorwärts/Rückwärts, Tabs, CRLF, Unicode, Clipboard-
Mismatch-Regel und exakt einer Undo-Gruppe.

### F.14 Der Dokumentend-Cursor ist nicht die rechte Kante der letzten Textzeile (2026-07-20)

Endet ein Dokument mit einem Zeilenumbruch, liegt `rectForOffset(documentEnd)`
bereits am linken Rand der nachfolgenden leeren Dateiende-Zeile.
`TextSelectionManager.getFillRects` verwendete diese X-Position trotzdem als
rechte Kante der vorherigen Textzeile. Bei „Alles auswählen“ entstand dort
deshalb ein Auswahlrechteck mit Breite null: Die Range war korrekt, die letzte
Textzeile wirkte aber unmarkiert. Soft Wrap machte den Effekt durch die
Fragmentgeometrie auffälliger, war jedoch nicht die Ursache.

**Workaround (Patch 4p in `build.sh`):** Enthält das letzte ausgewählte
Zeilenfragment eine LF-, CRLF- oder CR-Zeilenendung, reicht seine Markierung
bis zum rechten Textrand. Ohne abschließenden Zeilenumbruch bleibt die bisherige
zeichenexakte rechte Kante erhalten.

**Regression:** `SoftWrapLayoutTests.selectAllIncludesLastVisibleLine` setzt
die echte CodeEdit-Auswahl per `selectAll`, prüft die vollständige
Dokumentrange und verlangt für die letzte Textzeile ein sichtbares
Auswahlrechteck. Der Fall läuft getrennt mit LF, CRLF und CR.

### F.15 Große Ersetzungen brauchen einen expliziten Auswahl- und Layoutanker (2026-07-20)

„Zeilen verbinden“ ersetzt den bearbeiteten Bereich bewusst in einer einzigen
Undo-fähigen Mutation. CodeEditTextView setzt die Auswahl danach standardmäßig
ans Ende des Ersatztexts. Bei einem ganzen Markdown-Dokument ist das eine
einzige, tausende Zeichen lange Soft-Wrap-Zeile. Der Cursor am Zeilenende und
der noch am Dokumentanfang liegende Viewport können dadurch während der
asynchronen Highlight-Aktualisierung verschiedene Layoutstände beobachten:
Der Modelltext bleibt vollständig, aber Text und Gutter werden leer gerendert.

Beim Undo entsteht ein zweiter Fehler: `CEUndoManager` rekonstruiert die Auswahl
aus der Mutationsrange und markiert deshalb das gesamte alte Dokument. Sein
Scrollanker kann dann vor der neu aufgebauten ersten Zeile liegen, sodass ein
leerer Bildschirm oberhalb von Zeile 1 erscheint.

**Workaround (Patch 4q in `build.sh`):** Fastras Textoperationspfad bildet die
alte Auswahl bewusst auf den Ersatzbereich ab. Bei einer Ganzdokument-Operation
ohne Auswahl bleibt der Cursor am stabilen Blockanfang. Dasselbe gilt, wenn
Cmd+A das gesamte Dokument als Operationsbereich ausgewählt hat: Die riesige
Auswahl wird nach Verbinden sowie für Undo/Redo zu einem Cursor am Anfang
reduziert, weil sie sonst selbst zum fehlerhaften Layoutanker wird. Eine
opt-in-Erweiterung des `CEUndoManager` speichert nur für solche Operationen die
stabilen Zustände vor und nach der Mutation. Undo und Redo bauen das Layout
synchron an diesem Anker auf und scrollen ihn sichtbar. Gewöhnliches Tippen,
Einfügen und CodeEdits übrige Undo-Semantik bleiben unverändert.

**Regressionen:** `SoftWrapLayoutTests.joinLinesAndUndoKeepTextVisible` nutzt
einen echten `TextViewController` mit einer 61-zeiligen CSS-Datei, Soft Wrap
aus und echter Vollauswahl. Es verlangt nach Verbinden, Undo und Redo jeweils
korrekten Text, Cursor am Dokumentanfang und sichtbare Layoutfragmente.
`./selftest.sh joinundo` führt denselben Cmd+A-Menüpfad im gepackten Editor aus
und zählt reale sichtbare `LineFragmentView`s; ein bloßer Vergleich des
Modelltexts hätte den ursprünglichen Fehler nicht erkannt.

### F.16 Ad-hoc-Builds verändern die TCC-Code-Identität (2026-07-20)

macOS bindet Ordnerfreigaben wie Desktop und Dokumente nicht nur an die
Bundle-ID, sondern auch an die Code-Anforderung der App. Wiederholt nach
`/Applications` kopierte Ad-hoc-Builds besitzen keine stabile Developer-Team-
Identität. Im TCC-Log erscheint dann trotz unveränderter Bundle-ID
`Failed to match existing code requirement`; macOS fragt die Ordnerfreigabe
erneut ab. Der Dialog beweist dabei nicht, dass das geöffnete Projekt in diesem
Ordner liegt: Auch ein Systemdialog oder eine frühere URL kann den geschützten
Dienst ansprechen.

**Konsequenz:** `build.sh` und `install.sh --no-notarize` legen Test-Bundles
ausschließlich im Projekt-Root ab. Nur `install.sh` nach erfolgreicher
Notarisierung, Stapler-Prüfung, Gatekeeper-Abnahme und Codesignaturprüfung darf
`/Applications/Fastra.app` ersetzen. So bleibt die Code-Identität produktiver
Installationen über Versionswechsel stabil.

### F.17 Auswahl-Bounding-Rects sind kein stabiler Tastatur-Scrollanker (2026-07-21)

CodeEditTextView ruft nach jedem `moveDownAndModifySelection` korrekt
`scrollSelectionToVisible()` auf. Die Funktion verwendete jedoch das
Bounding-Rect der Auswahl. Dieses entsteht aus Fill-Rects, die auf den aktuell
sichtbaren Textbereich begrenzt sind. Verlässt die bewegte Auswahlkante den
Viewport, beschreibt das vermeintliche Scrollziel daher weiterhin den schon
sichtbaren Teil; die feste Pivot-Kante bleibt im Bild, die aktive Kante läuft
unten heraus.

**Workaround (Patch 4r in `build.sh`):** CodeEdits vorhandener Helfer
`offsetNotPivot` bestimmt die tatsächlich bewegte Kante. Nur deren kleines
Zeichenrechteck wird sichtbar gescrollt; bei einer Bewegung zurück über den
Pivot wechselt die aktive Seite automatisch. Eine gewöhnliche Cursorbewegung
behält ihr bisheriges Verhalten, weil Pivot und Cursorposition dort
zusammenfallen. Bei einem langen Soft-Wrap-Dokument reicht dieser synchrone
Aufruf allein nicht: Eine weit unten liegende Zeile besitzt zunächst nur eine
geschätzte Höhe. Das Scrollen kann sie erstmals auslegen und dadurch ihre echte
Position unter den gerade erreichten Viewport verschieben. Ein ausschließlich
für verbleibende Auswahlen geplanter zweiter Abgleich im folgenden Main-Runloop
verwendet die stabilisierte Position, ohne normale Cursorbewegungen doppelt zu
bearbeiten. AppKit rundet den Scrollursprung außerdem auf Gerätepixel. Das
Scrollziel erhält deshalb vertikal einen Punkt Reserve; sonst kann die aktive
Zeichenbox trotz korrekter Rechnung um einen Bruchteil eines Punkts außerhalb
des Viewports bleiben.

**Regressionen:** `SoftWrapLayoutTests.extendingSelectionDownScrollsActiveEdgeIntoView`
verwendet den echten `TextViewController`, beginnt in einem bereits nach unten
versetzten kurzen Viewport, führt den NSTextInputClient-Befehl sechsmal aus und
verlangt sowohl einen veränderten Viewport als auch eine sichtbare
Nicht-Pivot-Kante. `./selftest.sh selectionscroll` wiederholt das mit dem Editor
aus dem gepackten App-Bundle. Der Test stellt über den produktiven
SessionStateStore ein Markdown-Dokument mit 2.200 stark unterschiedlich langen
Soft-Wrap-Zeilen wieder her, wartet auf den vollständigen Markdown-Split und
postet sechs Shift+↓-Tastaturereignisse über getrennte Runloop-Durchläufe an den
fokussierten linken Quelleditor. Vor dem verzögerten Abgleich lag die echte
Auswahlkante reproduzierbar unter dem unveränderten Viewport. Ein unmittelbarer
direkter Methodenaufruf reicht für diese Produktwirkung nicht als
Regressionsschutz.

### F.18 Ein Edit besitzt einen alten und einen neuen Bereich (2026-07-22)

`NSTextStorageDelegate.didProcessEditing` meldet `editedRange` im Zustand nach
der Änderung. Zusammen mit `changeInLength` lässt sich daraus der vorher
ersetzte Bereich berechnen. CodeEditTextView benötigte diesen alten Bereich
zum Entfernen ersetzter Layoutzeilen, invalidierte danach aber irrtümlich
erneut ihn statt des neuen Bereichs.

Bei einer reinen Einfügung hat der alte Bereich die Länge null. In einer
bereits ausgelegten langen Soft-Wrap-Zeile konnte deshalb das bisherige
Zeilenende als Fragment erhalten bleiben, obwohl die logische Zeilenlänge
schon den neuen Text enthielt. Sichtbar wirkte das Wort vollständig, aber für
seinen angehängten Teil fehlten Zeichenrechtecke: `rectForOffset` fiel auf ein
Nullbreiten-Rechteck zurück, `textOffsetAtPoint` lieferte `nil`, und AppKits
Fenster-Hit-Test landete im umgebenden Scroll-View. Ein Doppelklick ließ daher
die vorherige Auswahl unverändert.

**Workaround (Patch 4s in `build.sh`):** Der abgeleitete alte Bereich heißt
bewusst `replacedStringRange` und wird nur zum Entfernen der vorherigen
Zeilenstruktur verwendet. Nach `insertNewLines` invalidiert CodeEditTextView
den von NSTextStorage gelieferten neuen `editedRange`. Löschungen bleiben
korrekt: Ihr neuer Bereich ist leer, und CodeEdits bestehender Leerbereichs-
Pfad markiert die Zeile am Editierpunkt beziehungsweise die letzte Zeile.

**Regression:** `./selftest.sh wordclick` stellt den realen Zustand her, indem
es in einem langen Markdown-Dokument zuerst nur den Wortanfang auslegt und den
Rest anschließend über `TextView.insertText` einfügt. Danach sendet der Test
echte Fensterereignisse als Doppelklick an Wortanfang und Wortende. Ein reiner
Modell- oder Frische-Layout-Test reicht nicht: Text und Zeilenlänge waren auch
im Fehlerfall korrekt, nur die alten Trefferflächen blieben bestehen.

### F.19 Eine überschriebene hitTest darf hidden nicht ignorieren (2026-07-24)

AppKits Default-`hitTest` sortiert verborgene Views selbst aus. Wer die
Methode überschreibt, übernimmt diese Pflicht mit. `MinimapView.hitTest`
(CodeEditSourceEditor) beantwortete Treffer im eigenen sichtbaren Bereich
immer selbst und prüfte `isHidden` nie; `mouseDown`/`mouseDragged` sind dort
zusätzlich bewusst leere Überschreibungen („Eat mouse events“). Bei
ausgeblendeter Minimap — Fastras Default — lag dadurch eine unsichtbare,
rund 90 pt breite Fläche über der rechten Editorkante: Klicks und
Doppelklicks auf Text in diesem Band kamen nie im Editor an. Im
Markdown-Split fiel es zuerst auf, weil der Editor dort schmal ist und
umbrochene Zeilen bis an den Scrollbalken reichen; betroffen war aber jede
Ansicht. Die Wirkung ähnelte den älteren Trefferflächen-Fehlern (F.18),
hatte jedoch eine völlig eigene Ursache — „gleiches Symptom“ heißt bei
Klickpfaden nicht „gleiche Wurzel“.

**Workaround (Patch 4t in `build.sh`):** `hitTest` beginnt mit
`guard !isHiddenOrHasHiddenAncestor else { return nil }`.

**Regression:** `./selftest.sh rightedge` stellt die gemeldete Geometrie
(1100×800, Seitenleiste, integrierte Vorschau, Markdown mit bis zu
646-Zeichen-Zeilen) wieder her und prüft ein ganzes Raster von Punkten bis
einen Punkt vor dem vertikalen Scrollbalken: Fenster-Hit-Test muss den
Editor treffen und `textOffsetAtPoint` eine Position liefern.

### F.20 Caret-Rundung ist die falsche Basis für Doppelklick-Wörter (2026-07-24)

`textOffsetAtPoint` rundet wie eine Einfüge-Position: Ein Klick auf die
rechte Hälfte eines Zeichens liefert den Offset danach. Für den einfachen
Klick ist das korrekt. Der Doppelklick-Pfad übernahm dieselbe Position und
markierte deshalb beim Klick auf die rechte Hälfte des letzten Wortzeichens
den Leerraum hinter dem Wort. NSTextView und BBEdit wählen das Wort über die
tatsächlich getroffene Zeichenzelle.

**Workaround (Patch 4u in `build.sh`):** Liegt der Klickpunkt in der Zelle
des Vorgängerzeichens, rückt `handleDoubleClick` die Auswahlbasis vor
`selectWord` dorthin.

**Regression:** Der zweite Teil von `./selftest.sh rightedge` doppelklickt
mit echten Fensterereignissen auf das letzte Zeichen eines Wortes an einer
Umbruchkante und verlangt exakt dieses Wort als Auswahl.

### F.21 Der Drag-Anker gehört an den Maus-Down, nicht an das erste Drag-Event (2026-07-24)

CodeEditTextView verankerte eine Maus-Selektion erst im ersten
`mouseDragged`. Schnelle Mausbewegungen liefern grob gerasterte Events: Das
erste Drag-Ereignis kann weit vom Klickpunkt entfernt liegen, unterhalb des
Fensters wird es durch das Clamping sogar auf das Dokumentende gezogen. Die
Auswahl begann dann nicht am angeklickten Zeichen (Befund: Klick bei
Offset 10, Auswahl begann bei 2040) — sichtbar als „Auswahl springt weg /
läuft unten davon“.

**Workaround (Patch 4v in `build.sh`):** `mouseDown` setzt den Anker sofort
auf die geklemmte Klickposition; das erste Drag-Ereignis erweitert nur noch.

**Regression:** `./selftest.sh dragscroll` beginnt den Drag bei Offset 10,
zieht mit echten Events 40 Punkte unter das Fenster und verlangt beides:
Autoscroll folgt nach unten und die Auswahl bleibt am Klickpunkt verankert.
`./selftest.sh selshort` sichert zusätzlich die Tastaturvariante in der
kleinen, stark umbrochenen Nutzerdatei (11 Zeilen, längste 646 Zeichen).

### F.22 Highlight-Provider müssen ihre Bereiche auf den Chunk zuschneiden (2026-07-24)

CESEs `StyledRangeContainer.applyHighlightResult` dokumentiert den Vertrag
nur im Kommentar: Gelieferte Highlight-Bereiche dürfen den angefragten
Bereich nicht überschreiten. Ein Bereich, der vor dem Chunk beginnt, wird
komplett verworfen („Skip! Overlapping“) — ohne Assertion, ohne Log. Nach
einem Edit färbt CESE ab der Editposition neu; Fastras 4D-Provider lieferte
seine gecachten Token aber ungeclippt. Ein langer `/* … */`-Kommentarblock
begann vor dem neu einzufärbenden Abschnitt, wurde deshalb verworfen und
verlor hinter der Editposition sichtbar die Farbe (Befund im echten
4D-Projekt: Block gefärbt bis zur Editzeile, dahinter schwarz).

**Fix:** `FourDHighlightProvider.clippedRanges` schneidet jeden Cache-
Treffer auf `NSIntersectionRange` mit dem angefragten Bereich zu.

**Regression:** `./selftest.sh comment4d` editiert real in einem langen
Kommentarblock und verlangt anschließend Kommentarfarbe bis zum Blockende
(beobachtet an echten Vordergrundfarben, nicht an Provider-Ausgaben);
`FourDHighlightClippingTests` prüft die reine Zuschneide-Logik.

### F.23 CESEs State-Reconcile darf die Scroll-Position nicht besitzen (2026-07-24)

`SourceEditor.updateControllerWithState` scrollt bei jedem SwiftUI-Update auf
`state.scrollPosition`, sobald sie von der echten ClipView-Position abweicht.
Der Rückschreiber (`Coordinator.textControllerScrollDidChange`) läuft aber
via `receive(on: RunLoop.main)` erst im nächsten Runloop. Löst ein
Tastendruck neben dem Tipp-Scroll noch ein weiteres SwiftUI-Update aus
(bei Fastra: Fußzeile mit Zeile/Spalte), gewinnt der Reconcile mit der
veralteten Position: Der frische Scroll wird zurückgedreht, der Cursor
verschwindet unter dem Fensterrand, Tippen bleibt unsichtbar. Das Race ist
timing-abhängig — auf demselben Mac im Selbsttest grün, in der echten
Nutzersitzung zu 100 % rot (Beleg: Call-Stack via Bounds-Change-Spion).

**Fix (Patch 4x in `build.sh`):** Der Scroll-Reconcile-Zweig in
`SourceEditor.updateControllerWithState` ist deaktiviert — Fastra steuert
Scrollen ausschließlich selbst (`convergeScroll`), ein externes Scroll-Soll
über den State existiert nicht. Cursor-Reconcile (externe Sprünge) bleibt
erhalten.

**Sackgasse (v1.50.1, sofort wieder entfernt):** Ein Fastra-seitiges
Filter-Binding mit eigenen get/set-Closures (`state.scrollPosition = nil`
beim Lesen) behob das Race zwar, stürzte aber in SwiftUIs
Zugriffsverfolgung ab (SIGSEGV in `swift_beginAccess` beim
Runloop-Observer-Flush): CESEs Coordinator hält das Binding dauerhaft und
schreibt während View-Updates hinein — das verträgt nur das echte
`@State`-Binding, keine handgebauten Closures.

**Regression:** `./selftest.sh typescroll` (inkl. erzwungenem Zusatz-Update
nach jedem Tastendruck und Zweitfenster-Stufe); das Race selbst feuert unter
Testtiming nicht deterministisch — der manuell reproduzierte Ablauf vor und nach dem Fix lieferte den
verlässlichen Nachweis.

### F.24 rectForOffset crasht im Undo-Fenster mit veraltetem Zeilen-Storage (2026-07-24)

Während Undo/Redo schrumpft der Text; der Zeilen-Storage des
`TextLayoutManager` hinkt einen Moment hinterher. Fällt in dieses Fenster
ein Scroll (macOS-„Concurrent Scrolling“-Synchronizer → `updatedViewport`
→ `repositionCursorSelection`), fragt CETV `rectForOffset` mit der noch
nicht geclampten alten Cursorposition. Der Bounds-Check gegen
`lineStorage.length` greift dann nicht, und
`rangeOfComposedCharacterSequence(at:)` wirft eine NSRangeException →
SIGABRT (Befund: Crash nach ⌘V + ⌘Z am Dateiende).

**Workaround (Patch 4w in `build.sh`):** Offsets außerhalb des echten
Storage liefern ein 0-breites Rechteck statt der Range-Abfrage.

**Regression:** `TextLayoutManagerStaleOffsetTests` stellt das Fenster nach
(Storage schrumpft ohne Delegate-Benachrichtigung) — ohne Patch stürzt der
Testprozess, mit Patch kommt ein ehrliches Rechteck zurück.

### F.25 Completion-Herkunft muss bis ins Theme erhalten bleiben (2026-07-25)

Eine korrekte Typeahead-Zeile beweist noch keine korrekte Darstellung nach
dem Einfügen. Fastra kannte geteilte 4D-Komponentenmethoden im
`FourDComponentIndex` und kennzeichnete sie im Popup mit Komponentenname und
Shippingbox. Der Highlight-Provider erhielt danach jedoch nur die
Projektmethodennamen; der eingefügte Name fiel auf `.methodCall` zurück und
erschien wie ein normaler Befehl. Die semantische Herkunft muss deshalb durch
die ganze Kette reisen: Workspace-Index → Provider-Cache-Schlüssel →
Tokenizer-Kategorie → Capture → Theme-Slot. Bei einer Namenskollision prüft
der Tokenizer weiterhin zuerst die Projektmethode.

**Rückwärtskompatibler Patch 4m2:** `EditorTheme.componentMethods` ist
optional und verwendet ohne Angabe `commands`. Damit behalten alle
vorhandenen Themes und Sprachen exakt ihre Darstellung. Der neue
`CaptureName.componentMethod`-Case steht am Enum-Ende; ein Einfügen in der
Mitte würde die automatisch vergebenen Raw Values vorhandener Cases ändern.
`build.sh` prüft jede Patchstelle hart und verwirft anschließend die
CodeEditSourceEditor-Buildprodukte.

**Regressionen:** Tokenizer-/Provider-Tests prüfen Kategorie, Kollision,
Refresh und Theme-Mapping. `./selftest.sh highlight4d` beobachtet
Komponentenmethode, Projektmethode und Befehl im echten TextStorage in Hell
und Dunkel. `./selftest.sh completion4d` übernimmt eine Shared-Component per
echtem Typeahead-Doppelklick und prüft Farbe sowie Font erst am eingefügten
Text.

### F.26 Aktuelle Zeile und Textauswahl sind zwei getrennte Ebenen (2026-08-05)

`TextSelectionManager.drawSelections` zeichnete upstream entweder den
Hintergrund einer leeren Cursorzeile **oder** die Rechtecke einer nichtleeren
Auswahl. Sobald Fastra einen Suchtreffer selektierte, verschwand dadurch die
aktuelle Zeile. Der Gutter wiederholte dieselbe Einschränkung. Ein schlichtes
Entfernen der `isEmpty`-Prüfung ist falsch: Eine Rechteckauswahl besteht aus
mehreren Ranges und würde dann jede ihrer Zeilen als „aktuell“ einfärben;
mehrzeilige Auswahlen könnten ebenfalls uneindeutig werden.

**Fix (Patch 4y in `build.sh`):** `fastraHighlightedLineOffsets` trennt die
Zeilenebene von den Auswahlrechtecken. Mehrere leere Cursor markieren weiter
ihre jeweiligen Zeilen. Existiert mindestens eine echte Auswahl, liefert nur
die primäre (letzte) Range eine aktuelle Zeile; bei Tastaturauswahl bestimmt
der Gegenpol des `pivot` die bewegte Kante. Textfläche und Gutter verwenden
dieselbe Liste. Die Auswahlrechtecke werden danach weiterhin vollständig
gezeichnet.

**Regression:** `SoftWrapLayoutTests.selectedRangesKeepOneCurrentLine` prüft
eine rechteckartige Mehrfachauswahl, mehrere leere Cursor und eine rückwärts
aufgezogene Auswahl direkt am gepatchten `TextSelectionManager`.

### F.27 Fließtext darf nicht die Einrückungsregeln von Quellcode erben (2026-08-11)

CodeEditSourceEditor verwendete `TextualIndenter.basicPatterns` für jede
Sprache außer Python und Ruby. Damit galt eine `.txt`-Zeile wie `(1,5) …` als
geöffneter Klammerblock und Return fügte vier Leerzeichen ein. Entfernte man
diese von Hand und drückte erneut Return, übersprang der voreingestellte
Referenzzeilen-Filter die leere Zeile, fand wieder den Klammertext und stellte
die Einrückung erneut her.

**Fix (Patch 4z2 in `build.sh`):** Reiner Text und Markdown bekommen keine
Code-Klammermuster. Der Referenzfilter akzeptiert auch die unmittelbare leere
Vorzeile, damit sie die Einrückung bewusst auf null zurücksetzt. Echte
Code-Sprachen behalten ihre bisherigen Regeln.

**Regression:** `./selftest.sh mdindent` lädt eine `.txt`-Fixture mit dem
entscheidenden `(1,5)`-Präfix in den gepackten Editor und prüft Return sowohl
direkt als auch nach dem manuellen Entfernen einer etwaigen Einrückung.

### F.28 Ein externer Drop braucht die TextView als Drag-Ziel (2026-08-11)

SwiftUIs `onDrop` liefert `NSItemProvider`, aber weder die laufende
Textposition noch kontinuierliche Randbewegungen. Ein Bild konnte daher nur an
der schon vorher vorhandenen Einfügemarke landen; eine sichtbare Drop-Marke und
stationärer Autoscroll waren auf dieser Ebene nicht implementierbar.

**Fix (Patch 4z3 in `build.sh`):** Die echte CodeEditTextView routet von Fastra
akzeptierte externe Pasteboards vor ihrem normalen Text-Drag. Sie berechnet den
Offset aus jeder `NSDraggingInfo`-Position, zeichnet dort den vorhandenen
CodeEdit-Cursor und scrollt mit einem kurzen Timer weiter, solange die Maus am
oberen oder unteren Viewportrand steht. Beim Loslassen setzt sie erst die
Textauswahl auf diesen Offset und ruft dann den Markdown-Assistenten.
Ein Fastra-Tab bietet für andere Apps zusätzlich eine Datei-URL an. Der
Tab-Pasteboard-Typ sperrt deshalb im Markdown-Quelltext auch CodeEdits
Standardpfad, der Datei-URLs als Text annimmt.

**Regression:** `./selftest.sh mddropcursor` prüft, dass Markdown-Quelltext
und visueller Markdown-Editor den Tab-Typ trotz Datei-URL abweisen. Mit
einer externen Bilddatei verlangt der Test einen sichtbaren Cursor,
messbaren Autoscroll und den Link exakt am Drop-Offset.

### F.29 Eine Megazeile darf weder CoreText noch den Highlighter besitzen (2026-08-12)

Eine 4,36-MB-Textdatei mit nur einer logischen Zeile blockierte den Editor an
mehreren voneinander unabhängigen Stellen. Soft Wrap erzeugte tausende
Umbruchfragmente. Ohne Soft Wrap baute CoreText die gesamte Zeile als ein
einziges `CTLine` auf. CodeEditSourceEditor wiederholte das Layout beim
erstmaligen Anwenden bereits gesetzter Insets und Attribute. Schließlich
meldete `visibleTextRange` horizontal die ganze logische Zeile, sodass der
Highlighter auch unsichtbare Millionen Zeichen einplante; ein Sprachwechsel
entfernte alte Attribute synchron im ganzen Dokument.

**Fix (Patches 4z4–4z12 in `build.sh`):** Soft Wrap bleibt eingeschaltet und
frei schaltbar. CodeEditTextView hält das vollständige Fragmentmodell für
exaktes Scrollen, erzeugt aber nur Fragment-Views des sichtbaren Ausschnitts.
Ungebrochene Megazeilen werden intern an sicheren Unicode-Grenzen in
16-KiB-`CTLine`s portioniert, lange alphanumerische Tokens ohne zeichenweise
Substring-Suche umbrochen und nur im Grafik-Ausschnitt gezeichnet. Beim ersten
Layout geht die dokumentweite Zeile direkt vom Textspeicher an CoreText, statt
dreimal vollständig als `NSAttributedString` kopiert und von AppKit repariert
zu werden. Die Anfangskonfiguration wird vor dem Einhängen der TextView
angewandt. Das Fenster-Einhängen und eine gleichzeitig eintreffende
Viewport-Benachrichtigung lösen keine Voll-Layouts mit einer provisorischen
Breite mehr aus. Text, Attribute und Insets treffen beim SwiftUI-Aufbau in
mehreren unmittelbar aufeinanderfolgenden Aktualisierungen ein; ein kurzer
fenstergebundener Aufschub bündelt sie vor dem ersten Umbruch, statt dieselbe
Megazeile mehrfach im selben Main-Runloop-Durchlauf auszulegen. Normales
Scrollen und spätere Layouts bleiben unmittelbar. Sichtbare Bereiche bleiben
horizontal und zwischen logischen Zeilen getrennt, und der Sprachwechsel setzt
nur dort Attribute zurück. Patch 4z11 ersetzt die einzelne Zufalls-UUID jedes
Umbruchfragments durch eine erst beim Typeset erzeugte UUID pro logischer
Zeile und einen fortlaufenden Fragmentindex. Die zusammengesetzte Kennung bleibt
für View-Reuse eindeutig, spart bei der 4,36-MB-Megazeile aber rund 50.000
Zufallszahl-Aufrufe im ersten Main-Thread-Layout. Patch 4z12 verwendet für
intern erzeugten Klartext ein kleines Objective-C-`NSTextStorage`-Backing,
das die von CodeEditSourceEditor vollständig gesetzten Schrift- und
Farbattribute als sofort gültig meldet. Dadurch durchsucht AppKit nicht beim
ersten CoreText-Aufbau die gesamte Megazeile erneut. Die Objective-C-Fassung
ist bewusst gewählt: Dieselbe dünne Weiterleitung in unoptimiertem Swift ließ
die Debug-Regressionstests von unter einer Sekunde auf rund sechs Sekunden
steigen. Extern übergebene Textspeicher behalten AppKits bisherigen Pfad.

Der App-Ladepfad muss dieselbe Arbeit ebenfalls begrenzen: `Workspace.loadFile`
publiziert den fertig aufgebauten Tab einmal statt Feld für Feld, eng
aufeinanderfolgende Footer-Statistiken werden abgebrochen und in einem
String-Durchlauf neu berechnet. Solange die Suchmaske geschlossen ist, darf ein
Tabwechsel keine gespeicherte Suchanfrage über den neuen Gesamttext starten.

**Regression:** `DifficultDocumentCorpusTests` erzeugt TXT, JSON, XML, CSV und
Markdown mit jeweils exakt 4.357.697 Byte aus einem ungültigen synthetischen
Base64-artigen Muster. Die Tests begrenzen Laden, vollständigen Editoraufbau,
Layout, JSON-Sprachwechsel, echte tree-sitter-Abfrage sowie JSON-/XML-
Formatierung. `LongLineEditorPerformanceTests` prüft zusätzlich View-Anzahl,
horizontal sichtbaren Bereich, Zeichendauer und Unicode-Grenzen der internen
Portionen. `./selftest.sh loadperf` erzeugt prozedural eine ebenso große
`.txt`-Megazeile, merkt dafür wie im realen Problemfall JSON und misst den
Main-Thread-Herzschlag durch den vollständigen `Workspace`-, SwiftUI- und
CodeEdit-Aufbau bis eine Sekunde nach dem sichtbaren Editor. Zusätzlich müssen
der echte Editor automatisch sichtbare Fragment-Views, Soft Wrap am
Fensterrand, mehrere Umbruchfragmente und keinen horizontalen Scrollbalken
melden. Erst danach darf der Test selbst ein Kontrolllayout auslösen. Der
10-ms-Herzschlag reduziert die Messphasen-Unschärfe, ohne die 250-ms-Grenze zu
lockern. Die Fixture-Dateien entstehen nur im Test und liegen nicht im Repo.

### F.30 Der Auswahl-Anker überlebt Edits und vergiftet die nächste Shift-Auswahl (2026-08-24)

Beleg: Absturz mit Datenverlust im Arbeitsbetrieb, Crash-Report vom
2026-08-24 — SIGTRAP in `CEUndoManager.registerMutation` mit „CFString cannot
be created from a negative number of bytes", ausgelöst durch einen ganz
normalen Tastendruck.

`TextSelection.pivot` ist der feste Anker, um den Shift+Pfeil eine Auswahl
dreht. Upstream setzt ihn nur beim ersten Shift-Schritt (`pivot == nil`) und
verwirft ihn nie wieder: `didReplaceCharacters` verschiebt nach einem Edit
nur die Range, der Anker bleibt auf dem alten Text stehen. Nach einem
Backspace zeigt er dadurch rechts neben den Cursor. Das nächste Shift+→
landet in `updateSelectionRange` im Schrumpf-Zweig (`pivot > location`,
`length -= range.length`) und rechnet aus der leeren Auswahl `{9, 0}` den
Bereich `{10, -1}` aus.

Die negative Länge fällt durch alle Bereichs-Wächter des Pakets: Sowohl
`substring(from:)` (TextStory) als auch die `setSelectedRange(s)`-Prüfungen
testen nur `location ≥ 0` und `max ≤ length` — bei negativer Länge liegt
`max` unter `location`, beides geht auf. Erst `-[NSString substringWithRange:]`
reicht die Länge als CFRange an CoreFoundation weiter, und die App bricht ab.
Ein Bereichs-Wächter ist also erst vollständig mit `length >= 0`.

Fix (build.sh 4z14, drei Schichten): `didReplaceCharacters` setzt den Anker
jedes betroffenen Selektionsobjekts auf `nil` (die nächste Shift-Auswahl
beginnt am aktuellen Cursor — das ist auch das erwartete Verhalten);
`replaceCharacters` überspringt korrupte Bereiche, statt sie dem
Undo-Manager zu reichen; beide Auswahl-Setter weisen negative Längen ab.

**Regression:** `StaleSelectionPivotTests` spielt das Nutzer-Szenario
Shift-Auswahl → Backspace → Shift+→ → Tippen über die öffentlichen APIs
durch; gegen den unkorrigierten Stand starb der Testprozess mit Signal 5.

### F.31 Suchauswahl beim Tabwechsel vollständig erhalten (2026-09-28)

Eine `CursorPosition` kann ausschließlich Zeile und Spalte enthalten; ihre
`range` ist dann `NSNotFound`. Der SourceEditor verwirft beim Anwenden eines
externen Sprungs seine eigene Rückmeldung während `isUpdatingFromRepresentable`.
Deshalb wird das Binding nicht zwingend nachträglich um die aufgelöste Range
ergänzt. Die Tab-Merkfunktion darf nicht nur `.range` speichern und daraus eine
neue Position bauen: Dabei gehen die gültigen Zeilen-/Spaltenwerte verloren.
`EditorCursorMemory` bewahrt jetzt die vollständigen Positionen.

Zusätzlich war der für Patch 4c-2 verwendete Upstream-Resolver fehlerhaft:
Er addierte die 1-basierte Spalte ohne Abzug von 1 und behandelte das absolute
Zeilenende als Auswahl-Länge. Bei späten Treffern reichte diese Range über das
Dokument hinaus. `compactMap` entfernte die unauflösbare Position; verglichen
mit einem Editor ohne Auswahl ergab sich `[] == []`, und der Sprung unterblieb.
Bei auflösbaren, aber falschen Ranges feuerte der Vergleich dagegen erneut und
konnte die Ansicht nach einer zunächst erfolgreichen Wiederherstellung wegziehen.
Patch 4c-3 löst beide Endpunkte auf und bildet die Länge aus ihrer Differenz.

Beide Fehler sind getrennt negativ belegt: Der neue Fensterlauf
`tabsearchmemory` verlor ohne den Merk-Fix beim ersten Rückwechsel die Auswahl;
`cursorResolutionMatchesAppliedSelection` meldete am ungepatchten Resolver
falsche Ranges und einen unauflösbaren späten Treffer. Die bisherigen Tests
setzten absolute Ranges oder wechselten nur einmal in einen neuen Tab. Die
fehlende Folge „suchen, springen, mehrfach per Maus wechseln“ ist jetzt Teil
der Standardsuite; die echte Auswahl und Scrollposition werden nach jedem
Wechsel gemessen, ohne sie dabei selbst wiederherzustellen.

Die wiederholte Mausfolge deckte außerdem einen unabhängigen Scrollfehler auf:
`restoreScrollOffset` las direkt nach `scroll(to:)` das eigene Ziel zurück und
beendete sich. Das Protokoll zeigte y=14027 bei ausreichender Dokumenthöhe,
anschließend stand die Ansicht dauerhaft bei 0, während die Auswahl korrekt
blieb. Zwei Gegenproben verloren den Ausschnitt nach 38 bzw. 44 Wechseln.
Die Wiederherstellung prüft jetzt vor einem erneuten Schreibzugriff, ob das Ziel
zwei spätere Durchläufe überstanden hat. Sie bleibt zeitlich begrenzt; ein neuer
Suchsprung oder ein anderes Dokument bricht sie weiterhin ab. Der Fensterlauf
prüft 48 Wechsel und einen Nachlauf pro Wechsel. Eine Erfolgsmessung unmittelbar
nach der eigenen Korrektur hätte auch diesen Fehler verdeckt.

### F.32 Zeichenmarkierungen brauchen laufende Konfigurationspflege (2026-10-10)

CodeEditSourceEditor aktualisierte den `InvisibleCharactersCoordinator` nur
mit den drei Zeichenschaltern. Thema, Schrift und Einrückungsbreite blieben auf
dem Anfangsstand. Beim Wechsel von hell nach dunkel wurden schwarze Markierungen
auf dunklem Grund nahezu unsichtbar; Schriftzoom konnte Text und Markierungen
auseinanderlaufen lassen. Ein Optionswechsel forderte außerdem kein Neuzeichnen
bereits vorhandener Fragment-Views an.

Patch 4z23 synchronisiert diese Werte zentral nach dem Konfigurationsabgleich,
leert den Stilcache und invalidiert die Fragment-Views. Die Prüfung misst die
wirklichen Ersatzfarben und Schriftgrößen sowie die Betonung nach einer geänderten
Einrückungsbreite. Fensteraufnahmen prüfen zusätzlich den Themenwechsel.

### F.33 Editor-Neuaufbau darf den Undo-Verlauf nicht besitzen (2026-10-12)

Suchen/Ersetzen aktualisierte das Modell und erzeugte den Editor über
`editorReloadNonce` neu. Der neue CodeEdit-Editor hatte einen leeren Undo-Verlauf:
Weder die Ersetzung noch frühere Eingaben waren zurücknehmbar. Tabwechsel hatten
dieselbe Wirkung. Ein persistenter Manager allein genügt nicht:
`SourceEditor.makeNSViewController` ruft nach dem Controller-Aufbau `setText` auf,
und dieses leert den bereits angebundenen Manager erneut.

Der Verlauf liegt deshalb am Dokument. Patch 4z24 bindet ihn erst nach `setText`
an. Programmatische Ersetzungen registrieren einen eigenen inversen Schritt,
auch bei unsichtbaren Tabs. Native Eingaben melden ihren Text getrennt zurück,
damit beim nächsten Rendern kein zweiter Schritt entsteht. Dokumentidentität
und Reload-Generation schützen vor Rückmeldungen eines abgebauten Editors.

`SearchUndoTests` prüft Zwischenstände, Undo/Redo und wiederholte Neuaufbauten;
ohne die Editor-Anbindung scheitern Einzel- und Alle-Ersetzen tatsächlich an
`canUndo`. Der Fenster-Test `searchundo` ergänzt echte Command-Z-Tastendrücke
und Wiederholen über die Responder-Kette.

### F.34 Asynchrones Bild-Undo braucht eine getrennte Textphase (2026-10-13)

`CodeEditTextView.replaceCharacters` ignoriert Änderungen, wenn `isEditable`
falsch ist. Wird der Editor schon vor der Undo-Textänderung gesperrt, verschwinden
zwar die Bilddateien, der Bildlink bleibt aber im Dokument. Undo ändert deshalb
zuerst den Text und sperrt danach für die Dateiaktion. Redo stellt zunächst die
Dateien wieder her und gibt den Editor vor seiner Textänderung frei.

Ein laufender Undo-Auftrag hält seine Gruppe außerhalb des normalen Stacks.
`clearStack` muss deshalb zusätzlich eine Generation erhöhen; die verspätete
Completion darf die vorherige Gruppe sonst wieder als Redo einsetzen.

WebKit benötigt ebenfalls kurz einen editierbaren Bereich, um eine fehlgeschlagene
Bildaktion mit `execCommand` zurückzunehmen. Danach werden Rückgabewert und der
vollständige serialisierte Text geprüft. Die erste Bildzustandsprüfung startet mit
den tatsächlich geladenen Bild-IDs; ein leerer Anfangswert übersieht das sofortige
Entfernen aller bereits vorhandenen Bilder. Die Regressionstests halten die
Datei-Queue gezielt an und prüfen den echten Editor während dieser Zwischenzustände.

### F.35 Bildverläufe bleiben an ihren Herkunftsordner gebunden (2026-10-14)

Nach Einfügen, Speichern, Undo und „Speichern unter“ bleibt das ursprüngliche
Markdown-Dokument auf der Platte bestehen. Seine Bildverweise müssen weiterhin
zählen. Der Herkunftsordner folgt deshalb dem gebundenen Verzeichnisdeskriptor,
nicht dem neuen Tabpfad; das übersteht auch Finder-Umbenennungen.

Das Verwerfen alter Bildaktionen beginnt erst nach Übernahme der neuen Tab-URL.
Vorher würde der offene Tab seine ungesicherte Herkunftskopie weiterhin als
verwendet schützen, obwohl die neue Datei bereits ihre eigene Kopie besitzt.
Bei einem anderen Zielordner beginnt der Markdown-Verlauf neu: Auch ein reiner
Text-Undo könnte sonst einen inzwischen nicht mehr mitkopierten relativen
Bildpfad in die neue Datei einfügen. Die Regressionen prüfen beide Editorarten,
gespeicherte und ungespeicherte Einfügungen, einen verschobenen Herkunftsordner
sowie das normale Speichern einer Linkentfernung im ursprünglichen Dokument.

### F.36 Beenden-Proben brauchen den echten Ereignisweg (2026-10-14)

Ein direktes `NSApp.terminate` in einem Main-Queue-Callback hält diesen Callback
bis zum Ende von AppKits Beenden-Schleife offen. Die Main-Queue kann ihre eigenen
asynchronen Datei-Completions dann nicht bedienen. Der Quit-Selbsttest sendet
deshalb Command-Q durch die Ereigniswarteschlange. Ein lokaler Ereignisbeobachter
gibt erst beim zugestellten Tastendruck den absichtlich angehaltenen Undo-Auftrag
frei; der echte Beenden-Hook muss anschließend alle Dateiaktionen abschließen.

### Verspätete Syntaxfarben brauchen aktuelle Speichergrenzen (2026-10-16)

Bei einer parallelen Editor-/Markdown-Regression brach `ImmediateAttributeTextStorage`
in `Highlighter.styleContainerDidUpdate` mit einem zu langen Attributbereich ab.
Der gleiche Umfang bestand seriell. Ein deterministischer Regressionstest bildet
den bereits berechneten Stilbereich einer längeren Fassung mit einem inzwischen
gekürzten Textspeicher nach. Auch eine Kürzung im Theme-Provider darf den unmittelbar
folgenden Schreibbereich nicht mehr entwerten.

Patch 4z26 begrenzt zuerst den angefragten Bereich und anschließend jeden tatsächlichen
Attributschreibvorgang an der aktuellen Speicherlänge. Er bindet `beginEditing` und
`endEditing` an dasselbe Speicherobjekt. Die Selbstprüfung im Patch schützt seinen
vollständigen Anker; `HighlightStyleBoundsTests` prüft echte Attributschreibvorgänge,
Unicode und ungültige Startpositionen.

### Gemeinsamer Textspeicher und lokale Syntaxfarben (2026-10-19)

Jeder Ausschnitt besitzt eigene gültige Highlight-Bereiche. Setzt ein
Theme-Wechsel die Attribute des gesamten gemeinsamen Textspeichers zurück,
verliert der andere Ausschnitt seine Farben, obwohl dessen Highlighter die
Bereiche weiter als gültig betrachtet. Ein reiner Textspeicher-Test findet
diese Darstellungsabweichung nicht zuverlässig.

Patch 4z28 setzt deshalb nur die tatsächlich sichtbaren Altattribute des
jeweiligen Ausschnitts zurück und begrenzt jeden Bereich an der aktuellen
Speicherlänge. `splitHostHighlightsBothViewports` prüft einen echten SwiftUI-Split
mit gemischten Zeilenenden und die Farben der gezeichneten CoreText-Zeilen beim
Wechsel von hell nach dunkel und zurück. Vor der Korrektur waren beide Wechsel
rot, danach bestanden sie unverändert.

### Controller-View erst nach Anschluss des Textspeichers laden (2026-10-19)

`SourceEditor.makeNSViewController` erzeugt zuerst den Controller und ruft dabei
`prepareCoordinator` auf. Erst danach schließt er den übergebenen Textspeicher
an. Ein Zugriff auf `controller.view` im vorbereitenden Coordinator lädt schon
die Minimap am anfänglichen leeren Speicher; der Editor erhält anschließend
den richtigen Inhalt, die Minimap bleibt leer. Die Begrenzung der Pane deshalb
in `controllerDidAppear` setzen. Die echte SwiftUI-Host-Probe
`splitHostMinimapsFollowSharedStorage` war davor mit vier Abweichungen rot und
ist danach grün; der native `softwrapindent` bleibt die Bedienungsregression.

### Fokus nach Wiederöffnen und virtualisierte Trefferzeilen (2026-10-19)

Eine bedingt montierte SwiftUI-Suchleiste darf beim erneuten Öffnen nicht nur
noch einmal `FocusState = true` setzen. Der bisherige Feldeditor kann noch als
First Responder eingetragen sein, während das neue Feld keinen eigenen Editor
besitzt. Den Zustand beim Schließen zurücksetzen und den Fokus nach der Montage
neu anfordern; Suchauftrag und Dokument begrenzen die verzögerte Rückgabe.
`mdvisualfind` prüft das `currentEditor()` des konkreten Suchfelds, echte Eingabe
gegen dessen tatsächliche Auswahl und anschließend Escape. Ein beliebiger
Feldeditor oder ein erfolgreicher erster Aufruf belegt diesen Lebenszyklus nicht.

Die Suchtrefferliste ist virtualisiert. Zusätzliche Freigabecontrols verkleinern
ihren sichtbaren Ausschnitt; schon der zweite Treffer kann noch keine native
Zeile besitzen. `mdsearchnavigation` scrollt deshalb die echte Ergebnisliste,
prüft den Offset und sucht erst danach den Zielmarker. Auf den Marker zu warten
und erst anschließend zu scrollen kann bei gültiger Trefferkennung nie gelingen.


### Geschützte neue WebKit-Atome müssen vollständig rückgängig machbar bleiben (2026-10-19)

HTML für eine visuelle Einfügung kann opake Platzhalter für nicht ausgeführtes
HTML enthalten. Steht `contenteditable=false` schon im an `execCommand` übergebenen
HTML, lässt WebKits Undo Teile dieser neu eingefügten Atome stehen. Der Einfügepfad
entfernt diese Attribute deshalb vor dem nativen Schritt; `exec` schützt die
entstandenen Atome unmittelbar danach wieder. Die Regression fügt unter anderem
Script- und Ereignisattribute als inaktive Quelle ein, prüft fehlende Ausführung
und danach den exakten Originaltext nach Undo sowie einen vollständigen Redo-/
Undo-Zyklus. Eine reine Kontrolle auf nicht ausgeführtes JavaScript reicht nicht.


## Dokumentidentität in verzögerten Editoraktionen

Ein Tabplatz und identischer Text belegen keine Dokumentidentität. Beim
SwiftUI-Neuaufbau bleibt die vorige native Textansicht kurz montiert; globale
Befehle müssen ihre registrierte Dokument-ID zusätzlich zur Fensterzuordnung
prüfen. `CrossPackageIntegrationTests.snippetDuringTabTransition` belegt den
Fehler auch bei wiederverwendetem Tabplatz und prüft danach frisches Einfügen
und Undo.

Dasselbe gilt nach dem Start einer WebKit-Aktion: Die erste Bookmark-Prüfung
reicht nicht. `MarkdownVisualCoordinator` bindet geladene Seiten und jede
schreibende asynchrone Rückmeldung an die Dokument-ID. Sonst kann eine späte
Einfügung einen neuen Inhalt im selben Tabplatz überschreiben, obwohl dessen
Ausgangstext identisch ist. Wächter:
`MarkdownVisualTests.snippetInFlightReusedDocument`.

Die Formelvorverarbeitung darf bei fehlenden Schlussmarkern nicht für jeden
Anfang den gesamten Rest erneut durchsuchen. Indizierte Schlussmarker erhalten
die bestehende Syntax; Tokenersetzungen laufen einmal vorwärts. Die
Regressionen in `MarkdownMathTests` vergleichen gemischte Marker mit der
bisherigen Syntax und prüfen große Eingaben, Abbruch und Quellzeilen.

Ein UTF-8-Elementvergleich über `NSTextStorage.string` kann wegen dessen
NSString-Backing einen großen unveränderten Text bei jedem SwiftUI-Aufbau
zeichenweise durchlaufen. Der literale NSString-Vergleich erhält exakte
Unicode-Schreibweisen, NUL und Zeilenenden ohne diese Zusatzkosten.
Auch der Undo-Abgleich erhält nach nativen Eingaben einen NSString-String.
Derselbe literale Vergleich verhindert dort erneut den vollständigen
UTF-8-Durchlauf beim SwiftUI-Neuaufbau.
`DocumentTextStorageTests` schützt Speicheridentität, Undo-Verlauf und diese Unterschiede;
`loadperf` bleibt die native Hauptthread-Abnahme mit unveränderter Grenze.

## Metadatenübernahme und Statuszeit beim sicheren Speichern

Beim nativen Speichern kann allein die Statuszeit (`ctime`) der verdrängten
Datei während der Metadatenübernahme wechseln. `AtomicFileCommit` prüft dann
den gebundenen Inhalt erneut und übernimmt die aktuellen Metadaten genau
einmal vollständig. Inhaltsänderungen, eine andere Identität oder ein erneut
instabiler Stand bleiben ein Konflikt mit Rücktausch. Die reine ctime-Abweichung
darf weder pauschal ignoriert noch ohne Inhaltsprüfung als Fremdänderung gelten.
Bestätigter Produktpfad: `AtomicFileCommit.swift`, Metadaten-Schleife; Stand
2026-10-28.

## Asynchrone Parserantworten und sehr lange JSON-Zeilen (2026-11-13)

`TreeSitterClient.applyEdit` muss auch erfolgreiche asynchrone Antworten auf
Main zustellen. Der Parser darf im Hintergrund arbeiten; sein Callback verändert
jedoch `HighlightProviderState.validSet` und `pendingSet`. Ein direkter Aufruf
auf dem Parser-Executor konkurriert mit dem UI-Thread. Im Absturzbericht nach
wiederholtem Einfügen großer JSON-Objekte wurde eine Heap-Beschädigung in genau
diesem `IndexSet`-Pfad entdeckt. Patch 4z30 und `AsyncHighlightEditTests` schützen
die Thread-Grenze unabhängig vom zufälligen Auftreten einer Speicherbeschädigung.

View-Virtualisierung allein begrenzt große Einzelzeilen nicht: Ein vollständiger
Umbruch kann weiterhin Millionen CoreText-Objekte erzeugen. Patch 4z31 behält bei
geprüfter Festbreitengeometrie nur Bereichs- und Höhenangaben; Glyphen entstehen
für benötigte Ausschnitte. Farbänderungen erhalten die Geometrie, Metrikänderungen
bauen sie neu auf. Nach Änderungen vor einer wiederverwendeten logischen Zeile
muss die Quelle ihren neuen Dokumentanfang übernehmen. Komplexes Unicode und
andere Metriken bleiben beim regulären CoreText-Pfad.

Der gemeinsame Dokument-Speicher benötigt bereits beim Anlegen die konfigurierte
Editor-Schrift. `fastraMakeTextStorage` ohne Attribute verwendete proportionale
Systemschrift 12; der sichtbare Highlighter ergänzte später Monospace 13 nur in
Teilbereichen. Die gemischte Metrik umging den Festzellenpfad. Ein direkt mit Text
erzeugter Controller bestand die Langzeilentests trotzdem, weil dessen Initializer
bereits die richtige Schrift verwendete. `SharedSourceLayoutTests` prüft daher den
tatsächlichen Anschluss eines persistenten Speichers an einen leeren Controller.

`fixesAttributesLazily = false` verhindert AppKits Attributkorrektur nicht,
sondern führt sie sofort aus. Nach einer Syntaxrückmeldung durchsuchte
`NSTextStorage.endEditing` deshalb immer wieder eine vollständige JSON-Megazeile
nach Absatzgrenzen. Der interne `ImmediateAttributeTextStorage` überschreibt
`fixAttributesInRange` ohne erneute Korrektur; seine vollständigen Attribute
gehören dem Editor. Editing- und Delegate-Benachrichtigungen bleiben erhalten.
`ImmediateAttributeStorageTests` beobachtet die tatsächlichen Absatzaufrufe und
Edit-Meldungen, statt nur das Lazy-Flag abzufragen. Unicode-Fallback und Umbruch
werden zusätzlich von den realen CoreText-Layouttests geprüft.

Beim Einschalten von Soft Wrap bleiben die alten ungebrochenen Fragmente bis
zum nächsten Layout kurz erhalten. `.greatestFiniteMagnitude` ist endlich;
`isFinite` allein erkennt diesen alten Zustand deshalb nicht. Eine sichtbare
Fragment-Range setzt die aktuell passende Layoutbreite voraus. Die Minimap
begrenzt verifizierte Festzellen immer anhand ihrer tatsächlichen Geometrie,
auch wenn der Umbruchschalter bereits umgestellt wurde. Andernfalls entstanden
bei 100 MB rund 24.400 Highlight-Aufträge, deren wartende Tasks den Hintergrund
mit wiederholter Queue-Abfrage belasteten. Die Regression liest die Bereiche
bewusst vor dem nächsten Layout nach einem echten Umbruchwechsel.

Eine Dokumenttransformation darf keine vorübergehende EOF-Auswahl melden,
bevor sie ihre stabile Auswahl setzt. Der Auswahl-Observer startete dort die
dekorative Klammerhervorhebung gegen den noch oben stehenden Viewport und
durchsuchte die gesamte Megazeile über Graphem-Substrings. Die Transformation
setzt ihre Auswahl nun gebündelt. Patch 4z36 schützt zusätzlich echte
Cursorsprünge vor dieser veralteten Suchspanne, ohne die Grenzen innerhalb
des sichtbaren Viewports zu verändern. Der verzögerte Aktivitätshinweis besitzt
einen dauerhaften Host; die native Prüfung wartet auf seinen sichtbaren Marker
statt nur auf Zeit seit dem Beginn der Berechnung.

Die Minimap ist ein eigener Verbraucher. Ihre Darstellung und Syntaxbereiche
dürfen keine vollständige Megazeile zurück in den sichtbaren Bereich ziehen.
Horizontale Bereichssuche per binärer Suche ist nur bei geprüften monotonen
Festzellen gültig; bei bidirektionalem Text können logische Zeichenindizes in
umgekehrter visueller Reihenfolge liegen. Die Regressionen prüfen deshalb auch
Hebräisch, Emoji und kombinierte Zeichen. Die Minimap wird zudem vor dem Anschluss
des Textfelds an seine ScrollView erzeugt: Scroll-Beobachter brauchen einen
erneuten, idempotenten Aufbau nach diesem Anschluss.

`setSelectedRange` muss neben den Cursor-Views auch die Textfläche invalidieren.
Andernfalls ist die Auswahl korrekt gespeichert, erscheint aber erst nach einem
Fensterwechsel. Patch 4z29 und `BracketSelectionTests` prüfen diesen Unterschied.

## Leerer Editor nach dem Löschen führender Leerzeilen (2026-11-30)

Nach Ausschneiden, Einfügen und Backspace lieferte der Textspeicher weiterhin
alle 34 Zeilen. Die Suche nach der obersten sichtbaren Zeile bei y = 0 lieferte
jedoch keinen Treffer. Beim Entfernen von Baumknoten blieb in der aufsummierten
Höhe eines inzwischen leeren linken Teilbaums ein positiver Rundungsrest.
Der Zeichenlauf übersprang dadurch Text und Zeilennummern im ganzen Fenster.
Auch mitten im Dokument konnte eine Suche genau am berechneten Zeilenanfang
die vorhergehende Zeile treffen.

Patch 4z37 berechnet Zeilenanfänge für Y-Koordinaten, Zeilennummern und
UTF-16-Offsets vom selben Teilbaumursprung aus. Die Höhensuche liefert die
letzte Zeile, deren Anfang am oder vor dem gesuchten Punkt liegt. Editor,
Umbruchfragmente und Minimap verwenden dafür denselben Baum.
`cutPasteDeleteBlankLinesKeepsEditorVisible` prüft nach der Eingabefolge den
Text, sichtbare Fragment-Views und die im Fenster gezeichneten Zeilennummern.
`fractionalLineBoundariesAfterDeletion` prüft auch den unmittelbar vor und
nach jeder Grenze darstellbaren Punkt.

## Diff-Umbruch: Textbreite gehört zur SwiftUI-Messung

SwiftUI kann eine native Diff-Zeile mit mehreren Breiten messen, bevor ihr
endgültiger Rahmen feststeht. `widthTracksTextView` und eine zusätzliche
Breitenzuweisung aus `updateNSView` banden den Textcontainer währenddessen an
den alten Rahmen. Nach einem Fensterwechsel blieb die äußere Zelle 22 pt hoch,
während der Text darin mehrere Zeilen brauchte und abgeschnitten wurde.
`DiffSelectableText.sizeThatFits` besitzt deshalb allein die Containerbreite;
die automatische AppKit-Breitenverfolgung bleibt aus. Das betrifft den
geteilten Renderer für Git-, Datei- und eingebettete Übernahmevergleiche.

`DiffWrapLayoutTests` prüft nach Laden, Breiten- und Umbruchwechseln den realen
Textbereich gegen den Zellrahmen im vollständigen Dokumentfenster. Die bisherige
Messung nur an `NSTextView.bounds` bestand trotz des Fehlers: Eine hohe native
Textansicht kann in einer zu niedrigen SwiftUI-Zelle liegen.

## Suchfenster behält Tastaturfokus bei Treffersprüngen (2026-07-14)

Wird beim Treffersprung das Dokumentfenster zum Key Window gemacht, während das
schwebende Suchfenster sichtbar im Vordergrund bleibt, ersetzt ein zweites
Return den selektierten Treffer im Dokument. Solange das Suchfenster geöffnet
ist, behält es den Tastaturfokus; die Treffernavigation scrollt und selektiert
nur im Dokument, abgesichert durch die Selbsttests `navmatch` und `multisearch`.

## SwiftUI-Hosting überschreibt ⌘N-Fensterrahmen nach Layout (2026-07-17)

Bei macOS-Dokumentfenstern mit SwiftUI-Hosting genügt
`NSHostingController.sizingOptions = []` allein nicht, um den für ⌘N
übernommenen Fensterrahmen gegen SwiftUIs spätes Zurücksetzen auf die fitting
size zu schützen. Den vorgesehenen `NSWindow.frame` nach dem ersten
Key-/Layout-Zyklus einmalig wiederherstellen und im gepackten App-Bundle über
`-selftest newwindow` prüfen.

## Schließen-Button in SwiftUI-Tabs nicht verschachteln (2026-07-20)

In SwiftUI-Tabs darf der Schließen-Button nicht in den Tab-Auswahlbutton
verschachtelt werden, weil sonst der Hover-Zustand abbrechen kann, während der
Zeiger auf dem sichtbaren X steht. Auswahl- und Schließen-Fläche als Geschwister
mit mindestens 22×22 pt Klickfläche und eigenem Hover-Zustand anlegen;
`tabclosehit` prüft das Schließen inaktiver Tabs per Randklick ohne Wechsel des
aktiven Tabs.

## cmark-Quellbereich hinter Markdown-Listen (2026-07-21)

cmark dehnt den Quellbereich des letzten Listenabsatzes über nachfolgende reine
ASCII-Leerzeichenzeilen aus. Sichtbare Leerzeilen nach einer Liste müssen in
Quellreihenfolge hinter dem gesamten Listenblock eingefügt werden, damit sie
weder verschluckt werden noch einen leeren Aufzählungspunkt erzeugen;
WKWebView-Tests müssen die Zeilenhöhe gezielt hinter einer Liste messen.

## Synthetische AppKit-Drags können das Tastenbit verlieren

Ein synthetischer AppKit-Tabellendrag kann in WebKit beim `mousedown` das
Primärtastenbit liefern und bei fortlaufendem `mousemove` `buttons: 0` melden.
`mouseDragHadButtons` wird erst bei einer Bewegung mit gesetztem Primärtastenbit
gesetzt. Diese gemischte Ereignisfolge bei Änderungen am Rand-Scrollen prüfen.

## WYSIWYG-SaveCheck: Revisionsrennen, Leerabsätze, Links und Entitäten (2026-11-27)

- **Revisionsrennen bei 80-ms-Entprellung:** Während `pendingEmitTimer` aktiv
  ist, darf `inspectAppearance` nicht das neuere ProseMirror-DOM gegen älteres
  veröffentlichtes HTML prüfen. Vergleich bei ausstehender Veröffentlichung,
  aktiver IME-Komposition oder abweichender `docMutationVersion` verwerfen; auf
  Swift-Seite zusätzlich die `contentRevision` des Tabs prüfen.
- **Erstspeicherung und Undo-Erhalt:** Leere ProseMirror-Absätze dürfen nicht
  als bloße Absatzlücken verloren gehen; Serializer und SaveCheck müssen
  sichtbare Leerabsätze ausdrücklich abbilden und mitzählen. Bei einer neuen
  Datei ohne lokale Bilder übernimmt `adoptInitialDocumentURL` die Ziel-URL in
  die laufende Session, sodass Undo/Redo erhalten bleiben.
- **Geteilte Link-Anker und HTML-Entitäten:** ProseMirror teilt gemischt
  formatierte Links (z. B. `[a **b** c](https://example.com)`) in mehrere
  HTML-Anker; SaveCheck vergleicht wirksame Linkziele je Text-/Atombereich
  statt roher Ankerzahlen. Rundreisen für Klartext-URLs (`&` vs. `&amp;`),
  benannte/numerische Entitäten, Referenzlinks und Bildpfade getrennt prüfen.
- **Revisionsgebundenes „Trotzdem speichern“:** Schlägt der Speichervergleich
  fehl, bleibt eine ausdrückliche, an die geprüfte Revision gebundene Option
  „Trotzdem speichern“ erforderlich; bei Abbruch bleiben alle Änderungen im
  Editor erhalten.
- **WebKit-Caret am Listenende:** Eine direkt hinter `</p>` kollabierte
  `Range(li, 1)` kann WebKit noch vor JS-Listenern in eine nachfolgende Tabelle
  verschieben. Selbsttests setzen die Auswahl gezielt auf das `<p>`-Kind im
  `<li>`.
