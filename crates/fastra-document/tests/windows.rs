#![cfg(windows)]

use fastra_core::Cancellation;
use fastra_document::Document;
use std::fs;

#[test]
fn document_and_w3_snapshot_report_the_same_ntfs_identity() {
    let dir = tempfile::tempdir_in(".").unwrap();
    let path = dir.path().join("document.txt");
    fs::write(&path, "text").unwrap();
    let path = std::path::absolute(path).unwrap();
    let cancel = Cancellation::default();
    let snapshot = fastra_io::Snapshot::read(&path, &cancel).unwrap();
    let document = Document::open_hex(&path, &cancel).unwrap();
    assert_eq!(
        document.identity().device(),
        snapshot.file_identity().device
    );
    assert_eq!(document.identity().inode(), snapshot.file_identity().inode);
    assert!(matches!(
        Document::open(&path, None, &cancel).unwrap(),
        Document::Text(_)
    ));
}

#[test]
fn original_junction_is_rejected_for_text_and_hex() {
    let dir = tempfile::tempdir_in(".").unwrap();
    fs::create_dir(dir.path().join("target")).unwrap();
    let target = dir.path().join("target/document.txt");
    fs::write(&target, "text").unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&target)
        .unwrap()
        .set_len(fastra_document::EDITABLE_BYTES as u64 + 1)
        .unwrap();
    let output = std::process::Command::new("cmd.exe")
        .args(["/d", "/c", "mklink", "/J", "junction", "target"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let junction = dir.path().join("junction");
    let path = junction.join("document.txt");
    let cancel = Cancellation::default();
    let text = Document::open(&path, None, &cancel);
    let hex = Document::open_hex(&path, &cancel);
    fs::remove_dir(junction).unwrap();
    assert!(text.is_err());
    assert!(hex.is_err());
}

#[test]
fn readonly_attribute_and_hardlinks_open_without_write_basis() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("document.txt");
    let alias = dir.path().join("alias.txt");
    fs::write(&path, "text").unwrap();
    fs::hard_link(&path, &alias).unwrap();
    let cancel = Cancellation::default();
    let document = Document::open(&path, None, &cancel).unwrap();
    assert!(matches!(document, Document::ReadOnlyText(_)));
    drop(document);
    fs::remove_file(alias).unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions.clone()).unwrap();
    let result = Document::open(&path, None, &cancel);
    permissions.set_readonly(false);
    fs::set_permissions(&path, permissions).unwrap();
    assert!(matches!(result.unwrap(), Document::ReadOnlyText(_)));
}
