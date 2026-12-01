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
old_helper = '''private extension TextLineStorage.Node {
    func lineStartY(subtreeY: CGFloat) -> CGFloat {
        // Nach dem Entfernen des letzten linken Kindes ist seine Höhe
        // exakt null, selbst wenn in der alten Summe ein Rest steht.
        subtreeY + (left == nil ? 0 : leftSubtreeHeight)
    }
}

'''
helper = '''private extension TextLineStorage.Node {
    var safeLeftSubtreeHeight: CGFloat {
        // Leere oder vollständig gefaltete linke Teilbäume dürfen durch
        // Gleitkomma-Auslöschung nie eine negative Höhe oder Restsumme liefern.
        left == nil ? 0 : max(0, leftSubtreeHeight)
    }

    func lineStartY(subtreeY: CGFloat) -> CGFloat {
        subtreeY + safeLeftSubtreeHeight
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
height_edits = [
    ('''                switch nodeAction {
                case .inserted:
                    node.leftSubtreeCount += 1
                case .deleted:
                    node.leftSubtreeCount -= 1
                case .none:
                    break
                }''',
     '''                switch nodeAction {
                case .inserted:
                    node.leftSubtreeCount += 1
                case .deleted:
                    node.leftSubtreeCount -= 1
                case .none:
                    break
                }
                if node.leftSubtreeCount == 0 || node.leftSubtreeHeight < 0 {
                    node.leftSubtreeHeight = 0
                }''', 1),
    ('                nodeY.right?.leftSubtreeHeight += nodeY.leftSubtreeHeight',
     '                nodeY.right?.leftSubtreeHeight = (nodeY.right?.safeLeftSubtreeHeight ?? 0) + nodeY.safeLeftSubtreeHeight', 1),
    ('            nodeY.leftSubtreeHeight = nodeZ.leftSubtreeHeight',
     '            nodeY.leftSubtreeHeight = nodeZ.safeLeftSubtreeHeight', 1),
    ('            nodeY?.leftSubtreeHeight += node.leftSubtreeHeight + node.height',
     '            nodeY?.leftSubtreeHeight = (nodeY?.safeLeftSubtreeHeight ?? 0) + node.safeLeftSubtreeHeight + node.height', 1),
    ('            height: node.height + node.leftSubtreeHeight,',
     '            height: node.height + node.safeLeftSubtreeHeight,', 1),
]
if helper not in source:
    if old_helper in source:
        source = source.replace(old_helper, helper, 1)
    else:
        for old, new, count in edits:
            if source.count(old) != count:
                raise SystemExit('Zeilenhöhensuche: Anker der Index-/Offset-Suche hat sich geändert')
            source = source.replace(old, new)
if 'if node.leftSubtreeCount == 0 || node.leftSubtreeHeight < 0 {' not in source:
    for old, new, count in height_edits:
        if source.count(old) != count:
            raise SystemExit('Zeilenhöhensuche: Anker der Höhen-Normalisierung hat sich geändert')
        source = source.replace(old, new)
if original != source:
    path.chmod(path.stat().st_mode | 0o200)
    path.write_text(source)
written = path.read_text()
if (written != source or written.count(lookup) != 1 or written.count(helper) != 1
        or written.count('let currentYPosition = node.lineStartY(subtreeY: subtreeY)') != 2
        or written.count('subtreeY = currentYPosition + node.height') != 2
        or written.count('if node.leftSubtreeCount == 0 || node.leftSubtreeHeight < 0 {') != 1
        or written.count('nodeY?.leftSubtreeHeight = (nodeY?.safeLeftSubtreeHeight ?? 0) + node.safeLeftSubtreeHeight + node.height') != 1
        or written.count('height: node.height + node.safeLeftSubtreeHeight,') != 1
        or written.count('nodeY.right?.leftSubtreeHeight = (nodeY.right?.safeLeftSubtreeHeight ?? 0) + nodeY.safeLeftSubtreeHeight') != 1
        or written.count('nodeY.leftSubtreeHeight = nodeZ.safeLeftSubtreeHeight') != 1
        or 'currentYPosition - node.leftSubtreeHeight' in written):
    raise SystemExit('Zeilenhöhensuche: Selbstprüfung fehlgeschlagen')
print('changed' if original != source else 'unchanged')
