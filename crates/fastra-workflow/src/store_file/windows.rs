use crate::{new_id, Error};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    mem::{offset_of, size_of, MaybeUninit},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::{Component, Path, PathBuf},
};
use windows_sys::Win32::{
    Foundation::GENERIC_WRITE,
    Storage::FileSystem::{
        FileDispositionInfoEx, FileRenameInfoEx, FlushFileBuffers, GetFileInformationByHandle,
        LockFileEx, SetFileInformationByHandle, UnlockFileEx, BY_HANDLE_FILE_INFORMATION, DELETE,
        FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_FLAG_DELETE,
        FILE_DISPOSITION_FLAG_POSIX_SEMANTICS, FILE_DISPOSITION_INFO_EX,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
        FILE_RENAME_INFO, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TRAVERSE,
        LOCKFILE_EXCLUSIVE_LOCK, LOCKFILE_FAIL_IMMEDIATELY,
    },
    System::IO::OVERLAPPED,
};

pub(crate) struct PrivateStore {
    dir: PathBuf,
    // Ohne FILE_SHARE_DELETE können die geprüften Vorfahren nicht umbenannt werden.
    _ancestors: Vec<File>,
    max_bytes: usize,
}

fn options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    options
}

fn safe(file: &File, directory: bool) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut info = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let info = unsafe { info.assume_init() };
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || (info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0) != directory
        || !directory && info.nNumberOfLinks != 1
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Unsafe private store entry",
        ));
    }
    Ok(info)
}

const BACKUP_PREFIX: &str = ".library-backup-";

fn file_identity(file: &File) -> io::Result<String> {
    let info = safe(file, false)?;
    Ok(format!(
        "{:08x}{:08x}{:08x}",
        info.dwVolumeSerialNumber, info.nFileIndexHigh, info.nFileIndexLow
    ))
}

