//! Lokaler Windows-Transport. Der Host bestätigt die Zustellung und bei --wait das Schließen des Diffs.
use crate::{now, Request, MAX_MESSAGE};
use serde::{Deserialize, Serialize};
use std::{
    io,
    mem::size_of,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    path::{Component, Path, Prefix},
    ptr::{null, null_mut},
    sync::Arc,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{
        LocalFree, ERROR_BROKEN_PIPE, ERROR_FILE_NOT_FOUND, ERROR_IO_PENDING, ERROR_NO_DATA,
        ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, ERROR_PIPE_NOT_CONNECTED, GENERIC_READ,
        GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
    },
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        },
        Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG},
        GetTokenInformation, TokenSessionId, TokenUser, SECURITY_ATTRIBUTES, TOKEN_QUERY,
        TOKEN_USER,
    },
    Storage::FileSystem::{
        CreateFileW, ReadFile, WriteFile, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED,
        OPEN_EXISTING, PIPE_ACCESS_DUPLEX, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT,
    },
    System::{
        Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeClientSessionId,
            GetNamedPipeServerProcessId, PeekNamedPipe, PIPE_READMODE_BYTE,
            PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
        },
        Threading::{
            CreateEventW, GetCurrentProcess, OpenProcess, OpenProcessToken, WaitForSingleObject,
            INFINITE, PROCESS_QUERY_LIMITED_INFORMATION,
        },
        IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
    },
};

const MAX_FRAME: usize = MAX_MESSAGE + 32;
const MAX_CONNECTIONS: usize = 16;

fn failed() -> io::Error {
    io::Error::last_os_error()
}
fn checked(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(failed())
    } else {
        Ok(())
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn own(handle: HANDLE) -> io::Result<OwnedHandle> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        Err(failed())
    } else {
        Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
    }
}
struct Local(*mut std::ffi::c_void);
impl Drop for Local {
    fn drop(&mut self) {
        unsafe {
            LocalFree(self.0);
        }
    }
}

#[derive(PartialEq, Eq)]
struct Identity {
    sid: String,
    session: u32,
}
impl Identity {
    fn of(process: HANDLE) -> io::Result<Self> {
        let mut token = null_mut();
        checked(unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) })?;
        let token = own(token)?;
        let mut bytes = 0;
        unsafe {
            GetTokenInformation(token.as_raw_handle(), TokenUser, null_mut(), 0, &mut bytes);
        }
        if bytes < size_of::<TOKEN_USER>() as u32 {
            return Err(failed());
        }
        let mut buffer = vec![0usize; (bytes as usize).div_ceil(size_of::<usize>())];
        checked(unsafe {
            GetTokenInformation(
                token.as_raw_handle(),
                TokenUser,
                buffer.as_mut_ptr().cast(),
                bytes,
                &mut bytes,
            )
        })?;
        let user = unsafe { &*buffer.as_ptr().cast::<TOKEN_USER>() };
        let mut sid = null_mut();
        checked(unsafe { ConvertSidToStringSidW(user.User.Sid, &mut sid) })?;
        let _owned_sid = Local(sid.cast());
        // ConvertSidToStringSidW liefert einen von Windows terminierten SID-String.
        let len = (0..).take_while(|i| unsafe { *sid.add(*i) } != 0).count();
        let sid = String::from_utf16(unsafe { std::slice::from_raw_parts(sid, len) })
            .map_err(io::Error::other)?;
        let mut session = 0u32;
        checked(unsafe {
            GetTokenInformation(
                token.as_raw_handle(),
                TokenSessionId,
                (&mut session as *mut u32).cast(),
                size_of::<u32>() as u32,
                &mut bytes,
            )
        })?;
        Ok(Self { sid, session })
    }
    fn current() -> io::Result<Self> {
        Self::of(unsafe { GetCurrentProcess() })
    }
    fn name(&self) -> io::Result<String> {
        let suffix = fastra_core::local_control::windows_pipe_test_suffix()?;
        Ok(format!(
            r"\\.\pipe\fastra-diff-{}-{}{suffix}",
            self.sid, self.session
        ))
    }
}
pub fn pipe_name() -> io::Result<String> {
    Identity::current()?.name()
}

