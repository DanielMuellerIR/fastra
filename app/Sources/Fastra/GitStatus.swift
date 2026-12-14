import Foundation

/// Zustand einer Datei laut `git status`. Bewusst wenige, für die Einfärbung
/// in der Seitenleiste relevante Fälle — nicht der volle Porcelain-Zoo.
enum GitFileState: Equatable {
    case modified     // geändert (im Working-Tree oder gestaged)
    case added        // neu und gestaged
    case deleted      // gelöscht
    case untracked    // neu, nicht versioniert
    case renamed      // umbenannt
    case conflicted   // Merge-Konflikt (beide Seiten geändert)

    /// Vorrang bei Ordner-Rollups: schwerwiegendere Zustände (Konflikt,
    /// gelöscht, geändert) überdecken unkritischere (hinzugefügt, unversioniert).
    var folderPriority: Int {
        switch self {
        case .conflicted: return 5
        case .deleted:    return 4
        case .modified:   return 3
        case .renamed:    return 3
        case .added:      return 2
        case .untracked:  return 1
        }
    }

    /// Einbuchstabiges Kürzel für die Seitenleiste (VS-Code-Sprache).
    var badge: String {
        switch self {
        case .modified:   return "M"
        case .added:      return "A"
        case .deleted:    return "D"
        case .untracked:  return "U"
        case .renamed:    return "R"
        case .conflicted: return "!"
        }
    }

    /// Erklärender Tooltip zum Badge: das Kürzel
    /// allein sagt Nicht-Git-Profis wenig.
    var tooltip: String {
        switch self {
        case .modified:   return L10n.string("Geändert (M)")
        case .added:      return L10n.string("Neu, bereitgestellt (A)")
        case .deleted:    return L10n.string("Gelöscht (D)")
        case .untracked:  return L10n.string("Nicht versioniert (U)")
        case .renamed:    return L10n.string("Umbenannt (R)")
        case .conflicted: return L10n.string("Merge-Konflikt (!)")
        }
    }
}

/// Eine Datei mit getrenntem Index- (gestaged) und Working-Tree-Zustand
/// (ungestaged) — die Grundlage der VS-Code-artigen Änderungen-Ansicht. Eine
/// Datei kann gleichzeitig gestaged und ungestaged geändert sein (z.B. Porcelain
/// „MM"): dann ist sie in beiden Abschnitten sichtbar.
struct GitChange: Equatable, Identifiable {
    /// Repo-relativer Anzeigepfad. Bei ungültigem UTF-8 enthält er sichtbare
    /// Ersatzzeichen; `rawPath` bleibt die kollisionsfreie Quelle der Wahrheit.
    let path: String
    let rawPath: Data
    /// Vorheriger Pfad bei Rename/Copy. Porcelain v2 liefert ihn als eigenen
    /// NUL-Datensatz, damit auch Tabs und Zeilenumbrüche eindeutig bleiben.
    let originalPath: String?
    let rawOriginalPath: Data?
    /// Zustand im Index (Porcelain-Spalte X) — `nil`, wenn nichts bereitgestellt.
    let staged: GitFileState?
    /// Zustand im Working-Tree (Porcelain-Spalte Y) — `nil`, wenn dort nichts offen.
    let unstaged: GitFileState?

    init(path: String, originalPath: String? = nil,
         staged: GitFileState?, unstaged: GitFileState?) {
        self.path = path
        self.rawPath = Data(path.utf8)
        self.originalPath = originalPath
        self.rawOriginalPath = originalPath.map { Data($0.utf8) }
        self.staged = staged
        self.unstaged = unstaged
    }

    init(rawPath: Data, rawOriginalPath: Data? = nil,
         staged: GitFileState?, unstaged: GitFileState?) {
        self.rawPath = rawPath
        self.path = String(decoding: rawPath, as: UTF8.self)
        self.rawOriginalPath = rawOriginalPath
        self.originalPath = rawOriginalPath.map { String(decoding: $0, as: UTF8.self) }
        self.staged = staged
        self.unstaged = unstaged
    }

    var id: Data { rawPath }
    /// Foundation `Process.arguments` kann keine rohen Nicht-UTF8-Bytes
    /// übergeben. Solche Pfade bleiben sichtbar, Git-Aktionen sind aber gesperrt.
    var actionPath: String? { String(data: rawPath, encoding: .utf8) }
    var isPathActionable: Bool { actionPath != nil }

