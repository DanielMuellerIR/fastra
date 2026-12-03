import Darwin
import Foundation
import FastraControlProtocol

enum ProjectTextFile {
    static func read(_ selected: URL, inside project: URL,
                     limit: UInt64) throws -> (URL, FileLoader.LoadedFile) {
        try withDescriptor(for: selected, inside: project) { url, file in
            (url, try FileLoader.load(descriptor: file, largeFileThreshold: limit,
                                      isCancelled: { Task.isCancelled }))
        }
    }

    static func snapshot(_ selected: URL, inside project: URL, limit: UInt64) throws -> FileSnapshot {
        try withDescriptor(for: selected, inside: project) { canonical, file in
            guard canonical == selected else { throw ControlFailure.stale }
            var info = stat()
            guard fstat(file, &info) == 0 else { throw ControlFailure.source }
            return try FileSnapshot.readSnapshotOnly(descriptor: file, fileStat: info,
                                                     byteLimit: limit, isCancelled: { Task.isCancelled })
        }
    }

    private static func withDescriptor<T>(for selected: URL, inside project: URL,
                                          _ body: (URL, Int32) throws -> T) throws -> T {
        let url = selected.canonicalFileURL
        let root = project.pathComponents
        guard url.pathComponents.count > root.count, url.pathComponents.starts(with: root) else {
            throw ControlFailure.invalidID
        }
        let projectDescriptor = open(project.path, O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC)
        guard projectDescriptor >= 0 else { throw ControlFailure.source }
        defer { close(projectDescriptor) }
        let relative = url.pathComponents.dropFirst(root.count).joined(separator: "/")
        let file = try CodeExplanationPackage.openFile(relative, root: projectDescriptor)
        defer { close(file) }
        return try body(url, file)
    }

    @MainActor static func jump(in workspace: Workspace, to url: URL, snapshot: FileSnapshot,
                                text: String, selection: NSRange,
                                current: @escaping () -> Bool) async -> Bool {
        guard current(), let window = CommandTargeting.documentWindow(for: workspace) else { return false }
        let jump = workspace.beginMatchJump()
        let acceptance = FileLoadAcceptance { [weak workspace] in
            MainActor.assumeIsolated {
                workspace?.isCurrentMatchJump(jump) == true && current()
            }
        }
        let opened = await withCheckedContinuation { continuation in
            workspace.loadFile(at: url, expectedDiskSnapshot: snapshot, acceptance: acceptance) {
                continuation.resume(returning: $0)
            }
        }
        guard opened, acceptance.acceptsResult(), let tab = workspace.activeTab,
              tab.url == url, tab.diskSnapshot == snapshot, !tab.hasUnsavedChanges,
              tab.content.utf8.elementsEqual(text.utf8),
              selection.location <= text.utf16.count, selection.length <= text.utf16.count - selection.location else {
            return false
        }
        let contents = text as NSString
        let start = BufferSearch.endLineColumn(startLine: 1, startColumn: 1,
                                               matchText: contents.substring(to: selection.location))
        let target = contents.substring(with: selection)
        let match = BufferSearch.Match(range: selection, line: start.line, column: start.column,
                                       matchText: target, replacedText: target)
        window.makeKeyAndOrderFront(nil)
        workspace.navigateToMatch(match, requiring: .file(url: url, snapshot: snapshot), generation: jump)
        return true
    }
}
