import Darwin
import Foundation

enum GitIgnoreFile {
    static func pattern(for change: GitChange) -> Data? {
        guard change.staged == nil, change.unstaged == .untracked,
              let path = change.actionPath, path != ".gitignore",
              !path.hasSuffix("/"),
              path.split(separator: "/", omittingEmptySubsequences: false)
                .allSatisfy({ !$0.isEmpty && $0 != "." && $0 != ".." }),
              !change.rawPath.contains(where: { $0 == 0 || $0 == 10 || $0 == 13 })
        else { return nil }

        // Der führende Schrägstrich bindet die Regel an genau diesen Pfad.
        // Backslashes, Wildcards und Leerzeichen sind hier Teil des Dateinamens.
        var pattern = Data([0x2F])
        for byte in change.rawPath {
            switch byte {
            case 0x5C, 0x2A, 0x3F, 0x5B, 0x20:
                pattern.append(0x5C)
            default:
                break
            }
            pattern.append(byte)
        }
        return pattern
    }

    static func append(_ pattern: Data, in root: URL) throws {
        let target = root.appendingPathComponent(".gitignore")
        let original: (data: Data, snapshot: FileSnapshot)?
        var info = stat()
        if lstat(target.path, &info) == 0 {
            guard info.st_mode & S_IFMT == S_IFREG else { throw POSIXError(.EINVAL) }
            original = try FileSnapshot.read(from: target, byteLimit: 16 * 1024 * 1024)
        } else {
            guard errno == ENOENT else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
            original = nil
        }
        var data = original?.data ?? Data()
        let firstLineEnd = data.firstIndex(of: 10)
        let lineEnding = firstLineEnd.map { $0 > 0 && data[$0 - 1] == 13 } == true
            ? Data([13, 10]) : Data([10])
        if !data.isEmpty, data.last != 10 { data.append(lineEnding) }
        data.append(pattern)
        data.append(lineEnding)

        let prepared = root.appendingPathComponent(".fastra-ignore-\(UUID().uuidString).tmp")
        var preservePreparedFile = false
        defer {
            if !preservePreparedFile { try? FileManager.default.removeItem(at: prepared) }
        }
        try data.write(to: prepared, options: .atomic)
        if let original {
            do {
                _ = try AtomicFileCommit.replaceExisting(
                    at: target, withPreparedFile: prepared, expecting: original.snapshot,
                    replacementContent: FileSnapshot(data: data, at: prepared))
            } catch let failure as AtomicFileCommit.Failure {
                preservePreparedFile = failure.mustPreservePreparedPath
                throw failure
            }
        } else {
            guard renamex_np(prepared.path, target.path, UInt32(RENAME_EXCL)) == 0 else {
                throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
            }
        }
    }
}

