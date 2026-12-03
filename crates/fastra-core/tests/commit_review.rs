use fastra_core::commit_review::{Manifest, MAX_FINDINGS};
use fastra_core::Cancellation;
use serde_json::{json, Value};

fn specimen() -> Value {
    json!({
        "schemaVersion": 1,
        "title": "Review fixture",
        "repository": {
            "workTree": "/checkout",
            "gitDirectory": "/checkout/.git",
            "device": "42",
            "inode": "7",
            "objectFormat": "sha1"
        },
        "commitOID": "a".repeat(40),
        "parentOID": null,
        "files": [{
            "old": null,
            "new": {"path": "src/file.txt", "blobOID": "b".repeat(40), "sha256": "c".repeat(64)}
        }],
        "findings": [{"file": 0, "side": "new", "title": "Emoji", "text": "Full character", "location": 1, "length": 2}]
    })
}
fn parse(value: &Value) -> Result<Manifest, fastra_core::local_control::Failure> {
    Manifest::parse(&serde_json::to_vec(value).unwrap())
}
#[test]
fn explicit_empty_side_and_full_ids_are_required() {
    let source = specimen();
    let manifest = parse(&source).unwrap();
    let position = manifest.position(0).unwrap();
    assert_eq!(position.finding, 1);
    assert_eq!(position.path, "src/file.txt");
    assert_eq!(position.parent_oid, None);

    let mut broken = source.clone();
    broken.as_object_mut().unwrap().remove("parentOID");
    assert_eq!(parse(&broken).unwrap_err().code, "invalidReview");
    let mut broken = source.clone();
    broken["files"][0].as_object_mut().unwrap().remove("old");
    assert_eq!(parse(&broken).unwrap_err().code, "invalidReview");
    let mut broken = source.clone();
    broken["files"][0]["new"]["path"] = json!("../outside.txt");
    assert_eq!(parse(&broken).unwrap_err().code, "invalidReview");
    let mut broken = source.clone();
    broken["findings"][0]["side"] = json!("old");
    assert_eq!(parse(&broken).unwrap_err().code, "invalidReview");
    let mut broken = source;
    broken["commitOID"] = json!("1ab4fad");
    assert_eq!(parse(&broken).unwrap_err().code, "invalidReview");
}
#[test]
fn checked_graphemes_and_bounds() {
    let mut source = specimen();
    let cancel = Cancellation::default();
    let content = "x🚀\r\n";
    assert!(parse(&source).unwrap().findings[0]
        .selection()
        .validate(content, &cancel)
        .is_ok());
    source["findings"][0]["location"] = json!(2);
    assert_eq!(
        parse(&source).unwrap().findings[0]
            .selection()
            .validate(content, &cancel)
            .unwrap_err()
            .code,
        "invalidRange"
    );
    source["findings"][0]["length"] = json!(0);
    assert_eq!(parse(&source).unwrap_err().code, "invalidRange");
    let item = specimen()["findings"][0].clone();
    source["findings"] = Value::Array(vec![item; MAX_FINDINGS + 1]);
    assert_eq!(parse(&source).unwrap_err().code, "reviewLimit");
}
