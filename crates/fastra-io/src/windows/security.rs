use super::*;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::{ffi::c_void, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{LocalFree, ERROR_SUCCESS, HANDLE},
    Security::{
        AddAce,
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            GetSecurityInfo, SetSecurityInfo, SE_FILE_OBJECT,
        },
        EqualSid, GetAce, GetLengthSid, GetSecurityDescriptorControl, GetTokenInformation,
        InitializeAcl, IsValidAcl, IsValidSid, SetKernelObjectSecurity, TokenOwner, TokenUser,
        ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ATTRIBUTE_SECURITY_INFORMATION,
        DACL_SECURITY_INFORMATION, GROUP_SECURITY_INFORMATION, INHERITED_ACE,
        LABEL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION,
        PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
        SCOPE_SECURITY_INFORMATION, SE_DACL_PROTECTED, TOKEN_INFORMATION_CLASS, TOKEN_OWNER,
        TOKEN_QUERY, TOKEN_USER, UNPROTECTED_DACL_SECURITY_INFORMATION,
    },
    System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    },
};

const INFORMATION: u32 =
    OWNER_SECURITY_INFORMATION | GROUP_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;

struct LocalAllocation(*mut c_void);
impl Drop for LocalAllocation {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

fn process_token(process: HANDLE) -> Result<OwnedHandle> {
    let mut handle = null_mut();
    fs::win(unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut handle) })?;
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

fn token_information(token: &OwnedHandle, class: TOKEN_INFORMATION_CLASS) -> Result<Vec<usize>> {
    let mut len = 0;
    unsafe { GetTokenInformation(token.as_raw_handle(), class, null_mut(), 0, &mut len) };
    if len == 0 || len > 65536 {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] security.rs:{} UnsupportedMetadata in token_information: class={class}, len={len}, error={}",
            line!(),
            io::Error::last_os_error()
        );
        return Err(Error::UnsupportedMetadata);
    }
    let mut buffer = vec![0usize; (len as usize).div_ceil(size_of::<usize>())];
    fs::win(unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            class,
            buffer.as_mut_ptr().cast(),
            len,
            &mut len,
        )
    })?;
    Ok(buffer)
}

fn user_sid(buffer: &[usize]) -> PSID {
    unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid }
}

fn token_user() -> Result<Vec<usize>> {
    token_information(&process_token(unsafe { GetCurrentProcess() })?, TokenUser)
}

pub(crate) fn same_process_user(pid: u32) -> Result<bool> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    let process = unsafe { OwnedHandle::from_raw_handle(process) };
    let peer = token_information(&process_token(process.as_raw_handle())?, TokenUser)?;
    let current = token_user()?;
    Ok(unsafe { EqualSid(user_sid(&peer), user_sid(&current)) != 0 })
}

pub(crate) fn user_sid_string() -> Result<String> {
    let token = token_user()?;
    let mut text = null_mut();
    fs::win(unsafe { ConvertSidToStringSidW(user_sid(&token), &mut text) })?;
    let _allocation = LocalAllocation(text.cast());
    let mut len = 0;
    while unsafe { *text.add(len) } != 0 {
        len += 1;
    }
    String::from_utf16(unsafe { std::slice::from_raw_parts(text, len) }).map_err(|_error| {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] security.rs:{} UnsupportedMetadata in user_sid_string: {_error}",
            line!()
        );
        Error::UnsupportedMetadata
    })
}

pub(crate) struct UserSecurity(LocalAllocation);
impl UserSecurity {
    pub(crate) fn new(inherit: bool) -> Result<Self> {
        let sid = user_sid_string()?;
        let flags = if inherit { "OICI" } else { "" };
        let sddl = fs::wide(OsStr::new(&format!("O:{sid}D:P(A;{flags};FA;;;{sid})")));
        let mut descriptor = null_mut();
        fs::win(unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                1,
                &mut descriptor,
                null_mut(),
            )
        })?;
        Ok(Self(LocalAllocation(descriptor)))
    }

    pub(crate) fn descriptor(&self) -> PSECURITY_DESCRIPTOR {
        self.0 .0
    }
}

pub(super) struct FileSecurity {
    _allocation: LocalAllocation,
    owner: PSID,
    group: PSID,
    dacl: *mut ACL,
    label: Option<Vec<u8>>,
    protected: bool,
    #[cfg(test)]
    control: u16,
}

