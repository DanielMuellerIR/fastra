import AppKit
import CodeEditLanguages
@testable import CodeEditSourceEditor
@testable import CodeEditTextView
import Testing
@testable import Fastra

@Suite("Soft-Wrap-Umbruchziele")
struct SoftWrapLayoutTests {
    @MainActor
    private func controller(
        text: String = String(repeating: "wort ", count: 100),
        column: Int? = 40,
        guideColumn: Int = 40,
        fontSize: CGFloat = 13,
        width: CGFloat = 900,
        wrapLines: Bool = true
    ) -> TextViewController {
        let configuration = SourceEditorConfiguration(
            appearance: .init(
                theme: EditorView.fastraTheme,
                font: .monospacedSystemFont(ofSize: fontSize, weight: .regular),
                wrapLines: wrapLines,
                tabWidth: 4
            ),
            behavior: .init(
                reformatAtColumn: guideColumn,
                wrapAtColumn: column
            ),
            peripherals: .init(
                showMinimap: false,
                showReformattingGuide: true
            )
        )
        let result = TextViewController(
            string: text,
            language: .default,
            configuration: configuration,
            cursorPositions: []
        )
        result.loadView()
        result.view.frame = CGRect(x: 0, y: 0, width: width, height: 500)
        result.view.layoutSubtreeIfNeeded()
        result.textView.layoutManager.layoutLines()
        return result
    }