    /// Nur der Dateiname (letzte Pfadkomponente) für die kompakte Anzeige.
    var name: String { (path as NSString).lastPathComponent }
    /// Ordner-Anteil (ohne Dateiname) als dezenter Zusatz, „" wenn im Wurzelordner.
    var directory: String { (path as NSString).deletingLastPathComponent }
}

/// Visueller Git-Zustand einer Zeile im Projekt-Dateibaum.
enum GitTreeRowStyle: Equatable {
    /// Getrackte bzw. reguläre Datei/Ordner (oder kein Git-Repository) → Primärtext.
    case normal
    /// Von `.gitignore` (oder `.git`-Metadaten) erfasst → gedämpftes Grau.
    case ignored
    /// Geänderter/unversionierter Eintrag bzw. Ordner mit solchen Kindern → Git-Farbe.
    case state(GitFileState)

    var isIgnored: Bool {
        self == .ignored
    }
}

/// Vorberechneter Ordner-Index aus `GitStatusSummary.entries`, damit
/// Dateibaum-Zeilen in O(Tiefe) ohne wiederholten Scan gerendert werden.
struct GitStatusDirectoryIndex: Equatable {
    /// Höchstpriorisierter Zustand je Ordnerpfad (ohne abschließenden `/`).
    var folderStates: [String: GitFileState] = [:]
    /// Komplett unversionierte Ordner aus `? ordner/` (ohne abschließenden `/`).
    var untrackedDirectories: Set<String> = []

    init(entries: [String: GitFileState] = [:], changes: [GitChange] = []) {
        for (rawPath, state) in entries {
            if rawPath.hasSuffix("/") {
                let directory = String(rawPath.dropLast())
                guard !directory.isEmpty else { continue }
                if state == .untracked {
                    untrackedDirectories.insert(directory)
                }
                record(state, forFolderAndAncestorsOf: directory)
            } else {
                recordAncestors(of: rawPath, state: state)
            }
        }
        // Nicht-UTF-8-Dateipfade fehlen in `entries`, ihre gültigen UTF-8-
        // Elternordner sollen im Dateibaum trotzdem den Rollup-Status tragen.
        for change in changes where change.actionPath == nil {
            let state = Self.combinedState(for: change)
            guard let state else { continue }
            recordValidUTF8Ancestors(of: change.rawPath, state: state)
        }
    }

    private static func combinedState(for change: GitChange) -> GitFileState? {
        switch (change.staged, change.unstaged) {
        case (let s?, let u?):
            return s.folderPriority >= u.folderPriority ? s : u
        case (let s?, nil):
            return s
        case (nil, let u?):
            return u
        case (nil, nil):
            return nil
        }
    }

    private mutating func recordValidUTF8Ancestors(of rawPath: Data, state: GitFileState) {
        var slice = rawPath[...]
        if slice.last == 0x2F { // '/'
            slice = slice.dropLast()
        }
        while let slash = slice.lastIndex(of: 0x2F) {
            slice = slice[..<slash]
            guard !slice.isEmpty else { break }
            if let folder = String(data: Data(slice), encoding: .utf8) {
                record(state, forFolder: folder)
            }
        }
    }

    private mutating func record(_ state: GitFileState, forFolder folder: String) {
        if let existing = folderStates[folder], existing.folderPriority >= state.folderPriority {
            return
        }
        folderStates[folder] = state
    }

    private mutating func record(_ state: GitFileState, forFolderAndAncestorsOf folder: String) {
        record(state, forFolder: folder)
        recordAncestors(of: folder, state: state)
    }

    private mutating func recordAncestors(of path: String, state: GitFileState) {
        var current = path[...]
        while let slash = current.lastIndex(of: "/") {
            current = current[..<slash]
            guard !current.isEmpty else { break }
            record(state, forFolder: String(current))
        }
    }

    func hasUntrackedAncestor(for relativePath: String) -> Bool {
        guard !untrackedDirectories.isEmpty else { return false }
        var current = relativePath[...]
        while let slash = current.lastIndex(of: "/") {
            current = current[..<slash]
            guard !current.isEmpty else { break }
            if untrackedDirectories.contains(String(current)) {
                return true
            }
        }
        return false
    }
}

