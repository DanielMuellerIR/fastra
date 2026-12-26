//! Begrenzte Kopie eines 4D-Projekts für den Worker.
use super::*;
#[cfg(unix)]
use std::{
    ffi::OsStr,
    os::{
        fd::AsRawFd,
        unix::{
            ffi::OsStrExt,
            fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
        },
    },
};
const ENTRIES: usize = 16_384;
const TOTAL: u64 = 256 * 1024 * 1024;
const FILE: u64 = 32 * 1024 * 1024;
struct Budget {
    entries: usize,
    bytes: u64,
    // Einmalig auf dem Heap alloziert, damit Rekursionstiefen bis 32 nicht den 2-MiB-Thread-Stack sprengen.
    buffer: Vec<u8>,
}
impl Default for Budget {
    fn default() -> Self {
        Self {
            entries: 0,
            bytes: 0,
            buffer: vec![0u8; 65536],
        }
    }
}
#[cfg(unix)]
fn open_at(parent: &fs::File, name: &OsStr) -> Result<fs::File, Failure> {
    use std::os::fd::FromRawFd;
    let name = std::ffi::CString::new(name.as_bytes()).map_err(io)?;
    let fd = unsafe {
        libc::openat(
            parent.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() == Some(libc::ELOOP) {
            Err(Failure::Internal(Cause::UnsupportedFile))
        } else {
            Err(io(error))
        }
    } else {
        Ok(unsafe { fs::File::from_raw_fd(fd) })
    }
}
#[cfg(unix)]
fn fingerprint(meta: &fs::Metadata) -> (u64, u64, u64, i64, i64) {
    (
        meta.dev(),
        meta.ino(),
        meta.len(),
        meta.ctime(),
        meta.ctime_nsec(),
    )
}
#[cfg(unix)]
fn walk(
    source: &fs::File,
    destination: &Path,
    depth: usize,
    budget: &mut Budget,
    cancel: &Cancellation,
) -> Result<(), Failure> {
    check(cancel)?;
    if depth > 32 {
        return Err(Failure::Internal(Cause::CopyDepth));
    }
    let before = source.metadata().map_err(io)?;
    let mut entries = fs::read_dir(format!("/proc/self/fd/{}", source.as_raw_fd())).map_err(io)?;
    loop {
        check(cancel)?;
        let Some(entry) = entries.next() else { break };
        budget.entries += 1;
        if budget.entries > ENTRIES {
            return Err(Failure::Internal(Cause::CopyEntries));
        }
        let name = entry.map_err(io)?.file_name();
        // Nutzerpräferenzen und VCS-Daten sind kein Enginecode. Insbesondere wird keine Watchdatei kopiert.
        if depth == 0 && (name.as_bytes().starts_with(b"userPreferences.") || name == ".git") {
            continue;
        }
        let item = open_at(source, &name)?;
        let meta = item.metadata().map_err(io)?;
        let dest = destination.join(&name);
        if meta.is_dir() {
            fs::create_dir(&dest).map_err(io)?;
            fs::set_permissions(&dest, fs::Permissions::from_mode(0o700)).map_err(io)?;
            walk(&item, &dest, depth + 1, budget, cancel)?;
        } else if meta.is_file() {
            if meta.len() > FILE || meta.len() > TOTAL.saturating_sub(budget.bytes) {
                return Err(Failure::Internal(Cause::CopyBudget));
            }
            let mut output = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(if meta.mode() & 0o111 != 0 {
                    0o700
                } else {
                    0o600
                })
                .open(&dest)
                .map_err(io)?;
            let mut input = &item;
            let mut copied = 0u64;
            loop {
                check(cancel)?;
                let n = input.read(&mut budget.buffer).map_err(io)?;
                if n == 0 {
                    break;
                }
                copied += n as u64;
                if copied > meta.len()
                    || copied > FILE
                    || copied > TOTAL.saturating_sub(budget.bytes)
                {
                    return Err(Failure::Internal(Cause::FileGrew));
                }
                output.write_all(&budget.buffer[..n]).map_err(io)?;
            }
            if copied != meta.len()
                || fingerprint(&item.metadata().map_err(io)?) != fingerprint(&meta)
            {
                return Err(Failure::Internal(Cause::FileChanged));
            }
            budget.bytes += copied;
        } else {
            return Err(Failure::Internal(Cause::UnsupportedFile));
        }
    }
    if fingerprint(&source.metadata().map_err(io)?) != fingerprint(&before) {
        return Err(Failure::Internal(Cause::DirectoryChanged));
    }
    Ok(())
}
#[cfg(windows)]
struct CopyLimits {
    entries: usize,
    total: u64,
    file: u64,
    project: bool,
}

#[cfg(windows)]
fn runtime_layout_error() -> Failure {
    io("tool4d.exe needs a dedicated 4D runtime directory with Resources and its runtime DLLs. Extract the complete tool4d package into a separate folder. / tool4d.exe benötigt einen eigenen 4D-Runtime-Ordner mit Resources und den Runtime-DLLs. Das vollständige tool4d-Paket in einen separaten Ordner entpacken.")
}

#[cfg(windows)]
fn runtime_entry(name: &str, directory: bool) -> bool {
    if directory {
        return matches!(
            name,
            "resources"
                | "4d extensions"
                | "native components"
                | "sasl plugins"
                | "licenses"
                | "plugins"
                | "components"
                | "lib"
                | "locales"
        );
    }
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    matches!(
        extension,
        Some("dll" | "pdb" | "pak" | "manifest" | "config")
    ) || matches!(
        name,
        "tool4d.exe"
            | "4dcefprocess.exe"
            | "qtwebengineprocess.exe"
            | "icudtl.dat"
            | "v8_context_snapshot.bin"
            | "snapshot_blob.bin"
            | "license.txt"
            | "licenses.txt"
            | "readme.txt"
            | "readme.md"
            | "qt.conf"
    )
}

#[cfg(windows)]
fn check_runtime_layout(source: &Path) -> Result<(), Failure> {
    let canonical = source.canonicalize().map_err(io)?;
    let name = canonical
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or_else(runtime_layout_error)?;
    if matches!(
        name.to_ascii_lowercase().as_str(),
        "desktop"
            | "downloads"
            | "documents"
            | "temp"
            | "tmp"
            | "users"
            | "public"
            | "windows"
            | "program files"
            | "program files (x86)"
            | "appdata"
    ) || [
        "USERPROFILE",
        "PUBLIC",
        "TEMP",
        "TMP",
        "LOCALAPPDATA",
        "APPDATA",
        "OneDrive",
        "OneDriveCommercial",
        "OneDriveConsumer",
    ]
    .iter()
    .filter_map(std::env::var_os)
    .filter_map(|path| Path::new(&path).canonicalize().ok())
    .any(|path| {
        path.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(&canonical.to_string_lossy())
    }) {
        return Err(runtime_layout_error());
    }

    let mut resources = false;
    let mut dll = false;
    for (index, item) in fs::read_dir(source).map_err(io)?.enumerate() {
        if index >= 32768 {
            return Err(runtime_layout_error());
        }
        let item = item.map_err(io)?;
        let name = item.file_name().to_string_lossy().to_ascii_lowercase();
        let metadata = item.metadata().map_err(io)?;
        if crate::secure_path::reparse(&metadata) || !runtime_entry(&name, metadata.is_dir()) {
            return Err(runtime_layout_error());
        }
        resources |= name == "resources" && metadata.is_dir();
        dll |= name.ends_with(".dll") && metadata.is_file();
    }
    if !resources || !dll {
        return Err(runtime_layout_error());
    }
    Ok(())
}

#[cfg(windows)]
fn walk_windows(
    source_path: &Path,
    source: &fs::File,
    destination: &Path,
    depth: usize,
    budget: &mut Budget,
    verify: &impl Fn() -> Result<(), Failure>,
    limits: &CopyLimits,
) -> Result<(), Failure> {
    verify()?;
    if depth > 32 {
        return Err(Failure::Internal(Cause::CopyDepth));
    }
    let before = crate::secure_path::fingerprint(source).map_err(io)?;
    for item in fs::read_dir(source_path).map_err(io)? {
        verify()?;
        budget.entries += 1;
        if budget.entries > limits.entries {
            return Err(Failure::Internal(Cause::CopyEntries));
        }
        let item = item.map_err(io)?;
        let name = item.file_name();
        let lower_name = name.to_string_lossy().to_ascii_lowercase();
        if limits.project
            && depth == 0
            && (lower_name.starts_with("userpreferences.") || lower_name == ".git")
        {
            continue;
        }
        let path = item.path();
        let metadata = item.metadata().map_err(io)?;
        if crate::secure_path::reparse(&metadata) {
            return Err(Failure::Internal(Cause::UnsupportedFile));
        }
        if !limits.project && depth == 0 && !runtime_entry(&lower_name, metadata.is_dir()) {
            return Err(runtime_layout_error());
        }
        let dest = destination.join(name);
        let mut file = crate::secure_path::open_one(&path, metadata.is_dir()).map_err(io)?;
        if metadata.is_dir() {
            fs::create_dir(&dest).map_err(io)?;
            walk_windows(&path, &file, &dest, depth + 1, budget, verify, limits)?;
            continue;
        }
        copy_windows_file(&mut file, &dest, budget, verify, limits)?;
    }
    if crate::secure_path::fingerprint(source).map_err(io)? != before {
        return Err(Failure::Internal(Cause::DirectoryChanged));
    }
    Ok(())
}

#[cfg(windows)]
fn copy_windows_file(
    file: &mut fs::File,
    destination: &Path,
    budget: &mut Budget,
    verify: &impl Fn() -> Result<(), Failure>,
    limits: &CopyLimits,
) -> Result<(), Failure> {
    verify()?;
    let before = crate::secure_path::fingerprint(file).map_err(io)?;
    let len = before.len;
    if len > limits.file || len > limits.total.saturating_sub(budget.bytes) {
        return Err(Failure::Internal(Cause::CopyBudget));
    }
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(io)?;
    let mut copied = 0u64;
    loop {
        verify()?;
        let n = file.read(&mut budget.buffer).map_err(io)?;
        if n == 0 {
            break;
        }
        copied += n as u64;
        if copied > len {
            return Err(Failure::Internal(Cause::FileGrew));
        }
        output.write_all(&budget.buffer[..n]).map_err(io)?;
    }
    if copied != len || crate::secure_path::fingerprint(file).map_err(io)? != before {
        return Err(Failure::Internal(Cause::FileChanged));
    }
    budget.bytes += copied;
    Ok(())
}

#[cfg(windows)]
pub(crate) fn lsp_input_copier<'a>(
    workspace: &'a Path,
    cancel: &'a Cancellation,
) -> impl FnMut(&Path, &Path) -> Result<(), Failure> + 'a {
    let mut budget = Budget::default();
    let limits = CopyLimits {
        entries: ENTRIES,
        total: TOTAL,
        file: FILE,
        project: true,
    };
    move |path, relative| {
        check(cancel)?;
        let (_parents, mut file) = crate::secure_path::open_chain(path, false).map_err(io)?;
        let destination = workspace.join(relative);
        fs::create_dir_all(destination.parent().unwrap()).map_err(io)?;
        copy_windows_file(
            &mut file,
            &destination,
            &mut budget,
            &|| check(cancel),
            &limits,
        )
    }
}

