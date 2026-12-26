use super::*;
use std::{
    mem::{size_of, MaybeUninit},
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    path::Component,
};
use windows_sys::Win32::Storage::FileSystem::{
    FileBasicInfo, FileIdInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
    BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO,
    FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_TRAVERSE,
};

pub(super) const READONLY: u32 = FILE_ATTRIBUTE_READONLY;

pub(super) fn open(path: &Path) -> io::Result<(File, PathBuf)> {
    // Die Pfadprüfung validiert den Originalpfad einschließlich Laufwerk und aller Komponenten.
    fastra_io::check_runtime_path(path)?;
    let parent = path.parent().ok_or_else(unsafe_document)?;
    let mut current = PathBuf::new();
    let mut held = Vec::new();
    for component in parent.components() {
        current.push(component.as_os_str());
        if matches!(component, Component::RootDir | Component::Normal(_)) {
            // Geprüfte Vorfahren bis zur Kanonisierung gegen Austausch halten.
            let dir = OpenOptions::new()
                .access_mode(FILE_READ_ATTRIBUTES | FILE_TRAVERSE)
                .share_mode(FILE_SHARE_READ)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
                .open(&current)?;
            fastra_io::check_runtime_file(&dir)?;
            if !dir.metadata()?.is_dir() {
                return Err(unsafe_document());
            }
            held.push(dir);
        }
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    fastra_io::check_runtime_file(&file)?;
    // Der Name stammt vom bereits geprüften Handle, auch wenn der Eintrag umbenannt wird.
    let target = final_path(&file)?;
    Ok((file, target))
}

fn unsafe_document() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "Not a regular document file")
}

fn final_path(file: &File) -> io::Result<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::Storage::FileSystem::GetFinalPathNameByHandleW;
    let mut buffer = vec![0u16; 512];
    loop {
        let length = unsafe {
            GetFinalPathNameByHandleW(
                file.as_raw_handle(),
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                0,
            )
        } as usize;
        if length == 0 {
            return Err(io::Error::last_os_error());
        }
        if length < buffer.len() {
            return Ok(fastra_io::normalize_local_path(
                OsString::from_wide(&buffer[..length]).into(),
            ));
        }
        buffer.resize(length + 1, 0);
    }
}

pub(super) fn identity(file: &File, meta: &Metadata) -> io::Result<SourceIdentity> {
    let mut info = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    let mut id = MaybeUninit::<FILE_ID_INFO>::uninit();
    let mut basic = MaybeUninit::<FILE_BASIC_INFO>::uninit();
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
    let id = unsafe { id.assume_init() };
    let basic = unsafe { basic.assume_init() };
    if !meta.is_file() || info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(unsafe_document());
    }
    // Wie fastra-io bildet die öffentliche Inode-Nummer die unteren 64 NTFS-Bits ab.
    let file_id = id.FileId.Identifier;
    if file_id[8..] != [0; 8] || file_id[..8] == [0; 8] {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Unsupported NTFS file ID",
        ));
    }
    Ok(SourceIdentity {
        device: id.VolumeSerialNumber,
        inode: u64::from_le_bytes(file_id[..8].try_into().unwrap()),
        file_id,
        size: meta.len(),
        modified: (basic.LastWriteTime, 0),
        changed: (basic.ChangeTime, 0),
        mode: basic.FileAttributes,
        links: info.nNumberOfLinks,
    })
}
