import Darwin
import FastraControlProtocol
import Foundation

struct CommitReviewManifest: Decodable, Sendable {
    enum Side: String, Codable, Sendable {
        case old, new
        var index: Int { self == .old ? 0 : 1 }
    }

    struct Repository: Decodable, Sendable {
        let workTree: String
        let gitDirectory: String
        let device: String
        let inode: String
        let objectFormat: String
    }

    struct Source: Decodable, Sendable {
        let path: String
        let blobOID: String
        let sha256: String
    }

    struct FilePair: Decodable, Sendable {
        let old: Source?
        let new: Source?
        func source(_ side: Side) -> Source? { side == .old ? old : new }
    }

    struct Finding: Decodable, Sendable {
        let file: Int
        let side: Side
        let title: String
        let text: String
        let location: Int
        let length: Int

        var selection: ControlSelection { .init(location: location, length: length) }
    }

    static let maximumManifestBytes = 65_536
    static let maximumBlobBytes = 262_144
    static let maximumTotalBytes = 2 * 1024 * 1024
    static let maximumFiles = 8
    static let maximumChanges = 128
    static let maximumFindings = 12

    let schemaVersion: Int
    let title: String
    let repository: Repository
    let commitOID: String
    let parentOID: String?
    let files: [FilePair]
    let findings: [Finding]

    static func hex(_ value: String, width: Int) -> Bool {
        value.utf8.count == width && value.utf8.allSatisfy {
            (48...57).contains($0) || (97...102).contains($0)
        }
    }

    private static func read(path: String) throws -> Data {
        guard path.hasPrefix("/"), !path.contains("\0") else { throw ControlFailure.invalidReview }
        let url = URL(fileURLWithPath: path)
        let root = open(url.deletingLastPathComponent().path, O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC)
        guard root >= 0 else { throw ControlFailure.invalidReview }
        defer { close(root) }
        let descriptor: Int32
        do { descriptor = try CodeExplanationPackage.openFile(url.lastPathComponent, root: root) }
        catch { throw ControlFailure.invalidReview }
        defer { close(descriptor) }
        var state = stat()
        guard fstat(descriptor, &state) == 0 else { throw ControlFailure.invalidReview }
        do {
            return try FileSnapshot.read(descriptor: descriptor, fileStat: state,
                                         byteLimit: UInt64(maximumManifestBytes),
                                         isCancelled: { Task.isCancelled }).data
        } catch FileSnapshotReadError.tooLarge {
            throw ControlFailure.reviewLimit
        } catch FileSnapshotReadError.changedDuringRead {
            throw ControlFailure.stale
        }
    }

    static func load(path: String) throws -> Self { try parse(read(path: path)) }

    private static func checkKeys(_ data: Data) throws {
        func exact(_ object: [String: Any], _ keys: Set<String>) -> Bool { Set(object.keys) == keys }
        guard let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              exact(object, ["schemaVersion", "title", "repository", "commitOID", "parentOID", "files", "findings"]),
              let repository = object["repository"] as? [String: Any],
              exact(repository, ["workTree", "gitDirectory", "device", "inode", "objectFormat"]),
              let files = object["files"] as? [[String: Any]], let findings = object["findings"] as? [[String: Any]],
              files.allSatisfy({ exact($0, ["old", "new"]) }),
              findings.allSatisfy({ exact($0, ["file", "side", "title", "text", "location", "length"]) }) else {
            throw ControlFailure.invalidReview
        }
        for file in files {
            for source in file.values where !(source is NSNull) {
                guard let source = source as? [String: Any], exact(source, ["path", "blobOID", "sha256"]) else {
                    throw ControlFailure.invalidReview
                }
            }
        }
    }

    static func parse(_ data: Data) throws -> Self {
        guard data.count <= maximumManifestBytes else { throw ControlFailure.reviewLimit }
        try checkKeys(data)
        guard let manifest = try? JSONDecoder().decode(Self.self, from: data) else {
            throw ControlFailure.invalidReview
        }
        try manifest.validate()
        return manifest
    }

