use super::{io, Error, Snapshot};
use std::{
    ffi::{CStr, CString},
    fs::{self, File},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{
            ffi::OsStrExt,
            fs::{MetadataExt, OpenOptionsExt},
        },
    },
    path::{Component, Path, PathBuf},
};
fn c_name(name: &Path) -> Result<CString, Error> {
    CString::new(name.as_os_str().as_bytes()).map_err(|_| Error::UnsafeTree("NUL in path"))
}
pub(crate) fn safe_relative(path: &Path) -> Result<(), Error> {
    if path.as_os_str().is_empty()
        || path.to_str().is_none()
        || path
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(Error::UnsafeTree("not a UTF-8 relative path"));
    }
    Ok(())
}
pub(crate) fn directory(path: &Path) -> Result<File, Error> {
    fastra_io::check_runtime_path(path).map_err(io)?;
    let info = fs::symlink_metadata(path).map_err(io)?;
    if !info.is_dir() {
        return Err(Error::UnsafeTree("directory is not a real directory"));
    }
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)
        .map_err(io)?;
    fastra_io::check_runtime_file(&file).map_err(io)?;
    if identity(&file.metadata().map_err(io)?) != identity(&info) {
        return Err(Error::UnsafeTree("directory changed while opening"));
    }
    Ok(file)
}
fn identity(info: &fs::Metadata) -> (u64, u64) {
    (info.dev(), info.ino())
}
pub(super) fn signature_metadata(
    info: &fs::Metadata,
) -> (u64, u64, u64, u32, u64, i64, i64, i64, i64) {
    (
        info.dev(),
        info.ino(),
        info.len(),
        info.mode(),
        info.nlink(),
        info.mtime(),
        info.mtime_nsec(),
        info.ctime(),
        info.ctime_nsec(),
    )
}
pub(super) fn child(parent: &File, name: &Path, dir: bool) -> Result<File, Error> {
    fastra_io::check_runtime_path(
        &std::path::PathBuf::from(format!("/proc/self/fd/{}", parent.as_raw_fd())).join(name),
    )
    .map_err(io)?;
    let name = c_name(name)?;
    let mut before: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe {
        libc::fstatat(
            parent.as_raw_fd(),
            name.as_ptr(),
            &mut before,
            libc::AT_SYMLINK_NOFOLLOW,
        )
    } != 0
    {
        return Err(io(std::io::Error::last_os_error()));
    }
    let required = if dir { libc::S_IFDIR } else { libc::S_IFREG };
    if before.st_mode & libc::S_IFMT != required || !dir && before.st_nlink != 1 {
        return Err(Error::UnsafeTree(
            "symlink, special file or hardlink in output",
        ));
    }
    let flags = libc::O_RDONLY
        | libc::O_CLOEXEC
        | libc::O_NOFOLLOW
        | libc::O_NONBLOCK
        | if dir { libc::O_DIRECTORY } else { 0 };
    let fd = unsafe { libc::openat(parent.as_raw_fd(), name.as_ptr(), flags) };
    if fd < 0 {
        return Err(io(std::io::Error::last_os_error()));
    }
    let file = unsafe { File::from_raw_fd(fd) };
    fastra_io::check_runtime_file(&file).map_err(io)?;
    let info = file.metadata().map_err(io)?;
    if info.dev() != before.st_dev
        || info.ino() != before.st_ino
        || info.mode() & libc::S_IFMT != required
        || !dir && info.nlink() != 1
    {
        return Err(Error::UnsafeTree("output changed while opening"));
    }
    Ok(file)
}
pub(crate) fn output_directory(parent: &File, name: &str) -> Result<File, Error> {
    child(parent, Path::new(name), true)
}
struct DirectoryStream(*mut libc::DIR);
impl Drop for DirectoryStream {
    fn drop(&mut self) {
        unsafe {
            libc::closedir(self.0);
        }
    }
}
pub(super) fn names(directory: &File, limit: usize) -> Result<Vec<PathBuf>, Error> {
    // Ein duplizierter Deskriptor teilt die Leseposition mit dem Original.
    // Jede Prüfung muss wieder beim ersten Verzeichniseintrag beginnen.
    let fd = unsafe {
        libc::openat(
            directory.as_raw_fd(),
            c".".as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC | libc::O_NOFOLLOW,
        )
    };
    if fd < 0 {
        return Err(io(std::io::Error::last_os_error()));
    }
    let stream = unsafe { libc::fdopendir(fd) };
    if stream.is_null() {
        unsafe {
            libc::close(fd);
        }
        return Err(io(std::io::Error::last_os_error()));
    }
    let stream = DirectoryStream(stream);
    let mut names = Vec::new();
    loop {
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
        if names.len() >= limit {
            return Err(Error::Limit("entry count"));
        }
        let name =
            std::str::from_utf8(name).map_err(|_| Error::UnsafeTree("non-UTF-8 output name"))?;
        let name = PathBuf::from(name);
        safe_relative(&name)?;
        names.push(name);
    }
    names.sort();
    Ok(names)
}
pub(crate) fn rename_no_replace(
    source_parent: &File,
    _prepared: &Handle,
    destination_parent: &File,
    name: &str,
) -> Result<bool, Error> {
    let source =
        CString::new("prepared").map_err(|_| Error::UnsafeTree("invalid adoption source"))?;
    let name = CString::new(name).map_err(|_| Error::UnsafeTree("invalid adoption target"))?;
    let result = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            source_parent.as_raw_fd(),
            source.as_ptr(),
            destination_parent.as_raw_fd(),
            name.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if result == 0 {
        Ok(true)
    } else {
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() == Some(libc::EEXIST) {
            Ok(false)
        } else {
            Err(io(error))
        }
    }
}

pub(crate) type Handle = File;
pub(crate) type Identity = (u64, u64);
pub(crate) fn file_identity(file: &Handle) -> Result<Identity, Error> {
    Ok(identity(&file.metadata().map_err(io)?))
}
pub(crate) fn staging_identity(path: &Path) -> Result<Identity, Error> {
    Ok(identity(&fs::symlink_metadata(path).map_err(io)?))
}
pub(crate) fn staging_valid(path: &Path, expected: Identity) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && identity(&m) == expected)
}
pub(super) fn snapshot(file: &Handle) -> Result<Snapshot, Error> {
    let info = file.metadata().map_err(io)?;
    Ok(Snapshot {
        device: info.dev(),
        len: info.len(),
        signature: signature_metadata(&info),
    })
}
pub(super) type Signature = (u64, u64, u64, u32, u64, i64, i64, i64, i64);
pub(super) fn child_is_directory(source: &Handle, name: &Path) -> Result<bool, Error> {
    let name = c_name(name)?;
    let mut info: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe {
        libc::fstatat(
            source.as_raw_fd(),
            name.as_ptr(),
            &mut info,
            libc::AT_SYMLINK_NOFOLLOW,
        )
    } != 0
    {
        return Err(io(std::io::Error::last_os_error()));
    }
    Ok(info.st_mode & libc::S_IFMT == libc::S_IFDIR)
}
pub(super) fn create_file(path: &Path) -> Result<File, Error> {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(io)
}
pub(crate) fn sync_directory(handle: &Handle) -> std::io::Result<()> {
    handle.sync_all()
}
pub(crate) fn adoption_directory(parent: &Handle) -> Result<Handle, Error> {
    output_directory(parent, "prepared")
}
