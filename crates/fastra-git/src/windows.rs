//! Dateizugriffe relativ zu gehaltenen Windows-Verzeichnishandles.
use crate::Error;
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsStr,
    fs::{File, OpenOptions},
    io,
    mem::{offset_of, size_of},
    os::windows::{
        ffi::OsStrExt,
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle},
    },
    path::{Path, PathBuf, Prefix},
    ptr::null_mut,
};
use windows_sys::{
    Wdk::{
        Foundation::OBJECT_ATTRIBUTES,
        Storage::FileSystem::{
            FileDispositionInformation, FileRenameInformation, NtCreateFile, NtSetInformationFile,
            FILE_CREATE, FILE_DISPOSITION_INFORMATION, FILE_OPEN, FILE_OPEN_REPARSE_POINT,
            FILE_RENAME_INFORMATION, FILE_SYNCHRONOUS_IO_NONALERT,
        },
    },
    Win32::{
        Foundation::{RtlNtStatusToDosError, UNICODE_STRING},
        Storage::FileSystem::{
            FileBasicInfo, GetFileInformationByHandle, GetFileInformationByHandleEx, GetFileType,
            BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ATTRIBUTE_DIRECTORY,
            FILE_ATTRIBUTE_REPARSE_POINT, FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS,
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_SHARE_DELETE,
            FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_TYPE_DISK,
        },
        System::{
            Ioctl::FSCTL_GET_REPARSE_POINT,
            SystemServices::IO_REPARSE_TAG_SYMLINK,
            IO::{DeviceIoControl, IO_STATUS_BLOCK},
        },
    },
};

const SHARED: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
const OBJ_CASE_INSENSITIVE: u32 = 0x40;

fn invalid_path() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "invalid Windows Git path")
}

fn checked(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn nt_result(status: i32) -> io::Result<()> {
    if status < 0 {
        Err(io::Error::from_raw_os_error(
            unsafe { RtlNtStatusToDosError(status) } as i32,
        ))
    } else {
        Ok(())
    }
}

pub(super) fn validate_repo_path(bytes: &[u8]) -> Result<(), Error> {
    let path = std::str::from_utf8(bytes)
        .map_err(|_| Error::InvalidInput("Windows repository path is not UTF-8"))?;
    if path.split('/').any(|component| {
        component.ends_with(['.', ' '])
            || component
                .bytes()
                .any(|b| b < 32 || b"\\:<>\x22|?*".contains(&b))
    }) {
        return Err(Error::InvalidInput(
            "invalid Windows repository-relative path",
        ));
    }
    Ok(())
}

pub(super) fn git_path(path: &Path) -> Result<PathBuf, Error> {
    let mut components = path.components();
    let prefix = match components.next() {
        Some(std::path::Component::Prefix(prefix)) => prefix,
        _ => return Err(Error::InvalidInput("absolute Windows Git path required")),
    };
    // Das Präfix für Win32-Gerätepfade gehört nicht in Argumente für Git/MSYS.
    let mut result = match prefix.kind() {
        Prefix::VerbatimDisk(drive) => PathBuf::from(format!("{}:\\", drive as char)),
        Prefix::VerbatimUNC(server, share) => {
            let mut unc = std::ffi::OsString::from(r"\\");
            unc.push(server);
            unc.push(r"\");
            unc.push(share);
            PathBuf::from(unc)
        }
        Prefix::Disk(_) | Prefix::UNC(_, _) => return Ok(path.to_owned()),
        _ => return Err(Error::InvalidInput("unsupported Windows Git path prefix")),
    };
    result.extend(components.filter(|part| *part != std::path::Component::RootDir));
    Ok(result)
}

fn disk(file: File) -> io::Result<File> {
    if unsafe { GetFileType(file.as_raw_handle()) } == FILE_TYPE_DISK {
        Ok(file)
    } else {
        Err(invalid_path())
    }
}

fn handle_info(file: &File) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut information = BY_HANDLE_FILE_INFORMATION::default();
    checked(unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut information) })?;
    Ok(information)
}

