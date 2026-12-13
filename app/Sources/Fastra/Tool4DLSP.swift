// Tool4DLSP.swift
//
// Schlanker LSP-Client für ein vom Nutzer installiertes tool4d. Fastra
// bündelt, lädt und installiert tool4d nie. Die ungewöhnliche TCP-Richtung
// ist praktisch mit tool4d 21.1 geprüft: Fastra lauscht lokal, tool4d
// verbindet sich als TCP-Client; auf Protokollebene bleibt Fastra der
// JSON-RPC-/LSP-Client und tool4d der Server.

import Foundation
import Network
import Darwin

/// JSON-RPC-Header mit `Content-Length`, wie ihn LSP über einen Byte-Stream
/// verwendet. Der Decoder ist absichtlich unabhängig vom Netzwerk, damit
/// zerstückelte TCP-Pakete und mehrere Nachrichten pro Paket testbar bleiben.
enum Tool4DJSONRPCFraming {
    static let maximumBodyLength = 12 * 1024 * 1024

    static func frame(_ object: [String: Any]) throws -> Data {
        let body = try JSONSerialization.data(withJSONObject: object)
        var framed = Data("Content-Length: \(body.count)\r\n\r\n".utf8)
        framed.append(body)
        return framed
    }

    enum FramingError: LocalizedError, Equatable {
        case missingContentLength
        case invalidContentLength
        case bodyTooLarge

        var errorDescription: String? {
            switch self {
            case .missingContentLength:
                return L10n.string("Der Language-Server sendete einen JSON-RPC-Header ohne Content-Length.")
            case .invalidContentLength:
                return L10n.string("Der Language-Server sendete eine ungültige JSON-RPC-Nachrichtenlänge.")
            case .bodyTooLarge:
                return L10n.string("Der Language-Server sendete eine unerwartet große Diagnose-Nachricht.")
            }
        }
    }

    struct Decoder {
        private static let headerEnd = Data([13, 10, 13, 10])
        private var buffer = Data()

        mutating func append(_ data: Data) throws -> [Data] {
            buffer.append(data)
            var messages: [Data] = []
            while let headerRange = buffer.range(of: Self.headerEnd) {
                let headerData = buffer.prefix(upTo: headerRange.lowerBound)
                guard let header = String(data: headerData, encoding: .utf8) else {
                    throw FramingError.invalidContentLength
                }
                var length: Int?
                for line in header.split(separator: "\n", omittingEmptySubsequences: false) {
                    let parts = line.split(separator: ":", maxSplits: 1,
                                           omittingEmptySubsequences: false)
                    guard parts.count == 2,
                          parts[0].trimmingCharacters(in: .whitespacesAndNewlines)
                            .lowercased() == "content-length" else { continue }
                    length = Int(parts[1].trimmingCharacters(in: .whitespacesAndNewlines))
                }
                guard let length else { throw FramingError.missingContentLength }
                guard length >= 0 else { throw FramingError.invalidContentLength }
                guard length <= Tool4DJSONRPCFraming.maximumBodyLength else {
                    throw FramingError.bodyTooLarge
                }

                let bodyStart = headerRange.upperBound
                guard buffer.count - bodyStart >= length else { break }
                let bodyEnd = bodyStart + length
                messages.append(buffer.subdata(in: bodyStart..<bodyEnd))
                buffer.removeSubrange(0..<bodyEnd)
            }
            return messages
        }
    }
}

/// Eine LSP-Diagnose, in Fastras 1-basiertem Zeilen-/Spaltenformat. Die
/// Umrechnung passiert zentral, damit der UI-Sprung nicht versehentlich die
/// 0-basierten LSP-Werte verwendet.
struct Tool4DDiagnostic: Equatable, Sendable {
    let line: Int
    let column: Int
    let message: String
    let severity: Int?

    static func parseAll(_ raw: Any) -> [Tool4DDiagnostic] {
        guard let values = raw as? [[String: Any]] else { return [] }
        return values.compactMap { value in
            let range = value["range"] as? [String: Any]
            let start = range?["start"] as? [String: Any]
            let line = (start?["line"] as? Int ?? 0) + 1
            let column = (start?["character"] as? Int ?? 0) + 1
            let message = value["message"] as? String
                ?? L10n.string("tool4d hat eine Diagnose ohne Meldung geliefert.")
            return Tool4DDiagnostic(line: max(1, line), column: max(1, column),
                                   message: message, severity: value["severity"] as? Int)
        }
    }
}

