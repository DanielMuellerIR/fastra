import Foundation

enum FourDSafeSpacing {
    private struct Symbol {
        let start: Int
        var end: Int
        let value: UInt16
        let protected: Bool
    }

    static func blank(_ value: UInt16) -> Bool { value == 32 || value == 9 }

    static func sqlBoundary(_ line: String, command: String) -> Bool {
        guard line.prefix(command.count).lowercased() == command else { return false }
        let tail = line.dropFirst(command.count)
        guard tail.utf16.first.map(blank) == true else { return false }
        let keyword = tail.drop(while: { $0 == " " || $0 == "\t" })
        guard keyword.prefix(3).lowercased() == "sql" else { return false }
        let remainder = keyword.dropFirst(3)
        return remainder.isEmpty || remainder.hasPrefix("//") || remainder.utf16.first.map(blank) == true
    }

    private static let delimiters = Set("();".utf16)
    private static let operators = Set("+-*/=<>:".utf16)

    private static func canChangeGap(_ symbols: [Symbol], left: Int) -> Bool {
        let a = symbols[left], b = symbols[left + 1]
        if a.protected || b.protected {
            return !a.protected && b.value == 34 && a.value == 61
        }
        let before = left > 0 ? symbols[left - 1] : nil
        let after = left + 2 < symbols.count ? symbols[left + 2] : nil
        if let before, operators.contains(a.value), operators.contains(before.value),
           before.end < a.start { return false }
        if let after, operators.contains(b.value), operators.contains(after.value),
           b.end < after.start { return false }
        let previous = before?.value, next = after?.value
        // Abstand in einem zusammengesetzten Operator, einem Exponenten
        // oder an einer Interprozessvariablen kann die Bedeutung ändern.
        if (operators.contains(a.value) && operators.contains(b.value))
            || (a.value == 62 && previous == 60) || (b.value == 60 && next == 62)
            || ((a.value == 69 || a.value == 101) && (b.value == 43 || b.value == 45))
            || ((a.value == 43 || a.value == 45) && (previous == 69 || previous == 101))
            || a.value == 58 || (b.value == 58 && next != 61) {
            return false
        }
        return delimiters.contains(a.value) || delimiters.contains(b.value)
            || operators.contains(a.value) || operators.contains(b.value)
    }

    static func checkedLine(_ original: String, proposed: String, lineOffset: Int,
                            suffixes: ArraySlice<NSRange>, protected: [NSRange]) throws -> String? {
        let raw = Array(original.utf16)
        let candidate = Array(proposed.utf16)
        var symbols: [Symbol] = []
        var suffixIndex = suffixes.startIndex, protectionIndex = 0
        var position = 0, squareDepth = 0
        while position < raw.count {
            if position & 1023 == 0 { try Task.checkCancellation() }
            let sourcePosition = lineOffset + position
            if suffixIndex < suffixes.endIndex, suffixes[suffixIndex].location == sourcePosition {
                position = NSMaxRange(suffixes[suffixIndex]) - lineOffset
                if !symbols.isEmpty { symbols[symbols.count - 1].end = position }
                suffixIndex += 1
                continue
            }
            while protectionIndex < protected.count, NSMaxRange(protected[protectionIndex]) <= sourcePosition {
                protectionIndex += 1
            }
            let masked = protectionIndex < protected.count && protected[protectionIndex].location <= sourcePosition
            let value = raw[position]
            if !masked && value == 91 { squareDepth += 1 }
            if !blank(value) {
                symbols.append(Symbol(start: position, end: position + 1, value: value,
                                      protected: masked || squareDepth > 0))
            }
            if !masked && value == 93 && squareDepth > 0 { squareDepth -= 1 }
            position += 1
        }
        var positions = candidate.indices.lazy.filter { !blank(candidate[$0]) }.makeIterator()
        if symbols.isEmpty { return positions.next() == nil ? original : nil }
        guard let first = positions.next(), let initial = symbols.first,
              initial.value == candidate[first] else { return nil }
        var output = Array(candidate[..<first])
        output.reserveCapacity(raw.count)
        var copied = initial.start
        var proposedLeft = first
        for index in 0..<(symbols.count - 1) {
            if index & 1023 == 0 { try Task.checkCancellation() }
            let left = symbols[index], right = symbols[index + 1]
            guard let next = positions.next(), right.value == candidate[next] else { return nil }
            if canChangeGap(symbols, left: index) && (left.end != right.start || proposedLeft + 1 != next) {
                output.append(contentsOf: raw[copied..<left.end])
                output.append(contentsOf: candidate[(proposedLeft + 1)..<next])
                copied = right.start
            }
            proposedLeft = next
        }
        guard positions.next() == nil else { return nil }
        output.append(contentsOf: raw[copied...])
        return String(decoding: output, as: UTF16.self)
    }
}