pub(crate) fn request_id() -> Result<String, i32> {
    let mut bytes = [0u8; 16];
    if unsafe {
        BCryptGenRandom(
            null_mut(),
            bytes.as_mut_ptr(),
            bytes.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    } != 0
    {
        return Err(6);
    }
    bytes[6] = (bytes[6] & 15) | 0x40;
    bytes[8] = (bytes[8] & 63) | 0x80;
    let mut id = String::with_capacity(36);
    for (index, byte) in bytes.iter().enumerate() {
        use std::fmt::Write as _;
        if matches!(index, 4 | 6 | 8 | 10) {
            id.push('-');
        }
        write!(id, "{byte:02x}").map_err(|_| 6)?;
    }
    Ok(id)
}
pub(crate) fn valid_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}
pub(crate) fn argument_path(value: &str) -> String {
    let bytes = value.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b'/' {
        format!(
            "{}:\\{}",
            (bytes[1] as char).to_ascii_uppercase(),
            value[3..].replace('/', "\\")
        )
    } else {
        value.to_owned()
    }
}
pub(crate) fn absolute_file_path(path: &Path) -> bool {
    path.is_absolute()
        && matches!(path.components().next(),
        Some(Component::Prefix(prefix)) if matches!(prefix.kind(),
            Prefix::Disk(_) | Prefix::VerbatimDisk(_) | Prefix::UNC(_, _) | Prefix::VerbatimUNC(_, _)))
}

