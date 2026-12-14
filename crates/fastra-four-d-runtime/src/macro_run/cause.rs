//! Stabile Fehlerursachen für das interne Worker-Protokoll. Die englische
//! Textdarstellung bleibt für Aufrufer ohne lokalisierte Oberfläche erhalten.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    Cancelled,
    ChangedBeforeStart,
    UnsupportedVariant,
    InvalidMethod,
    ExcludedMethod,
    PathEncoding,
    PathDelimiter,
    ResultEncoding,
    ProjectEncoding,
    UserIdentity,
    UserEncoding,
    UserAccount,
    MissingResult,
    MissingErrorDetail,
    ResultChanged,
    SourceLimit,
    RetokenizeLimit,
    InvalidRange,
    CoreStale,
    InvalidApproval,
    DiscoveryTimeout,
    WorkerInputLimit,
    ProcessOutputLimit,
    WorkerResultLimit,
    RequestLimit,
    Limit,
    CopyDepth,
    CopyEntries,
    CopyBudget,
    UnsupportedFile,
    DirectoryChanged,
    FileGrew,
    FileChanged,
    InvalidProjectPath,
    EngineReplaced,
    ProjectNotFile,
    MissingIcu,
    MissingWorker,
    ApplicationLayout,
    ShellNotExecutable,
    InvalidRequest,
    WorkerFailed,
    InvalidResponse,
    ForeignResponse,
    NetworkNamespace,
    Loopback,
    Unavailable,
    InvalidPolicy,
    RuntimeParent,
    RuntimeExecutable,
    RuntimeType,
    ProjectCount,
    MissingMethod,
}

impl std::fmt::Display for Cause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Cancelled => "MacroRun was cancelled",
            Self::ChangedBeforeStart => "Document, selection, path, window or project changed before MacroRun start",
            Self::UnsupportedVariant => "Unsupported MacroRun variant",
            Self::InvalidMethod => "MacroRun method name must not contain |, NUL or a line break",
            Self::ExcludedMethod => "00_DM_Info and Compiler_* methods are excluded from completion macros",
            Self::PathEncoding => "MacroRun paths must be UTF-8",
            Self::PathDelimiter => "MacroRun input/output paths must not contain | or NUL",
            Self::ResultEncoding => "MacroRun result is not valid UTF-8",
            Self::ProjectEncoding => "UTF-8 engine project path required",
            Self::UserIdentity => "Reliable operating-system user identity unavailable",
            Self::UserEncoding => "Operating-system username is not UTF-8",
            Self::UserAccount => "Operating-system username cannot be represented in the private account file",
            Self::MissingResult => "Status OK, but result file is missing or empty",
            Self::MissingErrorDetail => "MacroRun reported an error without details",
            Self::ResultChanged => "Result changed during bounded read",
            Self::SourceLimit => "MacroRun source limit: 4 MiB",
            Self::RetokenizeLimit => "MacroRun retokenize source limit: 4 MiB",
            Self::InvalidRange => "InvalidRange",
            Self::CoreStale => "CoreStale",
            Self::InvalidApproval => "CoreInvalidApproval",
            Self::DiscoveryTimeout => "Worker discovery timed out",
            Self::WorkerInputLimit => "Macro worker input limit: 8 MiB",
            Self::ProcessOutputLimit => "MacroRun exceeded its process output limit and was stopped",
            Self::WorkerResultLimit => "Macro worker result limit",
            Self::RequestLimit => "Macro request limits",
            Self::Limit => "Limit",
            Self::CopyDepth => "Engine copy depth limit: 32",
            Self::CopyEntries => "Engine copy entry limit: 16384; no partial run",
            Self::CopyBudget => "Engine copy budget: 32 MiB per file, 256 MiB total; no partial run",
            Self::UnsupportedFile => "Engine copy accepts only regular files and real directories; symlinks and special files are unsupported",
            Self::DirectoryChanged => "Engine directory changed during copy",
            Self::FileGrew => "Engine file grew during copy; no partial run",
            Self::FileChanged => "Engine file changed during copy",
            Self::InvalidProjectPath => "Invalid engine project path",
            Self::EngineReplaced => "Mounted engine identity changed",
            Self::ProjectNotFile => "Regular engine project file required",
            Self::MissingIcu => "Packaged application sibling lib/ with ICU 78.3 required",
            Self::MissingWorker => "Packaged GTK-free 4D worker missing",
            Self::ApplicationLayout => "Application layout",
            Self::ShellNotExecutable => "System shell is not executable",
            Self::InvalidRequest => "Invalid macro worker request",
            Self::WorkerFailed => "Macro worker failed",
            Self::InvalidResponse => "Invalid MacroRun worker response",
            Self::ForeignResponse => "Foreign MacroRun worker response",
            Self::NetworkNamespace => "Macro worker network namespace is not isolated",
            Self::Loopback => "Only isolated loopback is allowed",
            Self::Unavailable => "Macro sandbox process unavailable",
            Self::InvalidPolicy => "Macro sandbox invalid process policy",
            Self::RuntimeParent => "Layout: Runtime parent missing",
            Self::RuntimeExecutable => "Layout: Runtime executable name",
            Self::RuntimeType => "Layout: Runtime binding has wrong file type",
            Self::ProjectCount => "Choose an engine root containing exactly one .4DProject file in Project/ or its root",
            Self::MissingMethod => "The chosen engine project requires Sources/Methods/MacroRun.4dm",
        })
    }
}