fn security(handle: HANDLE, file: bool) -> Result<FileSecurity> {
    let mut descriptor = null_mut();
    let mut owner = null_mut();
    let mut group = null_mut();
    let mut dacl = null_mut();
    let mut policy = null_mut();
    let additional = if file {
        LABEL_SECURITY_INFORMATION | ATTRIBUTE_SECURITY_INFORMATION | SCOPE_SECURITY_INFORMATION
    } else {
        0
    };
    let code = unsafe {
        GetSecurityInfo(
            handle,
            SE_FILE_OBJECT,
            INFORMATION | additional,
            &mut owner,
            &mut group,
            &mut dacl,
            &mut policy,
            &mut descriptor,
        )
    };
    if code != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(code as i32).into());
    }
    let allocation = LocalAllocation(descriptor);
    let label = if file && !policy.is_null() {
        if unsafe { IsValidAcl(policy) == 0 || (*policy).AceCount > 1 } {
            #[cfg(test)]
            eprintln!(
                "[fastra-io-test] security.rs:{} UnsupportedMetadata in security: policy ACL valid={}, ACE count={}",
                line!(),
                unsafe { IsValidAcl(policy) != 0 },
                unsafe { (*policy).AceCount }
            );
            return Err(Error::UnsupportedMetadata);
        }
        if unsafe { (*policy).AceCount } == 1 {
            let mut entry = null_mut();
            fs::win(unsafe { GetAce(policy, 0, &mut entry) })?;
            let header = unsafe { &*entry.cast::<ACE_HEADER>() };
            // Nur ein Mandatory Label ist zulässig. Ressourcenattribute und
            // zentrale Zugriffsrichtlinien bleiben für Austausche gesperrt.
            if header.AceType != 0x11 {
                // SYSTEM_MANDATORY_LABEL_ACE_TYPE
                #[cfg(test)]
                eprintln!(
                    "[fastra-io-test] security.rs:{} UnsupportedMetadata in security: policy ACE type={:#x}, flags={:#x}",
                    line!(),
                    header.AceType, header.AceFlags
                );
                return Err(Error::UnsupportedMetadata);
            }
            Some(unsafe {
                std::slice::from_raw_parts(entry.cast::<u8>(), usize::from(header.AceSize)).to_vec()
            })
        } else {
            None
        }
    } else {
        None
    };
    let mut control = 0;
    let mut revision = 0;
    fs::win(unsafe { GetSecurityDescriptorControl(descriptor, &mut control, &mut revision) })?;
    if owner.is_null()
        || group.is_null()
        || dacl.is_null()
        || unsafe { IsValidSid(owner) == 0 || IsValidSid(group) == 0 || IsValidAcl(dacl) == 0 }
    {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] security.rs:{} UnsupportedMetadata in security: control={control:#x}, valid owner={}, group={}, DACL={}",
            line!(),
            !owner.is_null() && unsafe { IsValidSid(owner) != 0 },
            !group.is_null() && unsafe { IsValidSid(group) != 0 },
            !dacl.is_null() && unsafe { IsValidAcl(dacl) != 0 }
        );
        return Err(Error::UnsupportedMetadata);
    }
    Ok(FileSecurity {
        _allocation: allocation,
        owner,
        group,
        dacl,
        label,
        protected: u32::from(control) & SE_DACL_PROTECTED as u32 != 0,
        #[cfg(test)]
        control,
    })
}

pub(super) fn file_security(file: &File) -> Result<FileSecurity> {
    security(fs::raw(file), true)
}

impl FileSecurity {
    pub(super) fn digest(&self) -> [u8; 32] {
        let mut digest = Sha256::new();
        digest.update([u8::from(self.protected)]);
        for sid in [self.owner, self.group] {
            let len = unsafe { GetLengthSid(sid) } as usize;
            digest.update(len.to_le_bytes());
            digest.update(unsafe { std::slice::from_raw_parts(sid.cast::<u8>(), len) });
        }
        let acl = unsafe { &*self.dacl };
        digest.update(acl.AceCount.to_le_bytes());
        let mut offset = size_of::<ACL>();
        let bytes =
            unsafe { std::slice::from_raw_parts(self.dacl.cast::<u8>(), usize::from(acl.AclSize)) };
        // NTFS kann beim Verschieben zwischen Verzeichnissen (FileRenameInformationEx)
        // INHERITED_ACE-Einträge zur Wahrung effektiver Rechte als explizite ACEs
        // materialisieren und dabei explizite vor geerbten ACEs anordnen.
        // Bei reinen Allow-DACLs (AceType == 0) ist die Reihenfolge kommutativ; sobald
        // auch nur ein Deny- oder sonstiger ACE-Typ vorkommt, bleibt die exakte
        // Reihenfolge vollständig im Hash gebunden.
        let mut raw_entries = Vec::with_capacity(usize::from(acl.AceCount));
        for _ in 0..acl.AceCount {
            let len = u16::from_le_bytes([bytes[offset + 2], bytes[offset + 3]]) as usize;
            raw_entries.push(bytes[offset..offset + len].to_vec());
            offset += len;
        }
        hash_dacl_aces(&mut digest, raw_entries);
        if let Some(label) = &self.label {
            digest.update(label);
        }
        digest.finalize().into()
    }