fn timeout() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "diff pipe deadline")
}
fn pending_io(
    pipe: HANDLE,
    deadline: Option<Instant>,
    operation: impl FnOnce(*mut OVERLAPPED, *mut u32) -> io::Result<bool>,
) -> io::Result<usize> {
    if deadline.is_some_and(|end| end <= Instant::now()) {
        return Err(timeout());
    }
    let event = own(unsafe { CreateEventW(null(), 1, 0, null()) })?;
    let mut overlapped = OVERLAPPED {
        hEvent: event.as_raw_handle(),
        ..Default::default()
    };
    let mut transferred = 0;
    if operation(&mut overlapped, &mut transferred)? {
        return Ok(transferred as usize);
    }
    let millis = deadline.map_or(INFINITE, |end| {
        end.saturating_duration_since(Instant::now())
            .as_millis()
            .clamp(1, (INFINITE - 1) as u128) as u32
    });
    let outcome = unsafe { WaitForSingleObject(event.as_raw_handle(), millis) };
    if outcome != WAIT_OBJECT_0 {
        let error = if outcome == WAIT_TIMEOUT {
            timeout()
        } else {
            failed()
        };
        // Nach Cancel muss der Kernel den Zugriff auf OVERLAPPED und Puffer beendet haben.
        unsafe {
            CancelIoEx(pipe, &overlapped);
            GetOverlappedResult(pipe, &overlapped, &mut transferred, 1);
        }
        return Err(error);
    }
    checked(unsafe { GetOverlappedResult(pipe, &overlapped, &mut transferred, 0) })?;
    Ok(transferred as usize)
}
fn started(result: i32) -> io::Result<bool> {
    if result != 0 {
        return Ok(true);
    }
    let error = failed();
    if error.raw_os_error() == Some(ERROR_IO_PENDING as i32) {
        Ok(false)
    } else {
        Err(error)
    }
}
struct Pipe(OwnedHandle);
impl Pipe {
    fn read(&self, mut bytes: &mut [u8], deadline: Option<Instant>) -> io::Result<()> {
        while !bytes.is_empty() {
            let count = pending_io(
                self.0.as_raw_handle(),
                deadline,
                |overlapped, transferred| {
                    started(unsafe {
                        ReadFile(
                            self.0.as_raw_handle(),
                            bytes.as_mut_ptr(),
                            bytes.len() as u32,
                            transferred,
                            overlapped,
                        )
                    })
                },
            )?;
            if count == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            bytes = &mut bytes[count..];
        }
        Ok(())
    }
    fn write(&self, mut bytes: &[u8], deadline: Instant) -> io::Result<()> {
        while !bytes.is_empty() {
            let count = pending_io(
                self.0.as_raw_handle(),
                Some(deadline),
                |overlapped, transferred| {
                    started(unsafe {
                        WriteFile(
                            self.0.as_raw_handle(),
                            bytes.as_ptr(),
                            bytes.len() as u32,
                            transferred,
                            overlapped,
                        )
                    })
                },
            )?;
            if count == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            bytes = &bytes[count..];
        }
        Ok(())
    }
    fn read_code(&self, deadline: Option<Instant>) -> io::Result<i32> {
        let mut reply = [0; 4];
        self.read(&mut reply, deadline)?;
        Ok(i32::from_be_bytes(reply))
    }
    fn end(&self, deadline: Instant) -> io::Result<()> {
        let mut ack = [0];
        self.read(&mut ack, Some(deadline))?;
        if ack == [1] {
            Ok(())
        } else {
            Err(io::ErrorKind::InvalidData.into())
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    request: Request,
    wait: bool,
}

/// Der Host kann accept auf einem Worker mit kurzen Fristen aufrufen und Verbindungen separat bearbeiten.
pub struct Listener {
    identity: Identity,
    name: String,
    next: Pipe,
    active: Arc<()>,
}
impl Listener {
    pub fn bind() -> io::Result<Self> {
        let identity = Identity::current()?;
        let name = identity.name()?;
        Self::bind_named(identity, name)
    }

    fn bind_named(identity: Identity, name: String) -> io::Result<Self> {
        let next = Self::instance(&identity, &name, true)?;
        Ok(Self {
            identity,
            name,
            next,
            active: Arc::new(()),
        })
    }
    fn instance(identity: &Identity, name: &str, first: bool) -> io::Result<Pipe> {
        let acl = wide(&format!("D:P(A;;GA;;;{})", identity.sid));
        let mut descriptor = null_mut();
        checked(unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                acl.as_ptr(),
                1,
                &mut descriptor,
                null_mut(),
            )
        })?;
        let descriptor = Local(descriptor);
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: 0,
        };
        let handle = unsafe {
            CreateNamedPipeW(
                wide(name).as_ptr(),
                PIPE_ACCESS_DUPLEX
                    | FILE_FLAG_OVERLAPPED
                    | if first {
                        FILE_FLAG_FIRST_PIPE_INSTANCE
                    } else {
                        0
                    },
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                4096,
                4096,
                0,
                &attributes,
            )
        };
        own(handle).map(Pipe)
    }
    pub fn accept(&mut self, deadline: Instant) -> io::Result<Connection> {
        loop {
            if Instant::now() >= deadline {
                return Err(timeout());
            }
            if Arc::strong_count(&self.active) > MAX_CONNECTIONS {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            }
            let handle = self.next.0.as_raw_handle();
            let disconnected = |error: &io::Error| {
                matches!(
                    error.raw_os_error().map(|code| code as u32),
                    Some(ERROR_NO_DATA | ERROR_BROKEN_PIPE | ERROR_PIPE_NOT_CONNECTED)
                )
            };
            let result = pending_io(handle, Some(deadline), |overlapped, _| {
                match started(unsafe { ConnectNamedPipe(handle, overlapped) }) {
                    Err(error) if error.raw_os_error() == Some(ERROR_PIPE_CONNECTED as i32) => {
                        Ok(true)
                    }
                    result => result,
                }
            });
            match result {
                Ok(_) => {}
                Err(error) if disconnected(&error) => {
                    unsafe { DisconnectNamedPipe(handle) };
                    continue;
                }
                Err(error) => return Err(error),
            }
            let mut session = 0;
            let peer = checked(unsafe { GetNamedPipeClientSessionId(handle, &mut session) });
            // Peek erkennt einen bereits geschlossenen Leser, ohne auf ein Paket zu warten.
            let ready = peer.and_then(|_| {
                checked(unsafe {
                    PeekNamedPipe(handle, null_mut(), 0, null_mut(), null_mut(), null_mut())
                })
            });
            match ready {
                Ok(()) if session == self.identity.session => {}
                Ok(()) => {
                    unsafe { DisconnectNamedPipe(handle) };
                    continue;
                }
                Err(error) if disconnected(&error) => {
                    unsafe { DisconnectNamedPipe(handle) };
                    continue;
                }
                Err(error) => return Err(error),
            }
            // Eine neue Instanz offen halten, auch wenn eine frühere für --wait verbunden bleibt.
            let next = Self::instance(&self.identity, &self.name, false)?;
            let pipe = std::mem::replace(&mut self.next, next);
            return Ok(Connection {
                pipe,
                _active: self.active.clone(),
            });
        }
    }
}