struct Tool4DWorkspaceReport: Sendable {
    let url: URL
    let diagnostics: [Tool4DDiagnostic]
}

/// Trennt die Prozesssteuerung vom Protokoll. Der echte Prozess ist klein,
/// die Tests ersetzen ihn durch einen Mock, der sich wie tool4d beim lokalen
/// Listener verbindet. So prüfen die Tests den realen TCP-/LSP-Lebenszyklus
/// ohne eine Installation oder eine produktive 4D-Datei zu benötigen.
protocol Tool4DLSPProcess: AnyObject {
    func launch(executable: URL, port: UInt16,
                terminated: @escaping (Int32) -> Void) throws
    func stop()
}

final class Tool4DNativeProcess: Tool4DLSPProcess {
    typealias ForceStopScheduler = (DispatchWorkItem) -> Void

    private let lock = NSLock()
    private var process: Process?
    private var forceStopWorkItem: DispatchWorkItem?
    private let scheduleForceStop: ForceStopScheduler

    init(scheduleForceStop: @escaping ForceStopScheduler = {
        DispatchQueue.global(qos: .utility).asyncAfter(deadline: .now() + 0.5,
                                                        execute: $0)
    }) {
        self.scheduleForceStop = scheduleForceStop
    }

    /// Der Test stoppt den realen Kindprozess gezielt, bevor `stop()` den
    /// SIGKILL-Fallback auslöst. Produktcode braucht diese Diagnose nicht.
    var processIdentifier: pid_t? {
        lock.withLock {
            guard let process, process.isRunning else { return nil }
            return process.processIdentifier
        }
    }

    /// tool4d startet den LSP ausschließlich über den lokalen Port. Die
    /// Projektbindung geschieht erst im LSP-`initialize` durch Workspace- und
    /// Dokument-URI; zusätzliche Startparameter könnten ein Projekt öffnen.
    static func arguments(forPort port: UInt16) -> [String] {
        ["--lsp=\(port)"]
    }

    func launch(executable: URL, port: UInt16,
                terminated: @escaping (Int32) -> Void) throws {
        let process = Process()
        process.executableURL = executable
        process.arguments = Self.arguments(forPort: port)
        // Der LSP läuft über TCP, nicht über stdout. Beide Streams gehen in
        // den Null-Sink, damit ein gesprächiger Server nie am ungelegenen
        // Pipe-Puffer hängen bleibt. Der Exit-Status bleibt als verständliche
        // Fehlermeldung für den Nutzer erhalten.
        process.standardOutput = FileHandle.nullDevice
        process.standardError = FileHandle.nullDevice
        process.terminationHandler = { [weak self] process in
            if let self {
                self.lock.withLock {
                    if self.process === process {
                        self.forceStopWorkItem?.cancel()
                        self.forceStopWorkItem = nil
                        self.process = nil
                    }
                }
            }
            terminated(process.terminationStatus)
        }
        lock.withLock { self.process = process }
        do {
            try process.run()
        } catch {
            lock.withLock {
                if self.process === process { self.process = nil }
            }
            throw error
        }
    }

    func stop() {
        // `terminate()` ist kooperativ. Sollte tool4d beim Herunterfahren
        // hängen, beendet SIGKILL den Kindprozess nach einer kurzen Gnaden-
        // frist; Foundation ruft danach den Termination-Handler zum Reapen.
        let stopping = lock.withLock { () -> (Process, DispatchWorkItem)? in
            guard let process, process.isRunning, forceStopWorkItem == nil else { return nil }
            let processID = process.processIdentifier
            // Der Zwangsabbruch bleibt auch nach Freigabe der Prüfung eingeplant.
            let forceStop = DispatchWorkItem { [weak process] in
                self.lock.withLock {
                    guard let process, self.process === process else { return }
                    // isRunning kann schon nach TERM false sein, während das Kind noch läuft.
                    kill(processID, SIGKILL)
                }
            }
            forceStopWorkItem = forceStop
            return (process, forceStop)
        }
        guard let (process, forceStop) = stopping else { return }
        process.terminate()
        scheduleForceStop(forceStop)
    }
}

