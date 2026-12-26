//! Ein begrenzter Request je lokaler, benutzergebundener Named Pipe.
use crate::windows::{fs, security};
use fastra_core::local_control::*;
use std::{
    ffi::OsStr,
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{
        ERROR_ACCESS_DENIED, ERROR_BROKEN_PIPE, ERROR_FILE_NOT_FOUND, ERROR_IO_PENDING,
        ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, ERROR_PIPE_NOT_CONNECTED, HANDLE,
        INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    Security::SECURITY_ATTRIBUTES,
    Storage::FileSystem::{
        CreateFileW, ReadFile, WriteFile, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED,
        FILE_READ_DATA, FILE_WRITE_DATA, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, READ_CONTROL,
        SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT, SYNCHRONIZE,
    },
    System::{
        Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeClientProcessId,
            GetNamedPipeClientSessionId, GetNamedPipeServerProcessId, GetNamedPipeServerSessionId,
            PeekNamedPipe, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE,
            PIPE_WAIT,
        },
        RemoteDesktop::ProcessIdToSessionId,
        Threading::{CreateEventW, GetCurrentProcessId, WaitForSingleObject},
        IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
    },
};

pub const SYSTEM_APPLICATION_ID: &str = "org.fastra.Fastra.Development";
pub const NATIVE_APPLICATION_ID: &str = "org.fastra.Fastra.NativeCandidate";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceTarget {
    System,
    Native,
}

fn err() -> Failure {
    Failure::new("delivery")
}

pub fn service_target() -> Result<ServiceTarget> {
    crate::initialize_runtime_policy().map_err(|_| err())?;
    if std::env::var_os("FASTRA_INTERNAL_HOST_FD").is_some() {
        return Err(err());
    }
    match std::env::var_os("FASTRA_INTERNAL_NATIVE_SERVICE") {
        None => Ok(ServiceTarget::System),
        Some(value) if value == "1" => Ok(ServiceTarget::Native),
        Some(_) => Err(err()),
    }
}

fn id(target: ServiceTarget) -> &'static str {
    match target {
        ServiceTarget::System => SYSTEM_APPLICATION_ID,
        ServiceTarget::Native => NATIVE_APPLICATION_ID,
    }
}

pub fn application_id() -> Result<&'static str> {
    Ok(id(service_target()?))
}

/// Der separate Launcher der optionalen Linux-ABI-Laufzeit hat unter Windows kein Äquivalent.
pub fn native_launcher(_expected_name: &str) -> Result<PathBuf> {
    Err(Failure::new("unsupported"))
}

pub fn runtime_directory() -> Result<PathBuf> {
    let path = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or_else(err)?);
    let parent = Arc::new(fs::Directory::open(&path).map_err(|_| err())?);
    let name = OsStr::new("FastraControl-v1");
    if !parent.exists(name).map_err(|_| err())? {
        let security = security::UserSecurity::new(true).map_err(|_| err())?;
        match parent.create_directory(name, security.descriptor()) {
            Ok(_) => {}
            Err(crate::Error::Io(error)) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(_) => return Err(err()),
        }
    }
    let directory = parent.subdir(name).map_err(|_| err())?;
    security::verify_private(fs::raw(&directory.file), true).map_err(|_| err())?;
    Ok(path.join(name))
}

fn prefix() -> Result<String> {
    scoped_prefix("fastra-control")
}

fn scoped_prefix(kind: &str) -> Result<String> {
    let sid = security::user_sid_string().map_err(|_| err())?;
    let session = current_session()?;
    let namespace = windows_pipe_test_suffix().map_err(|error| Failure {
        message: error.to_string(),
        ..Failure::new("invalidRequest")
    })?;
    Ok(format!(r"\\.\pipe\{kind}-{sid}-{session}{namespace}-"))
}

fn current_session() -> Result<u32> {
    let mut session = 0;
    if unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) } == 0 {
        return Err(err());
    }
    Ok(session)
}

