//! Begrenzter Worker-Prozess und binärer Transport für Windows.
use fastra_process::{self as process, Cancellation, Environment, Policy};
use std::{
    cell::Cell,
    ffi::{OsStr, OsString},
    io,
    mem::{offset_of, size_of, size_of_val},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{LocalFree, ERROR_ALREADY_EXISTS, GENERIC_ALL, HANDLE, LUID, WAIT_OBJECT_0},
    Security::{
        Authorization::{
            ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertSidToStringSidW,
            ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW,
            SetEntriesInAclW, SetNamedSecurityInfoW, EXPLICIT_ACCESS_W, GRANT_ACCESS,
            SDDL_REVISION_1, SE_FILE_OBJECT, TRUSTEE_IS_SID, TRUSTEE_IS_UNKNOWN,
        },
        CreateRestrictedToken, CreateWellKnownSid,
        Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG},
        EqualSid, FreeSid, GetSecurityDescriptorSacl, GetSidIdentifierAuthority,
        GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, GetUserObjectSecurity,
        ImpersonateLoggedOnUser,
        Isolation::{CreateAppContainerProfile, DeleteAppContainerProfile},
        LogonUserW, LookupPrivilegeValueW, RevertToSelf, SetTokenInformation, TokenGroups,
        TokenIntegrityLevel, TokenMandatoryPolicy, TokenPrivileges, TokenUser,
        WinBuiltinAdministratorsSid, WinLowLabelSid, ACL, CONTAINER_INHERIT_ACE,
        DACL_SECURITY_INFORMATION, DISABLE_MAX_PRIVILEGE, INHERIT_ONLY_ACE,
        LABEL_SECURITY_INFORMATION, LOGON32_LOGON_NEW_CREDENTIALS, LOGON32_PROVIDER_WINNT50,
        OBJECT_INHERIT_ACE, OWNER_SECURITY_INFORMATION, PSID, SECURITY_ATTRIBUTES,
        SID_AND_ATTRIBUTES, TOKEN_ADJUST_DEFAULT, TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE,
        TOKEN_GROUPS, TOKEN_MANDATORY_LABEL, TOKEN_MANDATORY_POLICY, TOKEN_PRIVILEGES, TOKEN_QUERY,
        TOKEN_USER,
    },
    Storage::FileSystem::{
        DELETE, FILE_DELETE_CHILD, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
        FILE_TRAVERSE, STANDARD_RIGHTS_REQUIRED,
    },
    System::{
        Console::{GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE},
        JobObjects::{
            CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_JOB_MEMORY,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
        },
        StationsAndDesktops::{
            CloseDesktop, CloseWindowStation, CreateDesktopW, CreateWindowStationW,
            GetProcessWindowStation, GetUserObjectInformationW, SetProcessWindowStation, HDESK,
            HWINSTA, UOI_NAME,
        },
        Threading::{
            CreateProcessAsUserW, DeleteProcThreadAttributeList, GetCurrentProcess,
            GetExitCodeProcess, InitializeProcThreadAttributeList, OpenProcessToken,
            UpdateProcThreadAttribute, WaitForSingleObject, DETACHED_PROCESS,
            EXTENDED_STARTUPINFO_PRESENT, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            PROC_THREAD_ATTRIBUTE_JOB_LIST, STARTF_USESTDHANDLES, STARTUPINFOEXW,
        },
    },
    UI::WindowsAndMessaging::{CWF_CREATE_ONLY, WINSTA_ALL_ACCESS},
};
mod engine;
pub(crate) use engine::{EnginePeer, EngineTicket};

fn checked(value: i32) -> io::Result<()> {
    if value == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn wide(value: &OsStr) -> io::Result<Vec<u16>> {
    let mut result: Vec<_> = value.encode_wide().collect();
    if result.contains(&0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "embedded NUL"));
    }
    result.push(0);
    Ok(result)
}

const SE_GROUP_ENABLED: u32 = 0x0000_0004;
const SE_GROUP_USE_FOR_DENY_ONLY: u32 = 0x0000_0010;
const SE_GROUP_INTEGRITY: u32 = 0x0000_0020;
const SECURITY_MANDATORY_LOW_RID: u32 = 0x1000;
const SECURITY_MANDATORY_MEDIUM_RID: u32 = 0x2000;
const MANDATORY_POLICY_NO_WRITE_UP: u32 = 0x1;

fn well_known_sid(kind: i32) -> io::Result<[u32; 17]> {
    let mut sid = [0u32; 17];
    let mut length = size_of_val(&sid) as u32;
    checked(unsafe { CreateWellKnownSid(kind, null_mut(), sid.as_mut_ptr().cast(), &mut length) })?;
    Ok(sid)
}