/// Sucht die zu einem geöffneten Fastra-Projekt gehörende `.4DProject`-Datei
/// ohne Rekursion. Die exportierte 4D-Struktur hat sie direkt im `Project`-
/// Ordner; der enge Scan verhindert, dass ein großer Projektbaum beim Klick
/// auf „Dokument prüfen“ synchron durchlaufen wird.
enum Tool4DProjectLocator {
    static func projectFile(in workspaceRoot: URL,
                            fileManager: FileManager = .default) -> URL? {
        let root = workspaceRoot.canonicalFileURL
        let candidates = [root.appendingPathComponent("Project", isDirectory: true), root]
        for directory in candidates {
            guard let files = try? fileManager.contentsOfDirectory(
                at: directory, includingPropertiesForKeys: [.isRegularFileKey],
                options: [.skipsHiddenFiles, .skipsPackageDescendants]
            ) else { continue }
            if let project = files.sorted(by: {
                $0.lastPathComponent.localizedStandardCompare($1.lastPathComponent)
                    == .orderedAscending
            }).first(where: { $0.pathExtension.lowercased() == "4dproject" }) {
                return project
            }
        }
        return nil
    }
}

/// Ein einzelner, abbrechbarer tool4d-LSP-Lauf. Der Objekt-Lebenszyklus ist
/// absichtlich kurz: nach `didClose` folgen `shutdown`/`exit`, dann werden
/// Socket, Listener und Kindprozess beendet. So kann kein Hintergrundserver
/// bei Projektwechsel, erneutem Prüfen oder App-Ende zurückbleiben.
final class Tool4DLSPValidation {
    enum ValidationError: LocalizedError, Equatable {
        case listenerUnavailable
        case connectionTimeout
        case diagnosticsTimeout
        case formattingTimeout
        case noDiagnosticResult
        case noWorkspaceResult
        case workspaceLimit
        case noFormattingResult
        case processExited(Int32)
        case protocolError(String)
        case cancelled

        var errorDescription: String? {
            switch self {
            case .listenerUnavailable:
                return L10n.string("Der lokale Diagnosekanal für tool4d konnte nicht geöffnet werden.")
            case .connectionTimeout:
                return L10n.string("tool4d hat die Verbindung und Initialisierung nicht rechtzeitig abgeschlossen.")
            case .diagnosticsTimeout:
                return L10n.string("tool4d hat innerhalb der Wartezeit keine Diagnosen geliefert.")
            case .formattingTimeout:
                return L10n.string("tool4d hat innerhalb der Wartezeit keine Formatierung geliefert.")
            case .noDiagnosticResult:
                return L10n.string("tool4d konnte für dieses Dokument kein Diagnoseergebnis liefern. Prüfe, ob die Methode zum geöffneten 4D-Projekt gehört.")
            case .noWorkspaceResult:
                return L10n.string("tool4d lieferte keinen vollständigen Projektbericht. Prüfe, ob der gewählte Ordner ein gespeichertes 4D-Projekt enthält.")
            case .workspaceLimit:
                return L10n.string("Der Projektbericht überschreitet die Grenze von 2.000 Dateien oder 200 Befunden.")
            case .noFormattingResult:
                return L10n.string("tool4d lieferte keinen vollständigen Formatierungsvorschlag für diese Methode.")
            case .processExited:
                return L10n.string("tool4d wurde beendet, bevor die Dokumentprüfung abgeschlossen war.")
            case .protocolError(let detail):
                return L10n.format("tool4d sendete eine unverständliche LSP-Antwort: %@", detail)
            case .cancelled:
                return L10n.string("Die tool4d-Prüfung wurde abgebrochen.")
            }
        }
    }

    typealias Completion = (Result<[Tool4DDiagnostic], ValidationError>) -> Void

