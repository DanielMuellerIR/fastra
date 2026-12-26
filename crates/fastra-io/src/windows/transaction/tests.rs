use super::*;
use fastra_core::{preview, Limits, SearchMode, SearchRequest};
use std::process::Command;

fn fixture() -> tempfile::TempDir {
    tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap()
}

fn change(path: &Path) -> Change {
    let cancel = Cancellation::default();
    let snapshot = Snapshot::read(path, &cancel).unwrap();
    let request = SearchRequest {
        pattern: "old".into(),
        replacement: "new".into(),
        mode: SearchMode::Literal,
        case_sensitive: true,
        range: None,
    };
    let plan = preview(
        std::str::from_utf8(snapshot.bytes()).unwrap(),
        1,
        2,
        &request,
        Limits::default(),
        &cancel,
    )
    .unwrap();
    Change::from_preview(snapshot, &plan, 1, 2, &[0], &cancel).unwrap()
}

fn files(root: &Path) -> [PathBuf; 2] {
    [root.join("a.txt"), root.join("b.txt")]
}

fn journals(root: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(root)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.unwrap().path();
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(PREFIX)
                .then_some(path)
        })
        .collect()
}

#[test]
fn same_bytes_at_a_new_ntfs_identity_are_stale() {
    let root = fixture();
    let [a, b] = files(root.path());
    std::fs::write(&a, "old").unwrap();
    std::fs::write(&b, "old").unwrap();
    let cancel = Cancellation::default();
    let plan = change(&a);
    let id = plan.snapshot.file_identity();
    assert_eq!(id, crate::file_identity(&File::open(&a).unwrap()).unwrap());
    assert_eq!(id, Snapshot::read(&a, &cancel).unwrap().file_identity());
    assert_ne!(id, Snapshot::read(&b, &cancel).unwrap().file_identity());
    std::fs::rename(&b, &a).unwrap();
    assert!(matches!(
        Transaction::apply(vec![plan], &cancel),
        Err(Error::Stale)
    ));
    assert!(journals(root.path()).is_empty());
}

#[test]
fn locked_preview_source_prevents_all_writes() {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    };
    let root = fixture();
    let [a, b] = files(root.path());
    for path in [&a, &b] {
        std::fs::write(path, "old").unwrap();
    }
    let cancel = Cancellation::default();
    let basis = ReadSnapshot::read(&b, &cancel).unwrap().into_file_basis();
    let writer = std::fs::OpenOptions::new()
        .write(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .open(&b)
        .unwrap();
    let error =
        Transaction::apply_with_read_basis(vec![change(&a)], &[basis], &cancel).unwrap_err();
    assert!(matches!(error, Error::SharingViolation), "{error}");
    assert_eq!(std::fs::read(&a).unwrap(), b"old");
    assert!(journals(root.path()).is_empty());
    drop(writer);
}

#[test]
fn journal_roundtrip_restores_original_ids_and_contents() {
    let root = fixture();
    let [a, b] = files(root.path());
    let cancel = Cancellation::default();
    for path in [&a, &b] {
        std::fs::write(path, "old").unwrap();
    }
    let before = [&a, &b].map(|path| Snapshot::read(path, &cancel).unwrap().file_identity());
    let tx = Transaction::apply(vec![change(&a), change(&b)], &cancel)
        .unwrap()
        .unwrap();
    let location = tx.path().to_owned();
    assert!(Transaction::reopen(&location).is_err());
    assert_eq!(tx.phase(), Phase::Applied);
    assert_eq!(tx.inspect(&cancel).unwrap(), [FileState::Replaced; 2]);
    assert!(tx
        .applied_snapshots(&cancel)
        .unwrap()
        .iter()
        .all(|snapshot| snapshot.bytes() == b"new"));
    drop(tx);
    let mut tx = Transaction::reopen(&location).unwrap();
    let approved = tx.recovery_preview(&cancel).unwrap();
    tx.undo_approved(&approved, &cancel).unwrap();
    assert_eq!(tx.inspect(&cancel).unwrap(), [FileState::Original; 2]);
    for (snapshot, original_id) in tx.restored_snapshots(&cancel).unwrap().iter().zip(before) {
        assert_eq!(snapshot.file_identity(), original_id);
        assert_eq!(snapshot.bytes(), b"old");
    }
    tx.discard(&cancel).unwrap();
    assert!(!location.exists());
}