/// Zusammenfassung von `git status` für die UI: Branch, Ahead/Behind-Zähler
/// und der Zustand je Datei (Pfad relativ zum Repo-Root, wie git ihn liefert).
struct GitStatusSummary: Equatable {
    var branch: String?
    /// `true`, wenn HEAD direkt auf einen Commit statt auf einen Branch zeigt.
    var isDetached: Bool
    /// Exakte Objekt-ID aus Porcelain v2. Bei einem Repository ohne Commit nil.
    var headOID: String?
    /// Vollständiger Upstream-Name, z.B. `origin/main`.
    var upstream: String?
    var ahead: Int
    var behind: Int
    /// Repo-relativer Pfad → kombinierter Zustand. Für die Einfärbung im
    /// Dateibaum (eine Datei erscheint höchstens einmal).
    var entries: [String: GitFileState] {
        didSet { directoryIndex = GitStatusDirectoryIndex(entries: entries, changes: changes) }
    }
    /// Getrennte Index-/Working-Tree-Zustände für die Änderungen-Ansicht,
    /// in git-Reihenfolge.
    var changes: [GitChange] {
        didSet { directoryIndex = GitStatusDirectoryIndex(entries: entries, changes: changes) }
    }
    private(set) var directoryIndex: GitStatusDirectoryIndex

    init(branch: String?, isDetached: Bool, headOID: String?,
         upstream: String?, ahead: Int, behind: Int,
         entries: [String: GitFileState], changes: [GitChange]) {
        self.branch = branch
        self.isDetached = isDetached
        self.headOID = headOID
        self.upstream = upstream
        self.ahead = ahead
        self.behind = behind
        self.entries = entries
        self.changes = changes
        self.directoryIndex = GitStatusDirectoryIndex(entries: entries, changes: changes)
    }

    static let empty = GitStatusSummary(branch: nil, isDetached: false,
                                        headOID: nil, upstream: nil,
                                        ahead: 0, behind: 0,
                                        entries: [:], changes: [])

    /// Bereitgestellte Änderungen (Index) — für den „Bereitgestellt"-Abschnitt.
    var stagedChanges: [GitChange] { changes.filter { $0.staged != nil } }
    /// Nicht bereitgestellte Änderungen (Working-Tree, inkl. untracked).
    var unstagedChanges: [GitChange] { changes.filter { $0.unstaged != nil } }

    /// Git-Zustand einer einzelnen Datei (inkl. Vererbung aus `? ordner/`).
    /// Ignorierte Dateien erben keinen `untracked`-Zustand von einem neuen Elternordner.
    func fileState(forRelativePath relativePath: String, isIgnored: Bool = false) -> GitFileState? {
        guard !relativePath.isEmpty else { return nil }
        if let direct = entries[relativePath] { return direct }
        if !isIgnored, directoryIndex.hasUntrackedAncestor(for: relativePath) {
            return .untracked
        }
        return nil
    }

    /// Höchstpriorisierter Git-Zustand eines Ordners (direkt als Submodul oder
    /// unversionierter Ordner bzw. über enthaltene geänderte/unversionierte Dateien).
    func folderState(forRelativePath relativePath: String, isIgnored: Bool = false) -> GitFileState? {
        let normalized = relativePath.hasSuffix("/") ? String(relativePath.dropLast()) : relativePath
        guard !normalized.isEmpty else { return nil }
        let rollup = directoryIndex.folderStates[normalized]
        let direct = entries[normalized]
        if let best = Self.higherPriority(rollup, direct) { return best }
        if !isIgnored, directoryIndex.hasUntrackedAncestor(for: normalized) {
            return .untracked
        }
        return nil
    }

    private static func higherPriority(_ a: GitFileState?, _ b: GitFileState?) -> GitFileState? {
        switch (a, b) {
        case (let lhs?, let rhs?):
            return lhs.folderPriority >= rhs.folderPriority ? lhs : rhs
        case (let lhs?, nil):
            return lhs
        case (nil, let rhs?):
            return rhs
        case (nil, nil):
            return nil
        }
    }

    /// Bestimmt die vollständige Darstellungsrolle einer Dateibaum-Zeile.
    func treeRowStyle(forRelativePath relativePath: String,
                      isDirectory: Bool,
                      isIgnored: Bool = false) -> GitTreeRowStyle {
        let effectivelyIgnored = isIgnored || GitIgnoreChecker.isGitMetadataPath(relativePath)
        if isDirectory {
            if let state = folderState(forRelativePath: relativePath, isIgnored: effectivelyIgnored) {
                return .state(state)
            }
            return effectivelyIgnored ? .ignored : .normal
        }
        if let state = fileState(forRelativePath: relativePath, isIgnored: effectivelyIgnored) {
            return .state(state)
        }
        return effectivelyIgnored ? .ignored : .normal
    }
}