fn set_low_integrity_label(path: &Path) -> io::Result<()> {
    let label = wide(OsStr::new("S:(ML;OICI;NW;;;LW)"))?;
    let path = wide(path.as_os_str())?;
    let mut descriptor = LocalAllocation(null_mut());
    checked(unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            label.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor.0,
            null_mut(),
        )
    })?;
    let mut present = 0;
    let mut defaulted = 0;
    let mut sacl = null_mut();
    checked(unsafe {
        GetSecurityDescriptorSacl(descriptor.0, &mut present, &mut sacl, &mut defaulted)
    })?;
    if present == 0 || sacl.is_null() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    result_code(unsafe {
        SetNamedSecurityInfoW(
            path.as_ptr(),
            SE_FILE_OBJECT,
            LABEL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            null_mut(),
            sacl,
        )
    })
}

struct LocalAllocation(*mut std::ffi::c_void);
impl Drop for LocalAllocation {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

fn result_code(code: u32) -> io::Result<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}

pub(crate) fn allow_private_writes(path: &Path) -> io::Result<()> {
    // Nur das temporäre Arbeitsverzeichnis erhält das vererbbare Low-Integrity-Label,
    // damit der Low-Integrity-LSP-Worker dort schreiben darf, Medium-Projekte aber tabu bleiben.
    set_low_integrity_label(path)
}

fn grant(path: &Path, sid: PSID, permissions: &[(u32, u32)]) -> io::Result<()> {
    let mut path = wide(path.as_os_str())?;
    let mut old_acl: *mut ACL = null_mut();
    let mut descriptor = LocalAllocation(null_mut());
    result_code(unsafe {
        GetNamedSecurityInfoW(
            path.as_mut_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut old_acl,
            null_mut(),
            &mut descriptor.0,
        )
    })?;
    if old_acl.is_null() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Private directory has no DACL",
        ));
    }
    let entries: Vec<_> = permissions
        .iter()
        .map(|&(access, inheritance)| {
            let mut entry = EXPLICIT_ACCESS_W {
                grfAccessPermissions: access,
                grfAccessMode: GRANT_ACCESS,
                grfInheritance: inheritance,
                ..Default::default()
            };
            entry.Trustee.TrusteeForm = TRUSTEE_IS_SID;
            entry.Trustee.TrusteeType = TRUSTEE_IS_UNKNOWN;
            entry.Trustee.ptstrName = sid.cast();
            entry
        })
        .collect();
    let mut acl = null_mut();
    result_code(unsafe {
        SetEntriesInAclW(entries.len() as u32, entries.as_ptr(), old_acl, &mut acl)
    })?;
    let _acl = LocalAllocation(acl.cast());
    result_code(unsafe {
        SetNamedSecurityInfoW(
            path.as_mut_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            acl,
            null_mut(),
        )
    })
}

struct ContainerSid(PSID);
impl Drop for ContainerSid {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { FreeSid(self.0) };
        }
    }
}

fn appcontainer_result(hr: i32) -> io::Result<()> {
    if hr < 0 {
        Err(io::Error::other(format!(
            "AppContainer HRESULT 0x{:08X}",
            hr as u32
        )))
    } else {
        Ok(())
    }
}

fn delete_profile(name: &str, wide_name: &[u16]) -> io::Result<()> {
    appcontainer_result(unsafe { DeleteAppContainerProfile(wide_name.as_ptr()) })
        .map_err(|error| io::Error::other(format!("DeleteAppContainerProfile ({name}): {error}")))
}

pub(crate) struct AppContainer {
    name: String,
    wide_name: Vec<u16>,
    sid: ContainerSid,
    closed: Cell<bool>,
}

