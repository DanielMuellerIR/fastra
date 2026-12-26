use super::*;
use std::{io::Write, path::PathBuf};
use windows_sys::Win32::{
    Foundation::{FILETIME, WAIT_TIMEOUT},
    Security::{
        EqualSid, GetTokenInformation, Isolation::DeriveAppContainerSidFromAppContainerName,
        TokenAppContainerSid, TokenCapabilities, TokenIsAppContainer, SECURITY_CAPABILITIES,
        TOKEN_APPCONTAINER_INFORMATION,
    },
    Storage::FileSystem::SYNCHRONIZE,
    System::Threading::{
        CreateProcessW, GetProcessTimes, OpenProcess, ResumeThread, CREATE_SUSPENDED,
        PROCESS_QUERY_LIMITED_INFORMATION, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
    },
};

pub(super) fn bootstrap(flag: &OsStr, mut args: impl Iterator<Item = OsString>) -> io::Result<i32> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "Invalid engine launch request");
    let lsp = flag == "--fastra-lsp-engine";
    let profile = if lsp {
        if !has_restricted_token() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        None
    } else {
        let name = args.next().ok_or_else(invalid)?;
        if !name
            .to_str()
            .is_some_and(|name| name.starts_with("Fastra.Macro."))
        {
            return Err(invalid());
        }
        let name = wide(&name)?;
        let mut sid = ContainerSid(null_mut());
        appcontainer_result(unsafe {
            DeriveAppContainerSidFromAppContainerName(name.as_ptr(), &mut sid.0)
        })?;
        if sid.0.is_null() {
            return Err(io::Error::other("AppContainer profile has no SID"));
        }
        Some(sid)
    };
    let executable = PathBuf::from(args.next().ok_or_else(invalid)?);
    let (_parents, _held) = crate::secure_path::open_chain(&executable, false)?;
    let args: Vec<OsString> = args.collect();
    if lsp
        && !matches!(args.as_slice(), [arg] if arg.to_str().and_then(|arg| arg.strip_prefix("--lsp=")).and_then(|port| port.parse::<u16>().ok()).is_some())
    {
        return Err(invalid());
    }
    let job = job()?;
    let jobs = [job.as_raw_handle()];
    let (mut startup, stdio) = startup();
    let capabilities = profile.as_ref().map(|sid| SECURITY_CAPABILITIES {
        AppContainerSid: sid.0,
        Capabilities: null_mut(),
        CapabilityCount: 0,
        Reserved: 0,
    });
    let attributes = Attributes::new(if capabilities.is_some() { 3 } else { 2 })?;
    attributes.add(PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)?;
    attributes.add(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &stdio)?;
    if let Some(capabilities) = &capabilities {
        attributes.add(
            PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
            std::slice::from_ref(capabilities),
        )?;
    }
    startup.lpAttributeList = attributes.pointer;
    let image = wide(executable.as_os_str())?;
    let mut command = command_line(executable.as_os_str(), &args)?;
    let mut process = PROCESS_INFORMATION::default();
    checked(unsafe {
        CreateProcessW(
            image.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            1,
            DETACHED_PROCESS | CREATE_SUSPENDED | EXTENDED_STARTUPINFO_PRESENT,
            null(),
            null(),
            &startup.StartupInfo,
            &mut process,
        )
    })?;
    let child = unsafe { OwnedHandle::from_raw_handle(process.hProcess) };
    let thread = unsafe { OwnedHandle::from_raw_handle(process.hThread) };
    if let Some(sid) = &profile {
        check_container(&child, sid.0)?;
    } else {
        // Auch das suspendierte tool4d-Kind vor ResumeThread auf Low Integrity,
        // NO_WRITE_UP, fehlende Privilegien und fehlende Admin-Gruppe prüfen.
        let mut child_token: HANDLE = null_mut();
        checked(unsafe { OpenProcessToken(child.as_raw_handle(), TOKEN_QUERY, &mut child_token) })?;
        let child_token = unsafe { OwnedHandle::from_raw_handle(child_token) };
        super::verify_sandbox_token(child_token.as_raw_handle())?;
        // Der Runner erhält die PID und Startzeit vom Launcher vor jeder Ausgabe des Kindes.
        let mut stderr = io::stderr().lock();
        let ticket = EngineTicket::from_process(process.dwProcessId, &child)?;
        stderr.write_all(&ticket.bytes())?;
        stderr.flush()?;
    }
    // Bis hier beendet das Job-Handle das suspendierte Kind auch auf jedem Fehlerpfad.
    if unsafe { ResumeThread(thread.as_raw_handle()) } == u32::MAX {
        return Err(io::Error::last_os_error());
    }
    wait(&child)
}