fn verify_peer(pipe: &Pipe, client: bool) -> Result<()> {
    let mut session = 0;
    let mut pid = 0;
    let session_ok = unsafe {
        if client {
            GetNamedPipeClientSessionId(pipe.raw(), &mut session)
        } else {
            GetNamedPipeServerSessionId(pipe.raw(), &mut session)
        }
    };
    if session_ok == 0 || session != current_session()? {
        return Err(err());
    }
    let pid_ok = unsafe {
        if client {
            GetNamedPipeClientProcessId(pipe.raw(), &mut pid)
        } else {
            GetNamedPipeServerProcessId(pipe.raw(), &mut pid)
        }
    };
    if pid_ok == 0 || !security::same_process_user(pid).map_err(|_| err())? {
        return Err(err());
    }
    Ok(())
}

fn endpoint_for(target: ServiceTarget) -> Result<PathBuf> {
    Ok(PathBuf::from(format!("{}{}.v1", prefix()?, id(target))))
}

pub fn endpoint() -> Result<PathBuf> {
    crate::initialize_runtime_policy().map_err(|_| err())?;
    if std::env::var_os("FASTRA_INTERNAL_NATIVE_SERVICE").is_some() {
        return Err(err());
    }
    endpoint_for(ServiceTarget::System)
}

pub fn cli_endpoint() -> Result<PathBuf> {
    endpoint_for(service_target()?)
}

fn pipe_name(path: &Path) -> Result<Vec<u16>> {
    scoped_pipe_name(path, &prefix()?)
}

fn scoped_pipe_name(path: &Path, prefix: &str) -> Result<Vec<u16>> {
    let text = path.to_str().ok_or_else(err)?;
    let suffix = text.strip_prefix(prefix).ok_or_else(err)?;
    if suffix.is_empty()
        || text.len() > 256
        || !suffix
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
    {
        return Err(err());
    }
    Ok(fs::wide(path.as_os_str()))
}

const INSTANCES: u32 = 4;
const BUFFER: u32 = 16 * 1024;

pub struct Pipe(OwnedHandle);

impl Pipe {
    pub fn connect(path: &Path, deadline: Instant) -> Result<Self> {
        connect(path, deadline)
    }

    fn raw(&self) -> HANDLE {
        self.0.as_raw_handle()
    }
}

fn instance(name: &[u16], descriptor: &security::UserSecurity, first: bool) -> io::Result<Pipe> {
    let attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.descriptor(),
        bInheritHandle: 0,
    };
    let flags = PIPE_ACCESS_DUPLEX
        | FILE_FLAG_OVERLAPPED
        | if first {
            FILE_FLAG_FIRST_PIPE_INSTANCE
        } else {
            0
        };
    let handle = unsafe {
        CreateNamedPipeW(
            name.as_ptr(),
            flags,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            INSTANCES,
            BUFFER,
            BUFFER,
            0,
            &attributes,
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    Ok(Pipe(unsafe { OwnedHandle::from_raw_handle(handle) }))
}

fn connect(path: &Path, deadline: Instant) -> Result<Pipe> {
    let name = pipe_name(path)?;
    connect_named(&name, deadline)
}

fn connect_named(name: &[u16], deadline: Instant) -> Result<Pipe> {
    loop {
        if Instant::now() >= deadline {
            return Err(err());
        }
        let handle = unsafe {
            CreateFileW(
                name.as_ptr(),
                FILE_READ_DATA | FILE_WRITE_DATA | READ_CONTROL | SYNCHRONIZE,
                0,
                null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                null_mut(),
            )
        };
        if handle != INVALID_HANDLE_VALUE {
            let pipe = Pipe(unsafe { OwnedHandle::from_raw_handle(handle) });
            // Die Pipe kann von einem anderen Konto unter dem erwarteten Namen
            // vorab angelegt worden sein. Vor dem Senden Besitzer und DACL prüfen.
            let verified = security::verify_private(pipe.raw(), false)
                .map_err(|_| err())
                .and_then(|_| verify_peer(&pipe, false));
            if let Err(error) = verified {
                // Der Primärprozess kann während der Prüfung enden. Ohne gesendete
                // Nachricht ist eine neue Wahl sicher.
                let peek = unsafe {
                    PeekNamedPipe(
                        pipe.raw(),
                        null_mut(),
                        0,
                        null_mut(),
                        null_mut(),
                        null_mut(),
                    )
                };
                if peek == 0
                    && matches!(
                        OperationFailure::from_code(
                            io::Error::last_os_error()
                                .raw_os_error()
                                .map(|code| code as u32)
                        ),
                        OperationFailure::Disconnected
                    )
                {
                    return Err(Failure::new("endpointMissing"));
                }
                return Err(error);
            }
            return Ok(pipe);
        }
        let code = io::Error::last_os_error()
            .raw_os_error()
            .map(|code| code as u32);
        if code == Some(ERROR_FILE_NOT_FOUND) {
            return Err(Failure::new("endpointMissing"));
        }
        if matches!(
            code,
            Some(ERROR_NO_DATA | ERROR_BROKEN_PIPE | ERROR_PIPE_NOT_CONNECTED)
        ) {
            return Err(Failure::new("endpointMissing"));
        }
        if code != Some(ERROR_PIPE_BUSY) {
            return Err(err());
        }
        thread::sleep(
            deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_millis(10)),
        );
    }
}

