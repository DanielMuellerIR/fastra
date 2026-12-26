use super::*;
use std::{
    ffi::c_void,
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle},
    ptr::{null, null_mut},
};
use windows_sys::{
    Wdk::{
        Foundation::OBJECT_ATTRIBUTES,
        Storage::FileSystem::{
            FileEaInformation, FileRenameInformationEx, NtCreateFile, NtQueryInformationFile,
            NtSetInformationFile, FILE_CREATE, FILE_DIRECTORY_FILE, FILE_NON_DIRECTORY_FILE,
            FILE_OPEN, FILE_OPEN_IF, FILE_OPEN_REPARSE_POINT, FILE_SYNCHRONOUS_IO_NONALERT,
            FILE_WRITE_THROUGH,
        },
    },
    Win32::{
        Foundation::{
            RtlNtStatusToDosError, ERROR_HANDLE_EOF, HANDLE, INVALID_HANDLE_VALUE, UNICODE_STRING,
        },
        Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG},
        Storage::FileSystem::*,
        System::IO::IO_STATUS_BLOCK,
    },
};

const SHARE_ALL: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
const OPEN_FLAGS: u32 = FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT;
const TRAVERSE_ACCESS: u32 = FILE_READ_ATTRIBUTES | FILE_TRAVERSE | SYNCHRONIZE;
const DIR_ACCESS: u32 = TRAVERSE_ACCESS | READ_CONTROL;
const READ_ACCESS: u32 = FILE_GENERIC_READ;
const MAX_COMPONENT: usize = 255;
const DRIVE_FIXED: u32 = 3;

pub(crate) fn raw(file: &File) -> HANDLE {
    file.as_raw_handle()
}

pub(crate) fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain([0]).collect()
}

pub(super) fn win(ok: i32) -> Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error().into())
    } else {
        Ok(())
    }
}

fn status_ok(status: i32) -> Result<()> {
    if status as u32 == 0xC000050B {
        // STATUS_REPARSE_POINT_ENCOUNTERED
        return Err(Error::UnsafePath);
    }
    if status < 0 {
        Err(io::Error::from_raw_os_error(unsafe { RtlNtStatusToDosError(status) } as i32).into())
    } else {
        Ok(())
    }
}

pub(crate) fn random(bytes: &mut [u8]) -> io::Result<()> {
    let code = unsafe {
        BCryptGenRandom(
            null_mut(),
            bytes.as_mut_ptr(),
            bytes.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if code < 0 {
        return Err(io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(code) } as i32,
        ));
    }
    Ok(())
}

pub(super) fn random_name(prefix: &str) -> Result<OsString> {
    let mut buffer = [0; 16];
    random(&mut buffer)?;
    let hex: String = buffer.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{prefix}{hex}").into())
}

pub(super) fn name(value: &OsStr) -> Result<Vec<u16>> {
    let units: Vec<_> = value.encode_wide().collect();
    if units.is_empty()
        || units.len() > MAX_COMPONENT
        || matches!(units.last(), Some(32 | 46))
        || units
            .iter()
            .any(|&unit| unit < 32 || matches!(unit, 34 | 42 | 47 | 58 | 60 | 62 | 63 | 92 | 124))
    {
        return Err(Error::UnsafePath);
    }
    // Win32 erkennt Gerätenamen auch mit Erweiterung und hochgestellten Ziffern.
    let stem = value
        .to_string_lossy()
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        .is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    {
        return Err(Error::UnsafePath);
    }
    Ok(units)
}

pub(crate) fn normalize(path: &Path) -> Result<PathBuf> {
    let wide: Vec<_> = path.as_os_str().encode_wide().collect();
    let verbatim = [92, 92, 63, 92];
    let path = wide.strip_prefix(&verbatim).unwrap_or(&wide);
    let is_separator = |ch| ch == 92 || ch == 47;
    let [drive, 58, separator, tail @ ..] = path else {
        return Err(Error::UnsafePath);
    };
    if !matches!(drive, 65..=90 | 97..=122) || !is_separator(*separator) || wide.len() >= 32767 {
        return Err(Error::UnsafePath);
    }
    let mut normalized = vec![if *drive >= 97 { *drive - 32 } else { *drive }, 58, 92];
    for part in tail
        .split(|unit| is_separator(*unit))
        .filter(|part| !part.is_empty())
    {
        name(&OsString::from_wide(part))?;
        if normalized.len() > 3 {
            normalized.push(92);
        }
        normalized.extend_from_slice(part);
    }
    Ok(PathBuf::from(OsString::from_wide(&normalized)))
}

