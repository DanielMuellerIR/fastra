#![cfg(windows)]

use fastra_core::{local_control::Request, Cancellation};
use fastra_io::{
    local_control, markdown_assets, save_target, Error, ReadSnapshot, Snapshot, Transaction,
};
use std::{fs, path::Path, sync::Arc};

fn fixture() -> tempfile::TempDir {
    tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap()
}

#[test]
fn reserved_names_alternate_streams_and_device_paths_are_refused() {
    let root = fixture();
    let cancel = Cancellation::default();
    for name in [
        "NUL.txt",
        "a.txt:stream",
        "aux",
        "LPT¹.png",
        "spaces ",
        "trailing.",
        "x?y",
    ] {
        assert!(
            matches!(
                Snapshot::read(&root.path().join(name), &cancel),
                Err(Error::UnsafePath)
            ),
            "{name}"
        );
    }
    for path in [r"\\server\share\a", r"\\.\C:\a", r"\\?\GLOBALROOT\Device\a"] {
        assert!(
            matches!(
                Snapshot::read(Path::new(path), &cancel),
                Err(Error::UnsafePath)
            ),
            "{path}"
        );
    }
    let ordinary = root.path().join("normal.txt");
    fs::write(&ordinary, b"original").unwrap();
    let verbatim = format!(r"\\?\{}", ordinary.display());
    assert_eq!(
        Snapshot::read(&ordinary, &cancel).unwrap().file_identity(),
        Snapshot::read(Path::new(&verbatim), &cancel)
            .unwrap()
            .file_identity()
    );
}

#[test]
fn read_only_and_hardlinked_inputs_are_readable_but_cannot_be_write_snapshots() {
    let root = fixture();
    let path = root.path().join("original.txt");
    let alias = root.path().join("alias.txt");
    let cancel = Cancellation::default();
    fs::write(&path, b"original").unwrap();
    fs::hard_link(&path, &alias).unwrap();
    assert_eq!(
        ReadSnapshot::read(&path, &cancel).unwrap().file_identity(),
        ReadSnapshot::read(&alias, &cancel).unwrap().file_identity()
    );
    assert!(matches!(
        Snapshot::read(&path, &cancel),
        Err(Error::UnsupportedMetadata)
    ));
    fs::remove_file(alias).unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions.clone()).unwrap();
    assert_eq!(
        ReadSnapshot::read(&path, &cancel).unwrap().bytes(),
        b"original"
    );
    assert!(matches!(
        save_target::Target::capture(&path, &cancel),
        Err(Error::UnsupportedMetadata)
    ));
    permissions.set_readonly(false);
    fs::set_permissions(&path, permissions).unwrap();
}

#[test]
fn local_directory_creation_rejects_junctions_at_any_level() {
    let root = fixture();
    let outside = root.path().join("outside");
    fs::create_dir(&outside).unwrap();
    let junction = root.path().join("junction");
    junction_to(&junction, &outside);
    assert!(fastra_io::open_or_create_local_directory(root.path(), "junction".as_ref()).is_err());
    assert!(fastra_io::open_or_create_local_directory(&junction, "new".as_ref()).is_err());
    assert!(!outside.join("new").exists());
    fs::remove_dir(&junction).unwrap();
}

#[test]
fn final_symlinks_and_intermediate_junctions_cannot_reach_their_target() {
    let root = fixture();
    let outside = root.path().join("outside");
    fs::create_dir(&outside).unwrap();
    let original = outside.join("original.txt");
    fs::write(&original, b"original").unwrap();
    let junction = root.path().join("junction");
    junction_to(&junction, &outside);
    let cancel = Cancellation::default();
    assert!(matches!(
        Snapshot::read(&junction.join("original.txt"), &cancel),
        Err(Error::UnsafePath)
    ));
    assert!(Transaction::save_new_document(&junction.join("new.txt"), b"new", &cancel).is_err());
    assert!(!outside.join("new.txt").exists());
    fs::remove_dir(&junction).unwrap();

    let link = root.path().join("link.txt");
    std::os::windows::fs::symlink_file(&original, &link)
        .expect("Windows test needs Developer Mode or permission to create symbolic links");
    assert!(matches!(
        Snapshot::read(&link, &cancel),
        Err(Error::UnsafePath)
    ));
    assert!(save_target::Target::capture(&link, &cancel).is_err());
    assert_eq!(fs::read(original).unwrap(), b"original");
}

