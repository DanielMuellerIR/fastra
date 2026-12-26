use super::*;
use std::{
    ffi::{CStr, CString, OsString},
    fs,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{
            ffi::{OsStrExt, OsStringExt},
            fs::{MetadataExt, OpenOptionsExt},
        },
    },
};
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Version {
    dev: u64,
    ino: u64,
    pub(super) len: u64,
    mode: u32,
    mtime: i64,
    mtime_ns: i64,
    ctime: i64,
    ctime_ns: i64,
}
impl Version {
    fn read(m: &fs::Metadata) -> Self {
        Self {
            dev: m.dev(),
            ino: m.ino(),
            len: m.len(),
            mode: m.mode(),
            mtime: m.mtime(),
            mtime_ns: m.mtime_nsec(),
            ctime: m.ctime(),
            ctime_ns: m.ctime_nsec(),
        }
    }
    pub(super) fn dir(&self) -> bool {
        self.mode & libc::S_IFMT == libc::S_IFDIR
    }
    fn regular(&self) -> bool {
        self.mode & libc::S_IFMT == libc::S_IFREG
    }
}
fn cpath(path: &Path) -> Result<CString, Error> {
    CString::new(path.as_os_str().as_bytes()).map_err(|_| Error::InvalidRange)
}
fn child(parent: &File, name: &Path, directory: bool) -> Result<File, Error> {
    let name = cpath(name)?;
    let fd = unsafe {
        libc::openat(
            parent.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY
                | libc::O_NOFOLLOW
                | libc::O_CLOEXEC
                | libc::O_NONBLOCK
                | if directory { libc::O_DIRECTORY } else { 0 },
        )
    };
    if fd < 0 {
        return Err(io(std::io::Error::last_os_error()));
    }
    let file = unsafe { File::from_raw_fd(fd) };
    let version = Version::read(&file.metadata().map_err(io)?);
    if directory && !version.dir() || !directory && !version.regular() {
        return Err(Error::Stale);
    }
    Ok(file)
}
struct Directory(*mut libc::DIR);
impl Drop for Directory {
    fn drop(&mut self) {
        unsafe {
            libc::closedir(self.0);
        }
    }
}
fn scan_directory(
    handle: &File,
    prefix: &Path,
    depth: usize,
    limits: FolderLimits,
    cancel: &Cancellation,
    budget: &mut ScanBudget,
    entries: &mut BTreeMap<Vec<u8>, Entry>,
) -> Result<(), Error> {
    cancel.check()?;
    if depth > limits.max_depth {
        return Err(Error::Limit("folder depth"));
    }
    let cloned = unsafe { libc::fcntl(handle.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 0) };
    if cloned < 0 {
        return Err(io(std::io::Error::last_os_error()));
    }
    let stream = unsafe { libc::fdopendir(cloned) };
    if stream.is_null() {
        unsafe {
            libc::close(cloned);
        }
        return Err(io(std::io::Error::last_os_error()));
    }
    let stream = Directory(stream);
    loop {
        cancel.check()?;
        unsafe {
            *libc::__errno_location() = 0;
        }
        let entry = unsafe { libc::readdir(stream.0) };
        if entry.is_null() {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() != Some(0) {
                return Err(io(error));
            }
            break;
        }
        let name = unsafe { CStr::from_ptr((*entry).d_name.as_ptr()) }.to_bytes();
        if name == b"." || name == b".." {
            continue;
        }
        budget.visited = budget
            .visited
            .checked_add(1)
            .ok_or(Error::Limit("visited folder entries"))?;
        if budget.visited > limits.max_visited {
            return Err(Error::Limit("visited folder entries"));
        }
        if !limits.include_hidden && name.starts_with(b".") {
            continue;
        }
        let name = PathBuf::from(OsString::from_vec(name.to_vec()));
        let relative = prefix.join(&name);
        let key = relative.as_os_str().as_bytes().to_vec();
        if key.len() > limits.max_path_bytes || budget.entries >= limits.max_entries {
            return Err(Error::Limit("folder entry or path count"));
        }
        budget.memory = budget
            .memory
            .checked_add(key.len() * 4 + 512)
            .ok_or(Error::Limit("folder memory"))?;
        if budget.memory > limits.max_memory_bytes {
            return Err(Error::Limit("folder memory"));
        }
        budget.entries += 1;
        let cname = cpath(&name)?;
        let mut stat: libc::stat = unsafe { std::mem::zeroed() };
        let ok = unsafe {
            libc::fstatat(
                handle.as_raw_fd(),
                cname.as_ptr(),
                &mut stat,
                libc::AT_SYMLINK_NOFOLLOW,
            )
        } == 0;
        let mut item = Entry {
            path: relative.clone(),
            version: None,
            issue: None,
        };
        if ok {
            let file_kind = stat.st_mode & libc::S_IFMT;
            if file_kind == libc::S_IFDIR || file_kind == libc::S_IFREG {
                match child(handle, &name, file_kind == libc::S_IFDIR) {
                    Ok(opened) => {
                        let version = Version::read(&opened.metadata().map_err(io)?);
                        if version.dev != stat.st_dev || version.ino != stat.st_ino {
                            item.issue = Some("entry changed during enumeration".into());
                        } else {
                            item.version = Some(version);
                            if file_kind == libc::S_IFDIR {
                                scan_directory(
                                    &opened,
                                    &relative,
                                    depth + 1,
                                    limits,
                                    cancel,
                                    budget,
                                    entries,
                                )?;
                            }
                        }
                    }
                    Err(error) => item.issue = Some(error.to_string()),
                }
            } else {
                item.issue = Some("symlink or special file is not followed".into());
            }
        } else {
            item.issue = Some(std::io::Error::last_os_error().to_string());
        }
        entries.insert(key, item);
    }
    Ok(())
}
pub(super) fn scan(
    path: &Path,
    limits: FolderLimits,
    cancel: &Cancellation,
    budget: &mut ScanBudget,
) -> Result<Tree, Error> {
    let root = fs::canonicalize(path).map_err(io)?;
    let handle = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(&root)
        .map_err(io)?;
    let version = Version::read(&handle.metadata().map_err(io)?);
    let mut entries = BTreeMap::new();
    scan_directory(
        &handle,
        Path::new(""),
        0,
        limits,
        cancel,
        budget,
        &mut entries,
    )?;
    Ok(Tree {
        root,
        handle,
        version,
        entries,
    })
}
pub(super) fn open_entry(tree: &Tree, path: &Path, directory: bool) -> Result<File, Error> {
    let components: Vec<_> = path.components().collect();
    let mut parent = tree.handle.try_clone().map_err(io)?;
    for component in &components[..components.len() - 1] {
        parent = child(&parent, Path::new(component.as_os_str()), true)?;
    }
    child(
        &parent,
        Path::new(components[components.len() - 1].as_os_str()),
        directory,
    )
}
pub(super) type Key = Vec<u8>;
pub(super) fn key(path: &Path) -> Key {
    path.as_os_str().as_bytes().to_vec()
}
pub(super) fn version(file: &File) -> Result<Version, Error> {
    Ok(Version::read(&file.metadata().map_err(io)?))
}
pub(super) fn root_version(path: &Path) -> Option<Version> {
    fs::symlink_metadata(path).ok().map(|m| Version::read(&m))
}
pub(super) fn same_identity(a: &Version, b: &Version) -> bool {
    a.dev == b.dev && a.ino == b.ino
}