pub(super) fn file_identity(file: &File) -> io::Result<(u64, u64)> {
    let info = handle_info(file)?;
    Ok((
        info.dwVolumeSerialNumber.into(),
        (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
    ))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Stamp {
    pub dev: u64,
    pub ino: u64,
    pub length: u64,
    pub mode: u32,
    modified: i64,
    changed: i64,
    created: i64,
}

impl Stamp {
    pub(super) fn from_file(file: &File) -> io::Result<Self> {
        let handle = handle_info(file)?;
        let mut basic = FILE_BASIC_INFO::default();
        checked(unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FileBasicInfo,
                (&mut basic as *mut FILE_BASIC_INFO).cast(),
                size_of::<FILE_BASIC_INFO>() as u32,
            )
        })?;
        Ok(Self {
            dev: handle.dwVolumeSerialNumber.into(),
            ino: (u64::from(handle.nFileIndexHigh) << 32) | u64::from(handle.nFileIndexLow),
            length: (u64::from(handle.nFileSizeHigh) << 32) | u64::from(handle.nFileSizeLow),
            mode: basic.FileAttributes,
            modified: basic.LastWriteTime,
            changed: basic.ChangeTime,
            created: basic.CreationTime,
        })
    }

    pub(super) fn is_directory(&self) -> bool {
        self.mode & FILE_ATTRIBUTE_DIRECTORY != 0
    }

    pub(super) fn is_reparse_point(&self) -> bool {
        self.mode & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
}

fn require_kind(file: File, directory: bool, follow_links: bool) -> io::Result<File> {
    let info = handle_info(&file)?;
    let attributes = info.dwFileAttributes;
    if (attributes & FILE_ATTRIBUTE_DIRECTORY != 0) != directory
        || (!follow_links && attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0)
    {
        return Err(invalid_path());
    }
    Ok(file)
}

fn open_path(path: &Path, follow_links: bool, directory: bool) -> io::Result<File> {
    let flags = FILE_FLAG_BACKUP_SEMANTICS
        | if follow_links {
            0
        } else {
            FILE_FLAG_OPEN_REPARSE_POINT
        };
    let file = disk(
        OpenOptions::new()
            .read(true)
            .custom_flags(flags)
            .open(path)?,
    )?;
    require_kind(file, directory, follow_links)
}

pub(super) fn directory(path: &Path) -> io::Result<File> {
    open_path(path, false, true)
}

pub(super) fn directory_following_links(path: &Path) -> io::Result<File> {
    open_path(path, true, true)
}

pub(super) fn read_file(path: &Path, follow_links: bool) -> io::Result<File> {
    open_path(path, follow_links, false)
}

fn open_at(
    parent: &File,
    name: &OsStr,
    disposition: u32,
    access: u32,
    share: u32,
) -> io::Result<File> {
    let mut name: Vec<u16> = name.encode_wide().collect();
    if name.is_empty() || name.iter().any(|&unit| matches!(unit, 0 | 47 | 58 | 92)) {
        return Err(invalid_path());
    }
    let length = u16::try_from(name.len() * size_of::<u16>()).map_err(|_| invalid_path())?;
    let mut name = UNICODE_STRING {
        Length: length,
        MaximumLength: length,
        Buffer: name.as_mut_ptr(),
    };
    let mut attributes = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: parent.as_raw_handle(),
        ObjectName: &mut name,
        Attributes: OBJ_CASE_INSENSITIVE,
        SecurityDescriptor: null_mut(),
        SecurityQualityOfService: null_mut(),
    };
    let mut handle = null_mut();
    let mut status = IO_STATUS_BLOCK::default();
    // Name und Attribute bleiben für den synchronen Aufruf gültig. Erst nach
    // Erfolg übernimmt File das zurückgegebene Handle.
    nt_result(unsafe {
        NtCreateFile(
            &mut handle,
            access,
            &mut attributes,
            &mut status,
            null_mut(),
            0,
            share,
            disposition,
            FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT,
            null_mut(),
            0,
        )
    })?;
    disk(unsafe { File::from_raw_handle(handle) })
}

