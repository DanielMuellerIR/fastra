import Foundation

/// Art eines Git-Text-Tabs — steuert Rendering und Read-only-Verhalten.
/// `nil` an einem `EditorTab` = normale, editierbare Datei.
enum GitTabKind: Hashable {
    case log      // `git log --graph` — klickbare Commit-Liste
    case diff     // `git diff` — gefärbter Unified-Diff
    case commit   // `git show <hash>` — Commit-Header + gefärbter Diff
}

/// Pure Helfer für die `git log`-Ausgabe.
enum GitLog {
    /// Argumente für einen kompakten, gut lesbaren Verlaufs-Graphen.
    static let arguments = ["log", "--graph", "--oneline", "--decorate", "--all", "-200"]

    static let historySearchLimit = 2000
    static let historySearchOutput = GitOutputLimit(stdoutBytes: 2 * 1024 * 1024, stderrBytes: 64 * 1024)
    static let historySearchPolicy = GitExecutionPolicy(timeout: 15, terminationGracePeriod: 0.5)

    static func historySearchArguments(_ term: String) -> [String] {
        ["--no-pager", "log", "--no-ext-diff", "--no-textconv", "--no-color", "--no-show-signature",
         "--format=%H%d %s", "--max-count=\(historySearchLimit + 1)", "-S" + term, "HEAD", "--"]
    }

    static func historySearchText(_ output: String) -> String {
        let lines = output.split(separator: "\n", omittingEmptySubsequences: true)
        guard !lines.isEmpty else { return L10n.string("Keine Commits berühren diesen Text.") }
        let count = min(lines.count, historySearchLimit)
        var heading = L10n.format("Passende Commits · %ld", count)
        if lines.count > count {
            heading += "\n" + L10n.string("Nur die ersten 2.000 Treffer sind verfügbar. Schränke den Suchtext für weitere Treffer ein.")
        }
        return heading + "\n\n" + lines.prefix(count).joined(separator: "\n")
    }

    /// Extrahiert den Commit-Hash aus einer `git log --graph --oneline`-Zeile.
    /// Solche Zeilen beginnen mit Graph-Zeichen (`* | / \ _ space`), dann folgt
    /// der abgekürzte oder vollständige Hash (7–64 Hex-Zeichen), dann Decorations und Betreff. Der Hash
    /// ist das erste Hex-Token nach den Graph-Zeichen. Zeilen ohne Commit
    /// (reine Graph-Verbindungslinien wie `|/`) liefern `nil`.
    static func commitHash(inLine line: String) -> String? {
        // Führende Graph-/Whitespace-Zeichen überspringen.
        let graphChars = Set("*|/\\_ \t")
        let trimmed = line.drop(while: { graphChars.contains($0) })
        // Erstes Token = Kandidat für den Hash.
        let token = trimmed.prefix(while: { !$0.isWhitespace })
        let hex = Set("0123456789abcdef")
        guard token.count >= 7, token.count <= 64,
              token.allSatisfy({ hex.contains($0) }) else {
            return nil
        }
        return String(token)
    }
}