    fn explicit_dacl(&self) -> Result<Vec<u32>> {
        let acl = unsafe { &*self.dacl };
        let size = u32::from(acl.AclSize);
        let revision = u32::from(acl.AclRevision);
        let mut storage = vec![0u32; (size as usize).div_ceil(size_of::<u32>())];
        let result = storage.as_mut_ptr().cast::<ACL>();
        fs::win(unsafe { InitializeAcl(result, size, revision) })?;
        for index in 0..u32::from(acl.AceCount) {
            let mut entry = null_mut();
            fs::win(unsafe { GetAce(self.dacl, index, &mut entry) })?;
            let header = unsafe { &*entry.cast::<ACE_HEADER>() };
            if header.AceFlags & INHERITED_ACE as u8 == 0 {
                fs::win(unsafe {
                    AddAce(result, revision, u32::MAX, entry, u32::from(header.AceSize))
                })?;
            }
        }
        Ok(storage)
    }

    pub(super) fn restore_on(&self, file: &File) -> Result<()> {
        let current = file_security(file)?;
        if current.label != self.label {
            #[cfg(test)]
            eprintln!(
                "[fastra-io-test] security.rs:{} UnsupportedMetadata in restore_on: mandatory label differs, source control={:#x}, staged control={:#x}",
                line!(),
                self.control, current.control
            );
            return Err(Error::UnsupportedMetadata);
        }
        let expected = self.digest();
        if current.digest() == expected {
            return Ok(());
        }
        let mut information = DACL_SECURITY_INFORMATION;
        if unsafe { EqualSid(self.owner, current.owner) } == 0 {
            information |= OWNER_SECURITY_INFORMATION;
        }
        if unsafe { EqualSid(self.group, current.group) } == 0 {
            information |= GROUP_SECURITY_INFORMATION;
        }
        if !self.protected {
            // SetSecurityInfo kann die geerbten ACEs aus der privaten
            // Journal-DACL neu ableiten. Zuerst den vollständigen
            // Deskriptor direkt am offenen Dateihandle versuchen.
            let result = fs::win(unsafe {
                SetKernelObjectSecurity(fs::raw(file), information, self._allocation.0)
            });
            if result.is_ok() && file_security(file)?.digest() == expected {
                return Ok(());
            }
            #[cfg(test)]
            if let Err(error) = result {
                eprintln!(
                    "[fastra-io-test] restore_on: SetKernelObjectSecurity information={information:#x}, error={error}"
                );
            }
        }
        let mut explicit;
        let (protection, dacl) = if self.protected {
            (PROTECTED_DACL_SECURITY_INFORMATION, self.dacl)
        } else {
            // Übergebene geerbte ACEs würden zu expliziten Einträgen.
            explicit = self.explicit_dacl()?;
            (
                UNPROTECTED_DACL_SECURITY_INFORMATION,
                explicit.as_mut_ptr().cast(),
            )
        };
        let owner = if information & OWNER_SECURITY_INFORMATION != 0 {
            self.owner
        } else {
            null_mut()
        };
        let group = if information & GROUP_SECURITY_INFORMATION != 0 {
            self.group
        } else {
            null_mut()
        };
        let result = unsafe {
            SetSecurityInfo(
                fs::raw(file),
                SE_FILE_OBJECT,
                information | protection,
                owner,
                group,
                dacl,
                null_mut(),
            )
        };
        if result != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(result as i32).into());
        }
        if file_security(file)?.digest() == expected {
            return Ok(());
        }
        if !self.protected {
            // Die private Journal-ACL liefert andere geerbte ACEs als das
            // Zielverzeichnis. Übernehme den Deskriptor am Dateihandle ohne
            // erneute Vererbung aus dem Journal.
            fs::win(unsafe {
                SetKernelObjectSecurity(
                    fs::raw(file),
                    DACL_SECURITY_INFORMATION,
                    self._allocation.0,
                )
            })?;
        }
        let restored = file_security(file)?;
        if restored.digest() != expected {
            #[cfg(test)]
            eprintln!(
                "[fastra-io-test] security.rs:{} UnsupportedMetadata in restore_on: information={:#x}, source control={:#x}, restored control={:#x}, source ACEs={}, restored ACEs={}, owner matches={}, group matches={}, label matches={}",
                line!(),
                information | protection,
                self.control,
                restored.control,
                unsafe { (*self.dacl).AceCount },
                unsafe { (*restored.dacl).AceCount },
                unsafe { EqualSid(self.owner, restored.owner) != 0 },
                unsafe { EqualSid(self.group, restored.group) != 0 },
                self.label == restored.label
            );
            return Err(Error::UnsupportedMetadata);
        }
        Ok(())
    }
}

