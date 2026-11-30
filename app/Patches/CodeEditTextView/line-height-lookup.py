#!/usr/bin/env python3
"""Zeilenanfänge für Zeichenindex, Zeilennummer und Y-Koordinate identisch berechnen."""
import hashlib
from pathlib import Path
import sys

path = Path(sys.argv[1]) / 'Sources/CodeEditTextView/TextLineStorage/TextLineStorage.swift'
original = path.read_text()
start = original.index('    public func getLine(atPosition posY: CGFloat)')
end = original.index('    /// Applies a length change', start)
lookup = '''    public func getLine(atPosition posY: CGFloat) -> TextLinePosition? {
        guard posY >= 0 else { return nil }
        guard posY < height else { return last }

        var current = root
        var subtreeOffset = 0
        var subtreeY: CGFloat = 0
        var subtreeIndex = 0
        var preceding: TextLinePosition?
        // Intervallenden können nach Edits um einen Rundungsschritt vom
        // nächsten Zeilenanfang abweichen. Alle drei Suchwege verwenden
        // denselben Anfang. Die letzte dort begonnene Zeile enthält posY.
        while let node = current {
            let lineY = node.lineStartY(subtreeY: subtreeY)
            if posY < lineY {
                current = node.left
            } else {
                let offset = subtreeOffset + node.leftSubtreeOffset
                let index = subtreeIndex + node.leftSubtreeCount
                preceding = TextLinePosition(data: node.data,
                                             range: NSRange(location: offset, length: node.length),
                                             yPos: lineY, height: node.height, index: index)
                subtreeOffset = offset + node.length
                subtreeIndex = index + 1
                subtreeY = lineY + node.height
                current = node.right
            }
        }
        return preceding
    }

'''

source = original
if source[start:end] != lookup:
    if hashlib.sha256(source[start:end].encode()).hexdigest() != 'abbff27baf9a61145df4a9de23d2d8562935c5cef63c7cf7a771831d94f4d82f':
        raise SystemExit('Zeilenhöhensuche: unerwartete Originalfunktion')
    source = source[:start] + lookup + source[end:]

anchor = '// MARK: - Rotations'
helper = '''private extension TextLineStorage.Node {
    func lineStartY(subtreeY: CGFloat) -> CGFloat {
        // Nach dem Entfernen des letzten linken Kindes ist seine Höhe
        // exakt null, selbst wenn in der alten Summe ein Rest steht.
        subtreeY + (left == nil ? 0 : leftSubtreeHeight)
    }
}

'''
edits = [
    (anchor, helper + anchor, 1),
    ('var currentYPosition: CGFloat = root?.leftSubtreeHeight ?? 0',
     'var subtreeY: CGFloat = 0', 2),
    ('var currentIndex: Int = root?.leftSubtreeCount ?? 0\n        while let node = currentNode {',
     'var currentIndex: Int = root?.leftSubtreeCount ?? 0\n        while let node = currentNode {\n'
     '            let currentYPosition = node.lineStartY(subtreeY: subtreeY)', 2),
    ('                currentYPosition = (currentYPosition - node.leftSubtreeHeight) + (node.left?.leftSubtreeHeight ?? 0)\n',
     '', 2),
    ('currentYPosition += node.height + (node.right?.leftSubtreeHeight ?? 0)',
     'subtreeY = currentYPosition + node.height', 2),
]
if helper not in source:
    for old, new, count in edits:
        if source.count(old) != count:
            raise SystemExit('Zeilenhöhensuche: Anker der Index-/Offset-Suche hat sich geändert')
        source = source.replace(old, new)
if original != source:
    path.chmod(path.stat().st_mode | 0o200)
    path.write_text(source)
written = path.read_text()
if (written != source or written.count(lookup) != 1 or written.count(helper) != 1
        or written.count('let currentYPosition = node.lineStartY(subtreeY: subtreeY)') != 2
        or written.count('subtreeY = currentYPosition + node.height') != 2
        or 'currentYPosition - node.leftSubtreeHeight' in written):
    raise SystemExit('Zeilenhöhensuche: Selbstprüfung fehlgeschlagen')
print('changed' if original != source else 'unchanged')
