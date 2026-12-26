//! Ausdrücklich gestartete MacroRun-Läufe in einer eigenen Schreib-Sandbox.
use crate::read::{self as runtime, RuntimeProofs};
use fastra_core::{four_d, Cancellation, Limits};
#[cfg(target_os = "linux")]
use fastra_process::Environment;
use fastra_process::{self as process, Policy};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Condvar, Mutex, OnceLock,
    },
    time::Duration,
};
mod cause;
pub use cause::{CaptureCause, Cause, LaunchCause};
pub(crate) mod private_project;
#[cfg(target_os = "linux")]
mod sandbox;
#[cfg(windows)]
#[path = "macro_run/sandbox_windows.rs"]
mod sandbox;
#[cfg(all(test, target_os = "linux"))]
mod tests;
mod worker;
const SOURCE_LIMIT: usize = 4 * 1024 * 1024;
const OUTPUT_LIMIT: usize = 8 * 1024 * 1024;
const STATUS_LIMIT: usize = 16 * 1024;
const WORKER_INPUT_LIMIT: usize = process::MAX_INPUT_BYTES;
const JSON_LIMIT: usize = 32 * 1024 * 1024;
pub(crate) const TIMEOUT: Duration = Duration::from_secs(60);
const VARIANTS: [&str; 4] = [
    "komplettieren",
    "komplettieren-ohne-nv",
    "komplettieren-ohne-var",
    "komplettieren-ohne-nv-var",
];
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Changed(String),
    Unchanged,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    runtime: RuntimeProofs,
    #[cfg(target_os = "linux")]
    parent_net: String,
    #[cfg(windows)]
    runtime_path: PathBuf,
    #[cfg(windows)]
    appcontainer: String,
    project: String,
    project_identity: (u64, u64),
    code: String,
    variant: String,
    method: String,
    token: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultFileKind {
    Status,
    Output,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "detail", rename_all = "snake_case")]