    private enum Query: Equatable { case diagnostics, projectDiagnostics, formatting }
    private enum Output {
        case diagnostics([Tool4DDiagnostic])
        case workspace([Tool4DWorkspaceReport])
        case formatting(String)
    }
    private typealias QueryResult = Result<Output, ValidationError>

    private let queue = DispatchQueue(label: "io.github.fastra.tool4d-lsp")
    private let callbackQueue: DispatchQueue
    private let process: Tool4DLSPProcess
    private var listener: NWListener?
    private var connection: NWConnection?
    private var decoder = Tool4DJSONRPCFraming.Decoder()
    private var nextRequestID = 1
    private var pendingRequests: [Int: ([String: Any]) -> Void] = [:]
    private var completion: ((QueryResult) -> Void)?
    private var query: Query = .diagnostics
    private var documentURI = ""
    private var workspaceURI = ""
    private var workspaceName = ""
    /// Fachliches Ergebnis und Netzwerk-Aufräumen sind getrennte Zustände:
    /// Während `isFinishing` darf noch die Shutdown-Antwort eintreffen.
    private var isFinishing = false
    private var completionDelivered = false
    private var finalResult: QueryResult?
    private var diagnosticsTimer: DispatchWorkItem?
    private var connectionTimer: DispatchWorkItem?
    private var shutdownTimer: DispatchWorkItem?
    /// `cancel()` kommt unmittelbar vor dem Ersetzen der Besitzerreferenz.
    /// Während des asynchronen LSP-Shutdowns hält sich der alte Lauf daher
    /// selbst; `completeCleanup()` löst die Referenz nach `stop()` wieder.
    private var cancellationRetainer: Tool4DLSPValidation?

    init(process: Tool4DLSPProcess = Tool4DNativeProcess(),
         callbackQueue: DispatchQueue = .main) {
        self.process = process
        self.callbackQueue = callbackQueue
    }

    func start(executable: URL, workspaceRoot: URL, documentURL: URL,
               text: String, timeout: TimeInterval = 8,
               completion: @escaping Completion) {
        run(.diagnostics, executable: executable, workspaceRoot: workspaceRoot,
            documentURL: documentURL, text: text, timeout: timeout) { result in
            completion(result.flatMap {
                guard case .diagnostics(let values) = $0 else { return .failure(.noDiagnosticResult) }
                return .success(values)
            })
        }
    }

    func projectDiagnostics(executable: URL, workspaceRoot: URL, documentURL: URL, text: String,
                            completion: @escaping (Result<[Tool4DWorkspaceReport], ValidationError>) -> Void) {
        run(.projectDiagnostics, executable: executable, workspaceRoot: workspaceRoot,
            documentURL: documentURL, text: text, timeout: 15) { result in
            completion(result.flatMap {
                guard case .workspace(let reports) = $0 else { return .failure(.noWorkspaceResult) }
                return .success(reports)
            })
        }
    }

    func format(executable: URL, workspaceRoot: URL, documentURL: URL, text: String,
                completion: @escaping (Result<String, ValidationError>) -> Void) {
        run(.formatting, executable: executable, workspaceRoot: workspaceRoot,
            documentURL: documentURL, text: text, timeout: 8) { result in
            completion(result.flatMap {
                guard case .formatting(let proposal) = $0 else { return .failure(.noFormattingResult) }
                return .success(proposal)
            })
        }
    }

    private func run(_ query: Query, executable: URL, workspaceRoot: URL, documentURL: URL,
                     text: String, timeout: TimeInterval, completion: @escaping (QueryResult) -> Void) {
        queue.async { [weak self] in
            guard let self else { return }
            self.query = query
            self.completion = completion
            // macOS stellt `/tmp` als Alias für `/private/tmp` bereit. tool4d
            // ordnet Methoden strikt per URI dem Workspace zu; beide Seiten
            // müssen deshalb dieselbe kanonische Datei-URI sehen, sonst kann
            // ein vorhandenes Dokument fälschlich `result: null` erhalten.
            self.documentURI = Self.canonicalDocumentURI(for: documentURL)
            let root = workspaceRoot.canonicalFileURL
            self.workspaceURI = root.absoluteURL.absoluteString
            self.workspaceName = root.lastPathComponent
            self.openListener(executable: executable,
                              text: text, timeout: timeout)
        }
    }