fn publish(file: &File, destination: &Path) -> io::Result<()> {
    let name: Vec<_> = destination.as_os_str().encode_wide().collect();
    let name_bytes = name.len() * size_of::<u16>();
    let size = (offset_of!(FILE_RENAME_INFO, FileName) + name_bytes + size_of::<u16>())
        .max(size_of::<FILE_RENAME_INFO>());
    let mut buffer = vec![0usize; size.div_ceil(size_of::<usize>())];
    let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    // Der UTF-16-Name läuft direkt hinter dem ausgerichteten Win32-Header weiter.
    unsafe {
        // Weder die Veröffentlichung noch ein Rollback darf einen fremden Namen ersetzen.
        (*info).Anonymous.Flags = 0;
        (*info).FileNameLength = name_bytes as u32;
        let filename = info
            .cast::<u8>()
            .add(offset_of!(FILE_RENAME_INFO, FileName))
            .cast::<u16>();
        std::ptr::copy_nonoverlapping(name.as_ptr(), filename, name.len());
        if SetFileInformationByHandle(
            file.as_raw_handle(),
            FileRenameInfoEx,
            info.cast(),
            size as u32,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

fn discard(file: &File) -> io::Result<()> {
    let info = FILE_DISPOSITION_INFO_EX {
        Flags: FILE_DISPOSITION_FLAG_DELETE | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS,
    };
    if unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfoEx,
            (&raw const info).cast(),
            size_of::<FILE_DISPOSITION_INFO_EX>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(crate) fn directory_handle(path: &Path) -> io::Result<File> {
    let file = options()
        .access_mode(FILE_READ_ATTRIBUTES | FILE_TRAVERSE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    safe(&file, true)?;
    Ok(file)
}

struct StoreLock {
    file: File,
}
impl Drop for StoreLock {
    fn drop(&mut self) {
        let mut range = OVERLAPPED::default();
        unsafe { UnlockFileEx(self.file.as_raw_handle(), 0, 1, 0, &mut range) };
    }
}

impl PrivateStore {
    pub(crate) fn open(root: &Path, directory: &str, max_bytes: usize) -> Result<Self, Error> {
        if !root.is_absolute() || root.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err(Error::Invalid("configuration directory".into()));
        }
        let dir = std::path::absolute(root.join(directory))?;
        let mut current = PathBuf::new();
        let mut ancestors = Vec::new();
        for part in dir.components() {
            current.push(part.as_os_str());
            match part {
                Component::RootDir => ancestors.push(directory_handle(&current)?),
                Component::Normal(_) => {
                    match fs::create_dir(&current) {
                        Ok(()) => (),
                        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
                        Err(error) => return Err(error.into()),
                    }
                    ancestors.push(directory_handle(&current)?);
                }
                _ => {}
            }
        }
        // Win32-Rename bekommt den erweiterten Pfad, auch oberhalb von MAX_PATH.
        let dir = fs::canonicalize(dir)?;
        Ok(Self {
            dir,
            _ancestors: ancestors,
            max_bytes,
        })
    }

    fn lock(&self) -> Result<StoreLock, Error> {
        let file = options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.dir.join(".lock"))?;
        safe(&file, false)?;
        let mut range = OVERLAPPED::default();
        if unsafe {
            LockFileEx(
                file.as_raw_handle(),
                LOCKFILE_EXCLUSIVE_LOCK | LOCKFILE_FAIL_IMMEDIATELY,
                0,
                1,
                0,
                &mut range,
            )
        } == 0
        {
            return Err(io::Error::last_os_error().into());
        }
        Ok(StoreLock { file })
    }

    fn open_value(path: &Path, movable: bool) -> Result<Option<File>, Error> {
        let mut open = options();
        open.read(true).share_mode(FILE_SHARE_READ);
        if movable {
            open.access_mode(windows_sys::Win32::Foundation::GENERIC_READ | DELETE);
        }
        let file = match open.open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        safe(&file, false)?;
        Ok(Some(file))
    }

    fn current(&self, destination: &Path, movable: bool) -> Result<Option<File>, Error> {
        let current = Self::open_value(destination, movable)?;
        let mut recovery = None;
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            let name = entry.file_name();
            if let Some(id) = name
                .to_str()
                .and_then(|name| name.strip_prefix(BACKUP_PREFIX))
            {
                if id.len() == 24 && id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    if recovery.replace((entry.path(), id.to_owned())).is_some() {
                        return Err(
                            io::Error::other("Multiple workflow library recovery backups").into(),
                        );
                    }
                }
            }
        }
        let Some((backup, published_identity)) = recovery else {
            return Ok(current);
        };
        let previous = Self::open_value(&backup, true)?.ok_or(Error::Stale)?;
        // Der Name der Sicherung bindet sie an die vorbereitete neue Datei.
        // Nach einem Abbruch entscheidet deren NTFS-Identität, ob sie publiziert wurde.
        if let Some(file) = &current {
            if file_identity(file)? != published_identity {
                return Err(io::Error::other(format!(
                    "Workflow store has a competing library and a recovery backup: {}",
                    backup.display()
                ))
                .into());
            }
            discard(&previous)?;
            Ok(current)
        } else {
            publish(&previous, destination)?;
            Ok(Some(previous))
        }
    }

    fn bytes(&self, file: Option<&File>) -> Result<Option<Vec<u8>>, Error> {
        let Some(file) = file else {
            return Ok(None);
        };
        if file.metadata()?.len() > self.max_bytes as u64 {
            return Err(Error::Limit);
        }
        let mut bytes = Vec::new();
        file.take(self.max_bytes as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > self.max_bytes {
            return Err(Error::Limit);
        }
        Ok(Some(bytes))
    }

    pub(crate) fn load_bytes(&self) -> Result<Option<Vec<u8>>, Error> {
        let _lock = self.lock()?;
        let current = self.current(&self.dir.join("library.json"), false)?;
        self.bytes(current.as_ref())
    }

    pub(crate) fn save_bytes(
        &self,
        expected: &Option<Vec<u8>>,
        bytes: &[u8],
        validate_current: impl FnOnce(Option<Vec<u8>>) -> Result<(), Error>,
    ) -> Result<(), Error> {
        if bytes.len() > self.max_bytes {
            return Err(Error::Limit);
        }
        let _lock = self.lock()?;
        let destination = self.dir.join("library.json");
        let current = self.current(&destination, true)?;
        let found = self.bytes(current.as_ref())?;
        if &found != expected {
            return Err(Error::Stale);
        }
        validate_current(found)?;
        let temp = self.dir.join(format!(".library-{}", new_id()?));
        let mut file = options()
            .access_mode(GENERIC_WRITE | DELETE)
            .share_mode(FILE_SHARE_READ)
            .write(true)
            .create_new(true)
            .open(&temp)?;
        let result = (|| {
            file.write_all(bytes)?;
            if unsafe { FlushFileBuffers(file.as_raw_handle()) } == 0 {
                return Err(io::Error::last_os_error().into());
            }
            let published_identity = file_identity(&file)?;
            if let Some(previous) = &current {
                let backup = self
                    .dir
                    .join(format!("{BACKUP_PREFIX}{published_identity}"));
                // Das geprüfte Handle schließt fremde Schreib- und Löschzugriffe
                // aus und bindet die Umbenennung an genau diese Datei.
                safe(previous, false)?;
                publish(previous, &backup)?;
                if let Err(error) = publish(&file, &destination) {
                    if let Err(rollback) = publish(previous, &destination) {
                        return Err(io::Error::other(format!(
                            "{error}; workflow library preserved at {} (restore: {rollback})",
                            backup.display()
                        ))
                        .into());
                    }
                    return Err(error.into());
                }
            } else {
                publish(&file, &destination)?;
            }
            Ok(())
        })();
        if let Err(error) = result {
            // Ein anderer Namenseintrag kann niemals Ziel der Fehlerbereinigung werden.
            if let Err(cleanup) = discard(&file) {
                return Err(io::Error::other(format!(
                    "{error}; temporary file cleanup: {cleanup}"
                ))
                .into());
            }
            return Err(error);
        }
        if let Some(previous) = current {
            discard(&previous).map_err(|error| {
                io::Error::other(format!(
                    "Workflow library published; backup cleanup: {error}"
                ))
            })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_store_rejects_stale_updates_and_keeps_last_version() {
        let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
        let first = PrivateStore::open(root.path(), "store", 100).unwrap();
        let second = PrivateStore::open(root.path(), "store", 100).unwrap();
        let lock = first.lock().unwrap();
        assert!(second.load_bytes().is_err());
        drop(lock);
        let empty = second.load_bytes().unwrap();
        first.save_bytes(&empty, b"one", |_| Ok(())).unwrap();
        assert!(matches!(
            second.save_bytes(&empty, b"stale", |_| Ok(())),
            Err(Error::Stale)
        ));
        let current = second.load_bytes().unwrap();
        second.save_bytes(&current, b"two", |_| Ok(())).unwrap();
        assert_eq!(
            first.load_bytes().unwrap().as_deref(),
            Some(b"two".as_slice())
        );
    }

    #[test]
    fn new_library_does_not_replace_a_competing_writer() {
        let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
        let store = PrivateStore::open(root.path(), "store", 100).unwrap();
        let destination = store.dir.join("library.json");
        assert!(store
            .save_bytes(&None, b"ours", |_| {
                fs::write(&destination, b"foreign")?;
                Ok(())
            })
            .is_err());
        assert_eq!(fs::read(destination).unwrap(), b"foreign");
    }

    #[test]
    fn existing_library_stays_held_and_an_interrupted_move_is_restored() {
        let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
        let store = PrivateStore::open(root.path(), "store", 100).unwrap();
        let destination = store.dir.join("library.json");
        let backup = store.dir.join(format!("{BACKUP_PREFIX}{}", "0".repeat(24)));
        fs::write(&destination, b"old").unwrap();
        store
            .save_bytes(&Some(b"old".to_vec()), b"new", |_| {
                assert!(fs::write(&destination, b"foreign").is_err());
                assert!(fs::rename(&destination, store.dir.join("foreign")).is_err());
                Ok(())
            })
            .unwrap();
        fs::rename(&destination, &backup).unwrap();
        assert_eq!(
            store.load_bytes().unwrap().as_deref(),
            Some(b"new".as_slice())
        );
        assert!(!backup.exists());
    }

    #[test]
    fn backup_cleanup_requires_the_published_file_identity() {
        let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
        let store = PrivateStore::open(root.path(), "store", 100).unwrap();
        let destination = store.dir.join("library.json");
        let staged = store.dir.join("staged");
        fs::write(&staged, b"new").unwrap();
        let id = file_identity(&File::open(&staged).unwrap()).unwrap();
        let backup = store.dir.join(format!("{BACKUP_PREFIX}{id}"));
        fs::write(&backup, b"old").unwrap();
        fs::write(&destination, b"foreign").unwrap();
        assert!(store.load_bytes().is_err());
        assert_eq!(fs::read(&destination).unwrap(), b"foreign");
        assert_eq!(fs::read(&backup).unwrap(), b"old");
        fs::remove_file(&destination).unwrap();
        fs::rename(&staged, &destination).unwrap();
        assert_eq!(
            store.load_bytes().unwrap().as_deref(),
            Some(b"new".as_slice())
        );
        assert!(!backup.exists());
    }

    #[test]
    fn failed_publication_removes_only_the_temporary_file() {
        let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
        let store = PrivateStore::open(root.path(), "store", 100).unwrap();
        let destination = store.dir.join("library.json");
        let error = store.save_bytes(&None, b"one", |_| {
            fs::create_dir(&destination)?;
            Ok(())
        });
        assert!(error.is_err());
        assert!(destination.is_dir());
        assert_eq!(fs::read_dir(&store.dir).unwrap().count(), 2);
    }
}
