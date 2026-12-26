use super::{io, EntryRecord, Error, Manifest, Snapshot};
use crate::Cancellation;
use std::{
    fs::{self, File, OpenOptions},
    io::{self as stdio, Read},
    mem::{offset_of, size_of},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::Arc,
};
use windows_sys::Win32::{
    Foundation::{
        LocalFree, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS, ERROR_SUCCESS,
        GENERIC_READ,
    },
    Security::{
        Authorization::{
            ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo, SetSecurityInfo,
            SE_FILE_OBJECT,
        },
        GetSecurityDescriptorControl, GetSecurityDescriptorDacl, ACL, DACL_SECURITY_INFORMATION,
        PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED,
        UNPROTECTED_DACL_SECURITY_INFORMATION,
    },
    Storage::FileSystem::{
        FileBasicInfo, FileIdInfo, FileRenameInfoEx, FileStandardInfo, GetDriveTypeW,
        GetFileInformationByHandleEx, GetFileType, GetFinalPathNameByHandleW,
        SetFileInformationByHandle, DELETE, FILE_ATTRIBUTE_DEVICE, FILE_ATTRIBUTE_DIRECTORY,
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO, FILE_INFO_BY_HANDLE_CLASS, FILE_NAME_OPENED,
        FILE_RENAME_INFO, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_STANDARD_INFO,
        FILE_TYPE_DISK, VOLUME_NAME_GUID, WRITE_DAC,
    },
};

const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
const DRIVE_CDROM: u32 = 5;
const DRIVE_RAMDISK: u32 = 6;

fn check_local_drive(root: &[u16]) -> Result<(), Error> {
    if matches!(
        unsafe { GetDriveTypeW(root.as_ptr()) },
        DRIVE_REMOVABLE | DRIVE_FIXED | DRIVE_CDROM | DRIVE_RAMDISK
    ) {
        Ok(())
    } else {
        Err(Error::InvalidPath("expected a local Windows drive"))
    }
}
pub(crate) type Identity = (u64, [u8; 16]);
pub(crate) type Signature = (Identity, u32, u32, i64, i64);

#[derive(Clone)]
pub(crate) struct Handle(Arc<Opened>);
struct Opened {
    file: File,
    path: PathBuf,
    _parent: Option<Handle>,
}
impl Handle {
    pub(super) fn try_clone(&self) -> stdio::Result<Self> {
        Ok(self.clone())
    }
}
impl Read for Handle {
    fn read(&mut self, buf: &mut [u8]) -> stdio::Result<usize> {
        (&self.0.file).read(buf)
    }
}