    /// Zentraler, reiner URI-Pfad für die Alias-Regressionsprüfung. Der
    /// Workspace wird bereits kanonisiert; das Dokument braucht dieselbe
    /// Behandlung, weil es auch über `/tmp` oder einen Symlink geöffnet sein
    /// kann.
    static func canonicalDocumentURI(for documentURL: URL) -> String {
        documentURL.canonicalFileURL.absoluteURL.absoluteString
    }

    func cancel() {
        // Der Besitzer ersetzt einen Lauf unmittelbar durch den nächsten.
        // Die Queue muss den alten Lauf deshalb bis zu seinem Aufräumen halten.
        queue.async {
            // Nach zugestellter Completion gibt es kein Aufräumen mehr, das
            // den Selbsthalter wieder lösen würde: Ihn jetzt noch zu setzen,
            // hielte Objekt und LSP-Zustand für immer im Speicher.
            guard !self.completionDelivered else { return }
            self.cancellationRetainer = self
            self.finish(.failure(.cancelled))
        }
    }

    private func openListener(executable: URL, text: String,
                              timeout: TimeInterval) {
        do {
            let parameters = NWParameters.tcp
            // Der Listener ist niemals im LAN sichtbar: tool4d und Fastra
            // sprechen ausschließlich über die IPv4-Loopback-Adresse.
            parameters.requiredLocalEndpoint = .hostPort(
                host: .ipv4(IPv4Address.loopback), port: .any
            )
            let listener = try NWListener(using: parameters)
            self.listener = listener
            listener.stateUpdateHandler = { [weak self] state in
                self?.queue.async {
                    guard let self, !self.completionDelivered else { return }
                    switch state {
                    case .ready:
                        guard let port = listener.port else {
                            self.finish(.failure(.listenerUnavailable))
                            return
                        }
                        do {
                            try self.process.launch(executable: executable, port: port.rawValue) {
                                [weak self] status in
                                self?.queue.async {
                                    guard let self, !self.completionDelivered else { return }
                                    if self.isFinishing {
                                        self.completeCleanup()
                                    } else {
                                        self.finish(.failure(.processExited(status)))
                                    }
                                }
                            }
                            let timer = DispatchWorkItem { [weak self] in
                                self?.finish(.failure(.connectionTimeout))
                            }
                            self.connectionTimer = timer
                            self.queue.asyncAfter(deadline: .now() + timeout, execute: timer)
                        } catch {
                            self.finish(.failure(.processExited(-1)))
                        }
                    case .failed:
                        self.finish(.failure(.listenerUnavailable))
                    default:
                        break
                    }
                }
            }
            listener.newConnectionHandler = { [weak self] connection in
                self?.queue.async { self?.accept(connection, text: text, timeout: timeout) }
            }
            listener.start(queue: queue)
        } catch {
            finish(.failure(.listenerUnavailable))
        }
    }

    private func accept(_ connection: NWConnection, text: String, timeout: TimeInterval) {
        guard self.connection == nil, !isFinishing, !completionDelivered else {
            connection.cancel()
            return
        }
        // Ein offener Socket genügt nicht: Die Verbindungsfrist schützt auch
        // die TCP-Bereitschaft und die noch ausstehende initialize-Antwort.
        self.connection = connection
        // tool4d verbindet sich ein; weitere eingehende Verbindungen braucht
        // dieser kurze Einzel-Dokument-Lauf nicht mehr.
        listener?.cancel()
        connection.stateUpdateHandler = { [weak self] state in
            self?.queue.async {
                guard let self, !self.isFinishing, !self.completionDelivered else { return }
                switch state {
                case .ready:
                    self.receiveNext()
                    self.initialize(text: text, timeout: timeout)
                case .failed:
                    self.finish(.failure(.connectionTimeout))
                default:
                    break
                }
            }
        }
        connection.start(queue: queue)
    }

