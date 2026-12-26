use super::{
    host, Cancellation, Domain, Environment, Error, Output, ParentLoss, Policy, StderrObserver,
};
use std::{
    cmp::Ordering,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Read, Write},
    mem::{size_of, size_of_val},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::Path,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering as AtomicOrdering},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{
        SetHandleInformation, ERROR_BROKEN_PIPE, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND,
        ERROR_PIPE_CONNECTED, GENERIC_READ, HANDLE, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE,
        WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    Globalization::CompareStringOrdinal,
    Security::SECURITY_ATTRIBUTES,
    Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_FIRST_PIPE_INSTANCE, OPEN_EXISTING,
        PIPE_ACCESS_OUTBOUND,
    },
    System::{
        JobObjects::{
            CreateJobObjectW, JobObjectBasicAccountingInformation,
            JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
            TerminateJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        },
        Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, CreatePipe, GetNamedPipeClientProcessId,
            PeekNamedPipe, PIPE_NOWAIT, PIPE_REJECT_REMOTE_CLIENTS,
        },
        Threading::{
            CreateProcessW, DeleteProcThreadAttributeList, GetCurrentProcessId, GetExitCodeProcess,
            InitializeProcThreadAttributeList, UpdateProcThreadAttribute, WaitForSingleObject,
            CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, EXTENDED_STARTUPINFO_PRESENT,
            LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            PROC_THREAD_ATTRIBUTE_JOB_LIST, STARTF_USESTDHANDLES, STARTUPINFOEXW,
        },
    },
};

const POLL: Duration = Duration::from_millis(2);
const CLEANUP: Duration = Duration::from_millis(250);
const TERMINATED_EXIT_CODE: u32 = 1;

fn checked(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().collect()
}

fn terminated(value: &OsStr) -> io::Result<Vec<u16>> {
    let mut buffer = wide(value);
    if buffer.contains(&0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "embedded NUL"));
    }
    buffer.push(0);
    Ok(buffer)
}

fn ordinal(left: &[u16], right: &[u16]) -> Ordering {
    // Win32 liefert 1, 2 oder 3. Leere Namen werden separat behandelt.
    if left.is_empty() || right.is_empty() {
        return left.len().cmp(&right.len());
    }
    unsafe {
        CompareStringOrdinal(
            left.as_ptr(),
            left.len() as i32,
            right.as_ptr(),
            right.len() as i32,
            1,
        )
    }
    .cmp(&2)
}

struct ChildEnvironment(Vec<(Vec<u16>, Vec<u16>)>);

impl ChildEnvironment {
    fn new(delta: &Environment) -> io::Result<Self> {
        let prefixes: Vec<_> = delta
            .remove_prefixes
            .iter()
            .map(|name| wide(name))
            .collect();
        let mut result = Self(Vec::new());
        for (name, value) in std::env::vars_os() {
            let name = wide(&name);
            if !prefixes.iter().any(|prefix| {
                name.get(..prefix.len())
                    .is_some_and(|start| ordinal(start, prefix) == Ordering::Equal)
            }) {
                result.insert(name, wide(&value));
            }
        }
        for (name, value) in &delta.set {
            let name = wide(name);
            let value = wide(value);
            if name.is_empty()
                || name.contains(&0)
                || name.contains(&(b'=' as u16))
                || value.contains(&0)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid environment entry",
                ));
            }
            result.insert(name, value);
        }
        // Der Linux-Broker ist unter Windows auch bei einem expliziten Override inaktiv.
        let broker = wide(OsStr::new("FASTRA_INTERNAL_HOST_FD"));
        if let Ok(index) = result.index(&broker) {
            result.0.remove(index);
        }
        Ok(result)
    }

    fn index(&self, name: &[u16]) -> Result<usize, usize> {
        self.0.binary_search_by(|(key, _)| ordinal(key, name))
    }

    fn insert(&mut self, name: Vec<u16>, value: Vec<u16>) {
        match self.index(&name) {
            Ok(index) => self.0[index] = (name, value),
            Err(index) => self.0.insert(index, (name, value)),
        }
    }

    fn get(&self, name: &str) -> Option<OsString> {
        let index = self.index(&wide(OsStr::new(name))).ok()?;
        Some(OsString::from_wide(&self.0[index].1))
    }

    fn block(self) -> Vec<u16> {
        let mut block = Vec::new();
        for (name, value) in self.0 {
            block.extend(name);
            block.push(b'=' as u16);
            block.extend(value);
            block.push(0);
        }
        if block.is_empty() {
            block.push(0);
        }
        block.push(0);
        block
    }
}