pub struct Connection {
    pipe: Pipe,
    _active: Arc<()>,
}
impl Connection {
    fn read_envelope(&self, deadline: Instant) -> Result<Envelope, i32> {
        let mut header = [0; 4];
        self.pipe.read(&mut header, Some(deadline)).map_err(|_| 6)?;
        let count = u32::from_be_bytes(header) as usize;
        if count == 0 || count > MAX_FRAME {
            return Err(2);
        }
        let mut bytes = vec![0; count];
        self.pipe.read(&mut bytes, Some(deadline)).map_err(|_| 6)?;
        serde_json::from_slice(&bytes).map_err(|_| 4)
    }

    pub fn receive(self, deadline: Instant) -> Result<Delivery, i32> {
        let validated = self.read_envelope(deadline).and_then(|mut envelope| {
            envelope.request.id.make_ascii_lowercase();
            let wall = now();
            envelope.request.validate(wall)?;
            Ok((envelope, wall))
        });
        let (envelope, wall) = match validated {
            Ok(request) => request,
            Err(code) => {
                if matches!(code, 2 | 4) && self.pipe.write(&code.to_be_bytes(), deadline).is_ok() {
                    // Bestätigung innerhalb derselben Frist, bevor die Pipe geschlossen wird.
                    let _ = self.pipe.end(deadline);
                }
                return Err(code);
            }
        };
        let deadline = deadline
            .min(Instant::now() + Duration::from_secs_f64(envelope.request.deadline - wall));
        Ok(Delivery {
            request: envelope.request,
            wait: envelope.wait,
            deadline,
            connection: self,
        })
    }
}
pub struct Delivery {
    pub request: Request,
    pub wait: bool,
    pub deadline: Instant,
    connection: Connection,
}
impl Delivery {
    /// Erst nach Öffnen des Diffs mit 0 bestätigen. Bei --wait den Rückgabewert am Diff halten.
    pub fn acknowledge(self, code: i32) -> io::Result<Option<Completion>> {
        // Nach Ablauf der Arbeitsfrist bekommt nur die Fehlerantwort ein kurzes Schreibfenster.
        let deadline = if code == 6 && Instant::now() >= self.deadline {
            Instant::now() + Duration::from_millis(250)
        } else {
            self.deadline
        };
        self.connection.pipe.write(&code.to_be_bytes(), deadline)?;
        if self.wait && code == 0 {
            Ok(Some(Completion {
                connection: self.connection,
            }))
        } else {
            self.connection.pipe.end(deadline)?;
            Ok(None)
        }
    }
}
pub struct Completion {
    connection: Connection,
}
impl Completion {
    pub fn is_connected(&self) -> bool {
        unsafe {
            PeekNamedPipe(
                self.connection.pipe.0.as_raw_handle(),
                null_mut(),
                0,
                null_mut(),
                null_mut(),
                null_mut(),
            ) != 0
        }
    }
    pub fn finish(self, code: i32, deadline: Instant) -> io::Result<()> {
        self.connection.pipe.write(&code.to_be_bytes(), deadline)?;
        self.connection.pipe.end(deadline)
    }
}

