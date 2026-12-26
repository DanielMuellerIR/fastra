use super::*;
use std::{
    cmp::Ordering,
    io,
    mem::{size_of, MaybeUninit},
    ops::Deref,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
};
use windows_sys::Win32::{
    Globalization::CompareStringOrdinal,
    Storage::FileSystem::{
        FileBasicInfo, FileIdInfo, GetFileInformationByHandleEx, FILE_ATTRIBUTE_HIDDEN,
        FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_BASIC_INFO,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO, FILE_SHARE_READ,
    },
};

pub(super) struct DirHandle {
    file: File,
    _parents: Vec<File>,
}
impl Deref for DirHandle {
    type Target = File;
    fn deref(&self) -> &File {
        &self.file
    }
}

pub(super) fn absolute(path: &Path) -> io::Result<PathBuf> {
    let path = std::ffi::OsString::from_wide(&wide(path.as_os_str()));
    std::path::absolute(path)
}

pub(super) fn canonical_root(path: &Path) -> Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    };
    // Vor der Kanonisierung halten die geprüften Handles den Originalpfad offen.
    let _directory = open_dir(&absolute)?;
    Ok(fastra_io::canonicalize_local(&absolute)?)
}

fn wide(path: &OsStr) -> Vec<u16> {
    path.encode_wide()
        .map(|u| {
            if u == u16::from(b'/') {
                u16::from(b'\\')
            } else {
                u
            }
        })
        .collect()
}

fn ordinal(left: &[u16], right: &[u16]) -> Ordering {
    if left.is_empty() || right.is_empty() {
        return left.len().cmp(&right.len());
    }
    match unsafe {
        CompareStringOrdinal(
            left.as_ptr(),
            left.len() as i32,
            right.as_ptr(),
            right.len() as i32,
            1,
        )
    } {
        1 => Ordering::Less,
        2 => Ordering::Equal,
        3 => Ordering::Greater,
        _ => left.cmp(right),
    }
}
pub(super) struct PathKey {
    name: Vec<u16>,
    pub(super) id: FileId,
}
pub(super) fn path_key(path: &Path, file: &File) -> io::Result<PathKey> {
    // Die geprüften Vorfahren sind geöffnet. Die kanonische Form vereinheitlicht
    // Laufwerks- und \\?\-Präfixe sowie lange Pfade für die Dublettenprüfung.
    Ok(PathKey {
        name: wide(fastra_io::canonicalize_local(path)?.as_os_str()),
        id: file_id(file)?,
    })
}

impl Ord for PathKey {
    fn cmp(&self, other: &Self) -> Ordering {
        // NTFS erlaubt unterschiedliche Dateien mit gleicher Schreibweise nach Case-Folding.
        ordinal(&self.name, &other.name).then_with(|| self.id.cmp(&other.id))
    }
}
impl PartialOrd for PathKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for PathKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for PathKey {}

pub(super) fn starts_with(path: &Path, base: &Path) -> bool {
    let mut parts = path.components();
    base.components().all(|wanted| {
        parts.next().is_some_and(|part| {
            ordinal(&wide(part.as_os_str()), &wide(wanted.as_os_str())) == Ordering::Equal
        })
    })
}