    private func validate() throws {
        func text(_ value: String, _ bytes: Int) -> Bool {
            !value.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty && !value.contains("\0") && value.utf8.count <= bytes
        }
        func absolute(_ path: String) -> Bool {
            path.hasPrefix("/") && !path.contains("\0") && path.utf8.count <= 16_384
        }
        func natural(_ value: String) -> Bool {
            UInt64(value).map { String($0) == value } ?? false
        }
        let width = repository.objectFormat == "sha1" ? 40 : 64
        guard schemaVersion == 1, ["sha1", "sha256"].contains(repository.objectFormat),
              Self.hex(commitOID, width: width),
              parentOID.map({ Self.hex($0, width: width) && $0 != commitOID }) ?? true,
              text(title, 800), absolute(repository.workTree), absolute(repository.gitDirectory),
              natural(repository.device), natural(repository.inode),
              !files.isEmpty, !findings.isEmpty else { throw ControlFailure.invalidReview }
        guard files.count <= Self.maximumFiles, findings.count <= Self.maximumFindings else {
            throw ControlFailure.reviewLimit
        }
        var paths: [Set<Data>] = [[], []]
        for pair in files {
            guard pair.old != nil || pair.new != nil else { throw ControlFailure.invalidReview }
            for side in [Side.old, .new] {
                guard let value = pair.source(side) else { continue }
                guard !value.path.contains("\0"),
                      value.path.split(separator: "/", omittingEmptySubsequences: false)
                        .allSatisfy({ !$0.isEmpty && $0 != "." && $0 != ".." }),
                      Self.hex(value.blobOID, width: width), Self.hex(value.sha256, width: 64),
                      paths[side.index].insert(Data(value.path.utf8)).inserted else {
                    throw ControlFailure.invalidReview
                }
            }
        }
        for finding in findings {
            guard files.indices.contains(finding.file), files[finding.file].source(finding.side) != nil,
                  text(finding.title, 800), text(finding.text, 16_384) else { throw ControlFailure.invalidReview }
            guard finding.location >= 0, finding.length > 0,
                  !finding.location.addingReportingOverflow(finding.length).overflow else { throw ControlFailure.invalidRange }
        }
    }
}

struct CommitReviewPackage: Sendable {
    struct Pair: Sendable {
        let change: Int
        let texts: [String]
    }

    let manifest: CommitReviewManifest
    let git: CommitReviewGit
    let changes: [CommitReviewGit.Change]
    let pairs: [Pair]

    static func load(path: String) async throws -> Self {
        let manifest = try CommitReviewManifest.load(path: path)
        let git = try CommitReviewGit(manifest.repository)
        try await git.verify()
        let changes = try await git.changes(commit: manifest.commitOID, parent: manifest.parentOID)
        guard changes.count <= CommitReviewManifest.maximumChanges else { throw ControlFailure.reviewLimit }
        var pairs: [Pair] = []
        var bytes = 0
        for expected in manifest.files {
            guard let index = changes.firstIndex(where: { $0.matches(expected) }) else { throw ControlFailure.reviewSource }
            let change = changes[index]
            var texts: [String] = []
            for side in [CommitReviewManifest.Side.old, .new] {
                let blob = change.blob(side)
                let data = try await git.bytes(blob)
                if let expected = expected.source(side) {
                    guard blob?.oid == expected.blobOID, FileSnapshot.sha256Hex(data) == expected.sha256 else {
                        throw ControlFailure.stale
                    }
                }
                bytes += data.count
                guard bytes <= CommitReviewManifest.maximumTotalBytes else { throw ControlFailure.reviewLimit }
                texts.append(try CommitReviewGit.text(data))
            }
            pairs.append(Pair(change: index, texts: texts))
        }
        for finding in manifest.findings {
            try finding.selection.validate(in: pairs[finding.file].texts[finding.side.index])
        }
        try await git.verify()
        return Self(manifest: manifest, git: git, changes: changes, pairs: pairs)
    }

    func texts(for index: Int) async throws -> [String] {
        if let pair = pairs.first(where: { $0.change == index }) { return pair.texts }
        guard changes.indices.contains(index) else { throw ControlFailure.invalidReview }
        try await git.verify()
        let change = changes[index]
        let before = try CommitReviewGit.text(await git.bytes(change.old))
        let after = try CommitReviewGit.text(await git.bytes(change.new))
        try await git.verify()
        return [before, after]
    }
}