fn command_line(executable: &Path, arguments: &[OsString]) -> io::Result<Vec<u16>> {
    const QUOTE: u16 = b'"' as u16;
    const BACKSLASH: u16 = b'\\' as u16;
    const SPACE: u16 = b' ' as u16;
    const TAB: u16 = b'\t' as u16;
    let mut line = Vec::new();
    for argument in
        std::iter::once(executable.as_os_str()).chain(arguments.iter().map(OsString::as_os_str))
    {
        let quoted = line.is_empty()
            || argument.is_empty()
            || argument
                .encode_wide()
                .any(|unit| matches!(unit, TAB | SPACE));
        if !line.is_empty() {
            line.push(SPACE);
        }
        // Die Windows-CRT liest Backslashes vor einem Anführungszeichen paarweise.
        if quoted {
            line.push(QUOTE);
        }
        let mut backslashes = 0;
        for unit in argument.encode_wide() {
            match unit {
                0 => return Err(io::Error::new(io::ErrorKind::InvalidInput, "embedded NUL")),
                BACKSLASH => backslashes += 1,
                QUOTE => {
                    line.extend(std::iter::repeat_n(BACKSLASH, backslashes * 2 + 1));
                    line.push(QUOTE);
                    backslashes = 0;
                }
                _ => {
                    line.extend(std::iter::repeat_n(BACKSLASH, backslashes));
                    backslashes = 0;
                    line.push(unit);
                }
            }
        }
        if quoted {
            line.extend(std::iter::repeat_n(BACKSLASH, backslashes * 2));
            line.push(QUOTE);
        } else {
            line.extend(std::iter::repeat_n(BACKSLASH, backslashes));
        }
    }
    line.push(0);
    Ok(line)
}

struct Job(OwnedHandle);

impl Job {
    fn new() -> Result<Self, Error> {
        let raw = unsafe { CreateJobObjectW(null(), null()) };
        if raw.is_null() {
            return Err(launch_error("CreateJobObjectW", io::Error::last_os_error()));
        }
        let job = Self(unsafe { OwnedHandle::from_raw_handle(raw) });
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        // Nur dieses Flag setzen. BREAKAWAY_OK und SILENT_BREAKAWAY_OK bleiben aus.
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        checked(unsafe {
            SetInformationJobObject(
                job.0.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                size_of_val(&limits) as u32,
            )
        })
        .map_err(|error| launch_error("SetInformationJobObject", error))?;
        Ok(job)
    }

    fn terminate(&self) -> io::Result<()> {
        checked(unsafe { TerminateJobObject(self.0.as_raw_handle(), TERMINATED_EXIT_CODE) })
    }

    fn is_empty(&self) -> io::Result<bool> {
        let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        checked(unsafe {
            QueryInformationJobObject(
                self.0.as_raw_handle(),
                JobObjectBasicAccountingInformation,
                (&mut accounting as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                size_of_val(&accounting) as u32,
                null_mut(),
            )
        })?;
        Ok(accounting.ActiveProcesses == 0)
    }
}

struct Attributes {
    pointer: LPPROC_THREAD_ATTRIBUTE_LIST,
    _storage: Vec<usize>,
}

impl Attributes {
    fn new() -> Result<Self, Error> {
        let mut bytes = 0;
        unsafe { InitializeProcThreadAttributeList(null_mut(), 2, 0, &mut bytes) };
        if bytes == 0 {
            return Err(launch_error(
                "InitializeProcThreadAttributeList(size)",
                io::Error::last_os_error(),
            ));
        }
        let mut storage = vec![0usize; bytes.div_ceil(size_of::<usize>())];
        let pointer = storage.as_mut_ptr().cast();
        checked(unsafe { InitializeProcThreadAttributeList(pointer, 2, 0, &mut bytes) })
            .map_err(|error| launch_error("InitializeProcThreadAttributeList", error))?;
        Ok(Self {
            pointer,
            _storage: storage,
        })
    }

