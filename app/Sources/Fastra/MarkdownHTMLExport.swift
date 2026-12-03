import AppKit
import Foundation
import UniformTypeIdentifiers

enum MarkdownHTMLExport {
    private static let maximumSourceBytes = 4 * 1024 * 1024
    private static let maximumOutputBytes = 32 * 1024 * 1024

    enum Failure: LocalizedError, Equatable {
        case limit, image, layout
        var errorDescription: String? {
            switch self {
            case .limit: return L10n.string("HTML-Export begrenzt auf 4 MiB Markdown und 32 MiB fertiges HTML.")
            case .image: return L10n.string("Ein enthaltenes Bild ist nicht lokal oder nicht lesbar. Prüfe die Markdown-Vorschau.")
            case .layout: return L10n.string("Die Vorlage für den HTML-Export fehlt im App-Paket.")
            }
        }
    }

    struct Output: Sendable {
        let data: Data
        let imagePaths: [URL]
        let imageIdentities: Set<FileIdentity>
    }

    static func render(_ markdown: String, document: URL?, title: String) throws -> Output {
        guard markdown.utf8.count <= maximumSourceBytes else { throw Failure.limit }
        guard let cssURL = AppResources.bundle.url(forResource: "export", withExtension: "css", subdirectory: "MarkdownVendor")
                ?? AppResources.bundle.url(forResource: "export", withExtension: "css"),
              let css = try? String(contentsOf: cssURL, encoding: .utf8) else { throw Failure.layout }
        let imageSources = try NSRegularExpression(
            pattern: #"<img\b(?:[^"'<>]|"[^"]*"|'[^']*')*>"#, options: [.caseInsensitive]
        )
        let fragment = MarkdownRichText.renderedFragment(markdown: markdown, documentURL: document)
        let anchored = HelpContent.addingHeadingAnchors(to: fragment.html, unique: true)
        let source = anchored as NSString
        let body = NSMutableString(string: anchored)
        var budget = anchored.utf8.count
        var loaded: [String: String] = [:]
        var imageIdentities: Set<FileIdentity> = []
        for tag in imageSources.matches(in: anchored, range: NSRange(location: 0, length: source.length)).reversed() {
            try Task.checkCancellation()
            let original = source.substring(with: tag.range)
            guard let src = MarkdownHTMLAttributes.parse(original).first(where: { $0.name == "src" }) else { continue }
            let prefix = "\(MarkdownPreviewAssets.scheme)://image/"
            guard src.value.hasPrefix(prefix) else { throw Failure.image }
            let token = String(src.value.dropFirst(prefix.count))
            guard let url = fragment.imageURLs[token],
                  let mime = MarkdownPreviewAssets.imageMIMEType(for: url),
                  ["image/png", "image/jpeg", "image/gif", "image/webp"].contains(mime) else { throw Failure.image }
            let replacement: String
            if let cached = loaded[token] {
                replacement = cached
            } else {
                let read: (data: Data, snapshot: FileSnapshot)
                do {
                    read = try FileSnapshot.read(from: url, byteLimit: UInt64(MarkdownPreviewAssets.maximumImageBytes),
                                                 isCancelled: { Task.isCancelled })
                } catch let cancellation as CancellationError {
                    throw cancellation
                } catch FileSnapshotReadError.tooLarge {
                    throw Failure.limit
                } catch {
                    throw Failure.image
                }
                if let identity = read.snapshot.identity { imageIdentities.insert(identity) }
                replacement = "data:\(mime);base64,\(read.data.base64EncodedString())"
                loaded[token] = replacement
            }
            budget += replacement.utf8.count - src.value.utf8.count
            guard budget <= maximumOutputBytes else { throw Failure.limit }
            let range = NSRange(location: tag.range.location + src.valueRange.location, length: src.valueRange.length)
            body.replaceCharacters(in: range, with: replacement)
        }
        let name = MarkdownHTMLWhitelist.escapedText(title) ?? "Markdown"
        let report = """
        <!doctype html>
        <html>
        <head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
        <meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
        <title>\(name)</title><style>\(css)</style>
        </head><body>
        \(body)
        </body></html>

        """
        let data = Data(report.utf8)
        guard data.count <= maximumOutputBytes else { throw Failure.limit }
        return Output(data: data, imagePaths: Array(fragment.imageURLs.values), imageIdentities: imageIdentities)
    }

    @MainActor static func present(in workspace: Workspace) {
        guard let tab = workspace.activeTab, let window = CommandTargeting.documentWindow(for: workspace) else { return }
        if workspace.activeMarkdownIsVisual {
            guard let coordinator = workspace.visualMarkdownEditor else { return }
            coordinator.synchronize { success in
                guard success, workspace.activeTabID == tab.id,
                      let accepted = workspace.activeTab else { return }
                prepare(accepted, in: window, workspace: workspace)
            }
        } else {
            prepare(tab, in: window, workspace: workspace)
        }
    }

    @MainActor private static func prepare(_ tab: EditorTab, in window: NSWindow, workspace: Workspace) {
        let title = (tab.title as NSString).deletingPathExtension
        let url = tab.url
        let source = tab.content
        Task { [weak workspace, weak window] in
            let result = await Task.detached(priority: .userInitiated) { Result { try render(source, document: url, title: title) } }.value
            guard let workspace, let window, window.isVisible,
                  workspace.activeTabID == tab.id, workspace.activeTab?.contentRevision == tab.contentRevision,
                  CommandTargeting.documentWindow(for: workspace) === window, window.attachedSheet == nil else { return }
            switch result {
            case .failure(let error): show(error, in: window)
            case .success(let output):
                save(output, title: title, source: url, identity: tab.diskSnapshot?.identity, in: window)
            }
        }
    }

    @MainActor private static func save(_ output: Output, title: String, source: URL?, identity: FileIdentity?, in window: NSWindow) {
        let panel = NSSavePanel()
        panel.title = L10n.string("Markdown als HTML exportieren…")
        panel.directoryURL = source?.deletingLastPathComponent()
        panel.nameFieldStringValue = title + ".html"
        panel.allowedContentTypes = [.html]
        let protected = output.imagePaths + [source].compactMap { $0 }
        let identities = output.imageIdentities.union([identity].compactMap { $0 })
        panel.beginSheetModal(for: window) { response in
            guard response == .OK, let destination = panel.url else { return }
            Task { [weak window] in
                let result = await Task.detached(priority: .userInitiated) {
                    Result {
                        try DiffExport.writeData(output.data, protecting: protected, to: destination, identities: identities,
                            protectionMessage: L10n.string("Der HTML-Export darf weder Markdown-Quelle noch verwendete Bilder überschreiben."))
                    }
                }.value
                if case .failure(let error) = result, let window, window.isVisible { show(error, in: window) }
            }
        }
    }

    @MainActor private static func show(_ error: Error, in window: NSWindow) {
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = L10n.string("HTML-Export fehlgeschlagen")
        alert.informativeText = error.localizedDescription
        alert.beginSheetModal(for: window)
    }
}
