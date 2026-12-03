import Darwin
import Foundation

struct SavedSearchFolder: Codable, Equatable, Sendable {
    enum Status {
        case available, unavailable, replaced

        var label: String? {
            switch self {
            case .available: return nil
            case .unavailable: return L10n.string("Fehlt oder nicht zugänglich")
            case .replaced: return L10n.string("Ausgetauscht")
            }
        }
    }

    let path: String
    private let identity: FileIdentity
    private let birthSeconds: Int
    private let birthNanoseconds: Int

    var url: URL { URL(fileURLWithPath: path) }

    func status() -> Status {
        var info = stat()
        guard lstat(path, &info) == 0 else { return .unavailable }
        guard info.st_mode & S_IFMT == S_IFDIR, FileIdentity(stat: info) == identity,
              info.st_birthtimespec.tv_sec == birthSeconds,
              info.st_birthtimespec.tv_nsec == birthNanoseconds else { return .replaced }
        return access(path, R_OK | X_OK) == 0 ? .available : .unavailable
    }

    static func capture(_ urls: [URL]) throws -> [Self] {
        var members: [Self] = []
        var seen = Set<FileIdentity>()
        for url in urls {
            try Task.checkCancellation()
            let path = url.canonicalFileURL.path
            var info = stat()
            guard lstat(path, &info) == 0, info.st_mode & S_IFMT == S_IFDIR, access(path, R_OK | X_OK) == 0
            else { throw Failure.unavailable(url.path) }
            let identity = FileIdentity(stat: info)
            if seen.insert(identity).inserted {
                members.append(Self(path: path, identity: identity, birthSeconds: info.st_birthtimespec.tv_sec,
                                    birthNanoseconds: info.st_birthtimespec.tv_nsec))
            }
        }
        guard !members.isEmpty else { throw Failure.empty }
        return members
    }

    enum Failure: LocalizedError {
        case unavailable(String), replaced(String), empty, duplicateName, missingSet

        var errorDescription: String? {
            switch self {
            case .unavailable(let path):
                return L10n.format("Der gespeicherte Suchordner „%@“ fehlt oder ist nicht zugänglich.", path)
            case .replaced(let path):
                return L10n.format("Der gespeicherte Suchordner „%@“ wurde ausgetauscht. Wähle die Ordner erneut und speichere einen Suchbereich.", path)
            case .empty: return L10n.string("Wähle mindestens einen Ordner zum Speichern.")
            case .duplicateName: return L10n.string("Ein Suchbereich mit diesem Namen ist bereits gespeichert.")
            case .missingSet: return L10n.string("Der gespeicherte Suchbereich ist nicht mehr verfügbar.")
            }
        }
    }

    func verify() throws {
        switch status() {
        case .available: break
        case .unavailable: throw Failure.unavailable(path)
        case .replaced: throw Failure.replaced(path)
        }
    }
}

struct SavedSearchFolderSet: Codable, Equatable, Identifiable {
    struct Matches: Codable, Equatable {
        let query: String
        let paths: [URL]
    }

    var id = UUID()
    let name: String
    let members: [SavedSearchFolder]
    var matches: Matches?

    var paths: [String] { matches?.paths.map(\.path) ?? members.map(\.path) }
    var urls: [URL] { matches?.paths ?? members.map(\.url) }
}

struct SavedSearchFolderConfiguration: Codable, Equatable {
    private static let key = "fastra.savedSearchFolderSets"
    var sets: [SavedSearchFolderSet] = []
    var activeID: UUID?

    var selected: SavedSearchFolderSet? {
        sets.first { $0.id == activeID }
    }

    static func load(from defaults: UserDefaults) throws -> Self {
        guard let data = defaults.data(forKey: key) else { return Self() }
        return try JSONDecoder().decode(Self.self, from: data)
    }

    func save(to defaults: UserDefaults) throws {
        defaults.set(try JSONEncoder().encode(self), forKey: Self.key)
    }

    mutating func add(name: String, members: [SavedSearchFolder]) throws {
        guard !members.isEmpty else { throw SavedSearchFolder.Failure.empty }
        try append(SavedSearchFolderSet(name: name, members: members))
    }

    mutating func addMatches(name: String, query: String, paths: [URL]) throws {
        guard !paths.isEmpty else { throw SavedSearchFolder.Failure.empty }
        let matches = SavedSearchFolderSet.Matches(query: query, paths: paths)
        try append(SavedSearchFolderSet(name: name, members: [], matches: matches))
    }

    private mutating func append(_ set: SavedSearchFolderSet) throws {
        guard !sets.contains(where: { $0.name == set.name }) else { throw SavedSearchFolder.Failure.duplicateName }
        sets.append(set)
        activeID = set.id
    }

    mutating func select(_ id: UUID?) throws {
        if let id, !sets.contains(where: { $0.id == id }) { throw SavedSearchFolder.Failure.missingSet }
        activeID = id
    }

    mutating func remove(_ id: UUID) {
        sets.removeAll { $0.id == id }
        if activeID == id { activeID = nil }
    }
}