enum OperationFailure {
    Stopped,
    Disconnected,
    Fatal,
}

impl OperationFailure {
    fn from_code(code: Option<u32>) -> Self {
        match code {
            Some(ERROR_NO_DATA | ERROR_BROKEN_PIPE | ERROR_PIPE_NOT_CONNECTED) => {
                Self::Disconnected
            }
            _ => Self::Fatal,
        }
    }
}

fn overlapped(
    pipe: &Pipe,
    deadline: Option<Instant>,
    stop: &AtomicBool,
    connecting: bool,
    start: impl FnOnce(*mut OVERLAPPED) -> i32,
) -> std::result::Result<u32, OperationFailure> {
    if stop.load(Ordering::Acquire) || deadline.is_some_and(|end| Instant::now() >= end) {
        return Err(OperationFailure::Stopped);
    }
    let event = unsafe { CreateEventW(null(), 1, 0, null()) };
    if event.is_null() {
        return Err(OperationFailure::Fatal);
    }
    let event = unsafe { OwnedHandle::from_raw_handle(event) };
    let mut op: OVERLAPPED = unsafe { std::mem::zeroed() };
    op.hEvent = event.as_raw_handle();

    if start(&mut op) == 0 {
        let code = io::Error::last_os_error()
            .raw_os_error()
            .map(|code| code as u32);
        if connecting && code == Some(ERROR_PIPE_CONNECTED) {
            return Ok(0);
        }
        if code != Some(ERROR_IO_PENDING) {
            return Err(OperationFailure::from_code(code));
        }
        loop {
            let remaining = deadline.map_or(Duration::from_millis(20), |end| {
                end.saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(20))
            });
            if stop.load(Ordering::Acquire) || remaining.is_zero() {
                cancel_and_wait(pipe, &mut op);
                return Err(OperationFailure::Stopped);
            }
            match unsafe {
                WaitForSingleObject(event.as_raw_handle(), remaining.as_millis().max(1) as u32)
            } {
                WAIT_OBJECT_0 => break,
                WAIT_TIMEOUT => {}
                _ => {
                    cancel_and_wait(pipe, &mut op);
                    return Err(OperationFailure::Fatal);
                }
            }
        }
    }

    let mut count = 0;
    if unsafe { GetOverlappedResult(pipe.raw(), &op, &mut count, 0) } == 0 {
        return Err(OperationFailure::from_code(
            io::Error::last_os_error()
                .raw_os_error()
                .map(|code| code as u32),
        ));
    }
    Ok(count)
}