fn junction_to(junction: &Path, target: &Path) {
    use std::{
        io,
        os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
        ptr::null_mut,
    };
    use windows_sys::Win32::{
        Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT},
        System::IO::DeviceIoControl,
    };
    fs::create_dir(junction).unwrap();
    let file = fs::OpenOptions::new()
        .write(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(junction)
        .unwrap();
    let substitute: Vec<u16> = r"\??\"
        .encode_utf16()
        .chain(target.as_os_str().encode_wide())
        .collect();
    let print: Vec<u16> = target.as_os_str().encode_wide().collect();
    let mut reparse = Vec::new();
    reparse.extend(0xA0000003u32.to_le_bytes()); // IO_REPARSE_TAG_MOUNT_POINT
    reparse.extend(((substitute.len() + print.len()) as u16 * 2 + 12).to_le_bytes());
    reparse.extend(0u16.to_le_bytes());
    reparse.extend(0u16.to_le_bytes());
    reparse.extend((substitute.len() as u16 * 2).to_le_bytes());
    reparse.extend(((substitute.len() as u16 + 1) * 2).to_le_bytes());
    reparse.extend((print.len() as u16 * 2).to_le_bytes());
    for unit in substitute.into_iter().chain([0]).chain(print).chain([0]) {
        reparse.extend(unit.to_le_bytes());
    }
    let mut returned = 0;
    let ok = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            0x000900A4,
            reparse.as_ptr().cast(),
            reparse.len() as u32,
            null_mut(),
            0,
            &mut returned,
            null_mut(),
        )
    };
    assert_ne!(
        ok,
        0,
        "could not create fixture junction: {}",
        io::Error::last_os_error()
    );
}

#[test]
fn new_save_is_exclusive_and_markdown_assets_undo_redo_keep_their_ids() {
    let root = fixture();
    let document = root.path().join("document.md");
    let cancel = Cancellation::default();
    let save = save_target::Target::capture(&document, &cancel).unwrap();
    let owner = markdown_assets::Owner {
        document: "document".into(),
        revision: 1,
        generation: 1,
    };
    let plan = markdown_assets::Plan::prepare_at(
        save.clone(),
        owner.clone(),
        vec![markdown_assets::Input {
            extension: "png".into(),
            bytes: Arc::new(vec![10, 20, 30]),
        }],
        &cancel,
    )
    .unwrap();
    let mut receipt = plan.apply(&owner, &cancel).unwrap();
    let image = root.path().join(&receipt.preview()[0].relative);
    let identity = Snapshot::read(&image, &cancel).unwrap().file_identity();
    assert_eq!(save.publish(b"new", &cancel).unwrap().bytes(), b"new");
    assert!(Transaction::save_new_document(&document, b"foreign", &cancel).is_err());
    assert_eq!(fs::read(document).unwrap(), b"new");
    receipt.undo(&owner, &cancel).unwrap();
    assert!(!image.exists());
    receipt.redo(&owner, &cancel).unwrap();
    assert_eq!(
        Snapshot::read(&image, &cancel).unwrap().file_identity(),
        identity
    );
}

#[test]
fn wire_paths_validate_in_the_shared_protocol_and_load_a_local_snapshot() {
    let root = fixture();
    let file = root.path().join("sender.txt");
    fs::write(&file, b"document").unwrap();
    let cancel = Cancellation::default();
    let mut request = Request::new("snapshot", local_control::uuid(), local_control::now());
    request.path = Some(local_control::wire_path(&file).unwrap());
    request.sha256 = Some(local_control::hash(b"document"));
    request.location = Some(0);
    request.length = Some(0);
    request.validate(local_control::now(), false).unwrap();
    assert_eq!(
        &*local_control::load(&request, &cancel).unwrap().text,
        "document"
    );
}

#[test]
fn ntfs_alternate_data_is_never_lost_in_a_write_transaction() {
    let root = fixture();
    let path = root.path().join("document.txt");
    let stream = root.path().join("document.txt:notes");
    fs::write(&path, b"old").unwrap();
    fs::write(&stream, b"do not lose").unwrap();
    let cancel = Cancellation::default();
    assert_eq!(ReadSnapshot::read(&path, &cancel).unwrap().bytes(), b"old");
    assert!(matches!(
        Snapshot::read(&path, &cancel),
        Err(Error::UnsupportedMetadata)
    ));
    assert_eq!(fs::read(stream).unwrap(), b"do not lose");
}