pub(crate) fn normalize_local_path(path: &Path) -> Option<PathBuf> {
    use std::path::{Component, Prefix};

    let Component::Prefix(prefix) = path.components().next()? else {
        return None;
    };
    if !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) {
        return None;
    }
    normalize(path).ok()
}

/// Löst einen lokalen Laufwerkspfad auf und prüft jedes Verzeichnis vor einem »..«.
pub fn resolve_local_path(path: &Path, cancel: &fastra_core::Cancellation) -> io::Result<PathBuf> {
    use std::path::{Component, Prefix};

    let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "Invalid local path");
    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return Err(invalid());
    };
    let (Prefix::Disk(drive) | Prefix::VerbatimDisk(drive)) = prefix.kind() else {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Non-local path",
        ));
    };
    if parts.next() != Some(Component::RootDir) {
        return Err(invalid());
    }

    let root = PathBuf::from(format!("{}:\\", char::from(drive.to_ascii_uppercase())));
    let mut resolved = root.clone();
    for part in parts {
        cancel.check().map_err(io::Error::other)?;
        match part {
            Component::Normal(value) => {
                name(value).map_err(crate::runtime_paths::io_error)?;
                resolved.push(value);
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if resolved == root {
                    return Err(invalid());
                }
                // Ein Reparse-Point darf beim Auflösen von »..« nicht verschwinden.
                Directory::open(&resolved).map_err(crate::runtime_paths::io_error)?;
                resolved.pop();
            }
            _ => return Err(invalid()),
        }
    }
    cancel.check().map_err(io::Error::other)?;
    crate::check_runtime_path(&resolved)?;
    Ok(resolved)
}

/// Öffnet ein Verzeichnis auf einem lokalen NTFS-Laufwerk. Nur der letzte
/// Pfadbestandteil darf fehlen. Er erbt bei der Anlage die üblichen Rechte.
pub fn open_or_create_local_directory(parent: &Path, name: &OsStr) -> io::Result<File> {
    // Anders als bei Transaktionen müssen wir keine Zugriffslisten lesen.
    let parent = Directory::open_with_access(parent, TRAVERSE_ACCESS)
        .map_err(crate::runtime_paths::io_error)?;
    // Relativ zum geprüften Elternhandle öffnen oder anlegen. Eine spätere
    // Neuzuordnung des Laufwerksbuchstabens kann die Anlage nicht umlenken.
    parent
        .child(
            name,
            TRAVERSE_ACCESS,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            FILE_OPEN_IF,
            FILE_DIRECTORY_FILE,
            null_mut(),
        )
        .map_err(crate::runtime_paths::io_error)
}

fn open_root(root: &Path, access: u32) -> Result<File> {
    let raw_path = wide(root.as_os_str());
    // Laufwerksbuchstaben für Netzwerk, Wechselmedien und unbekannte Volumes vor dem Öffnen verwerfen.
    if unsafe { GetDriveTypeW(raw_path.as_ptr()) } != DRIVE_FIXED {
        return Err(Error::UnsupportedFilesystem);
    }
    let handle = unsafe {
        CreateFileW(
            raw_path.as_ptr(),
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error().into());
    }
    let file = unsafe { File::from_raw_handle(handle) };
    check_local_volume(&file)?;
    check_kind(&file, Some(true))?;
    let mut guid = [0u16; 128];
    let length = unsafe {
        GetFinalPathNameByHandleW(
            raw(&file),
            guid.as_mut_ptr(),
            guid.len() as u32,
            VOLUME_NAME_GUID,
        )
    } as usize;
    // SUBST kann einen Teilbaum als Laufwerkswurzel maskieren.
    if length == 0
        || length >= guid.len()
        || !String::from_utf16_lossy(&guid[..length])
            .strip_prefix(r"\\?\Volume{")
            .is_some_and(|end| end.len() == 38 && end.ends_with("}\\"))
    {
        return Err(Error::UnsupportedFilesystem);
    }
    Ok(file)
}