fn cancel_and_wait(pipe: &Pipe, op: &mut OVERLAPPED) {
    // CancelIoEx beantragt nur den Abbruch. Windows darf bis zur bestätigten
    // Fertigstellung weiter auf OVERLAPPED und den Datenpuffer zugreifen.
    unsafe {
        CancelIoEx(pipe.raw(), op);
        GetOverlappedResult(pipe.raw(), op, &mut 0, 1);
    }
}

fn transfer(
    pipe: &Pipe,
    mut bytes: &mut [u8],
    write: bool,
    deadline: Instant,
    stop: &AtomicBool,
) -> Result<()> {
    while !bytes.is_empty() {
        let len = bytes.len().min(BUFFER as usize) as u32;
        let count = overlapped(pipe, Some(deadline), stop, false, |op| unsafe {
            if write {
                WriteFile(pipe.raw(), bytes.as_ptr(), len, null_mut(), op)
            } else {
                ReadFile(pipe.raw(), bytes.as_mut_ptr(), len, null_mut(), op)
            }
        })
        .map_err(|_| err())? as usize;
        if count == 0 || count > len as usize {
            return Err(err());
        }
        bytes = &mut bytes[count..];
    }
    Ok(())
}

pub fn read_frame(
    pipe: &mut Pipe,
    limit: usize,
    deadline: Instant,
    stop: &AtomicBool,
) -> Result<Vec<u8>> {
    let mut header = [0; 4];
    transfer(pipe, &mut header, false, deadline, stop)?;
    let count = u32::from_be_bytes(header) as usize;
    if count == 0 || count > limit {
        return Err(Failure::new("invalidRequest"));
    }
    let mut bytes = vec![0; count];
    transfer(pipe, &mut bytes, false, deadline, stop)?;
    Ok(bytes)
}

pub fn write_frame(
    pipe: &mut Pipe,
    bytes: &[u8],
    deadline: Instant,
    stop: &AtomicBool,
) -> Result<()> {
    if bytes.is_empty() || bytes.len() > MAX_REQUEST.max(MAX_REPLY) {
        return Err(Failure::new("invalidRequest"));
    }
    transfer(
        pipe,
        &mut (bytes.len() as u32).to_be_bytes(),
        true,
        deadline,
        stop,
    )?;
    transfer(pipe, &mut bytes.to_vec(), true, deadline, stop)
}

pub use super::framing::encode_reply;

pub fn request(path: &Path, bytes: &[u8], deadline: Instant) -> Result<Reply> {
    if bytes.is_empty() || bytes.len() > MAX_REQUEST {
        return Err(Failure::new("invalidRequest"));
    }
    let pipe = connect(path, deadline)?;
    let reply = exchange(pipe, bytes, deadline, MAX_REPLY)?;
    serde_json::from_slice(&reply).map_err(|_| err())
}

fn exchange(
    mut pipe: Pipe,
    bytes: &[u8],
    deadline: Instant,
    reply_limit: usize,
) -> Result<Vec<u8>> {
    let stop = AtomicBool::new(false);
    write_frame(&mut pipe, bytes, deadline, &stop)?;
    let reply = read_frame(&mut pipe, reply_limit, deadline, &stop)?;
    let _ = transfer(&pipe, &mut [0], true, deadline, &stop);
    Ok(reply)
}

pub struct Delivery<R = Reply> {
    pub request: Vec<u8>,
    pub reply: mpsc::SyncSender<R>,
    pub deadline: Instant,
}

pub const INSTANCE_SHUTTING_DOWN: &str = "not_delivered_shutting_down";

#[derive(Default)]
struct Admission {
    enqueue: Mutex<()>,
    shutting_down: AtomicBool,
}

pub struct Server {
    admission: Arc<Admission>,
    stop: Arc<AtomicBool>,
    workers: Vec<JoinHandle<()>>,
}