/// Prüft sichtbare Dateibaum-Einträge asynchron per `git check-ignore --stdin -z`.
/// Bewusst ohne `--no-index`, damit explizit per `git add -f` getrackte Dateien
/// nicht fälschlich als ignoriert erscheinen.
enum GitIgnoreChecker {
    static let arguments = [
        "--no-optional-locks",
        "--no-literal-pathspecs",
        "check-ignore",
        "--stdin",
        "-z",
    ]

    /// `.git` und sein Inhalt werden von `check-ignore` nicht gemeldet, sollen
    /// bei eingeblendeten versteckten Dateien aber wie ignorierte Metadaten wirken.
    static func isGitMetadataPath(_ relativePath: String) -> Bool {
        relativePath == ".git" || relativePath.hasPrefix(".git/")
    }

    /// Kodiert relative Pfade NUL-getrennt mit `./`-Präfix (schützt führende `:`).
    static func encodeInput(relativePaths: [String]) -> Data {
        var data = Data()
        for path in relativePaths where !path.isEmpty && !isGitMetadataPath(path) {
            data.append(contentsOf: "./".utf8)
            data.append(contentsOf: path.utf8)
            data.append(0)
        }
        return data
    }

    /// Parst die NUL-getrennte Ausgabe von `git check-ignore --stdin -z`.
    static func parseOutput(_ output: Data) -> Set<String> {
        var result: Set<String> = []
        for record in output.split(separator: 0, omittingEmptySubsequences: true) {
            guard var path = String(data: Data(record), encoding: .utf8), !path.isEmpty else {
                continue
            }
            if path.hasPrefix("./") {
                path.removeFirst(2)
            }
            if path.hasSuffix("/") {
                path.removeLast()
            }
            if !path.isEmpty {
                result.insert(path)
            }
        }
        return result
    }

    /// Abbruch-Handle für eine asynchrone `check-ignore`-Prüfung, auch noch
    /// bevor `GitRunner.runDetailed` den Kindprozess gestartet hat.
    final class CancellationHandle: @unchecked Sendable {
        private let lock = NSLock()
        private var cancelled = false
        private var token: GitCancellationToken?

        var isCancelled: Bool {
            lock.lock()
            defer { lock.unlock() }
            return cancelled
        }

        func attach(_ token: GitCancellationToken) -> Bool {
            lock.lock()
            let alreadyCancelled = cancelled
            if !alreadyCancelled {
                self.token = token
            }
            lock.unlock()
            if alreadyCancelled {
                token.cancel()
                return false
            }
            return true
        }

        func cancel() {
            lock.lock()
            cancelled = true
            let current = token
            token = nil
            lock.unlock()
            current?.cancel()
        }
    }

    /// Fragt Git asynchron, welche der übergebenen projekt-relativen Pfade ignoriert sind.
    /// Exit 1 bedeutet „nichts ignoriert“ (kein Fehler); Fehler oder Abbruch melden `nil`,
    /// damit Aufrufer den letzten gültigen Stand behalten können.
    @discardableResult
    static func checkIgnoredDetailed(relativePaths: [String],
                                     in rootURL: URL,
                                     completion: @escaping @Sendable (Set<String>?) -> Void) -> CancellationHandle {
        let handle = CancellationHandle()
        let input = encodeInput(relativePaths: relativePaths)
        guard !input.isEmpty else {
            completion([])
            return handle
        }
        // Erstauflösung von `GitRunner.isAvailable` nie synchron im UI-Layout starten.
        DispatchQueue.global(qos: .utility).async {
            guard !handle.isCancelled else {
                completion(nil)
                return
            }
            guard GitRunner.isAvailable else {
                completion(nil)
                return
            }
            var policy = GitExecutionPolicy.default
            policy.timeout = 10
            policy.standardInput = input
            let token = GitRunner.runDetailed(arguments, in: rootURL,
                                              outputLimit: .default, policy: policy) { outcome in
                guard !handle.isCancelled,
                      case .completed(let result) = outcome,
                      !result.stdoutWasTruncated else {
                    completion(nil)
                    return
                }
                // Exit 0 = Treffer auf stdout, Exit 1 = kein Pfad ignoriert (kein Fehler).
                if result.exitCode == 0 {
                    completion(parseOutput(result.stdoutData))
                } else if result.exitCode == 1 {
                    completion([])
                } else {
                    completion(nil)
                }
            }
            _ = handle.attach(token)
        }
        return handle
    }