    @Test("Treffersprung berechnet eine mittige, an den Dokumenträndern begrenzte Position")
    func searchJumpCenteredScrollPosition() {
        #expect(EditorView.centeredScrollY(targetMidY: 500, viewportHeight: 200,
                                           documentHeight: 1000) == 400)
        #expect(EditorView.centeredScrollY(targetMidY: 20, viewportHeight: 200,
                                           documentHeight: 1000) == 0)
        #expect(EditorView.centeredScrollY(targetMidY: 980, viewportHeight: 200,
                                           documentHeight: 1000) == 800)
    }

    @Test("Auswahl behält genau eine aktuelle Zeile; Rechteckauswahl färbt nicht alle Zeilen")
    @MainActor
    func selectedRangesKeepOneCurrentLine() throws {
        let editor = controller(text: "eins\nzwei\ndrei\nvier", wrapLines: false)
        let manager = try #require(editor.textView.selectionManager)

        manager.setSelectedRanges([
            NSRange(location: 0, length: 4),
            NSRange(location: 5, length: 4),
            NSRange(location: 10, length: 4),
        ])
        #expect(manager.fastraHighlightedLineOffsets == [10])

        manager.setSelectedRanges([
            NSRange(location: 1, length: 0),
            NSRange(location: 6, length: 0),
        ])
        #expect(manager.fastraHighlightedLineOffsets == [1, 6])

        let backwards = TextSelectionManager.TextSelection(
            range: NSRange(location: 5, length: 9)
        )
        backwards.pivot = 14
        manager.textSelections = [backwards]
        #expect(manager.fastraHighlightedLineOffsets == [5])
    }

    @Test("Nach oben gezogene Rechteckauswahl hebt die Kopfzeile hervor")
    @MainActor
    func backwardColumnSelectionHighlightsHeadLine() throws {
        let editor = controller(text: "eins\nzwei\ndrei\nvier", wrapLines: false)
        let manager = try #require(editor.textView.selectionManager)

        // Start in Zeile 3 („drei", Offsets 10...14), dann ein Rechteck nach
        // oben aufziehen. Die Kopfzeile ist danach „zwei" — die Zeilenbereiche
        // stehen in der Auswahl aber immer von oben nach unten.
        manager.setSelectedRanges([NSRange(location: 10, length: 2)])
        #expect(editor.textView.fastraSelectColumn(upwards: true))

        let snapshot = try #require(editor.textView.fastraColumnSelectionSnapshot)
        #expect(snapshot.ranges == [NSRange(location: 5, length: 2),
                                    NSRange(location: 10, length: 2)])
        // Ohne den Patch leuchtete hier die unterste Zeile (Offset 10).
        #expect(manager.fastraHighlightedLineOffsets == [5])
    }

    @Test("Nichtleere Auswahl zeichnet die aktuelle Zeile wirklich über die Textbreite")
    @MainActor
    func selectionDrawsCurrentLineBackground() throws {
        let editor = controller(text: "eins\nzwei\ndrei\nvier", width: 500,
                                wrapLines: false)
        let manager = try #require(editor.textView.selectionManager)
        manager.selectedLineBackgroundColor = .systemPink
        manager.setSelectedRanges([
            NSRange(location: 0, length: 4),
            NSRange(location: 5, length: 4),
            NSRange(location: 10, length: 4),
        ])

        // Weit rechts liegt kein ausgewählter Text. Farbige Pixel können dort
        // daher nur vom vollen Hintergrund der aktuellen Zeile stammen. Ohne
        // Patch zeichnet upstream bei nichtleeren Ranges dort gar nichts.
        let width = 500
        let height = 120
        let bitmap = try #require(NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height,
            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
            isPlanar: false, colorSpaceName: .deviceRGB,
            bytesPerRow: 0, bitsPerPixel: 0
        ))
        let graphics = try #require(NSGraphicsContext(bitmapImageRep: bitmap))
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = graphics
        manager.drawSelections(in: NSRect(x: 0, y: 0, width: width, height: height))
        NSGraphicsContext.restoreGraphicsState()

        let coloredRows = (0..<height).filter {
            (bitmap.colorAt(x: 450, y: $0)?.alphaComponent ?? 0) > 0.1
        }
        #expect(!coloredRows.isEmpty)
        #expect(coloredRows.count < 30,
                "Rechteckauswahl darf nicht drei volle Zeilen hervorheben")
    }

    @Test("Feste Spalte begrenzt den echten Layout-Manager")
    @MainActor
    func fixedColumnControlsRealLayoutWidth() throws {
        let editor = controller()
        let maximum = try #require(
            editor.textView.layoutManager.maximumWrapWidth
        )
        #expect(abs(editor.textView.layoutManager.maxLineLayoutWidth - maximum) < 0.5)
        #expect(editor.textView.layoutManager.lineStorage.first?.data.lineFragments.count ?? 0 > 1)
    }

    @Test("Fensterbreite bleibt Obergrenze eines breiteren Spaltenziels")
    @MainActor
    func viewportRemainsUpperBound() throws {
        let editor = controller(column: 120, width: 260)
        let configured = try #require(
            editor.textView.layoutManager.maximumWrapWidth
        )
        #expect(editor.textView.layoutManager.maxLineLayoutWidth < configured)
        #expect(editor.textView.layoutManager.maxLineLayoutWidth > 0)
    }

    @Test("Seitenlinie und Umbruch verwenden mit Gutter exakt dieselbe Spalte")
    @MainActor
    func guideAndWrapShareGeometry() throws {
        let editor = controller()
        let guide = try #require(findGuide(in: editor.view))
        let textOrigin = editor.textView.layoutManager.edgeInsets.left
        let wrapWidth = try #require(
            editor.textView.layoutManager.maximumWrapWidth
        )
        #expect(!guide.isHidden)
        #expect(textOrigin > 0)
        #expect(abs((guide.frame.minX - textOrigin) - wrapWidth) < 1.1)
    }

    @Test("Versetzte Seitenlinie zeichnet in ihren lokalen Bounds sichtbar")
    @MainActor
    func guideDrawsInsideItsOwnBounds() throws {
        let editor = controller()
        let guide = try #require(findGuide(in: editor.view))
        #expect(guide.frame.minX > 0)
        let rect = NSRect(
            x: 0, y: 0,
            width: min(guide.bounds.width, 40),
            height: min(guide.bounds.height, 40)
        )
        let bitmap = try #require(
            guide.bitmapImageRepForCachingDisplay(in: rect)
        )
        guide.cacheDisplay(in: rect, to: bitmap)
        let hasDrawnPixel = (0..<bitmap.pixelsWide).contains { x in
            (0..<bitmap.pixelsHigh).contains { y in
                (bitmap.colorAt(x: x, y: y)?.alphaComponent ?? 0) > 0
            }
        }
        #expect(hasDrawnPixel)
    }

    @Test("Fontwechsel skaliert Umbruch und Seitenlinie gemeinsam")
    @MainActor
    func fontChangeUpdatesBothGeometries() throws {
        let editor = controller()
        let oldWidth = try #require(
            editor.textView.layoutManager.maximumWrapWidth
        )
        var changed = editor.configuration
        changed.appearance.font =
            .monospacedSystemFont(ofSize: 20, weight: .regular)
        editor.configuration = changed
        editor.view.layoutSubtreeIfNeeded()

        let newWidth = try #require(
            editor.textView.layoutManager.maximumWrapWidth
        )
        let guide = try #require(findGuide(in: editor.view))
        let textOrigin = editor.textView.layoutManager.edgeInsets.left
        #expect(newWidth > oldWidth)
        #expect(abs((guide.frame.minX - textOrigin) - newWidth) < 1.1)
    }

    @Test("Extrem schmale Breite macht bei Unicode mindestens ein Graphem Fortschritt")
    @MainActor
    func narrowUnicodeAlwaysAdvances() throws {
        let storage = NSTextStorage(
            string: "👨‍👩‍👧‍👦abc",
            attributes: [.font: NSFont.monospacedSystemFont(
                ofSize: 13, weight: .regular
            )]
        )
        let delegate = NarrowLayoutDelegate()
        let manager = TextLayoutManager(
            textStorage: storage,
            lineHeightMultiplier: 1.2,
            wrapLines: true,
            textView: NSView(),
            delegate: delegate
        )
        manager.layoutLines()
        let fragments = try #require(manager.lineStorage.first?.data.lineFragments)
        #expect(fragments.count > 1)
        #expect(fragments.allSatisfy { $0.range.length > 0 })
        #expect(fragments.reduce(0) { $0 + $1.range.length } == storage.length)
    }

    @Test("Wortumbruch trennt keine zusammengesetzte Emoji-Tastenkappe")
    @MainActor
    func wordWrapKeepsComposedPunctuationTogether() throws {
        // Das `#` ist ein Satzzeichen, gehoert mit Variantenselektor und
        // Tastenkappenzeichen aber zu einem Graphem. Die schnelle
        // Satzzeichensuche darf deshalb nicht direkt hinter `#` umbrechen.
        let text = String(repeating: "#️⃣", count: 80)
        let editor = controller(
            text: text,
            column: nil,
            width: 140,
            wrapLines: true
        )
        let fragments = try #require(
            editor.textView.layoutManager.lineStorage.first?
                .data.lineFragments
        )
        let source = text as NSString

        #expect(fragments.count > 1)
        for fragment in fragments where fragment.range.max < source.length {
            let nextGrapheme = source.rangeOfComposedCharacterSequence(
                at: fragment.range.max
            )
            #expect(
                nextGrapheme.location == fragment.range.max,
                "Umbruch \(fragment.range.max) liegt mitten in \(nextGrapheme)"
            )
        }
    }

    @Test("Langes Zeilenende bleibt über die ganze sichtbare Wortbreite anklickbar")
    @MainActor
    func longLineTailHitTestingMatchesRenderedGlyphs() throws {
        let text = "> xxxxx xxx-xxxxxxxxxxxx `xx_xxxx` xxx xxxxx "
            + "xxxxxxxxxx xxxxxx: xxxx xxxxxxxxxx, doppelklickbar"
        let target = try #require(
            (text as NSString).range(of: "doppelklickbar") as NSRange?
        )

        // Der gemeldete Fehler tritt nahe der rechten Kante eines geteilten
        // Markdown-Editors auf. Mehrere Breiten schützen den Grenzfall, ohne
        // die Testaussage an die gemeldete Fenstergröße zu koppeln.
        for width in stride(from: CGFloat(520), through: 720, by: 10) {
            let editor = controller(
                text: text,
                column: nil,
                width: width,
                wrapLines: true
            )
            editor.textView.layoutManager.layoutLines()

            for offset in target.location..<target.max {
                let glyphRect = try #require(
                    editor.textView.layoutManager.rectForOffset(offset)
                )
                let point = CGPoint(x: glyphRect.midX, y: glyphRect.midY)
                let mapped = editor.textView.layoutManager.textOffsetAtPoint(point)

                #expect(editor.textView.bounds.contains(point),
                        "Breite \(width), Offset \(offset): sichtbares Zeichen außerhalb des TextView-Hit-Tests")
                // CoreText setzt die Einfügemarke ab der rechten Glyphenhälfte
                // hinter das Zeichen. Beide Nachbarpositionen gehören deshalb
                // zum angeklickten Zielwort; nil oder ein fremdes Wort nicht.
                #expect(mapped.map { target.location...target.max ~= $0 } == true,
                        "Breite \(width), Offset \(offset): sichtbares Zeichen mappt auf \(String(describing: mapped))")
            }
        }
    }

    @Test("Einfügen verlängert auch die anklickbaren Umbruchfragmente")
    @MainActor
    func insertionInvalidatesLongLineFragments() throws {
        let filler = (1...132).map {
            "Zeile \($0): " + String(repeating: "realistischer Inhalt ", count: $0 % 5 + 1)
        }.joined(separator: "\n")
        let finalLine = "> xxxxx xxx-xxxxxxxxxxxx `xx_xxxx` xxx xxxxx "
            + "xxxxxxxxxx xxxxxx: xxxx xxxxxxxxxx, doppelklickbar"
        let finalText = filler + "\n" + finalLine
        let target = (finalText as NSString).range(of: "doppelklickbar")
        let initial = NSMutableString(string: finalText)
        initial.deleteCharacters(in: NSRange(
            location: target.location + 2,
            length: target.length - 2
        ))
        let editor = controller(
            text: initial as String,
            column: nil,
            width: 279,
            wrapLines: true
        )
        // Die echte Datei war bereits bis zur später verlängerten Zielzeile
        // gescrollt. Dadurch existieren Umbruchfragmente für den alten Stand
        // mit nur zwei Zeichen; genau diese muss die Einfügung verwerfen.
        let initialTarget = NSRange(location: target.location, length: 2)
        let initialLine = try #require(
            editor.textView.layoutManager.textLineForOffset(
                initialTarget.location
            )
        )
        editor.textView.layoutManager.layoutLines(in: NSRect(
            x: 0, y: initialLine.yPos,
            width: editor.textView.bounds.width, height: 800
        ))
        let initialFragments = try #require(
            editor.textView.layoutManager.textLineForOffset(
                initialTarget.location
            )?.data.lineFragments
        )
        #expect(initialFragments.reduce(0) { $0 + $1.range.length }
                >= initialTarget.location + initialTarget.length
                    - initialLine.range.location)
        editor.textView.selectionManager.setSelectedRange(NSRange(
            location: target.location + 2, length: 0
        ))

        editor.textView.insertText(
            "ppelklickbar",
            replacementRange: NSRange(location: NSNotFound, length: 0)
        )
        editor.textView.layoutManager.layoutLines()
        editor.textView.scrollToRange(target)
        editor.textView.layoutManager.layoutLines()

        let tailOffset = target.max - 2
        let tailRect = try #require(
            editor.textView.layoutManager.rectForOffset(tailOffset)
        )
        let mapped = editor.textView.layoutManager.textOffsetAtPoint(
            CGPoint(x: tailRect.midX, y: tailRect.midY)
        )
        #expect(editor.textView.string == finalText)
        #expect(tailRect.width > 0,
                "Das sichtbare neue Wortende besitzt nur das Nullbreiten-Fallback")
        #expect(mapped.map { target.location...target.max ~= $0 } == true,
                "Das sichtbare neue Wortende ist nicht anklickbar")
    }

    @Test("Alles auswählen umfasst bei Soft Wrap auch die letzte sichtbare Textzeile")
    @MainActor
    func selectAllIncludesLastVisibleLine() throws {
        let lines = (1...22).map { index in
            index == 22
                ? "Letzte sichtbare Textzeile"
                : "Zeile \(index): " + String(repeating: "Wort ", count: 12)
        }
        for lineEnding in ["\n", "\r\n", "\r"] {
            let editor = controller(
                // Der abschließende Zeilenumbruch erzeugt hinter der letzten
                // Textzeile die übliche leere Dateiende-Zeile.
                text: lines.joined(separator: lineEnding) + lineEnding,
                column: 40,
                width: 900
            )
            editor.view.frame.size.height = 900
            editor.view.layoutSubtreeIfNeeded()
            editor.textView.layoutManager.layoutLines()

            editor.textView.selectAll(nil)

            let documentRange = editor.textView.documentRange
            let lastLine = try #require(
                editor.textView.layoutManager.textLineForOffset(
                    documentRange.length - 1
                )
            )
            let selection = try #require(
                editor.textView.selectionManager.textSelections.first
            )
            let fillRects = editor.textView.selectionManager.getFillRects(
                in: editor.textView.bounds,
                for: selection
            )
            #expect(editor.textView.selectedRange() == documentRange)
            #expect(fillRects.contains {
                $0.width > 1
                    && $0.maxY > lastLine.yPos
                    && $0.minY < lastLine.yPos + lastLine.height
            }, "Zeilenende \(lineEnding.debugDescription)")
        }
    }

    @Test("Alles auswählen endet ohne finalen Umbruch am letzten Zeichen")
    @MainActor
    func selectAllWithoutFinalLineEndingStaysCharacterExact() throws {
        let editor = controller(
            text: "Erste Zeile\nKurzes Ende",
            column: 40,
            width: 900
        )
        editor.view.frame.size.height = 300
        editor.view.layoutSubtreeIfNeeded()
        editor.textView.layoutManager.layoutLines()
        editor.textView.selectAll(nil)

        let lastLine = try #require(
            editor.textView.layoutManager.textLineForOffset(
                editor.textView.documentRange.length
            )
        )
        let selection = try #require(
            editor.textView.selectionManager.textSelections.first
        )
        let finalRect = try #require(
            editor.textView.selectionManager.getFillRects(
                in: editor.textView.bounds,
                for: selection
            ).last(where: {
                $0.maxY > lastLine.yPos
                    && $0.minY < lastLine.yPos + lastLine.height
            })
        )
        let fullLineWidth = editor.textView.layoutManager.wrapLinesWidth
        #expect(finalRect.width > 1)
        #expect(finalRect.width < fullLineWidth - 1)
    }

    @Test("Shift-Pfeil nach unten hält die bewegte Auswahlkante sichtbar")
    @MainActor
    func extendingSelectionDownScrollsActiveEdgeIntoView() throws {
        let text = (1...160).map { "Zeile \($0) mit Text" }
            .joined(separator: "\n")
        let editor = controller(
            text: text,
            column: nil,
            width: 520,
            wrapLines: false
        )
        editor.view.frame.size.height = 170
        editor.view.layoutSubtreeIfNeeded()
        editor.textView.layoutManager.layoutLines()

        let scrollView = try #require(editor.scrollView)
        let middleOffset = (text as NSString).range(
            of: "Zeile 80 mit Text"
        ).location
        let middleRect = try #require(
            editor.textView.layoutManager.rectForOffset(middleOffset)
        )
        scrollView.contentView.scroll(
            to: CGPoint(x: 0, y: middleRect.minY)
        )
        scrollView.reflectScrolledClipView(scrollView.contentView)
        let visibleBefore = scrollView.documentVisibleRect
        let cursorOffset = (text as NSString).range(
            of: "Zeile 87 mit Text"
        ).location
        editor.textView.selectionManager.setSelectedRange(
            NSRange(location: cursorOffset, length: 0)
        )
        let initialTop = visibleBefore.minY

        // Der echte NSTextInputClient-Befehl bildet Shift+Pfeil nach unten ab.
        // Der Nutzer startet mitten im Dokument knapp vor der unteren Kante.
        // Wenige Schritte reichen, um die bewegte Auswahlkante hinauszuschieben.
        for _ in 0..<6 {
            editor.textView.moveDownAndModifySelection(nil)
        }

        let selection = try #require(
            editor.textView.selectionManager.textSelections.first
        )
        let pivot = try #require(selection.pivot)
        let activeOffset = selection.range.location == pivot
            ? selection.range.max
            : selection.range.location
        let activeRect = try #require(
            editor.textView.layoutManager.rectForOffset(activeOffset)
        )
        let visibleRect = scrollView.documentVisibleRect

        #expect(selection.range.length > 0)
        #expect(visibleRect.minY > initialTop)
        #expect(visibleRect.contains(activeRect))
    }

    @Test("Ausschneiden, Einfügen und Löschen führender Leerzeilen erhält Text und Zeilennummern")
    @MainActor
    func cutPasteDeleteBlankLinesKeepsEditorVisible() throws {
        let lines = Array(repeating: "", count: 10) + (10..<36).map { "Absatz \($0) mit Text." }
        let original = lines.joined(separator: "\n")
        let editor = controller(text: original, column: nil)
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 960, height: 800),
                              styleMask: [.titled], backing: .buffered, defer: false)
        window.contentViewController = editor
        editor.view.frame = try #require(window.contentView).bounds
        editor.view.layoutSubtreeIfNeeded()
        let view = try #require(editor.textView)
        let gutter = try #require(editor.gutterView)
        view.layoutManager.layoutLines()

        let block = lines[1..<18].joined(separator: "\n") + "\n"
        view.selectionManager.setSelectedRange(NSRange(location: 1, length: block.utf16.count))
        withEditorTestPasteboard(for: view) { pasteboard in
            view.cut(view)
            #expect(pasteboard.string(forType: .string) == block)
            view.paste(view)
        }
        #expect(view.string == original)
        view.selectionManager.setSelectedRange(NSRange(location: 0, length: 2))
        view.deleteBackward(view)
        editor.view.layoutSubtreeIfNeeded()
        view.layoutManager.layoutLines()

        let expectedText = String(original.dropFirst(2))
        #expect(view.string == expectedText)
        let fragments = view.subviews.compactMap { $0 as? LineFragmentView }
        #expect(fragments.contains {
            !$0.isHidden && $0.frame.intersects(view.visibleRect)
                && ($0.lineFragment?.documentRange.length ?? 0) > 1
        })
        let image = try #require(gutter.bitmapImageRepForCachingDisplay(in: gutter.visibleRect))
        gutter.cacheDisplay(in: gutter.visibleRect, to: image)
        #expect(gutter.lastDrawnLineNumbers.first?.index == 0)
        let expectedIndices = (0..<34).filter { index in
            guard let line = view.layoutManager.lineStorage.getLine(atIndex: index) else { return false }
            return line.yPos < view.visibleRect.maxY
        }
        #expect(expectedIndices.contains(8))
        #expect(gutter.lastDrawnLineNumbers.map(\.index) == expectedIndices)

        view.selectAll(nil)
        withEditorTestPasteboard(for: view) { pasteboard in
            view.copy(view)
            #expect(pasteboard.string(forType: .string) == expectedText)
        }
    }

    @Test("Zeilensuche trifft nach Löschungen jede gebrochene Punkthöhe von beiden Seiten")
    func fractionalLineBoundariesAfterDeletion() throws {
        let storage = TextLineStorage<TextLine>()
        for index in 0..<36 {
            storage.insert(line: TextLine(), atOffset: storage.length, length: index % 4 + 1,
                           height: 18.37265625)
        }
        for index in (1..<18).reversed() {
            let line = try #require(storage.getLine(atIndex: index))
            storage.delete(lineAt: line.range.location)
        }
        for index in 0..<storage.count {
            let line = try #require(storage.getLine(atIndex: index))
            let top = line.yPos
            #expect(storage.getLine(atOffset: line.range.location)?.yPos == top)
            #expect(storage.getLine(atPosition: top.nextDown)?.index == (index == 0 ? nil : index - 1))
            #expect(storage.getLine(atPosition: top)?.index == index)
            #expect(storage.getLine(atPosition: top.nextUp)?.index == index)
        }
        #expect(storage.getLine(atPosition: 0)?.index == 0)
        #expect(storage.getLine(atPosition: storage.height)?.index == storage.count - 1)
    }

    @Test("Zeilensuche bleibt bei gefalteten Nullhöhen-Zeilen ohne Gleitkomma-Rücksprung monoton")
    func foldedZeroHeightSubtreeKeepsMonotonicLookup() throws {
        let storage = TextLineStorage<TextLine>()
        for index in 0..<15 {
            storage.insert(line: TextLine(), atOffset: storage.length, length: index + 1, height: 18.2)
        }
        // Faltet Zeilen 7..10 wie TextAttachmentManager (Höhe auf 0 setzen).
        for index in 7...10 {
            let line = try #require(storage.getLine(atIndex: index))
            storage.update(atOffset: line.range.location, delta: 0, deltaHeight: -line.height)
        }
        var previousY: CGFloat = 0
        for index in 0..<storage.count {
            let line = try #require(storage.getLine(atIndex: index))
            #expect(line.yPos >= previousY)
            previousY = line.yPos
            #expect(storage.getLine(atOffset: line.range.location)?.yPos == line.yPos)
        }
        let afterFold = try #require(storage.getLine(atIndex: 11))
        #expect(storage.getLine(atPosition: afterFold.yPos)?.index == 11)
        #expect(storage.getLine(atPosition: afterFold.yPos.nextUp)?.index == 11)
    }

    @Test("CSS-Vollauswahl verbinden und Undo halten Text und Layout sichtbar")
    @MainActor
    func joinLinesAndUndoKeepTextVisible() throws {
        var lines = (1...12).flatMap { index in
            [
                ".c\(index) {",
                "  color: #123456;",
                "  margin: \(index)px;",
                "}",
                ""
            ]
        }
        lines.append("/* Ende */")
        let original = lines.joined(separator: "\n")
        let editor = controller(
            text: original,
            column: 40,
            width: 900,
            wrapLines: false
        )
        let fullSelection = NSRange(
            location: 0,
            length: (original as NSString).length
        )
        editor.textView.selectAll(nil)
        #expect(editor.textView.selectedRange() == fullSelection)
        let result = try #require(
            TextOperations.joinLines(
                in: original,
                selection: fullSelection
            )
        )

        editor.textView.fastraApplyTextOperation(
            replacing: result.affectedRange,
            with: result.newText
        )
        editor.view.layoutSubtreeIfNeeded()
        editor.textView.layoutManager.layoutLines()

        #expect(editor.textView.string == result.newText)
        #expect(hasVisibleTextFragment(editor))
        #expect(editor.textView.selectedRange() == NSRange(location: 0, length: 0))

        editor.textView.undoManager?.undo()
        editor.view.layoutSubtreeIfNeeded()
        editor.textView.layoutManager.layoutLines()

        #expect(editor.textView.string == original)
        #expect(hasVisibleTextFragment(editor))
        #expect(editor.textView.selectedRange() == NSRange(location: 0, length: 0))

        editor.textView.undoManager?.redo()
        editor.view.layoutSubtreeIfNeeded()
        editor.textView.layoutManager.layoutLines()

        #expect(editor.textView.string == result.newText)
        #expect(hasVisibleTextFragment(editor))
        #expect(editor.textView.selectedRange() == NSRange(location: 0, length: 0))
    }

    @Test("Gebündelte Undo-Mutation scrollt nicht während ihres Zwischenstands")
    @MainActor
    func groupedUndoMutationDefersScrolling() throws {
        let text = (1...160).map { "Zeile \($0) mit Text" }
            .joined(separator: "\n")
        let editor = controller(text: text, width: 700, wrapLines: false)
        let scrollView = try #require(editor.scrollView)
        scrollView.contentView.scroll(to: .zero)
        scrollView.reflectScrolledClipView(scrollView.contentView)

        let end = (text as NSString).length
        editor.textView.selectionManager.setSelectedRange(
            NSRange(location: end, length: 0)
        )
        let topBefore = scrollView.contentView.bounds.minY

        // CEUndoManager nutzt genau diesen Modus innerhalb von beginEditing /
        // endEditing. Ein Scroll hier würde synchron Layout gegen den noch
        // veralteten Zeilen-Storage anstoßen (Crash aus dem 2.000-Runden-Lauf).
        editor.textView.replaceCharacters(
            in: NSRange(location: 0, length: 1),
            with: "X",
            skipUpdateSelection: true
        )

        #expect(scrollView.contentView.bounds.minY == topBefore)
    }

    @MainActor
    private func hasVisibleTextFragment(_ editor: TextViewController) -> Bool {
        let visible = editor.textView.visibleRect
        return editor.textView.layoutManager.lineStorage.contains { line in
            line.data.lineFragments.contains { fragment in
                let globalY = line.yPos + fragment.yPos
                let rect = NSRect(
                    x: 0,
                    y: globalY,
                    // Der Scroll-View darf nach einer Textmutation kurz
                    // horizontal versetzt sein. Geprüft wird deshalb die
                    // sichtbare Fragmentfläche, nicht nur deren linke Kante.
                    width: max(1, fragment.data.width),
                    height: fragment.height
                )
                return fragment.range.length > 0 && rect.intersects(visible)
            }
        }
    }

    @MainActor
    private func findGuide(in root: NSView) -> NSView? {
        if String(describing: type(of: root)).contains("ReformattingGuideView") {
            return root
        }
        for child in root.subviews {
            if let found = findGuide(in: child) { return found }
        }
        return nil
    }
}

private final class NarrowLayoutDelegate: TextLayoutManagerDelegate {
    var visibleRect = NSRect(x: 0, y: 0, width: 1, height: 500)

    func layoutManagerHeightDidUpdate(newHeight: CGFloat) {}
    func layoutManagerMaxWidthDidChange(newWidth: CGFloat) {}
    func layoutManagerYAdjustment(_ yAdjustment: CGFloat) {}
    func textViewportSize() -> CGSize { CGSize(width: 1, height: 500) }
    func layoutManagerTypingAttributes() -> [NSAttributedString.Key: Any] {
        [.font: NSFont.monospacedSystemFont(ofSize: 13, weight: .regular)]
    }
}