pub(crate) fn check_fixed_handle(file: &File) -> Result<()> {
    check_local_volume(file)?;
    let mut path = vec![0u16; 32768];
    let len = unsafe {
        GetFinalPathNameByHandleW(
            raw(file),
            path.as_mut_ptr(),
            path.len() as u32,
            VOLUME_NAME_GUID,
        )
    } as usize;
    if len == 0 || len >= path.len() {
        return Err(Error::UnsupportedFilesystem);
    }
    let root_end = path[..len]
        .iter()
        .position(|&unit| unit == 125)
        .ok_or(Error::UnsupportedFilesystem)?;
    if path.get(root_end + 1) != Some(&92) {
        return Err(Error::UnsupportedFilesystem);
    }
    path[root_end + 2] = 0;
    if unsafe { GetDriveTypeW(path.as_ptr()) } != DRIVE_FIXED {
        return Err(Error::UnsupportedFilesystem);
    }
    Ok(())
}

pub(crate) fn change_time(file: &File) -> Result<i64> {
    let basic: FILE_BASIC_INFO = info(file, FileBasicInfo)?;
    Ok(basic.ChangeTime)
}

pub(crate) fn check_local_volume(file: &File) -> Result<()> {
    let mut filesystem = [0u16; 16];
    let ok = unsafe {
        GetVolumeInformationByHandleW(
            raw(file),
            null_mut(),
            0,
            null_mut(),
            null_mut(),
            null_mut(),
            filesystem.as_mut_ptr(),
            filesystem.len() as u32,
        )
    };
    if ok == 0 || filesystem[..5] != [78, 84, 70, 83, 0] {
        return Err(Error::UnsupportedFilesystem);
    }
    Ok(())
}

fn info<T>(file: &File, class: FILE_INFO_BY_HANDLE_CLASS) -> Result<T> {
    // Die Aufrufer verwenden ausschließlich feste C-Strukturen aus dem Windows SDK.
    let mut result = std::mem::MaybeUninit::<T>::zeroed();
    win(unsafe {
        GetFileInformationByHandleEx(
            raw(file),
            class,
            result.as_mut_ptr().cast(),
            size_of::<T>() as u32,
        )
    })?;
    Ok(unsafe { result.assume_init() })
}

pub(crate) fn identity(file: &File) -> Result<NtfsIdentity> {
    let info: FILE_ID_INFO = info(file, FileIdInfo)?;
    // NTFS reserviert die obere Hälfte mit Nullen (MS-FSCC, Anhang B).
    // Das Journal hält alle 128 Bit, die öffentliche API behält ihren u64-Inode.
    if info.FileId.Identifier[8..] != [0; 8] || info.FileId.Identifier[..8] == [0; 8] {
        return Err(Error::UnsupportedFilesystem);
    }
    Ok(NtfsIdentity {
        device: info.VolumeSerialNumber,
        id: info.FileId.Identifier,
    })
}

/// Gewinnt dieselbe Volume-Seriennummer und NTFS-Datei-ID wie ein Fastra-Snapshot.
/// Prüft am offenen Handle, ob die Windows-Laufzeitrichtlinie die Datei zulässt.
pub fn file_identity(file: &File) -> io::Result<super::FileIdentity> {
    crate::check_runtime_file(file)?;
    identity(file)
        .map(NtfsIdentity::public)
        .map_err(crate::runtime_paths::io_error)
}