pub(crate) fn verify_private(handle: HANDLE, protected: bool) -> Result<()> {
    let token = process_token(unsafe { GetCurrentProcess() })?;
    let user = token_information(&token, TokenUser)?;
    let sid = user_sid(&user);
    let owner = token_information(&token, TokenOwner)?;
    // Bei SYSTEM und Administratoren kann der Standardbesitzer des Tokens
    // vom Benutzer abweichen. Die DACL muss weiterhin nur dem Benutzer gelten.
    let token_owner = unsafe { (*owner.as_ptr().cast::<TOKEN_OWNER>()).Owner };
    let descriptor = security(handle, false)?;
    let owner_matches = unsafe {
        EqualSid(descriptor.owner, sid) != 0 || EqualSid(descriptor.owner, token_owner) != 0
    };
    let ace_count = unsafe { (*descriptor.dacl).AceCount };
    if (protected && !descriptor.protected) || !owner_matches || ace_count != 1 {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] security.rs:{} UnsupportedMetadata in verify_private: control={:#x}, require_protected={protected}, owner_matches={owner_matches}, ACE count={ace_count}",
            line!(),
            descriptor.control
        );
        return Err(Error::UnsupportedMetadata);
    }
    let mut entry = null_mut();
    fs::win(unsafe { GetAce(descriptor.dacl, 0, &mut entry) })?;
    let ace = unsafe { &*entry.cast::<ACCESS_ALLOWED_ACE>() };
    if ace.Header.AceType != 0 // ACCESS_ALLOWED_ACE_TYPE
        || protected && ace.Header.AceFlags & INHERITED_ACE as u8 != 0
        || unsafe { EqualSid((&ace.SidStart as *const u32).cast_mut().cast(), sid) == 0 }
    {
        #[cfg(test)]
        eprintln!(
            "[fastra-io-test] security.rs:{} UnsupportedMetadata in verify_private: control={:#x}, require_protected={protected}, ACE type={:#x}, flags={:#x}, mask={:#x}",
            line!(),
            descriptor.control, ace.Header.AceType, ace.Header.AceFlags, ace.Mask
        );
        return Err(Error::UnsupportedMetadata);
    }
    Ok(())
}

fn hash_dacl_aces(digest: &mut Sha256, mut raw_entries: Vec<Vec<u8>>) {
    let all_allow = raw_entries
        .iter()
        .all(|entry| entry.first().copied() == Some(0));
    digest.update([u8::from(all_allow)]);
    if all_allow {
        for entry in &mut raw_entries {
            if entry.len() >= 2 {
                entry[1] &= !(INHERITED_ACE as u8);
            }
        }
        raw_entries.sort();
    }
    for entry in raw_entries {
        digest.update((entry.len() as u16).to_le_bytes());
        digest.update(&entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dacl_hash(entries: Vec<Vec<u8>>) -> [u8; 32] {
        let mut digest = Sha256::new();
        hash_dacl_aces(&mut digest, entries);
        digest.finalize().into()
    }

    #[test]
    fn swapped_allow_and_deny_aces_have_distinct_digests() {
        let allow_a = vec![0x00, 0x00, 0x08, 0x00, 0x1f, 0x01, 0xff, 0x01];
        let allow_b_inherited = vec![0x00, INHERITED_ACE as u8, 0x08, 0x00, 0x1f, 0x01, 0xff, 0x02];
        let allow_b_explicit = vec![0x00, 0x00, 0x08, 0x00, 0x1f, 0x01, 0xff, 0x02];
        let deny = vec![0x01, 0x00, 0x08, 0x00, 0x1f, 0x01, 0xff, 0x03];

        // Reine Allow-DACL bleibt bei NTFS-Vererbungswechsel stabil.
        assert_eq!(
            dacl_hash(vec![allow_a.clone(), allow_b_inherited]),
            dacl_hash(vec![allow_b_explicit, allow_a.clone()]),
        );
        // Sobald eine Deny-Regel vorkommt, ändert eine Vertauschung den Fingerabdruck.
        assert_ne!(
            dacl_hash(vec![allow_a.clone(), deny.clone()]),
            dacl_hash(vec![deny, allow_a]),
        );
    }
}