pub struct Client(Pipe);
impl Client {
    /// Ohne Instanz darf der Aufrufer die App starten. Eine volle Pipe belegt eine laufende App.
    pub fn connect() -> io::Result<Option<Self>> {
        let identity = Identity::current()?;
        Self::connect_named(&identity, &identity.name()?)
    }

    fn connect_named(identity: &Identity, name: &str) -> io::Result<Option<Self>> {
        let handle = unsafe {
            CreateFileW(
                wide(name).as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                null_mut(),
            )
        };
        let pipe = match own(handle) {
            Ok(handle) => Pipe(handle),
            Err(error) if error.raw_os_error() == Some(ERROR_FILE_NOT_FOUND as i32) => {
                return Ok(None)
            }
            Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) => {
                return Err(io::ErrorKind::WouldBlock.into())
            }
            Err(error) => return Err(error),
        };
        let mut pid = 0;
        checked(unsafe { GetNamedPipeServerProcessId(pipe.0.as_raw_handle(), &mut pid) })?;
        let server = own(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) })?;
        if &Identity::of(server.as_raw_handle())? != identity {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(Some(Self(pipe)))
    }

    pub fn deliver(self, request: &Request, wait: bool, deadline: Instant) -> Result<(), i32> {
        let bytes = serde_json::to_vec(&Envelope {
            request: request.clone(),
            wait,
        })
        .map_err(|_| 2)?;
        if bytes.len() > MAX_FRAME {
            return Err(2);
        }
        let pipe = self.0;
        pipe.write(&(bytes.len() as u32).to_be_bytes(), deadline)
            .map_err(|_| 6)?;
        pipe.write(&bytes, deadline).map_err(|_| 6)?;
        let code = pipe.read_code(Some(deadline)).map_err(|_| 6)?;
        let code = if code == 0 && wait {
            pipe.read_code(None).map_err(|_| 6)?
        } else {
            code
        };
        // Der Host kann die Pipe nach diesem Byte schließen, ohne eine Antwort zu verwerfen.
        let _ = pipe.write(&[1], Instant::now() + Duration::from_secs(1));
        match code {
            0 => Ok(()),
            2..=4 => Err(code),
            _ => Err(6),
        }
    }
}

#[cfg(test)]
#[test]
fn malformed_frames_reply_with_their_wire_status() {
    for (count, body, expected) in [(0u32, &b""[..], 2), (1, &b"{"[..], 4)] {
        let identity = Identity::current().unwrap();
        let name = format!("{}-test-{}", identity.name().unwrap(), request_id().unwrap());
        let pipe = Listener::instance(&identity, &name, true).unwrap();
        let name = wide(&name);
        let deadline = Instant::now() + Duration::from_secs(3);
        let worker = std::thread::spawn(move || {
            pending_io(
                pipe.0.as_raw_handle(),
                Some(deadline),
                |op, _| match started(unsafe { ConnectNamedPipe(pipe.0.as_raw_handle(), op) }) {
                    Err(error) if error.raw_os_error() == Some(ERROR_PIPE_CONNECTED as i32) => {
                        Ok(true)
                    }
                    result => result,
                },
            )
            .unwrap();
            let connection = Connection {
                pipe,
                _active: Arc::new(()),
            };
            assert_eq!(connection.receive(deadline).err(), Some(expected));
        });
        let client = Pipe(
            own(unsafe {
                CreateFileW(
                    name.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    0,
                    null(),
                    OPEN_EXISTING,
                    FILE_FLAG_OVERLAPPED,
                    null_mut(),
                )
            })
            .unwrap(),
        );
        client.write(&count.to_be_bytes(), deadline).unwrap();
        client.write(body, deadline).unwrap();
        assert_eq!(client.read_code(Some(deadline)).unwrap(), expected);
        client.write(&[1], deadline).unwrap();
        worker.join().unwrap();
    }
}