#[cfg(unix)]
pub(crate) fn copy_tree(
    root: &Path,
    destination: &Path,
    cancel: &Cancellation,
) -> Result<(), Failure> {
    let source = crate::open_path(root, true).map_err(io)?;
    fs::create_dir(destination).map_err(io)?;
    fs::set_permissions(destination, fs::Permissions::from_mode(0o700)).map_err(io)?;
    walk(&source, destination, 0, &mut Budget::default(), cancel)
}

#[cfg(windows)]
fn copy_tree(
    root: &Path,
    destination: &Path,
    cancel: &Cancellation,
    prepare: impl FnOnce(&Path) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let (_parents, source) = crate::secure_path::open_chain(root, true).map_err(io)?;
    fs::create_dir(destination).map_err(io)?;
    prepare(destination)?;
    walk_windows(
        root,
        &source,
        destination,
        0,
        &mut Budget::default(),
        &|| check(cancel),
        &CopyLimits {
            entries: ENTRIES,
            total: TOTAL,
            file: FILE,
            project: true,
        },
    )
}

#[cfg(windows)]
pub(super) fn copy_runtime(
    source: &Path,
    destination: &Path,
    cancel: &Cancellation,
    process_cancel: &process::Cancellation,
) -> Result<(), Failure> {
    let (_parents, directory) = crate::secure_path::open_chain(source, true).map_err(io)?;
    let before = crate::secure_path::fingerprint(&directory).map_err(io)?;
    check_runtime_layout(source)?;
    if crate::secure_path::fingerprint(&directory).map_err(io)? != before {
        return Err(Failure::Internal(Cause::DirectoryChanged));
    }
    // Installierte Programme können unter Program Files liegen. Die Kopie
    // erlaubt eine begrenzte ACL-Freigabe ohne Schreibrecht an der Installation.
    walk_windows(
        source,
        &directory,
        destination,
        0,
        &mut Budget::default(),
        &|| {
            check(cancel)?;
            if process_cancel.is_cancelled() {
                return Err(Failure::Internal(Cause::Cancelled));
            }
            Ok(())
        },
        &CopyLimits {
            entries: 32_768,
            total: 1024 * 1024 * 1024,
            file: 256 * 1024 * 1024,
            project: false,
        },
    )
    .map_err(|error| match error {
        Failure::Internal(Cause::CopyDepth | Cause::CopyEntries | Cause::CopyBudget) => io(
            "Private Windows runtime copy limit: 32 levels, 32768 entries, 256 MiB per file, 1 GiB total",
        ),
        error => error,
    })
}

