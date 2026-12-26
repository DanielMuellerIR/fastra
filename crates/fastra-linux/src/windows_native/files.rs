//! Gehaltene NTFS-Handles, private Anwendungsdateien und atomare Veröffentlichung.
use std::{
    ffi::{OsStr, OsString},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, OpenOptionsExt},
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Component, Path, PathBuf},
    ptr::null_mut,
};
use windows_sys::Win32::{
    Foundation::{LocalFree, ERROR_LOCK_VIOLATION, GENERIC_WRITE, INVALID_HANDLE_VALUE},
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            GetSecurityInfo, SE_FILE_OBJECT,
        },
        EqualSid, GetAce, GetSecurityDescriptorControl, GetTokenInformation, TokenUser,
        ACCESS_ALLOWED_ACE, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION,
        SECURITY_ATTRIBUTES, SE_DACL_PROTECTED, TOKEN_QUERY, TOKEN_USER,
    },
    Storage::FileSystem::*,
    System::{
        Threading::{GetCurrentProcess, OpenProcessToken},
        IO::OVERLAPPED,
    },
};

pub(crate) fn wide(name: &OsStr) -> Vec<u16> {
    name.encode_wide().chain([0]).collect()
}

pub(crate) fn shell_path(path: &Path) -> Vec<u16> {
    use std::path::Prefix;
    let path_units = wide(path.as_os_str());
    match path.components().next() {
        Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::VerbatimDisk(_)) => {
            path_units[4..].to_vec()
        }
        _ => path_units,
    }
}

fn win(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub(crate) fn open(path: &Path, directory: bool) -> io::Result<File> {
    fastra_io::check_runtime_path(path)?;
    let mut options = OpenOptions::new();
    if directory {
        // Normale Benutzer dürfen Vorfahren wie C:\Users traversieren, aber nicht immer auflisten.
        options
            .access_mode(FILE_READ_ATTRIBUTES | FILE_TRAVERSE | READ_CONTROL | SYNCHRONIZE)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    } else {
        options
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    }
    let file = options
        .custom_flags(
            FILE_FLAG_OPEN_REPARSE_POINT
                | if directory {
                    FILE_FLAG_BACKUP_SEMANTICS
                } else {
                    0
                },
        )
        .open(path)?;
    let info = file.metadata()?;
    if info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || if directory {
            !info.is_dir()
        } else {
            !info.is_file()
        }
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Unexpected file type or reparse point",
        ));
    }
    fastra_io::check_runtime_file(&file)?;
    Ok(file)
}

pub(crate) fn path(file: &File) -> io::Result<PathBuf> {
    let mut buffer = vec![0u16; 32768];
    let len = unsafe {
        GetFinalPathNameByHandleW(
            file.as_raw_handle(),
            buffer.as_mut_ptr(),
            buffer.len() as u32,
            0,
        )
    } as usize;
    if len == 0 || len >= buffer.len() {
        return Err(io::Error::last_os_error());
    }
    Ok(PathBuf::from(OsString::from_wide(&buffer[..len])))
}

pub(crate) fn stamp(file: &File) -> io::Result<(u64, u64, u64, i64, i64, i64, u32)> {
    let mut id = FILE_ID_INFO::default();
    let mut info = FILE_BASIC_INFO::default();
    let mut legacy = BY_HANDLE_FILE_INFORMATION::default();
    unsafe {
        win(GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileIdInfo,
            (&mut id as *mut FILE_ID_INFO).cast(),
            size_of_val(&id) as u32,
        ))?;
        win(GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileBasicInfo,
            (&mut info as *mut FILE_BASIC_INFO).cast(),
            size_of_val(&info) as u32,
        ))?;
        win(GetFileInformationByHandle(
            file.as_raw_handle(),
            &mut legacy,
        ))?;
    }
    if id.FileId.Identifier[8..] != [0; 8] {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "NTFS file identity required",
        ));
    }
    Ok((
        id.VolumeSerialNumber,
        u64::from_le_bytes(id.FileId.Identifier[..8].try_into().unwrap()),
        (u64::from(legacy.nFileSizeHigh) << 32) | u64::from(legacy.nFileSizeLow),
        info.LastWriteTime,
        info.ChangeTime,
        info.CreationTime,
        legacy.nNumberOfLinks,
    ))
}