pub(crate) fn check_kind(file: &File, directory: Option<bool>) -> Result<()> {
    if unsafe { GetFileType(raw(file)) } != FILE_TYPE_DISK {
        return Err(Error::UnsupportedFilesystem);
    }
    let info: FILE_ATTRIBUTE_TAG_INFO = info(file, FileAttributeTagInfo)?;
    if info.FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(Error::UnsafePath);
    }
    if directory
        .is_some_and(|expected| expected != (info.FileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0))
    {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] fs.rs:{} UnsupportedMetadata in check_kind: attributes={:#x}, directory={directory:?}",
            line!(),
            info.FileAttributes
        );
        return Err(Error::UnsupportedMetadata);
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Stamp {
    pub(crate) identity: NtfsIdentity,
    pub(crate) size: u64,
    pub(crate) modified: i64,
    pub(crate) created: i64,
    pub(super) attributes: u32,
    pub(crate) links: u32,
}
impl Stamp {
    pub(crate) fn capture(file: &File) -> Result<Self> {
        check_kind(file, Some(false))?;
        let basic: FILE_BASIC_INFO = info(file, FileBasicInfo)?;
        let mut legacy: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        win(unsafe { GetFileInformationByHandle(raw(file), &mut legacy) })?;
        Ok(Self {
            identity: identity(file)?,
            size: (u64::from(legacy.nFileSizeHigh) << 32) | u64::from(legacy.nFileSizeLow),
            modified: basic.LastWriteTime,
            created: basic.CreationTime,
            attributes: basic.FileAttributes,
            links: legacy.nNumberOfLinks,
        })
    }
}

pub(super) fn check_writable(file: &File, stamp: &Stamp) -> Result<()> {
    const BASIC: u32 = FILE_ATTRIBUTE_ARCHIVE
        | FILE_ATTRIBUTE_NORMAL
        | FILE_ATTRIBUTE_HIDDEN
        | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED
        | FILE_ATTRIBUTE_TEMPORARY;
    if stamp.links != 1 || stamp.attributes & !BASIC != 0 {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] fs.rs:{} UnsupportedMetadata in check_writable: links={}, attributes={:#x}, unsupported={:#x}",
            line!(),
            stamp.links, stamp.attributes, stamp.attributes & !BASIC
        );
        return Err(Error::UnsupportedMetadata);
    }
    // Ein Austausch darf weder NTFS-EAs noch alternative Datenströme entfernen.
    let mut ea_size = 0u32;
    let mut iosb: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
    let status = unsafe {
        NtQueryInformationFile(
            raw(file),
            &mut iosb,
            (&mut ea_size as *mut u32).cast(),
            size_of::<u32>() as u32,
            FileEaInformation,
        )
    };
    if status < 0 || ea_size != 0 {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] fs.rs:{} UnsupportedMetadata in check_writable: FileEaInformation status={status:#x}, ea_size={ea_size}",
            line!()
        );
        return Err(Error::UnsupportedMetadata);
    }
    let mut streams = [0u64; 64];
    if unsafe {
        GetFileInformationByHandleEx(
            raw(file),
            FileStreamInfo,
            streams.as_mut_ptr().cast(),
            size_of_val(&streams) as u32,
        )
    } == 0
    {
        let error = io::Error::last_os_error();
        if stamp.size == 0 && error.raw_os_error() == Some(ERROR_HANDLE_EOF as i32) {
            return Ok(());
        }
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] fs.rs:{} UnsupportedMetadata in check_writable: FileStreamInfo error={error}, size={}",
            line!(),
            stamp.size
        );
        return Err(Error::UnsupportedMetadata);
    }
    let header = streams[0].to_le_bytes();
    let next = u32::from_le_bytes(header[..4].try_into().unwrap());
    let name_length = u32::from_le_bytes(header[4..].try_into().unwrap());
    // Eine leere Datei kann ohne Eintrag für den Standarddatenstrom erscheinen.
    if stamp.size == 0 && next == 0 && name_length == 0 {
        return Ok(());
    }
    let default_stream: [u16; 7] = [58, 58, 36, 68, 65, 84, 65];
    if next != 0 || name_length != size_of_val(&default_stream) as u32 {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] fs.rs:{} UnsupportedMetadata in check_writable: FileStreamInfo next={next}, name_length={name_length}, size={}",
            line!(),
            stamp.size
        );
        return Err(Error::UnsupportedMetadata);
    }
    let stream_name =
        unsafe { std::slice::from_raw_parts(streams.as_ptr().add(3).cast::<u16>(), 7) };
    if stream_name != default_stream {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] fs.rs:{} UnsupportedMetadata in check_writable: sole stream is not the default data stream, name_length={name_length}",
            line!()
        );
        return Err(Error::UnsupportedMetadata);
    }
    Ok(())
}

