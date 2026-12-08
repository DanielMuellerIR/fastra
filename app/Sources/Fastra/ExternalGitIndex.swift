import Foundation

enum ExternalGitIndex {
    enum Failure: Error {
        case checkout, unsupported, indexLimit, flaggedEntry, stale, command(String), unconfirmed
        case reviewedVersionTooLarge(path: String, size: Int)
        case indexVersionTooLarge(path: String, size: Int)
        case lineLimit(path: String, version: ExternalGitHunk.Version, actualLines: Int)

        var message: String {
            switch self {
            case .checkout: return L10n.string("Öffne die Git-Wurzel als Projekt.")
            case .unsupported: return L10n.string("Die Git-Freigabe benötigt eine reguläre, bereits versionierte Datei in einem aktiven Branch ohne Dateifilter, Index-Hook oder laufenden Git-Vorgang.")
            case .indexLimit: return L10n.string("Der Git-Index überschreitet die Prüfgrenze von 32 MiB.")
            case .reviewedVersionTooLarge(let path, let size):
                return L10n.format("Eine geprüfte Fassung von „%@“ enthält %@ Byte. Unterstützt werden bis zu %@ Byte je Fassung.",
                    path, String(size), String(ExternalGitHunk.maximumBytes))
            case .indexVersionTooLarge(let path, let size):
                return L10n.format("Die Indexfassung von „%@“ enthält %@ Byte. Unterstützt werden bis zu %@ Byte je Fassung.",
                    path, String(size), String(ExternalGitHunk.maximumBytes))
            case .lineLimit(let path, let version, let actualLines):
                let count = String(actualLines)
                let maximum = String(ExternalGitHunk.maximumLines)
                switch version {
                case .reviewed:
                    return L10n.format("Eine geprüfte Fassung von „%@“ enthält %@ logische Zeilen. Unterstützt werden bis zu %@ logische Zeilen je Fassung.",
                        path, count, maximum)
                case .index:
                    return L10n.format("Die Indexfassung von „%@“ enthält %@ logische Zeilen. Unterstützt werden bis zu %@ logische Zeilen je Fassung.",
                        path, count, maximum)
                case .proposedIndex:
                    return L10n.format("Die vorgesehene Indexfassung von „%@“ enthält %@ logische Zeilen. Unterstützt werden bis zu %@ logische Zeilen je Fassung.",
                        path, count, maximum)
                }
            case .flaggedEntry: return L10n.string("Der Indexeintrag verwendet skip-worktree oder assume-unchanged. Die Bereitstellung ist gesperrt.")
            case .stale: return L10n.string("Index, Branch oder Arbeitsdatei hat sich geändert. Prüfe die Auswahl erneut.")
            case .command(let detail): return detail
            case .unconfirmed: return L10n.string("Git hat das Schreiben nicht bestätigt. Lade den Git-Status neu.")
            }
        }
    }

    struct Input: Sendable {
        let file: ReviewedProjectFile
        let before: Data
        let after: Data
        let hunks: [ExternalGitHunk]
    }

    struct Entry: Equatable, Sendable {
        let path: String
        let mode: String
        let oid: String
        let attributes: Data
    }

    struct Binding: Equatable, Sendable {
        let rootIdentity: FileIdentity
        let repositoryIdentity: FileIdentity
        let root: URL
        let indexPath: String
        let indexSnapshot: FileSnapshot
        let ref: String
        let refPath: String
        let headPath: String
        let headOID: String
        let entries: [Entry]
    }

    struct FileProposal: Sendable {
        let path: String
        let proposed: Data
        let request: FileDiffRequest
        let diff: FileDiffDocument
    }

    struct Proposal: Sendable {
        let binding: Binding
        let files: [FileProposal]
    }

    struct Undo: Sendable {
        let binding: Binding
        let oldOIDs: [String]
    }

    @MainActor private final class Receipt {
        var result: Result<Undo?, Error>?
        var verificationFailure: Error?
    }

    static let maximumFiles = 3
    private static let maximumIndexBytes = 32 * 1024 * 1024