#[test]
fn apply_cancellation_between_the_two_renames_rolls_back_every_entry() {
    let root = fixture();
    let paths = files(root.path());
    for path in &paths {
        std::fs::write(path, "old").unwrap();
    }
    let cancel = Cancellation::default();
    let mut held = 0;
    let mut published = 0;
    let result = Transaction::apply_inner(
        paths.iter().map(|path| change(path)).collect(),
        &[],
        Purpose::Replace,
        &cancel,
        &mut |point, _, _| match point {
            "original-held" => {
                held += 1;
                if held == 2 {
                    cancel.cancel();
                }
            }
            "published" => published += 1,
            _ => {}
        },
    );
    assert!(matches!(
        result,
        Err(Error::Core(fastra_core::Error::Cancelled))
    ));
    assert_eq!(published, 2);
    for path in paths {
        assert_eq!(std::fs::read(path).unwrap(), b"old");
    }
    assert!(journals(root.path()).is_empty());
}

#[test]
fn undo_cancellation_never_leaves_a_vacant_target() {
    let root = fixture();
    let paths = files(root.path());
    for path in &paths {
        std::fs::write(path, "old").unwrap();
    }
    let cancel = Cancellation::default();
    let mut tx = Transaction::apply(paths.iter().map(|path| change(path)).collect(), &cancel)
        .unwrap()
        .unwrap();
    let result = tx.undo_inner(None, &cancel, &mut |point, _, _| {
        if point == "replacement-held" {
            cancel.cancel();
        }
    });
    assert!(matches!(
        result,
        Err(Error::Core(fastra_core::Error::Cancelled))
    ));
    let retry = Cancellation::default();
    let states = tx.inspect(&retry).unwrap();
    assert!(states.contains(&FileState::Original));
    assert!(states.contains(&FileState::Replaced));
    tx.undo(&retry).unwrap();
    tx.discard(&retry).unwrap();
}

#[test]
fn discard_resumes_after_partial_cleanup_and_rejects_replaced_artifacts() {
    let root = fixture();
    let [a, b] = files(root.path());
    let cancel = Cancellation::default();
    for path in [&a, &b] {
        std::fs::write(path, "old").unwrap();
    }
    let mut tx = Transaction::apply(vec![change(&a), change(&b)], &cancel)
        .unwrap()
        .unwrap();
    tx.undo(&cancel).unwrap();
    let path = tx.path().to_owned();
    tx.journal
        .begin_cleanup(tx.phase, &tx.intent, &tx.manifest)
        .unwrap();
    drop(tx);
    std::fs::remove_file(path.join(stage(0))).unwrap();
    std::fs::remove_file(path.join(backup(0))).unwrap();
    let intact = path.join(backup(1));
    let preserved = path.join("preserved");
    std::fs::rename(&intact, &preserved).unwrap();
    std::fs::write(&intact, "old").unwrap();
    assert!(Transaction::reopen(&path)
        .unwrap()
        .discard(&cancel)
        .is_err());
    assert!(intact.exists());
    std::fs::remove_file(&intact).unwrap();
    std::fs::rename(preserved, intact).unwrap();
    // Auch nach Entfernung der primären Journalmetadaten bleibt das Siegel lesbar.
    for (marker, _) in PHASE_MARKERS {
        std::fs::remove_file(path.join(marker)).unwrap();
    }
    std::fs::remove_file(path.join(INTENT)).unwrap();
    std::fs::remove_file(path.join(LOCK)).unwrap();
    Transaction::reopen(&path)
        .unwrap()
        .discard(&cancel)
        .unwrap();
    assert!(!path.exists());
}

#[test]
fn saved_document_cleanup_resumes_after_each_deletion() {
    let cancel = Cancellation::default();
    let mut deletions = vec![held(0), backup(0)];
    deletions.extend(
        PHASE_MARKERS[..2]
            .iter()
            .map(|(name, _)| OsString::from(*name)),
    );
    deletions.extend([OsString::from(INTENT), OsString::from(LOCK)]);
    for deleted in 0..=deletions.len() {
        let root = fixture();
        let [target, _] = files(root.path());
        std::fs::write(&target, b"old").unwrap();
        let snapshot = Snapshot::read(&target, &cancel).unwrap();
        let tx = Transaction::save_document(snapshot, b"new", &cancel)
            .unwrap()
            .unwrap();
        let path = tx.path().to_owned();
        tx.journal
            .begin_cleanup(tx.phase, &tx.intent, &tx.manifest)
            .unwrap();
        drop(tx);
        for artifact in &deletions[..deleted] {
            std::fs::remove_file(path.join(artifact)).unwrap();
        }
        let tx = Transaction::reopen(&path).unwrap();
        let preview = tx.recovery_preview(&cancel).unwrap();
        assert_eq!(preview.phase(), Phase::Applied);
        assert!(preview.cleanup_only());
        assert!(preview.can_cleanup());
        assert!(!preview.can_restore());
        let file = &preview.files()[0];
        assert_eq!(file.state(), FileState::Replaced);
        assert_eq!(file.current_bytes(), b"new");
        assert_eq!(file.has_original_bytes(), deleted < 2);
        if deleted < 2 {
            assert_eq!(file.original_bytes(), b"old");
        }
        assert_eq!(tx.saved_document_snapshot(&cancel).unwrap().bytes(), b"new");
        tx.finish_document_save(&cancel).unwrap();
        assert_eq!(std::fs::read(target).unwrap(), b"new");
        assert!(!path.exists());
    }
}