pub(super) fn copy(
    root: &Path,
    destination: &Path,
    cancel: &Cancellation,
    #[cfg(windows)] profile: &crate::windows::AppContainer,
) -> Result<PathBuf, Failure> {
    #[cfg(unix)]
    copy_tree(root, destination, cancel)?;
    #[cfg(windows)]
    copy_tree(root, destination, cancel, |path| {
        profile.allow_project(path).map_err(io)
    })?;
    let mut candidates = Vec::new();
    for parent in [destination.join("Project"), destination.to_path_buf()] {
        match fs::read_dir(&parent) {
            Ok(entries) => {
                for entry in entries {
                    let path = entry.map_err(io)?.path();
                    if path
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("4dproject"))
                        && fs::symlink_metadata(&path).is_ok_and(|m| m.is_file())
                    {
                        candidates.push(path);
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(io(e)),
        }
        if !candidates.is_empty() {
            break;
        }
    }
    if candidates.len() != 1 {
        return Err(Failure::Internal(Cause::ProjectCount));
    }
    let project = candidates.pop().unwrap();
    let method = project
        .parent()
        .unwrap()
        .join("Sources/Methods/MacroRun.4dm");
    if !fs::symlink_metadata(method).is_ok_and(|m| m.is_file()) {
        return Err(Failure::Internal(Cause::MissingMethod));
    }
    project
        .strip_prefix(destination)
        .map(Path::to_path_buf)
        .map_err(io)
}

#[cfg(all(test, windows))]
#[test]
fn runtime_layout_rejects_mixed_and_collection_folders() {
    let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    for folder in ["tool4d", "Downloads"] {
        let path = root.path().join(folder);
        fs::create_dir_all(path.join("Resources")).unwrap();
        fs::write(path.join("tool4d.exe"), []).unwrap();
        fs::write(path.join("runtime.dll"), []).unwrap();
        assert_eq!(check_runtime_layout(&path).is_ok(), folder == "tool4d");
        fs::create_dir(path.join("Personal")).unwrap();
        assert!(check_runtime_layout(&path).is_err());
    }
}