fn valid_name(name: &str) -> bool {
    if name.is_empty()
        || name.ends_with(['.', ' '])
        || name.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c))
    {
        return false;
    }
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return false;
    }
    !stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        .is_some_and(|suffix| {
            matches!(
                suffix,
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
}
pub(crate) fn safe_relative(path: &Path) -> Result<(), Error> {
    if path
        .to_str()
        .is_some_and(|s| s.split(['/', '\\']).all(valid_name))
    {
        Ok(())
    } else {
        Err(Error::UnsafeTree("invalid Windows relative path"))
    }
}
pub(crate) fn safe_name(name: &str) -> Result<(), Error> {
    if valid_name(name) {
        Ok(())
    } else {
        Err(Error::InvalidPath("invalid Windows path component"))
    }
}

/// Nur lokale Laufwerkspfade zulassen. Rohkomponenten vor jeder Normalisierung prüfen.
pub(crate) fn normalize_absolute(path: &Path) -> Result<PathBuf, Error> {
    let path = path
        .to_str()
        .ok_or(Error::InvalidPath("non-UTF-8 Windows path"))?;
    let path = path.replace('/', "\\");
    let path = path.strip_prefix(r"\\?\").unwrap_or(&path);
    let bytes = path.as_bytes();
    if bytes.len() < 3 || !bytes[0].is_ascii_alphabetic() || &bytes[1..3] != b":\\" {
        return Err(Error::InvalidPath("expected a local absolute Windows path"));
    }
    let tail = path[3..].trim_end_matches('\\');
    if !tail.is_empty() {
        safe_relative(Path::new(tail))?;
    }
    let mut normalized = format!("{}{tail}", &path[..3]);
    normalized[..1].make_ascii_uppercase();
    Ok(normalized.into())
}

fn info<T>(file: &File, class: FILE_INFO_BY_HANDLE_CLASS) -> Result<T, Error> {
    // Aufrufer verwenden nur die zur Informationsklasse gehörenden Win32-Datensätze.
    let mut value = std::mem::MaybeUninit::<T>::zeroed();
    if unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            class,
            value.as_mut_ptr().cast(),
            size_of::<T>() as u32,
        )
    } == 0
    {
        return Err(io(stdio::Error::last_os_error()));
    }
    Ok(unsafe { value.assume_init() })
}
fn basic(file: &File) -> Result<FILE_BASIC_INFO, Error> {
    info(file, FileBasicInfo)
}
fn standard(file: &File) -> Result<FILE_STANDARD_INFO, Error> {
    info(file, FileStandardInfo)
}
pub(crate) fn file_identity(file: &Handle) -> Result<Identity, Error> {
    let value: FILE_ID_INFO = info(&file.0.file, FileIdInfo)?;
    Ok((value.VolumeSerialNumber, value.FileId.Identifier))
}
pub(super) fn snapshot(handle: &Handle) -> Result<Snapshot, Error> {
    let identity = file_identity(handle)?;
    let basic = basic(&handle.0.file)?;
    let standard = standard(&handle.0.file)?;
    Ok(Snapshot {
        device: identity.0,
        len: standard.EndOfFile as u64,
        signature: (
            identity,
            basic.FileAttributes,
            standard.NumberOfLinks,
            basic.LastWriteTime,
            basic.ChangeTime,
        ),
    })
}

fn open(
    path: PathBuf,
    parent: Option<Handle>,
    directory: Option<bool>,
    delete: bool,
) -> Result<Handle, Error> {
    // Ohne FILE_SHARE_DELETE bleibt jede geöffnete Pfadkomponente bis zum Schließen verankert.
    let file = OpenOptions::new()
        .access_mode(GENERIC_READ | if delete { DELETE } else { 0 })
        .share_mode(
            FILE_SHARE_READ
                | if directory == Some(false) || delete {
                    0
                } else {
                    FILE_SHARE_WRITE
                },
        )
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(&path)
        .map_err(io)?;
    let attrs = basic(&file)?.FileAttributes;
    let is_dir = attrs & FILE_ATTRIBUTE_DIRECTORY != 0;
    if attrs & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DEVICE) != 0
        || unsafe { GetFileType(file.as_raw_handle()) } != FILE_TYPE_DISK
        || directory.is_some_and(|expected| expected != is_dir)
    {
        return Err(Error::UnsafeTree(
            "reparse point or unexpected Windows file type",
        ));
    }
    Ok(Handle(Arc::new(Opened {
        file,
        path,
        _parent: parent,
    })))
}
fn open_absolute(path: &Path, directory: Option<bool>) -> Result<Handle, Error> {
    let path = normalize_absolute(path)?;
    let mut components = path.components();
    let mut root = PathBuf::from(components.next().unwrap().as_os_str());
    root.push(components.next().unwrap().as_os_str());
    let root_name: Vec<u16> = root.as_os_str().encode_wide().chain([0]).collect();
    check_local_drive(&root_name)?;
    let mut components = components.peekable();
    let mut handle = open(
        root,
        None,
        if components.peek().is_none() {
            directory
        } else {
            Some(true)
        },
        false,
    )?;
    while let Some(part) = components.next() {
        let path = handle.0.path.join(part.as_os_str());
        handle = open(
            path,
            Some(handle),
            if components.peek().is_none() {
                directory
            } else {
                Some(true)
            },
            false,
        )?;
    }
    Ok(handle)
}
pub(crate) fn directory(path: &Path) -> Result<Handle, Error> {
    open_absolute(path, Some(true))
}
pub(crate) fn regular_file(path: &Path) -> Result<Handle, Error> {
    open_absolute(path, Some(false))
}
pub(crate) fn source(path: &Path) -> Result<Handle, Error> {
    open_absolute(path, None)
}
pub(crate) fn open_tool(path: &Path) -> Result<Handle, Error> {
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        return Err(Error::InvalidPath("tool must be an .exe"));
    }
    let file = regular_file(path)?;
    // Ein Laufwerksbuchstabe kann neu zugeordnet werden. Die Volume-GUID des
    // offenen Handles bindet die Herkunft unabhängig vom ursprünglichen Pfad.
    let mut resolved = vec![0u16; 32_768];
    let len = unsafe {
        GetFinalPathNameByHandleW(
            file.0.file.as_raw_handle(),
            resolved.as_mut_ptr(),
            resolved.len() as u32,
            VOLUME_NAME_GUID | FILE_NAME_OPENED,
        )
    } as usize;
    if len == 0 || len >= resolved.len() {
        return Err(Error::InvalidPath("tool has no local Windows volume"));
    }
    let prefix: Vec<_> = r"\\?\Volume{".encode_utf16().collect();
    let volume_tail = resolved[..len]
        .strip_prefix(prefix.as_slice())
        .ok_or(Error::InvalidPath("tool has no local Windows volume"))?;
    let root_end = volume_tail
        .windows(2)
        .position(|pair| pair == [b'}' as u16, b'\\' as u16])
        .ok_or(Error::InvalidPath("tool has no local Windows volume"))?
        + prefix.len()
        + 2;
    resolved[root_end] = 0;
    check_local_drive(&resolved[..=root_end])?;
    Ok(file)
}
pub(crate) fn tool_signature(file: &Handle) -> Result<(u64, Signature), Error> {
    let info = snapshot(file)?;
    Ok((info.len, info.signature))
}
pub(crate) fn staging_identity(path: &Path) -> Result<Identity, Error> {
    file_identity(&directory(path)?)
}
pub(crate) fn staging_valid(path: &Path, expected: Identity) -> bool {
    staging_identity(path).is_ok_and(|id| id == expected)
}
fn open_child(
    parent: &Handle,
    name: &Path,
    dir: Option<bool>,
    delete: bool,
) -> Result<Handle, Error> {
    safe_name(
        name.to_str()
            .ok_or(Error::UnsafeTree("non-UTF-8 output name"))?,
    )?;
    open(parent.0.path.join(name), Some(parent.clone()), dir, delete)
}
pub(super) fn child(parent: &Handle, name: &Path, dir: bool) -> Result<Handle, Error> {
    let opened = open_child(parent, name, Some(dir), false)?;
    if !dir && standard(&opened.0.file)?.NumberOfLinks != 1 {
        return Err(Error::UnsafeTree("hardlink in output"));
    }
    Ok(opened)
}
pub(super) fn child_is_directory(parent: &Handle, name: &Path) -> Result<bool, Error> {
    let opened = open_child(parent, name, None, false)?;
    Ok(basic(&opened.0.file)?.FileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0)
}
pub(crate) fn output_directory(parent: &Handle, name: &str) -> Result<Handle, Error> {
    child(parent, Path::new(name), true)
}
pub(super) fn names(directory: &Handle, limit: usize) -> Result<Vec<PathBuf>, Error> {
    let mut names = Vec::new();
    for entry in fs::read_dir(&directory.0.path).map_err(io)? {
        if names.len() >= limit {
            return Err(Error::Limit("entry count"));
        }
        let name = PathBuf::from(entry.map_err(io)?.file_name());
        safe_relative(&name)?;
        names.push(name);
    }
    names.sort();
    Ok(names)
}
pub(super) fn create_file(path: &Path) -> Result<File, Error> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(io)
}

