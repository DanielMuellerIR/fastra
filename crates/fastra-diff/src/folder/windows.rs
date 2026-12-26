use super::*;
use std::{
    cmp::Ordering,
    fs::{self, OpenOptions},
    mem::{size_of, MaybeUninit},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Component, Prefix},
};
use windows_sys::Win32::{
    Globalization::CompareStringOrdinal,
    Storage::FileSystem::{
        FileBasicInfo, FileIdInfo, GetFileInformationByHandleEx, FILE_ATTRIBUTE_HIDDEN,
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO, FILE_SHARE_READ,
    },
};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Identity(u64, [u8; 16]);

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Version {
    id: Identity,
    directory: bool,
    pub(super) len: u64,
    modified: i64,
    changed: i64,
    attributes: u32,
}
impl Version {
    pub(super) fn dir(&self) -> bool {
        self.directory
    }
}

pub(super) fn version(file: &File) -> Result<Version, Error> {
    let mut id = MaybeUninit::<FILE_ID_INFO>::uninit();
    let mut basic = MaybeUninit::<FILE_BASIC_INFO>::uninit();
    let handle = file.as_raw_handle();
    if unsafe {
        GetFileInformationByHandleEx(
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
        return Err(io(std::io::Error::last_os_error()));
    }
    let id = unsafe { id.assume_init() };
    let basic = unsafe { basic.assume_init() };
    let metadata = file.metadata().map_err(io)?;
    Ok(Version {
        id: Identity(id.VolumeSerialNumber, id.FileId.Identifier),
        directory: metadata.is_dir(),
        len: metadata.len(),
        modified: basic.LastWriteTime,
        changed: basic.ChangeTime,
        attributes: basic.FileAttributes,
    })
}

pub(super) fn same_identity(a: &Version, b: &Version) -> bool {
    a.id == b.id
}

// Windows ordnet relative Pfade ordinal ohne Beachtung der Großschreibung zu.
// Kollisionen in NTFS-Verzeichnissen mit aktivierter Groß-/Kleinschreibung sind mehrdeutig.
#[derive(Clone)]
pub(super) struct Key(Vec<u16>);
impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.0.is_empty() || other.0.is_empty() {
            return self.0.len().cmp(&other.0.len());
        }
        let order = unsafe {
            CompareStringOrdinal(
                self.0.as_ptr(),
                self.0.len() as i32,
                other.0.as_ptr(),
                other.0.len() as i32,
                1,
            )
        };
        match order {
            1 => Ordering::Less,
            2 => Ordering::Equal,
            3 => Ordering::Greater,
            _ => self.0.cmp(&other.0),
        }
    }
}
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Key {}

pub(super) fn key(path: &Path) -> Key {
    Key(path
        .as_os_str()
        .encode_wide()
        .map(|u| if u == b'/' as u16 { b'\\' as u16 } else { u })
        .collect())
}

fn open(path: &Path, directory: bool) -> Result<File, Error> {
    let file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(io)?;
    let metadata = file.metadata().map_err(io)?;
    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || if directory {
            !metadata.is_dir()
        } else {
            !metadata.is_file()
        }
    {
        return Err(Error::Io("reparse point or wrong file type".into()));
    }
    Ok(file)
}

fn open_chain(path: &Path, directory: bool) -> Result<(Vec<File>, File), Error> {
    let mut current = PathBuf::new();
    let mut ancestors = Vec::new();
    let mut parts = path.components().peekable();
    while let Some(part) = parts.next() {
        current.push(part.as_os_str());
        match part {
            Component::Prefix(_) => {}
            Component::RootDir | Component::Normal(_) => {
                if parts.peek().is_none() {
                    return Ok((ancestors, open(&current, directory)?));
                }
                // Ein geprüfter Vorfahr bleibt während des Öffnens seiner Kinder stabil.
                ancestors.push(open(&current, true)?);
            }
            _ => return Err(Error::InvalidRange),
        }
    }
    Err(Error::InvalidRange)
}

fn walk(
    path: &Path,
    prefix: &Path,
    depth: usize,
    limits: FolderLimits,
    cancel: &Cancellation,
    budget: &mut ScanBudget,
    entries: &mut BTreeMap<Key, Entry>,
    visited: &mut BTreeSet<Identity>,
) -> Result<(), Error> {
    cancel.check()?;
    if depth > limits.max_depth {
        return Err(Error::Limit("folder depth"));
    }
    for entry in fs::read_dir(path).map_err(io)? {
        cancel.check()?;
        budget.visited += 1;
        if budget.visited > limits.max_visited {
            return Err(Error::Limit("visited folder entries"));
        }
        let entry = entry.map_err(io)?;
        let name = entry.file_name();
        let metadata = entry.metadata();
        if !limits.include_hidden
            && (name.encode_wide().next() == Some(u16::from(b'.'))
                || metadata
                    .as_ref()
                    .is_ok_and(|m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0))
        {
            continue;
        }
        let relative = prefix.join(name);
        let key = key(&relative);
        let path_bytes = key.0.len() * 2;
        if path_bytes > limits.max_path_bytes || budget.entries >= limits.max_entries {
            return Err(Error::Limit("folder entry or path count"));
        }
        budget.memory += path_bytes * 4 + 512;
        if budget.memory > limits.max_memory_bytes {
            return Err(Error::Limit("folder memory"));
        }
        budget.entries += 1;
        if let Some(item) = entries.get_mut(&key) {
            item.issue = Some("ambiguous case-insensitive relative path".into());
            continue;
        }
        let child = entry.path();
        let mut item = Entry {
            path: relative.clone(),
            version: None,
            issue: None,
        };
        match metadata
            .map_err(io)
            .and_then(|m| {
                if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                    return Err(Error::Io("reparse point is not followed".into()));
                }
                open(&child, m.is_dir())
            })
            .and_then(|file| Ok((version(&file)?, file)))
        {
            Ok((version, handle)) => {
                if version.dir() && !visited.insert(version.id.clone()) {
                    item.issue = Some("directory file ID already visited".into());
                } else {
                    if version.dir() {
                        walk(
                            &child,
                            &relative,
                            depth + 1,
                            limits,
                            cancel,
                            budget,
                            entries,
                            visited,
                        )?;
                    }
                    item.version = Some(version);
                }
                drop(handle);
            }
            Err(error) => item.issue = Some(error.to_string()),
        }
        entries.insert(key, item);
    }
    Ok(())
}