    private func initialize(text: String, timeout: TimeInterval) {
        sendRequest(method: "initialize", params: [
            "processId": ProcessInfo.processInfo.processIdentifier,
            // `workspaceRoot` ist Fastras geöffneter Ordner oberhalb von
            // `Project/`. Das entspricht der Workspace-URI des offiziellen
            // 4D-Clients; die konkrete Methode bleibt über ihre Datei-URI
            // darunter eindeutig zugeordnet.
            "rootUri": workspaceURI,
            "workspaceFolders": [["uri": workspaceURI, "name": workspaceName]],
            "capabilities": ["workspace": ["diagnostics": ["refreshSupport": false]], "textDocument": [
                "publishDiagnostics": ["relatedInformation": true],
                // tool4d 21.1 meldet einen Pull-Diagnoseanbieter. Dieses
                // Capability-Feld teilt dem Server mit, dass Fastra den
                // standardisierten `textDocument/diagnostic`-Abruf versteht.
                "diagnostic": ["dynamicRegistration": false],
            ]],
            // Der offizielle 4D-Editor aktiviert für den Server ebenfalls
            // Abhängigkeiten. So bleiben Diagnosen zwischen Methoden eines
            // Projekts vollständig, ohne eigene Projektanalyse in Fastra.
            "initializationOptions": [
                "diagnostics": ["enable": query != .formatting, "scope": query == .projectDiagnostics ? "Workspace" : "Document"],
                "dependencies": ["enable": query == .diagnostics],
            ],
        ]) { [weak self] response in
            guard let self, !self.isFinishing, !self.completionDelivered else { return }
            guard response["error"] == nil else {
                self.finish(.failure(.protocolError("initialize")))
                return
            }
            if self.query == .formatting {
                let result = response["result"] as? [String: Any]
                let capabilities = result?["capabilities"] as? [String: Any]
                guard capabilities?["documentFormattingProvider"] as? Bool == true else {
                    self.finish(.failure(.noFormattingResult))
                    return
                }
            }
            if self.query == .projectDiagnostics {
                let result = response["result"] as? [String: Any]
                let capabilities = result?["capabilities"] as? [String: Any]
                let provider = capabilities?["diagnosticProvider"] as? [String: Any]
                guard provider?["workspaceDiagnostics"] as? Bool == true else {
                    self.finish(.failure(.noWorkspaceResult))
                    return
                }
            }
            self.connectionTimer?.cancel()
            self.connectionTimer = nil
            self.sendNotification(method: "initialized", params: [:])
            self.sendNotification(method: "textDocument/didOpen", params: [
                "textDocument": ["uri": self.documentURI, "languageId": "4d", "version": 1,
                                 "text": text],
            ])
            // `didChange` gehört zum normalen Dokument-Lebenszyklus. Wir
            // senden den sichtbaren Text mit einer höheren Version, damit
            // tool4d bei bereits geöffneten Methoden sicher den aktuellen
            // ungespeicherten Editorstand diagnostiziert.
            self.sendNotification(method: "textDocument/didChange", params: [
                "textDocument": ["uri": self.documentURI, "version": 2],
                "contentChanges": [["text": text]],
            ])
            let timer = DispatchWorkItem { [weak self] in
                guard let self else { return }
                self.finish(.failure(self.query == .formatting ? .formattingTimeout : .diagnosticsTimeout))
            }
            self.diagnosticsTimer = timer
            self.queue.asyncAfter(deadline: .now() + timeout, execute: timer)
            switch self.query {
            case .diagnostics: self.requestDocumentDiagnostics()
            case .projectDiagnostics: self.requestProjectDiagnostics()
            case .formatting: self.requestFormatting(text: text)
            }
        }
    }