pub(super) fn preserve_basic(file: &File, stamp: &Stamp) -> Result<()> {
    let basic = FILE_BASIC_INFO {
        CreationTime: stamp.created,
        LastAccessTime: 0,
        LastWriteTime: 0,
        ChangeTime: 0,
        FileAttributes: stamp.attributes,
    };
    win(unsafe {
        SetFileInformationByHandle(
            raw(file),
            FileBasicInfo,
            (&basic as *const FILE_BASIC_INFO).cast(),
            size_of::<FILE_BASIC_INFO>() as u32,
        )
    })
}

#[derive(Debug)]
pub(crate) struct Directory {
    pub(crate) file: File,
    pub(crate) path: PathBuf,
    pub(crate) identity: NtfsIdentity,
    // Die Handles halten auch die Vorfahren gegen gewöhnliches Umbenennen offen.
    _parent: Option<Arc<Directory>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DirectoryBinding {
    pub(crate) path: PathBuf,
    pub(super) identity: NtfsIdentity,
}

impl DirectoryBinding {
    pub(super) fn open(&self) -> Result<Directory> {
        let directory = Directory::open(&self.path)?;
        if directory.identity != self.identity {
            return Err(Error::Stale);
        }
        Ok(directory)
    }
}

impl Directory {
    pub(crate) fn open(path: &Path) -> Result<Self> {
        Self::open_with_access(path, DIR_ACCESS)
    }

    fn open_with_access(path: &Path, access: u32) -> Result<Self> {
        crate::initialize_runtime_policy()?;
        let path = normalize(path)?;
        let mut parts = path.components();
        let drive = parts.next().ok_or(Error::UnsafePath)?;
        let separator = parts.next().ok_or(Error::UnsafePath)?;
        let root = PathBuf::from(drive.as_os_str()).join(separator.as_os_str());
        let file = open_root(&root, access)?;
        let mut dir = Self {
            identity: identity(&file)?,
            file,
            path: root,
            _parent: None,
        };
        for part in parts {
            dir = Arc::new(dir).subdir_with_access(part.as_os_str(), access)?;
        }
        Ok(dir)
    }

    pub(crate) fn split(path: &Path) -> Result<(Self, OsString)> {
        if matches!(path.as_os_str().encode_wide().last(), Some(47 | 92)) {
            return Err(Error::UnsafePath);
        }
        let path = normalize(path)?;
        let name = path.file_name().ok_or(Error::InvalidPath)?.to_owned();
        Ok((Self::open(path.parent().ok_or(Error::InvalidPath)?)?, name))
    }

    pub(crate) fn subdir(self: &Arc<Self>, value: &OsStr) -> Result<Self> {
        self.subdir_with_access(value, DIR_ACCESS)
    }

    fn subdir_with_access(self: &Arc<Self>, value: &OsStr, access: u32) -> Result<Self> {
        let file = self.child(
            value,
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            FILE_OPEN,
            FILE_DIRECTORY_FILE,
            null_mut(),
        )?;
        Ok(Self {
            identity: identity(&file)?,
            path: self.path.join(value),
            file,
            _parent: Some(self.clone()),
        })
    }

    fn child(
        &self,
        value: &OsStr,
        access: u32,
        share: u32,
        disposition: u32,
        options: u32,
        descriptor: *mut c_void,
    ) -> Result<File> {
        // Ein einziger Name relativ zum gehaltenen Handle. Zwischen geprüften Komponenten
        // kann kein absoluter Pfad neu aufgelöst werden.
        let units = name(value)?;
        let len = (units.len() * 2) as u16;
        let mut text = UNICODE_STRING {
            Length: len,
            MaximumLength: len,
            Buffer: units.as_ptr().cast_mut(),
        };
        let attributes = OBJECT_ATTRIBUTES {
            Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
            RootDirectory: raw(&self.file),
            ObjectName: &mut text,
            Attributes: 0x40 | 0x1000, // OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE
            SecurityDescriptor: descriptor.cast(),
            SecurityQualityOfService: null_mut(),
        };
        let mut handle = null_mut();
        let mut iosb: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
        let open_options = if disposition == FILE_OPEN {
            // Erst den Reparse-Tag prüfen, auch wenn ein Link auf den anderen
            // Objekttyp (Datei/Verzeichnis) zeigt.
            options & !(FILE_DIRECTORY_FILE | FILE_NON_DIRECTORY_FILE)
        } else {
            options
        };
        status_ok(unsafe {
            NtCreateFile(
                &mut handle,
                access,
                &attributes,
                &mut iosb,
                null(),
                FILE_ATTRIBUTE_NORMAL,
                share,
                disposition,
                OPEN_FLAGS | open_options,
                null(),
                0,
            )
        })?;
        let file = unsafe { File::from_raw_handle(handle) };
        let kind = if options & FILE_DIRECTORY_FILE != 0 {
            Some(true)
        } else if options & FILE_NON_DIRECTORY_FILE != 0 {
            Some(false)
        } else {
            None
        };
        check_kind(&file, kind)?;
        Ok(file)
    }