fn canonical_root(path: &Path, original: &Version) -> Result<PathBuf, Error> {
    let canonical = fs::canonicalize(path).map_err(io)?;
    let Some(Component::Prefix(prefix)) = canonical.components().next() else {
        return Err(Error::InvalidRange);
    };
    if !matches!(prefix.kind(), Prefix::VerbatimDisk(_)) {
        return Ok(canonical);
    }
    if canonical.components().any(|part| {
        matches!(part, Component::Normal(name) if matches!(name.encode_wide().last(), Some(32 | 46)))
    }) {
        return Ok(canonical);
    }

    // Nur ein lokaler DOS-Pfad zum selben Verzeichnis darf das Präfix verlieren.
    let mut dos: Vec<_> = canonical.as_os_str().encode_wide().skip(4).collect();
    if (97..=122).contains(&dos[0]) {
        dos[0] -= 32;
    }
    let dos = PathBuf::from(std::ffi::OsString::from_wide(&dos));
    if let Ok((_parents, file)) = open_chain(&dos, true) {
        if same_identity(original, &version(&file)?) {
            return Ok(dos);
        }
    }
    Ok(canonical)
}

pub(super) fn scan(
    path: &Path,
    limits: FolderLimits,
    cancel: &Cancellation,
    budget: &mut ScanBudget,
) -> Result<Tree, Error> {
    let absolute = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir().map_err(io)?.join(path)
    };
    let (_ancestors, handle) = open_chain(&absolute, true)?;
    let version = version(&handle)?;
    let root = canonical_root(&absolute, &version)?;
    let mut entries = BTreeMap::new();
    let mut visited = BTreeSet::from([version.id.clone()]);
    walk(
        &root,
        Path::new(""),
        0,
        limits,
        cancel,
        budget,
        &mut entries,
        &mut visited,
    )?;
    // Eine mehrdeutige Elternzuordnung macht auch ihre bereits gelesenen Nachfahren unsicher.
    let ambiguous: BTreeSet<_> = entries
        .iter()
        .filter(|(_, entry)| {
            entry.issue.as_deref() == Some("ambiguous case-insensitive relative path")
        })
        .map(|(key, _)| key.clone())
        .collect();
    if !ambiguous.is_empty() {
        for entry in entries.values_mut() {
            if entry
                .path
                .ancestors()
                .skip(1)
                .any(|parent| ambiguous.contains(&key(parent)))
            {
                entry.issue = Some("ambiguous case-insensitive ancestor".into());
            }
        }
    }
    Ok(Tree {
        root,
        handle,
        version,
        entries,
    })
}

pub(super) fn open_entry(tree: &Tree, path: &Path, directory: bool) -> Result<File, Error> {
    // Der ursprüngliche Root-Handle hält das Stammobjekt über Vergleich und Validierung offen.
    if !same_identity(&version(&tree.handle)?, &tree.version) {
        return Err(Error::Stale);
    }
    open_chain(&tree.root.join(path), directory).map(|(_, file)| file)
}

pub(super) fn root_version(path: &Path) -> Option<Version> {
    let (_ancestors, file) = open_chain(path, true).ok()?;
    version(&file).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_case_variants_as_one_row() {
        let temp = tempfile::tempdir_in(".").unwrap();
        let left = temp.path().join("l");
        let right = temp.path().join("r");
        fs::create_dir(&left).unwrap();
        fs::create_dir(&right).unwrap();
        fs::write(left.join("Example.TXT"), b"same").unwrap();
        fs::write(right.join("example.txt"), b"same").unwrap();
        let result = compare_folders(
            &left,
            &right,
            FolderLimits::default(),
            &Cancellation::default(),
        )
        .unwrap();
        assert_eq!(result.rows.len(), 1);
        assert_eq!(result.rows[0].status, Status::Identical);
        assert_eq!(result.rows[0].relative_path, Path::new("Example.TXT"));
        assert_eq!(result.rows[0].right_path(), Path::new("example.txt"));
        assert!(matches!(
            result.right_root.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_))
        ));
        assert_eq!(
            fs::canonicalize(&result.right_root).unwrap(),
            fs::canonicalize(&right).unwrap()
        );
        assert!(result.complete());
    }
}