pub enum Failure {
    /// Externes Fehlerdetail direkt aus `MacroRun.4dm` (`FEHLER <detail>`).
    External(String),
    /// Laufzeitüberschreitung mit konkreter Frist in Sekunden (60 s Tool4D, 65 s äußerer Worker).
    TimedOut(u64),
    /// Tool4D wurde durch ein Signal abgebrochen; auch ein frühes OK wird nicht übernommen.
    Signaled {
        signal: i32,
        stderr: String,
    },
    /// Tool4D schrieb keine Statusdatei; Prozessstatus und fremdes stderr bleiben getrennt.
    MissingStatus {
        exit_code: Option<i32>,
        stderr: String,
    },
    /// Unbekannte Statuszeile aus `<output>.status`.
    UnrecognizedStatus(String),
    /// Status des äußeren Workers, getrennt vom Status des inneren Tool4D-Prozesses.
    SandboxExit {
        exit_code: Option<i32>,
        signal: Option<i32>,
        stderr: String,
    },
    /// Fehler beim Starten eines Prozesses oder beim Öffnen des privaten Host-Kanals.
    ProcessLaunch {
        cause: LaunchCause,
        message: String,
    },
    /// Interner Prozess-Capture-Fehler getrennt von eventuell bereits erfasstem stderr.
    ProcessCapture {
        cause: CaptureCause,
        message: String,
        stderr: String,
    },
    /// Zugriffsfehler auf die gewählte Tool4D-Runtime oder ihr Resources-Verzeichnis.
    RuntimeAccess(String),
    /// Die geprüfte Mount-Bindung der Tool4D-Runtime wurde geändert.
    RuntimeBindingChanged(String),
    /// Interner Engine-Fehler aus `fastra_core`.
    CoreEngine(i32),
    /// Interner Regex-Fehler aus `fastra_core`.
    CoreRegex {
        code: i32,
        offset: i32,
    },
    /// Anwendungseigener Fehlercode aus Fastra.
    Internal(Cause),
    /// Unveränderter Fehler des Betriebssystems oder einer externen Bibliothek.
    System(String),
    ResultFileLimit {
        kind: ResultFileKind,
        bytes: usize,
    },
    RuntimeSetup(String),
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::External(detail) => write!(f, "{detail}"),
            Self::TimedOut(seconds) => {
                write!(f, "MacroRun timed out after {seconds} seconds and was stopped")
            }
            Self::Signaled { signal, stderr } => {
                if stderr.trim().is_empty() {
                    write!(f, "Tool4D was terminated by signal {signal}")
                } else {
                    write!(f, "Tool4D was terminated by signal {signal}\n{stderr}")
                }
            }
            Self::MissingStatus {
                exit_code,
                stderr,
            } => write!(
                f,
                "Tool4D did not write a status file. The selected engine project requires MacroRun.\nTool4D exit {exit_code:?}: {stderr}"
            ),
            Self::UnrecognizedStatus(line) => write!(f, "Unrecognized MacroRun status: {line}"),
            Self::SandboxExit {exit_code, signal, stderr} => write!(f, "Macro sandbox failed (exit {exit_code:?}, signal {signal:?}): {stderr}"),
            Self::ProcessLaunch { message, .. } => write!(f, "Macro process launch failed: {message}"),
            Self::ProcessCapture {
                cause,
                message,
                stderr,
            } => {
                let prefix = match cause {
                    CaptureCause::Stdin if !message.starts_with("child stdin: ") => "child stdin: ",
                    CaptureCause::Host if !message.starts_with("private host channel: ") => {
                        "private host channel: "
                    }
                    _ => "",
                };
                if stderr.trim().is_empty() {
                    write!(f, "Macro process capture failed: {prefix}{message}")
                } else {
                    write!(
                        f,
                        "Macro process capture failed: {prefix}{message}\n{stderr}"
                    )
                }
            }
            Self::RuntimeAccess(detail) => write!(f, "Tool4D runtime access failed: {detail}"),
            Self::RuntimeBindingChanged(name) => {
                if name.is_empty() {
                    write!(f, "Mounted runtime binding changed")
                } else {
                    write!(f, "Mounted runtime binding changed: {name}")
                }
            }
            Self::CoreEngine(code) => write!(f, "Core engine error {code}"),
            Self::CoreRegex { code, offset } => {
                write!(f, "Core regex error {code} at offset {offset}")
            }
            Self::Internal(cause) => cause.fmt(f),
            Self::System(detail) | Self::RuntimeSetup(detail) => f.write_str(detail),
            Self::ResultFileLimit { kind, bytes } => {
                let label = match kind {
                    ResultFileKind::Status => "status",
                    ResultFileKind::Output => "result",
                };
                write!(f, "Regular UTF-8 {label} up to {bytes} bytes required")
            }
        }
    }
}
fn process_failure(error: process::Error, timeout_seconds: u64) -> Failure {
    match error {
        process::Error::TimedOut(_) => Failure::TimedOut(timeout_seconds),
        process::Error::Cancelled(_) => Failure::Internal(Cause::Cancelled),
        process::Error::OutputLimit(_) => Failure::Internal(Cause::ProcessOutputLimit),
        process::Error::Unavailable => Failure::Internal(Cause::Unavailable),
        process::Error::InvalidPolicy => Failure::Internal(Cause::InvalidPolicy),
        process::Error::Launch(message) => Failure::ProcessLaunch {
            cause: LaunchCause::classify(&message),
            message,
        },
        process::Error::Capture { message, output } => {
            let cause = CaptureCause::classify(&message);
            let detail = match cause {
                CaptureCause::Stdin => message.strip_prefix("child stdin: "),
                CaptureCause::Host => message.strip_prefix("private host channel: "),
                _ => None,
            };
            Failure::ProcessCapture {
                cause,
                message: detail.map(str::to_owned).unwrap_or(message),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            }
        }
    }
}
#[cfg(target_os = "linux")]
fn worker_discovery_failure(error: process::Error) -> Failure {
    match error {
        process::Error::TimedOut(_) => Failure::Internal(Cause::DiscoveryTimeout),
        other => process_failure(other, 0),
    }
}
fn core_failure(error: fastra_core::Error) -> Failure {
    match error {
        fastra_core::Error::Cancelled => Failure::Internal(Cause::Cancelled),
        fastra_core::Error::Limit => Failure::Internal(Cause::Limit),
        fastra_core::Error::InvalidRange => Failure::Internal(Cause::InvalidRange),
        fastra_core::Error::Stale => Failure::Internal(Cause::CoreStale),
        fastra_core::Error::InvalidApproval => Failure::Internal(Cause::InvalidApproval),
        fastra_core::Error::Engine(code) => Failure::CoreEngine(code),
        fastra_core::Error::Regex { code, offset } => Failure::CoreRegex { code, offset },
    }
}
fn runtime_read_failure(error: runtime::Error) -> Failure {
    match error.kind {
        runtime::ErrorKind::Cancelled => Failure::Internal(Cause::Cancelled),
        runtime::ErrorKind::Limit => Failure::Internal(Cause::Limit),
        runtime::ErrorKind::Stale => {
            let name = error
                .detail
                .strip_prefix("Mounted runtime binding changed: ")
                .unwrap_or(&error.detail);
            Failure::RuntimeBindingChanged(name.to_owned())
        }
        runtime::ErrorKind::Layout => match error.detail.as_str() {
            "Runtime parent missing" => Failure::Internal(Cause::RuntimeParent),
            "Runtime executable name" => Failure::Internal(Cause::RuntimeExecutable),
            "Runtime binding has wrong file type" => Failure::Internal(Cause::RuntimeType),
            _ => Failure::RuntimeSetup(error.detail),
        },
        runtime::ErrorKind::Isolation | runtime::ErrorKind::Unavailable => {
            Failure::RuntimeSetup(error.detail)
        }
        _ => Failure::RuntimeAccess(error.detail),
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    version: u32,
    token: String,
    result: Result<Outcome, Failure>,
}
fn check(cancel: &Cancellation) -> Result<(), Failure> {
    cancel.check().map_err(core_failure)
}
fn io(e: impl std::fmt::Display) -> Failure {
    Failure::System(e.to_string())
}
fn validate(variant: &str, method: &str) -> Result<(), Failure> {
    if !VARIANTS.contains(&variant) {
        return Err(Failure::Internal(Cause::UnsupportedVariant));
    }
    if method.is_empty() || method.len() > 1024 || method.contains(['|', '\0', '\r', '\n']) {
        return Err(Failure::Internal(Cause::InvalidMethod));
    }
    if method == "00_DM_Info" || method.starts_with("Compiler_") {
        return Err(Failure::Internal(Cause::ExcludedMethod));
    }
    Ok(())
}
fn arguments(
    project: &Path,
    input: &Path,
    output: &Path,
    variant: &str,
    method: &str,
) -> Result<Vec<OsString>, Failure> {
    validate(variant, method)?;
    let paths =
        [project, input, output].map(|p| p.to_str().ok_or(Failure::Internal(Cause::PathEncoding)));
    let [project, input, output] = paths;
    let (project, input, output) = (project?, input?, output?);
    if [input, output].iter().any(|p| p.contains(['|', '\0'])) {
        return Err(Failure::Internal(Cause::PathDelimiter));
    }
    Ok(vec![
        "--project".into(),
        project.into(),
        "--dataless".into(),
        "--skip-onstartup".into(),
        "--opening-mode".into(),
        "interpreted".into(),
        "--startup-method".into(),
        "MacroRun".into(),
        "--user-param".into(),
        format!("{input}|{output}|{variant}|{method}").into(),
    ])
}
fn interpret_detailed(status: &str, output: Option<String>) -> Result<Outcome, Failure> {
    let line = status.trim();
    if line == "OK" {
        return output
            .filter(|s| !s.is_empty())
            .map(Outcome::Changed)
            .ok_or(Failure::Internal(Cause::MissingResult));
    }
    if line == "UNVERAENDERT" {
        return Ok(Outcome::Unchanged);
    }
    if let Some(detail) = line.strip_prefix("FEHLER") {
        return Err(if detail.trim().is_empty() {
            Failure::Internal(Cause::MissingErrorDetail)
        } else {
            Failure::External(detail.trim().into())
        });
    }
    Err(Failure::UnrecognizedStatus(line.into()))
}
fn finish_worker_process<F>(process: &process::Output, read_files: F) -> Result<Outcome, Failure>
where
    F: FnOnce() -> Result<(Option<String>, Option<String>), Failure>,
{
    if let Some(signal) = process.signal {
        return Err(Failure::Signaled {
            signal,
            stderr: String::from_utf8_lossy(&process.stderr).into_owned(),
        });
    }
    let (status, output) = read_files()?;
    let Some(status) = status else {
        return Err(Failure::MissingStatus {
            exit_code: process.exit_code,
            stderr: String::from_utf8_lossy(&process.stderr).into_owned(),
        });
    };
    interpret_detailed(&status, output)
}
fn bounded_file(
    path: &Path,
    kind: ResultFileKind,
    limit: usize,
) -> Result<Option<String>, Failure> {
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;
    #[cfg(unix)]
    let opened = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(path);
    #[cfg(windows)]
    let opened = crate::secure_path::open_chain(path, false).map(|(_, file)| file);
    let mut file = match opened {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io(e)),
    };
    let meta = file.metadata().map_err(io)?;
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err(Failure::ResultFileLimit { kind, bytes: limit });
    }
    let mut bytes = Vec::new();
    (&mut file)
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    if bytes.len() > limit || bytes.len() != meta.len() as usize {
        return Err(Failure::Internal(Cause::ResultChanged));
    }
    String::from_utf8(bytes)
        .map(|s| Some(s.strip_prefix('\u{feff}').unwrap_or(&s).to_owned()))
        .map_err(|_| Failure::Internal(Cause::ResultEncoding))
}
// FIFO statt eines blockierenden Mutex: wartende Fenster können ihren Auftrag abbrechen.
static QUEUE: OnceLock<(Mutex<std::collections::VecDeque<u64>>, Condvar)> = OnceLock::new();
static NEXT: AtomicU64 = AtomicU64::new(1);
struct Slot(u64);
impl Slot {
    fn acquire(cancel: &Cancellation) -> Result<Self, Failure> {
        let (mutex, wake) = QUEUE.get_or_init(Default::default);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let mut queue = mutex.lock().map_err(io)?;
        queue.push_back(id);
        loop {
            if let Err(e) = check(cancel) {
                queue.retain(|n| *n != id);
                wake.notify_all();
                return Err(e);
            }
            if queue.front() == Some(&id) {
                return Ok(Self(id));
            }
            queue = wake
                .wait_timeout(queue, Duration::from_millis(20))
                .map_err(io)?
                .0;
        }
    }
}
impl Drop for Slot {
    fn drop(&mut self) {
        let (mutex, wake) = QUEUE.get().unwrap();
        if let Ok(mut queue) = mutex.lock() {
            queue.retain(|n| *n != self.0);
            wake.notify_all();
        }
    }
}
pub struct Query<'a> {
    pub runtime: &'a Path,
    pub engine: &'a Path,
    pub original: &'a str,
    pub variant: &'a str,
    pub method: &'a str,
    pub cancel: &'a Cancellation,
    pub process_cancel: &'a process::Cancellation,
    pub should_start: &'a (dyn Fn() -> bool + Sync),
}
/// Auf einer Hintergrundqueue. Die UI bestätigt die vollständige Lease nach Erhalt des seriellen Slots erneut.
pub fn execute_detailed(query: Query<'_>) -> Result<Outcome, Failure> {
    validate(query.variant, query.method)?;
    check(query.cancel)?;
    if query.original.len() > SOURCE_LIMIT {
        return Err(Failure::Internal(Cause::SourceLimit));
    }
    let _slot = Slot::acquire(query.cancel)?;
    let verify = || -> Result<(), Failure> {
        check(query.cancel)?;
        if !(query.should_start)() {
            return Err(Failure::Internal(Cause::ChangedBeforeStart));
        }
        Ok(())
    };
    verify()?;
    let learned = four_d::learned_suffixes(query.original, Limits::default(), query.cancel)
        .map_err(core_failure)?;
    let code = four_d::transform_tokens(
        query.original,
        four_d::TokenTransform::Detokenize,
        Limits::default(),
        query.cancel,
    )
    .map_err(core_failure)?;
    let runtime = runtime::runtime(query.runtime).map_err(runtime_read_failure)?;
    let directory = tempfile::Builder::new()
        .prefix("fastra-macro-")
        .tempdir()
        .map_err(io)?;
    #[cfg(windows)]
    let profile = {
        fastra_io::check_runtime_path(directory.path()).map_err(io)?;
        crate::windows::AppContainer::new(directory.path()).map_err(io)?
    };
    let project = private_project::copy(
        query.engine,
        &directory.path().join("engine"),
        query.cancel,
        #[cfg(windows)]
        &profile,
    )?;
    verify()?;
    let token = format!(
        "{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let result = sandbox::execute(
        &runtime,
        directory.path(),
        &project,
        &code,
        query.variant,
        query.method,
        &token,
        query.cancel,
        query.process_cancel,
        &verify,
        #[cfg(windows)]
        &profile,
    )?;
    check(query.cancel)?;
    match result {
        Outcome::Changed(text) => {
            let text = text.replace("\r\n", "\n").replace('\r', "\n");
            if text.len() > four_d::MAX_SOURCE_BYTES {
                return Err(Failure::Internal(Cause::RetokenizeLimit));
            }
            let result = four_d::retokenize(
                &text,
                &learned,
                Limits {
                    max_output_bytes: OUTPUT_LIMIT,
                    ..Default::default()
                },
                query.cancel,
            )
            .map_err(core_failure)?;
            Ok(if result == query.original {
                Outcome::Unchanged
            } else {
                Outcome::Changed(result)
            })
        }
        other => Ok(other),
    }
}
pub fn execute(query: Query<'_>) -> Result<Outcome, String> {
    execute_detailed(query).map_err(|e| e.to_string())
}
pub fn worker_entry() -> Option<i32> {
    (std::env::args_os().nth(1).as_deref()
        == Some(std::ffi::OsStr::new("--fastra-4d-macro-worker")))
    .then(worker::entry)
}
