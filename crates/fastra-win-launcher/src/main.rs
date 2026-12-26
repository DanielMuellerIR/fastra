#![windows_subsystem = "windows"]

use std::{
    env,
    ffi::{c_void, OsStr},
    fs::{self, File},
    io::{self, Read},
    mem::{size_of, size_of_val, zeroed},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};

type Handle = *mut c_void;

#[repr(C)]
struct StartupInfo {
    size: u32,
    reserved: *mut u16,
    desktop: *mut u16,
    title: *mut u16,
    position: [u32; 2],
    dimensions: [u32; 2],
    console_dimensions: [u32; 2],
    fill_attribute: u32,
    flags: u32,
    show_window: u16,
    reserved_size: u16,
    reserved_bytes: *mut u8,
    stdin: Handle,
    stdout: Handle,
    stderr: Handle,
}

#[repr(C)]
struct StartupInfoEx {
    info: StartupInfo,
    attributes: *mut c_void,
}

#[repr(C)]
struct ProcessInformation {
    process: Handle,
    thread: Handle,
    process_id: u32,
    thread_id: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCommandLineW() -> *const u16;
    fn GetStdHandle(kind: u32) -> Handle;
    fn GetCurrentProcess() -> Handle;
    fn DuplicateHandle(
        source_process: Handle,
        source: Handle,
        target_process: Handle,
        target: *mut Handle,
        access: u32,
        inherit: i32,
        options: u32,
    ) -> i32;
    fn InitializeProcThreadAttributeList(
        attributes: *mut c_void,
        count: u32,
        flags: u32,
        size: *mut usize,
    ) -> i32;
    fn UpdateProcThreadAttribute(
        attributes: *mut c_void,
        flags: u32,
        attribute: usize,
        value: *const c_void,
        size: usize,
        previous: *mut c_void,
        returned: *mut usize,
    ) -> i32;
    fn DeleteProcThreadAttributeList(attributes: *mut c_void);
    fn CreateProcessW(
        application: *const u16,
        command_line: *mut u16,
        process_attributes: *const c_void,
        thread_attributes: *const c_void,
        inherit_handles: i32,
        flags: u32,
        environment: *const c_void,
        directory: *const u16,
        startup: *const StartupInfo,
        process: *mut ProcessInformation,
    ) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn GetExitCodeProcess(handle: Handle, code: *mut u32) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(owner: Handle, text: *const u16, title: *const u16, flags: u32) -> i32;
}

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

fn app_directory(root: &Path) -> Result<PathBuf, String> {
    if root.join(".portable").is_file() {
        return Ok(root.to_owned());
    }
    let mut version = String::new();
    File::open(root.join("current-version.txt"))
        .and_then(|file| file.take(81).read_to_string(&mut version))
        .map_err(|error| format!("current-version.txt: {error}"))?;
    let version = version.strip_suffix('\n').unwrap_or(&version);
    let version = version.strip_suffix('\r').unwrap_or(version);
    if version.len() > 64
        || version.split('.').count() != 3
        || !version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err("current-version.txt: ungültige Version / invalid version".into());
    }
    Ok(root.join("versions").join(version))
}

fn command_for(app: &Path) -> Vec<u16> {
    // Win32 wertet argv[0] gesondert aus. Der Rest bleibt UTF-16 und wird
    // einschließlich aller Originalquotierungen unverändert weitergereicht.
    let mut source = unsafe { GetCommandLineW() };
    let mut quoted = false;
    loop {
        let unit = unsafe { *source };
        match unit {
            0 => break,
            9 | 32 if !quoted => break,
            34 => quoted = !quoted,
            _ => {}
        }
        source = unsafe { source.add(1) };
    }
    let mut target = vec![34];
    target.extend(app.as_os_str().encode_wide());
    target.push(34);
    loop {
        let unit = unsafe { *source };
        target.push(unit);
        if unit == 0 {
            return target;
        }
        source = unsafe { source.add(1) };
    }
}

fn configure_runtime(directory: &Path, portable: bool) -> io::Result<()> {
    env::set_var("XDG_DATA_DIRS", directory.join("share"));
    env::set_var(
        "GSETTINGS_SCHEMA_DIR",
        directory.join("share/glib-2.0/schemas"),
    );
    let pixbuf = directory.join("lib/gdk-pixbuf-2.0");
    for abi in fs::read_dir(pixbuf)? {
        let cache = abi?.path().join("loaders.cache");
        if cache.is_file() {
            env::set_var("GDK_PIXBUF_MODULE_FILE", cache);
            break;
        }
    }
    if portable {
        env::set_var("FASTRA_PORTABLE", "1");
        env::set_var("FASTRA_DISABLE_UPDATES", "1");
    }
    Ok(())
}

struct HandleList {
    pointer: *mut c_void,
    _storage: Vec<usize>,
}