pub(crate) fn sync_directory(_: &Handle) -> stdio::Result<()> {
    // Win32 bietet kein portables fsync für Verzeichnisse. Die Kopie synchronisiert jede Datei.
    Ok(())
}
pub(crate) fn adoption_directory(parent: &Handle) -> Result<Handle, Error> {
    open_child(parent, Path::new("prepared"), Some(true), true)
}

struct Descriptor(PSECURITY_DESCRIPTOR);

impl Drop for Descriptor {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

struct Acl {
    _descriptor: Descriptor,
    list: *mut ACL,
    protection: u32,
}

impl Acl {
    fn read(file: &File) -> Result<Self, Error> {
        let mut descriptor = null_mut();
        let mut list = null_mut();
        let code = unsafe {
            GetSecurityInfo(
                file.as_raw_handle(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                &mut list,
                null_mut(),
                &mut descriptor,
            )
        };
        if code != ERROR_SUCCESS {
            return Err(io(stdio::Error::from_raw_os_error(code as i32)));
        }
        let descriptor = Descriptor(descriptor);
        let mut control = 0;
        let mut revision = 0;
        if unsafe { GetSecurityDescriptorControl(descriptor.0, &mut control, &mut revision) } == 0 {
            return Err(io(stdio::Error::last_os_error()));
        }
        let protection = if control & SE_DACL_PROTECTED as u16 != 0 {
            PROTECTED_DACL_SECURITY_INFORMATION
        } else {
            UNPROTECTED_DACL_SECURITY_INFORMATION
        };
        Ok(Self {
            _descriptor: descriptor,
            list,
            protection,
        })
    }

    fn sealed() -> Result<Self, Error> {
        // Der Eigentümer darf lesen, Verzeichnisse durchlaufen und die DACL
        // zurücksetzen. Normale Schreib- und Löschzugriffe bleiben gesperrt.
        let sddl: Vec<u16> = "D:P(A;;GRGXWD;;;OW)".encode_utf16().chain([0]).collect();
        let mut descriptor = null_mut();
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                1,
                &mut descriptor,
                null_mut(),
            )
        } == 0
        {
            return Err(io(stdio::Error::last_os_error()));
        }
        let descriptor = Descriptor(descriptor);
        let mut present = 0;
        let mut list = null_mut();
        let mut defaulted = 0;
        if unsafe {
            GetSecurityDescriptorDacl(descriptor.0, &mut present, &mut list, &mut defaulted)
        } == 0
            || present == 0
            || list.is_null()
        {
            return Err(Error::UnsafeTree("cannot protect staged Windows files"));
        }
        Ok(Self {
            _descriptor: descriptor,
            list,
            protection: PROTECTED_DACL_SECURITY_INFORMATION,
        })
    }