    fn add(&self, attribute: u32, handles: &[HANDLE]) -> Result<(), Error> {
        checked(unsafe {
            UpdateProcThreadAttribute(
                self.pointer,
                0,
                attribute as usize,
                handles.as_ptr().cast(),
                size_of_val(handles),
                null_mut(),
                null(),
            )
        })
        .map_err(|error| {
            let stage = if attribute == PROC_THREAD_ATTRIBUTE_JOB_LIST {
                "UpdateProcThreadAttribute(JOB_LIST)"
            } else {
                "UpdateProcThreadAttribute(HANDLE_LIST)"
            };
            launch_error(stage, error)
        })
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.pointer) };
    }
}

fn inherited() -> SECURITY_ATTRIBUTES {
    SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: null_mut(),
        bInheritHandle: 1,
    }
}

fn output_pipe(stage: &str) -> Result<(File, OwnedHandle), Error> {
    let (mut reader, mut writer) = (null_mut(), null_mut());
    checked(unsafe { CreatePipe(&mut reader, &mut writer, null(), 0) })
        .map_err(|error| launch_error(&format!("{stage}(CreatePipe)"), error))?;
    let reader = unsafe { File::from_raw_handle(reader) };
    let writer = unsafe { OwnedHandle::from_raw_handle(writer) };
    checked(unsafe {
        SetHandleInformation(
            writer.as_raw_handle(),
            HANDLE_FLAG_INHERIT,
            HANDLE_FLAG_INHERIT,
        )
    })
    .map_err(|error| launch_error(&format!("{stage}(SetHandleInformation)"), error))?;
    Ok((reader, writer))
}