fn check_container(child: &OwnedHandle, sid: PSID) -> io::Result<()> {
    let mut token: HANDLE = null_mut();
    checked(unsafe { OpenProcessToken(child.as_raw_handle(), TOKEN_QUERY, &mut token) })?;
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut container: u32 = 0;
    let mut length = 0;
    checked(unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenIsAppContainer,
            (&raw mut container).cast(),
            size_of_val(&container) as u32,
            &mut length,
        )
    })?;
    let denied = || {
        io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Engine token has no matching AppContainer",
        )
    };
    if container != 1 {
        return Err(denied());
    }
    // Der SID-Zeiger in TOKEN_APPCONTAINER_INFORMATION zeigt in den Ergebnisbuffer.
    let mut info = [0usize; 16];
    checked(unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenAppContainerSid,
            info.as_mut_ptr().cast(),
            size_of_val(&info) as u32,
            &mut length,
        )
    })?;
    let info = unsafe { &*info.as_ptr().cast::<TOKEN_APPCONTAINER_INFORMATION>() };
    if info.TokenAppContainer.is_null() || unsafe { EqualSid(info.TokenAppContainer, sid) } == 0 {
        return Err(denied());
    }
    let mut groups = [0usize; 16];
    checked(unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenCapabilities,
            groups.as_mut_ptr().cast(),
            size_of_val(&groups) as u32,
            &mut length,
        )
    })?;
    // TOKEN_GROUPS beginnt mit GroupCount, auch bei einer leeren Liste.
    if groups[0] as u32 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Engine token has unexpected capabilities",
        ));
    }
    Ok(())
}

fn command_line(executable: &OsStr, arguments: &[OsString]) -> io::Result<Vec<u16>> {
    const QUOTE: u16 = b'"' as u16;
    const SLASH: u16 = b'\\' as u16;
    let mut command = Vec::new();
    for arg in std::iter::once(executable).chain(arguments.iter().map(OsString::as_os_str)) {
        if !command.is_empty() {
            command.push(b' ' as u16);
        }
        command.push(QUOTE);
        let mut slashes = 0;
        // Anführungszeichen und abschließende Backslashes folgen der Win32-Argumentquotierung.
        for unit in arg.encode_wide() {
            match unit {
                0 => return Err(io::ErrorKind::InvalidInput.into()),
                SLASH => slashes += 1,
                _ => {
                    let escaping = if unit == QUOTE { slashes + 1 } else { 0 };
                    command.extend(std::iter::repeat_n(SLASH, slashes + escaping));
                    command.push(unit);
                    slashes = 0;
                }
            }
        }
        command.extend(std::iter::repeat_n(SLASH, slashes * 2));
        command.push(QUOTE);
    }
    command.push(0);
    Ok(command)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct EngineTicket {
    pid: u32,
    created: u64,
}

impl EngineTicket {
    const MAGIC: [u8; 4] = *b"F4DP";
    pub(crate) const LENGTH: usize = 16;

    fn from_process(pid: u32, process: &OwnedHandle) -> io::Result<Self> {
        let mut times = [FILETIME::default(); 4];
        let [created, exit, kernel, user] = &mut times;
        checked(unsafe { GetProcessTimes(process.as_raw_handle(), created, exit, kernel, user) })?;
        Ok(Self {
            pid,
            created: (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime),
        })
    }

    fn bytes(self) -> [u8; Self::LENGTH] {
        let mut bytes = [0; Self::LENGTH];
        bytes[..4].copy_from_slice(&Self::MAGIC);
        bytes[4..8].copy_from_slice(&self.pid.to_le_bytes());
        bytes[8..].copy_from_slice(&self.created.to_le_bytes());
        bytes
    }

    pub(crate) fn parse(bytes: [u8; Self::LENGTH]) -> Option<Self> {
        (bytes[..4] == Self::MAGIC).then(|| Self {
            pid: u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
            created: u64::from_le_bytes(bytes[8..].try_into().unwrap()),
        })
    }

    pub(crate) fn open(self) -> io::Result<EnginePeer> {
        let handle =
            unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE, 0, self.pid) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let process = unsafe { OwnedHandle::from_raw_handle(handle) };
        if Self::from_process(self.pid, &process)? != self {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "LSP process identity changed",
            ));
        }
        Ok(EnginePeer {
            process,
            pid: self.pid,
        })
    }
}

pub(crate) struct EnginePeer {
    process: OwnedHandle,
    pub(crate) pid: u32,
}

impl EnginePeer {
    pub(crate) fn running(&self) -> bool {
        unsafe { WaitForSingleObject(self.process.as_raw_handle(), 0) == WAIT_TIMEOUT }
    }
}
