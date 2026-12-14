//! Interne Tool4D-Protokolle und besessene Sandboxprozesse ohne GTK-Abhängigkeit.
pub mod macro_run;
pub mod read;
mod secure_path;
pub use secure_path::open_path;
use std::path::{Path, PathBuf};
enum WorkerLayoutError {
    Process(fastra_process::Error),
    System(String),
    Layout(macro_run::Cause),
}
impl std::fmt::Display for WorkerLayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Process(error) => write!(f, "{error}"),
            Self::System(message) => write!(f, "{message}"),
            Self::Layout(cause) => cause.fmt(f),
        }
    }
}
fn worker_layout() -> Result<(PathBuf, PathBuf), WorkerLayoutError> {
    let application = std::env::current_exe()
        .and_then(|path| path.canonicalize())
        .map_err(|e| WorkerLayoutError::System(e.to_string()))?;
    let app = if fastra_process::host::is_active().map_err(WorkerLayoutError::Process)? {
        let helper = application.with_file_name("fastra-4d-worker");
        fastra_process::host::resolve_program(helper.as_os_str())
            .map_err(WorkerLayoutError::Process)?
            .ok_or(WorkerLayoutError::Layout(macro_run::Cause::MissingWorker))?
    } else {
        application
    };
    let lib = app
        .parent()
        .and_then(Path::parent)
        .ok_or(WorkerLayoutError::Layout(
            macro_run::Cause::ApplicationLayout,
        ))?
        .join("lib");
    Ok((app, lib))
}