    private static func git(_ arguments: [String], in root: URL, accepted: Set<Int32> = [0],
                            maximum: Int = 64 * 1024, input: Data? = nil,
                            sequence: GitSequenceCancellation? = nil) async throws -> GitResult {
        try Task.checkCancellation()
        guard sequence?.isCancelled() != true else { throw CancellationError() }
        var policy = GitExecutionPolicy(timeout: 5, terminationGracePeriod: 0.25)
        policy.environment = ["GIT_NO_LAZY_FETCH": "1", "GIT_ALLOW_PROTOCOL": ""]
        policy.standardInput = input
        let cancel = GitSequenceCancellation()
        let outcome = await withTaskCancellationHandler {
            await withCheckedContinuation { (reply: CheckedContinuation<GitExecutionOutcome, Never>) in
                let ticket = GitRunner.runDetailed(
                    ["--no-optional-locks", "--literal-pathspecs", "--no-replace-objects", "-c", "core.fsmonitor=false"] + arguments,
                    in: root, outputLimit: .init(stdoutBytes: maximum, stderrBytes: 64 * 1024), policy: policy
                ) { reply.resume(returning: $0) }
                cancel.add(ticket)
                sequence?.add(ticket)
            }
        } onCancel: { cancel.cancel() }
        try Task.checkCancellation()
        if case .cancelled = outcome { throw CancellationError() }
        guard case .completed(let result) = outcome, !result.stdoutWasTruncated else {
            throw Failure.command(L10n.string("Git konnte die vollständige Prüfung nicht abschließen."))
        }
        guard accepted.contains(result.exitCode) else {
            let detail = result.stderr.trimmingCharacters(in: .whitespacesAndNewlines)
            throw Failure.command(detail.isEmpty ? L10n.string("Git konnte die vollständige Prüfung nicht abschließen.") : detail)
        }
        return result
    }

    private static func line(_ data: Data) throws -> String {
        guard data.last == 10, let text = String(data: data.dropLast(), encoding: .utf8),
              !text.isEmpty, !text.unicodeScalars.contains(where: { $0.value == 0 || $0.value == 10 || $0.value == 13 })
        else { throw Failure.unsupported }
        return text
    }

    private static func objectID(_ id: String) throws -> String {
        guard [40, 64].contains(id.utf8.count), CommitReviewManifest.hex(id, width: id.utf8.count) else {
            throw Failure.unsupported
        }
        return id
    }

    private static func indexSnapshot(at path: String, sequence: GitSequenceCancellation?) throws -> FileSnapshot {
        do {
            return try FileSnapshot.readSnapshotOnly(from: URL(fileURLWithPath: path),
                byteLimit: UInt64(maximumIndexBytes), isCancelled: { Task.isCancelled || sequence?.isCancelled() == true })
        } catch FileSnapshotReadError.tooLarge {
            throw Failure.indexLimit
        }
    }

