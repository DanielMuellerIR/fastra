import Foundation
import Darwin
import Testing
@testable import Fastra

private let performanceToolsDirectory = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()   // FastraTests
    .deletingLastPathComponent()   // Tests
    .deletingLastPathComponent()   // app
    .appendingPathComponent("tools")

private func canonicalPath(for url: URL) -> String? {
    url.path.withCString { source in
        guard let resolved = realpath(source, nil) else { return nil }
        defer { free(resolved) }
        return String(cString: resolved)
    }
}

/// Startet den echten Selbsttest-Runner gegen ein minimales Ersatz-Binary,
/// das nur die vorgegebenen Ergebniszeilen schreibt. So prüfen die Tests die
/// Shell-Auswertung einschließlich Sandbox und Exit-Priorität, ohne ein
/// App-Fenster zu öffnen.
private func runSelfTestResultFixture(_ payload: String, rawExit: Int = 0) throws
    -> TestProcessResult {
    let root = testTemporaryDirectory()
        .appendingPathComponent("fastra-selftest-result-\(UUID().uuidString)")
    let sandboxParent = root.appendingPathComponent("sandboxes")
    let lock = root.appendingPathComponent("gui.lock")
    let fakeApp = root.appendingPathComponent("Fastra")
    let runner = performanceToolsDirectory.deletingLastPathComponent()
        .appendingPathComponent("selftest.sh")
    defer { try? FileManager.default.removeItem(at: root) }

    try FileManager.default.createDirectory(
        at: sandboxParent, withIntermediateDirectories: true
    )
    try """
    #!/bin/bash
    printf '%s\n' "$FASTRA_TEST_RESULT_PAYLOAD" >&2
    exit "$FASTRA_TEST_RESULT_EXIT"
    """.write(to: fakeApp, atomically: true, encoding: .utf8)
    try FileManager.default.setAttributes(
        [.posixPermissions: 0o755], ofItemAtPath: fakeApp.path
    )
    let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)
    return try runTestProcess(
        "/bin/bash", arguments: [runner.path, "search"], environment: [
            "PATH": isolatedPath,
            "FASTRA_GUI_LOCK_DIR": lock.path,
            "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
            "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
            "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
            "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                throwawayProductSavedStateDirectory(in: sandboxParent).path,
            "FASTRA_TEST_RESULT_PAYLOAD": payload,
            "FASTRA_TEST_RESULT_EXIT": String(rawExit),
        ]
    )
}

@Suite("Typisierte Selbsttest-Ergebnisse")
struct SelfTestOutcomeTests {
    @Test("Protokollstatus und Priorität sind eindeutig")
    func protocolStatusAndPriority() {
        #expect(SelfTestOutcome.pass.protocolStatus == "PASS")
        #expect(SelfTestOutcome.skip.protocolStatus == "SKIP")
        #expect(SelfTestOutcome.environment.protocolStatus == "ENV")
        #expect(SelfTestOutcome.fail.protocolStatus == "FAIL")
        #expect(max(SelfTestOutcome.pass, .environment) == .environment)
        #expect(max(SelfTestOutcome.environment, .fail) == .fail)
    }

    @Test("Fokusverlust und First-Responder-Fehler bleiben getrennt")
    func focusOutcome() {
        var responderCalls = 0
        let lostWindow = SelfTestFocusRouting.outcome(
            isKeyWindow: false,
            makeFirstResponder: {
                responderCalls += 1
                return true
            }
        )
        #expect(lostWindow == .environment)
        #expect(responderCalls == 0)
        #expect(SelfTestFocusRouting.outcome(
            isKeyWindow: true, makeFirstResponder: { false }
        ) == .fail)
        #expect(SelfTestFocusRouting.outcome(
            isKeyWindow: true, makeFirstResponder: { true }
        ) == nil)
    }

    @Test("Nur der exakte Sperrwert verhindert die Aktivierung im Selbsttest")
    func activationPolicy() {
        #expect(ApplicationActivation.allowsActivation(
            isSelfTestRun: false,
            environment: [:]
        ))
        #expect(ApplicationActivation.allowsActivation(
            isSelfTestRun: true,
            environment: [:]
        ))
        #expect(!ApplicationActivation.allowsActivation(
            isSelfTestRun: true,
            environment: ["FASTRA_SELFTEST_ALLOW_ACTIVATION": "0"]
        ))
        #expect(ApplicationActivation.allowsActivation(
            isSelfTestRun: true,
            environment: ["FASTRA_SELFTEST_ALLOW_ACTIVATION": "1"]
        ))
    }

    @Test("Normale Starts ignorieren die Selbsttest-Aktivierungssperre")
    func normalLaunchIgnoresActivationBlock() {
        #expect(ApplicationActivation.allowsActivation(
            isSelfTestRun: false,
            environment: ["FASTRA_SELFTEST_ALLOW_ACTIVATION": "0"]
        ))
    }

    @Test("Andere Werte als exakt null erlauben Selbsttest-Aktivierung",
          arguments: ["", "00", "false", " 0", "0 "])
    func activationBlockRequiresExactZero(value: String) {
        #expect(ApplicationActivation.allowsActivation(
            isSelfTestRun: true,
            environment: ["FASTRA_SELFTEST_ALLOW_ACTIVATION": value]
        ))
    }

    @Test("Jeder Aktivierungsentscheid verwendet seine aktuelle Umgebung")
    func activationPolicyUsesEachEnvironment() {
        for (environment, expected) in [
            (["FASTRA_SELFTEST_ALLOW_ACTIVATION": "0"], false),
            (["FASTRA_SELFTEST_ALLOW_ACTIVATION": "1"], true),
            (["FASTRA_SELFTEST_ALLOW_ACTIVATION": "0"], false),
            ([:], true),
        ] {
            #expect(ApplicationActivation.allowsActivation(
                isSelfTestRun: true, environment: environment
            ) == expected)
        }
    }

    @Test("Frühere 4D-Fehler bleiben in Status und Diagnose erhalten")
    func recordedFourDFailureWins() {
        let result = SelfTestOutcome.resolving(
            recordedFailures: ["Auto-Popup blieb aus"],
            requestedOutcome: .environment,
            message: "Fokus ging später verloren"
        )
        #expect(result.outcome == .fail)
        #expect(result.message.contains("Auto-Popup blieb aus"))
        #expect(result.message.contains("Fokus ging später verloren"))

        let alreadyJoined = SelfTestOutcome.resolving(
            recordedFailures: ["erster", "zweiter"],
            requestedOutcome: .fail,
            message: "erster; zweiter"
        )
        #expect(alreadyJoined.message == "erster; zweiter")
    }

    @Test("Zwischenablage-Zähler trennt Fremdeingriff vom Testfehler")
    func pasteboardCountMismatchOutcome() {
        #expect(SelfTestPasteboardMutationRouting.unexpectedCountOutcome(
            contentMatchesExpected: false
        ) == .environment)
        #expect(SelfTestPasteboardMutationRouting.unexpectedCountOutcome(
            contentMatchesExpected: true
        ) == .fail)
        #expect(SelfTestPasteboardMutationRouting.unexpectedCountOutcome(
            contentMatchesExpected: nil
        ) == .fail)
    }

    @Test("Nur externer Markdown-Fixturefehler ist Umgebung")
    func markdownFixtureOutcome() {
        #expect(SelfTestFixtureOutcome.markdownImport(
            for: MarkdownImportFixtureError.png
        ) == .fail)
        #expect(SelfTestFixtureOutcome.markdownImport(
            for: CocoaError(.fileWriteNoPermission)
        ) == .environment)
    }
}

@Suite("Selbsttest-Runner-Skips")
struct SelfTestRunnerSkipTests {
    @Test("Vollständig übersprungener Fensterlauf schreibt beide Ergebnisformate")
    func lockedWindowOnlyRunEmitsStructuredSkip() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-selftest-locked-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let fakeApp = root.appendingPathComponent("Fastra")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try "#!/bin/bash\nexit 91\n".write(
            to: fakeApp, atomically: true, encoding: .utf8
        )
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeApp.path
        )

        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, "findbar"], environment: [
                "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
                "FASTRA_SELFTEST_TEST_CONSOLE_LOCKED": "1",
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
            ]
        )

        #expect(result.status == 2, "Runner-Ausgabe: \(result.output)")
        #expect(result.output.components(separatedBy:
            "SELFTEST-RESULT v=1 test=findbar status=SKIP").count - 1 == 1)
        #expect(result.output.components(separatedBy:
            "SELFTEST findbar: SKIP — Bildschirm gesperrt (Umgebungsproblem)"
        ).count - 1 == 1)
    }

    @Test("Leerer Auftrag bleibt unter bash 3.2 ein Umgebungsabbruch")
    func lockedEmptyRunDoesNotExpandUnboundArray() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-selftest-empty-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let fakeApp = root.appendingPathComponent("Fastra")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try "#!/bin/bash\nexit 91\n".write(
            to: fakeApp, atomically: true, encoding: .utf8
        )
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeApp.path
        )

        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, "findbar"], environment: [
                "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
                "FASTRA_SELFTEST_TEST_CONSOLE_LOCKED": "1",
                "FASTRA_SELFTEST_TEST_EMPTY_SKIPPED": "1",
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
            ]
        )

        #expect(result.status == 2, "Runner-Ausgabe: \(result.output)")
        #expect(!result.output.contains("unbound variable"))
        #expect(result.output.contains(
            "Keiner der angeforderten Tests ist fensterlos. Abbruch (Exit 2)."
        ))
    }
}

