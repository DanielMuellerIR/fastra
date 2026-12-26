//! Benutzereigene Instanzwahl vor GTK; Antworten stammen aus der GTK-Hauptschleife.
use fastra_core::local_control::Failure;
use fastra_io::local_control::transport::{
    Delivery, InstanceEndpoint, Server, INSTANCE_SHUTTING_DOWN, NATIVE_APPLICATION_ID,
    SYSTEM_APPLICATION_ID,
};
use gtk::glib::ExitCode;
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    pub(super) activate: bool,
    pub(super) paths: Vec<PathBuf>,
    pub(super) local_control_service: bool,
    pub(super) external_diff_service: bool,
}

impl Request {
    fn from_args(arguments: impl IntoIterator<Item = OsString>) -> io::Result<Self> {
        let mut request = Self {
            activate: false,
            paths: Vec::new(),
            local_control_service: false,
            external_diff_service: false,
        };
        let mut positional = false;
        for argument in arguments {
            let value = argument.to_str().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Expected a Unicode command-line argument",
                )
            })?;
            if !positional {
                match value {
                    "--" => {
                        positional = true;
                        continue;
                    }
                    "--local-control-service" => {
                        request.local_control_service = true;
                        continue;
                    }
                    "--external-diff-service" => {
                        request.external_diff_service = true;
                        continue;
                    }
                    value if value.starts_with('-') => {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidInput,
                            format!("Unknown option: {value}"),
                        ));
                    }
                    _ => {}
                }
            }
            // Nur der aufrufende Prozess kennt sein eigenes Arbeitsverzeichnis.
            request.paths.push(std::path::absolute(Path::new(value))?);
        }
        request.activate = request.paths.is_empty()
            && !request.local_control_service
            && !request.external_diff_service;
        Ok(request)
    }

    fn is_valid(&self) -> bool {
        self.paths.iter().all(|path| {
            path.is_absolute() && path.to_str().is_some_and(|path| !path.contains('\0'))
        }) && self.activate
            == (self.paths.is_empty() && !self.local_control_service && !self.external_diff_service)
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Response {
    exit_code: u8,
    ok: bool,
    error: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    not_delivered_shutting_down: bool,
}

impl Response {
    fn from_dispatch(result: Result<(), String>) -> Self {
        match result {
            Ok(()) => Self {
                exit_code: 0,
                ok: true,
                error: None,
                not_delivered_shutting_down: false,
            },
            Err(error) => Self {
                exit_code: 1,
                ok: false,
                error: Some(error),
                not_delivered_shutting_down: false,
            },
        }
    }

    fn shutting_down() -> Self {
        Self {
            not_delivered_shutting_down: true,
            ..Self::from_dispatch(Err("Fastra is shutting down.".into()))
        }
    }

    fn transport_failure(error: Failure) -> Self {
        if error.code == INSTANCE_SHUTTING_DOWN {
            return Self::shutting_down();
        }
        Self::from_dispatch(Err(error.message))
    }

    fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("instance response contains only JSON primitives")
    }
}

pub(super) struct Primary {
    server: Server,
    incoming: mpsc::Receiver<Delivery<Response>>,
}

impl Primary {
    pub(super) fn begin_shutdown(&self) {
        self.server.begin_shutdown();
        for delivery in self.incoming.try_iter() {
            let _ = delivery.reply.send(Response::shutting_down());
        }
    }

    pub(super) fn dispatch_pending(&self, mut dispatch: impl FnMut(Request) -> Result<(), String>) {
        for delivery in self.incoming.try_iter().take(4) {
            if Instant::now() >= delivery.deadline {
                continue;
            }
            let response = match serde_json::from_slice::<Request>(&delivery.request) {
                Ok(request) if request.is_valid() => Response::from_dispatch(dispatch(request)),
                _ => Response::from_dispatch(Err("Invalid Fastra instance request.".into())),
            };
            let _ = delivery.reply.send(response);
        }
    }
}

pub(super) enum Election {
    Primary(Primary),
    Forwarded(ExitCode),
}

fn transport_error(error: Failure) -> io::Error {
    io::Error::other(format!("{} ({})", error.message, error.code))
}