#[test]
fn competing_create_in_the_vacant_name_is_preserved() {
    let root = fixture();
    let [a, b] = files(root.path());
    for path in [&a, &b] {
        std::fs::write(path, "old").unwrap();
    }
    let paths = [&a, &b];
    let mut collided = None;
    let cancel = Cancellation::default();
    let error = Transaction::apply_inner(
        vec![change(&a), change(&b)],
        &[],
        Purpose::Replace,
        &cancel,
        &mut |point, index, _| {
            if point == "original-held" {
                std::fs::write(paths[index], b"foreign").unwrap();
                collided = Some(index);
            }
        },
    )
    .unwrap_err();
    let Error::RecoveryRequired(path) = error else {
        panic!("{error}")
    };
    let index = collided.unwrap();
    let mut tx = Transaction::reopen(&path).unwrap();
    assert_eq!(tx.inspect(&cancel).unwrap()[index], FileState::Conflict);
    assert!(tx.recovery_preview(&cancel).is_err());
    assert!(tx.undo(&cancel).is_err());
    assert_eq!(std::fs::read(paths[index]).unwrap(), b"foreign");
    assert_eq!(std::fs::read(paths[1 - index]).unwrap(), b"old");
}

#[test]
fn crash_worker() {
    let Some(root) = std::env::var_os("FASTRA_WIN_IO_CRASH_FIXTURE") else {
        return;
    };
    let point = std::env::var("FASTRA_WIN_IO_CRASH_POINT").unwrap();
    let cancel = Cancellation::default();
    let [a, b] = files(Path::new(&root));
    let mut observe = |label: &str, _: usize, _: &Transaction| {
        if label == point {
            // Der Kindprozess endet ohne Drop. Windows schließt seine Handles.
            std::process::exit(73);
        }
    };
    let mut tx = Transaction::apply_inner(
        vec![change(&a), change(&b)],
        &[],
        Purpose::Replace,
        &cancel,
        &mut observe,
    )
    .unwrap()
    .unwrap();
    tx.undo_inner(None, &cancel, &mut observe).unwrap();
    panic!("crash point not reached");
}

#[test]
fn a_new_process_recovers_partial_apply_and_partial_undo() {
    for point in [
        "prepared",
        "original-held",
        "published",
        "replacement-held",
        "restored",
    ] {
        let root = fixture();
        for path in files(root.path()) {
            std::fs::write(path, "old").unwrap();
        }
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "windows::transaction::tests::crash_worker"])
            .env("FASTRA_WIN_IO_CRASH_FIXTURE", root.path())
            .env("FASTRA_WIN_IO_CRASH_POINT", point)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(73), "{point}");
        let locations = journals(root.path());
        assert_eq!(locations.len(), 1);
        let mut tx = Transaction::reopen(&locations[0]).unwrap();
        let cancel = Cancellation::default();
        let states = tx.inspect(&cancel).unwrap();
        assert!(
            !states.contains(&FileState::Conflict),
            "{point}: {states:?}"
        );
        if matches!(point, "original-held" | "replacement-held") {
            assert!(states.contains(&FileState::Missing), "{point}: {states:?}");
        }
        let approval = tx.recovery_preview(&cancel).unwrap();
        tx.undo_approved(&approval, &cancel).unwrap();
        tx.discard(&cancel).unwrap();
        for path in files(root.path()) {
            assert_eq!(std::fs::read(path).unwrap(), b"old");
        }
        assert!(journals(root.path()).is_empty());
    }
}

#[test]
fn edits_after_recovery_approval_block_every_restore() {
    let root = fixture();
    let [a, b] = files(root.path());
    for path in [&a, &b] {
        std::fs::write(path, "old").unwrap();
    }
    let cancel = Cancellation::default();
    let mut tx = Transaction::apply(vec![change(&a), change(&b)], &cancel)
        .unwrap()
        .unwrap();
    let approved = tx.recovery_preview(&cancel).unwrap();
    std::fs::write(&b, b"foreign").unwrap();
    assert!(tx.undo_approved(&approved, &cancel).is_err());
    assert_eq!(std::fs::read(&a).unwrap(), b"new");
    assert_eq!(std::fs::read(&b).unwrap(), b"foreign");
}