// fastra-process liefert für Start und Transport noch Text. Nur an dieser
// Grenze bekannte Meldungen einordnen, fremde Details unverändert erhalten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchCause {
    PrivateChannel,
    Discovery,
    Other,
}
impl LaunchCause {
    pub(super) fn classify(message: &str) -> Self {
        match message {
            "invalid private host descriptor"
            | "private host descriptor is not a stream socket"
            | "private host descriptor is not a Unix socket"
            | "cannot protect private host descriptor"
            | "cannot bound private host sender" => Self::PrivateChannel,
            "private host discovery failed" => Self::Discovery,
            _ => Self::Other,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureCause {
    IncompleteInput,
    InputStalled,
    PipesOpen,
    HostStalled,
    HostInterrupted,
    HostHandoff,
    HostTimeout,
    HostClosed,
    HostTruncated,
    HostLimit,
    HostProtocol,
    Stdin,
    Host,
    Other,
}
impl CaptureCause {
    pub(super) fn classify(message: &str) -> Self {
        match message {
            "child exited before complete stdin" => Self::IncompleteInput,
            "child stdin made no progress" => Self::InputStalled,
            "child kept output pipes open after Git exited" => Self::PipesOpen,
            "private host output transport stalled" => Self::HostStalled,
            "private host channel: host read stopped"
            | "private host channel: host write stopped" => Self::HostInterrupted,
            "private host channel: host descriptor handoff timed out" => Self::HostHandoff,
            "private host channel: host client response timed out" => Self::HostTimeout,
            "private host channel: host channel closed during write"
            | "private host channel: host channel closed during read" => Self::HostClosed,
            "private host channel: truncated host message" => Self::HostTruncated,
            "private host channel: host frame exceeds limit"
            | "private host channel: host response exceeds limit"
            | "private host channel: host policy exceeds limit" => Self::HostLimit,
            "private host channel: invalid host discovery response"
            | "private host channel: invalid host response"
            | "private host channel: invalid host error"
            | "private host channel: invalid host result"
            | "private host channel: invalid host field length"
            | "private host channel: trailing host fields"
            | "private host channel: host protocol version"
            | "private host channel: invalid request frame"
            | "private host channel: invalid private descriptor message"
            | "private host channel: length overflow"
            | "private host channel: NUL in host argument"
            | "private host channel: host cwd must be absolute"
            | "private host channel: host argument count"
            | "private host channel: host environment count"
            | "private host channel: invalid host environment delta" => Self::HostProtocol,
            _ if message.starts_with("child stdin: ") => Self::Stdin,
            _ if message.starts_with("private host channel: ") => Self::Host,
            _ => Self::Other,
        }
    }
}