impl AppContainer {
    pub(crate) fn new(work: &Path) -> io::Result<Self> {
        let suffix = work
            .file_name()
            .and_then(OsStr::to_str)
            .filter(|name| {
                name.len() <= 32 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            })
            .ok_or(io::ErrorKind::InvalidInput)?;
        let name = format!("Fastra.Macro.{}.{suffix}", std::process::id());
        let wide_name = wide(OsStr::new(&name))?;
        let mut sid = ContainerSid(null_mut());
        appcontainer_result(unsafe {
            CreateAppContainerProfile(
                wide_name.as_ptr(),
                wide_name.as_ptr(),
                wide_name.as_ptr(),
                null(),
                0,
                &mut sid.0,
            )
        })?;
        if sid.0.is_null() {
            let error = "AppContainer profile has no SID";
            return Err(io::Error::other(match delete_profile(&name, &wide_name) {
                Ok(()) => error.to_owned(),
                Err(cleanup) => format!("{error}; {cleanup}"),
            }));
        }
        Ok(Self {
            name,
            wide_name,
            sid,
            closed: Cell::new(false),
        })
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn close(&self) -> io::Result<()> {
        if self.closed.replace(true) {
            return Ok(());
        }
        delete_profile(&self.name, &self.wide_name)
    }

    pub(crate) fn allow_runtime(&self, path: &Path) -> io::Result<()> {
        grant(
            path,
            self.sid.0,
            &[(
                FILE_GENERIC_READ | FILE_GENERIC_EXECUTE,
                CONTAINER_INHERIT_ACE | OBJECT_INHERIT_ACE,
            )],
        )
    }

    pub(crate) fn allow_project(&self, path: &Path) -> io::Result<()> {
        let read_write = FILE_GENERIC_READ | FILE_GENERIC_WRITE | DELETE;
        grant(
            path,
            self.sid.0,
            &[
                (
                    read_write | FILE_TRAVERSE | FILE_DELETE_CHILD,
                    CONTAINER_INHERIT_ACE,
                ),
                (read_write, OBJECT_INHERIT_ACE | INHERIT_ONLY_ACE),
            ],
        )?;
        // AppContainer läuft auf niedriger Integritätsstufe. Neue Projektdateien
        // und Unterordner müssen diese Stufe erben, damit die DACL Schreibzugriff erlaubt.
        set_low_integrity_label(path)
    }
}

impl Drop for AppContainer {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            eprintln!("{error}");
        }
    }
}

pub(crate) fn frame(payload: &[u8]) -> Vec<u8> {
    let mut bytes = format!("Content-Length: {}\r\n\r\n", payload.len()).into_bytes();
    bytes.extend_from_slice(payload);
    bytes
}

pub(crate) fn payload(bytes: &[u8]) -> io::Result<&[u8]> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid worker frame");
    let end = bytes
        .windows(4)
        .take(64)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(invalid)?;
    let len = bytes[..end]
        .strip_prefix(b"Content-Length: ")
        .and_then(|len| std::str::from_utf8(len).ok())
        .and_then(|len| len.parse::<usize>().ok())
        .ok_or_else(invalid)?;
    let body = &bytes[end + 4..];
    if len != body.len() {
        return Err(invalid());
    }
    Ok(body)
}

pub(crate) fn run_worker(
    mode: &str,
    directory: &Path,
    runtime: &Path,
    input: &[u8],
    policy: Policy,
    cancel: &Cancellation,
) -> Result<process::Output, process::Error> {
    let app = std::env::current_exe().map_err(|error| process::Error::Launch(error.to_string()))?;
    let worker = app.with_file_name("fastra-4d-worker.exe");
    let (_parents, _held) = crate::secure_path::open_chain(&worker, false)
        .map_err(|error| process::Error::Launch(error.to_string()))?;
    let arguments = if mode == "--fastra-4d-macro-worker" {
        vec![mode.into()]
    } else {
        vec!["--fastra-restricted-worker".into(), mode.into()]
    };
    process::run_with_input_in(
        process::Domain::Isolated,
        &worker,
        directory,
        &arguments,
        input,
        policy,
        cancel,
        &private_environment(directory, runtime)?,
    )
}

pub(crate) fn private_environment(
    directory: &Path,
    runtime: &Path,
) -> Result<Environment, process::Error> {
    let remove_prefixes = std::env::vars_os()
        .map(|(name, _)| name)
        .filter(|name| {
            !name.eq_ignore_ascii_case("SystemRoot") && !name.eq_ignore_ascii_case("WINDIR")
        })
        .collect();
    let home = directory.as_os_str().to_owned();
    let system = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .ok_or(process::Error::InvalidPolicy)?;
    let runtime_dir = runtime.parent().ok_or(process::Error::InvalidPolicy)?;
    let path = std::env::join_paths([runtime_dir, &system.join("System32"), &system])
        .map_err(|_| process::Error::InvalidPolicy)?;
    Ok(Environment {
        remove_prefixes,
        // USERPROFILE darf nicht auf einen leeren Temp-Ordner zeigen (tool4d.exe beendet
        // sich sonst im LSP-Modus sofort mit Exit 0). Den echten Roaming-Ordner
        // für tool4d bereitet der Aufrufer vor, ohne ihm ein Low-Label zu geben.
        set: ["TEMP", "TMP", "APPDATA", "LOCALAPPDATA"]
            .into_iter()
            .map(|name| (OsString::from(name), home.clone()))
            .chain([(OsString::from("PATH"), path)])
            .collect(),
    })
}