impl Server {
    pub fn start(path: &Path) -> Result<(Self, mpsc::Receiver<Delivery>)> {
        let name = pipe_name(path)?;
        let descriptor = security::UserSecurity::new(false).map_err(|_| err())?;
        let first = instance(&name, &descriptor, true).map_err(|_| err())?;
        Self::start_bound(&name, &descriptor, first, encode_reply, |failure| {
            Reply::failure(None, failure)
        })
    }

    fn start_bound<R: Send + 'static>(
        name: &[u16],
        descriptor: &security::UserSecurity,
        first: Pipe,
        encode: fn(&R) -> Vec<u8>,
        failure_reply: fn(Failure) -> R,
    ) -> Result<(Self, mpsc::Receiver<Delivery<R>>)> {
        let mut pipes = Vec::with_capacity(INSTANCES as usize);
        pipes.push(first);
        for _ in 1..INSTANCES {
            pipes.push(instance(name, descriptor, false).map_err(|_| err())?);
        }
        let (sender, receiver) = mpsc::sync_channel(16);
        let mut server = Self {
            admission: Arc::default(),
            stop: Arc::new(AtomicBool::new(false)),
            workers: Vec::new(),
        };
        for pipe in pipes {
            let stop = server.stop.clone();
            let admission = server.admission.clone();
            let sender = sender.clone();
            let worker = thread::Builder::new()
                .spawn(move || serve(pipe, &stop, &admission, sender, encode, failure_reply))
                .map_err(|_| err())?;
            server.workers.push(worker);
        }
        Ok((server, receiver))
    }

    /// Schließt die Warteschlange für neue Aufträge. Der Aufrufer kann danach ausstehende ablehnen.
    pub fn begin_shutdown(&self) {
        let _enqueue = self.admission.enqueue.lock().unwrap();
        self.admission.shutting_down.store(true, Ordering::Release);
    }
}

/// Die App-Instanz hat einen eigenen Namensraum und teilt die Peer-Prüfung mit der Steuerung.
pub struct InstanceEndpoint(Vec<u16>);

impl InstanceEndpoint {
    pub fn new(scope: &str) -> Result<Self> {
        let prefix = scoped_prefix("fastra-app")?;
        let path = PathBuf::from(format!("{prefix}{scope}"));
        scoped_pipe_name(&path, &prefix).map(Self)
    }