    fn apply(&self, file: &File) -> Result<(), Error> {
        let code = unsafe {
            SetSecurityInfo(
                file.as_raw_handle(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION | self.protection,
                null_mut(),
                null_mut(),
                self.list,
                null_mut(),
            )
        };
        if code != ERROR_SUCCESS {
            return Err(io(stdio::Error::from_raw_os_error(code as i32)));
        }
        Ok(())
    }
}

struct SealedEntry {
    relative: PathBuf,
    identity: Identity,
    directory: bool,
    acl: Acl,
}

pub(crate) struct PublicationSeal {
    root: PathBuf,
    entries: Vec<SealedEntry>,
}

fn open_acl(path: &Path, directory: bool, root: bool) -> Result<(File, Identity), Error> {
    let file = OpenOptions::new()
        .access_mode(GENERIC_READ | WRITE_DAC)
        .share_mode(FILE_SHARE_READ | if root { FILE_SHARE_DELETE } else { 0 })
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(io)?;
    let attrs = basic(&file)?.FileAttributes;
    if attrs & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DEVICE) != 0
        || directory != (attrs & FILE_ATTRIBUTE_DIRECTORY != 0)
        || !directory && standard(&file)?.NumberOfLinks != 1
    {
        return Err(Error::StalePrepared);
    }
    let id: FILE_ID_INFO = info(&file, FileIdInfo)?;
    Ok((file, (id.VolumeSerialNumber, id.FileId.Identifier)))
}