    private static func inspect(_ inputs: [Input], sequence: GitSequenceCancellation? = nil) async throws -> Binding {
        guard let root = inputs.first?.file.root else { throw Failure.unsupported }
        func read(_ args: [String], accepted: Set<Int32> = [0]) async throws -> GitResult {
            try await git(args, in: root, accepted: accepted, sequence: sequence)
        }
        let dirty = try await read(["ls-files", "--unmerged", "-z"])
        guard dirty.stdoutData.isEmpty else { throw Failure.unsupported }
        let rootPath = try line(await read(["rev-parse", "--show-toplevel"]).stdoutData)
        guard rootPath.utf8.elementsEqual(root.path.utf8), let rootIdentity = FileIdentity(url: root) else {
            throw Failure.checkout
        }
        let gitDir = URL(fileURLWithPath: try line(await read(["rev-parse", "--absolute-git-dir"]).stdoutData))
        guard let repositoryIdentity = FileIdentity(url: gitDir) else { throw Failure.checkout }
        let active = ["MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply", "sequencer"]
        guard active.allSatisfy({ !FileManager.default.fileExists(atPath: gitDir.appendingPathComponent($0).path) }),
              try await read(["rev-parse", "--shared-index-path"]).stdoutData.isEmpty else { throw Failure.unsupported }
        let ref = try line(await read(["symbolic-ref", "-q", "HEAD"]).stdoutData)
        guard ref.hasPrefix("refs/heads/") else { throw Failure.unsupported }
        let head = try objectID(line(await read(["rev-parse", "--verify", "HEAD^{commit}"]).stdoutData))
        let paths = try await read(["rev-parse", "--path-format=absolute", "--git-path", "index", "--git-path", ref, "--git-path", "HEAD"])
        guard paths.stdoutData.last == 10, let names = String(data: paths.stdoutData, encoding: .utf8)?.split(separator: "\n"),
              names.count == 3, names.allSatisfy({ $0.hasPrefix("/") && !$0.contains("\0") && !$0.contains("\r") })
        else { throw Failure.unsupported }
        let indexPath = String(names[0])
        let worker = Task.detached(priority: .userInitiated) {
            try indexSnapshot(at: indexPath, sequence: sequence)
        }
        let snapshot = try await withTaskCancellationHandler { try await worker.value } onCancel: { worker.cancel() }
        var entries: [Entry] = []
        for input in inputs {
            let url = input.file.url
            guard input.file.root == root, url.pathComponents.starts(with: root.pathComponents),
                  url.pathComponents.count > root.pathComponents.count else { throw Failure.checkout }
            let path = url.pathComponents.dropFirst(root.pathComponents.count).joined(separator: "/")
            let entry = try await inspectEntry(path, head: head, in: root, sequence: sequence)
            entries.append(entry)
        }
        let hookConfig = try await read(["config", "--path", "--get", "core.hooksPath"], accepted: [0, 1])
        let hooks: URL
        if hookConfig.exitCode == 0 {
            hooks = URL(fileURLWithPath: try line(hookConfig.stdoutData), relativeTo: root).standardizedFileURL
        } else {
            hooks = URL(fileURLWithPath: try line(await read(["rev-parse", "--path-format=absolute", "--git-path", "hooks"]).stdoutData))
        }
        guard !FileManager.default.isExecutableFile(atPath: hooks.appendingPathComponent("post-index-change").path),
              FileIdentity(url: root) == rootIdentity, FileIdentity(url: gitDir) == repositoryIdentity else { throw Failure.unsupported }
        let finalCheck = Task.detached(priority: .userInitiated) {
            for input in inputs {
                guard sequence?.isCancelled() != true else { throw CancellationError() }
                let file = try ProjectTextFile.snapshot(input.file.url, inside: root, limit: UInt64(ExternalGitHunk.maximumBytes))
                guard file == input.file.snapshot else { throw Failure.stale }
            }
            guard try indexSnapshot(at: indexPath, sequence: sequence) == snapshot else { throw Failure.stale }
        }
        try await withTaskCancellationHandler { try await finalCheck.value } onCancel: { finalCheck.cancel() }
        return Binding(rootIdentity: rootIdentity, repositoryIdentity: repositoryIdentity, root: root,
            indexPath: indexPath, indexSnapshot: snapshot, ref: ref,
            refPath: String(names[1]), headPath: String(names[2]), headOID: head, entries: entries)
    }

    private static func inspectEntry(_ path: String, head: String, in root: URL,
                                     sequence: GitSequenceCancellation?) async throws -> Entry {
        func read(_ arguments: [String]) async throws -> Data {
            try await git(arguments, in: root, sequence: sequence).stdoutData
        }
        let inHead = try await read(["ls-tree", "-z", head, "--", path])
        guard inHead.starts(with: "100644 blob ".utf8) || inHead.starts(with: "100755 blob ".utf8) else { throw Failure.unsupported }
        let flags = try await read(["ls-files", "-v", "-z", "--", path])
        guard flags.elementsEqual("H \(path)\0".utf8) else { throw Failure.flaggedEntry }
        let record = try await read(["ls-files", "--stage", "-z", "--", path])
        guard let tab = record.firstIndex(of: 9), record.last == 0,
              record[(tab + 1)..<(record.endIndex - 1)].elementsEqual(path.utf8),
              let fields = String(data: record[..<tab], encoding: .utf8)?.split(separator: " "),
              fields.count == 3, fields[2] == "0", ["100644", "100755"].contains(fields[0]) else { throw Failure.unsupported }
        let attributes = ["filter", "ident", "working-tree-encoding", "text", "eol"]
        let attr = try await read(["check-attr", "-z"] + attributes + ["--", path])
        let expected = attr.split(separator: 0)
        guard attr.last == 0, expected.count == attributes.count * 3 else { throw Failure.unsupported }
        for (index, key) in attributes.enumerated() {
            let start = index * 3
            guard expected[start].elementsEqual(path.utf8), expected[start+1].elementsEqual(key.utf8),
                  expected[start+2].elementsEqual("unspecified".utf8) || expected[start+2].elementsEqual("unset".utf8)
            else { throw Failure.unsupported }
        }
        return Entry(path: path, mode: String(fields[0]), oid: try objectID(String(fields[1])), attributes: attr)
    }