pub(super) fn elect() -> io::Result<Election> {
    let scope = if std::env::var_os("FASTRA_NATIVE_RUNTIME").is_some() {
        NATIVE_APPLICATION_ID
    } else {
        SYSTEM_APPLICATION_ID
    };
    elect_named(
        scope,
        || Request::from_args(std::env::args_os().skip(1)),
        std::thread::sleep,
    )
}

fn elect_named(
    scope: &str,
    request: impl FnOnce() -> io::Result<Request>,
    wait_to_retry: impl Fn(Duration),
) -> io::Result<Election> {
    let endpoint = InstanceEndpoint::new(scope).map_err(transport_error)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut request = Some(request);
    let mut bytes = Vec::new();
    let mut shutting_down_pid = None;
    while Instant::now() < deadline {
        if let Some((server, incoming)) = endpoint
            .try_start(Response::encode, Response::transport_failure)
            .map_err(transport_error)?
        {
            return Ok(Election::Primary(Primary { server, incoming }));
        }
        if let Some(request) = request.take() {
            bytes = serde_json::to_vec(&request()?)?;
        }
        if let Some((pid, reply)) = endpoint
            .forward(&bytes, deadline, shutting_down_pid)
            .map_err(transport_error)?
        {
            let response: Response = serde_json::from_slice(&reply)?;
            if response.ok != (response.exit_code == 0)
                || response.ok == response.error.is_some()
                || response.not_delivered_shutting_down && response.ok
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid Fastra instance response",
                ));
            }
            if !response.not_delivered_shutting_down {
                if let Some(error) = response.error {
                    crate::windows_native::attach_parent_console();
                    eprintln!("Fastra: {error}");
                }
                return Ok(Election::Forwarded(ExitCode::new(response.exit_code)));
            }
            // Nur die ausdrückliche Ablehnung ohne Zustellung erlaubt eine erneute Wahl.
            shutting_down_pid = Some(pid);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        wait_to_retry(remaining.min(Duration::from_millis(10)));
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "Fastra instance startup deadline",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        os::windows::io::{FromRawHandle, OwnedHandle},
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::{
        Foundation::INVALID_HANDLE_VALUE,
        Storage::FileSystem::{CreateFileW, FILE_READ_DATA, FILE_WRITE_DATA, OPEN_EXISTING},
        System::{RemoteDesktop::ProcessIdToSessionId, Threading::GetCurrentProcessId},
    };

    fn scope() -> String {
        format!("test-{}", fastra_io::local_control::uuid().as_str())
    }

    fn primary(scope: &str) -> Primary {
        match elect_named(
            scope,
            || panic!("primary must not consume arguments"),
            std::thread::sleep,
        )
        .unwrap()
        {
            Election::Primary(primary) => primary,
            Election::Forwarded(_) => panic!("expected primary instance"),
        }
    }

    #[test]
    fn forwards_activation_paths_and_service_flags_and_waits_for_dispatch() {
        let scope = scope();
        let primary = primary(&scope);
        let cwd = std::env::current_dir().unwrap();
        for (args, expected, succeeds) in [
            (
                vec![],
                Request {
                    activate: true,
                    paths: vec![],
                    local_control_service: false,
                    external_diff_service: false,
                },
                true,
            ),
            (
                vec!["notes.txt", "--", "-draft.txt"],
                Request {
                    activate: false,
                    paths: vec![cwd.join("notes.txt"), cwd.join("-draft.txt")],
                    local_control_service: false,
                    external_diff_service: false,
                },
                true,
            ),
            (
                vec!["--local-control-service", "--external-diff-service"],
                Request {
                    activate: false,
                    paths: vec![],
                    local_control_service: true,
                    external_diff_service: true,
                },
                false,
            ),
            (
                vec!["--local-control-service", "notes.txt"],
                Request {
                    activate: false,
                    paths: vec![cwd.join("notes.txt")],
                    local_control_service: true,
                    external_diff_service: false,
                },
                false,
            ),
            (
                vec!["--external-diff-service", "--", "-draft.txt"],
                Request {
                    activate: false,
                    paths: vec![cwd.join("-draft.txt")],
                    local_control_service: false,
                    external_diff_service: true,
                },
                false,
            ),
        ] {
            let scope = scope.clone();
            let (done, returned) = mpsc::sync_channel(1);
            let secondary = std::thread::spawn(move || {
                let election = elect_named(
                    &scope,
                    || Request::from_args(args.into_iter().map(OsString::from)),
                    std::thread::sleep,
                )
                .unwrap();
                let Election::Forwarded(code) = election else {
                    panic!("expected forwarding")
                };
                done.send(code.get()).unwrap();
            });
            let delivery = primary
                .incoming
                .recv_timeout(Duration::from_secs(3))
                .unwrap();
            assert_eq!(
                serde_json::from_slice::<Request>(&delivery.request).unwrap(),
                expected
            );
            assert!(matches!(
                returned.try_recv(),
                Err(mpsc::TryRecvError::Empty)
            ));
            let validation = super::super::service_option_error(
                expected.local_control_service,
                expected.external_diff_service,
                !expected.paths.is_empty(),
            );
            delivery
                .reply
                .send(Response::from_dispatch(
                    validation.map_or(Ok(()), |error| Err(error.into())),
                ))
                .unwrap();
            assert_eq!(
                returned.recv_timeout(Duration::from_secs(3)).unwrap(),
                u8::from(!succeeds)
            );
            secondary.join().unwrap();
        }
    }

    #[test]
    fn early_disconnects_allow_forwarding_and_primary_can_be_elected_again() {
        let scope = scope();
        let owner = primary(&scope);
        let sid = crate::windows_native::current_user_sid().unwrap();
        let mut session = 0;
        assert_ne!(
            unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) },
            0
        );
        let namespace = fastra_core::local_control::windows_pipe_test_suffix().unwrap();
        let name = crate::windows_native::wide(&format!(
            r"\\.\pipe\fastra-app-{sid}-{session}{namespace}-{scope}"
        ));
        let deadline = Instant::now() + Duration::from_secs(5);
        for _ in 0..12 {
            loop {
                let handle = unsafe {
                    CreateFileW(
                        name.as_ptr(),
                        FILE_READ_DATA | FILE_WRITE_DATA,
                        0,
                        null(),
                        OPEN_EXISTING,
                        0,
                        null_mut(),
                    )
                };
                if handle != INVALID_HANDLE_VALUE {
                    drop(unsafe { OwnedHandle::from_raw_handle(handle) });
                    break;
                }
                assert!(Instant::now() < deadline, "{}", io::Error::last_os_error());
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        let secondary_scope = scope.clone();
        let secondary = std::thread::spawn(move || {
            elect_named(
                &secondary_scope,
                || Request::from_args([]),
                std::thread::sleep,
            )
            .unwrap()
        });
        while !secondary.is_finished() && Instant::now() < deadline {
            owner.dispatch_pending(|request| {
                assert!(request.activate);
                Ok(())
            });
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(secondary.is_finished());
        assert!(
            matches!(secondary.join().unwrap(), Election::Forwarded(code) if code == ExitCode::SUCCESS)
        );
        drop(owner);
        drop(primary(&scope));
    }

    #[test]
    fn client_retries_after_shutdown_without_dispatch_and_becomes_primary() {
        let scope = scope();
        let old_primary = primary(&scope);
        old_primary.begin_shutdown();

        let (retrying, retry_observed) = mpsc::sync_channel(0);
        let (released, wait_for_release) = mpsc::sync_channel(0);
        let secondary = std::thread::spawn(move || {
            // Der neue Server bleibt auf seinem eigenen Thread, bis das Ergebnis feststeht.
            matches!(
                elect_named(
                    &scope,
                    || Request::from_args([]),
                    |_| {
                        retrying.send(()).unwrap();
                        wait_for_release
                            .recv_timeout(Duration::from_secs(3))
                            .unwrap();
                    }
                )
                .unwrap(),
                Election::Primary(_)
            )
        });
        // Der alte Endpunkt ist noch gebunden. Nur seine Ablehnung erlaubt den Retry.
        retry_observed.recv_timeout(Duration::from_secs(3)).unwrap();
        assert!(matches!(
            old_primary.incoming.try_recv(),
            Err(mpsc::TryRecvError::Empty)
        ));
        drop(old_primary);
        released.send(()).unwrap();
        assert!(secondary.join().unwrap());
    }
}