impl HandleList {
    fn new(handles: &[Handle]) -> io::Result<Self> {
        const PROC_THREAD_ATTRIBUTE_HANDLE_LIST: usize = 0x0002_0002;
        let mut size = 0;
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size) };
        if size == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut storage = vec![0usize; size.div_ceil(size_of::<usize>())];
        let pointer = storage.as_mut_ptr().cast();
        if unsafe { InitializeProcThreadAttributeList(pointer, 1, 0, &mut size) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let list = Self {
            pointer,
            _storage: storage,
        };
        if unsafe {
            UpdateProcThreadAttribute(
                pointer,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
                handles.as_ptr().cast(),
                size_of_val(handles),
                null_mut(),
                null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(list)
    }
}

impl Drop for HandleList {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.pointer) }
    }
}

fn inheritable_standard_handle(kind: i32) -> io::Result<Option<OwnedHandle>> {
    const DUPLICATE_SAME_ACCESS: u32 = 2;
    const ERROR_INVALID_HANDLE: i32 = 6;
    let handle = unsafe { GetStdHandle(kind as u32) };
    if handle.is_null() || handle as isize == -1 {
        return Ok(None);
    }
    let process = unsafe { GetCurrentProcess() };
    let mut duplicate = null_mut();
    // Nur die Kopie wird vererbbar; der Launcher verändert keine geerbten Handles.
    if unsafe {
        DuplicateHandle(
            process,
            handle,
            process,
            &mut duplicate,
            0,
            1,
            DUPLICATE_SAME_ACCESS,
        )
    } == 0
    {
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(ERROR_INVALID_HANDLE) {
            return Ok(None);
        }
        return Err(error);
    }
    Ok(Some(unsafe { OwnedHandle::from_raw_handle(duplicate) }))
}

fn launch(version_query: bool) -> Result<u32, String> {
    let launcher = env::current_exe().map_err(|error| error.to_string())?;
    let root = launcher.parent().ok_or("Fastra.exe")?;
    let directory = app_directory(root)?;
    let app = directory.join("fastra-app.exe");
    if !app.is_file() {
        return Err(format!("{} fehlt / is missing", app.display()));
    }
    configure_runtime(&directory, directory == root).map_err(|error| error.to_string())?;

    let application = wide(&app);
    let mut command = command_for(&app);
    let mut startup: StartupInfoEx = unsafe { zeroed() };
    startup.info.size = size_of::<StartupInfo>() as u32;
    let mut standard = [None, None, None];
    if version_query {
        for (slot, kind) in standard.iter_mut().zip([-10, -11, -12]) {
            *slot = inheritable_standard_handle(kind).map_err(|error| error.to_string())?;
        }
    }
    let raw = standard.each_ref().map(|handle| {
        handle
            .as_ref()
            .map_or(null_mut(), AsRawHandle::as_raw_handle)
    });
    let inherit: Vec<_> = raw.into_iter().filter(|handle| !handle.is_null()).collect();
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x0008_0000;
    const STARTF_USESTDHANDLES: u32 = 0x100;
    let mut flags = CREATE_NO_WINDOW;
    let attributes = if inherit.is_empty() {
        None
    } else {
        let attributes = HandleList::new(&inherit).map_err(|error| error.to_string())?;
        flags |= EXTENDED_STARTUPINFO_PRESENT;
        startup.attributes = attributes.pointer;
        startup.info.size = size_of::<StartupInfoEx>() as u32;
        startup.info.flags = STARTF_USESTDHANDLES;
        [startup.info.stdin, startup.info.stdout, startup.info.stderr] = raw;
        Some(attributes)
    };
    let mut child: ProcessInformation = unsafe { zeroed() };
    let started = unsafe {
        CreateProcessW(
            application.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            i32::from(attributes.is_some()),
            flags,
            null(),
            null(), // Arbeitsverzeichnis des Aufrufers erben.
            &startup.info,
            &mut child,
        )
    };
    if started == 0 {
        return Err(io::Error::last_os_error().to_string());
    }
    drop(attributes);
    drop(standard);
    unsafe { CloseHandle(child.thread) };
    let mut code = 0;
    let result = if version_query
        && unsafe {
            WaitForSingleObject(child.process, u32::MAX) != 0
                || GetExitCodeProcess(child.process, &mut code) == 0
        } {
        Err(io::Error::last_os_error().to_string())
    } else {
        Ok(code)
    };
    unsafe { CloseHandle(child.process) };
    result
}

fn main() {
    let cli_query = env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--version" || arg == "--selftest");
    match launch(cli_query) {
        Ok(code) => std::process::exit(code as i32),
        Err(error) => {
            let message = format!(
                "Fastra konnte nicht gestartet werden. Bitte entpacken oder installieren Sie Fastra erneut.\n\n\
                 Fastra could not start. Extract or install Fastra again.\n\n{error}"
            );
            if cli_query {
                eprintln!("{message}");
            } else {
                unsafe {
                    MessageBoxW(
                        null_mut(),
                        wide(message).as_ptr(),
                        wide("Fastra").as_ptr(),
                        0x10,
                    )
                };
            }
            std::process::exit(1);
        }
    }
}