impl PublicationSeal {
    pub(crate) fn new(
        prepared: &Handle,
        manifest: &Manifest,
        cancel: &Cancellation,
    ) -> Result<Self, Error> {
        let mut seal = Self {
            root: prepared.0.path.clone(),
            entries: Vec::new(),
        };
        let read_only = Acl::sealed()?;
        let mut locked = Vec::new();
        let mut entries = Vec::new();
        // Eltern zuerst öffnen, damit Pfadkomponenten beim Öffnen ihrer
        // Kinder weder ersetzt noch in einen Reparse Point umgewandelt werden.
        for (relative, directory) in std::iter::once((Path::new(""), true)).chain(
            manifest
                .iter()
                .map(|(path, entry)| (path.as_path(), matches!(entry, EntryRecord::Directory))),
        ) {
            crate::check_cancel(cancel)?;
            let root = relative.as_os_str().is_empty();
            let path = if root {
                seal.root.clone()
            } else {
                seal.root.join(relative)
            };
            let (file, identity) = open_acl(&path, directory, root)?;
            if root && identity != file_identity(prepared)? {
                return Err(Error::StalePrepared);
            }
            entries.push(SealedEntry {
                relative: relative.to_owned(),
                identity,
                directory,
                acl: Acl::read(&file)?,
            });
            locked.push(file);
        }
        // DACLs von unten nach oben setzen. Die geschützte DACL jedes Kindes
        // bleibt so bei Änderungen der Vererbungsregeln am Elternordner erhalten.
        // Die Handles sperren bis zur letzten DACL-Änderung Schreiben und Löschen.
        for (entry, file) in entries.into_iter().rev().zip(locked.iter().rev()) {
            crate::check_cancel(cancel)?;
            seal.entries.push(entry);
            read_only.apply(file)?;
        }
        // NTFS kann den Ordner mit offenen Handles im Unterbaum nicht umbenennen.
        // Die DACL schützt ihn zwischen Hashprüfung und Rename auch ohne Kindhandles.
        Ok(seal)
    }

    pub(crate) fn published_at(&mut self, path: &Path) -> Result<(), Error> {
        self.root = path.to_owned();
        self.restore()
    }

    fn restore(&mut self) -> Result<(), Error> {
        let mut first_error = None;
        while let Some(entry) = self.entries.pop() {
            let root = entry.relative.as_os_str().is_empty();
            let path = if root {
                self.root.clone()
            } else {
                self.root.join(&entry.relative)
            };
            let restore = (|| {
                let (file, identity) = open_acl(&path, entry.directory, root)?;
                if identity != entry.identity {
                    return Err(Error::StalePrepared);
                }
                entry.acl.apply(&file)
            })();
            if let Err(error) = restore {
                first_error.get_or_insert(error);
            }
        }
        first_error.map_or(Ok(()), Err)
    }
}