extension Workspace {
    @discardableResult
    func gitIgnoreFile(_ change: GitChange) -> GitOperationLease? {
        guard let pattern = GitIgnoreFile.pattern(for: change),
              let path = change.actionPath, let context = currentGitActionContext,
              GitRunner.isAvailable else { return nil }
        let executor = gitOperationsCoordinator.commandExecutor
        let label = L10n.string("Datei in .gitignore aufnehmen")
        let lease = gitOperationsCoordinator.performExclusive(repository: context.root,
            kind: .workingTreeMutation, identity: "ignore-file") { [weak self] finish in
            let cancellation = GitSequenceCancellation()
            func fail(_ message: String) {
                finish(.completed(GitResult(exitCode: 1, stdout: "", stderr: message)))
            }
            cancellation.add(executor.execute(arguments: ["rev-parse", "--show-toplevel"],
                                              in: context.root, outputLimit: .default, policy: .default) { outcome in
                guard !cancellation.isCancelled() else {
                    finish(.cancelled)
                    return
                }
                guard case .completed(let result) = outcome, result.ok else {
                    finish(outcome)
                    return
                }
                guard !result.stdoutWasTruncated, result.stdoutData.last == 10,
                      let rootPath = String(data: result.stdoutData.dropLast(), encoding: .utf8),
                      rootPath.hasPrefix("/") else {
                    fail(L10n.string("Git konnte den Wurzelordner des Repositorys nicht bestimmen."))
                    return
                }
                let root = URL(fileURLWithPath: rootPath, isDirectory: true)
                cancellation.add(executor.execute(arguments: GitStatusParser.arguments
                    + ["--untracked-files=all", "--", path],
                    in: root, outputLimit: .default, policy: .default) { outcome in
                    guard !cancellation.isCancelled() else {
                        finish(.cancelled)
                        return
                    }
                    guard case .completed(let status) = outcome, status.ok else {
                        finish(outcome)
                        return
                    }
                    // Eine veraltete Menüzeile darf keine inzwischen bereitgestellte
                    // oder bereits ignorierte Datei erneut eintragen.
                    guard !status.stdoutWasTruncated,
                          GitStatusParser.parse(status.stdoutData).unstagedChanges.contains(where: {
                              $0.rawPath == change.rawPath && $0.unstaged == .untracked
                          }) else {
                        fail(L10n.format("„%@“ wird von Git nicht mehr als unversionierte Datei angezeigt.", path))
                        return
                    }
                    var policy = GitExecutionPolicy.default
                    // check-ignore akzeptiert den Literal-Modus des GitRunner
                    // nicht. Das ./ schützt einen führenden Doppelpunkt.
                    policy.standardInput = Data("./\(path)\0".utf8)
                    cancellation.add(executor.execute(arguments: ["--no-literal-pathspecs", "check-ignore",
                                                                  "--verbose", "-z", "--stdin"],
                                                      in: root, outputLimit: .default, policy: policy) { outcome in
                        guard !cancellation.isCancelled() else {
                            finish(.cancelled)
                            return
                        }
                        guard case .completed(let match) = outcome,
                              match.ok || match.exitCode == 1 else {
                            finish(outcome)
                            return
                        }
                        if match.ok {
                            let fields = match.stdoutData.split(separator: 0)
                            guard !match.stdoutWasTruncated, fields.count == 4,
                                  fields[2].first == 0x21 else {
                                fail(L10n.format("„%@“ wird von Git nicht mehr als unversionierte Datei angezeigt.", path))
                                return
                            }
                            let source = String(decoding: fields[0], as: UTF8.self)
                            if !source.hasPrefix("/"), source.hasSuffix("/.gitignore") {
                                fail(L10n.format("„%@“ hat Vorrang vor der .gitignore im Repository-Wurzelordner und nimmt „%@“ vom Ignorieren aus.", source, path))
                                return
                            }
                        }
                        DispatchQueue.main.async {
                            guard !cancellation.isCancelled(), let self, context.isCurrent(in: self) else {
                                finish(.cancelled)
                                return
                            }
                            DispatchQueue.global(qos: .userInitiated).async {
                                guard !cancellation.isCancelled() else {
                                    finish(.cancelled)
                                    return
                                }
                                do {
                                    try GitIgnoreFile.append(pattern, in: root)
                                    finish(.completed(GitResult(exitCode: 0, stdout: "", stderr: "")))
                                } catch {
                                    fail(L10n.format(".gitignore konnte nicht geändert werden: %@", error.localizedDescription))
                                }
                            }
                        }
                    })
                })
            })
            return cancellation
        } completion: { [weak self] outcome in
            DispatchQueue.main.async {
                guard let self else { return }
                self.gitRepositoryStore.publishOperations(for: context.root)
                guard context.isCurrent(in: self) else { return }
                self.refreshAfterProjectFileMutation()
                self.refreshOpenGitViews()
                if case .completed(let result) = outcome {
                    if !result.ok { self.gitInteraction.presentGitError(label: label, result: result) }
                } else {
                    self.gitInteraction.presentGitExecutionFailure(label: label, outcome: outcome)
                }
            }
        }
        gitRepositoryStore.publishOperations(for: context.root)
        return lease
    }
}