pub(super) fn selected_prefix(root: &Path, path: &Path, base: &Path, directory: bool) -> bool {
    if path.starts_with(base) {
        return true;
    }
    if !starts_with(path, base) {
        return false;
    }
    let depth = base.components().count();
    let prefix = root.join(path.components().take(depth).collect::<PathBuf>());
    let directory = directory || path.components().count() > depth;
    let base = root.join(base);
    // Bei abweichender Schreibung entscheidet das tatsächlich aufgelöste Objekt.
    let identify = |path: &Path| -> Result<_> {
        if directory {
            let directory = open_dir(path)?;
            Ok(file_id(&directory)?)
        } else {
            let _parent = open_dir(path.parent().ok_or(Error::InvalidRoots)?)?;
            Ok(file_id(&open_regular(path)?)?)
        }
    };
    matches!((identify(&prefix), identify(&base)), (Ok(a), Ok(b)) if a == b)
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(super) struct FileId(u64, [u8; 16]);

fn file_id(file: &File) -> io::Result<FileId> {
    let mut id = MaybeUninit::<FILE_ID_INFO>::uninit();
    if unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileIdInfo,
            id.as_mut_ptr().cast(),
            size_of::<FILE_ID_INFO>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let id = unsafe { id.assume_init() };
    Ok(FileId(id.VolumeSerialNumber, id.FileId.Identifier))
}

impl FileId {
    pub(super) fn matches_snapshot(&self, identity: fastra_io::FileIdentity) -> bool {
        let Self(volume, id) = self;
        identity.device == *volume && id[..8] == identity.inode.to_le_bytes() && id[8..] == [0; 8]
    }
}
#[derive(Debug, Eq, PartialEq)]
pub(super) struct Stamp {
    pub(super) id: FileId,
    modified: i64,
    changed: i64,
}
pub(super) fn stamp(file: &File) -> Result<Stamp> {
    let mut basic = MaybeUninit::<FILE_BASIC_INFO>::uninit();
    let handle = file.as_raw_handle();
    if unsafe {
        GetFileInformationByHandleEx(
            handle,
            FileBasicInfo,
            basic.as_mut_ptr().cast(),
            size_of::<FILE_BASIC_INFO>() as u32,
        ) == 0
    } {
        return Err(io::Error::last_os_error().into());
    }
    let basic = unsafe { basic.assume_init() };
    Ok(Stamp {
        id: file_id(file)?,
        modified: basic.LastWriteTime,
        changed: basic.ChangeTime,
    })
}
fn open(path: &Path, directory: bool) -> io::Result<File> {
    let file = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let meta = file.metadata()?;
    if if directory {
        !meta.is_dir() || is_reparse(&meta)
    } else {
        !regular(&meta)
    } {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Reparse point or wrong file type",
        ));
    }
    Ok(file)
}

pub(super) fn open_dir(path: &Path) -> Result<DirHandle> {
    if !path.is_absolute() {
        return Err(Error::InvalidRoots);
    }
    let mut current = PathBuf::new();
    let mut parents = Vec::new();
    for part in path.components() {
        current.push(part.as_os_str());
        match part {
            Component::Prefix(_) => {}
            Component::RootDir | Component::Normal(_) => parents.push(open(&current, true)?),
            _ => return Err(Error::InvalidRoots),
        }
    }
    let file = parents.pop().ok_or(Error::InvalidRoots)?;
    Ok(DirHandle {
        file,
        _parents: parents,
    })
}

pub(super) fn open_regular(path: &Path) -> io::Result<File> {
    open(path, false)
}
fn is_reparse(meta: &Metadata) -> bool {
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}
pub(super) fn reparse(entry: &fs::DirEntry) -> io::Result<bool> {
    Ok(is_reparse(&entry.metadata()?))
}
pub(super) fn regular(meta: &Metadata) -> bool {
    meta.is_file() && !is_reparse(meta)
}
pub(super) fn hidden(entry: &fs::DirEntry) -> bool {
    entry.file_name().encode_wide().next() == Some(u16::from(b'.'))
        || entry
            .metadata()
            .is_ok_and(|m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0)
}
pub(super) fn writable(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if is_reparse(&meta) || !meta.is_dir() && meta.file_attributes() & FILE_ATTRIBUTE_READONLY != 0
    {
        return false;
    }
    // Die ACL-Prüfung beim atomaren Ersetzen erfolgt über das Transaktions-Backend.
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_fold_collision_keeps_distinct_ntfs_ids() {
        let key = |name, id| PathKey {
            name: wide(OsStr::new(name)),
            id: FileId(7, [id; 16]),
        };
        let mut keys = std::collections::BTreeSet::new();
        assert!(keys.insert(key("A.txt", 1)));
        assert!(!keys.insert(key("a.txt", 1)));
        assert!(keys.insert(key("a.txt", 2)));
    }

    #[test]
    fn selection_is_case_insensitive_and_component_bound() {
        assert!(starts_with(
            Path::new("Src\\Long.txt"),
            Path::new("src/long.TXT")
        ));
        assert!(!starts_with(
            Path::new("Src\\Long.txt"),
            Path::new("src/long")
        ));
    }
}