pub(super) fn observe_at(parent: &File, name: &OsStr) -> io::Result<Option<File>> {
    match open_at(parent, name, FILE_OPEN, FILE_GENERIC_READ, SHARED) {
        Ok(file) => Ok(Some(file)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn read_at(parent: &File, name: &OsStr, directory: bool) -> io::Result<Option<File>> {
    observe_at(parent, name)?
        .map(|file| require_kind(file, directory, false))
        .transpose()
}

pub(super) fn symlink_data(file: &File) -> io::Result<Vec<u8>> {
    let mut data = vec![0u8; 16 * 1024];
    let mut received = 0;
    checked(unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            FSCTL_GET_REPARSE_POINT,
            null_mut(),
            0,
            data.as_mut_ptr().cast(),
            data.len() as u32,
            &mut received,
            null_mut(),
        )
    })?;
    data.truncate(received as usize);
    if !data.starts_with(&IO_REPARSE_TAG_SYMLINK.to_le_bytes()) {
        return Err(invalid_path());
    }
    if data.len() > 4096 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Windows symlink data exceeds 4096 bytes",
        ));
    }
    Ok(data)
}

pub(super) fn create_index_lock(directory: &File) -> io::Result<File> {
    // Ohne FILE_SHARE_DELETE kann niemand den Lock-Namen während des Schreibens
    // ersetzen. DELETE erlaubt uns die Veröffentlichung über dasselbe Handle.
    open_at(
        directory,
        OsStr::new("index.lock"),
        FILE_CREATE,
        FILE_GENERIC_WRITE | DELETE,
        FILE_SHARE_READ,
    )
}

pub(super) fn publish_index_lock(directory: &File, lock: &File) -> io::Result<()> {
    const NAME: [u16; 5] = [
        b'i' as u16,
        b'n' as u16,
        b'd' as u16,
        b'e' as u16,
        b'x' as u16,
    ];
    const OFFSET: usize = offset_of!(FILE_RENAME_INFORMATION, FileName);
    const LENGTH: usize = OFFSET + size_of::<[u16; 5]>();
    // u64 richtet den Puffer für das variable Native-API-Struct aus.
    let mut buffer = [0u64; LENGTH.div_ceil(size_of::<u64>())];
    let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFORMATION>();
    let mut status = IO_STATUS_BLOCK::default();
    unsafe {
        (*info).Anonymous.ReplaceIfExists = true;
        (*info).RootDirectory = directory.as_raw_handle();
        (*info).FileNameLength = size_of::<[u16; 5]>() as u32;
        buffer
            .as_mut_ptr()
            .cast::<u8>()
            .add(OFFSET)
            .cast::<u16>()
            .copy_from_nonoverlapping(NAME.as_ptr(), NAME.len());
        nt_result(NtSetInformationFile(
            lock.as_raw_handle(),
            &mut status,
            info.cast(),
            LENGTH as u32,
            FileRenameInformation,
        ))
    }
}

pub(super) fn delete_index_lock(lock: &File) {
    let mut status = IO_STATUS_BLOCK::default();
    let mut delete = FILE_DISPOSITION_INFORMATION { DeleteFile: true };
    // Löscht beim Schließen ausschließlich die von uns geöffnete Datei.
    unsafe {
        NtSetInformationFile(
            lock.as_raw_handle(),
            &mut status,
            (&mut delete as *mut FILE_DISPOSITION_INFORMATION).cast(),
            size_of::<FILE_DISPOSITION_INFORMATION>() as u32,
            FileDispositionInformation,
        );
    }
}