    pub fn try_start<R: Send + 'static>(
        &self,
        encode: fn(&R) -> Vec<u8>,
        failure_reply: fn(Failure) -> R,
    ) -> Result<Option<(Server, mpsc::Receiver<Delivery<R>>)>> {
        let descriptor = security::UserSecurity::new(false).map_err(|_| err())?;
        let first = match instance(&self.0, &descriptor, true) {
            Ok(pipe) => pipe,
            Err(error)
                if matches!(
                    error.raw_os_error().map(|code| code as u32),
                    Some(ERROR_ACCESS_DENIED | ERROR_PIPE_BUSY)
                ) =>
            {
                return Ok(None)
            }
            Err(_) => return Err(err()),
        };
        Server::start_bound(&self.0, &descriptor, first, encode, failure_reply).map(Some)
    }

    pub fn forward(
        &self,
        bytes: &[u8],
        deadline: Instant,
        shutting_down_pid: Option<u32>,
    ) -> Result<Option<(u32, Vec<u8>)>> {
        if bytes.is_empty() || bytes.len() > MAX_REQUEST {
            return Err(Failure::new("invalidRequest"));
        }
        let pipe = match connect_named(&self.0, deadline) {
            Ok(pipe) => pipe,
            Err(error) if error.code == "endpointMissing" => return Ok(None),
            Err(error) => return Err(error),
        };
        let mut pid = 0;
        if unsafe { GetNamedPipeServerProcessId(pipe.raw(), &mut pid) } == 0
            || Some(pid) == shutting_down_pid
        {
            // Die bereits abgelehnte Anfrage während der Pipe-Freigabe nicht erneut senden.
            return Ok(None);
        }
        // Nach dem ersten Schreibversuch kann GTK bereits zugestellt haben.
        // Nach dem Senden braucht der Aufrufer eine ausdrückliche Antwort ohne Zustellung.
        exchange(pipe, bytes, deadline, MAX_REQUEST).map(|reply| Some((pid, reply)))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

fn serve<R>(
    mut pipe: Pipe,
    stop: &AtomicBool,
    admission: &Admission,
    sender: mpsc::SyncSender<Delivery<R>>,
    encode: fn(&R) -> Vec<u8>,
    failure_reply: fn(Failure) -> R,
) {
    while !stop.load(Ordering::Acquire) {
        match overlapped(&pipe, None, stop, true, |op| unsafe {
            ConnectNamedPipe(pipe.raw(), op)
        }) {
            Ok(_) => {}
            Err(OperationFailure::Disconnected) => {
                unsafe { DisconnectNamedPipe(pipe.raw()) };
                continue;
            }
            Err(OperationFailure::Stopped | OperationFailure::Fatal) => break,
        }
        if verify_peer(&pipe, true).is_err() {
            unsafe { DisconnectNamedPipe(pipe.raw()) };
            continue;
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        let flush_stop = AtomicBool::new(false);
        let already_shutting_down = admission.shutting_down.load(Ordering::Acquire);
        let (read_deadline, read_stop) = if already_shutting_down {
            (
                deadline.min(Instant::now() + Duration::from_millis(500)),
                &flush_stop,
            )
        } else {
            (deadline, stop)
        };
        let (reply, shutting_down) = match read_frame(&mut pipe, MAX_REQUEST, read_deadline, read_stop) {
            Ok(request) => match dispatch(request, deadline, stop, admission, &sender) {
                Ok(reply) => (reply, false),
                Err(error) => {
                    let is_shutdown = error.code == INSTANCE_SHUTTING_DOWN;
                    (failure_reply(error), is_shutdown)
                }
            },
            Err(error) => (failure_reply(error), already_shutting_down),
        };
        let (write_deadline, write_stop) =
            if shutting_down || admission.shutting_down.load(Ordering::Acquire) {
            // Während Server::drop darf eine laufende Shutdown-Antwort nicht abgebrochen werden,
            // damit der zweite Prozess zuverlässig erkennt, dass keine Zustellung erfolgte.
            (
                deadline.min(Instant::now() + Duration::from_millis(500)),
                &flush_stop,
            )
        } else {
            (deadline, stop)
        };
        if write_frame(&mut pipe, &encode(&reply), write_deadline, write_stop).is_ok() {
            // DisconnectNamedPipe verwirft ungelesene Daten. Eine Bestätigung
            // ersetzt das blockierende FlushFileBuffers für einen langsamen Client.
            let _ = transfer(&pipe, &mut [0], false, write_deadline, write_stop);
        }
        unsafe { DisconnectNamedPipe(pipe.raw()) };
    }
}

fn dispatch<R>(
    request: Vec<u8>,
    deadline: Instant,
    stop: &AtomicBool,
    admission: &Admission,
    sender: &mpsc::SyncSender<Delivery<R>>,
) -> Result<R> {
    let (tx, rx) = mpsc::sync_channel(1);
    {
        // Zulassung und Shutdown müssen geordnet sein, damit kein Auftrag hinter dem Leeren ankommt.
        let _enqueue = admission.enqueue.lock().unwrap();
        if admission.shutting_down.load(Ordering::Acquire) {
            return Err(Failure::new(INSTANCE_SHUTTING_DOWN));
        }
        sender
            .try_send(Delivery {
                request,
                reply: tx,
                deadline,
            })
            .map_err(|_| Failure::new("capacity"))?;
    }
    while !stop.load(Ordering::Acquire) && Instant::now() < deadline {
        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok(reply) => return Ok(reply),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => break,
        }
    }
    if let Ok(reply) = rx.try_recv() {
        return Ok(reply);
    }
    Err(err())
}

#[cfg(test)]
#[path = "windows/tests.rs"]
mod tests;