    pub(super) fn binding(&self) -> DirectoryBinding {
        DirectoryBinding {
            path: self.path.clone(),
            identity: self.identity,
        }
    }

    pub(super) fn bound(&self) -> Result<()> {
        self.binding().open().map(|_| ())
    }

    pub(super) fn supported(&self) -> Result<()> {
        check_local_volume(&self.file)
    }

    pub(crate) fn regular(&self, name: &OsStr) -> Result<File> {
        self.child(
            name,
            READ_ACCESS,
            FILE_SHARE_READ | FILE_SHARE_DELETE,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
            null_mut(),
        )
    }

    pub(crate) fn lock_read(&self, name: &OsStr) -> Result<File> {
        self.child(
            name,
            READ_ACCESS,
            FILE_SHARE_READ,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
            null_mut(),
        )
    }

    pub(crate) fn lock_move(&self, name: &OsStr) -> Result<File> {
        let file = self.child(
            name,
            READ_ACCESS | DELETE,
            FILE_SHARE_READ,
            FILE_OPEN,
            FILE_NON_DIRECTORY_FILE,
            null_mut(),
        )?;
        verify_component(&file, name)?;
        Ok(file)
    }

    pub(super) fn lock_journal(&self, name: &OsStr, create: bool) -> Result<File> {
        self.child(
            name,
            FILE_GENERIC_READ | FILE_GENERIC_WRITE | DELETE,
            0,
            if create { FILE_CREATE } else { FILE_OPEN },
            FILE_NON_DIRECTORY_FILE,
            null_mut(),
        )
    }

    pub(crate) fn create(&self, name: &OsStr, _mode: u32) -> Result<File> {
        self.create_file(name, 0)
    }

    pub(super) fn create_with_security(&self, name: &OsStr) -> Result<File> {
        self.create_file(name, WRITE_DAC | WRITE_OWNER)
    }

    fn create_file(&self, name: &OsStr, security_access: u32) -> Result<File> {
        let file = self.child(
            name,
            FILE_GENERIC_READ | FILE_GENERIC_WRITE | DELETE | security_access,
            FILE_SHARE_READ,
            FILE_CREATE,
            FILE_NON_DIRECTORY_FILE | FILE_WRITE_THROUGH,
            null_mut(),
        )?;
        let suppress = FILE_BASIC_INFO {
            CreationTime: 0,
            LastAccessTime: 0,
            LastWriteTime: -1,
            ChangeTime: 0,
            FileAttributes: 0,
        };
        // Der Zeitstempel wird nach dem Schreiben explizit gesetzt. Der letzte
        // Schreibhandle darf den für die Quittung geprüften Wert beim Schließen
        // nicht noch einmal verändern. Das -1-Sentinel gilt nur für FileBasicInfo.
        if let Err(error) = win(unsafe {
            SetFileInformationByHandle(
                raw(&file),
                FileBasicInfo,
                (&suppress as *const FILE_BASIC_INFO).cast(),
                size_of::<FILE_BASIC_INFO>() as u32,
            )
        }) {
            let _ = delete(&file);
            return Err(error);
        }
        Ok(file)
    }

    pub(crate) fn create_directory(&self, name: &OsStr, descriptor: *mut c_void) -> Result<File> {
        self.child(
            name,
            DIR_ACCESS | DELETE,
            FILE_SHARE_READ,
            FILE_CREATE,
            FILE_DIRECTORY_FILE,
            descriptor,
        )
    }