    private func requestProjectDiagnostics() {
        sendRequest(method: "workspace/diagnostic", params: ["previousResultIds": [String]()]) { [weak self] response in
            guard let self else { return }
            if let error = response["error"] as? [String: Any] {
                self.finish(.failure(.protocolError(error["message"] as? String ?? "workspace/diagnostic")))
                return
            }
            guard let report = response["result"] as? [String: Any],
                  let items = report["items"] as? [[String: Any]] else {
                self.finish(.failure(.noWorkspaceResult))
                return
            }
            guard items.count <= 2_000 else {
                self.finish(.failure(.workspaceLimit))
                return
            }
            var count = 0
            var reports: [Tool4DWorkspaceReport] = []
            for item in items {
                guard item["kind"] as? String == "full",
                      let uri = item["uri"] as? String, let url = URL(string: uri), url.isFileURL,
                      let findings = item["items"] as? [[String: Any]] else {
                    self.finish(.failure(.noWorkspaceResult))
                    return
                }
                count += findings.count
                guard count <= 200 else {
                    self.finish(.failure(.workspaceLimit))
                    return
                }
                guard findings.allSatisfy({ entry in
                          let range = entry["range"] as? [String: Any]
                          let start = range?["start"] as? [String: Any]
                          guard let line = start?["line"] as? Int, (0..<Int(Int32.max)).contains(line),
                                let column = start?["character"] as? Int, (0..<Int(Int32.max)).contains(column),
                                let message = entry["message"] as? String, message.utf8.count <= 8192 else { return false }
                          return true
                      }) else {
                    self.finish(.failure(.noWorkspaceResult))
                    return
                }
                reports.append(Tool4DWorkspaceReport(url: url, diagnostics: Tool4DDiagnostic.parseAll(findings)))
            }
            self.finish(.success(.workspace(reports)))
        }
    }

    private func requestFormatting(text: String) {
        sendRequest(method: "textDocument/formatting", params: [
            "textDocument": ["uri": documentURI],
            "options": ["tabSize": 4, "insertSpaces": false],
        ]) { [weak self] response in
            guard let self else { return }
            if let error = response["error"] as? [String: Any] {
                self.finish(.failure(.protocolError(error["message"] as? String ?? "textDocument/formatting")))
                return
            }
            guard let edits = response["result"] as? [[String: Any]] else {
                self.finish(.failure(.noFormattingResult))
                return
            }
            if edits.isEmpty { self.finish(.success(.formatting(text))); return }
            guard edits.count == 1, let edit = edits.first,
                  let range = edit["range"] as? [String: [String: Int]],
                  let start = range["start"], let end = range["end"],
                  start["line"] == 0, start["character"] == 0,
                  let line = end["line"], let column = end["character"],
                  let lines = try? FileDiffLineMap(text).lines, let last = lines.last,
                  (line == lines.count && column == 0)
                    || (line == lines.count - 1 && column == last.contentRange.length),
                  let proposed = edit["newText"] as? String, proposed.utf8.count <= 1024 * 1024 else {
                self.finish(.failure(.noFormattingResult))
                return
            }
            self.finish(.success(.formatting(proposed)))
        }
    }

    private func requestDocumentDiagnostics() {
        // tool4d 21.1 liefert Diagnosen per Pull-Protokoll. Ältere Server
        // dürfen weiterhin `publishDiagnostics` senden; diesen Fallback
        // verarbeitet `handleMessage` unten unverändert.
        sendRequest(method: "textDocument/diagnostic", params: [
            "textDocument": ["uri": documentURI],
            "previousResultId": NSNull(),
        ]) { [weak self] response in
            guard let self else { return }
            if let error = response["error"] as? [String: Any] {
                let detail = error["message"] as? String ?? "textDocument/diagnostic"
                self.finish(.failure(.protocolError(detail)))
                return
            }
            guard let result = response["result"] else {
                self.finish(.failure(.protocolError("textDocument/diagnostic")))
                return
            }
            // Ein JSON-`null` ist keine Diagnose ohne Fehler, sondern die
            // Aussage des Servers, dass er dieses Dokument keinem 4D-Projekt
            // zuordnen konnte. Fastra darf daraus keinen grünen Check machen.
            guard !(result is NSNull) else {
                self.finish(.failure(.noDiagnosticResult))
                return
            }
            guard let report = result as? [String: Any], report["items"] != nil else {
                self.finish(.failure(.protocolError("textDocument/diagnostic")))
                return
            }
            self.diagnosticsTimer?.cancel()
            self.diagnosticsTimer = nil
            self.finish(.success(.diagnostics(Tool4DDiagnostic.parseAll(report["items"] as Any))))
        }
    }