fn query_token_info(token: HANDLE, class: i32) -> io::Result<Vec<usize>> {
    let mut needed = 0u32;
    unsafe { GetTokenInformation(token, class, null_mut(), 0, &mut needed) };
    if needed == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut buffer = vec![0usize; (needed as usize).div_ceil(size_of::<usize>())];
    checked(unsafe {
        GetTokenInformation(
            token,
            class,
            buffer.as_mut_ptr().cast(),
            (buffer.len() * size_of::<usize>()) as u32,
            &mut needed,
        )
    })?;
    Ok(buffer)
}

fn token_integrity_rid(token: HANDLE) -> io::Result<u32> {
    let buffer = query_token_info(token, TokenIntegrityLevel)?;
    let label = unsafe { &*(buffer.as_ptr() as *const TOKEN_MANDATORY_LABEL) };
    let sid = label.Label.Sid;
    if sid.is_null() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Token has no integrity SID",
        ));
    }
    let authority = unsafe { *GetSidIdentifierAuthority(sid) };
    let count = unsafe { *GetSidSubAuthorityCount(sid) };
    // Mandatory-Label-Authority ist S-1-16-<RID>.
    if authority.Value != [0, 0, 0, 0, 0, 16] || count != 1 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Unexpected integrity authority",
        ));
    }
    Ok(unsafe { *GetSidSubAuthority(sid, 0) })
}

fn current_user_sid_string(token: HANDLE) -> io::Result<String> {
    let buffer = query_token_info(token, TokenUser)?;
    let user = unsafe { &*(buffer.as_ptr() as *const TOKEN_USER) };
    let mut raw = null_mut();
    checked(unsafe { ConvertSidToStringSidW(user.User.Sid, &mut raw) })?;
    let _guard = LocalAllocation(raw.cast());
    let mut len = 0usize;
    while unsafe { *raw.add(len) } != 0 {
        len += 1;
    }
    String::from_utf16(unsafe { std::slice::from_raw_parts(raw, len) })
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid user SID string"))
}

pub(crate) fn verify_sandbox_token(token: HANDLE) -> io::Result<()> {
    let rid = token_integrity_rid(token)?;
    if rid > SECURITY_MANDATORY_LOW_RID {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Sandbox token is not Low Integrity",
        ));
    }
    let policy_buf = query_token_info(token, TokenMandatoryPolicy)?;
    let policy = unsafe { &*(policy_buf.as_ptr() as *const TOKEN_MANDATORY_POLICY) };
    if (policy.Policy & MANDATORY_POLICY_NO_WRITE_UP) == 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Sandbox token lacks NO_WRITE_UP policy",
        ));
    }
    let mut change_notify = LUID::default();
    let priv_name = wide(OsStr::new("SeChangeNotifyPrivilege"))?;
    checked(unsafe { LookupPrivilegeValueW(null(), priv_name.as_ptr(), &mut change_notify) })?;
    let priv_buf = query_token_info(token, TokenPrivileges)?;
    let priv_bytes = priv_buf.len() * size_of::<usize>();
    if priv_bytes < size_of::<u32>() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Invalid TokenPrivileges buffer",
        ));
    }
    let priv_ptr = priv_buf.as_ptr().cast::<u8>();
    let priv_count = unsafe { priv_ptr.cast::<u32>().read_unaligned() } as usize;
    let priv_offset = offset_of!(TOKEN_PRIVILEGES, Privileges);
    let priv_elem = size_of::<windows_sys::Win32::Security::LUID_AND_ATTRIBUTES>();
    let priv_end = priv_count
        .checked_mul(priv_elem)
        .and_then(|n| priv_offset.checked_add(n))
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::PermissionDenied, "TokenPrivileges overflow")
        })?;
    if priv_count > 0 && priv_end > priv_bytes {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Truncated TokenPrivileges buffer",
        ));
    }
    for i in 0..priv_count {
        let item = unsafe {
            priv_ptr
                .add(priv_offset + i * priv_elem)
                .cast::<windows_sys::Win32::Security::LUID_AND_ATTRIBUTES>()
                .read_unaligned()
        };
        // DISABLE_MAX_PRIVILEGE entfernt alle Privilegien außer SeChangeNotifyPrivilege;
        // auch deaktivierte Fremdprivilegien werden sicherheitshalber abgelehnt.
        if item.Luid.LowPart != change_notify.LowPart
            || item.Luid.HighPart != change_notify.HighPart
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Sandbox token retains unexpected privilege",
            ));
        }
    }
    let mut admin_sid = well_known_sid(WinBuiltinAdministratorsSid)?;
    let group_buf = query_token_info(token, TokenGroups)?;
    let group_bytes = group_buf.len() * size_of::<usize>();
    if group_bytes < size_of::<u32>() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Invalid TokenGroups buffer",
        ));
    }
    let group_ptr = group_buf.as_ptr().cast::<u8>();
    let group_count = unsafe { group_ptr.cast::<u32>().read_unaligned() } as usize;
    let group_offset = offset_of!(TOKEN_GROUPS, Groups);
    let group_elem = size_of::<SID_AND_ATTRIBUTES>();
    let group_end = group_count
        .checked_mul(group_elem)
        .and_then(|n| group_offset.checked_add(n))
        .ok_or_else(|| io::Error::new(io::ErrorKind::PermissionDenied, "TokenGroups overflow"))?;
    if group_count > 0 && group_end > group_bytes {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Truncated TokenGroups buffer",
        ));
    }
    for i in 0..group_count {
        let group = unsafe {
            group_ptr
                .add(group_offset + i * group_elem)
                .cast::<SID_AND_ATTRIBUTES>()
                .read_unaligned()
        };
        let active = (group.Attributes & SE_GROUP_ENABLED) != 0
            && (group.Attributes & SE_GROUP_USE_FOR_DENY_ONLY) == 0;
        if active && unsafe { EqualSid(group.Sid, admin_sid.as_mut_ptr().cast()) } != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Sandbox token retains active Administrators group",
            ));
        }
    }
    Ok(())
}

