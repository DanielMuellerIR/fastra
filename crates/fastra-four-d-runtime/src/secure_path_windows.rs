use std::{
    fs::{File, Metadata, OpenOptions},
    io,
    mem::{size_of, MaybeUninit},
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Component, Path, PathBuf},
};
use windows_sys::Win32::Storage::FileSystem::{
    FileBasicInfo, FileIdInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
    BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_REPARSE_POINT, FILE_BASIC_INFO,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO, FILE_READ_ATTRIBUTES,
    FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TRAVERSE, SYNCHRONIZE,
};

pub(crate) fn reparse(meta: &Metadata) -> bool {
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

pub(crate) fn open_one(path: &Path, directory: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    if directory {
        // Normale Benutzer dürfen Vorfahren wie C:\Users traversieren, aber nicht immer auflisten.
        options
            .access_mode(FILE_READ_ATTRIBUTES | FILE_TRAVERSE | SYNCHRONIZE)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    } else {
        options.read(true).share_mode(FILE_SHARE_READ);
    }
    let file = options
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    let m = file.metadata()?;
    if reparse(&m) || if directory { !m.is_dir() } else { !m.is_file() } {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Reparse point or wrong file type",
        ));
    }
    Ok(file)
}

pub(crate) fn open_chain(path: &Path, directory: bool) -> io::Result<(Vec<File>, File)> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "Absolute local path required");
    if !path.is_absolute() {
        return Err(invalid());
    }
    let mut parents = Vec::new();
    let mut current = PathBuf::new();
    let mut parts = path.components().peekable();
    while let Some(part) = parts.next() {
        current.push(part.as_os_str());
        match part {
            Component::Prefix(prefix)
                if matches!(
                    prefix.kind(),
                    std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_)
                ) =>
            {
                ()
            }
            Component::RootDir | Component::Normal(_) => {
                if parts.peek().is_none() {
                    return Ok((parents, open_one(&current, directory)?));
                }
                // Ein Handle ohne Schreib-/Löschfreigabe hält den Pfad zum nächsten Element stabil.
                parents.push(open_one(&current, true)?);
            }
            _ => return Err(invalid()),
        }
    }
    Err(invalid())
}

pub fn open_path(path: &Path, directory: bool) -> Result<File, String> {
    open_chain(path, directory)
        .map(|(_, file)| file)
        .map_err(|error| error.to_string())
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Fingerprint {
    pub(crate) identity: (u64, u64),
    pub(crate) len: u64,
    pub(crate) attributes: u32,
    pub(crate) changed: i64,
    pub(crate) modified: i64,
}

pub(crate) fn fingerprint(file: &File) -> io::Result<Fingerprint> {
    let mut info = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    let mut basic = MaybeUninit::<FILE_BASIC_INFO>::uninit();
    let mut id = MaybeUninit::<FILE_ID_INFO>::uninit();
    let handle = file.as_raw_handle();
    if unsafe {
        GetFileInformationByHandle(handle, info.as_mut_ptr()) == 0
            || GetFileInformationByHandleEx(
                handle,
                FileIdInfo,
                id.as_mut_ptr().cast(),
                size_of::<FILE_ID_INFO>() as u32,
            ) == 0
            || GetFileInformationByHandleEx(
                handle,
                FileBasicInfo,
                basic.as_mut_ptr().cast(),
                size_of::<FILE_BASIC_INFO>() as u32,
            ) == 0
    } {
        return Err(io::Error::last_os_error());
    }
    let info = unsafe { info.assume_init() };
    let basic = unsafe { basic.assume_init() };
    let id = unsafe { id.assume_init() };
    let bytes = id.FileId.Identifier;
    // NTFS verwendet wie bei fastra_io nur die untere Hälfte der Datei-ID.
    if bytes[8..] != [0; 8] || bytes[..8] == [0; 8] {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Unsupported file ID",
        ));
    }
    Ok(Fingerprint {
        identity: (
            id.VolumeSerialNumber,
            u64::from_le_bytes(bytes[..8].try_into().unwrap()),
        ),
        len: (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow),
        attributes: basic.FileAttributes,
        changed: basic.ChangeTime,
        modified: basic.LastWriteTime,
    })
}

#[cfg(test)]
#[test]
fn fingerprint_uses_the_snapshot_file_identity() {
    let dir = tempfile::tempdir_in(".").unwrap();
    let path = dir.path().join("Probe.4dm");
    std::fs::write(&path, "test").unwrap();
    let file = open_one(&path, false).unwrap();
    let id = fastra_io::file_identity(&file).unwrap();
    assert_eq!(fingerprint(&file).unwrap().identity, (id.device, id.inode));
}