    private func receiveNext() {
        connection?.receive(minimumIncompleteLength: 1, maximumLength: 64 * 1024) {
            [weak self] data, _, complete, error in
            guard let self else { return }
            self.queue.async {
                guard !self.completionDelivered else { return }
                do {
                    if let data {
                        for body in try self.decoder.append(data) {
                            try self.handleMessage(body)
                        }
                    }
                } catch {
                    self.finish(.failure(.protocolError(error.localizedDescription)))
                    return
                }
                if error != nil || complete {
                    if self.isFinishing {
                        self.completeCleanup()
                    } else {
                        self.finish(.failure(.connectionTimeout))
                    }
                } else {
                    self.receiveNext()
                }
            }
        }
    }

    private func handleMessage(_ data: Data) throws {
        guard let object = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw ValidationError.protocolError("JSON")
        }
        if let id = object["id"] as? Int, let handler = pendingRequests.removeValue(forKey: id) {
            handler(object)
            return
        }
        guard query == .diagnostics,
              object["method"] as? String == "textDocument/publishDiagnostics",
              let params = object["params"] as? [String: Any],
              params["uri"] as? String == documentURI else { return }
        diagnosticsTimer?.cancel()
        diagnosticsTimer = nil
        finish(.success(.diagnostics(Tool4DDiagnostic.parseAll(params["diagnostics"] as Any))))
    }

    private func sendRequest(method: String, params: Any,
                             response: @escaping ([String: Any]) -> Void) {
        let id = nextRequestID
        nextRequestID += 1
        pendingRequests[id] = response
        send(["jsonrpc": "2.0", "id": id, "method": method, "params": params])
    }

    private func sendNotification(method: String, params: Any) {
        send(["jsonrpc": "2.0", "method": method, "params": params])
    }

    private func send(_ object: [String: Any]) {
        do {
            let data = try Tool4DJSONRPCFraming.frame(object)
            connection?.send(content: data, completion: .contentProcessed { [weak self] error in
                guard error != nil else { return }
                self?.queue.async {
                    guard let self else { return }
                    if self.isFinishing {
                        self.completeCleanup()
                    } else {
                        self.finish(.failure(.connectionTimeout))
                    }
                }
            })
        } catch {
            finish(.failure(.protocolError(error.localizedDescription)))
        }
    }

    private func finish(_ result: QueryResult) {
        guard !isFinishing, !completionDelivered else { return }
        isFinishing = true
        finalResult = result
        diagnosticsTimer?.cancel()
        connectionTimer?.cancel()
        guard connection != nil else {
            completeCleanup()
            return
        }
        sendNotification(method: "textDocument/didClose", params: [
            "textDocument": ["uri": documentURI],
        ])
        // LSP-Shutdown ist ein Request/Response-Schritt. Erst seine Antwort
        // erlaubt `exit`; ein kurzer eigener Timeout schützt vor Hängern.
        sendRequest(method: "shutdown", params: NSNull()) { [weak self] _ in
            guard let self, self.isFinishing, !self.completionDelivered else { return }
            self.shutdownTimer?.cancel()
            self.shutdownTimer = nil
            self.sendNotification(method: "exit", params: NSNull())
            self.completeCleanup()
        }
        let timer = DispatchWorkItem { [weak self] in
            guard let self, self.isFinishing, !self.completionDelivered else { return }
            self.sendNotification(method: "exit", params: NSNull())
            self.completeCleanup()
        }
        shutdownTimer = timer
        queue.asyncAfter(deadline: .now() + 0.3, execute: timer)
    }

    private func completeCleanup() {
        guard !completionDelivered, let result = finalResult else { return }
        completionDelivered = true
        shutdownTimer?.cancel()
        diagnosticsTimer?.cancel()
        connectionTimer?.cancel()
        let completion = completion
        self.completion = nil
        // Das `exit` erhält einen Queue-Durchlauf, bevor Socket und Prozess
        // geschlossen werden. `Tool4DNativeProcess.stop()` erzwingt danach
        // bei Bedarf selbst den sicheren SIGKILL-Fallback.
        queue.asyncAfter(deadline: .now() + 0.05) { [self] in
            self.connection?.cancel()
            self.listener?.cancel()
            self.process.stop()
            self.cancellationRetainer = nil
            if let completion {
                self.callbackQueue.async { completion(result) }
            }
        }
    }
}