    /// Fragt Git asynchron, welche der übergebenen projekt-relativen Pfade ignoriert sind.
    /// Exit 1 bedeutet „nichts ignoriert“ (kein Fehler); andere Fehler degradieren still auf leer.
    static func checkIgnored(relativePaths: [String],
                             in rootURL: URL,
                             completion: @escaping @Sendable (Set<String>) -> Void) {
        _ = checkIgnoredDetailed(relativePaths: relativePaths, in: rootURL) { result in
            completion(result ?? [])
        }
    }
}

/// Parst die NUL-getrennte Ausgabe von `git status --porcelain=v2 --branch -z`.
/// Rein funktional → ohne echtes Repo testbar.
enum GitStatusParser {
    /// Argumente, mit denen `GitStatusSummary` gefüllt werden kann. `-b` bringt
    /// die Branch-Kopfzeilen, v2 trennt Rename-Quelle und -Ziel eindeutig.
    // `git status` darf seinen Stat-Cache normalerweise im Index auffrischen
    // und nimmt dafür kurz `index.lock`. Da Fastra Status parallel zu echten
    // Aktionen lädt, verbieten wir diesen rein optionalen Schreibzugriff.
    static let arguments = ["--no-optional-locks", "status", "--porcelain=v2",
                            "--branch", "--untracked-files=normal", "-z"]

    /// Data ist hier wichtig: Ein Dateiname darf jedes Byte außer NUL enthalten.
    /// Erst nachdem NUL die Datensätze sicher getrennt hat, dekodieren wir die
    /// einzelnen Felder für SwiftUI. Ungültiges UTF-8 wird sichtbar ersetzt,
    /// statt den gesamten Statuslauf zu verwerfen.
    static func parse(_ output: Data) -> GitStatusSummary {
        var summary = GitStatusSummary.empty
        var entries: [String: GitFileState] = [:]
        var changes: [GitChange] = []
        let records = output.split(separator: 0, omittingEmptySubsequences: true)
        var index = 0
        while index < records.count {
            let record = Data(records[index])
            guard let marker = record.first else { index += 1; continue }
            switch marker {
            case 35: // #
                applyHeader(String(decoding: record, as: UTF8.self), to: &summary)
            case 49: // 1
                applyOrdinary(record, entries: &entries, changes: &changes)
            case 50: // 2
                let original = index + 1 < records.count
                    ? Data(records[index + 1]) : nil
                applyRenamed(record, originalPath: original, entries: &entries, changes: &changes)
                if original != nil { index += 1 }
            case 117: // u
                applyUnmerged(record, entries: &entries, changes: &changes)
            case 63: // ?
                applyUntracked(record, entries: &entries, changes: &changes)
            default:
                break
            }
            index += 1
        }
        return GitStatusSummary(branch: summary.branch,
                                isDetached: summary.isDetached,
                                headOID: summary.headOID,
                                upstream: summary.upstream,
                                ahead: summary.ahead,
                                behind: summary.behind,
                                entries: entries,
                                changes: changes)
    }

    private static func applyHeader(_ line: String, to summary: inout GitStatusSummary) {
        if line.hasPrefix("# branch.oid ") {
            let value = String(line.dropFirst("# branch.oid ".count))
            summary.headOID = value == "(initial)" ? nil : value
        } else if line.hasPrefix("# branch.head ") {
            let value = String(line.dropFirst("# branch.head ".count))
            summary.isDetached = value == "(detached)"
            summary.branch = summary.isDetached || value == "(unknown)" ? nil : value
        } else if line.hasPrefix("# branch.upstream ") {
            summary.upstream = String(line.dropFirst("# branch.upstream ".count))
        } else if line.hasPrefix("# branch.ab ") {
            let parts = line.split(separator: " ")
            for part in parts.dropFirst(2) {
                if part.hasPrefix("+") { summary.ahead = Int(part.dropFirst()) ?? 0 }
                if part.hasPrefix("-") { summary.behind = Int(part.dropFirst()) ?? 0 }
            }
        }
    }

    private static func applyOrdinary(_ record: Data,
                                      entries: inout [String: GitFileState],
                                      changes: inout [GitChange]) {
        let fields = record.split(separator: 32, maxSplits: 8,
                                  omittingEmptySubsequences: false)
        guard fields.count == 9 else { return }
        append(xy: String(decoding: fields[1], as: UTF8.self),
               rawPath: Data(fields[8]), rawOriginalPath: nil,
               entries: &entries, changes: &changes)
    }