    pub(crate) fn remove_directory(&self, name: &OsStr, expected: NtfsIdentity) -> Result<()> {
        let file = self.child(
            name,
            DIR_ACCESS | DELETE,
            FILE_SHARE_READ,
            FILE_OPEN,
            FILE_DIRECTORY_FILE,
            null_mut(),
        )?;
        if identity(&file)? != expected {
            return Err(Error::Stale);
        }
        delete(&file)
    }

    fn entry(&self, name: &OsStr) -> Result<File> {
        self.child(
            name,
            FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            SHARE_ALL,
            FILE_OPEN,
            0,
            null_mut(),
        )
    }

    pub(super) fn verify_name(&self, name: &OsStr, expected: NtfsIdentity) -> Result<()> {
        if identity(&self.entry(name)?)? != expected {
            return Err(Error::Stale);
        }
        Ok(())
    }

    pub(crate) fn exists(&self, name: &OsStr) -> Result<bool> {
        match self.entry(name) {
            Ok(_) => Ok(true),
            Err(Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }
}

#[repr(C)]
struct RenameInfo {
    flags: u32,
    directory: HANDLE,
    length: u32,
    name: [u16; MAX_COMPONENT + 1],
}

pub(super) fn verify_component(file: &File, component: &OsStr) -> Result<()> {
    let mut buffer = vec![0u16; 512];
    loop {
        let length = unsafe {
            GetFinalPathNameByHandleW(
                raw(file),
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                VOLUME_NAME_GUID,
            )
        } as usize;
        if length == 0 || length > 32768 {
            return Err(Error::UnsafePath);
        }
        if length < buffer.len() {
            let actual = buffer[..length]
                .rsplit(|&unit| unit == 92)
                .next()
                .ok_or(Error::UnsafePath)?;
            // Ein Alias wie REPORT~1 kann auf REPORT-FINAL.txt zeigen. Beim
            // Sichern würde dessen langer Name bewegt. Nur der tatsächliche
            // NTFS-Komponentenname ist deshalb eine gültige Schreibgrundlage.
            if !component.encode_wide().eq(actual.iter().copied()) {
                return Err(Error::UnsafePath);
            }
            return Ok(());
        }
        buffer.resize(length + 1, 0);
    }
}

pub(super) fn rename(file: &File, parent: &Directory, to: &OsStr) -> Result<()> {
    let units = name(to)?;
    let mut info = RenameInfo {
        flags: 0,
        directory: raw(&parent.file),
        length: (units.len() * 2) as u32,
        name: [0; MAX_COMPONENT + 1],
    };
    info.name[..units.len()].copy_from_slice(&units);
    // Win32 SetFileInformationByHandle lehnt ein gesetztes RootDirectory ab.
    // NtSetInformationFile(FileRenameInformationEx) bindet das Ziel sicher
    // an das offene Elternhandle ohne absoluten Pfad.
    let mut iosb: IO_STATUS_BLOCK = unsafe { std::mem::zeroed() };
    status_ok(unsafe {
        NtSetInformationFile(
            raw(file),
            &mut iosb,
            (&info as *const RenameInfo).cast(),
            size_of::<RenameInfo>() as u32,
            FileRenameInformationEx,
        )
    })
}

pub(crate) fn delete(file: &File) -> Result<()> {
    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    win(unsafe {
        SetFileInformationByHandle(
            raw(file),
            FileDispositionInfo,
            (&info as *const FILE_DISPOSITION_INFO).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    })
}

pub(crate) fn write_sync(mut file: &File, bytes: &[u8], cancel: &Cancellation) -> Result<()> {
    for chunk in bytes.chunks(65536) {
        cancel.check()?;
        file.write_all(chunk)?;
    }
    const UNIX_EPOCH_TICKS: u64 = 116_444_736_000_000_000;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let ticks = UNIX_EPOCH_TICKS + (nanos / 100) as u64;
    let modified = windows_sys::Win32::Foundation::FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    win(unsafe { SetFileTime(raw(file), null(), null(), &modified) })?;
    file.sync_all()?;
    Ok(())
}