    static func prepare(_ inputs: [Input]) async throws -> Proposal {
        guard (1...maximumFiles).contains(inputs.count), Set(inputs.map(\.file.url)).count == inputs.count else {
            throw Failure.unsupported
        }
        for input in inputs {
            let size = max(input.before.count, input.after.count)
            if size > ExternalGitHunk.maximumBytes {
                let path = input.file.url.pathComponents.dropFirst(input.file.root.pathComponents.count).joined(separator: "/")
                throw Failure.reviewedVersionTooLarge(path: path, size: size)
            }
            guard FileSnapshot.sha256Hex(input.before) == input.file.baselineSHA256,
                  FileSnapshot.sha256Hex(input.after) == input.file.snapshot.sha256 else {
                throw ExternalGitHunk.Failure.unsupportedText
            }
        }
        let binding = try await inspect(inputs)
        var files: [FileProposal] = []
        for (input, entry) in zip(inputs, binding.entries) {
            let blobSize = try line(await git(["cat-file", "-s", entry.oid], in: binding.root).stdoutData)
            guard let byteCount = Int(blobSize), byteCount >= 0 else { throw ExternalGitHunk.Failure.unsupportedText }
            if byteCount > ExternalGitHunk.maximumBytes {
                throw Failure.indexVersionTooLarge(path: entry.path, size: byteCount)
            }
            let original = try await git(["cat-file", "blob", entry.oid], in: binding.root,
                                         maximum: ExternalGitHunk.maximumBytes).stdoutData
            guard original.count == byteCount else { throw Failure.stale }
            let proposed: Data
            do {
                proposed = try ExternalGitHunk.proposedIndex(for: input.hunks, before: input.before, after: input.after, index: original)
            } catch ExternalGitHunk.Failure.lineLimit(let version, let actualLines) {
                throw Failure.lineLimit(path: entry.path, version: version, actualLines: actualLines)
            }
            let before = String(decoding: original, as: UTF8.self)
            let after = String(decoding: proposed, as: UTF8.self)
            let diff = try TextWorkflowDiff.build(before: before, after: after, isCancelled: { Task.isCancelled }).document
            guard diff.result?.isIdentical == false else { throw ExternalGitHunk.Failure.noChange }
            let request = FileDiffRequest(left: .text(before, name: L10n.string("Aktueller Index")),
                right: .text(after, name: L10n.string("Vorgesehener Index")), options: .init())
            files.append(FileProposal(path: entry.path, proposed: proposed, request: request, diff: diff))
        }
        guard try await inspect(inputs) == binding else { throw Failure.stale }
        return Proposal(binding: binding, files: files)
    }