impl Drop for PublicationSeal {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

pub(crate) fn rename_no_replace(
    _source_parent: &Handle,
    prepared: &Handle,
    destination_parent: &Handle,
    name: &str,
) -> Result<bool, Error> {
    safe_name(name)?;
    let path = destination_parent.0.path.join(name);
    // Vollständiger Verbatim-Pfad für lange Namen. Der Quellhandle ist derselbe wie bei der Prüfung.
    let wide: Vec<u16> = std::ffi::OsStr::new(r"\\?\")
        .encode_wide()
        .chain(path.as_os_str().encode_wide())
        .collect();
    let offset = offset_of!(FILE_RENAME_INFO, FileName);
    let bytes = (offset + wide.len() * size_of::<u16>()).max(size_of::<FILE_RENAME_INFO>());
    let mut buffer = vec![0usize; bytes.div_ceil(size_of::<usize>())];
    let data = buffer.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    unsafe {
        (*data).Anonymous.Flags = 0;
        (*data).RootDirectory = null_mut();
        (*data).FileNameLength = (wide.len() * size_of::<u16>()) as u32;
        std::ptr::copy_nonoverlapping(
            wide.as_ptr(),
            buffer.as_mut_ptr().cast::<u8>().add(offset).cast(),
            wide.len(),
        );
        if SetFileInformationByHandle(
            prepared.0.file.as_raw_handle(),
            FileRenameInfoEx,
            data.cast(),
            bytes as u32,
        ) != 0
        {
            return Ok(true);
        }
    }
    let error = stdio::Error::last_os_error();
    match error.raw_os_error().map(|code| code as u32) {
        Some(ERROR_ALREADY_EXISTS | ERROR_FILE_EXISTS) => Ok(false),
        Some(ERROR_ACCESS_DENIED) if fs::symlink_metadata(&path).is_ok() => Ok(false),
        _ => Err(io(error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_windows_aliases_and_traversal() {
        for path in [
            r"C:foo",
            r"\\server\share\file",
            r"\\?\UNC\server\share\file",
            r"C:\out\..\foreign",
            r"C:\out\NUL.txt",
            r"C:\out\COM¹.log",
            r"C:\out\asset:stream",
            r"C:\out\name.",
            r"C:\out\\child",
        ] {
            assert!(normalize_absolute(Path::new(path)).is_err(), "{path}");
        }
        assert_eq!(
            normalize_absolute(Path::new(r"\\?\c:\out\file.md")).unwrap(),
            normalize_absolute(Path::new("C:/out/file.md")).unwrap(),
        );
        assert_eq!(
            normalize_absolute(Path::new(r"c:\out\pmt\/")).unwrap(),
            Path::new(r"C:\out\pmt")
        );
    }

    #[test]
    fn collision_search_keeps_the_verified_tree_read_only_until_publication() {
        let cwd = std::env::current_dir().unwrap();
        let fixture = tempfile::tempdir_in(cwd).unwrap();
        let staging = fixture.path().join("staging");
        fs::create_dir(&staging).unwrap();
        fs::create_dir(staging.join("prepared")).unwrap();
        let staged_file = staging.join("prepared").join("dir").join("import.md");
        fs::create_dir(staged_file.parent().unwrap()).unwrap();
        fs::write(&staged_file, "new").unwrap();
        fs::create_dir(fixture.path().join("result")).unwrap();
        fs::write(fixture.path().join("result").join("import.md"), "original").unwrap();

        let destination = directory(fixture.path()).unwrap();
        let staging = directory(&staging).unwrap();
        let prepared = adoption_directory(&staging).unwrap();
        let limits = crate::Limits::default();
        let cancel = Cancellation::default();
        let manifest = super::super::verify_tree(&prepared, limits, &cancel).unwrap();
        let mut seal = PublicationSeal::new(&prepared, &manifest, &cancel).unwrap();
        assert_eq!(
            super::super::verify_tree(&prepared, limits, &cancel).unwrap(),
            manifest
        );
        assert!(!rename_no_replace(&staging, &prepared, &destination, "result").unwrap());
        std::thread::spawn(move || {
            assert!(fs::write(&staged_file, "foreign").is_err());
            assert!(fs::write(staged_file.with_file_name("added.md"), "foreign").is_err());
        })
        .join()
        .unwrap();
        assert!(rename_no_replace(&staging, &prepared, &destination, "result-2").unwrap());
        let published = fixture.path().join("result-2");
        seal.published_at(&published).unwrap();
        drop(prepared);
        assert_eq!(
            fs::read_to_string(fixture.path().join("result/import.md")).unwrap(),
            "original"
        );
        assert_eq!(
            fs::read_to_string(published.join("dir/import.md")).unwrap(),
            "new"
        );
        fs::write(published.join("dir/import.md"), "edited after publication").unwrap();
    }
}