#[cfg(test)]
#[test]
fn listener_accepts_a_delivery_after_repeated_early_disconnects() {
    let identity = Identity::current().unwrap();
    let name = format!("{}-test-{}", identity.name().unwrap(), request_id().unwrap());
    let mut listener = Listener::bind_named(Identity::current().unwrap(), name.clone()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let raw_client = || {
        own(unsafe {
            CreateFileW(
                wide(&name).as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                null_mut(),
            )
        })
    };
    // Der erste Client verschwindet sicher vor ConnectNamedPipe.
    drop(raw_client().unwrap());
    let worker = std::thread::spawn(move || loop {
        let connection = listener.accept(deadline).unwrap();
        if let Ok(delivery) = connection.receive(deadline) {
            assert_eq!(delivery.request.left_label, "valid");
            delivery.acknowledge(0).unwrap();
            break;
        }
    });
    for _ in 0..5 {
        loop {
            match raw_client() {
                Ok(client) => {
                    drop(client);
                    break;
                }
                Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) => {
                    assert!(Instant::now() < deadline);
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("{error}"),
            }
        }
    }
    let client = loop {
        match Client::connect_named(&identity, &name) {
            Ok(Some(client)) => break client,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(10));
            }
            result => panic!("unexpected connect result: {:?}", result.err()),
        }
    };
    let directory = tempfile::tempdir_in(".").unwrap();
    let root = std::fs::canonicalize(directory.path()).unwrap();
    let request = Request {
        version: 1,
        id: request_id().unwrap(),
        deadline: now() + 5.0,
        left_path: argument_path(root.join("left.txt").to_str().unwrap()),
        right_path: argument_path(root.join("right.txt").to_str().unwrap()),
        left_label: "valid".into(),
        right_label: "right".into(),
        read_only: true,
        focus_diff: false,
    };
    client.deliver(&request, false, deadline).unwrap();
    worker.join().unwrap();
}

#[cfg(test)]
#[test]
fn expired_delivery_can_send_a_timeout_reply() {
    let identity = Identity::current().unwrap();
    let name = format!("{}-test-{}", identity.name().unwrap(), request_id().unwrap());
    let mut listener = Listener::bind_named(Identity::current().unwrap(), name.clone()).unwrap();
    let client = Client::connect_named(&identity, &name).unwrap().unwrap().0;
    let wire_deadline = Instant::now() + Duration::from_secs(5);
    let directory = tempfile::tempdir_in(".").unwrap();
    let root = std::fs::canonicalize(directory.path()).unwrap();
    let request = Request {
        version: 1,
        id: request_id().unwrap(),
        deadline: now() + 5.0,
        left_path: root.join("left.txt").to_str().unwrap().into(),
        right_path: root.join("right.txt").to_str().unwrap().into(),
        left_label: "left".into(),
        right_label: "right".into(),
        read_only: true,
        focus_diff: false,
    };
    let worker = std::thread::spawn(move || {
        let connection = listener.accept(wire_deadline).unwrap();
        let delivery = connection.receive(wire_deadline).unwrap();
        // Die abgelaufene Arbeitsfrist soll den Fehlercode nicht unterdrücken.
        let delivery = Delivery {
            deadline: Instant::now(),
            ..delivery
        };
        assert!(delivery.acknowledge(6).unwrap().is_none());
    });
    let frame = serde_json::to_vec(&Envelope {
        request,
        wait: false,
    })
    .unwrap();
    client
        .write(&(frame.len() as u32).to_be_bytes(), wire_deadline)
        .unwrap();
    client.write(&frame, wire_deadline).unwrap();
    assert_eq!(client.read_code(Some(wire_deadline)).unwrap(), 6);
    client.write(&[1], wire_deadline).unwrap();
    worker.join().unwrap();
}
