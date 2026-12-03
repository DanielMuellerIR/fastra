import Foundation
import Testing
@testable import Fastra

@Test("Die Zeilengrenze benennt die tatsächlich zu lange Fassung")
func externalGitHunkLineLimit() throws {
    let limit = ExternalGitHunk.maximumLines
    let before = (0..<(limit - 2)).map { "line \($0)\n" }.joined()
    let after = before.replacingOccurrences(of: "line 15\n", with: "new row\nline 15\n")
    let index = "staged earlier\n" + before
    let hunk = ExternalGitHunk(beforeLines: 15..<15, afterLines: 15..<16)
    func propose(_ after: String, _ index: String) throws -> Data {
        try ExternalGitHunk.proposedIndex(for: [hunk], before: Data(before.utf8), after: Data(after.utf8),
                                         index: Data(index.utf8))
    }
    #expect(try propose(after, before) == Data(after.utf8))
    let rejected: [(String, String, ExternalGitHunk.Version)] = [
        (after + "\n", before, .reviewed),
        (after, index + "\n", .index),
        (after, index, .proposedIndex)
    ]
    for (work, staged, version) in rejected {
        #expect(throws: ExternalGitHunk.Failure.lineLimit(version: version, actualLines: limit + 1)) {
            try propose(work, staged)
        }
    }
}

@Test("Ein geprüfter Werkzeugblock verändert nur seine Stelle im Index")
func externalGitHunkPreservesIndependentChanges() throws {
    let original = (0..<40).map { "line \($0)\n" }.joined()
    let staged = original.replacingOccurrences(of: "line 1\n", with: "staged earlier\n")
    let before = staged.replacingOccurrences(of: "line 4\n", with: "working tree only\n")
    let after = before.replacingOccurrences(of: "line 15\n", with: "tool picked\n")
        .replacingOccurrences(of: "line 32\n", with: "tool skipped\n")
    guard case .result(let comparison) = FileDiff.compare(left: before, right: after) else {
        Issue.record("Kein vollständiger Diff")
        return
    }
    #expect(comparison.blocks.count == 2)
    let block = try #require(comparison.blocks.first)
    let hunk = try ExternalGitHunk(block: block, rows: comparison.rows)
    let proposal = try ExternalGitHunk.proposedIndex(for: [hunk], before: Data(before.utf8), after: Data(after.utf8), index: Data(staged.utf8))
    #expect(proposal == Data(staged.replacingOccurrences(of: "line 15\n", with: "tool picked\n").utf8))
    let conflict = staged.replacingOccurrences(of: "line 15\n", with: "overlap\n")
    #expect(throws: ExternalGitHunk.Failure.ambiguousContext) {
        try ExternalGitHunk.proposedIndex(for: [hunk], before: Data(before.utf8), after: Data(after.utf8), index: Data(conflict.utf8))
    }
}

@Test("Ein mehrfach vorhandener Anker bestimmt keinen Index-Block")
func externalGitHunkRejectsAmbiguousContext() throws {
    let repeated = "a\nb\nc\nd\ne\nf\ng\n"
    let before = repeated + repeated
    let after = "a\nb\nc\nother\ne\nf\ng\n" + repeated
    let hunk = ExternalGitHunk(beforeLines: 3..<4, afterLines: 3..<4)
    #expect(throws: ExternalGitHunk.Failure.ambiguousContext) {
        try ExternalGitHunk.proposedIndex(for: [hunk], before: Data(before.utf8), after: Data(after.utf8), index: Data(("header\n" + before).utf8))
    }
}

@Test("Bereitstellen verweigert Einfügung und Löschung nach der letzten Zeile ohne LF")
func externalGitHunkRejectsMissingEOFSeparator() throws {
    let short = "first\nlast"
    let long = "first\nlast\nadded"
    for (before, after) in [(short, long), (long, short)] {
        guard case .result(let comparison) = FileDiff.compare(left: before, right: after) else {
            Issue.record("Kein vollständiger Diff")
            return
        }
        let hunk = try ExternalGitHunk(block: #require(comparison.blocks.first), rows: comparison.rows)
        #expect(throws: ExternalGitHunk.Failure.unsupportedText) {
            try ExternalGitHunk.proposedIndex(for: [hunk], before: Data(before.utf8), after: Data(after.utf8),
                                              index: Data(before.utf8))
        }
    }
}

@Test("Einfügung und Löschung werden gemeinsam gegen den ursprünglichen Index geprüft")
func externalGitPairUsesOneIndexBasis() throws {
    let source = (0..<20).map { "Zeile \($0)\n" }.joined()
    let before = source.replacingOccurrences(of: "Zeile 0\n", with: "Nur Arbeitsbaum\n")
    let index = "Vorher bereitgestellt\n" + source
    let first = ExternalGitHunk(beforeLines: 5..<5, afterLines: 5..<6)
    let second = ExternalGitHunk(beforeLines: 8..<10, afterLines: 9..<9)
    let after = before.replacingOccurrences(of: "Zeile 5\n", with: "Einfügung\nZeile 5\n")
        .replacingOccurrences(of: "Zeile 8\nZeile 9\n", with: "")
    let expected = index.replacingOccurrences(of: "Zeile 5\n", with: "Einfügung\nZeile 5\n")
        .replacingOccurrences(of: "Zeile 8\nZeile 9\n", with: "")
    #expect(try ExternalGitHunk.proposedIndex(for: [second, first], before: Data(before.utf8), after: Data(after.utf8),
                                              index: Data(index.utf8)) == Data(expected.utf8))
    #expect(throws: ExternalGitHunk.Failure.invalidSelection) {
        try ExternalGitHunk.proposedIndex(for: [first, first], before: Data(before.utf8), after: Data(after.utf8),
                                           index: Data(index.utf8))
    }
    let conflict = index.replacingOccurrences(of: "Zeile 10\n", with: "Anker geändert\n")
    #expect(throws: ExternalGitHunk.Failure.ambiguousContext) {
        try ExternalGitHunk.proposedIndex(for: [first, second], before: Data(before.utf8), after: Data(after.utf8),
                                           index: Data(conflict.utf8))
    }
}
