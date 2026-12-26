use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn execute(
    runtime: &runtime::Runtime,
    directory: &Path,
    project: &Path,
    code: &str,
    variant: &str,
    method: &str,
    token: &str,
    cancel: &Cancellation,
    process_cancel: &process::Cancellation,
    verify: &dyn Fn() -> Result<(), Failure>,
    profile: &crate::windows::AppContainer,
) -> Result<Outcome, Failure> {
    let runtime_source = runtime
        .executable
        .path
        .parent()
        .ok_or(Failure::Internal(Cause::RuntimeExecutable))?;
    fastra_io::check_runtime_path(&runtime.executable.path).map_err(io)?;
    let runtime_file = crate::secure_path::open_chain(&runtime.executable.path, false)
        .map_err(io)?
        .1;
    fastra_io::check_runtime_file(&runtime_file).map_err(io)?;
    let runtime_directory = directory.join("runtime");
    fs::create_dir(&runtime_directory).map_err(io)?;
    profile.allow_runtime(&runtime_directory).map_err(io)?;
    private_project::copy_runtime(runtime_source, &runtime_directory, cancel, process_cancel)?;
    let runtime_path = runtime_directory.join(
        runtime
            .executable
            .path
            .file_name()
            .ok_or(Failure::Internal(Cause::RuntimeExecutable))?,
    );
    let staged = runtime::runtime(&runtime_path).map_err(runtime_read_failure)?;
    let engine = directory.join("engine");
    let identity = {
        let (_parents, engine) = crate::secure_path::open_chain(&engine, true).map_err(io)?;
        crate::secure_path::fingerprint(&engine)
            .map_err(io)?
            .identity
    };
    let request = Request {
        runtime: staged.proofs(),
        runtime_path,
        appcontainer: profile.name().into(),
        project: project
            .to_str()
            .ok_or(Failure::Internal(Cause::ProjectEncoding))?
            .into(),
        project_identity: identity,
        code: code.into(),
        variant: variant.into(),
        method: method.into(),
        token: token.into(),
    };
    let bytes = crate::windows::frame(&serde_json::to_vec(&request).map_err(io)?);
    if bytes.len() > WORKER_INPUT_LIMIT {
        return Err(Failure::Internal(Cause::WorkerInputLimit));
    }
    verify()?;
    let timeout = TIMEOUT + Duration::from_secs(5);
    let output = crate::windows::run_worker(
        "--fastra-4d-macro-worker",
        directory,
        &staged.executable.path,
        &bytes,
        Policy {
            timeout,
            termination_grace: Duration::from_millis(100),
            stdout_bytes: JSON_LIMIT + 64,
            stderr_bytes: 32 * 1024,
        },
        process_cancel,
    )
    .map_err(|error| process_failure(error, timeout.as_secs()));
    // run_worker hat den Prozessjob beendet, bevor das Profil gelöscht wird.
    if let Err(cleanup) = profile.close() {
        return Err(match output {
            Ok(_) => io(cleanup),
            Err(error) => io(format!("{error}; {cleanup}")),
        });
    }
    let output = output?;
    check(cancel)?;
    if !output.success() {
        return Err(Failure::SandboxExit {
            exit_code: output.exit_code,
            signal: output.signal,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    let payload = crate::windows::payload(&output.stdout)
        .map_err(|_| Failure::Internal(Cause::InvalidResponse))?;
    let envelope: Envelope =
        serde_json::from_slice(payload).map_err(|_| Failure::Internal(Cause::InvalidResponse))?;
    if envelope.version != 1 || envelope.token != token {
        return Err(Failure::Internal(Cause::ForeignResponse));
    }
    envelope.result
}
