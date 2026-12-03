import Foundation
import FastraControlProtocol
import Testing
@testable import Fastra

private func specimen() -> [String: Any] {
    [
        "schemaVersion": 1,
        "title": "Commit Review",
        "repository": ["workTree": "/checkout", "gitDirectory": "/checkout/.git",
                       "device": "42", "inode": "7", "objectFormat": "sha1"],
        "commitOID": String(repeating: "a", count: 40),
        "parentOID": NSNull(),
        "files": [["old": NSNull(), "new": ["path": "file.txt", "blobOID": String(repeating: "b", count: 40),
                                            "sha256": String(repeating: "c", count: 64)]]],
        "findings": [["file": 0, "side": "new", "title": "Emoji", "text": "Use the whole glyph",
                      "location": 1, "length": 2]]
    ]
}

@Test("Commit-Review verlangt eine explizite Basis und geprüfte Zeichen")
func commitReviewManifestChecks() throws {
    var payload = specimen()
    let manifest = try CommitReviewManifest.parse(JSONSerialization.data(withJSONObject: payload))
    #expect(manifest.parentOID == nil)
    try manifest.findings[0].selection.validate(in: "x🚀\r\n")
    #expect(throws: ControlFailure.invalidRange) {
        try manifest.findings[0].selection.validate(in: "🚀\r\n")
    }
    payload.removeValue(forKey: "parentOID")
    #expect(throws: ControlFailure.invalidReview) {
        try CommitReviewManifest.parse(JSONSerialization.data(withJSONObject: payload))
    }
}

@Test("Ein Review-Auftrag übernimmt erst eine bestätigte Position")
func commitReviewProtocolFields() throws {
    let request = ControlRequest(operation: "commitReview", path: "/checkout/review.json")
    try request.validate()
    #expect(throws: ControlFailure.invalidRequest) {
        try ControlRequest(operation: "commitReview").validate()
    }
    #expect(ControlProtocol.capabilities.commitReviewSchemaVersion == 1)
    #expect(ControlProtocol.capabilities.operations.contains("explanation"))
}
