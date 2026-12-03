import Foundation

/// Beschreibt einen angezeigten Textblock für die geprüfte Indexprojektion.
/// Die Zeilenbereiche schließen ihren LF-Umbruch ein.
struct ExternalGitHunk: Equatable, Sendable {
    enum Version: Equatable { case reviewed, index, proposedIndex }
    enum Failure: Error, Equatable {
        case unsupportedText, invalidSelection, ambiguousContext, noChange
        case lineLimit(version: Version, actualLines: Int)
    }

    static let maximumBytes = 256 * 1024
    static let maximumLines = 8192
    let beforeLines: Range<Int>
    let afterLines: Range<Int>

    init(beforeLines: Range<Int>, afterLines: Range<Int>) {
        self.beforeLines = beforeLines
        self.afterLines = afterLines
    }

    init(block: FileDiff.Block, rows: [FileDiff.Row]) throws {
        guard rows.indices.contains(block.firstRowID), rows.indices.contains(block.lastRowID),
              block.firstRowID <= block.lastRowID else { throw Failure.invalidSelection }
        let preceding = rows[..<block.firstRowID].reversed()
        let startBefore = preceding.lazy.compactMap(\.beforeLine).first ?? 0
        let startAfter = preceding.lazy.compactMap(\.afterLine).first ?? 0
        let endBefore = block.beforeLines?.upperBound ?? startBefore
        let endAfter = block.afterLines?.upperBound ?? startAfter
        guard startBefore <= endBefore, startAfter <= endAfter else { throw Failure.invalidSelection }
        beforeLines = startBefore..<endBefore
        afterLines = startAfter..<endAfter
    }

    private struct Text {
        let bytes: Data
        let boundaries: [Int]

        init(_ bytes: Data, version: Version) throws {
            guard bytes.count <= ExternalGitHunk.maximumBytes,
                  !bytes.starts(with: [0xEF, 0xBB, 0xBF]),
                  let decoded = String(data: bytes, encoding: .utf8),
                  !decoded.unicodeScalars.contains(where: { [0, 13, 0x85, 0x2028, 0x2029].contains($0.value) })
            else { throw Failure.unsupportedText }
            self.bytes = bytes
            // Ein abschließender LF-Umbruch erscheint im Diff als letzte Leerzeile.
            let actualLines = bytes.reduce(1) { count, byte in count + (byte == 10 ? 1 : 0) }
            guard actualLines <= ExternalGitHunk.maximumLines else {
                throw Failure.lineLimit(version: version, actualLines: actualLines)
            }
            var positions = [0]
            positions.reserveCapacity(actualLines + 1)
            for (index, byte) in bytes.enumerated() where byte == 10 {
                positions.append(index + 1)
            }
            positions.append(bytes.count)
            boundaries = positions
        }

        func range(_ lines: Range<Int>) throws -> Range<Int> {
            guard boundaries.indices.contains(lines.lowerBound), boundaries.indices.contains(lines.upperBound)
            else { throw Failure.invalidSelection }
            return boundaries[lines.lowerBound]..<boundaries[lines.upperBound]
        }

        func uniqueLocation(of context: Data) -> Int? {
            guard !context.isEmpty else { return nil }
            var result: Int?, last: Int?
            for position in boundaries where position != last {
                last = position
                let end = position + context.count
                guard end <= bytes.count, end == bytes.count || context.last == 10,
                      bytes[position..<end].elementsEqual(context) else { continue }
                guard result == nil else { return nil }
                result = position
            }
            return result
        }
    }

    static func proposedIndex(for hunks: [Self], before: Data, after: Data, index: Data) throws -> Data {
        guard !hunks.isEmpty else { throw Failure.invalidSelection }
        guard (before.last == 10) == (after.last == 10) else { throw Failure.unsupportedText }
        let old = try Text(before, version: .reviewed), new = try Text(after, version: .reviewed)
        let staged = try Text(index, version: .index)
        let matchingIndex = before == index
        let ordered = hunks.sorted { $0.beforeLines.lowerBound < $1.beforeLines.lowerBound }
        var changes: [(target: Range<Int>, replacement: Data)] = []
        var previous: Self?
        for hunk in ordered {
            if let previous {
                guard previous.beforeLines.lowerBound < hunk.beforeLines.lowerBound,
                      previous.beforeLines.upperBound <= hunk.beforeLines.lowerBound,
                      previous.afterLines.lowerBound < hunk.afterLines.lowerBound,
                      previous.afterLines.upperBound <= hunk.afterLines.lowerBound else { throw Failure.invalidSelection }
            }
            let oldRange = try old.range(hunk.beforeLines)
            let newRange = try new.range(hunk.afterLines)
            // Logische Zeilen enthalten den fehlenden Trenner am Dateiende nicht.
            guard !(oldRange.isEmpty && oldRange.lowerBound == before.count && !before.isEmpty && before.last != 10),
                  !(newRange.isEmpty && newRange.lowerBound == after.count && !after.isEmpty && after.last != 10)
            else { throw Failure.unsupportedText }
            let replacement = after[newRange]
            guard !before[oldRange].elementsEqual(replacement) else { throw Failure.noChange }
            let target = matchingIndex ? oldRange : try hunk.locate(oldRange, from: old, in: staged)
            // Alle Anker beziehen sich auf den unveränderten Index. Auch
            // getrennte Quellblöcke können dort kollidieren oder vertauscht sein.
            if let last = changes.last {
                guard last.target.lowerBound < target.lowerBound, last.target.upperBound <= target.lowerBound
                else { throw Failure.ambiguousContext }
            }
            changes.append((target, replacement))
            previous = hunk
        }
        let count = changes.reduce(index.count) { $0 - $1.target.count + $1.replacement.count }
        guard count <= maximumBytes else { throw Failure.unsupportedText }
        var proposed = index
        for change in changes.reversed() {
            proposed.replaceSubrange(change.target, with: change.replacement)
        }
        _ = try Text(proposed, version: .proposedIndex)
        return proposed
    }

    private func locate(_ range: Range<Int>, from old: Text, in staged: Text) throws -> Range<Int> {
        let contextLines = max(0, beforeLines.lowerBound - 3)..<min(old.boundaries.count - 1, beforeLines.upperBound + 3)
        let contextRange = try old.range(contextLines)
        let context = Data(old.bytes[contextRange])
        guard old.uniqueLocation(of: context) == contextRange.lowerBound,
              let position = staged.uniqueLocation(of: context) else { throw Failure.ambiguousContext }
        let start = position + range.lowerBound - contextRange.lowerBound
        return start..<(start + range.count)
    }
}