    private static func applyRenamed(_ record: Data, originalPath: Data?,
                                     entries: inout [String: GitFileState],
                                     changes: inout [GitChange]) {
        let fields = record.split(separator: 32, maxSplits: 9,
                                  omittingEmptySubsequences: false)
        guard fields.count == 10 else { return }
        append(xy: String(decoding: fields[1], as: UTF8.self),
               rawPath: Data(fields[9]), rawOriginalPath: originalPath,
               entries: &entries, changes: &changes)
    }

    private static func applyUnmerged(_ record: Data,
                                      entries: inout [String: GitFileState],
                                      changes: inout [GitChange]) {
        let fields = record.split(separator: 32, maxSplits: 10,
                                  omittingEmptySubsequences: false)
        guard fields.count == 11 else { return }
        append(xy: String(decoding: fields[1], as: UTF8.self),
               rawPath: Data(fields[10]), rawOriginalPath: nil,
               entries: &entries, changes: &changes)
    }

    private static func applyUntracked(_ record: Data,
                                       entries: inout [String: GitFileState],
                                       changes: inout [GitChange]) {
        let fields = record.split(separator: 32, maxSplits: 1,
                                  omittingEmptySubsequences: false)
        guard fields.count == 2 else { return }
        let rawPath = Data(fields[1])
        guard !rawPath.isEmpty else { return }
        if let path = String(data: rawPath, encoding: .utf8) {
            entries[path] = .untracked
        }
        changes.append(GitChange(rawPath: rawPath, staged: nil,
                                 unstaged: .untracked))
    }

    private static func append(xy: String, rawPath: Data, rawOriginalPath: Data?,
                               entries: inout [String: GitFileState],
                               changes: inout [GitChange]) {
        let characters = Array(xy)
        guard characters.count == 2, !rawPath.isEmpty else { return }
        let x = characters[0]
        let y = characters[1]
        if let path = String(data: rawPath, encoding: .utf8) {
            entries[path] = state(x: x, y: y)
        }
        changes.append(change(x: x, y: y, rawPath: rawPath,
                              rawOriginalPath: rawOriginalPath))
    }

    /// Zerlegt die zwei Porcelain-Zeichen in getrennten Index-/Working-Tree-
    /// Zustand für die Änderungen-Ansicht (staged = X, unstaged = Y).
    private static func change(x: Character, y: Character, rawPath: Data,
                               rawOriginalPath: Data?) -> GitChange {
        // Untracked: nur im Working-Tree, nichts gestaged.
        if x == "?" && y == "?" {
            return GitChange(rawPath: rawPath, rawOriginalPath: rawOriginalPath,
                             staged: nil, unstaged: .untracked)
        }
        // Unmerged/Konflikt: als ungestagete Konflikt-Änderung zeigen.
        if x == "U" || y == "U" || (x == "D" && y == "D") || (x == "A" && y == "A") {
            return GitChange(rawPath: rawPath, rawOriginalPath: rawOriginalPath,
                             staged: nil, unstaged: .conflicted)
        }
        return GitChange(rawPath: rawPath, rawOriginalPath: rawOriginalPath,
                         staged: sideState(x), unstaged: sideState(y))
    }

    /// Bildet ein Porcelain-Zeichen (einer Spalte) auf unseren Zustand ab.
    /// Leerzeichen = nichts an dieser Stelle.
    private static func sideState(_ c: Character) -> GitFileState? {
        switch c {
        case "M", "T":  return .modified  // Dateitypwechsel zählt auch im Index.
        case "A":       return .added
        case "D":       return .deleted
        case "R":       return .renamed
        case "C":       return .modified   // kopiert → als Änderung behandeln
        case "?":       return .untracked
        default:        return nil          // "." (nichts) und Unbekanntes
        }
    }

    /// Bildet die zwei Porcelain-Zeichen auf unseren reduzierten Zustand ab.
    private static func state(x: Character, y: Character) -> GitFileState {
        if x == "?" && y == "?" { return .untracked }
        // Konflikt: beide Seiten geändert oder eine Seite „unmerged" (U).
        if x == "U" || y == "U" || (x == "D" && y == "D") || (x == "A" && y == "A") {
            return .conflicted
        }
        if x == "R" || y == "R" { return .renamed }
        if x == "A" { return .added }
        if x == "D" || y == "D" { return .deleted }
        return .modified
    }

}