fn lsp_caller_token(access: u32) -> io::Result<OwnedHandle> {
    let mut token: HANDLE = null_mut();
    checked(unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | access, &mut token) })?;
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    // Erhöhte Elternprozesse (High Integrity) dürfen keine 4D-LSP-Sandbox starten.
    if token_integrity_rid(token.as_raw_handle())? > SECURITY_MANDATORY_MEDIUM_RID {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Refusing 4D LSP worker launch from elevated process",
        ));
    }
    Ok(token)
}

pub(crate) fn check_lsp_caller() -> io::Result<()> {
    lsp_caller_token(0).map(drop)
}

fn restricted_token() -> io::Result<(OwnedHandle, String)> {
    // Der separate Launcher prüft sein eigenes Token unabhängig vom Aufrufer.
    let token = lsp_caller_token(TOKEN_DUPLICATE | TOKEN_ASSIGN_PRIMARY | TOKEN_ADJUST_DEFAULT)?;
    let user_sid = current_user_sid_string(token.as_raw_handle())?;
    let mut restricted = null_mut();
    checked(unsafe {
        CreateRestrictedToken(
            token.as_raw_handle(),
            DISABLE_MAX_PRIVILEGE,
            0,
            null(),
            0,
            null(),
            0,
            null(),
            &mut restricted,
        )
    })?;
    let restricted = unsafe { OwnedHandle::from_raw_handle(restricted) };
    let mut low_sid = well_known_sid(WinLowLabelSid)?;
    let label = TOKEN_MANDATORY_LABEL {
        Label: SID_AND_ATTRIBUTES {
            Sid: low_sid.as_mut_ptr().cast(),
            Attributes: SE_GROUP_INTEGRITY,
        },
    };
    checked(unsafe {
        SetTokenInformation(
            restricted.as_raw_handle(),
            TokenIntegrityLevel,
            (&label as *const TOKEN_MANDATORY_LABEL).cast(),
            size_of::<TOKEN_MANDATORY_LABEL>() as u32,
        )
    })?;
    // TokenMandatoryPolicy übernimmt NO_WRITE_UP vom Eltern-Token (SetTokenInformation dafür
    // würde SeTcbPrivilege verlangen); verify_sandbox_token prüft NO_WRITE_UP fail-closed.
    verify_sandbox_token(restricted.as_raw_handle())?;
    Ok((restricted, user_sid))
}