fn input_pipe() -> Result<(File, OwnedHandle), Error> {
    static NEXT_PIPE: AtomicU32 = AtomicU32::new(0);
    let id = unsafe { GetCurrentProcessId() };
    let serial = NEXT_PIPE.fetch_add(1, AtomicOrdering::Relaxed);
    let name = terminated(OsStr::new(&format!(
        r"\\.\pipe\fastra-process-{id}-{serial}"
    )))
    .map_err(|error| launch_error("input_pipe(pipe name)", error))?;
    // Ein nicht blockierender Schreib-Endpunkt lässt sich auch bei vollem Puffer sofort
    // schließen. Die erste Instanz und die Client-PID sichern die Zuordnung zum Kind.
    let server = unsafe {
        CreateNamedPipeW(
            name.as_ptr(),
            PIPE_ACCESS_OUTBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_NOWAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            64 * 1024,
            0,
            0,
            null(),
        )
    };
    if server == INVALID_HANDLE_VALUE {
        return Err(launch_error(
            "input_pipe(CreateNamedPipeW)",
            io::Error::last_os_error(),
        ));
    }
    let writer = unsafe { File::from_raw_handle(server) };
    let client = unsafe {
        CreateFileW(
            name.as_ptr(),
            GENERIC_READ,
            0,
            &inherited(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            null_mut(),
        )
    };
    if client == INVALID_HANDLE_VALUE {
        return Err(launch_error(
            "input_pipe(CreateFileW)",
            io::Error::last_os_error(),
        ));
    }
    let reader = unsafe { OwnedHandle::from_raw_handle(client) };
    if let Err(error) = checked(unsafe { ConnectNamedPipe(server, null_mut()) }) {
        if error.raw_os_error() != Some(ERROR_PIPE_CONNECTED as i32) {
            return Err(launch_error("input_pipe(ConnectNamedPipe)", error));
        }
    }
    let mut client_pid = 0;
    checked(unsafe { GetNamedPipeClientProcessId(server, &mut client_pid) })
        .map_err(|error| launch_error("input_pipe(GetNamedPipeClientProcessId)", error))?;
    if client_pid != id {
        return Err(launch_error(
            "input_pipe(GetNamedPipeClientProcessId)",
            io::Error::other("unexpected child stdin pipe client"),
        ));
    }
    Ok((writer, reader))
}

fn launch(
    executable: &Path,
    directory: &Path,
    arguments: &[OsString],
    environment: ChildEnvironment,
    job: &Job,
    stdio: [HANDLE; 3],
) -> Result<OwnedHandle, Error> {
    let image = terminated(executable.as_os_str())
        .map_err(|error| launch_error("CreateProcessW(image path)", error))?;
    let directory = terminated(directory.as_os_str())
        .map_err(|error| launch_error("CreateProcessW(working directory)", error))?;
    let mut line = command_line(executable, arguments)
        .map_err(|error| launch_error("CreateProcessW(command line)", error))?;
    let environment = environment.block();
    let jobs = [job.0.as_raw_handle()];
    let attributes = Attributes::new()?;
    // JOB_LIST weist das Kind schon in CreateProcessW zu. Bei inkompatiblen äußeren
    // Jobs scheitert der Start, bevor Kindcode oder ein ungebundener Nachkomme läuft.
    attributes.add(PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)?;
    attributes.add(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &stdio)?;
    let mut startup = STARTUPINFOEXW::default();
    startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    [
        startup.StartupInfo.hStdInput,
        startup.StartupInfo.hStdOutput,
        startup.StartupInfo.hStdError,
    ] = stdio;
    startup.lpAttributeList = attributes.pointer;
    let mut process = PROCESS_INFORMATION::default();
    checked(unsafe {
        CreateProcessW(
            image.as_ptr(),
            line.as_mut_ptr(),
            null(),
            null(),
            1,
            CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT,
            environment.as_ptr().cast(),
            directory.as_ptr(),
            &startup.StartupInfo,
            &mut process,
        )
    })
    .map_err(|error| launch_error("CreateProcessW", error))?;
    drop(unsafe { OwnedHandle::from_raw_handle(process.hThread) });
    Ok(unsafe { OwnedHandle::from_raw_handle(process.hProcess) })
}

#[derive(Default)]
struct Capture {
    bytes: Vec<u8>,
    exceeded: bool,
    done: bool,
    error: Option<io::Error>,
}

struct Drain {
    state: Arc<Mutex<Capture>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl Drain {
    fn new(mut pipe: File, limit: usize) -> io::Result<Self> {
        let state = Arc::new(Mutex::new(Capture::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let capture = Arc::clone(&state);
        let stopped = Arc::clone(&stop);
        let worker = thread::Builder::new().spawn(move || {
            let mut buffer = [0; 8192];
            while !stopped.load(AtomicOrdering::Relaxed) {
                match read_available(&mut pipe, &mut buffer) {
                    Ok(Some(0)) => break,
                    Ok(Some(count)) => {
                        let mut capture = capture.lock().unwrap();
                        let accepted = count.min(limit - capture.bytes.len());
                        capture.bytes.extend_from_slice(&buffer[..accepted]);
                        if accepted < count {
                            capture.exceeded = true;
                            break;
                        }
                    }
                    Ok(None) => thread::sleep(POLL),
                    Err(error) => {
                        capture.lock().unwrap().error = Some(error);
                        break;
                    }
                }
            }
            capture.lock().unwrap().done = true;
        })?;
        Ok(Self {
            state,
            stop,
            worker: Some(worker),
        })
    }

    fn finish(&mut self) -> Capture {
        self.join();
        std::mem::take(&mut *self.state.lock().unwrap())
    }

    fn join(&mut self) {
        self.stop.store(true, AtomicOrdering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for Drain {
    fn drop(&mut self) {
        self.join();
    }
}

fn read_available(pipe: &mut File, buffer: &mut [u8]) -> io::Result<Option<usize>> {
    let mut available = 0;
    let result = checked(unsafe {
        PeekNamedPipe(
            pipe.as_raw_handle(),
            null_mut(),
            0,
            null_mut(),
            &mut available,
            null_mut(),
        )
    });
    match result {
        Err(error) if error.raw_os_error() == Some(ERROR_BROKEN_PIPE as i32) => Ok(Some(0)),
        Err(error) => Err(error),
        Ok(()) if available == 0 => Ok(None),
        // Der einzige Leser entnimmt höchstens die bereits wartenden Bytes.
        Ok(()) => {
            let length = buffer.len().min(available as usize);
            pipe.read(&mut buffer[..length]).map(Some)
        }
    }
}

fn exit_code(process: &OwnedHandle) -> io::Result<Option<i32>> {
    match unsafe { WaitForSingleObject(process.as_raw_handle(), 0) } {
        WAIT_OBJECT_0 => {
            let mut code = 0;
            checked(unsafe { GetExitCodeProcess(process.as_raw_handle(), &mut code) })?;
            Ok(Some(code as i32))
        }
        WAIT_TIMEOUT => Ok(None),
        _ => Err(io::Error::last_os_error()),
    }
}

enum Stop {
    Cancelled,
    Timeout,
    Output,
    Capture(String),
}

fn launch_error(stage: &str, error: io::Error) -> Error {
    if matches!(error.raw_os_error(), Some(code) if code == ERROR_FILE_NOT_FOUND as i32 || code == ERROR_PATH_NOT_FOUND as i32)
    {
        Error::Unavailable
    } else {
        Error::Launch(format!("{stage}: {error}"))
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn run_local(
    _domain: Domain,
    executable: &Path,
    directory: &Path,
    arguments: &[OsString],
    input: Option<&[u8]>,
    policy: Policy,
    cancellation: &Cancellation,
    environment: &Environment,
    _parent_loss: ParentLoss,
    mut observer: Option<StderrObserver<'_>>,
) -> Result<Output, Error> {
    if cancellation.is_cancelled() {
        return Err(Error::Cancelled(Output::empty()));
    }
    if policy.timeout.is_zero()
        || policy.stdout_bytes > 64 * 1024 * 1024
        || policy.stderr_bytes > 16 * 1024 * 1024
        || policy.termination_grace > Duration::from_secs(5)
    {
        return Err(Error::InvalidPolicy);
    }
    let environment = ChildEnvironment::new(environment)
        .map_err(|error| launch_error("CreateProcessW(environment)", error))?;
    let directory = std::path::absolute(directory)
        .map_err(|error| launch_error("CreateProcessW(absolute working directory)", error))?;
    let explicit_path;
    let executable = if !executable.is_absolute()
        && executable
            .parent()
            .is_some_and(|p| !p.as_os_str().is_empty())
    {
        // Ein expliziter relativer Pfad benutzt das übergebene Arbeitsverzeichnis.
        // Ein bloßer Programmname benutzt ausschließlich den bereinigten PATH.
        if executable.has_root()
            || matches!(
                executable.components().next(),
                Some(std::path::Component::Prefix(_))
            )
        {
            return Err(Error::Unavailable);
        }
        explicit_path = directory.join(executable);
        explicit_path.as_path()
    } else {
        executable
    };
    let executable = host::resolve(executable.as_os_str(), environment.get("PATH").as_deref())
        .ok_or(Error::Unavailable)?;
    let hold_stdin = input.is_none()
        && environment.get("PMT_CANCEL_ON_STDIN_EOF").as_deref() == Some(OsStr::new("1"));
    // Der Job begrenzt den Prozessbaum unabhängig vom optionalen EOF-Protokoll.
    let job = Job::new()?;
    let (stdin, child_in) = input_pipe()?;
    let (stdout, child_out) = output_pipe("stdout_pipe")?;
    let (stderr, child_err) = output_pipe("stderr_pipe")?;
    let mut stdout = Drain::new(stdout, policy.stdout_bytes)
        .map_err(|error| launch_error("stdout worker(thread::spawn)", error))?;
    let mut stderr = Drain::new(stderr, policy.stderr_bytes)
        .map_err(|error| launch_error("stderr worker(thread::spawn)", error))?;
    if cancellation.is_cancelled() {
        return Err(Error::Cancelled(Output::empty()));
    }
    let process = launch(
        &executable,
        &directory,
        arguments,
        environment,
        &job,
        [
            child_in.as_raw_handle(),
            child_out.as_raw_handle(),
            child_err.as_raw_handle(),
        ],
    )?;
    drop((child_in, child_out, child_err));

    let mut stdin = Some(stdin);
    let input = input.unwrap_or_default();
    let mut written = 0;
    let started = Instant::now();
    let mut exited_at = None;
    let mut stopped_at = None;
    let mut stop = None;
    let mut observed = 0;
    let mut progress = [0; 64 * 1024];
    let mut code = None;
    loop {
        if let Some(observer) = observer.as_mut() {
            let count = {
                let capture = stderr.state.lock().unwrap();
                let count = (capture.bytes.len() - observed).min(progress.len());
                progress[..count].copy_from_slice(&capture.bytes[observed..observed + count]);
                count
            };
            if count > 0 {
                observer(&progress[..count]);
                observed += count;
            }
        }
        if stop.is_none() {
            if cancellation.is_cancelled() {
                stop = Some(Stop::Cancelled);
            } else if started.elapsed() >= policy.timeout {
                stop = Some(Stop::Timeout);
            }
        }
        let (mut done, mut exceeded) = (true, false);
        for drain in [&stdout, &stderr] {
            let capture = drain.state.lock().unwrap();
            done &= capture.done;
            exceeded |= capture.exceeded;
            if let Some(error) = &capture.error {
                stop.get_or_insert_with(|| Stop::Capture(error.to_string()));
            }
        }
        if exceeded {
            stop.get_or_insert(Stop::Output);
        }
        if code.is_none() {
            match exit_code(&process) {
                Ok(Some(status)) => {
                    code = Some(status);
                    exited_at = Some(Instant::now());
                }
                Ok(None) => {}
                Err(error) => {
                    stop.get_or_insert_with(|| Stop::Capture(error.to_string()));
                }
            }
        }
        if code.is_some() && written < input.len() {
            stop.get_or_insert_with(|| Stop::Capture("child exited before complete stdin".into()));
        }
        if stop.is_none() {
            if !hold_stdin {
                if let Some(pipe) = &mut stdin {
                    for _ in 0..16 {
                        if written == input.len() {
                            break;
                        }
                        let end = (written + 8192).min(input.len());
                        match pipe.write(&input[written..end]) {
                            Ok(0) => break,
                            Ok(count) => written += count,
                            Err(error) => {
                                stop = Some(Stop::Capture(format!("child stdin: {error}")));
                                break;
                            }
                        }
                    }
                }
                if written == input.len() {
                    stdin = None;
                }
            }
            if code.is_some() && done {
                break;
            }
            if exited_at.is_some_and(|instant| instant.elapsed() >= CLEANUP) {
                stop = Some(Stop::Capture(
                    "descendant kept output pipes open after child exited".into(),
                ));
            }
        }
        if let Some(reason) = &stop {
            // Der EOF muss den Helfer vor der Job-Terminierung erreichen können.
            let had_stdin = stdin.take().is_some();
            let stopped = *stopped_at.get_or_insert_with(Instant::now);
            let graceful = hold_stdin
                || (matches!(reason, Stop::Cancelled | Stop::Timeout)
                    && (!input.is_empty() || had_stdin));
            if !graceful
                || (code.is_some() && done)
                || stopped.elapsed() >= policy.termination_grace
            {
                break;
            }
        }
        thread::sleep(POLL);
    }
    drop(stdin);
    let cleanup = (|| {
        job.terminate()?;
        let started = Instant::now();
        loop {
            let empty = job.is_empty()?;
            let stdout_done = stdout.state.lock().unwrap().done;
            let stderr_done = stderr.state.lock().unwrap().done;
            if empty && stdout_done && stderr_done {
                return Ok(());
            }
            if started.elapsed() >= CLEANUP {
                return Err(io::Error::other(
                    "job or output pipes did not close in time",
                ));
            }
            thread::sleep(POLL);
        }
    })();
    // KILL_ON_JOB_CLOSE bleibt auch bei einem Fehler in der expliziten Terminierung aktiv.
    drop(job);
    if let Err(error) = cleanup {
        stop = Some(Stop::Capture(format!("child job cleanup: {error}")));
    }
    let stdout = stdout.finish();
    let stderr = stderr.finish();
    if let Some(observer) = observer {
        for bytes in stderr.bytes[observed..].chunks(progress.len()) {
            observer(bytes);
        }
    }
    for result in [stdout.error, stderr.error].into_iter().flatten() {
        stop.get_or_insert_with(|| Stop::Capture(result.to_string()));
    }
    match exit_code(&process) {
        Ok(status) => code = status,
        Err(error) => {
            stop.get_or_insert_with(|| Stop::Capture(error.to_string()));
        }
    }
    let output = Output {
        exit_code: code,
        signal: None,
        stdout: stdout.bytes,
        stderr: stderr.bytes,
        stdout_truncated: stdout.exceeded,
        stderr_truncated: stderr.exceeded,
    };
    if output.stdout_truncated || output.stderr_truncated {
        stop.get_or_insert(Stop::Output);
    }
    match stop {
        None => Ok(output),
        Some(Stop::Cancelled) => Err(Error::Cancelled(output)),
        Some(Stop::Timeout) => Err(Error::TimedOut(output)),
        Some(Stop::Output) => Err(Error::OutputLimit(output)),
        Some(Stop::Capture(message)) => Err(Error::Capture { message, output }),
    }
}
