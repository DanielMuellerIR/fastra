import AppKit
import CoreGraphics
import Foundation

struct Drag: Decodable {
    let source: [CGFloat]
    let target: [CGFloat]
    let hold: Double?
    let pid: Int32
}

guard CommandLine.arguments.count > 1, CGPreflightPostEventAccess() else {
    FileHandle.standardError.write(Data("Tab-Drag benötigt Bedienungshilfen und mindestens eine ready-Datei.\n".utf8))
    exit(2)
}

func post(_ type: CGEventType, at point: CGPoint) {
    CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)?
        .post(tap: .cghidEventTap)
}

for path in CommandLine.arguments.dropFirst() {
    let url = URL(fileURLWithPath: path)
    for _ in 0..<300 where !FileManager.default.fileExists(atPath: path) {
        Thread.sleep(forTimeInterval: 0.05)
    }
    guard let data = try? Data(contentsOf: url),
          let drag = try? JSONDecoder().decode(Drag.self, from: data) else {
        FileHandle.standardError.write(Data("Tab-Drag erhielt keine gültige ready-Datei.\n".utf8))
        exit(2)
    }
    guard drag.source.count == 2, drag.target.count == 2,
          NSWorkspace.shared.frontmostApplication?.processIdentifier == drag.pid else {
        FileHandle.standardError.write(Data("Fastras Testfenster ist nicht im Vordergrund.\n".utf8))
        exit(2)
    }
    let start = CGPoint(x: drag.source[0], y: drag.source[1])
    let end = CGPoint(x: drag.target[0], y: drag.target[1])
    post(.mouseMoved, at: start)
    Thread.sleep(forTimeInterval: 0.08)
    post(.leftMouseDown, at: start)
    for step in 1...25 {
        Thread.sleep(forTimeInterval: 0.02)
        let fraction = CGFloat(step) / 25
        let point = CGPoint(x: start.x + (end.x - start.x) * fraction,
                            y: start.y + (end.y - start.y) * fraction)
        post(.leftMouseDragged, at: point)
    }
    Thread.sleep(forTimeInterval: drag.hold ?? 0.2)
    post(.leftMouseUp, at: end)
}
