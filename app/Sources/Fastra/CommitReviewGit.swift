import FastraControlProtocol
import Foundation

struct CommitReviewGit: Sendable {
    struct Blob: Sendable {
        let path: Data
        let oid: String
        let mode: String

        var regular: Bool { mode == "100644" || mode == "100755" }
        var name: String {
            String(data: path, encoding: .utf8) ?? path.map { String(format: "\\x%02x", $0) }.joined()
        }
    }

    struct Change: Sendable {
        let old: Blob?
        let new: Blob?
        let renamed: Bool

        func blob(_ side: CommitReviewManifest.Side) -> Blob? { side == .old ? old : new }

        var name: String {
            if renamed, let old, let new { return "\(old.name) → \(new.name)" }
            return new?.name ?? old?.name ?? ""
        }

        func matches(_ pair: CommitReviewManifest.FilePair) -> Bool {
            [CommitReviewManifest.Side.old, .new].allSatisfy { side in
                switch (blob(side), pair.source(side)) {
                case let (blob?, source?): return blob.regular && blob.path == Data(source.path.utf8)
                case (nil, nil): return true
                default: return false
                }
            }
        }
    }

    private final class CommandCancellation: @unchecked Sendable {
        private let lock = NSLock()
        private var token: GitCancellationToken?
        private var cancelled = false

        func set(_ token: GitCancellationToken) {
            let mustCancel = lock.withLock {
                if cancelled { return true }
                self.token = token
                return false
            }
            if mustCancel { token.cancel() }
        }

        func cancel() {
            let current = lock.withLock {
                cancelled = true
                return token
            }
            current?.cancel()
        }
    }

    let repository: CommitReviewManifest.Repository
    let root: URL
    private let rootIdentity: FileIdentity
    private let gitDirectory: URL
    private let width: Int

    init(_ repository: CommitReviewManifest.Repository) throws {
        self.repository = repository
        root = URL(fileURLWithPath: repository.workTree, isDirectory: true)
        gitDirectory = URL(fileURLWithPath: repository.gitDirectory, isDirectory: true)
        width = repository.objectFormat == "sha1" ? 40 : 64
        guard let identity = FileIdentity(url: root),
              root.resolvingSymlinksInPath().path.utf8.elementsEqual(root.path.utf8) else {
            throw ControlFailure.reviewRepository
        }
        rootIdentity = identity
    }

    private func output(_ arguments: [String], limit: Int = 1024 * 1024) async throws -> Data {
        try Task.checkCancellation()
        var policy = GitExecutionPolicy(timeout: 5, terminationGracePeriod: 0.25)
        policy.environment = ["GIT_NO_LAZY_FETCH": "1", "GIT_ALLOW_PROTOCOL": ""]
        let cancellation = CommandCancellation()
        let result = await withTaskCancellationHandler {
            await withCheckedContinuation { (reply: CheckedContinuation<GitExecutionOutcome, Never>) in
                let token = GitRunner.runDetailed(
                    ["--no-replace-objects", "--no-optional-locks", "-c", "core.fsmonitor=false"] + arguments,
                    in: root, outputLimit: .init(stdoutBytes: limit, stderrBytes: 64 * 1024),
                    policy: policy
                ) { reply.resume(returning: $0) }
                cancellation.set(token)
            }
        } onCancel: { cancellation.cancel() }
        try Task.checkCancellation()
        switch result {
        case .completed(let value):
            guard !value.stdoutWasTruncated else { throw ControlFailure.reviewLimit }
            guard value.ok else {
                let diagnostic = value.stderr.prefix(2000)
                guard !diagnostic.isEmpty else { throw ControlFailure.reviewSource }
                throw ControlFailure("reviewSource", String(diagnostic))
            }
            return value.stdoutData
        case .cancelled: throw CancellationError()
        case .timedOut: throw ControlFailure.expired
        case .startFailed, .captureFailed: throw ControlFailure.reviewSource
        }
    }

    private func line(_ arguments: [String]) async throws -> String {
        let data = try await output(arguments, limit: 32_768)
        guard data.last == 10, let text = String(data: data.dropLast(), encoding: .utf8),
              !text.contains("\0") else { throw ControlFailure.reviewSource }
        return text
    }

    func verify() async throws {
        do {
            let rootPath = try await line(["rev-parse", "--show-toplevel"])
            let directory = try await line(["rev-parse", "--path-format=absolute", "--git-common-dir"])
            let format = try await line(["rev-parse", "--show-object-format"])
            guard rootPath.utf8.elementsEqual(repository.workTree.utf8),
                  URL(fileURLWithPath: directory).resolvingSymlinksInPath().path.utf8
                    .elementsEqual(repository.gitDirectory.utf8),
                  FileIdentity(url: root) == rootIdentity,
                  let identity = FileIdentity(url: gitDirectory),
                  String(identity.volumeNumber) == repository.device,
                  String(identity.fileNumber) == repository.inode, format == repository.objectFormat else {
                throw ControlFailure.reviewRepository
            }
        } catch is CancellationError {
            throw CancellationError()
        } catch {
            throw ControlFailure.reviewRepository
        }
    }