struct Allocation(*mut std::ffi::c_void);
impl Drop for Allocation {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

struct Access(Vec<usize>);
impl Access {
    fn current() -> io::Result<Self> {
        let mut token = null_mut();
        unsafe {
            win(OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_QUERY,
                &mut token,
            ))?
        };
        let token = unsafe { OwnedHandle::from_raw_handle(token) };
        let mut size = 0;
        unsafe { GetTokenInformation(token.as_raw_handle(), TokenUser, null_mut(), 0, &mut size) };
        if !(1..=65536).contains(&size) {
            return Err(io::Error::last_os_error());
        }
        let mut bytes = vec![0usize; (size as usize).div_ceil(size_of::<usize>())];
        unsafe {
            win(GetTokenInformation(
                token.as_raw_handle(),
                TokenUser,
                bytes.as_mut_ptr().cast(),
                size,
                &mut size,
            ))?
        };
        Ok(Self(bytes))
    }

    fn sid(&self) -> windows_sys::Win32::Security::PSID {
        unsafe { (*self.0.as_ptr().cast::<TOKEN_USER>()).User.Sid }
    }

    fn descriptor(&self, directory: bool) -> io::Result<Allocation> {
        let mut sid = null_mut();
        unsafe { win(ConvertSidToStringSidW(self.sid(), &mut sid))? };
        let _owned = Allocation(sid.cast());
        let count = (0..256)
            .find(|index| unsafe { *sid.add(*index) } == 0)
            .ok_or_else(|| io::Error::other("Invalid user SID"))?;
        let sid = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(sid, count) });
        let flags = if directory { "OICI" } else { "" };
        let text = super::wide(&format!("O:{sid}D:P(A;{flags};FA;;;{sid})"));
        let mut descriptor = null_mut();
        unsafe {
            win(ConvertStringSecurityDescriptorToSecurityDescriptorW(
                text.as_ptr(),
                1,
                &mut descriptor,
                null_mut(),
            ))?
        };
        Ok(Allocation(descriptor))
    }

    fn verify(&self, file: &File) -> io::Result<()> {
        let (mut owner, mut acl, mut descriptor) = (null_mut(), null_mut(), null_mut());
        let status = unsafe {
            GetSecurityInfo(
                file.as_raw_handle(),
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
                &mut owner,
                null_mut(),
                &mut acl,
                null_mut(),
                &mut descriptor,
            )
        };
        if status != 0 {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        let _owned = Allocation(descriptor);
        let invalid = || {
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Private Fastra store has an unsafe ACL",
            )
        };
        let (mut control, mut revision) = (0, 0);
        unsafe {
            win(GetSecurityDescriptorControl(
                descriptor,
                &mut control,
                &mut revision,
            ))?;
            if owner.is_null()
                || acl.is_null()
                || EqualSid(owner, self.sid()) == 0
                || (*acl).AceCount != 1
                || u32::from(control) & SE_DACL_PROTECTED as u32 == 0
            {
                return Err(invalid());
            }
            let mut entry = null_mut();
            win(GetAce(acl, 0, &mut entry))?;
            let entry = &*entry.cast::<ACCESS_ALLOWED_ACE>();
            if entry.Header.AceType != 0
                || EqualSid(
                    (&entry.SidStart as *const u32).cast_mut().cast(),
                    self.sid(),
                ) == 0
            {
                return Err(invalid());
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct PrivateDirectory {
    path: PathBuf,
    // Die Vorfahren bleiben bis zum Ende der Operation gegen Umbenennung gesperrt.
    _held: Vec<File>,
}

impl PrivateDirectory {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        Self::open_with_parents(path, true)
    }

    pub(crate) fn open_existing(path: &Path) -> io::Result<Self> {
        Self::open_with_parents(path, false)
    }

    fn open_with_parents(path: &Path, create: bool) -> io::Result<Self> {
        if !path.is_absolute()
            || path
                .components()
                .any(|part| matches!(part, Component::ParentDir))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Absolute local store path required",
            ));
        }
        let mut held = Vec::new();
        let mut parents: Vec<_> = path.ancestors().skip(1).collect();
        parents.reverse();
        for parent in parents.into_iter().filter(|item| item.has_root()) {
            if create && parent.parent().is_some() && !parent.exists() {
                fastra_io::check_runtime_path(parent)?;
                match fs::create_dir(parent) {
                    Ok(()) => (),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
                    Err(error) => return Err(error),
                }
            }
            held.push(open(parent, true)?);
        }
        let access = Access::current()?;
        if create {
            let security = access.descriptor(true)?;
            let attrs = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: security.0,
                bInheritHandle: 0,
            };
            match win(unsafe { CreateDirectoryW(wide(path.as_os_str()).as_ptr(), &attrs) }) {
                Ok(()) => (),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
                Err(error) => return Err(error),
            }
        }
        let directory = open(path, true)?;
        access.verify(&directory)?;
        let path = self::path(&directory)?;
        held.push(directory);
        Ok(Self { path, _held: held })
    }

    pub(crate) fn location(&self) -> &Path {
        &self.path
    }

    fn member(&self, name: &str) -> io::Result<PathBuf> {
        if name.is_empty()
            || name.ends_with(['.', ' '])
            || name.contains(['/', '\\', ':', '\0'])
            || matches!(name, "." | "..")
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid private file name",
            ));
        }
        Ok(self.path.join(name))
    }

    fn read_file(&self, name: &str) -> io::Result<File> {
        let file = open(&self.member(name)?, false)?;
        Access::current()?.verify(&file)?;
        if stamp(&file)?.6 != 1 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Unexpected hard link",
            ));
        }
        Ok(file)
    }

    fn write_file(&self, name: &str, disposition: FILE_CREATION_DISPOSITION) -> io::Result<File> {
        let path = self.member(name)?;
        let access = Access::current()?;
        let security = access.descriptor(false)?;
        let attrs = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: security.0,
            bInheritHandle: 0,
        };
        let handle = unsafe {
            CreateFileW(
                wide(path.as_os_str()).as_ptr(),
                GENERIC_WRITE | READ_CONTROL,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                &attrs,
                disposition,
                FILE_FLAG_OPEN_REPARSE_POINT,
                null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let file = unsafe { File::from_raw_handle(handle) };
        fastra_io::check_runtime_file(&file)?;
        access.verify(&file)?;
        if !file.metadata()?.is_file() || stamp(&file)?.6 != 1 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Unexpected private file type or hard link",
            ));
        }
        Ok(file)
    }

    pub(crate) fn lock(&self, name: &str, fresh: bool) -> io::Result<Option<File>> {
        let file = self.write_file(name, if fresh { CREATE_NEW } else { OPEN_ALWAYS })?;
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
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(ERROR_LOCK_VIOLATION as i32) {
                return Ok(None);
            }
            return Err(error);
        }
        // Das Schließen des Handles gibt die Bytebereichssperre frei.
        Ok(Some(file))
    }

    pub(crate) fn read(&self, name: &str, limit: usize) -> io::Result<Option<Vec<u8>>> {
        let file = match self.read_file(name) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let mut bytes = Vec::new();
        if file.metadata()?.len() <= limit as u64 {
            file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
            if bytes.len() <= limit {
                return Ok(Some(bytes));
            }
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Private file exceeds the byte limit",
        ))
    }

    pub(crate) fn publish(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let target = self.member(name)?;
        match self.read_file(name) {
            Ok(_) => (),
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(error),
        }
        let temporary = format!(".fastra-{}.tmp", gtk::glib::uuid_string_random());
        let mut file = self.write_file(&temporary, CREATE_NEW)?;
        let temporary = self.member(&temporary)?;
        let result = (|| {
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
            win(unsafe {
                MoveFileExW(
                    wide(temporary.as_os_str()).as_ptr(),
                    wide(target.as_os_str()).as_ptr(),
                    MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
                )
            })
        })();
        if result.is_err() {
            let _ = fs::remove_file(temporary);
        }
        result
    }

    pub(crate) fn remove(&self, name: &str) -> io::Result<()> {
        let path = self.member(name)?;
        fastra_io::check_runtime_path(&path)?;
        let file = match OpenOptions::new()
            .access_mode(DELETE | FILE_READ_ATTRIBUTES | READ_CONTROL | SYNCHRONIZE)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Expected a regular private file",
            ));
        }
        fastra_io::check_runtime_file(&file)?;
        Access::current()?.verify(&file)?;
        if stamp(&file)?.6 != 1 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Unexpected hard link",
            ));
        }
        // Windows löscht genau die geprüfte Datei beim Schließen dieses Handles.
        let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
        win(unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfo,
                (&disposition as *const FILE_DISPOSITION_INFO).cast(),
                size_of::<FILE_DISPOSITION_INFO>() as u32,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_file_removal_is_idempotent() {
        let root = tempfile::tempdir_in(".").unwrap();
        let directory =
            PrivateDirectory::open(&fs::canonicalize(root.path()).unwrap().join("private"))
                .unwrap();
        directory.publish("entry", b"private").unwrap();
        directory.remove("entry").unwrap();
        assert_eq!(directory.read("entry", 32).unwrap(), None);
        directory.remove("entry").unwrap();
    }

    #[test]
    fn private_file_removal_rejects_hardlinks() {
        let root = tempfile::tempdir_in(".").unwrap();
        let directory =
            PrivateDirectory::open(&fs::canonicalize(root.path()).unwrap().join("private"))
                .unwrap();
        directory.publish("entry", b"private").unwrap();
        fs::hard_link(
            directory.location().join("entry"),
            directory.location().join("alias"),
        )
        .unwrap();
        assert_eq!(
            directory.remove("entry").unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        assert_eq!(
            fs::read(directory.location().join("entry")).unwrap(),
            b"private"
        );
        assert_eq!(
            fs::read(directory.location().join("alias")).unwrap(),
            b"private"
        );
    }
}