    @MainActor static func run(_ inputs: [Input], binding: Binding, replacements: [Data]?, undoOIDs: [String]?,
                              coordinator: GitOperationsCoordinator, isCurrent: @escaping @MainActor () -> Bool,
                              completion: @escaping (Result<Undo?, Error>) -> Void) -> GitOperationLease {
        let receipt = Receipt()
        let finished = GitExecutionOutcome.completed(GitResult(exitCode: 0, stdout: "", stderr: ""))
        return coordinator.performExclusive(repository: binding.root, kind: .workingTreeMutation,
            identity: "external-index-block-\(UUID().uuidString)", starter: { finish in
                let sequence = GitSequenceCancellation()
                Task.detached(priority: .userInitiated) {
                    do {
                        guard await isCurrent(), try await inspect(inputs, sequence: sequence) == binding else { throw Failure.stale }
                        var newOIDs: [String] = []
                        if let replacements {
                            for replacement in replacements {
                                let result = try await git(["hash-object", "--no-filters", "--stdin"],
                                    in: binding.root, input: replacement, sequence: sequence)
                                newOIDs.append(try objectID(line(result.stdoutData)))
                            }
                        } else if let undoOIDs { newOIDs = undoOIDs }
                        guard newOIDs.count == binding.entries.count else { throw Failure.unsupported }
                        let objectIDs = newOIDs
                        var record = Data()
                        for (entry, oid) in zip(binding.entries, objectIDs) {
                            record.append(contentsOf: "\(entry.mode) \(oid)\t".utf8)
                            record.append(contentsOf: entry.path.utf8)
                            record.append(0)
                        }
                        let verification = GitSequenceCancellation()
                        let (outcome, submitted) = await withCheckedContinuation { (reply: CheckedContinuation<(GitExecutionOutcome, Bool), Never>) in
                            sequence.add(GitRunner.runHoldingIndexLock(indexPath: binding.indexPath, record: record,
                                headRef: binding.ref, headOID: binding.headOID, headRefPath: binding.refPath,
                                headRefNeedsNoDeref: false, worktreeHeadPath: binding.headPath,
                                headSymbolicTarget: binding.ref, in: binding.root,
                                verificationCancellation: verification, verify: { approve in
                                    Task.detached {
                                        do {
                                            guard await isCurrent(), try await inspect(inputs, sequence: verification) == binding else {
                                                approve(false)
                                                return
                                            }
                                            if let replacements {
                                                for (oid, replacement) in zip(objectIDs, replacements) {
                                                    let result = try await git(["hash-object", "-w", "--no-filters", "--stdin"],
                                                        in: binding.root, input: replacement, sequence: verification)
                                                    guard try objectID(line(result.stdoutData)) == oid else { throw Failure.stale }
                                                }
                                            } else {
                                                for oid in objectIDs {
                                                    _ = try await git(["cat-file", "-e", oid], in: binding.root, sequence: verification)
                                                }
                                            }
                                            approve(await isCurrent())
                                        } catch {
                                            await MainActor.run { receipt.verificationFailure = error }
                                            approve(false)
                                        }
                                    }
                                }, completion: { outcome, submitted in reply.resume(returning: (outcome, submitted)) }))
                        }
                        guard submitted else {
                            if case .cancelled = outcome { throw CancellationError() }
                            if let detail = await Workspace.gitExecutionFailureText(outcome) {
                                throw Failure.command(detail)
                            }
                            // Git stoppt die Verifikation auch bei einem eigenen Fehler.
                            // Ein interner Abbruch darf dessen Ausgabe nicht verdecken.
                            if case .completed(let result) = outcome, !result.ok {
                                let detail = result.stderrForDisplay
                                if !detail.isEmpty { throw Failure.command(detail) }
                            }
                            if sequence.isCancelled() { throw CancellationError() }
                            if let error = await MainActor.run(body: { receipt.verificationFailure }),
                               !(error is CancellationError) { throw error }
                            if case .completed(let result) = outcome, result.ok { throw Failure.stale }
                            throw Failure.unconfirmed
                        }
                        guard case .completed(let result) = outcome, result.ok else { throw Failure.unconfirmed }
                        var undo: Undo?
                        if replacements != nil, let next = try? await inspect(inputs), next.entries.map(\.oid) == objectIDs,
                           next.headOID == binding.headOID, next.ref == binding.ref,
                           next.repositoryIdentity == binding.repositoryIdentity {
                            undo = Undo(binding: next, oldOIDs: binding.entries.map(\.oid))
                        }
                        let final = undo
                        await MainActor.run { receipt.result = .success(final); finish(finished) }
                    } catch {
                        await MainActor.run { receipt.result = .failure(error); finish(finished) }
                    }
                }
                return sequence
            }, completion: { _ in completion(receipt.result ?? .failure(CancellationError())) })
    }
}