fn verify_station_security(winsta: HWINSTA, user_sid: &str) -> io::Result<()> {
    // Nur Besitzer, DACL und Integritätslabel lesen. Ein größerer oder anders
    // aufgebauter Deskriptor als der erwartete wird vorsichtshalber abgelehnt.
    let info = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION | LABEL_SECURITY_INFORMATION;
    let mut descriptor = [0usize; 512];
    let mut needed = 0;
    checked(unsafe {
        GetUserObjectSecurity(
            winsta.cast(),
            &info,
            descriptor.as_mut_ptr().cast(),
            size_of_val(&descriptor) as u32,
            &mut needed,
        )
    })?;
    let mut raw = null_mut();
    let mut length = 0;
    checked(unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor.as_mut_ptr().cast(),
            SDDL_REVISION_1,
            info,
            &mut raw,
            &mut length,
        )
    })?;
    let _guard = LocalAllocation(raw.cast());
    // Windows löst GA bei der Anlage in die konkreten Stationsrechte auf.
    // Genau Benutzer und SYSTEM dürfen zugreifen. Zusätzliche ACEs ablehnen.
    let all = STANDARD_RIGHTS_REQUIRED | WINSTA_ALL_ACCESS as u32;
    let expected =
        format!("O:{user_sid}D:P(A;;{all:#x};;;{user_sid})(A;;{all:#x};;;SY)S:(ML;;NW;;;LW)");
    // length ist die Pufferkapazität. Nur bis einschließlich der ersten
    // Null vergleichen, dahinter kann uninitialisierter Speicher liegen.
    if !expected
        .encode_utf16()
        .chain([0])
        .enumerate()
        .all(|(i, unit)| i < length as usize && unsafe { *raw.add(i) == unit })
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Unexpected owner, permissions or integrity label on 4D window station",
        ));
    }
    Ok(())
}

fn random_id() -> io::Result<u128> {
    let mut random = [0u8; 16];
    let status = unsafe {
        BCryptGenRandom(
            null_mut(),
            random.as_mut_ptr(),
            random.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status < 0 {
        return Err(io::Error::other(format!(
            "BCryptGenRandom: NTSTATUS {status:#010x}"
        )));
    }
    Ok(u128::from_be_bytes(random))
}

// Windows bildet den Stationsnamen aus der Anmelde-ID. Browser und andere
// Programme können diese Station bereits belegen. In diesem Fall darf der
// Launcher weder die vorhandene Station öffnen noch deren Rechte ändern.
fn create_station(sa: &SECURITY_ATTRIBUTES) -> io::Result<HWINSTA> {
    let station = unsafe { CreateWindowStationW(null(), CWF_CREATE_ONLY, GENERIC_ALL, sa) };
    if !station.is_null() {
        return Ok(station);
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() != Some(ERROR_ALREADY_EXISTS as i32) {
        return Err(error);
    }

    // NEW_CREDENTIALS kopiert die lokale Identität mit einer eigenen Anmelde-ID.
    // Es gibt kein echtes Konto und keine Verbindung nach außen. Der Thread
    // verwendet die Kopie ausschließlich für den lokalen Aufruf von USER32.
    let account = wide(OsStr::new("Fastra4D"))?;
    let domain = wide(OsStr::new("localhost"))?;
    let nonce = wide(OsStr::new(&format!("{:032x}", random_id()?)))?;
    let mut session = null_mut();
    checked(unsafe {
        LogonUserW(
            account.as_ptr(),
            domain.as_ptr(),
            nonce.as_ptr(),
            LOGON32_LOGON_NEW_CREDENTIALS,
            LOGON32_PROVIDER_WINNT50,
            &mut session,
        )
    })?;
    let session = unsafe { OwnedHandle::from_raw_handle(session) };
    checked(unsafe { ImpersonateLoggedOnUser(session.as_raw_handle()) })?;
    // Keine vorzeitige Rückkehr zwischen Identitätswechsel und Rückkehr.
    let station = unsafe { CreateWindowStationW(null(), CWF_CREATE_ONLY, GENERIC_ALL, sa) };
    let error = station.is_null().then(io::Error::last_os_error);
    if unsafe { RevertToSelf() } == 0 {
        // Dieser Prozess ist der separate Launcher. Bei unklarer Identität
        // darf er weder den Desktop einrichten noch einen Worker starten.
        std::process::abort();
    }
    match error {
        Some(error) => Err(error),
        None => Ok(station),
    }
}

struct PrivateDesktop {
    winsta: HWINSTA,
    desktop: HDESK,
    lp_desktop: Vec<u16>,
}

impl PrivateDesktop {
    fn create(user_sid: &str) -> io::Result<Self> {
        // CreateDesktopW kann einen vorhandenen Desktop öffnen. Den Namen vor dem
        // Stationswechsel erzeugen und bei einem Fehler des Systemgenerators abbrechen.
        let random = random_id()?;
        let desk_name = format!("Fastra4D_{random:032x}");
        let desk_wide = wide(OsStr::new(&desk_name))?;
        let sddl = wide(OsStr::new(&format!(
            "D:P(A;;GA;;;{user_sid})(A;;GA;;;SY)S:(ML;;NW;;;LW)"
        )))?;
        let mut sd = LocalAllocation(null_mut());
        checked(unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut sd.0,
                null_mut(),
            )
        })?;
        let sa = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.0,
            bInheritHandle: 0,
        };
        let orig_ws = unsafe { GetProcessWindowStation() };
        if orig_ws.is_null() {
            return Err(io::Error::last_os_error());
        }
        let winsta = create_station(&sa)?;
        let mut private = Self {
            winsta,
            desktop: null_mut(),
            lp_desktop: Vec::new(),
        };
        let mut name_buf = [0u16; 256];
        let mut needed = 0u32;
        checked(unsafe {
            GetUserObjectInformationW(
                winsta.cast(),
                UOI_NAME,
                name_buf.as_mut_ptr().cast(),
                (name_buf.len() * size_of::<u16>()) as u32,
                &mut needed,
            )
        })?;
        let ws_len = name_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(name_buf.len());
        let ws_name = String::from_utf16(&name_buf[..ws_len]).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidData, "Invalid WindowStation name")
        })?;
        if ws_name.is_empty() || ws_name.eq_ignore_ascii_case("WinSta0") {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Refusing unnamed or interactive window station for 4D LSP worker",
            ));
        }
        verify_station_security(winsta, user_sid)?;
        private.lp_desktop = wide(OsStr::new(&format!("{ws_name}\\{desk_name}")))?;

        // Der Wechsel wirkt prozessweit. Auch bei einem Fehler von CreateDesktopW
        // erst die ursprüngliche Station wiederherstellen, dann den Fehler melden.
        checked(unsafe { SetProcessWindowStation(winsta) })?;
        private.desktop =
            unsafe { CreateDesktopW(desk_wide.as_ptr(), null(), null(), 0, GENERIC_ALL, &sa) };
        let error = private.desktop.is_null().then(io::Error::last_os_error);
        checked(unsafe { SetProcessWindowStation(orig_ws) })?;
        if let Some(error) = error {
            return Err(error);
        }
        Ok(private)
    }
}