    func changes(commit: String, parent: String?) async throws -> [Change] {
        // Commit-Typ und Parent stammen aus dem Objekt und niemals aus HEAD.
        guard try await line(["cat-file", "-t", commit]) == "commit" else { throw ControlFailure.reviewSource }
        let raw = try await output(["cat-file", "commit", commit])
        var lines = raw.split(separator: 10, omittingEmptySubsequences: false).makeIterator()
        guard let tree = lines.next().flatMap({ String(data: $0, encoding: .utf8) }),
              tree.hasPrefix("tree "), CommitReviewManifest.hex(String(tree.dropFirst(5)), width: width) else {
            throw ControlFailure.reviewSource
        }
        var parents: [String] = []
        while let line = lines.next(), line.starts(with: "parent ".utf8) {
            guard let oid = String(data: line.dropFirst(7), encoding: .utf8),
                  CommitReviewManifest.hex(oid, width: width) else { throw ControlFailure.reviewSource }
            parents.append(oid)
        }
        guard parent.map(parents.contains) ?? parents.isEmpty else { throw ControlFailure.reviewParent }
        let args = ["diff-tree", "--no-commit-id", "--raw", "--no-abbrev", "--no-ext-diff",
                    "--no-textconv", "-r", "-z", "-M", parent ?? "--root", commit, "--"]
        return try Self.parseChanges(await output(args), width: width)
    }

    static func parseChanges(_ data: Data, width: Int) throws -> [Change] {
        if data.isEmpty { return [] }
        guard data.last == 0 else { throw ControlFailure.reviewSource }
        var fields = data.dropLast().split(separator: 0, omittingEmptySubsequences: false).makeIterator()
        var changes: [Change] = []
        while let header = fields.next() {
            guard changes.count < CommitReviewManifest.maximumChanges,
                  let text = String(data: header, encoding: .utf8), text.first == ":" else {
                throw changes.count >= CommitReviewManifest.maximumChanges ? ControlFailure.reviewLimit : ControlFailure.reviewSource
            }
            let parts = text.dropFirst().split(separator: " ").map(String.init)
            guard parts.count == 5,
                  parts[..<2].allSatisfy({ $0.utf8.count == 6 && $0.utf8.allSatisfy { (48...55).contains($0) } }),
                  parts[2...3].allSatisfy({ CommitReviewManifest.hex($0, width: width) }),
                  let status = parts[4].first, "ACDMRT".contains(status),
                  let first = fields.next(), !first.isEmpty else { throw ControlFailure.reviewSource }
            let renamed = status == "R" || status == "C"
            let last: Data
            if renamed {
                guard let value = fields.next(), !value.isEmpty else { throw ControlFailure.reviewSource }
                last = value
            } else { last = first }
            let old = parts[0] == "000000" ? nil : Blob(path: first, oid: parts[2], mode: parts[0])
            let new = parts[1] == "000000" ? nil : Blob(path: last, oid: parts[3], mode: parts[1])
            guard (old == nil) == parts[2].allSatisfy({ $0 == "0" }),
                  (new == nil) == parts[3].allSatisfy({ $0 == "0" }),
                  old != nil || new != nil else { throw ControlFailure.reviewSource }
            changes.append(Change(old: old, new: new, renamed: renamed))
        }
        return changes
    }

    func bytes(_ blob: Blob?) async throws -> Data {
        guard let blob else { return Data() }
        guard blob.regular else { throw ControlFailure.reviewSource }
        guard let size = Int(try await line(["cat-file", "-s", blob.oid])), size >= 0 else {
            throw ControlFailure.reviewSource
        }
        guard size <= CommitReviewManifest.maximumBlobBytes else { throw ControlFailure.reviewLimit }
        let data = try await output(["cat-file", "blob", blob.oid], limit: CommitReviewManifest.maximumBlobBytes)
        guard data.count == size else { throw ControlFailure.stale }
        return data
    }

    static func text(_ data: Data) throws -> String {
        let bytes = data.starts(with: [0xef, 0xbb, 0xbf]) ? data.dropFirst(3) : data
        guard !bytes.contains(0), let text = String(data: bytes, encoding: .utf8) else {
            throw ControlFailure.reviewSource
        }
        return text
    }
}