@Suite("Lokale Selbsttest-Performance", .serialized)
struct SerialRunnerIntegrationSelfTestPerformanceTests {
    /// Bei gesperrtem Bildschirm den fensterlosen Test ausführen und den
    /// Fenstertest als Skip zählen. Die Schlussrechnung muss sich auf den gesamten
    /// Auftrag beziehen, nicht nur auf die gefilterte Ausführungsliste.
    @Test("Gemischter Lauf bei gesperrtem Bildschirm rechnet gegen die Auftragszahl")
    func lockedMixedRunAccountsAgainstRequestedTests() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-selftest-locked-mixed-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer { try? FileManager.default.removeItem(at: root) }

        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        // Ersatz-Binary: meldet für den Namen aus `-selftest` ein PASS.
        try """
        #!/bin/bash
        test_name=''
        while [ "$#" -gt 0 ]; do
          if [ "$1" = -selftest ] && [ "$#" -ge 2 ]; then
            test_name="$2"
            break
          fi
          shift
        done
        [ -n "$test_name" ] || exit 86
        printf 'SELFTEST-RESULT v=1 test=%s status=PASS\n' "$test_name" >&2
        printf 'SELFTEST %s: PASS — Ersatz-Binary\n' "$test_name" >&2
        """.write(to: fakeApp, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeApp.path
        )
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)
        let result = try runTestProcess(
            // `search` ist fensterlos und läuft, `findbar` braucht ein Fenster
            // und wird bei gesperrtem Bildschirm übersprungen.
            "/bin/bash", arguments: [runner.path, "search", "findbar"], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
                "FASTRA_SELFTEST_TEST_CONSOLE_LOCKED": "1",
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
            ]
        )

        // Unvollständiger Lauf: Exit 2, aber ohne falsche Buchhaltungswarnung.
        #expect(result.status == 2, "Runner-Ausgabe: \(result.output)")
        #expect(result.output.contains("PASS: 1"))
        #expect(result.output.contains("übersprungen: 1"))
        #expect(!result.output.contains("Buchhaltung geht nicht auf"),
                "Runner-Ausgabe: \(result.output)")
    }

    /// Mehrtestlauf gegen das Ersatz-Binary. Jede geprüfte Ausgangslage
    /// braucht denselben Aufbau: eigener Elternordner, eigene GUI-Sperre,
    /// ausgeblendete fremde Fastra-Prozesse. `leaveBehindPasteboardBackup`
    /// lässt das Ersatz-Binary eine Zwischenablage-Sicherung zurück; der
    /// Runner betritt dadurch vor dem nächsten Test seinen
    /// Wiederherstellungspfad und scheitert dort an der immer noch
    /// vorhandenen Sicherung.
    private func runSelfTestAccountingFixture(
        _ tests: [String],
        leaveBehindPasteboardBackup: Bool = false,
        extraEnvironment: [String: String] = [:]
    ) throws -> TestProcessResult {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-selftest-accounting-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeBundle = root.appendingPathComponent("Fixture.app")
        let fakeApp = tests.isEmpty
            ? fakeBundle.appendingPathComponent("Contents/MacOS/Fastra")
            : root.appendingPathComponent("Fastra")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer { try? FileManager.default.removeItem(at: root) }

        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try FileManager.default.createDirectory(
            at: fakeApp.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        try #"""
        #!/bin/bash
        test_name=''
        while [ "$#" -gt 0 ]; do
          if [ "$1" = -selftest ] && [ "$#" -ge 2 ]; then
            test_name="$2"
            break
          fi
          shift
        done
        [ -n "$test_name" ] || exit 86
        # Nur auf Verlangen: eine Sicherung hinterlassen, die der Runner vor dem
        # nächsten Test wiederherstellen will. Der Wiederherstellungs-Helfer
        # selbst darf sie nicht erneut anlegen.
        if [ "${FASTRA_TEST_FIXTURE_LEAVE_PASTEBOARD_BACKUP:-0}" = "1" ] \
           && [ -n "${FASTRA_SELFTEST_PASTEBOARD_DIR:-}" ] \
           && [ "$test_name" != soakpasteboardrestore ]; then
          mkdir -p "$FASTRA_SELFTEST_PASTEBOARD_DIR" || exit 87
          : > "$FASTRA_SELFTEST_PASTEBOARD_DIR/pasteboard-backup.plist"
        fi
        printf 'SELFTEST-RESULT v=1 test=%s status=PASS\n' "$test_name" >&2
        printf 'SELFTEST %s: PASS — Ersatz-Binary\n' "$test_name" >&2
        """#.write(to: fakeApp, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeApp.path
        )
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)
        var environment = [
            "PATH": isolatedPath,
            "FASTRA_GUI_LOCK_DIR": lock.path,
            "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
            // Der Sperrzustand des Test-Macs darf die Buchhaltung nicht
            // verschieben: Alle geprüften Namen sind fensterlos.
            "FASTRA_SELFTEST_TEST_CONSOLE_UNLOCKED": "1",
            "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
            "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
            "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                throwawayProductSavedStateDirectory(in: sandboxParent).path,
        ]
        if leaveBehindPasteboardBackup {
            environment["FASTRA_TEST_FIXTURE_LEAVE_PASTEBOARD_BACKUP"] = "1"
        }
        if tests.isEmpty {
            // Der Standardlauf validiert das Bundle vor der Fenster-Filterung.
            environment["FASTRA_SELFTEST_APP_BUNDLE"] = fakeBundle.path
            environment["FASTRA_SELFTEST_TEST_CONSOLE_LOCKED"] = "1"
            environment["FASTRA_TEST_OPEN_COMMAND"] = "/usr/bin/false"
            environment["FASTRA_PERFORMANCE_DATA_DIR"] = root.appendingPathComponent("performance").path
            environment["FASTRA_PERFORMANCE_BASELINE_RUN"] = "0"
        }
        environment.merge(extraEnvironment) { _, new in new }
        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path] + tests, environment: environment
        )
        if leaveBehindPasteboardBackup {
            #expect(result.output.contains("Zwischenablage-Sicherung: \(sandboxParent.path)/fastra-selftest-befunde-"))
        }
        return result
    }

    /// Bisher prüfte kein Test einen Lauf über mehrere Tests hinweg: Die
    /// Summenzeile und die Gegenprobe gegen die Auftragszahl sahen immer nur
    /// einen einzigen Test.
    @Test("Grüner Mehrtestlauf weist jeden angeforderten Test genau einmal aus")
    func multiTestRunAccountsEveryRequestedTest() throws {
        let tests = ["search", "project", "localization"]
        let result = try runSelfTestAccountingFixture(tests)

        #expect(result.status == 0, "Runner-Ausgabe: \(result.output)")
        #expect(result.output.contains(
            "PASS: 3 · echte FAILs: 0 · Umgebungs-FAILs: 0 · übersprungen: 0"
        ), "Summenzeile: \(result.output)")
        #expect(!result.output.contains("nicht ausgeführt"))
        #expect(!result.output.contains("Aufräumfehler"))
        #expect(!result.output.contains("Buchhaltung geht nicht auf"),
                "Runner-Ausgabe: \(result.output)")
        for test in tests {
            #expect(result.output.components(separatedBy:
                "SELFTEST-RESULT v=1 test=\(test) status=PASS").count - 1 == 1,
                "Ergebniszeile für \(test): \(result.output)")
        }
    }

    /// Bricht der Lauf mitten in der Liste ab, sind die restlichen Tests weder
    /// bestanden noch übersprungen. Genau dieser `break`-Pfad und die daraus
    /// abgeleitete Zahl `not_run_count` waren ungetestet.
    @Test("Abbruch mitten im Lauf zählt die restlichen Tests als nicht ausgeführt")
    func abortedRunCountsRemainingTestsAsNotRun() throws {
        let result = try runSelfTestAccountingFixture(
            ["search", "project", "localization"],
            leaveBehindPasteboardBackup: true
        )

        #expect(result.status == 2, "Runner-Ausgabe: \(result.output)")
        #expect(result.output.contains("PASS: 1"), "Summenzeile: \(result.output)")
        #expect(result.output.contains("Umgebungs-FAILs: 1"))
        #expect(result.output.contains("nicht ausgeführt: 1"),
                "Summenzeile: \(result.output)")
        #expect(result.output.contains(
            "SELFTEST-RESULT v=1 test=project status=ENV"))
        #expect(result.output.contains(
            "SELFTEST project: Umgebungsproblem — Zwischenablage konnte nicht zurückgegeben werden"
        ))
        #expect(result.output.contains(
            "1 weitere(r) Test(s) nach dem Abbruch nicht ausgeführt"))
        // Der dritte Test darf nach dem Abbruch nicht mehr gestartet worden sein.
        #expect(!result.output.contains("test=localization"),
                "Runner-Ausgabe: \(result.output)")
        #expect(!result.output.contains("Buchhaltung geht nicht auf"),
                "Runner-Ausgabe: \(result.output)")

    }

    /// Ein Aufräumfehler gehört keinem einzelnen Test: Er tritt zusätzlich zu
    /// den Ergebnissen auf. In `env_fail_count` gezählt, überstieg die Summe
    /// die Zahl der gelaufenen Tests. Trotzdem darf er einen sonst grünen Lauf
    /// nie als bestanden durchgehen lassen.
    @Test("Aufräumfehler nach grünem Lauf bleibt außerhalb der Pro-Test-Summe")
    func cleanupFailureAfterGreenRunStaysOutsideTestCounts() throws {
        let result = try runSelfTestAccountingFixture(
            ["search", "project"],
            extraEnvironment: ["FASTRA_SELFTEST_TEST_FINAL_CLEANUP_FAILURE": "1"]
        )

        #expect(result.status == 2, "Runner-Ausgabe: \(result.output)")
        #expect(result.output.contains(
            "PASS: 2 · echte FAILs: 0 · Umgebungs-FAILs: 0 · übersprungen: 0"
        ), "Summenzeile: \(result.output)")
        #expect(result.output.contains("Aufräumfehler: 1"),
                "Summenzeile: \(result.output)")
        #expect(result.output.contains("Abschließendes Runner-Aufräumen fehlgeschlagen"))
        #expect(!result.output.contains("nicht ausgeführt"))
        #expect(!result.output.contains("Buchhaltung geht nicht auf"),
                "Runner-Ausgabe: \(result.output)")
    }

    @Test("Defaults-Startfehler bleibt ENV; echte Fehler behalten Vorrang")
    func defaultsStartupFailureUsesStructuredEnvironmentResult() throws {
        let startupFailure = AppDefaults.startupFailureOutput(
            for: AppDefaultsError.registrationFailed, requestedSelfTest: "search"
        )
        let environment = try runSelfTestResultFixture(startupFailure, rawExit: 2)
        #expect(environment.status == 2, "Startfehler: \(environment.output)")
        #expect(environment.output.contains("echte FAILs: 0"))
        #expect(environment.output.contains("Umgebungs-FAILs: 1"))
        #expect(!environment.output.contains("Testprozess endete vorzeitig"))
        #expect(environment.output.contains("SELFTEST-RESULT v=1 test=search status=ENV"))

        for additionalResult in [
            "SELFTEST-RESULT v=1 test=search status=FAIL\n",
            "SELFTEST-RESULT v=2 test=search status=ENV\n"
        ] {
            let failure = try runSelfTestResultFixture(startupFailure + additionalResult, rawExit: 2)
            #expect(failure.status == 1, "Fehlerpriorität: \(failure.output)")
            #expect(failure.output.contains("echte FAILs: 1"))
            #expect(failure.output.contains("Umgebungs-FAILs: 0"))
        }

        let unreportedExit = try runSelfTestResultFixture("", rawExit: 2)
        #expect(unreportedExit.status == 1, "Unbekannter Abbruch: \(unreportedExit.output)")
        #expect(unreportedExit.output.contains("Testprozess endete vorzeitig"))
        #expect(unreportedExit.output.contains("echte FAILs: 1"))
    }

    @Test("Maschinenstatus bestimmt Ergebnis ohne mehrdeutige Textsuche")
    func structuredSelfTestResultStatusWins() throws {
        let realFailure = try runSelfTestResultFixture("""
        SELFTEST-RESULT v=1 test=search status=FAIL
        SELFTEST search: FAIL — echter Fehler; Umgebungsproblem nur als Zusatzdiagnose
        """)
        #expect(realFailure.status == 1, "Maschinen-FAIL: \(realFailure.output)")
        #expect(realFailure.output.contains("echte FAILs: 1"))
        #expect(realFailure.output.contains("Umgebungs-FAILs: 0"))
        #expect(realFailure.output.components(separatedBy:
            "SELFTEST-RESULT v=1 test=search status=FAIL").count - 1 == 1)

        let environment = try runSelfTestResultFixture("""
        SELFTEST-RESULT v=1 test=search status=ENV
        SELFTEST search: FAIL — Fokus ging verloren
        """)
        #expect(environment.status == 2, "Umgebungsstatus: \(environment.output)")
        #expect(environment.output.contains("echte FAILs: 0"))
        #expect(environment.output.contains("Umgebungs-FAILs: 1"))
        #expect(environment.output.components(separatedBy:
            "SELFTEST-RESULT v=1 test=search status=ENV").count - 1 == 1)

        let skipped = try runSelfTestResultFixture("""
        SELFTEST-RESULT v=1 test=search status=SKIP
        SELFTEST search: SKIP — optionale Stufe nicht verfügbar
        """)
        #expect(skipped.status == 2, "Übersprungener Test: \(skipped.output)")
        #expect(skipped.output.contains("übersprungen: 1"))
        #expect(skipped.output.components(separatedBy:
            "SELFTEST-RESULT v=1 test=search status=SKIP").count - 1 == 1)

        let machinePass = try runSelfTestResultFixture("""
        SELFTEST-RESULT v=1 test=search status=PASS
        SELFTEST search: FAIL — widersprüchliche alte Begleitzeile
        """)
        #expect(machinePass.status == 0, "Maschinen-PASS: \(machinePass.output)")
        #expect(machinePass.output.contains("PASS: 1"))
        #expect(machinePass.output.components(separatedBy:
            "SELFTEST-RESULT v=1 test=search status=PASS").count - 1 == 1)

        let legacy = try runSelfTestResultFixture(
            "SELFTEST search: PASS — altes Bundle"
        )
        #expect(legacy.status == 0, "Altbundle: \(legacy.output)")
        #expect(legacy.output.components(separatedBy:
            "SELFTEST-RESULT v=1 test=search status=PASS").count - 1 == 1)

        // Der reine Parser prüft die beschädigten Varianten. Ein vollständiger
        // Lauf bleibt nötig, um den eigenen Diagnosezweig des Runners samt
        // Exit-Code und kanonischem Maschinenstatus zu belegen.
        let malformed = try runSelfTestResultFixture("""
        SELFTEST-RESULT v=2 test=search status=MAYBE
        SELFTEST search: PASS — alte Begleitzeile
        """)
        #expect(malformed.status == 1, "Protokollfehler: \(malformed.output)")
        #expect(malformed.output.contains("Protokollfehler"))
        #expect(malformed.output.contains("echte FAILs: 1"))
        #expect(malformed.output.components(separatedBy:
            "SELFTEST-RESULT v=1 test=search status=FAIL").count - 1 == 1)
    }

    @Test(
        "Direktstarts erhalten die passende Aktivierungserlaubnis ohne LaunchServices",
        arguments: [
            "welcomenew", "newwindow", "projectinput", "help", "aboutshot", "bgscroll",
        ]
    )
    func backgroundWindowTestsUseDirectLaunch(testName: String) throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-background-routing-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra.app")
        let fakeBinary = fakeApp.appendingPathComponent("Contents/MacOS/Fastra")
        let fakeInfo = fakeApp.appendingPathComponent("Contents/Info.plist")
        let fakeOpen = root.appendingPathComponent("open")
        let fakeLSRegister = root.appendingPathComponent("lsregister")
        let openProbe = root.appendingPathComponent("open-called")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer { try? FileManager.default.removeItem(at: root) }

        for directory in [sandboxParent, fakeBinary.deletingLastPathComponent()] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "de.dm0.fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: fakeInfo)
        try """
        #!/bin/bash
        test_name=''
        while [ "$#" -gt 0 ]; do
          if [ "$1" = -selftest ] && [ "$#" -ge 2 ]; then
            test_name="$2"
            break
          fi
          shift
        done
        [ -n "$test_name" ] || exit 86
        expected_activation=0
        [ "$test_name" = bgscroll ] && expected_activation=1
        [ "${FASTRA_SELFTEST_ALLOW_ACTIVATION:-}" = "$expected_activation" ] || exit 87
        printf 'SELFTEST-RESULT v=1 test=%s status=PASS\n' "$test_name" >&2
        printf 'SELFTEST %s: PASS — Hintergrundstart\n' "$test_name" >&2
        """.write(to: fakeBinary, atomically: true, encoding: .utf8)
        try """
        #!/bin/bash
        touch "$FASTRA_TEST_OPEN_PROBE"
        exit 88
        """.write(to: fakeOpen, atomically: true, encoding: .utf8)
        try "#!/bin/bash\nexit 0\n"
            .write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        for executable in [fakeBinary, fakeOpen, fakeLSRegister] {
            try FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: executable.path
            )
        }
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)

        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, testName], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeBinary.path,
                "FASTRA_SELFTEST_APP_BUNDLE": fakeApp.path,
                "FASTRA_SELFTEST_TEST_CONSOLE_UNLOCKED": "1",
                "FASTRA_TEST_LSREGISTER": fakeLSRegister.path,
                "FASTRA_TEST_OPEN_COMMAND": fakeOpen.path,
                "FASTRA_TEST_OPEN_PROBE": openProbe.path,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
            ]
        )
        #expect(result.status == 0, "Hintergrundstart \(testName): \(result.output)")
        #expect(!FileManager.default.fileExists(atPath: openProbe.path))
    }

    @Test("Runner-Fristen berücksichtigen lange Tests und den konfigurierten Standard")
    func runnerTimeoutsRespectLongTestsAndDefault() throws {
        let library = performanceToolsDirectory.appendingPathComponent("selftest-timeouts.sh")
        let script = #"""
        . "$1"
        TIMEOUT_SECS=37
        timeout_for_test cmdw
        timeout_for_test print
        timeout_for_test search
        timeout_for_test leakscenario
        """#
        let result = try runTestProcess("/bin/bash", arguments: ["-c", script, "timeouts", library.path])
        #expect(result.status == 0, "Runner-Fristen: \(result.output)")
        let fields = result.output.split(whereSeparator: \.isWhitespace)
        try #require(fields.count == 4)
        let limits = try fields.map { try #require(Int($0)) }
        #expect(limits[0] >= 120)
        #expect(limits[1] >= 240)
        #expect(limits[2] == 37)
        #expect(limits[3] >= 120)
    }

    @Test("Reiner Fenster-Dump bleibt ein gezielter Diagnosemodus")
    func windowDumpIsNotPartOfStandardRun() throws {
        let standard = try runSelfTestAccountingFixture([])
        #expect(standard.status == 2, "\(standard.output)")
        #expect(standard.output.contains("SELFTEST findbar: SKIP"))
        #expect(standard.output.contains("SELFTEST-RESULT v=1 test=search status=PASS"))
        #expect(!standard.output.contains("SELFTEST windows:"))
        #expect(!standard.output.contains("test=windows status="))

        let explicit = try runSelfTestAccountingFixture(["windows"])
        #expect(explicit.status == 0, "\(explicit.output)")
        #expect(explicit.output.contains("SELFTEST-RESULT v=1 test=windows status=PASS"))

        #expect(try SelfTest.launchDescriptors().contains(
            .init(name: "windows", start: .mainQueue)
        ))
    }

    @Test("LaunchServices-Besitz verlangt die passende gespeicherte Startidentität")
    func launchServicesOwnershipRejectsMissingOrMismatchedToken() throws {
        let script = #"""
        set -u
        . "$1"
        . "$2"
        # Die Shell selbst lebt während aller Abfragen. Nur der gespeicherte
        # Beleg wechselt — so lässt sich Wiederverwendung ohne fremde PID prüfen.
        current_token=$(fastra_test_pid_token "$$")
        [ -n "$current_token" ] || exit 90
        STARTED_PID_TOKENS=("frühere-startidentität" "$current_token")
        tracked_pid_is_owned "$$" 1 || exit 91
        ! tracked_pid_is_owned "$$" 0 || exit 92
        ! tracked_pid_is_owned "$$" 2 || exit 93
        STARTED_PID_TOKENS=()
        ! tracked_pid_is_owned "$$" 0 || exit 94
        """#
        let result = try runTestProcess("/bin/bash", arguments: [
            "-c", script, "ownership-fixture",
            performanceToolsDirectory.appendingPathComponent("test-process-tree.sh").path,
            performanceToolsDirectory.appendingPathComponent("selftest-process-ownership.sh").path,
        ])
        #expect(result.status == 0, "LaunchServices-Besitz: \(result.output)")
    }

    @Test("Fertiger Fokustest wartet nicht auf Aktivierung und übergibt nur gesetzte Aufnahmeziele",
          arguments: ["", "/tmp/review with spaces"], [false, true])
    func finishedForegroundSelftestSkipsActivationDelay(
        reviewDirectory: String, captureUnavailable: Bool
    ) throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-focus-result-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra.app")
        let fakeBinary = fakeApp.appendingPathComponent("Contents/MacOS/Fastra")
        let fakeInfo = fakeApp.appendingPathComponent("Contents/Info.plist")
        let fakeOpen = root.appendingPathComponent("open")
        let fakeLSRegister = root.appendingPathComponent("lsregister")
        let sleepProbe = root.appendingPathComponent("activation-sleep")
        let environmentProbe = root.appendingPathComponent("optional-environment")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer { try? FileManager.default.removeItem(at: root) }

        for directory in [sandboxParent, fakeBinary.deletingLastPathComponent()] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "de.dm0.fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: fakeInfo)
        try "#!/bin/bash\nexit 90\n"
            .write(to: fakeBinary, atomically: true, encoding: .utf8)
        try """
        #!/bin/bash
        errfile=''
        activation_allowed=0
        while [ "$#" -gt 0 ]; do
          case "$1" in
            --stderr) errfile="$2"; shift 2 ;;
            --env)
              [ "$2" = 'FASTRA_SELFTEST_ALLOW_ACTIVATION=1' ] && activation_allowed=1
              case "$2" in
                FASTRA_DIFFSELECTION_DIR=*|FASTRA_REMOTE_DIALOG_DIR=*|FASTRA_EDITOR_OPTIONS_DIR=*|FASTRA_SOFTWRAPINDENT_*)
                  printf '%s\\n' "$2" >> "$FASTRA_TEST_OPTIONAL_ENV_PROBE" ;;
              esac
              shift 2
              ;;
            *) shift ;;
          esac
        done
        [ "$activation_allowed" -eq 1 ] || exit 88
        [ -n "$errfile" ] || exit 89
        if [ "$FASTRA_TEST_CAPTURE_UNAVAILABLE" = 1 ]; then
          printf '%s\n' 'SELFTEST_CAPTURE preflight=true window=42 visible=true key=true' \
            'SELFTEST_CAPTURE window=42 outcome=completed exit=1 stderr="Fenster fehlt"' \
            'Weitere App-Ausgabe bleibt in der Sandbox' \
            'SELFTEST-RESULT v=1 test=searchapproval status=ENV' > "$errfile"
        else
          printf '%s\n' 'SELFTEST-RESULT v=1 test=cmdw status=PASS' > "$errfile"
          printf '%s\n' 'SELFTEST cmdw: PASS — früh fertig' >> "$errfile"
        fi
        """.write(to: fakeOpen, atomically: true, encoding: .utf8)
        try "#!/bin/bash\nexit 0\n"
            .write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        for executable in [fakeBinary, fakeOpen, fakeLSRegister] {
            try FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: executable.path
            )
        }
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)
        let fakeSleep = root.appendingPathComponent("bin/sleep")
        try """
        #!/bin/bash
        if [ "${1:-}" = 1 ]; then
          touch "$FASTRA_TEST_ACTIVATION_SLEEP_PROBE"
          exit 0
        fi
        exec /bin/sleep "$@"
        """.write(to: fakeSleep, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeSleep.path
        )

        let test = captureUnavailable ? "searchapproval" : "cmdw"
        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, test], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeBinary.path,
                "FASTRA_SELFTEST_APP_BUNDLE": fakeApp.path,
                "FASTRA_SELFTEST_TEST_CONSOLE_UNLOCKED": "1",
                "FASTRA_TEST_ACTIVATION_SLEEP_PROBE": sleepProbe.path,
                "FASTRA_TEST_CAPTURE_UNAVAILABLE": captureUnavailable ? "1" : "0",
                "FASTRA_TEST_OPTIONAL_ENV_PROBE": environmentProbe.path,
                "FASTRA_DIFFSELECTION_DIR": reviewDirectory,
                "FASTRA_REMOTE_DIALOG_DIR": reviewDirectory,
                "FASTRA_EDITOR_OPTIONS_DIR": reviewDirectory,
                "FASTRA_SOFTWRAPINDENT_DIR": reviewDirectory,
                "FASTRA_SOFTWRAPINDENT_REVIEW_DIR": reviewDirectory,
                "FASTRA_SOFTWRAPINDENT_REVIEW_WIDTH": reviewDirectory,
                "FASTRA_TEST_LSREGISTER": fakeLSRegister.path,
                "FASTRA_TEST_OPEN_COMMAND": fakeOpen.path,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
            ]
        )
        #expect(result.status == (captureUnavailable ? 2 : 0), "Frühes Ergebnis: \(result.output)")
        if captureUnavailable {
            let lines = result.output.split(separator: "\n")
            #expect(lines.filter { $0 == "SELFTEST-RESULT v=1 test=searchapproval status=ENV" }.count == 1)
            #expect(lines.contains("SELFTEST_CAPTURE preflight=true window=42 visible=true key=true"))
            #expect(lines.contains(#"SELFTEST_CAPTURE window=42 outcome=completed exit=1 stderr="Fenster fehlt""#))
            #expect(!result.output.contains("Weitere App-Ausgabe bleibt in der Sandbox"))
        }
        #expect(!FileManager.default.fileExists(atPath: sleepProbe.path))
        let forwarded = (try? String(contentsOf: environmentProbe, encoding: .utf8))?
            .split(separator: "\n").map(String.init) ?? []
        let keys = ["FASTRA_DIFFSELECTION_DIR", "FASTRA_REMOTE_DIALOG_DIR",
                    "FASTRA_EDITOR_OPTIONS_DIR", "FASTRA_SOFTWRAPINDENT_DIR",
                    "FASTRA_SOFTWRAPINDENT_REVIEW_DIR", "FASTRA_SOFTWRAPINDENT_REVIEW_WIDTH"]
        #expect(forwarded == (reviewDirectory.isEmpty ? [] : keys.map { "\($0)=\(reviewDirectory)" }),
                "Optionale Aufnahmeziele: \(forwarded)")
    }

    @Test(
        "Fokustest-Prozess wird sofort oder nach belegter Sichtbarkeit aktiviert",
        arguments: [false, true]
    )
    func knownForegroundProcessIsActivatedImmediately(delayedLaunch: Bool) throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-focus-immediate-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra.app")
        let fakeBinary = fakeApp.appendingPathComponent("Contents/MacOS/Fastra")
        let fakeSource = root.appendingPathComponent("focus-app.c")
        let fakeInfo = fakeApp.appendingPathComponent("Contents/Info.plist")
        let fakeOpen = root.appendingPathComponent("open")
        let fakeLSRegister = root.appendingPathComponent("lsregister")
        let activationProbe = root.appendingPathComponent("activated")
        let childReady = root.appendingPathComponent("child-ready")
        let childPIDFile = root.appendingPathComponent("child.pid")
        let prematureSleep = root.appendingPathComponent("premature-sleep")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        var cleanupBinaryPath: String?
        defer {
            if let pidText = try? String(
                contentsOf: childPIDFile, encoding: .utf8
            ).trimmingCharacters(in: .whitespacesAndNewlines),
               let pid = Int32(pidText) {
                stopTestFixtureProcess(pid, marker: cleanupBinaryPath ?? fakeBinary.path)
            }
            try? FileManager.default.removeItem(at: root)
        }

        for directory in [sandboxParent, fakeBinary.deletingLastPathComponent()] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "de.dm0.fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: fakeInfo)
        try """
        #include <stdio.h>
        #include <stdlib.h>
        #include <unistd.h>
        int main(void) {
            const char *ready = getenv("FASTRA_TEST_CHILD_READY");
            const char *activation = getenv("FASTRA_TEST_ACTIVATION_PROBE");
            if (ready == NULL || activation == NULL) return 85;
            FILE *marker = fopen(ready, "w");
            if (marker == NULL) return 86;
            fclose(marker);
            int ticks = 0;
            while (access(activation, F_OK) != 0) {
                if (++ticks >= 300) {
                    fprintf(stderr, "SELFTEST-RESULT v=1 test=cmdw status=FAIL\\n");
                    fprintf(stderr, "SELFTEST cmdw: FAIL - Aktivierung blieb aus\\n");
                    fflush(stderr);
                    return 87;
                }
                usleep(10000);
            }
            fprintf(stderr, "SELFTEST-RESULT v=1 test=cmdw status=PASS\\n");
            fprintf(stderr, "SELFTEST cmdw: PASS - sofort aktiviert\\n");
            fflush(stderr);
            return 0;
        }
        """.write(to: fakeSource, atomically: true, encoding: .utf8)
        let compile = try runTestProcess(
            "/usr/bin/clang", arguments: [fakeSource.path, "-o", fakeBinary.path]
        )
        try #require(compile.status == 0, "Fake-App-Kompilierung: \(compile.output)")
        try """
        #!/bin/bash
        errfile=''
        while [ "$#" -gt 0 ]; do
          case "$1" in
            --stderr) errfile="$2"; shift 2 ;;
            --args) shift; break ;;
            *) shift ;;
          esac
        done
        [ -n "$errfile" ] || exit 88
        start_child() {
          "$FASTRA_TEST_FAKE_BINARY" "$@" > /dev/null 2> "$errfile" &
          child_pid=$!
          printf '%s\n' "$child_pid" > "$FASTRA_TEST_CHILD_PID"
          attempt=0
          while [ "$attempt" -lt 100 ]; do
            if [ -e "$FASTRA_TEST_CHILD_READY" ]; then
              disown "$child_pid" 2>/dev/null || true
              return 0
            fi
            /bin/sleep 0.02
            attempt=$((attempt + 1))
          done
          kill -KILL "$child_pid" 2>/dev/null || true
          wait "$child_pid" 2>/dev/null || true
          return 89
        }
        if [ "${FASTRA_TEST_DELAYED_LAUNCH:-0}" = 1 ]; then
          (
            /bin/sleep 0.2
            start_child "$@"
          ) &
          launcher_pid=$!
          disown "$launcher_pid" 2>/dev/null || true
          exit 0
        fi
        start_child "$@"
        """.write(to: fakeOpen, atomically: true, encoding: .utf8)
        try "#!/bin/bash\nexit 0\n"
            .write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        for executable in [fakeOpen, fakeLSRegister] {
            try FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: executable.path
            )
        }
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)
        let fakeOsascript = root.appendingPathComponent("bin/osascript")
        let fakeSleep = root.appendingPathComponent("bin/sleep")
        try "#!/bin/bash\n: > \"$FASTRA_TEST_ACTIVATION_PROBE\"\n"
            .write(to: fakeOsascript, atomically: true, encoding: .utf8)
        try """
        #!/bin/bash
        if [ "${1:-}" = 1 ] && [ ! -e "$FASTRA_TEST_CHILD_READY" ]; then
          printf 'waited\n' >> "$FASTRA_TEST_PREMATURE_SLEEP_PROBE"
        fi
        exec /bin/sleep "$@"
        """.write(to: fakeSleep, atomically: true, encoding: .utf8)
        for executable in [fakeOsascript, fakeSleep] {
            try FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: executable.path
            )
        }

        let canonicalFakeApp = try #require(canonicalPath(for: fakeApp))
        let canonicalFakeBinary = canonicalFakeApp + "/Contents/MacOS/Fastra"
        cleanupBinaryPath = canonicalFakeBinary
        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, "cmdw"], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeBinary.path,
                "FASTRA_SELFTEST_APP_BUNDLE": fakeApp.path,
                "FASTRA_SELFTEST_TEST_CONSOLE_UNLOCKED": "1",
                "FASTRA_TEST_ACTIVATION_PROBE": activationProbe.path,
                "FASTRA_TEST_CHILD_READY": childReady.path,
                "FASTRA_TEST_CHILD_PID": childPIDFile.path,
                "FASTRA_TEST_DELAYED_LAUNCH": delayedLaunch ? "1" : "0",
                "FASTRA_TEST_FAKE_BINARY": canonicalFakeBinary,
                "FASTRA_TEST_LSREGISTER": fakeLSRegister.path,
                "FASTRA_TEST_OPEN_COMMAND": fakeOpen.path,
                "FASTRA_TEST_PREMATURE_SLEEP_PROBE": prematureSleep.path,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
            ]
        )
        #expect(result.status == 0, "Sofortige Aktivierung: \(result.output)")
        #expect(FileManager.default.fileExists(atPath: activationProbe.path))
        let waits = ((try? String(
            contentsOf: prematureSleep, encoding: .utf8
        )) ?? "").split(whereSeparator: \.isNewline).count
        if delayedLaunch {
            // Der App-Prozess entsteht erst nach Rückkehr von `open`: Der
            // Missing-PID-Zweig muss warten und anschließend erneut suchen.
            // Ein `continue` ohne Pause ließe die Mach-O-Fixture nach drei
            // Sekunden mit dem strukturierten FAIL enden.
            #expect(waits >= 1)
        } else {
            // Die schon vor `activate_app` gemerkte PID darf ohne die frühere
            // pauschale Anfangssekunde aktiviert werden.
            #expect(waits == 0)
        }
    }

    @Test("Früh beendeter LaunchServices-Test wird ohne Wanduhr-Timeout gemeldet")
    func launchServicesProcessDeathIsReportedImmediately() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-focus-early-exit-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra.app")
        let fakeBinary = fakeApp.appendingPathComponent("Contents/MacOS/Fastra")
        let fakeSource = root.appendingPathComponent("focus-app.c")
        let fakeInfo = fakeApp.appendingPathComponent("Contents/Info.plist")
        let fakeOpen = root.appendingPathComponent("open")
        let fakeLSRegister = root.appendingPathComponent("lsregister")
        let childReady = root.appendingPathComponent("child-ready")
        let childRelease = root.appendingPathComponent("child-release")
        let childPIDFile = root.appendingPathComponent("child.pid")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        var canonicalFakeBinary: String?
        defer {
            if let pidText = try? String(
                contentsOf: childPIDFile, encoding: .utf8
            ).trimmingCharacters(in: .whitespacesAndNewlines),
               let pid = Int32(pidText) {
                stopTestFixtureProcess(pid, marker: canonicalFakeBinary ?? fakeBinary.path)
            }
            try? FileManager.default.removeItem(at: root)
        }

        for directory in [sandboxParent, fakeBinary.deletingLastPathComponent()] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "de.dm0.fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: fakeInfo)
        try """
        #include <stdio.h>
        #include <stdlib.h>
        #include <unistd.h>
        int main(void) {
            const char *ready = getenv("FASTRA_TEST_CHILD_READY");
            const char *release = getenv("FASTRA_TEST_CHILD_RELEASE");
            if (ready == NULL || release == NULL) return 85;
            FILE *marker = fopen(ready, "w");
            if (marker == NULL) return 86;
            fclose(marker);
            while (access(release, F_OK) != 0) usleep(10000);
            return 73;
        }
        """.write(to: fakeSource, atomically: true, encoding: .utf8)
        let compile = try runTestProcess(
            "/usr/bin/clang", arguments: [fakeSource.path, "-o", fakeBinary.path]
        )
        try #require(compile.status == 0, "Fake-App-Kompilierung: \(compile.output)")
        try """
        #!/bin/bash
        while [ "$#" -gt 0 ]; do
          case "$1" in
            --args) shift; break ;;
            *) shift ;;
          esac
        done
        "$FASTRA_TEST_FAKE_BINARY" "$@" >/dev/null 2>&1 &
        child_pid=$!
        printf '%s\n' "$child_pid" > "$FASTRA_TEST_CHILD_PID"
        tick=0
        while [ ! -e "$FASTRA_TEST_CHILD_READY" ] && [ "$tick" -lt 100 ]; do
          /bin/sleep 0.01
          tick=$((tick + 1))
        done
        [ -e "$FASTRA_TEST_CHILD_READY" ] || exit 89
        (
          /bin/sleep 0.5
          : > "$FASTRA_TEST_CHILD_RELEASE"
        ) &
        release_pid=$!
        disown "$release_pid" 2>/dev/null || true
        disown "$child_pid" 2>/dev/null || true
        exit 0
        """.write(to: fakeOpen, atomically: true, encoding: .utf8)
        try "#!/bin/bash\nexit 0\n"
            .write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)
        let fakeOsascript = root.appendingPathComponent("bin/osascript")
        try "#!/bin/bash\nexit 0\n"
            .write(to: fakeOsascript, atomically: true, encoding: .utf8)
        for executable in [fakeBinary, fakeOpen, fakeLSRegister, fakeOsascript] {
            try FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: executable.path
            )
        }

        let canonicalFakeApp = try #require(canonicalPath(for: fakeApp))
        canonicalFakeBinary = canonicalFakeApp + "/Contents/MacOS/Fastra"
        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, "cmdw"], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeBinary.path,
                "FASTRA_SELFTEST_APP_BUNDLE": fakeApp.path,
                "FASTRA_SELFTEST_TEST_CONSOLE_UNLOCKED": "1",
                "FASTRA_TEST_CHILD_PID": childPIDFile.path,
                "FASTRA_TEST_CHILD_READY": childReady.path,
                "FASTRA_TEST_CHILD_RELEASE": childRelease.path,
                "FASTRA_TEST_FAKE_BINARY": canonicalFakeBinary ?? fakeBinary.path,
                "FASTRA_TEST_LSREGISTER": fakeLSRegister.path,
                "FASTRA_TEST_OPEN_COMMAND": fakeOpen.path,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
            ]
        )
        #expect(result.status == 1, "Frühes LaunchServices-Ende: \(result.output)")
        #expect(result.output.contains("LaunchServices-Testprozess endete vorzeitig"))
        #expect(!result.output.contains("Runner-Timeout"))
        let launchMetric = result.output.split(whereSeparator: \.isWhitespace)
            .first { $0.hasPrefix("launch_to_result_ms=") }
        let launchMilliseconds = launchMetric.flatMap {
            Int($0.dropFirst("launch_to_result_ms=".count))
        }
        let measuredMilliseconds = try #require(
            launchMilliseconds,
            "Runner lieferte keine Start-bis-Ergebnis-Messung: \(result.output)"
        )
        #expect(measuredMilliseconds < 10_000,
                "Frühes Prozessende brauchte \(measuredMilliseconds) ms")
    }

    @Test("Nicht beendbarer Aktivierungshelfer bleibt ohne blockierendes wait erfasst")
    func activationTerminationFailureRemainsBounded() throws {
        let script = #"""
        set -u
        . "$1"
        . "$2"
        token=$(fastra_test_pid_token "$$")
        [ -n "$token" ] || exit 90
        ACTIVATION_PID="$$"
        ACTIVATION_PID_TOKEN="$token"
        signals=()
        # Die Shell bleibt live. Der Test protokolliert die angeforderten
        # Signale für ihre echte Identität, ohne sie selbst zu senden.
        kill() {
            [ "$#" -eq 2 ] && [ "$2" = "$$" ] || exit 91
            signals+=("$1")
        }
        sleep() { :; }
        wait() { printf 'UNEXPECTED_WAIT\n'; }

        terminate_activation_process
        [ "$?" -eq 1 ] || exit 92
        [ "${signals[*]}" = "-TERM -KILL" ] || exit 93
        [ "$ACTIVATION_PID" = "$$" ] && [ "$ACTIVATION_PID_TOKEN" = "$token" ] || exit 94
        printf 'ACTIVE_IDENTITY_RETAINED\n'
        """#
        let result = try runTestProcess("/bin/bash", arguments: [
            "-c", script, "activation-fixture",
            performanceToolsDirectory.appendingPathComponent("test-process-tree.sh").path,
            performanceToolsDirectory.appendingPathComponent("selftest-process-ownership.sh").path,
        ], timeout: 10)
        #expect(result.status == 0, "\(result.output)")
        #expect(!result.output.contains("UNEXPECTED_WAIT"), "\(result.output)")
        #expect(result.output.contains("ACTIVE_IDENTITY_RETAINED"), "\(result.output)")
    }

    @Test("Signal beendet den noch wartenden System-Events-Helfer")
    func signalCleanupStopsActivationProcess() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-activation-signal-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra.app")
        let fakeBinary = fakeApp.appendingPathComponent("Contents/MacOS/Fastra")
        let fakeSource = root.appendingPathComponent("focus-app.c")
        let fakeInfo = fakeApp.appendingPathComponent("Contents/Info.plist")
        let fakeOpen = root.appendingPathComponent("open")
        let fakeLSRegister = root.appendingPathComponent("lsregister")
        let childReady = root.appendingPathComponent("child-ready")
        let childPIDFile = root.appendingPathComponent("child.pid")
        let activationReady = root.appendingPathComponent("activation-ready")
        let activationPIDFile = root.appendingPathComponent("activation.pid")
        let activationPrebookReady = root.appendingPathComponent("activation-prebook-ready")
        let activationPrebookHook = root.appendingPathComponent("activation-prebook-hook")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        var canonicalFakeBinary: String?
        defer {
            // Die PID-Dateien gelten auch bei einem Throw vor dem Testergebnis.
            // Der gemeinsame Helfer prüft zusätzlich Marker und Startidentität.
            for (file, marker) in [
                (childPIDFile, canonicalFakeBinary ?? fakeBinary.path),
                (activationPIDFile, root.appendingPathComponent("bin/osascript").path),
            ] {
                if let text = try? String(contentsOf: file, encoding: .utf8),
                   let pid = pid_t(text.trimmingCharacters(in: .whitespacesAndNewlines)) {
                    stopTestFixtureProcess(pid, marker: marker)
                }
            }
            try? FileManager.default.removeItem(at: root)
        }

        for directory in [sandboxParent, fakeBinary.deletingLastPathComponent()] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "de.dm0.fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: fakeInfo)
        try """
        #include <signal.h>
        #include <stdio.h>
        #include <stdlib.h>
        #include <unistd.h>
        static void stop(int signal_number) { _exit(0); }
        int main(void) {
            const char *ready = getenv("FASTRA_TEST_CHILD_READY");
            if (ready == NULL) return 85;
            signal(SIGTERM, stop);
            FILE *marker = fopen(ready, "w");
            if (marker == NULL) return 86;
            fclose(marker);
            for (;;) pause();
        }
        """.write(to: fakeSource, atomically: true, encoding: .utf8)
        let compile = try runTestProcess(
            "/usr/bin/clang", arguments: [fakeSource.path, "-o", fakeBinary.path]
        )
        try #require(compile.status == 0, "Fake-App-Kompilierung: \(compile.output)")
        try """
        #!/bin/bash
        while [ "$#" -gt 0 ]; do
          case "$1" in
            --args) shift; break ;;
            *) shift ;;
          esac
        done
        "$FASTRA_TEST_FAKE_BINARY" "$@" >/dev/null 2>&1 &
        child_pid=$!
        printf '%s\n' "$child_pid" > "$FASTRA_TEST_CHILD_PID"
        tick=0
        while [ ! -e "$FASTRA_TEST_CHILD_READY" ] && [ "$tick" -lt 100 ]; do
          /bin/sleep 0.01
          tick=$((tick + 1))
        done
        [ -e "$FASTRA_TEST_CHILD_READY" ] || exit 89
        disown "$child_pid" 2>/dev/null || true
        exit 0
        """.write(to: fakeOpen, atomically: true, encoding: .utf8)
        try "#!/bin/bash\nexit 0\n"
            .write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)
        let fakeOsascript = root.appendingPathComponent("bin/osascript")
        try """
        #!/bin/bash
        printf '%s\n' "$$" > "$FASTRA_TEST_ACTIVATION_PID"
        trap 'exit 0' TERM INT
        : > "$FASTRA_TEST_ACTIVATION_READY"
        while :; do /bin/sleep 1; done
        """.write(to: fakeOsascript, atomically: true, encoding: .utf8)
        try """
        #!/bin/bash
        tick=0
        while [ ! -e "$FASTRA_TEST_ACTIVATION_READY" ] && [ "$tick" -lt 100 ]; do
          /bin/sleep 0.01
          tick=$((tick + 1))
        done
        [ -e "$FASTRA_TEST_ACTIVATION_READY" ] || exit 89
        : > "$FASTRA_TEST_ACTIVATION_PREBOOK_READY"
        # Das Signal entsteht im Hook selbst und damit sicher vor der globalen
        # PID-Buchung. Eine feste Pause könnte unter Last unbemerkt verstreichen.
        kill -TERM "$PPID"
        """.write(to: activationPrebookHook, atomically: true, encoding: .utf8)
        for executable in [
            fakeBinary, fakeOpen, fakeLSRegister, fakeOsascript, activationPrebookHook,
        ] {
            try FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: executable.path
            )
        }

        let canonicalFakeApp = try #require(canonicalPath(for: fakeApp))
        canonicalFakeBinary = canonicalFakeApp + "/Contents/MacOS/Fastra"
        // Der Hook löst das Signal selbst aus. Der äußere Test muss deshalb
        // nur begrenzt auf Ende und Ausgabe warten, ohne einen zweiten Poller.
        let result = try runTestProcess("/bin/bash", arguments: [runner.path, "cmdw"], environment: [
            "PATH": isolatedPath,
            "FASTRA_GUI_LOCK_DIR": lock.path,
            "FASTRA_SELFTEST_APP_BIN": fakeBinary.path,
            "FASTRA_SELFTEST_APP_BUNDLE": fakeApp.path,
            "FASTRA_SELFTEST_TEST_CONSOLE_UNLOCKED": "1",
            "FASTRA_TEST_ACTIVATION_PID": activationPIDFile.path,
            "FASTRA_TEST_ACTIVATION_PREBOOK_HOOK": activationPrebookHook.path,
            "FASTRA_TEST_ACTIVATION_PREBOOK_READY": activationPrebookReady.path,
            "FASTRA_TEST_ACTIVATION_READY": activationReady.path,
            "FASTRA_TEST_CHILD_PID": childPIDFile.path,
            "FASTRA_TEST_CHILD_READY": childReady.path,
            "FASTRA_TEST_FAKE_BINARY": canonicalFakeBinary ?? fakeBinary.path,
            "FASTRA_TEST_LSREGISTER": fakeLSRegister.path,
            "FASTRA_TEST_OPEN_COMMAND": fakeOpen.path,
            "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
            "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
            "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                throwawayProductSavedStateDirectory(in: sandboxParent).path,
        ], timeout: 20)

        try #require(FileManager.default.fileExists(atPath: activationPrebookReady.path))
        try #require(FileManager.default.fileExists(atPath: activationReady.path))
        let childPID = try #require(Int32(try String(
            contentsOf: childPIDFile, encoding: .utf8
        ).trimmingCharacters(in: .whitespacesAndNewlines)))
        let activationPID = try #require(Int32(try String(
            contentsOf: activationPIDFile, encoding: .utf8
        ).trimmingCharacters(in: .whitespacesAndNewlines)))

        #expect(result.status != 0, "Signal muss den Runner beenden: \(result.output)")
        func processIsLive(_ pid: Int32) -> Bool {
            guard let result = try? runTestProcess(
                "/bin/ps", arguments: ["-p", "\(pid)", "-o", "stat="]
            ), result.status == 0 else {
                return false
            }
            let state = result.output.trimmingCharacters(in: .whitespacesAndNewlines)
            return !state.isEmpty && !state.hasPrefix("Z")
        }
        #expect(!processIsLive(activationPID),
                "System-Events-Helfer blieb nach Runner-Signal aktiv")
        #expect(!processIsLive(childPID),
                "Fastra-Fixture blieb nach Runner-Signal aktiv")
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: sandboxParent.path
        ).isEmpty)
    }

    @Test("Fehlende Bildschirmfreigabe startet kein Aufnahme-Werkzeug")
    func deniedScreenCaptureUsesOnlyFallback() {
        var systemCalls = 0
        var fallbackCalls = 0
        var denied: String?
        SelfTestCaptureRouting.capture(
            screenCaptureAllowed: false,
            systemCapture: { callback in
                systemCalls += 1
                callback("system")
            },
            fallback: {
                fallbackCalls += 1
                return "fallback"
            },
            completion: { denied = $0 }
        )
        #expect(denied == "fallback")
        #expect(systemCalls == 0)
        #expect(fallbackCalls == 1)

        var allowed: String?
        var pending: ((String?) -> Void)?
        SelfTestCaptureRouting.capture(
            screenCaptureAllowed: true,
            systemCapture: { callback in
                systemCalls += 1
                pending = callback
            },
            fallback: {
                fallbackCalls += 1
                return "fallback"
            },
            completion: { allowed = $0 }
        )
        // Die Aufnahme darf später antworten; bis dahin weder Abschluss noch Fallback.
        #expect(allowed == nil)
        #expect(fallbackCalls == 1)
        pending?("system")
        #expect(allowed == "system")
        #expect(systemCalls == 1)
        #expect(fallbackCalls == 1)

        var failedSystem: String?
        SelfTestCaptureRouting.capture(
            screenCaptureAllowed: true,
            systemCapture: { callback in pending = callback },
            fallback: { fallbackCalls += 1; return "fallback" },
            completion: { failedSystem = $0 }
        )
        #expect(failedSystem == nil)
        pending?(nil)
        #expect(failedSystem == "fallback")
        #expect(fallbackCalls == 2)
    }

    @Test("Soak-Kopie löst Links auf und lässt Originale unangetastet")
    func soakFixtureCopyResolvesSymlinks() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-soak-copy-test-\(UUID().uuidString)")
        let source = root.appendingPathComponent("source")
        let destination = root.appendingPathComponent("destination")
        let original = root.appendingPathComponent("original.md")
        let linkedFile = source.appendingPathComponent("linked.md")
        let helper = performanceToolsDirectory.appendingPathComponent("test-sandbox.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: source, withIntermediateDirectories: true
        )
        try "original\n".write(to: original, atomically: true, encoding: .utf8)
        try FileManager.default.createSymbolicLink(
            at: linkedFile, withDestinationURL: original
        )

        let script = """
        set -u
        . "$1"
        copy_fastra_test_directory_resolving_symlinks "$2" "$3" || exit 91
        [ -f "$3/linked.md" ] && [ ! -L "$3/linked.md" ] || exit 92
        printf 'sandbox\n' > "$3/linked.md"
        [ "$(cat "$4")" = original ] || exit 93
        """
        let result = try runTestProcess(
            "/bin/bash",
            arguments: [
                "-c", script, "soak-copy", helper.path, source.path,
                destination.path, original.path,
            ]
        )
        #expect(result.status == 0, "Sichere Soak-Kopie: \(result.output)")
    }

    /// Vier Kombinationen aus 24-Stunden-Frist und Besitznachweis (`owner-pid`
    /// plus `owner-started`) in eigenen Sandbox-Elternordnern prüfen.
    /// Das Fixture-Alter mit `touch -t` setzen.
    @Test("Stale-Aufräumer achtet auf 24-Stunden-Frist und Besitznachweis")
    func staleSandboxPurgeRespectsAgeAndOwnership() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-stale-sandbox-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let helper = performanceToolsDirectory.appendingPathComponent("test-sandbox.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )

        // Rohes Literal: Die `\n` im `printf` und die Zeilenfortsetzung gehören
        // der Shell, nicht Swift.
        let script = #"""
        set -u
        . "$1"
        FASTRA_TEST_SANDBOX_PARENT="$2"
        kind=unit-tests
        # Genau die Startzeit-Schreibweise, die `create_fastra_test_sandbox`
        # in `owner-started` ablegt — inklusive derselben Trimmung.
        own_started=$(ps -p $$ -o lstart= 2>/dev/null \
            | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')
        [ -n "$own_started" ] || exit 90
        # Ein sofort abgeholtes Kind: Diese PID lebt danach sicher nicht mehr.
        /bin/sh -c 'exit 0' &
        dead_pid=$!
        wait "$dead_pid" 2>/dev/null || true

        make_sandbox() {
          local directory="$FASTRA_TEST_SANDBOX_PARENT/fastra-$kind.$1"
          mkdir -p "$directory" || exit 91
          printf '%s\n' "$2" > "$directory/owner-pid" || exit 91
          printf '%s\n' "$3" > "$directory/owner-started" || exit 91
          # Das Alter ZULETZT setzen: Jede Datei darin frischt die mtime auf.
          touch -t "$(date -r "$4" +%Y%m%d%H%M.%S)" "$directory" || exit 91
        }

        now=$(date +%s)
        make_sandbox dead "$dead_pid" "$own_started" $((now - 90000))
        make_sandbox live "$$" "$own_started" $((now - 90000))
        make_sandbox restarted "$$" 'Mon Jan  1 00:00:00 2001' $((now - 90000))
        # 86000 Sekunden sind knapp unter der Frist: bleibt trotz toten Besitzers.
        make_sandbox young "$dead_pid" "$own_started" $((now - 86000))

        purge_stale_fastra_test_sandboxes "$kind" || exit 92

        [ ! -d "$FASTRA_TEST_SANDBOX_PARENT/fastra-$kind.dead" ] || exit 1
        [ -d "$FASTRA_TEST_SANDBOX_PARENT/fastra-$kind.live" ] || exit 2
        [ ! -d "$FASTRA_TEST_SANDBOX_PARENT/fastra-$kind.restarted" ] || exit 3
        [ -d "$FASTRA_TEST_SANDBOX_PARENT/fastra-$kind.young" ] || exit 4

        # Eine unbekannte Art räumt nichts ab und meldet 2.
        purge_stale_fastra_test_sandboxes nonsense
        [ "$?" -eq 2 ] || exit 5
        """#
        let result = try runTestProcess(
            "/bin/bash",
            arguments: ["-c", script, "stale-sandbox", helper.path, sandboxParent.path]
        )
        #expect(result.status == 0, "Stale-Aufräumer: \(result.output)")
        let remaining = try FileManager.default
            .contentsOfDirectory(atPath: sandboxParent.path).sorted()
        #expect(remaining == ["fastra-unit-tests.live", "fastra-unit-tests.young"],
                "Übrig geblieben: \(remaining)")
    }

    @Test("Defaults-Registry wird vor dem Nachlauf stabil dedupliziert")
    func defaultsRegistryIsDeduplicatedBeforeCleanup() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-defaults-dedup-\(UUID().uuidString)")
        let registry = root.appendingPathComponent("registry.txt")
        let deduplicated = root.appendingPathComponent("deduplicated.txt")
        let helper = performanceToolsDirectory.appendingPathComponent("test-sandbox.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: root, withIntermediateDirectories: false
        )
        let first = "FastraTests.DedupFirst.\(UUID().uuidString)"
        let second = "FastraTests.DedupSecond.\(UUID().uuidString)"
        let repeated = Array(repeating: [first, first, second], count: 100)
            .flatMap { $0 }
            .joined(separator: "\n") + "\n   \n"
        try repeated.write(to: registry, atomically: true, encoding: .utf8)
        FileManager.default.createFile(atPath: deduplicated.path, contents: nil)

        let script = """
        set -u
        . "$1"
        FASTRA_TEST_SANDBOX="$2"
        deduplicate_fastra_test_defaults_registry "$3" "$4"
        """
        let result = try runTestProcess(
            "/bin/bash",
            arguments: [
                "-c", script, "defaults-dedup", helper.path, root.path,
                registry.path, deduplicated.path,
            ]
        )
        #expect(result.status == 0, "Registry-Deduplizierung: \(result.output)")
        let lines = try String(contentsOf: deduplicated, encoding: .utf8)
            .split(whereSeparator: \.isNewline)
            .map(String.init)
        #expect(lines == [first, second, "   "])
    }

    @Test("Nur registrierte Defaults brauchen einen Nachlauf", arguments: ["", "\n\n", "registered"])
    func defaultsCleanupWaitsOnlyForRegisteredDomains(_ contents: String) throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-defaults-observation-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let domain = "FastraTests.LateWrite.\(UUID().uuidString)"
        let registry = root.appendingPathComponent("registry.txt")
        try (contents == "registered" ? domain + "\n" : contents)
            .write(to: registry, atomically: true, encoding: .utf8)
        let script = #"""
        set -eu
        . "$1"
        FASTRA_TEST_SANDBOX="$2"
        FASTRA_TEST_CF_HOME="$2/cfhome"
        FASTRA_TEST_PREFERENCES_DIRECTORY="$2/preferences"
        FASTRA_TEST_REAL_PREFERENCES_DIRECTORY="$2/real-preferences"
        mkdir -p "$FASTRA_TEST_CF_HOME" "$FASTRA_TEST_PREFERENCES_DIRECTORY" \
          "$FASTRA_TEST_REAL_PREFERENCES_DIRECTORY"
        domain="$3"
        observation_count=0
        # Eine verspätete Plist erscheint erst nach der ersten Bereinigung.
        # Der kontrollierte Auslöser ersetzt ausschließlich die Wartezeit.
        registered_mode="$4"
        sleep() {
          observation_count=$((observation_count + 1))
          if [ "$registered_mode" = registered ] && [ "$observation_count" -eq 1 ]; then
            : > "$FASTRA_TEST_PREFERENCES_DIRECTORY/$domain.plist"
            : > "$FASTRA_TEST_REAL_PREFERENCES_DIRECTORY/$domain.plist"
          fi
        }
        purge_fastra_registered_test_defaults "$2/registry.txt"
        [ ! -e "$FASTRA_TEST_PREFERENCES_DIRECTORY/$domain.plist" ]
        [ ! -e "$FASTRA_TEST_REAL_PREFERENCES_DIRECTORY/$domain.plist" ]
        if [ "$registered_mode" = registered ]; then
          [ "$observation_count" -gt 0 ]
        else
          [ "$observation_count" -eq 0 ]
        fi
        """#
        let result = try runTestProcess("/bin/bash", arguments: [
            "-c", script, "defaults-observation",
            performanceToolsDirectory.appendingPathComponent("test-sandbox.sh").path,
            root.path, domain, contents,
        ])
        #expect(result.status == 0, "Defaults-Nachlauf: \(result.output)")
    }

    @Test("Beschädigte Defaults-Registry bleibt beim Nachlauf fail-closed")
    func unsafeDefaultsRegistryStillFailsCleanup() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-defaults-unsafe-\(UUID().uuidString)")
        let fixedHome = root.appendingPathComponent("fixed-home")
        let preferences = root.appendingPathComponent("preferences")
        let realPreferences = root.appendingPathComponent("real-preferences")
        let registry = root.appendingPathComponent("registry.txt")
        let helper = performanceToolsDirectory.appendingPathComponent("test-sandbox.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        for directory in [root, fixedHome, preferences, realPreferences] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        try "   \n".write(to: registry, atomically: true, encoding: .utf8)

        let script = """
        set -u
        . "$1"
        FASTRA_TEST_SANDBOX="$2"
        FASTRA_TEST_CF_HOME="$3"
        FASTRA_TEST_PREFERENCES_DIRECTORY="$4"
        FASTRA_TEST_REAL_PREFERENCES_DIRECTORY="$5"
        if purge_fastra_registered_test_defaults "$6"; then
          exit 91
        fi
        """
        let result = try runTestProcess(
            "/bin/bash",
            arguments: [
                "-c", script, "defaults-unsafe", helper.path, root.path,
                fixedHome.path, preferences.path, realPreferences.path,
                registry.path,
            ]
        )
        #expect(result.status == 0, "Unsichere Registry: \(result.output)")
        #expect(result.output.contains("unsichere Preferences-Domain"))
    }

    @Test("LaunchServices-Abmeldung schützt installierte und fremde Bundles")
    func launchServicesCleanupRejectsUnsafeBundles() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-ls-safety-test-\(UUID().uuidString)")
        let wrongApp = root.appendingPathComponent("Wrong.app")
        let wrongInfo = wrongApp.appendingPathComponent("Contents/Info.plist")
        let protectedApplications = root.appendingPathComponent("Applications")
        let protectedApp = protectedApplications.appendingPathComponent("Fastra.app")
        let applicationsLink = root.appendingPathComponent("Applications-link.app")
        let fakeLSRegister = root.appendingPathComponent("lsregister")
        let probe = root.appendingPathComponent("calls.txt")
        let helper = performanceToolsDirectory.appendingPathComponent("test-sandbox.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: wrongInfo.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "example.not-fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: wrongInfo)
        try FileManager.default.createDirectory(
            at: protectedApp, withIntermediateDirectories: true
        )
        try FileManager.default.createSymbolicLink(
            at: applicationsLink, withDestinationURL: protectedApp
        )
        try "#!/bin/bash\nprintf '%s\\n' \"$@\" >> \"$FASTRA_TEST_LSREGISTER_LOG\"\n"
            .write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeLSRegister.path
        )

        let script = """
        set -u
        . "$1"
        FASTRA_TEST_LSREGISTER="$2"
        FASTRA_TEST_LSREGISTER_LOG="$3"
        ! unregister_fastra_test_bundle_from_launch_services "$4" || exit 91
        canonical_link=$(cd "$5" && pwd -P) || exit 92
        canonical_root=$(cd "$6" && pwd -P) || exit 93
        fastra_test_bundle_path_is_protected "$canonical_link" "$canonical_root" \
          || exit 94
        fastra_test_bundle_path_is_protected /Applications || exit 95
        [ ! -e "$3" ] || exit 96
        """
        let result = try runTestProcess(
            "/bin/bash",
            arguments: [
                "-c", script, "ls-safety", helper.path, fakeLSRegister.path,
                probe.path, wrongApp.path, applicationsLink.path,
                protectedApplications.path,
            ]
        )
        #expect(result.status == 0, "LaunchServices-Schutz: \(result.output)")
    }

    @Test("Portabilitäts-Frühfehler meldet kein nie gestartetes Bundle ab")
    func portableRunnerDoesNotUnregisterBeforeStart() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-portable-early-test-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let fakeApp = root.appendingPathComponent("Fastra.app")
        let fakeBinary = fakeApp.appendingPathComponent("Contents/MacOS/Fastra")
        let fakeInfo = fakeApp.appendingPathComponent("Contents/Info.plist")
        let resources = root.appendingPathComponent("empty-resources")
        let fakeLSRegister = root.appendingPathComponent("lsregister")
        let launchProbe = root.appendingPathComponent("launch.txt")
        let unregisterProbe = root.appendingPathComponent("unregister.txt")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("verify-portable-app.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        for directory in [sandboxParent, fakeBinary.deletingLastPathComponent(), resources] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "de.dm0.fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: fakeInfo)
        try "#!/bin/bash\ntouch \"$FASTRA_TEST_LAUNCH_PROBE\"\nexit 90\n"
            .write(to: fakeBinary, atomically: true, encoding: .utf8)
        try "#!/bin/bash\nprintf '%s\\n' \"$@\" >> \"$FASTRA_TEST_LSREGISTER_LOG\"\n"
            .write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        for executable in [fakeBinary, fakeLSRegister] {
            try FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: executable.path
            )
        }

        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, fakeApp.path, resources.path],
            environment: [
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_TEST_LAUNCH_PROBE": launchProbe.path,
                "FASTRA_TEST_LSREGISTER": fakeLSRegister.path,
                "FASTRA_TEST_LSREGISTER_LOG": unregisterProbe.path,
            ]
        )
        #expect(result.status == 1, "Erwarteter Ressourcen-Frühfehler: \(result.output)")
        #expect(!FileManager.default.fileExists(atPath: launchProbe.path))
        #expect(!FileManager.default.fileExists(atPath: unregisterProbe.path))
        #expect(try FileManager.default.contentsOfDirectory(atPath: sandboxParent.path).isEmpty)
    }

    @Test("Direkter Selbsttest meldet nur das Bundle seines überschriebenen Binarys ab")
    func directSelftestUnregistersActualExecutableBundle() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-direct-bundle-test-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Alternate.app")
        let fakeBinary = fakeApp.appendingPathComponent("Contents/MacOS/Fastra")
        let fakeInfo = fakeApp.appendingPathComponent("Contents/Info.plist")
        let fakeLSRegister = root.appendingPathComponent("lsregister")
        let unregisterProbe = root.appendingPathComponent("unregister.txt")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        for directory in [sandboxParent, fakeBinary.deletingLastPathComponent()] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "de.dm0.fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: fakeInfo)
        try """
        #!/bin/bash
        echo 'SELFTEST-METRIC test=search app_ms=1' >&2
        echo 'SELFTEST search: PASS — Probe' >&2
        """.write(to: fakeBinary, atomically: true, encoding: .utf8)
        try "#!/bin/bash\nprintf '%s\\n' \"$@\" >> \"$FASTRA_TEST_LSREGISTER_LOG\"\n"
            .write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        for executable in [fakeBinary, fakeLSRegister] {
            try FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: executable.path
            )
        }
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)

        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, "search"], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeBinary.path,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
                "FASTRA_TEST_LSREGISTER": fakeLSRegister.path,
                "FASTRA_TEST_LSREGISTER_LOG": unregisterProbe.path,
            ]
        )
        #expect(result.status == 0, "Direkter Selbsttest: \(result.output)")
        let unregisterArguments = try String(
            contentsOf: unregisterProbe, encoding: .utf8
        ).split(whereSeparator: \Character.isNewline).map(String.init)
        let canonicalFakeApp = try #require(canonicalPath(for: fakeApp))
        #expect(unregisterArguments == ["-u", canonicalFakeApp])
        #expect(try FileManager.default.contentsOfDirectory(atPath: sandboxParent.path).isEmpty)
    }

    @Test("LaunchServices-Signal meldet nur den belegten Test-Bundlepfad ab")
    func launchServicesSignalTracksBundleBeforeNormalBookkeeping() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-ls-signal-test-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Signal.app")
        let fakeBinary = fakeApp.appendingPathComponent("Contents/MacOS/Fastra")
        let fakeSource = root.appendingPathComponent("fake-app.c")
        let fakeInfo = fakeApp.appendingPathComponent("Contents/Info.plist")
        let fakeOpen = root.appendingPathComponent("open")
        let fakeLSRegister = root.appendingPathComponent("lsregister")
        let childPIDFile = root.appendingPathComponent("child.pid")
        let trackingHook = root.appendingPathComponent("tracking-hook")
        let trackingHookProbe = root.appendingPathComponent("tracking-hook-ran")
        let lateChildMarker = root.appendingPathComponent("late-child-spawned")
        let unregisterProbe = root.appendingPathComponent("unregister.txt")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        var canonicalFakeBinary: String?
        var childProcessGroup: Int32?
        defer {
            if let childProcessGroup,
               let processes = try? runTestProcess(
                   "/bin/ps", arguments: ["-axo", "pgid=,stat=,command="]
               ) {
                let fixturePath = canonicalFakeBinary ?? fakeBinary.path
                let ownsLiveGroup = processes.output
                    .split(whereSeparator: \Character.isNewline)
                    .contains { line in
                        let columns = line.split(
                            maxSplits: 2, whereSeparator: \Character.isWhitespace
                        )
                        guard columns.count == 3,
                              Int32(columns[0]) == childProcessGroup else { return false }
                        return !columns[1].hasPrefix("Z")
                            && String(columns[2]).contains(fixturePath)
                    }
                if ownsLiveGroup { kill(-childProcessGroup, SIGKILL) }
            }
            if let pid = try? String(contentsOf: childPIDFile, encoding: .utf8)
                .trimmingCharacters(in: .whitespacesAndNewlines),
               let childPID = Int32(pid), kill(childPID, 0) == 0,
               let command = try? runTestProcess(
                   "/bin/ps", arguments: ["-p", "\(childPID)", "-o", "command="]
               ), command.output.contains(canonicalFakeBinary ?? fakeBinary.path) {
                kill(childPID, SIGKILL)
                for _ in 0..<100 where kill(childPID, 0) == 0 { usleep(10_000) }
            }
            try? FileManager.default.removeItem(at: root)
        }
        for directory in [sandboxParent, fakeBinary.deletingLastPathComponent()] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "de.dm0.fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: fakeInfo)
        try """
        #include <signal.h>
        #include <fcntl.h>
        #include <stdlib.h>
        #include <sys/types.h>
        #include <unistd.h>
        static volatile sig_atomic_t child_started = 0;
        static int child_marker_fd = -1;
        static void spawn_resistant_child(int signal_number) {
            if (child_started) return;
            child_started = 1;
            pid_t child = fork();
            if (child > 0 && child_marker_fd >= 0) {
                (void)write(child_marker_fd, "1", 1);
                (void)close(child_marker_fd);
                child_marker_fd = -1;
            }
            if (child == 0) {
                if (child_marker_fd >= 0) (void)close(child_marker_fd);
                signal(SIGTERM, SIG_IGN);
                for (;;) pause();
            }
            signal(SIGTERM, SIG_IGN);
        }
        int main(void) {
            const char *marker = getenv("FASTRA_TEST_LATE_CHILD_MARKER");
            if (marker == NULL) return 76;
            child_marker_fd = open(marker, O_WRONLY | O_CREAT | O_TRUNC, 0600);
            if (child_marker_fd < 0) return 77;
            if (setpgid(0, 0) != 0) return 75;
            signal(SIGTERM, spawn_resistant_child);
            for (;;) pause();
        }
        """.write(to: fakeSource, atomically: true, encoding: .utf8)
        let compile = try runTestProcess(
            "/usr/bin/clang", arguments: [fakeSource.path, "-o", fakeBinary.path]
        )
        try #require(compile.status == 0, "Fake-App-Kompilierung: \(compile.output)")
        try """
        #!/bin/bash
        "$FASTRA_TEST_OPEN_APP/Contents/MacOS/Fastra" -selftest cmdw -ApplePersistenceIgnoreState YES >/dev/null 2>&1 &
        child_pid=$!
        printf '%s\n' "$child_pid" > "$FASTRA_TEST_CHILD_PID"
        child_ready=0
        for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
          child_command="$(ps -ww -p "$child_pid" -o command= 2>/dev/null || true)"
          child_group="$(ps -p "$child_pid" -o pgid= 2>/dev/null | tr -d ' ' || true)"
          if [[ "$child_command" == "$FASTRA_TEST_OPEN_APP/Contents/MacOS/Fastra -selftest cmdw "* ]] \
             && [ "$child_group" = "$child_pid" ]; then
            child_ready=1
            break
          fi
          sleep .05
        done
        if [ "$child_ready" -ne 1 ]; then
          printf 'LaunchServices-Fixture nicht bereit: PID %s, PGID %s, Befehl %s\\n' \
            "$child_pid" "$child_group" "$child_command" >&2
          kill -KILL "$child_pid" 2>/dev/null || true
          wait "$child_pid" 2>/dev/null || true
          exit 74
        fi
        # Ein nicht-interaktives Bash-Skript kann beim Verlassen noch auf ein
        # eigenes Hintergrundkind warten. Der open-Ersatz muss dagegen wie das
        # echte `open` sofort zurückkehren.
        disown "$child_pid" 2>/dev/null || true
        """.write(to: fakeOpen, atomically: true, encoding: .utf8)
        try """
        #!/bin/bash
        : > "$FASTRA_TEST_TRACKING_HOOK_PROBE"
        # Der Runner ruft den Hook nach STARTED_PIDS+=, aber vor dem parallelen
        # Token-Array auf. TERM muss deshalb bis zur vollständigen Paarbuchung
        # warten und den belegten Prozess anschließend sicher aufräumen.
        kill -TERM "$PPID"
        """.write(to: trackingHook, atomically: true, encoding: .utf8)
        try "#!/bin/bash\nprintf '%s\\n' \"$@\" >> \"$FASTRA_TEST_LSREGISTER_LOG\"\n"
            .write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        for executable in [fakeBinary, fakeOpen, fakeLSRegister, trackingHook] {
            try FileManager.default.setAttributes(
                [.posixPermissions: 0o755], ofItemAtPath: executable.path
            )
        }
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)

        let canonicalFakeApp = try #require(canonicalPath(for: fakeApp))
        canonicalFakeBinary = canonicalFakeApp + "/Contents/MacOS/Fastra"
        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, "cmdw"], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeBinary.path,
                "FASTRA_SELFTEST_APP_BUNDLE": fakeApp.path,
                "FASTRA_TEST_OPEN_COMMAND": fakeOpen.path,
                "FASTRA_TEST_OPEN_APP": canonicalFakeApp,
                "FASTRA_TEST_CHILD_PID": childPIDFile.path,
                "FASTRA_TEST_LATE_CHILD_MARKER": lateChildMarker.path,
                "FASTRA_TEST_TRACKED_PID_PRETOKEN_HOOK": trackingHook.path,
                "FASTRA_TEST_TRACKING_HOOK_PROBE": trackingHookProbe.path,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
                "FASTRA_TEST_LSREGISTER": fakeLSRegister.path,
                "FASTRA_TEST_LSREGISTER_LOG": unregisterProbe.path,
                "FASTRA_SELFTEST_TEST_CONSOLE_UNLOCKED": "1",
            ]
        )
        childProcessGroup = (try? String(
            contentsOf: childPIDFile, encoding: .utf8
        )).flatMap {
            Int32($0.trimmingCharacters(in: .whitespacesAndNewlines))
        }
        // Der injizierte TERM-Abbruch ist beabsichtigt; entscheidend ist, dass
        // Prozess-, Sandbox- und LaunchServices-Cleanup vollständig liefen.
        #expect(result.status != 0)
        try #require(
            FileManager.default.fileExists(atPath: trackingHookProbe.path),
            "PID/Token-Zwischenhook lief nicht: \(result.output)"
        )
        try #require(
            FileManager.default.fileExists(atPath: unregisterProbe.path),
            "Runner-Ausgabe: \(result.output)"
        )
        let unregisterArguments = try String(
            contentsOf: unregisterProbe, encoding: .utf8
        ).split(whereSeparator: \Character.isNewline).map(String.init)
        #expect(unregisterArguments == ["-u", canonicalFakeApp])
        let lateChildProof = (try? String(
            contentsOf: lateChildMarker, encoding: .utf8
        )) ?? ""
        try #require(
            lateChildProof == "1",
            "TERM-Handler erzeugte kein resistentes Kind: \(result.output)"
        )
        guard let childPID = childProcessGroup else {
            Issue.record("LaunchServices-Kindprozess-PID ist ungültig")
            return
        }
        let liveGroupMembers = try runTestProcess(
            "/bin/ps", arguments: ["-axo", "pid=,pgid=,stat="]
        ).output.split(whereSeparator: \Character.isNewline).filter { line in
            let columns = line.split(whereSeparator: \Character.isWhitespace)
            guard columns.count >= 3, Int32(columns[1]) == childPID else { return false }
            return !columns[2].hasPrefix("Z")
        }
        #expect(liveGroupMembers.isEmpty,
                "LaunchServices-Prozessgruppe blieb aktiv: \(liveGroupMembers)")
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: sandboxParent.path
        ).isEmpty)
    }

    @Test("Prozesszuordnung verlangt den vollständigen Selbsttestnamen")
    func processMatchingUsesWholeSelfTestName() throws {
        let helper = performanceToolsDirectory
            .appendingPathComponent("test-process-tree.sh")
        let script = """
        set -u
        . "$1"
        fastra_test_command_names_selftest \
          '/tmp/Fastra -selftest coldopen -ApplePersistenceIgnoreState YES' coldopen \
          || exit 91
        fastra_test_command_names_selftest \
          '/tmp/Fastra FASTRA_SELFTEST=coldopen ApplePersistenceIgnoreState=YES' coldopen \
          || exit 92
        ! fastra_test_command_names_selftest \
          '/tmp/Fastra -selftest coldopenoff -ApplePersistenceIgnoreState YES' coldopen \
          || exit 93
        ! fastra_test_command_names_selftest \
          '/tmp/Fastra FASTRA_SELFTEST=coldopenoff ApplePersistenceIgnoreState=YES' coldopen \
          || exit 94
        """
        let result = try runTestProcess(
            "/bin/bash", arguments: ["-c", script, "test", helper.path]
        )
        #expect(result.status == 0, "Selbsttest-Prozesszuordnung: \(result.output)")
    }

    @Test("Fehlgeschlagener Clipboard-Helfer blockiert Zustands- und Sandbox-Cleanup")
    func clipboardHelperCleanupFailureKeepsRecoverySandbox() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-helper-cleanup-test-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try """
        #!/bin/bash
        if [[ " $* " == *" -selftest soakpasteboardrestore "* ]]; then
          rm -f -- "$FASTRA_SELFTEST_PASTEBOARD_DIR/pasteboard-backup.plist"
          # Der Runner muss die Helferidentität erfassen können, bevor diese
          # Fixture den späteren Cleanup-Fehler simuliert.
          /bin/sleep 0.5
          exit 0
        fi
        mkdir -p "$FASTRA_SELFTEST_PASTEBOARD_DIR"
        printf 'probe' > "$FASTRA_SELFTEST_PASTEBOARD_DIR/pasteboard-backup.plist"
        echo 'SELFTEST search: PASS — Probe' >&2
        """.write(to: fakeApp, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeApp.path
        )
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)

        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, "search"], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
                "FASTRA_SELFTEST_TEST_HELPER_CLEANUP_FAILURE": "1",
            ]
        )
        #expect(result.status == 2)
        #expect(result.output.contains("Private Test-Sandbox"))
        #expect(result.output.contains("Aufräumen konnte nicht vollständig"))
        let leftovers = try FileManager.default.contentsOfDirectory(
            at: sandboxParent, includingPropertiesForKeys: nil
        )
        #expect(leftovers.count == 2)
        #expect(leftovers.contains { $0.lastPathComponent.hasPrefix("fastra-selftest-run.") },
                "Die Recovery-Sandbox darf bei unbekanntem Prozesszustand nicht verschwinden")
        let evidence = try #require(leftovers.first { $0.lastPathComponent.hasPrefix("fastra-selftest-befunde-") })
        #expect(try Data(contentsOf: evidence.appendingPathComponent("pasteboard-backup.plist")) == Data("probe".utf8))
    }

    @Test("Fehlende Clipboard-Helfer-Identität bleibt im Pending-Handshake gebunden")
    func clipboardHelperTrackingFailureDiscardsPendingProcess() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-helper-tracking-test-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra")
        let helperPIDFile = root.appendingPathComponent("helper.pid")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer {
            if let text = try? String(contentsOf: helperPIDFile, encoding: .utf8),
               let pid = Int32(text.trimmingCharacters(in: .whitespacesAndNewlines)),
               pid > 1 {
                stopTestFixtureProcess(pid, marker: fakeApp.path)
            }
            try? FileManager.default.removeItem(at: root)
        }
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try """
        #!/bin/bash
        if [[ " $* " == *" -selftest soakpasteboardrestore "* ]]; then
          printf '%s\n' "$$" > "$FASTRA_TEST_HELPER_PID"
          trap '' TERM
          while :; do /bin/sleep 1; done
        fi
        mkdir -p "$FASTRA_SELFTEST_PASTEBOARD_DIR"
        printf 'probe' > "$FASTRA_SELFTEST_PASTEBOARD_DIR/pasteboard-backup.plist"
        echo 'SELFTEST search: PASS — Probe' >&2
        """.write(to: fakeApp, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeApp.path
        )
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)

        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, "search"], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
                "FASTRA_TEST_HELPER_PID": helperPIDFile.path,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
                "FASTRA_SELFTEST_TEST_HELPER_TRACK_FAILURE": "1",
            ]
        )
        #expect(result.status == 2, "Helfer-Trackingfehler: \(result.output)")
        let helperPID = try #require(Int32(try String(
            contentsOf: helperPIDFile, encoding: .utf8
        ).trimmingCharacters(in: .whitespacesAndNewlines)))
        let state = try runTestProcess(
            "/bin/ps", arguments: ["-p", "\(helperPID)", "-o", "stat="]
        ).output.trimmingCharacters(in: .whitespacesAndNewlines)
        #expect(state.isEmpty || state.hasPrefix("Z"),
                "Clipboard-Helfer blieb nach Pending-Cleanup aktiv: \(state)")
        let leftovers = try FileManager.default.contentsOfDirectory(
            atPath: sandboxParent.path
        )
        try #require(leftovers.count == 1, "Erwartet wird nur der private Rettungsbeleg: \(leftovers)")
        let name = try #require(leftovers.first)
        try #require(name.hasPrefix("fastra-selftest-befunde-"))
        let evidence = sandboxParent.appendingPathComponent(name)
        #expect(try String(contentsOf: evidence.appendingPathComponent("pasteboard-backup.plist"),
                           encoding: .utf8) == "probe")
    }

    @Test("Prozessbaum-Cleanup beendet TERM-resistente Prozessgruppe")
    func processTreeCleanupStopsDescendants() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-process-tree-test-\(UUID().uuidString)")
        let probe = root.appendingPathComponent("pids.txt")
        let helper = performanceToolsDirectory
            .appendingPathComponent("test-process-tree.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)

        let script = """
        set -u
        . "$1"
        probe="$2"
        /usr/bin/python3 - "$probe" <<'PY' &
        import os, signal, subprocess, sys, time
        os.setsid()
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
        child = subprocess.Popen([
            "/bin/bash", "-c", "trap '' TERM; while :; do sleep 30; done"
        ])
        with open(sys.argv[1], "w", encoding="utf-8") as handle:
            handle.write(f"{os.getpid()} {child.pid}\\n")
            handle.flush()
            os.fsync(handle.fileno())
        os.kill(os.getpid(), signal.SIGSTOP)
        while True:
            time.sleep(30)
        PY
        root_pid=$!
        cleanup() {
          kill -CONT "$root_pid" 2>/dev/null || true
          kill -KILL -"$root_pid" 2>/dev/null || true
          wait "$root_pid" 2>/dev/null || true
        }
        trap cleanup EXIT
        tick=0
        while [ ! -s "$probe" ] && [ "$tick" -lt 100 ]; do
          sleep 0.02
          tick=$((tick + 1))
        done
        [ -s "$probe" ] || exit 91
        child_pid=$(awk '{print $2}' "$probe")
        terminate_fastra_test_process_trees "$root_pid" || exit 92
        wait "$root_pid" 2>/dev/null || true
        ! fastra_test_pid_is_live "$root_pid" || exit 93
        ! fastra_test_pid_is_live "$child_pid" || exit 94
        ! fastra_test_group_is_live "$root_pid" || exit 95
        trap - EXIT
        """
        let result = try runTestProcess(
            "/bin/bash", arguments: ["-c", script, "test", helper.path, probe.path]
        )
        #expect(result.status == 0, "Prozessbaum-Helfer: \(result.output)")
        // Bash meldet den KILL eines eigenen Hintergrundjobs samt vollem
        // Befehlstext auf stderr; das Reaping im Helfer verschluckt die Zeile.
        #expect(!result.output.contains("Killed: 9"),
                "Bash-Jobmeldung im Runner-Protokoll: \(result.output)")
    }

    /// Ein angenommenes KILL garantiert kein Prozessende. Der Test fängt KILL
    /// über eine Shell-Funktion ab und hält das Kind am Leben. Der Runner muss
    /// nach 40 Durchläufen „nicht beendet“ melden, statt unbegrenzt in `wait`
    /// zu blockieren. Das simuliert die nicht direkt herstellbare Kernel-Blockade.
    @Test("KILL-resistentes Kind lässt das Prozessbaum-Aufräumen nicht hängen")
    func processTreeCleanupDoesNotHangOnKillResistantChild() throws {
        let helper = performanceToolsDirectory
            .appendingPathComponent("test-process-tree.sh")
        let ready = testTemporaryDirectory().appendingPathComponent("kill-resistant-ready-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: ready) }
        let script = """
        set -u
        . "$1"
        /usr/bin/python3 -c 'import signal, time, pathlib, sys
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
        pathlib.Path(sys.argv[1]).write_text("ready")
        time.sleep(600)' "$2" &
        child_pid=$!
        trap 'builtin kill -KILL "$child_pid" 2>/dev/null || true; wait "$child_pid" 2>/dev/null || true' EXIT
        # Erst nach installiertem Handler darf der Helfer TERM senden.
        tick=0
        while [ ! -s "$2" ] && [ "$tick" -lt 200 ]; do
          sleep 0.01
          tick=$((tick + 1))
        done
        [ -s "$2" ] || exit 93
        # Jedes KILL verpufft; TERM und CONT laufen normal weiter.
        kill() {
          case "${1:-}" in -KILL) return 0 ;; esac
          builtin kill "$@"
        }
        started=$(date +%s)
        terminate_fastra_test_process_trees "$child_pid"
        status=$?
        elapsed=$(( $(date +%s) - started ))
        builtin kill -KILL "$child_pid" 2>/dev/null || true
        wait "$child_pid" 2>/dev/null || true
        trap - EXIT
        printf 'STATUS %s ELAPSED %s\\n' "$status" "$elapsed"
        [ "$status" -ne 0 ] || exit 91
        [ "$elapsed" -lt 20 ] || exit 92
        """
        let result = try runTestProcess(
            "/bin/bash", arguments: ["-c", script, "test", helper.path, ready.path], timeout: 40
        )
        #expect(result.status == 0, "Prozessbaum-Helfer: \(result.output)")
        #expect(result.output.contains("STATUS 1 "), "Rückgabe: \(result.output)")
    }

    @Test("Runner räumt Kindprozess auch nach frühem Ende des Gruppenleiters auf")
    func runnerCleansDescendantAfterRootExit() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-dead-root-cleanup-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra")
        let fakeSource = root.appendingPathComponent("dead-root.c")
        let childPIDFile = root.appendingPathComponent("child.pid")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer {
            if let text = try? String(contentsOf: childPIDFile, encoding: .utf8),
               let pid = Int32(text.trimmingCharacters(in: .whitespacesAndNewlines)),
               pid > 1 {
                stopTestFixtureProcess(pid, marker: fakeApp.path)
            }
            try? FileManager.default.removeItem(at: root)
        }
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try """
        #include <signal.h>
        #include <stdio.h>
        #include <stdlib.h>
        #include <unistd.h>

        int main(void) {
            const char *pid_path = getenv("FASTRA_TEST_CHILD_PID");
            if (pid_path == NULL) return 84;
            pid_t child = fork();
            if (child < 0) return 85;
            if (child == 0) {
                signal(SIGHUP, SIG_IGN);
                signal(SIGTERM, SIG_IGN);
                for (;;) pause();
            }
            FILE *handle = fopen(pid_path, "w");
            if (handle == NULL) return 86;
            fprintf(handle, "%d\\n", child);
            fflush(handle);
            fsync(fileno(handle));
            fclose(handle);
            return 73;
        }
        """.write(to: fakeSource, atomically: true, encoding: .utf8)
        let compile = try runTestProcess(
            "/usr/bin/clang", arguments: [fakeSource.path, "-o", fakeApp.path]
        )
        try #require(compile.status == 0, "Fake-App-Kompilierung: \(compile.output)")
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)

        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, "search"], environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
                "FASTRA_TEST_CHILD_PID": childPIDFile.path,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN": throwawayProductDefaultsDomain(),
                "FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR":
                    throwawayProductSavedStateDirectory(in: sandboxParent).path,
            ]
        )
        #expect(result.status == 1, "Frühes Root-Ende: \(result.output)")
        #expect(result.output.contains("Testprozess endete vorzeitig"))
        let childPID = try #require(Int32(try String(
            contentsOf: childPIDFile, encoding: .utf8
        ).trimmingCharacters(in: .whitespacesAndNewlines)))
        let state = try runTestProcess(
            "/bin/ps", arguments: ["-p", "\(childPID)", "-o", "stat="]
        ).output.trimmingCharacters(in: .whitespacesAndNewlines)
        #expect(state.isEmpty || state.hasPrefix("Z"),
                "Kind des beendeten Gruppenleiters blieb aktiv: \(state)")
        let leftovers = try FileManager.default.contentsOfDirectory(
            atPath: sandboxParent.path
        )
        try #require(leftovers.count == 1, "Erwartet wird nur der private Absturzbeleg: \(leftovers)")
        let name = try #require(leftovers.first)
        try #require(name.hasPrefix("fastra-selftest-befunde-"))
        #expect(FileManager.default.fileExists(atPath: sandboxParent
            .appendingPathComponent(name).appendingPathComponent("search.stderr").path))
    }

    @Test("Fehlgeschlagener Prozessstart behält ein nicht beendetes Kind erfasst")
    func failedStartKeepsPendingProcessWithoutWaiting() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-failed-start-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let helper = performanceToolsDirectory.appendingPathComponent("test-process-tree.sh")
        let script = #"""
        set -u
        . "$1"
        FASTRA_TEST_TMPDIR="$2"
        # Fehlende Gruppenidentität erzwingt den Startabbruch. Die Signale
        # bleiben absichtlich wirkungslos, wie bei einem Kind im Kernel-Warten.
        ps() { printf '0\n'; }
        fastra_test_pid_token() { printf 'fixture\n'; }
        fastra_test_pid_matches_token() { return 0; }
        fastra_test_pid_is_live() { return 0; }
        kill() { :; }
        wait() { printf 'UNEXPECTED_WAIT\n'; }
        trap '[ -z "$FASTRA_TEST_PENDING_PID" ] || /bin/kill -KILL "$FASTRA_TEST_PENDING_PID" 2>/dev/null || true' EXIT
        fastra_test_start_new_session /usr/bin/true
        status=$?
        printf 'STATUS %s\n' "$status"
        [ -n "$FASTRA_TEST_PENDING_PID" ] && printf 'PENDING_OWNED\n'
        [ -d "$FASTRA_TEST_PENDING_HANDSHAKE" ] && printf 'HANDSHAKE_KEPT\n'
        """#
        let result = try runTestProcess("/bin/bash", arguments: [
            "-c", script, "failed-start", helper.path, root.path,
        ], timeout: 10)
        #expect(!result.output.contains("UNEXPECTED_WAIT"), "\(result.output)")
        #expect(result.output.contains("STATUS 2"), "\(result.output)")
        #expect(result.output.contains("PENDING_OWNED"), "\(result.output)")
        #expect(result.output.contains("HANDSHAKE_KEPT"), "\(result.output)")
    }

    @Test("Signal nach Prozessfreigabe räumt auch vor der Übernahme auf")
    func pendingProcessStartRemainsOwnedUntilAdoption() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-pending-start-test-\(UUID().uuidString)")
        let sandbox = root.appendingPathComponent("sandbox")
        let temporaryDirectory = sandbox.appendingPathComponent("tmp")
        let ready = root.appendingPathComponent("runner-ready")
        let childPIDFile = root.appendingPathComponent("child.pid")
        let marker = root.appendingPathComponent("unique-child-marker")
        let helper = performanceToolsDirectory
            .appendingPathComponent("test-process-tree.sh")
        var childPID: pid_t?
        let process = Process()
        defer {
            if process.isRunning {
                kill(process.processIdentifier, SIGKILL)
                process.waitUntilExit()
            }
            // Auch ein Fehler vor der normalen Swift-Buchhaltung darf die
            // absichtlich TERM-resistente Fixture nicht verlieren.
            let cleanupPID = childPID ?? (try? String(
                contentsOf: childPIDFile, encoding: .utf8
            )).flatMap {
                Int32($0.trimmingCharacters(in: .whitespacesAndNewlines))
            }
            if let cleanupPID { stopTestFixtureProcess(cleanupPID, marker: marker.path) }
            try? FileManager.default.removeItem(at: root)
        }
        try FileManager.default.createDirectory(
            at: temporaryDirectory, withIntermediateDirectories: true
        )

        let script = """
        set -u
        . "$1"
        FASTRA_TEST_TMPDIR="$2"
        ready="$3"
        child_pid_file="$4"
        marker="$5"
        cleanup_pending_start() {
          trap - EXIT INT TERM
          target="${FASTRA_TEST_PENDING_PID:-}"
          [[ "$target" =~ ^[0-9]+$ ]] || exit 92
          terminate_fastra_test_process_trees "$target" || exit 93
          wait "$target" 2>/dev/null || true
          fastra_test_discard_pending_session || exit 94
          exit 143
        }
        trap cleanup_pending_start TERM
        fastra_test_start_new_session /bin/bash -c 'trap "" TERM; printf "%s\\n" "$$" > "$1"; marker="$2"; while :; do sleep .1; done' pending-child "$child_pid_file" "$marker" || exit 91
        # Absichtlich NICHT übernehmen: Genau hier lag das Signal-Fenster.
        : > "$ready"
        while :; do sleep .1; done
        """
        process.executableURL = URL(fileURLWithPath: "/bin/bash")
        process.arguments = [
            "-c", script, "pending-start", helper.path, temporaryDirectory.path,
            ready.path, childPIDFile.path, marker.path,
        ]
        process.standardOutput = FileHandle.nullDevice
        process.standardError = FileHandle.nullDevice
        try process.run()

        let readyDeadline = Date().addingTimeInterval(4)
        while (!FileManager.default.fileExists(atPath: ready.path)
               || !FileManager.default.fileExists(atPath: childPIDFile.path)),
              Date() < readyDeadline {
            usleep(20_000)
        }
        try #require(FileManager.default.fileExists(atPath: ready.path))
        guard let parsedChildPID = Int32(
            try String(contentsOf: childPIDFile, encoding: .utf8)
                .trimmingCharacters(in: .whitespacesAndNewlines)
        ) else {
            Issue.record("Kindprozess-PID ist ungültig")
            return
        }
        childPID = parsedChildPID

        #expect(kill(process.processIdentifier, SIGTERM) == 0)
        let exitDeadline = Date().addingTimeInterval(5)
        while process.isRunning, Date() < exitDeadline { usleep(20_000) }
        let timedOut = process.isRunning
        if timedOut { kill(process.processIdentifier, SIGKILL) }
        process.waitUntilExit()
        #expect(!timedOut, "Signal-Cleanup des freigegebenen Starts hing")
        #expect(process.terminationStatus == 143)
        if let childPID {
            errno = 0
            #expect(kill(childPID, 0) == -1 && errno == ESRCH,
                    "Freigegebener Testprozess blieb nach dem Signal aktiv")
        }
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: temporaryDirectory.path
        ).isEmpty)
    }

    @Test("Signal während Handshake-Löschung bleibt ein sicherer No-op")
    func pendingHandshakeDiscardIsSignalSafe() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-discard-signal-test-\(UUID().uuidString)")
        let temporaryDirectory = root.appendingPathComponent("tmp")
        let handshake = temporaryDirectory.appendingPathComponent("process-start.fixture")
        let bin = root.appendingPathComponent("bin")
        let fakeRemove = bin.appendingPathComponent("rm")
        let helper = performanceToolsDirectory
            .appendingPathComponent("test-process-tree.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        for directory in [handshake, bin] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        try """
        #!/bin/bash
        /bin/rm "$@" || exit $?
        kill -TERM "$PPID"
        """.write(to: fakeRemove, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeRemove.path
        )

        let script = """
        set -u
        . "$1"
        FASTRA_TEST_TMPDIR="$2"
        FASTRA_TEST_PENDING_PID=424242
        FASTRA_TEST_PENDING_HANDSHAKE="$3"
        FASTRA_TEST_PENDING_BUNDLE=/tmp/Fastra.app
        cleanup_discard() {
          trap - EXIT INT TERM
          fastra_test_discard_pending_session || exit 92
          [ -z "$FASTRA_TEST_PENDING_PID" ] || exit 93
          [ -z "$FASTRA_TEST_PENDING_HANDSHAKE" ] || exit 94
          [ -z "$FASTRA_TEST_PENDING_BUNDLE" ] || exit 95
          exit 143
        }
        trap cleanup_discard TERM
        PATH="$4:$PATH"
        fastra_test_discard_pending_session || exit 91
        exit 96
        """
        let result = try runTestProcess(
            "/bin/bash", arguments: [
                "-c", script, "discard-signal", helper.path,
                temporaryDirectory.path, handshake.path, bin.path,
            ]
        )
        #expect(result.status == 143, "Handshake-Signal: \(result.output)")
        #expect(!FileManager.default.fileExists(atPath: handshake.path))
    }

    @Test("Soak-Hilfsprozess bleibt während der Übernahme global gebunden")
    func soakHelperRemainsOwnedDuringAdoption() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-soak-helper-signal-test-\(UUID().uuidString)")
        let temporaryDirectory = root.appendingPathComponent("tmp")
        let bin = root.appendingPathComponent("bin")
        let fakeRemove = bin.appendingPathComponent("rm")
        let childPIDFile = root.appendingPathComponent("child.pid")
        let marker = root.appendingPathComponent("unique-soak-helper-marker")
        let helper = performanceToolsDirectory
            .appendingPathComponent("test-process-tree.sh")
        let soakState = performanceToolsDirectory
            .appendingPathComponent("soak-process-state.sh")
        defer {
            if let value = try? String(contentsOf: childPIDFile, encoding: .utf8),
               let pid = Int32(value.trimmingCharacters(in: .whitespacesAndNewlines)),
               pid > 1 {
                stopTestFixtureProcess(pid, marker: marker.path)
            }
            try? FileManager.default.removeItem(at: root)
        }
        for directory in [temporaryDirectory, bin] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        try """
        #!/bin/bash
        /bin/rm "$@" || exit $?
        kill -TERM "$PPID"
        """.write(to: fakeRemove, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeRemove.path
        )

        let script = """
        set -u
        . "$1"
        . "$2"
        FASTRA_TEST_TMPDIR="$3"
        child_pid_file="$4"
        marker="$5"
        cleanup_soak_helper() {
          trap - EXIT INT TERM
          target="${SOAK_PHASE_PID:-}"
          [[ "$target" =~ ^[0-9]+$ ]] || exit 92
          terminate_fastra_test_process_trees "$target" || exit 93
          wait "$target" 2>/dev/null || true
          fastra_test_discard_pending_session || exit 94
          exit 143
        }
        trap cleanup_soak_helper TERM
        fastra_test_start_new_session /bin/bash -c 'trap "" TERM; printf "%s\\n" "$$" > "$1"; marker="$2"; while :; do sleep .1; done' soak-helper "$child_pid_file" "$marker" || exit 91
        SOAK_PHASE_PID="$FASTRA_TEST_STARTED_PID"
        PATH="$6:$PATH"
        adopt_soak_process "$SOAK_PHASE_PID" || exit 95
        exit 96
        """
        let result = try runTestProcess(
            "/bin/bash", arguments: [
                "-c", script, "soak-helper", helper.path, soakState.path,
                temporaryDirectory.path, childPIDFile.path, marker.path, bin.path,
            ]
        )
        #expect(result.status == 143, "Soak-Hilfsprozess-Signal: \(result.output)")
        guard let childPID = Int32(
            try String(contentsOf: childPIDFile, encoding: .utf8)
                .trimmingCharacters(in: .whitespacesAndNewlines)
        ) else {
            Issue.record("Soak-Hilfsprozess-PID ist ungültig")
            return
        }
        errno = 0
        #expect(kill(childPID, 0) == -1 && errno == ESRCH,
                "Soak-Hilfsprozess blieb nach dem Signal aktiv")
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: temporaryDirectory.path
        ).isEmpty)
    }

    @Test("Soak-Adoptionsfehler beendet den Helfer und sperrt Folgestarts")
    func soakAdoptionFailureStopsHelperAndFollowups() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-soak-adopt-failure-\(UUID().uuidString)")
        let temporaryDirectory = root.appendingPathComponent("tmp")
        let bin = root.appendingPathComponent("bin")
        let fakeRemove = bin.appendingPathComponent("rm")
        let childPIDFile = root.appendingPathComponent("child.pid")
        let marker = root.appendingPathComponent("unique-soak-adopt-marker")
        let processHelper = performanceToolsDirectory
            .appendingPathComponent("test-process-tree.sh")
        let soakState = performanceToolsDirectory
            .appendingPathComponent("soak-process-state.sh")
        defer {
            if let value = try? String(contentsOf: childPIDFile, encoding: .utf8),
               let pid = Int32(value.trimmingCharacters(in: .whitespacesAndNewlines)),
               pid > 1 {
                stopTestFixtureProcess(pid, marker: marker.path)
            }
            try? FileManager.default.removeItem(at: root)
        }
        for directory in [temporaryDirectory, bin] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        try "#!/bin/bash\nexit 73\n"
            .write(to: fakeRemove, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeRemove.path
        )

        let script = """
        set -u
        . "$1"
        . "$2"
        FASTRA_TEST_TMPDIR="$3"
        child_pid_file="$4"
        marker="$5"
        fastra_test_start_new_session /bin/bash -c 'trap "" TERM; printf "%s\\n" "$$" > "$1"; marker="$2"; while :; do sleep .1; done' soak-adopt "$child_pid_file" "$marker" || exit 91
        SOAK_PHASE_PID="$FASTRA_TEST_STARTED_PID"
        PATH="$6:$PATH"
        adopt_soak_process "$SOAK_PHASE_PID" && exit 92
        [ "$SOAK_ABORT_FOLLOWING_PHASES" -eq 1 ] || exit 93
        [ -z "$SOAK_PHASE_PID" ] || exit 94
        ! fastra_test_pid_is_live "$(cat "$child_pid_file")" || exit 95
        ! soak_followup_is_safe || exit 96
        SOAK_ABORT_FOLLOWING_PHASES=0
        SOAK_PROCESS_CLEANUP_BLOCKED=1
        ! soak_followup_is_safe || exit 97
        [ -z "$FASTRA_TEST_PENDING_PID" ] || exit 98
        """
        let result = try runTestProcess(
            "/bin/bash", arguments: [
                "-c", script, "soak-adopt", processHelper.path, soakState.path,
                temporaryDirectory.path, childPIDFile.path, marker.path, bin.path,
            ]
        )
        #expect(result.status == 0, "Soak-Adoptionsfehler: \(result.output)")
        guard let childPID = Int32(
            try String(contentsOf: childPIDFile, encoding: .utf8)
                .trimmingCharacters(in: .whitespacesAndNewlines)
        ) else {
            Issue.record("Soak-Adoptionsfehler-PID ist ungültig")
            return
        }
        errno = 0
        #expect(kill(childPID, 0) == -1 && errno == ESRCH)
    }

    @Test("Soak-Exit-Cleanup wiederholt eine fehlgeschlagene Prozessbeendigung")
    func soakExitCleanupRetriesFailedTermination() throws {
        let soakState = performanceToolsDirectory
            .appendingPathComponent("soak-process-state.sh")
        let script = """
        set -u
        attempts=0
        terminate_fastra_test_process_trees() {
          attempts=$((attempts + 1))
          [ "$attempts" -ge 2 ]
        }
        . "$1"
        SOAK_PHASE_PID=4242
        cleanup_soak_process "$SOAK_PHASE_PID" && exit 91
        [ "$SOAK_PROCESS_CLEANUP_BLOCKED" -eq 1 ] || exit 92
        [ "${#SOAK_REMAINING_PIDS[@]}" -eq 1 ] || exit 93
        ! soak_followup_is_safe || exit 94
        retry_soak_cleanup_failures || exit 95
        [ "$attempts" -eq 2 ] || exit 96
        [ "$SOAK_PROCESS_CLEANUP_BLOCKED" -eq 0 ] || exit 97
        [ "${#SOAK_REMAINING_PIDS[@]}" -eq 0 ] || exit 98
        [ -z "$SOAK_PHASE_PID" ] || exit 99
        soak_followup_is_safe || exit 100
        """
        let result = try runTestProcess(
            "/bin/bash", arguments: ["-c", script, "soak-retry", soakState.path]
        )
        #expect(result.status == 0, "Soak-Exit-Retry: \(result.output)")
    }

    @Test("Prozessbaum-Cleanup verschont eine wiederverwendete Root-PID")
    func processTreeCleanupRejectsMismatchedStartToken() throws {
        let helper = performanceToolsDirectory
            .appendingPathComponent("test-process-tree.sh")
        let script = """
        set -u
        . "$1"
        sleep 30 &
        foreign_pid=$!
        cleanup() {
          kill "$foreign_pid" 2>/dev/null || true
          wait "$foreign_pid" 2>/dev/null || true
        }
        trap cleanup EXIT
        # Dieselbe Nummer steht in der Runner-Liste, aber mit einer anderen
        # Startzeit: genau der Zustand nach einer PID-Wiederverwendung.
        FASTRA_TEST_STARTED_ROOTS=("$foreign_pid")
        FASTRA_TEST_STARTED_GROUPS=("$foreign_pid")
        FASTRA_TEST_STARTED_TOKENS=("nicht-die-echte-startzeit")
        terminate_fastra_test_process_trees "$foreign_pid" || exit 91
        kill -0 "$foreign_pid" 2>/dev/null || exit 92
        """
        let result = try runTestProcess(
            "/bin/bash", arguments: ["-c", script, "test", helper.path]
        )
        #expect(result.status == 0, "PID-Wiederverwendung: \(result.output)")
    }

    @Test("Unit-Test-Runner entfernt Temp- und Preferences-Sandbox auch bei Fehler")
    func unitTestRunnerRemovesSandboxOnFailure() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-unit-runner-test-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let bin = root.appendingPathComponent("bin")
        let fakeSwift = bin.appendingPathComponent("swift")
        let probe = root.appendingPathComponent("probe.txt")
        let preferences = root.appendingPathComponent("preferences")
        let realPreferences = root.appendingPathComponent("real-preferences")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("test.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try FileManager.default.createDirectory(at: bin, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(
            at: preferences, withIntermediateDirectories: true
        )
        try FileManager.default.createDirectory(
            at: realPreferences, withIntermediateDirectories: true
        )
        try """
        #!/bin/bash
        [ "$1" = "test" ] || exit 91
        [ "$CFPREFERENCES_AVOID_DAEMON" = "1" ] || exit 92
        # Der neue Runner führt nach einem Funktionsfehler auch die zweite
        # Phase aus. Das Fixture erzeugt seine Cleanup-Spuren nur im ersten
        # Aufruf; der zweite belegt die korrekte Fehleraggregation.
        [ ! -e "$FASTRA_TEST_PROBE" ] || exit 0
        printf '%s\n%s\n' "$TMPDIR" "$CFFIXED_USER_HOME" > "$FASTRA_TEST_PROBE"
        touch "$TMPDIR/fixture"
        mkdir -p "$CFFIXED_USER_HOME/Library/Preferences"
        touch "$CFFIXED_USER_HOME/Library/Preferences/test.plist"
        domain="FastraTests.RunnerProbe.9E8B2C1A-1234-4EAB-9F00-ABCDEF012345"
        printf '%s\n' "$domain" >> "$FASTRA_TEST_DEFAULTS_REGISTRY"
        touch "$FASTRA_TEST_PREFERENCES_DIRECTORY/$domain.plist"
        touch "$FASTRA_TEST_REAL_PREFERENCES_DIRECTORY/$domain.plist"
        # Bildet cfprefsd nach: Die leere Datei erscheint erst, nachdem der
        # eigentliche Testprozess schon beendet wurde.
        /usr/bin/python3 -c 'import os,sys,time; os.setsid(); time.sleep(.2); open(sys.argv[1],"ab").close()' \
          "$FASTRA_TEST_PREFERENCES_DIRECTORY/$domain.plist" &
        /usr/bin/python3 -c 'import os,sys,time; os.setsid(); time.sleep(.2); open(sys.argv[1],"ab").close()' \
          "$FASTRA_TEST_REAL_PREFERENCES_DIRECTORY/$domain.plist" &
        exit 7
        """.write(to: fakeSwift, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeSwift.path
        )

        let oldPath = ProcessInfo.processInfo.environment["PATH"] ?? "/usr/bin:/bin"
        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path], environment: [
                "PATH": bin.path + ":" + oldPath,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_TEST_PROBE": probe.path,
                "FASTRA_TEST_PREFERENCES_DIRECTORY": preferences.path,
                "FASTRA_TEST_REAL_PREFERENCES_DIRECTORY": realPreferences.path,
            ]
        )
        #expect(result.status == 1, "Testfehler müssen als Exit 1 zusammengeführt werden")
        let recorded = try String(contentsOf: probe, encoding: .utf8)
            .split(whereSeparator: \Character.isNewline)
            .map(String.init)
        #expect(recorded.count == 2)
        for path in recorded {
            #expect(!FileManager.default.fileExists(atPath: path),
                    "Die aufgezeichnete Sandbox muss nach dem Runner verschwunden sein")
        }
        let leftovers = try FileManager.default.contentsOfDirectory(atPath: sandboxParent.path)
        #expect(leftovers.isEmpty)
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: preferences.path
        ).isEmpty)
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: realPreferences.path
        ).isEmpty)
    }

    @Test("Portabilitätsprüfung schützt Ressourcen und räumt nach bestätigtem Prozessende",
          arguments: [false, true])
    func portableRunnerHandlesTermination(uncertainTermination: Bool) throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-portable-runner-test-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let fakeApp = root.appendingPathComponent("Fastra.app")
        let fakeBinary = fakeApp.appendingPathComponent("Contents/MacOS/Fastra")
        let fakeInfo = fakeApp.appendingPathComponent("Contents/Info.plist")
        let fakeTools = root.appendingPathComponent("bin")
        let fakeLSRegister = fakeTools.appendingPathComponent("lsregister")
        let launchServicesProbe = root.appendingPathComponent("lsregister.txt")
        let resources = root.appendingPathComponent("build-resources")
        let bundle = resources.appendingPathComponent("Probe.bundle")
        let bundleFile = bundle.appendingPathComponent("probe.txt")
        let preferences = root.appendingPathComponent("preferences")
        let realPreferences = root.appendingPathComponent("real-preferences")
        let probe = root.appendingPathComponent("starts.txt")
        let orphanPIDs = root.appendingPathComponent("orphan-pids.txt")
        let orphanMarker = root.appendingPathComponent("portable-orphan-marker")
        let originalRunner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("verify-portable-app.sh")
        let terminationReceipt = root.appendingPathComponent("termination.log")
        var runner = originalRunner
        defer {
            // Der geprüfte Wrapper ist nicht zugleich die einzige Sicherung
            // des Tests: Bei einer Regression oder einem frühen Throw beendet
            // dieser Notausgang nur die eindeutig markierte Fixture-Gruppe.
            if let contents = try? String(contentsOf: orphanPIDs, encoding: .utf8) {
                for value in contents.split(whereSeparator: \Character.isNewline) {
                    guard let pid = pid_t(value),
                          let details = try? runTestProcess(
                            "/bin/ps",
                            arguments: ["-p", "\(pid)", "-o", "pgid=,command="]
                          ),
                          details.status == 0,
                          details.output.contains(orphanMarker.path),
                          let groupText = details.output.split(whereSeparator: { $0.isWhitespace }).first,
                          let group = pid_t(groupText), group > 1 else { continue }
                    _ = kill(-group, SIGKILL)
                }
            }
            try? FileManager.default.removeItem(at: root)
        }
        for directory in [sandboxParent, fakeBinary.deletingLastPathComponent(),
                          fakeTools, bundle, preferences, realPreferences] {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true
            )
        }
        try Data("bundle bleibt erhalten".utf8).write(to: bundleFile)
        // Das portable Bundle enthält inzwischen auch den nativen Diff-Helfer.
        // Diese Fixture bildet nur dessen fensterlosen Startvertrag nach.
        let fakeHelper = fakeApp.appendingPathComponent("Contents/Helpers/fastra-diff")
        try FileManager.default.createDirectory(at: fakeHelper.deletingLastPathComponent(),
                                                withIntermediateDirectories: true)
        try """
        #!/bin/bash
        [ "$#" = 2 ] && [ "$1" = --capabilities ] && [ "$2" = --json ] || exit 2
        printf '%s\n' '{"protocol":1}'
        """.write(to: fakeHelper, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: fakeHelper.path)
        let fakeControl = fakeApp.appendingPathComponent("Contents/Helpers/fastra-control")
        try FileManager.default.copyItem(at: fakeHelper, to: fakeControl)
        // Die Portabilitätsprüfung vergleicht die Lizenz in der App mit der
        // Datei im Projektstamm. Beide Testvarianten brauchen dieselben Bytes.
        let license = originalRunner.deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("LICENSE")
        let bundledLicense = fakeApp.appendingPathComponent("Contents/Resources/LICENSE")
        let fakeDictionary = fakeApp.appendingPathComponent("Contents/Resources/Fastra.sdef")
        try FileManager.default.createDirectory(at: fakeDictionary.deletingLastPathComponent(),
                                                withIntermediateDirectories: true)
        try "<dictionary/>".write(to: fakeDictionary, atomically: true, encoding: .utf8)
        try FileManager.default.copyItem(at: license, to: bundledLicense)
        let infoData = try PropertyListSerialization.data(
            fromPropertyList: ["CFBundleIdentifier": "de.dm0.fastra"],
            format: .xml,
            options: 0
        )
        try infoData.write(to: fakeInfo)
        try """
        #!/bin/bash
        printf '%s\n' "$@" >> "$FASTRA_TEST_LSREGISTER_LOG"
        """.write(to: fakeLSRegister, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeLSRegister.path
        )
        if uncertainTermination {
            // Auch für die Runner-Kopie die Struktur LICENSE und app/ nachbilden.
            let appDirectory = root.appendingPathComponent("app")
            try FileManager.default.createDirectory(at: appDirectory, withIntermediateDirectories: false)
            try FileManager.default.copyItem(at: license, to: root.appendingPathComponent("LICENSE"))
            let tools = appDirectory.appendingPathComponent("tools")
            runner = appDirectory.appendingPathComponent("verify-portable-app.sh")
            try FileManager.default.copyItem(at: originalRunner, to: runner)
            try FileManager.default.createDirectory(at: tools, withIntermediateDirectories: false)
            try FileManager.default.createSymbolicLink(at: tools.appendingPathComponent("test-sandbox.sh"),
                withDestinationURL: performanceToolsDirectory.appendingPathComponent("test-sandbox.sh"))
            // Der App-Start bleibt echt. Erst nach dem Wait meldet die
            // Attrappe den Prozessbaum als ungeklärt.
            try #"""
            . "$FASTRA_TEST_PORTABLE_PROCESS_TOOLS"
            termination_reported=0
            terminate_fastra_test_process_trees() {
                if [ "$#" -ne 1 ] || [ "$1" != "$FASTRA_TEST_STARTED_PID" ] || fastra_test_pid_is_live "$1"; then
                    printf 'UNEXPECTED_TARGET %s\n' "$*" >> "$FASTRA_TEST_PORTABLE_TERMINATION_LOG"
                    return 2
                fi
                termination_reported=1
                printf 'UNCERTAIN %s\n' "$1" >> "$FASTRA_TEST_PORTABLE_TERMINATION_LOG"
                return 2
            }
            wait() {
                if [ "$termination_reported" -eq 1 ]; then
                    printf 'UNEXPECTED_WAIT %s\n' "$*" >> "$FASTRA_TEST_PORTABLE_TERMINATION_LOG"
                    return 99
                fi
                builtin wait "$@"
            }
            """#.write(to: tools.appendingPathComponent("test-process-tree.sh"), atomically: true, encoding: .utf8)
        }
        try """
        #!/bin/bash
        [ "$CFPREFERENCES_AVOID_DAEMON" = "1" ] || exit 91
        [ "$HOME" = "$CFFIXED_USER_HOME" ] || exit 92
        [ -n "$FASTRA_SELFTEST_DEFAULTS_SUITE" ] || exit 93
        [ -n "$FASTRA_TEST_DEFAULTS_REGISTRY" ] || exit 94
        [ ! -e "$FASTRA_TEST_PORTABLE_RESOURCE_FILE" ] || exit 96
        domain="$FASTRA_SELFTEST_DEFAULTS_SUITE"
        printf '%s\n' "$domain" >> "$FASTRA_TEST_DEFAULTS_REGISTRY"
        printf '%s|%s|%s|%s\n' \
          "$FASTRA_SELFTEST" "$domain" "$TMPDIR" "$CFFIXED_USER_HOME" \
          >> "$FASTRA_TEST_PROBE"
        touch "$FASTRA_TEST_PREFERENCES_DIRECTORY/$domain.plist"
        touch "$FASTRA_TEST_REAL_PREFERENCES_DIRECTORY/$domain.plist"
        if [ "$FASTRA_TEST_PORTABLE_UNCERTAIN" = 1 ]; then
          echo "SELFTEST $FASTRA_SELFTEST: PASS — Probe" >&2
          exit 0
        fi
        # cfprefsd schreibt gelegentlich erst nach dem App-Ende. Die entkoppelte
        # Probe bildet genau diesen Nachlauf außerhalb der App-Prozessgruppe ab.
        /usr/bin/python3 -c \
          'import os,sys,time; os.setsid(); time.sleep(.2); open(sys.argv[1],"ab").close()' \
          "$FASTRA_TEST_PREFERENCES_DIRECTORY/$domain.plist" &
        /usr/bin/python3 -c \
          'import os,sys,time; os.setsid(); time.sleep(.2); open(sys.argv[1],"ab").close()' \
          "$FASTRA_TEST_REAL_PREFERENCES_DIRECTORY/$domain.plist" &
        # Dieses TERM-resistente Kind bleibt dagegen absichtlich in der vom
        # Runner angelegten App-Prozessgruppe. Der Wrapper muss es auch dann
        # beenden, wenn sein App-Leiter bereits normal ausgestiegen ist.
        orphan_ready="$TMPDIR/orphan-ready.$$"
        /bin/bash -c \
          'trap "" TERM; orphan_marker="$1"; orphan_ready="$2"; : > "$orphan_ready"; while :; do /bin/sleep 1; done' \
          fastra-portable-orphan "$FASTRA_TEST_ORPHAN_MARKER" "$orphan_ready" &
        orphan_pid=$!
        printf '%s\n' "$orphan_pid" >> "$FASTRA_TEST_ORPHAN_PIDS"
        for _ in 1 2 3 4 5 6 7 8 9 10; do
          [ -e "$orphan_ready" ] && break
          /bin/sleep 0.01
        done
        [ -e "$orphan_ready" ] || exit 95
        echo "SELFTEST $FASTRA_SELFTEST: PASS — Probe" >&2
        exit 0
        """.write(to: fakeBinary, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeBinary.path
        )

        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path, fakeApp.path, resources.path],
            environment: [
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_TEST_PREFERENCES_DIRECTORY": preferences.path,
                "FASTRA_TEST_REAL_PREFERENCES_DIRECTORY": realPreferences.path,
                "FASTRA_TEST_PROBE": probe.path,
                "FASTRA_TEST_ORPHAN_PIDS": orphanPIDs.path,
                "FASTRA_TEST_ORPHAN_MARKER": orphanMarker.path,
                "FASTRA_TEST_LSREGISTER": fakeLSRegister.path,
                "FASTRA_TEST_LSREGISTER_LOG": launchServicesProbe.path,
                "FASTRA_TEST_PORTABLE_UNCERTAIN": uncertainTermination ? "1" : "0",
                "FASTRA_TEST_PORTABLE_RESOURCE_FILE": bundleFile.path,
                "FASTRA_TEST_PORTABLE_PROCESS_TOOLS": performanceToolsDirectory.appendingPathComponent("test-process-tree.sh").path,
                "FASTRA_TEST_PORTABLE_TERMINATION_LOG": terminationReceipt.path,
            ]
        )
        #expect(result.status == (uncertainTermination ? 2 : 0), "Portabilitäts-Runner: \(result.output)")
        let starts = try String(contentsOf: probe, encoding: .utf8)
            .split(whereSeparator: \Character.isNewline)
            .map { $0.split(separator: "|", omittingEmptySubsequences: false).map(String.init) }
        #expect(try String(contentsOf: bundleFile, encoding: .utf8) == "bundle bleibt erhalten")
        if uncertainTermination {
            try #require(starts.count == 1 && starts[0].count == 4 && starts[0][0] == "localization")
            let attempts = try String(contentsOf: terminationReceipt, encoding: .utf8)
                .split(whereSeparator: \.isNewline)
            #expect(attempts.count == 2 && attempts.first?.hasPrefix("UNCERTAIN ") == true && attempts.first == attempts.last)
            let sandboxes = try FileManager.default.contentsOfDirectory(at: sandboxParent, includingPropertiesForKeys: nil)
            try #require(sandboxes.count == 1)
            let reported = try #require(result.output.split(whereSeparator: \.isNewline).first {
                $0.contains("Sandbox zur Diagnose behalten:")
            })
            let separator = try #require(reported.range(of: "Sandbox zur Diagnose behalten: "))
            let reportedPath = URL(fileURLWithPath: String(reported[separator.upperBound...]))
            let canonicalSandbox = try #require(canonicalPath(for: sandboxes[0]))
            #expect(canonicalPath(for: reportedPath) == canonicalSandbox)
            let registry = sandboxes[0].appendingPathComponent("defaults-registry.txt")
            #expect(try String(contentsOf: registry, encoding: .utf8) == "\(starts[0][1])\n")
            for directory in [preferences, realPreferences] {
                #expect(FileManager.default.fileExists(atPath: directory.appendingPathComponent("\(starts[0][1]).plist").path))
            }
            #expect(!FileManager.default.fileExists(atPath: launchServicesProbe.path))
            return
        }
        #expect(starts.count == 2)
        #expect(starts.map(\.first) == ["localization", "search"])
        #expect(starts.allSatisfy { $0.count == 4 })
        #expect(Set(starts.compactMap { $0.count > 1 ? $0[1] : nil }).count == 2,
                "Jeder App-Start braucht eine eigene Preferences-Suite")
        for start in starts where start.count == 4 {
            #expect(start[2].hasPrefix(sandboxParent.path + "/"))
            #expect(start[3].hasPrefix(sandboxParent.path + "/"))
        }
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: sandboxParent.path
        ).isEmpty)
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: preferences.path
        ).isEmpty)
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: realPreferences.path
        ).isEmpty)
        let unregisterArguments = try String(
            contentsOf: launchServicesProbe, encoding: .utf8
        ).split(whereSeparator: \Character.isNewline).map(String.init)
        let canonicalFakeApp = try #require(canonicalPath(for: fakeApp))
        #expect(unregisterArguments == ["-u", canonicalFakeApp],
                "Das direkte Test-Bundle muss am kanonischen Pfad abgemeldet werden")
        let recordedOrphans = try String(contentsOf: orphanPIDs, encoding: .utf8)
            .split(whereSeparator: \Character.isNewline)
            .compactMap { pid_t($0) }
        #expect(recordedOrphans.count == 2)
        for pid in recordedOrphans {
            errno = 0
            #expect(kill(pid, 0) == -1 && errno == ESRCH,
                    "Verwaistes Kind \(pid) lebt nach der Portabilitätsprüfung weiter")
        }
    }

    @Test("Unit-Test-Runner beendet verwaistes Kind nach Ende des Testprozesses")
    func unitTestRunnerStopsOrphanAfterRootExit() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-unit-orphan-test-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let bin = root.appendingPathComponent("bin")
        let fakeSwift = bin.appendingPathComponent("swift")
        let probe = root.appendingPathComponent("child.txt")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("test.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try FileManager.default.createDirectory(at: bin, withIntermediateDirectories: true)
        try """
        #!/bin/bash
        trap '' TERM
        sleep 30 &
        printf '%s\n' "$!" > "$FASTRA_TEST_PROBE"
        exit 7
        """.write(to: fakeSwift, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeSwift.path
        )

        let oldPath = ProcessInfo.processInfo.environment["PATH"] ?? "/usr/bin:/bin"
        let result = try runTestProcess(
            "/bin/bash", arguments: [runner.path], environment: [
                "PATH": bin.path + ":" + oldPath,
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_TEST_PROBE": probe.path,
            ]
        )
        #expect(result.status == 1)
        let childPID = try #require(Int32(
            String(contentsOf: probe, encoding: .utf8)
                .trimmingCharacters(in: .whitespacesAndNewlines)
        ))
        #expect(kill(childPID, 0) != 0, "Verwaistes Kind blieb nach Runner-Ende aktiv")
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: sandboxParent.path
        ).isEmpty)
    }

    @Test("Unit-Test-Runner beendet beim Signal auch gestoppte Kindprozesse")
    func unitTestRunnerStopsChildrenOnSignal() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-unit-signal-test-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let bin = root.appendingPathComponent("bin")
        let fakeSwift = bin.appendingPathComponent("swift")
        let probe = root.appendingPathComponent("pids.txt")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("test.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try FileManager.default.createDirectory(at: bin, withIntermediateDirectories: true)
        try """
        #!/bin/bash
        trap '' TERM
        sleep 30 &
        child=$!
        printf '%s %s\n' "$$" "$child" > "$FASTRA_TEST_PROBE"
        kill -STOP $$
        wait "$child"
        """.write(to: fakeSwift, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeSwift.path
        )

        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/bin/bash")
        process.arguments = [runner.path]
        let oldPath = ProcessInfo.processInfo.environment["PATH"] ?? "/usr/bin:/bin"
        process.environment = ProcessInfo.processInfo.environment.merging([
            "PATH": bin.path + ":" + oldPath,
            "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
            "FASTRA_TEST_PROBE": probe.path,
        ], uniquingKeysWith: { _, new in new })
        // Runner-Ausgabe in Dateien leiten. Ungelesene Pipes können den Schreiber
        // bei voller Kapazität im `write()` und damit den Testlauf blockieren.
        let outputLog = root.appendingPathComponent("runner.out")
        let errorLog = root.appendingPathComponent("runner.err")
        FileManager.default.createFile(atPath: outputLog.path, contents: nil)
        FileManager.default.createFile(atPath: errorLog.path, contents: nil)
        process.standardOutput = try FileHandle(forWritingTo: outputLog)
        process.standardError = try FileHandle(forWritingTo: errorLog)
        // Gelesen wird die Ausgabe nur für die Fehlermeldung: Ohne sie steht im
        // Protokoll bloß „Datei fehlt" und nicht, woran der Runner scheiterte.
        func runnerLog() -> String {
            let out = (try? String(contentsOf: outputLog, encoding: .utf8)) ?? ""
            let error = (try? String(contentsOf: errorLog, encoding: .utf8)) ?? ""
            return String((out + error).suffix(2_000))
        }
        try process.run()
        // Frist bewusst weit: Im seriellen Gesamtlauf mit Fremdlast braucht der
        // Start von test.sh deutlich länger als die früheren drei Sekunden.
        let probeDeadline = Date().addingTimeInterval(30)
        while !FileManager.default.fileExists(atPath: probe.path),
              Date() < probeDeadline {
            usleep(20_000)
        }
        #expect(FileManager.default.fileExists(atPath: probe.path),
                "Runner erreichte die Probe nicht: \(runnerLog())")
        process.terminate()
        // Kein `waitUntilExit`: Das wartet unbegrenzt und nimmt bei einem
        // hängenden Runner den ganzen Testlauf mit. Stattdessen begrenzt
        // pollen und die Frist danach hart durchsetzen.
        let exitDeadline = Date().addingTimeInterval(30)
        while process.isRunning, Date() < exitDeadline { usleep(20_000) }
        if process.isRunning {
            // Ein Gruppensignal nur an eine eigene Gruppe des Runners; eine mit
            // dem Unit-Runner geteilte Gruppe würde diesen selbst treffen.
            let group = getpgid(process.processIdentifier)
            if group > 0, group != getpgid(0) { kill(-group, SIGKILL) }
            kill(process.processIdentifier, SIGKILL)
            Issue.record("test.sh endete 30 s nach dem Signal nicht: \(runnerLog())")
            let killDeadline = Date().addingTimeInterval(5)
            while process.isRunning, Date() < killDeadline { usleep(20_000) }
        }

        let pids = try String(contentsOf: probe, encoding: .utf8)
            .split(separator: " ").compactMap { Int32($0.trimmingCharacters(in: .whitespacesAndNewlines)) }
        #expect(pids.count == 2)
        for _ in 0..<100 where pids.contains(where: { kill($0, 0) == 0 }) {
            usleep(20_000)
        }
        for pid in pids {
            #expect(kill(pid, 0) != 0, "Runner ließ Prozess \(pid) zurück")
        }
        #expect(try FileManager.default.contentsOfDirectory(
            atPath: sandboxParent.path
        ).isEmpty)
    }

    @Test("Performance-Status meldet ungeklärte Historie und begrenzt Hilfsprozesse")
    func performanceStatusAndCommandLimits() throws {
        let script = performanceToolsDirectory
            .appendingPathComponent("tests/test_selftest_performance.py")
        let result = try runTestProcess(
            "/usr/bin/python3", arguments: [script.path]
        )
        #expect(result.status == 0, "Performance-Regressionen: \(result.output)")
        #expect(result.output.contains("\nOK\n"), "Python-Prüflauf fehlt: \(result.output)")
    }

    @Test("Messdatei ist atomar, begrenzt und ignoriert unqualifizierte Läufe")
    func performanceStorageSelfTest() throws {
        let script = performanceToolsDirectory
            .appendingPathComponent("selftest-performance.py")
        let result = try runTestProcess(
            "/usr/bin/python3", arguments: [script.path, "self-test"]
        )
        #expect(result.status == 0)
        #expect(result.output.contains("PERFORMANCE-SELFTEST PASS"))
    }

    @Test("Fenster-Sperre blockiert Parallelbetrieb und übernimmt tote Besitzer")
    func guiLockSerializesAcrossRunners() throws {
        let directory = testTemporaryDirectory()
            .appendingPathComponent("fastra-gui-lock-test-\(UUID().uuidString)")
        let release = directory.appendingPathExtension("release")
        let ready = directory.appendingPathExtension("ready")
        let script = performanceToolsDirectory.appendingPathComponent("gui-test-lock.sh")
        defer {
            try? FileManager.default.removeItem(at: directory)
            try? FileManager.default.removeItem(at: ready)
            try? FileManager.default.removeItem(at: directory.appendingPathExtension("guard"))
            try? FileManager.default.removeItem(at: release)
        }

        let holder = Process()
        holder.executableURL = URL(fileURLWithPath: "/bin/bash")
        holder.arguments = [
            "-c",
            ". \"$1\"; FASTRA_GUI_LOCK_DIR=\"$2\"; "
                + "acquire_fastra_gui_test_lock || exit $?; "
                + ": > \"$4\" || exit 1; "
                + "while [ ! -e \"$3\" ]; do sleep 0.01; done; "
                + "release_fastra_gui_test_lock",
            "lock-holder", script.path, directory.path, release.path, ready.path,
        ]
        holder.standardOutput = FileHandle.nullDevice
        holder.standardError = FileHandle.nullDevice
        try holder.run()
        defer {
            if holder.isRunning {
                try? Data().write(to: release)
                holder.terminate()
                holder.waitUntilExit()
            }
        }

        // Die PID-Datei entsteht noch innerhalb der kurzzeitigen Sperre
        // des Hilfsprozesses. Erst nach dessen Rückkehr ist der Besitzer bereit.
        let deadline = Date().addingTimeInterval(10)
        while holder.isRunning, !FileManager.default.fileExists(atPath: ready.path), Date() < deadline {
            Thread.sleep(forTimeInterval: 0.01)
        }
        try #require(holder.isRunning && FileManager.default.fileExists(atPath: ready.path))
        #expect(FileManager.default.fileExists(atPath: directory.appendingPathComponent("pid").path))

        let contender = try runTestProcess(
            "/bin/bash",
            arguments: [
                "-c",
                ". \"$1\"; FASTRA_GUI_LOCK_DIR=\"$2\"; "
                    + "acquire_fastra_gui_test_lock",
                "lock-contender", script.path, directory.path,
            ]
        )
        #expect(contender.status == 2)
        #expect(contender.output.contains("läuft bereits"))
        try Data().write(to: release)
        holder.waitUntilExit()
        #expect(holder.terminationStatus == 0)
        try? FileManager.default.removeItem(at: release)

        // Das atomare mkdir geschieht knapp vor dem Schreiben der PID. Ein
        // Mitbewerber darf diese frische, noch unvollständige Sperre nicht
        // irrtümlich als verwaist entfernen.
        try FileManager.default.createDirectory(at: directory,
                                                withIntermediateDirectories: false)
        let acquiring = try runTestProcess(
            "/bin/bash",
            arguments: [
                "-c",
                ". \"$1\"; FASTRA_GUI_LOCK_DIR=\"$2\"; "
                    + "acquire_fastra_gui_test_lock",
                "lock-acquiring", script.path, directory.path,
            ]
        )
        #expect(acquiring.status == 2)
        #expect(acquiring.output.contains("wird gerade eingerichtet"))
        #expect(FileManager.default.fileExists(atPath: directory.path))
        try FileManager.default.removeItem(at: directory)

        try FileManager.default.createDirectory(at: directory,
                                                withIntermediateDirectories: false)
        // Eine wiederverwendete PID darf nicht genügen: Der Startzeit-Token
        // gehört zu einem anderen Prozess und macht die Sperre damit verwaist.
        try "\(ProcessInfo.processInfo.processIdentifier)\nfremder-start-token\n".write(
            to: directory.appendingPathComponent("pid"),
            atomically: true,
            encoding: .utf8
        )
        let recovery = try runTestProcess(
            "/bin/bash",
            arguments: [
                "-c",
                ". \"$1\"; FASTRA_GUI_LOCK_DIR=\"$2\"; "
                    + "acquire_fastra_gui_test_lock && release_fastra_gui_test_lock",
                "lock-recovery", script.path, directory.path,
            ]
        )
        #expect(recovery.status == 0)
        #expect(!FileManager.default.fileExists(atPath: directory.path))
    }

    @Test("Zwei Übernehmer können eine verwaiste Fenster-Sperre nicht gleichzeitig besitzen")
    func concurrentStaleGuiLockRecoveryHasOneOwner() throws {
        let script = performanceToolsDirectory.appendingPathComponent("gui-test-lock.sh")
        let result = try runTestProcess("/usr/bin/python3", arguments: ["-c", #"""
        import os, pathlib, subprocess, sys, tempfile, time

        def wait_for(path):
            end = time.monotonic() + 10
            while not path.exists():
                if time.monotonic() >= end:
                    raise RuntimeError("Fixture-Marker fehlt: " + path.name)
                time.sleep(0.01)

        with tempfile.TemporaryDirectory(prefix="fastra-lock-recovery-") as directory:
            root = pathlib.Path(directory)
            lock = root / "lock"
            lock.mkdir()
            (lock / "pid").write_text("999999999\nverwaist\n")
            binary = root / "bin"
            binary.mkdir()
            ps = binary / "ps"
            # A hat den alten Besitzer bereits gelesen. Vor dessen
            # Lebendigkeitsprüfung darf B die Übernahme versuchen.
            ps.write_text('''#!/bin/bash
        if [ "$FASTRA_LOCK_ACTOR" = a ] && [ "${1:-}" = -p ] && [ "${2:-}" = 999999999 ]; then
          : > "$FASTRA_LOCK_ROOT/paused"
          for n in {1..1000}; do
            [ ! -e "$FASTRA_LOCK_ROOT/resume" ] || break
            /bin/sleep 0.01
          done
        fi
        exec /bin/ps "$@"
        ''')
            ps.chmod(0o700)
            command = '''
        . "$1"
        acquire_fastra_gui_test_lock
        status=$?
        printf '%s' "$status" > "$FASTRA_LOCK_ROOT/$FASTRA_LOCK_ACTOR-result"
        if [ "$status" -eq 0 ]; then
          for n in {1..1000}; do
            [ ! -e "$FASTRA_LOCK_ROOT/done" ] || break
            /bin/sleep 0.01
          done
          release_fastra_gui_test_lock || exit $?
        fi
        exit "$status"
        '''
            processes = []
            try:
                for actor in ["a", "b"]:
                    environment = dict(os.environ, FASTRA_LOCK_ACTOR=actor,
                        FASTRA_LOCK_ROOT=directory, FASTRA_GUI_LOCK_DIR=str(lock),
                        PATH=str(binary) + ":" + os.environ.get("PATH", "/usr/bin:/bin"))
                    processes.append(subprocess.Popen(["/bin/bash", "-c", command,
                        "lock-fixture", sys.argv[1]], env=environment,
                        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
                    wait_for(root / ("paused" if actor == "a" else "b-result"))
                (root / "resume").touch()
                wait_for(root / "a-result")
                statuses = [(root / (actor + "-result")).read_text() for actor in ["a", "b"]]
                assert statuses == ["0", "2"], "Gleichzeitiger Sperrenbesitz: " + repr(statuses)
            finally:
                (root / "resume").touch()
                (root / "done").touch()
                for process in processes:
                    try:
                        process.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait(timeout=5)
            assert [p.returncode for p in processes] == [0, 2]
            assert not lock.exists(), "Besitzer konnte seine Sperre nicht freigeben"
        print("LOCK-RECOVERY PASS")
        """#, script.path])
        #expect(result.status == 0, "Sperren-Gegenprobe: \(result.output)")
        #expect(result.output.contains("LOCK-RECOVERY PASS"))
    }

    @Test("Sperren-Guard bleibt beim Kindprozess und lehnt Symlinks ab")
    func guiLockGuardSurvivesSupervisorAndRejectsSymlinks() throws {
        let script = performanceToolsDirectory.appendingPathComponent("gui-test-lock-guard.py")
        let result = try runTestProcess("/usr/bin/python3", arguments: ["-c", #"""
        import pathlib, subprocess, sys, tempfile, time
        with tempfile.TemporaryDirectory(prefix="fastra-guard-lifetime-") as directory:
            root = pathlib.Path(directory)
            gate = root / "lock.guard"
            helper = ["/usr/bin/python3", sys.argv[1], str(gate)]
            worker = '''
        : > "$1/ready"
        for n in {1..80}; do
          [ ! -e "$1/done" ] || break
          /bin/sleep 0.1
        done
        '''
            holder = subprocess.Popen(helper + ["/bin/bash", "-c", worker, "guard-fixture", directory],
                stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            try:
                end = time.monotonic() + 5
                while not (root / "ready").exists() and time.monotonic() < end:
                    time.sleep(0.01)
                assert (root / "ready").exists(), "Änderungsprozess nicht gestartet"
                holder.kill()
                holder.wait(timeout=2)
                blocked = subprocess.run(helper + ["/usr/bin/true"], capture_output=True, timeout=3)
                assert blocked.returncode == 2, "Sperre endet vor dem Änderungsprozess"
            finally:
                (root / "done").touch()
                # Die geerbte Ausgabepipe schließt erst mit dem Kind. Die
                # Fixture beendet sich zusätzlich selbst nach höchstens 8 s.
                holder.communicate(timeout=10)
            available = subprocess.run(helper + ["/usr/bin/true"], capture_output=True, timeout=3)
            assert available.returncode == 0, "Sperre bleibt nach Prozessende hängen"
            target = root / "sentinel"
            target.write_text("unverändert")
            link = root / "link"
            link.symlink_to(target)
            rejected = subprocess.run(["/usr/bin/python3", sys.argv[1], str(link),
                "/usr/bin/true"], capture_output=True, timeout=3)
            assert rejected.returncode == 2 and target.read_text() == "unverändert"
        print("LOCK-GUARD PASS")
        """#, script.path])
        #expect(result.status == 0, "Guard-Gegenprobe: \(result.output)")
        #expect(result.output.contains("LOCK-GUARD PASS"))
    }

    @Test("Abgewiesener Runner beendet den Prozess des Sperrenbesitzers nicht")
    func rejectedRunnerDoesNotKillLockOwnersApp() throws {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-runner-lock-test-\(UUID().uuidString)")
        let lock = root.appendingPathComponent("runner.lock")
        let fakeApp = root.appendingPathComponent("Fastra")
        let childPID = root.appendingPathComponent("child.pid")
        let release = root.appendingPathComponent("release")
        let lockScript = performanceToolsDirectory.appendingPathComponent("gui-test-lock.sh")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createDirectory(at: root,
                                                withIntermediateDirectories: true)
        try "#!/bin/bash\nexec sleep 30\n".write(to: fakeApp, atomically: true,
                                              encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeApp.path
        )

        let holder = Process()
        holder.executableURL = URL(fileURLWithPath: "/bin/bash")
        holder.arguments = [
            "-c",
            ". \"$1\"; FASTRA_GUI_LOCK_DIR=\"$2\"; "
                + "acquire_fastra_gui_test_lock || exit $?; "
                + "\"$3\" & child=$!; printf '%s\\n' \"$child\" > \"$4\"; "
                + "while [ ! -e \"$5\" ]; do sleep 0.01; done; "
                + "kill \"$child\" 2>/dev/null || true; "
                + "wait \"$child\" 2>/dev/null || true; "
                + "release_fastra_gui_test_lock",
            "runner-holder", lockScript.path, lock.path, fakeApp.path, childPID.path,
            release.path,
        ]
        holder.standardOutput = FileHandle.nullDevice
        holder.standardError = FileHandle.nullDevice
        try holder.run()
        defer {
            if holder.isRunning {
                try? Data().write(to: release)
                holder.terminate()
                holder.waitUntilExit()
            }
        }

        let deadline = Date().addingTimeInterval(10)
        while !FileManager.default.fileExists(atPath: childPID.path), Date() < deadline {
            Thread.sleep(forTimeInterval: 0.01)
        }
        let pidText = try String(contentsOf: childPID, encoding: .utf8)
            .trimmingCharacters(in: .whitespacesAndNewlines)
        let pid = try #require(Int32(pidText))

        let contender = try runTestProcess(
            "/bin/bash",
            arguments: [runner.path, "search"],
            environment: [
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
            ]
        )
        #expect(contender.status == 2)
        #expect(kill(pid, 0) == 0)
        try Data().write(to: release)
        holder.waitUntilExit()
        #expect(holder.terminationStatus == 0)
    }
}

/// Runner-Fixtures müssen Einstellungen und Saved State auf Wegwerfziele
/// umleiten. Geprüft werden Wächter und vollständiger Sicherungs-/Restore-Weg,
/// ohne echte Nutzereinstellungen anzufassen.
@Suite("Umlenkung der echten Einstellungen in Runner-Fixtures", .serialized)
struct SelfTestRunnerProductStateOverrideTests {
    private struct Fixture {
        let root: URL
        let sandboxParent: URL
        let fakeApp: URL
        let probe: URL
        let runner: URL
        var environment: [String: String]
    }

    /// Ersatz-Binary, das seinen Start beweist (Probe-Datei) und auf Wunsch
    /// einen Schlüssel in die umgelenkte Domain und eine Datei in den
    /// umgelenkten Saved State schreibt — beides über den echten Home-Pfad,
    /// weil der Runner dem Testprozess ein Sandbox-Home unterschiebt.
    private func makeFixture() throws -> Fixture {
        let root = testTemporaryDirectory()
            .appendingPathComponent("fastra-selftest-override-\(UUID().uuidString)")
        let sandboxParent = root.appendingPathComponent("sandboxes")
        let lock = root.appendingPathComponent("gui.lock")
        let fakeApp = root.appendingPathComponent("Fastra")
        let probe = root.appendingPathComponent("started.probe")
        let runner = performanceToolsDirectory.deletingLastPathComponent()
            .appendingPathComponent("selftest.sh")
        try FileManager.default.createDirectory(
            at: sandboxParent, withIntermediateDirectories: true
        )
        try #"""
        #!/bin/bash
        : > "$FASTRA_TEST_STARTED_PROBE"
        if [ "${FASTRA_TEST_MUTATE_PRODUCT_STATE:-0}" = 1 ]; then
          fixture_defaults_write() {
            env -u CFFIXED_USER_HOME -u CFPREFERENCES_AVOID_DAEMON HOME="$FASTRA_TEST_REAL_HOME" \
              /usr/bin/defaults write "$FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN" "$@"
          }
          fixture_defaults_write kept -int 3 || exit 87
          fixture_defaults_write addedDuringRun -int 2 || exit 87
          fixture_defaults_write "NSWindow Frame probe window" -string "0 0 10 10" || exit 87
          printf 'changed' > "$FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR/window.data" || exit 88
          : > "$FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR/added-during-run.data" || exit 88
        fi
        printf 'SELFTEST-RESULT v=1 test=search status=PASS\n' >&2
        printf 'SELFTEST search: PASS — Ersatz-Binary\n' >&2
        """#.write(to: fakeApp, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: fakeApp.path
        )
        let isolatedPath = try pathIgnoringForeignFastraProcess(in: root)
        return Fixture(
            root: root, sandboxParent: sandboxParent, fakeApp: fakeApp, probe: probe,
            runner: runner,
            environment: [
                "PATH": isolatedPath,
                "FASTRA_GUI_LOCK_DIR": lock.path,
                "FASTRA_SELFTEST_APP_BIN": fakeApp.path,
                "FASTRA_SELFTEST_TEST_CONSOLE_UNLOCKED": "1",
                "FASTRA_TEST_SANDBOX_PARENT": sandboxParent.path,
                "FASTRA_TEST_STARTED_PROBE": probe.path,
                "FASTRA_TEST_MUTATE_PRODUCT_STATE": "0",
            ]
        )
    }

    enum ForeignAppProbe: String, CaseIterable {
        case canonical, versioned, renamed, otherExecutable, exited, missing

        var bundleName: String {
            switch self {
            case .canonical, .exited, .missing: "Fastra.app"
            case .versioned: "Fastra Test-Build-42.app"
            case .renamed, .otherExecutable: "Temp.app"
            }
        }

        var executableName: String { self == .otherExecutable ? "FastraOther" : "Fastra" }
        var shouldBlock: Bool { [.canonical, .versioned, .renamed].contains(self) }
    }

    @Test("Fremde App-Bundles werden vor Start und Stateänderung abgewiesen",
          arguments: ForeignAppProbe.allCases)
    func serialRunnerIntegrationForeignAppGuard(probe: ForeignAppProbe) throws {
        var fixture = try makeFixture()
        let domain = throwawayProductDefaultsDomain()
        let savedState = throwawayProductSavedStateDirectory(in: fixture.sandboxParent)
        let binary = fixture.root.appendingPathComponent(probe.bundleName)
            .appendingPathComponent("Contents/MacOS").appendingPathComponent(probe.executableName)
        let source = fixture.root.appendingPathComponent("sleeper.c")
        let sleeper = Process()
        var identity: ProcessIdentity?
        var probePID: pid_t?
        defer {
            if let probePID, sleeper.isRunning {
                stopTestFixtureProcess(probePID, marker: binary.path)
            }
            if !sleeper.isRunning {
                if probePID != nil { sleeper.waitUntilExit() }
                try? FileManager.default.removeItem(at: fixture.root)
            } else {
                Issue.record("Eigener Probeprozess lebt weiter; Fixture bleibt erhalten: \(fixture.root.path)")
            }
            _ = try? runTestProcess("/usr/bin/defaults", arguments: ["delete", domain], timeout: 10)
        }
        // Auch die CLI-Domain beim Prozessende und im äußeren cfprefsd-
        // Nachlauf entfernen; der lokale Defer allein genügt dafür nicht.
        _ = testSuiteDefaults(named: domain)
        let registryPath = try #require(ProcessInfo.processInfo.environment["FASTRA_TEST_DEFAULTS_REGISTRY"],
                                        "Äußere Defaults-Cleanup-Registry fehlt")
        let registeredDomains = try String(contentsOfFile: registryPath, encoding: .utf8)
            .split(whereSeparator: \.isNewline)
        try #require(registeredDomains.contains(Substring(domain)),
                     "Wegwerf-Domain fehlt in äußerer Defaults-Cleanup-Registry")
        try FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: fixture.root.path)
        try FileManager.default.createDirectory(at: binary.deletingLastPathComponent(),
                                                withIntermediateDirectories: true)
        try """
        #include <unistd.h>
        int main(void) {
            alarm(180);
            for (;;) pause();
        }
        """.write(to: source, atomically: true, encoding: .utf8)
        let compile = try runTestProcess("/usr/bin/clang", arguments: [source.path, "-o", binary.path])
        try #require(compile.status == 0, "Sleeper-Kompilierung: \(compile.output)")
        if probe != .missing {
            sleeper.executableURL = binary
            sleeper.standardOutput = FileHandle.nullDevice
            sleeper.standardError = FileHandle.nullDevice
            try sleeper.run()
            let pid = sleeper.processIdentifier
            probePID = pid
            let token = try #require(ProcessGroupOperations.live.startToken(pid))
            identity = ProcessIdentity(pid: pid, startToken: token)
            let command = try runTestProcess("/bin/ps", arguments: ["-ww", "-p", "\(pid)", "-o", "command="], timeout: 2)
            try #require(command.status == 0 && command.output.contains(binary.path),
                         "Eigener Sleeper nicht unter seinem Binarypfad bereit: \(command.output)")
            if probe == .exited {
                stopTestFixtureProcess(pid, marker: binary.path)
                try #require(!sleeper.isRunning, "Eigener Sleeper ließ sich nicht beenden")
                sleeper.waitUntilExit()
                try #require(ProcessGroupOperations.live.startToken(pid) == nil)
            }
        }
        // Die fehlende PID ist ebenfalls nur ein Filterziel. Der Shim darf
        // deshalb niemals ersatzweise eine reale Produktinstanz durchlassen.
        let filterIdentity = identity ?? ProcessIdentity(pid: .max, startToken: 0)
        fixture.environment["PATH"] = try pathIgnoringForeignFastraProcess(
            in: fixture.root, matchingForeignProcess: filterIdentity
        )
        fixture.environment["FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN"] = domain
        fixture.environment["FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR"] = savedState.path
        let seed = try runTestProcess("/usr/bin/defaults",
                                      arguments: ["write", domain, "kept", "-int", "1"], timeout: 10)
        try #require(seed.status == 0, "Wegwerf-Domain vorbereiten: \(seed.output)")
        let before = try runTestProcess("/usr/bin/defaults", arguments: ["export", domain, "-"], timeout: 10)
        try #require(before.status == 0, "Wegwerf-Domain lesen: \(before.output)")
        try FileManager.default.createDirectory(at: savedState, withIntermediateDirectories: true)
        let stateFile = savedState.appendingPathComponent("window.data")
        let stateBytes = Data([0, 42, 255, 10])
        try stateBytes.write(to: stateFile)

        let result = try runTestProcess("/bin/bash", arguments: [fixture.runner.path, "search"],
                                        environment: fixture.environment)
        let started = FileManager.default.fileExists(atPath: fixture.probe.path)
        #expect(result.status == (probe.shouldBlock ? 2 : 0),
                "Fall \(probe.rawValue), gestartet=\(started), Runner-Ausgabe: \(result.output)")
        #expect(result.output.contains("Eine andere Fastra-App läuft") == probe.shouldBlock,
                "Fall \(probe.rawValue), Runner-Ausgabe: \(result.output)")
        #expect(started == !probe.shouldBlock,
                "Fall \(probe.rawValue), Ersatzstart=\(started), Runner-Ausgabe: \(result.output)")
        #expect(!result.output.contains("Aufräumfehler"), "Runner-Ausgabe: \(result.output)")
        if !probe.shouldBlock {
            #expect(result.output.contains("SELFTEST-RESULT v=1 test=search status=PASS"),
                    "Normaler Ersatzrunner nicht vollständig: \(result.output)")
        }
        if let identity, probe != .exited {
            #expect(sleeper.isRunning && ProcessGroupOperations.live.startToken(identity.pid) == identity.startToken,
                    "Runner hat eigenen Fremdprozess beendet")
        }
        let after = try runTestProcess("/usr/bin/defaults", arguments: ["export", domain, "-"], timeout: 10)
        #expect(after.status == 0 && after.output == before.output, "Wegwerf-Domain wurde verändert")
        #expect(try FileManager.default.contentsOfDirectory(atPath: savedState.path) == ["window.data"])
        #expect(try Data(contentsOf: stateFile) == stateBytes, "Wegwerf-Saved-State wurde verändert")
        if let identity, probe != .exited {
            stopTestFixtureProcess(identity.pid, marker: binary.path)
            try #require(!sleeper.isRunning, "Eigener Sleeper ließ sich nicht beenden")
            sleeper.waitUntilExit()
            #expect(ProcessGroupOperations.live.startToken(identity.pid) == nil, "Eigener Sleeper blieb nach Reap vorhanden")
        }
    }

    @Test("Eine Fixture ohne Umlenkung wird abgewiesen, bevor irgendetwas startet")
    func fixtureWithoutOverrideIsRejected() throws {
        let fixture = try makeFixture()
        defer { try? FileManager.default.removeItem(at: fixture.root) }

        let result = try runTestProcess(
            "/bin/bash", arguments: [fixture.runner.path, "search"],
            environment: fixture.environment
        )
        #expect(result.status == 2, "Runner-Ausgabe: \(result.output)")
        #expect(result.output.contains("ohne Umlenkung der echten Einstellungen"),
                "Runner-Ausgabe: \(result.output)")
        // Die Abweisung kommt vor Sandbox, Sperre und Snapshot — es gibt
        // nichts aufzuräumen, also auch keinen Aufräumfehler.
        #expect(!result.output.contains("Aufräumen"), "Runner-Ausgabe: \(result.output)")
        #expect(!FileManager.default.fileExists(atPath: fixture.probe.path),
                "Ersatz-Binary lief trotz Abweisung")
        // Auch nur eine der beiden Umlenkungen genügt nicht.
        var half = fixture.environment
        half["FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN"] = throwawayProductDefaultsDomain()
        let halfResult = try runTestProcess(
            "/bin/bash", arguments: [fixture.runner.path, "search"], environment: half
        )
        #expect(halfResult.status == 2, "Runner-Ausgabe: \(halfResult.output)")
        #expect(!FileManager.default.fileExists(atPath: fixture.probe.path))
    }

    enum ProtectedAppPath: String, CaseIterable {
        case bundle, executable, executableLink, bundledExecutableLink
    }

    @Test("Eine App unter Programme verhindert Unit-Test-Umlenkung vor dem Start",
          arguments: ProtectedAppPath.allCases)
    func installedAppRejectsFixtureOverrides(_ path: ProtectedAppPath) throws {
        var fixture = try makeFixture()
        defer { try? FileManager.default.removeItem(at: fixture.root) }
        fixture.environment["FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN"] = throwawayProductDefaultsDomain()
        fixture.environment["FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR"] =
            throwawayProductSavedStateDirectory(in: fixture.sandboxParent).path
        // /Applications ist als Verzeichnis durchsuchbar und kann nie als
        // App-Binary gestartet werden. Das hält auch Gegenläufe ohne Schutz sicher.
        let applications = URL(fileURLWithPath: "/Applications", isDirectory: true)
        switch path {
        case .bundle:
            let unusedBundle = applications.appendingPathComponent("Fastra-Fixture-\(UUID().uuidString).app")
            try #require(!FileManager.default.fileExists(atPath: unusedBundle.path))
            fixture.environment["FASTRA_SELFTEST_APP_BUNDLE"] = unusedBundle.path
        case .executable:
            fixture.environment["FASTRA_SELFTEST_APP_BIN"] = applications.path + "/."
        case .executableLink:
            let link = fixture.root.appendingPathComponent("executable-link")
            try FileManager.default.createSymbolicLink(at: link, withDestinationURL: applications)
            fixture.environment["FASTRA_SELFTEST_APP_BIN"] = link.path
        case .bundledExecutableLink:
            let bundle = fixture.root.appendingPathComponent("Linked.app")
            let link = bundle.appendingPathComponent("Contents/MacOS/Fastra")
            try FileManager.default.createDirectory(at: link.deletingLastPathComponent(), withIntermediateDirectories: true)
            try FileManager.default.createSymbolicLink(at: link, withDestinationURL: applications)
            fixture.environment["FASTRA_SELFTEST_APP_BUNDLE"] = bundle.path
        }

        let result = try runTestProcess(
            "/bin/bash", arguments: [fixture.runner.path, "search"], environment: fixture.environment
        )
        #expect(result.status == 2, "Runner-Ausgabe: \(result.output)")
        #expect(result.output.contains("Unit-Test-Umlenkung für installierte Apps unzulässig"))
        #expect(!FileManager.default.fileExists(atPath: fixture.probe.path))
        #expect(try FileManager.default.contentsOfDirectory(atPath: fixture.sandboxParent.path).isEmpty)
    }

    @Test("Unsichere Umlenkziele werden abgewiesen")
    func unsafeOverrideTargetsAreRejected() throws {
        let fixture = try makeFixture()
        defer { try? FileManager.default.removeItem(at: fixture.root) }
        let savedState = throwawayProductSavedStateDirectory(in: fixture.sandboxParent)

        // Die echte Domain und eine Test-Domain ohne UUID sind beide unsicher.
        for domain in ["de.dm0.fastra", "FastraTests.RunnerFixture.ohne-uuid"] {
            var environment = fixture.environment
            environment["FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN"] = domain
            environment["FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR"] = savedState.path
            let result = try runTestProcess(
                "/bin/bash", arguments: [fixture.runner.path, "search"], environment: environment
            )
            #expect(result.status == 2, "Domain \(domain): \(result.output)")
            #expect(result.output.contains("Unsichere Einstellungs-Domain"),
                    "Domain \(domain): \(result.output)")
        }
        // Ein Saved-State-Ordner außerhalb des Sandbox-Elternordners ebenso.
        var environment = fixture.environment
        environment["FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN"] = throwawayProductDefaultsDomain()
        environment["FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR"] =
            fixture.root.appendingPathComponent("elsewhere.savedState").path
        let outside = try runTestProcess(
            "/bin/bash", arguments: [fixture.runner.path, "search"], environment: environment
        )
        #expect(outside.status == 2, "Runner-Ausgabe: \(outside.output)")
        #expect(outside.output.contains("Unsicherer Saved-State-Ordner"),
                "Runner-Ausgabe: \(outside.output)")
        #expect(!FileManager.default.fileExists(atPath: fixture.probe.path))
    }

    @Test("Umgelenkte Einstellungen und Saved State werden gesichert und wiederhergestellt")
    func serialRunnerIntegrationRestoresProductState() throws {
        var fixture = try makeFixture()
        let domain = throwawayProductDefaultsDomain()
        let savedState = throwawayProductSavedStateDirectory(in: fixture.sandboxParent)
        defer {
            try? FileManager.default.removeItem(at: fixture.root)
            _ = try? runTestProcess("/usr/bin/defaults", arguments: ["delete", domain], timeout: 10)
        }
        _ = testSuiteDefaults(named: domain)
        // Ausgangszustand: ein Schlüssel in der Wegwerf-Domain, eine Datei im
        // Wegwerf-Saved-State.
        let seed = try runTestProcess(
            "/usr/bin/defaults", arguments: ["write", domain, "kept", "-int", "1"], timeout: 10
        )
        try #require(seed.status == 0, "defaults write: \(seed.output)")
        try FileManager.default.createDirectory(at: savedState, withIntermediateDirectories: true)
        try "original".write(to: savedState.appendingPathComponent("window.data"),
                             atomically: true, encoding: .utf8)
        let realHome = try #require(ProcessInfo.processInfo.environment["HOME"])
        fixture.environment["FASTRA_SELFTEST_PRODUCT_DEFAULTS_DOMAIN"] = domain
        fixture.environment["FASTRA_SELFTEST_PRODUCT_SAVED_STATE_DIR"] = savedState.path
        fixture.environment["FASTRA_TEST_MUTATE_PRODUCT_STATE"] = "1"
        fixture.environment["FASTRA_TEST_REAL_HOME"] = realHome

        let result = try runTestProcess(
            "/bin/bash", arguments: [fixture.runner.path, "search"],
            environment: fixture.environment
        )
        #expect(result.status == 0, "Runner-Ausgabe: \(result.output)")
        #expect(!result.output.contains("Aufräumfehler"), "Runner-Ausgabe: \(result.output)")
        #expect(FileManager.default.fileExists(atPath: fixture.probe.path), "Ersatz-Binary lief nicht")
        let restored = try runTestProcess("/usr/bin/defaults", arguments: ["export", domain, "-"], timeout: 10)
        try #require(restored.status == 0, "defaults export: \(restored.output)")
        let values = try PropertyListSerialization.propertyList(
            from: Data(restored.output.utf8), options: [], format: nil
        )
        #expect(values as? [String: Int] == ["kept": 1])
        let entries = try FileManager.default.contentsOfDirectory(atPath: savedState.path).sorted()
        #expect(entries == ["window.data"], "Saved State: \(entries)")
        #expect(try Data(contentsOf: savedState.appendingPathComponent("window.data")) == Data("original".utf8))
    }
}