impl Drop for PrivateDesktop {
    fn drop(&mut self) {
        unsafe {
            if !self.desktop.is_null() {
                CloseDesktop(self.desktop);
            }
            CloseWindowStation(self.winsta);
        }
    }
}

struct Attributes {
    pointer: windows_sys::Win32::System::Threading::LPPROC_THREAD_ATTRIBUTE_LIST,
    _storage: Vec<usize>,
}
impl Attributes {
    fn new(count: u32) -> io::Result<Self> {
        let mut size = 0;
        unsafe { InitializeProcThreadAttributeList(null_mut(), count, 0, &mut size) };
        if size == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut storage = vec![0usize; size.div_ceil(size_of::<usize>())];
        let pointer = storage.as_mut_ptr().cast();
        checked(unsafe { InitializeProcThreadAttributeList(pointer, count, 0, &mut size) })?;
        Ok(Self {
            pointer,
            _storage: storage,
        })
    }
    fn add<T>(&self, id: u32, value: &[T]) -> io::Result<()> {
        checked(unsafe {
            UpdateProcThreadAttribute(
                self.pointer,
                0,
                id as usize,
                value.as_ptr().cast(),
                size_of_val(value),
                null_mut(),
                null_mut(),
            )
        })
    }
}
impl Drop for Attributes {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.pointer) }
    }
}

fn launch_restricted(mode: &str) -> io::Result<i32> {
    let (token, user_sid) = restricted_token()?;
    let mut desktop = PrivateDesktop::create(&user_sid)?;
    let job = job()?;
    let executable = std::env::current_exe()?;
    let image = wide(executable.as_os_str())?;
    // Der Imagepfad wird separat übergeben. Die Kommandozeile besteht nur aus festen Argumenten.
    let mut command = wide(OsStr::new(&format!("fastra-4d-worker.exe {mode}")))?;
    let (mut startup, stdio) = startup();
    startup.StartupInfo.lpDesktop = desktop.lp_desktop.as_mut_ptr();
    let attributes = Attributes::new(2)?;
    let jobs = [job.as_raw_handle()];
    attributes.add(PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)?;
    attributes.add(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &stdio)?;
    startup.lpAttributeList = attributes.pointer;
    let mut process = PROCESS_INFORMATION::default();
    checked(unsafe {
        CreateProcessAsUserW(
            token.as_raw_handle(),
            image.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            1,
            DETACHED_PROCESS | EXTENDED_STARTUPINFO_PRESENT,
            null(),
            null(),
            &startup.StartupInfo,
            &mut process,
        )
    })?;
    drop(unsafe { OwnedHandle::from_raw_handle(process.hThread) });
    let child = unsafe { OwnedHandle::from_raw_handle(process.hProcess) };
    wait(&child)
}

fn job() -> io::Result<OwnedHandle> {
    let job = unsafe { CreateJobObjectW(null(), null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }
    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_PROCESS_MEMORY
        | JOB_OBJECT_LIMIT_JOB_MEMORY;
    limits.ProcessMemoryLimit = 3 * 1024 * 1024 * 1024;
    limits.JobMemoryLimit = limits.ProcessMemoryLimit;
    checked(unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of_val(&limits) as u32,
        )
    })?;
    Ok(job)
}

fn startup() -> (STARTUPINFOEXW, [HANDLE; 3]) {
    let stdio = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE]
        .map(|id| unsafe { GetStdHandle(id) });
    let mut startup = STARTUPINFOEXW::default();
    startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    [
        startup.StartupInfo.hStdInput,
        startup.StartupInfo.hStdOutput,
        startup.StartupInfo.hStdError,
    ] = stdio;
    (startup, stdio)
}

fn wait(child: &OwnedHandle) -> io::Result<i32> {
    if unsafe { WaitForSingleObject(child.as_raw_handle(), u32::MAX) } != WAIT_OBJECT_0 {
        return Err(io::Error::last_os_error());
    }
    let mut exit = 0;
    checked(unsafe { GetExitCodeProcess(child.as_raw_handle(), &mut exit) })?;
    Ok(exit as i32)
}

#[doc(hidden)]
pub fn bootstrap() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    let flag = args.next()?;
    match flag.to_str()? {
        "--fastra-lsp-engine" | "--fastra-appcontainer-engine" => {
            return Some(engine::bootstrap(&flag, args).unwrap_or_else(|error| {
                eprintln!("Windows engine launch: {error}");
                1
            }));
        }
        "--fastra-restricted-worker" => {}
        _ => return None,
    }
    let mode = args.next();
    let mode = match mode.as_deref().and_then(OsStr::to_str) {
        Some(mode @ "--fastra-4d-worker") if args.next().is_none() => mode,
        _ => return Some(2),
    };
    Some(launch_restricted(mode).unwrap_or_else(|error| {
        eprintln!("Restricted worker launch: {error}");
        1
    }))
}

#[doc(hidden)]
pub fn has_restricted_token() -> bool {
    let mut token: HANDLE = null_mut();
    if checked(unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }).is_err() {
        return false;
    }
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    verify_sandbox_token(token.as_raw_handle()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Der Stationswechsel gilt prozessweit. Diesen Test allein in einer normalen
    // Windows-Benutzersitzung ausführen.
    #[test]
    #[ignore = "requires a non-elevated Windows session with an isolated test process"]
    fn private_desktop_verifies_station_on_collision() -> io::Result<()> {
        let (_, sid) = restricted_token()?;
        let original = unsafe { GetProcessWindowStation() };
        let first = PrivateDesktop::create(&sid)?;
        assert_eq!(unsafe { GetProcessWindowStation() }, original);
        let mismatch = verify_station_security(first.winsta, "S-1-5-18").unwrap_err();
        assert_eq!(mismatch.kind(), io::ErrorKind::PermissionDenied);
        // Solange die erste Station offen ist, muss der zweite Start eine eigene
        // Station und einen eigenen Desktop erhalten. Die erste bleibt unverändert.
        let next = PrivateDesktop::create(&sid)?;
        verify_station_security(first.winsta, &sid)?;
        let first = first
            .lp_desktop
            .split(|&ch| ch == b'\\' as u16)
            .collect::<Vec<_>>();
        let second = next
            .lp_desktop
            .split(|&ch| ch == b'\\' as u16)
            .collect::<Vec<_>>();
        assert_eq!(first.len(), 2);
        assert_eq!(second.len(), 2);
        assert_ne!(first[0], second[0]);
        assert_ne!(first[1], second[1]);
        assert_eq!(unsafe { GetProcessWindowStation() }, original);
        Ok(())
    }

    #[test]
    fn frame_preserves_crlf_and_counts_payload_bytes() {
        let bytes = "Grüße\nZeile\r\n".as_bytes();
        let framed = frame(bytes);
        assert_eq!(payload(&framed).unwrap(), bytes);
        assert!(payload(&framed[..framed.len() - 1]).is_err());
    }
}
