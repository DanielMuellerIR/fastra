use super::*;
#[derive(Deserialize)]
struct RequestToken {
    token: String,
}
pub(super) fn parse_request(bytes: &[u8], token: &mut String) -> Result<Request, Failure> {
    match serde_json::from_slice::<Request>(bytes) {
        Ok(request) => {
            *token = request.token.clone();
            Ok(request)
        }
        Err(_) => {
            if let Ok(partial) = serde_json::from_slice::<RequestToken>(bytes) {
                if !partial.token.is_empty() && partial.token.len() <= 128 {
                    *token = partial.token;
                }
            }
            Err(Failure::Internal(Cause::InvalidRequest))
        }
    }
}
pub(super) fn entry() -> i32 {
    let mut token = String::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<Outcome, Failure> {
            let mut bytes = Vec::new();
            std::io::stdin()
                .take((WORKER_INPUT_LIMIT + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(io)?;
            if bytes.len() > WORKER_INPUT_LIMIT {
                return Err(Failure::Internal(Cause::WorkerInputLimit));
            }
            #[cfg(unix)]
            let payload = bytes.as_slice();
            #[cfg(windows)]
            let payload = crate::windows::payload(&bytes).map_err(io)?;
            let request = parse_request(payload, &mut token)?;
            run(request)
        },
    ))
    .unwrap_or(Err(Failure::Internal(Cause::WorkerFailed)));
    let mut envelope = Envelope {
        version: 1,
        token,
        result,
    };
    let mut bytes = serde_json::to_vec(&envelope).unwrap_or_default();
    if bytes.len() > JSON_LIMIT {
        envelope.result = Err(Failure::Internal(Cause::WorkerResultLimit));
        bytes = serde_json::to_vec(&envelope).unwrap_or_default();
    }
    #[cfg(windows)]
    let bytes = crate::windows::frame(&bytes);
    let mut out = std::io::stdout().lock();
    i32::from(out.write_all(&bytes).and_then(|()| out.flush()).is_err())
}
#[cfg(target_os = "linux")]
fn run(request: Request) -> Result<Outcome, Failure> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    validate(&request.variant, &request.method)?;
    if request.code.len() > SOURCE_LIMIT || request.token.is_empty() || request.token.len() > 128 {
        return Err(Failure::Internal(Cause::RequestLimit));
    }
    let project = Path::new(&request.project);
    if project.is_absolute()
        || project
            .components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)))
        || project
            .extension()
            .is_none_or(|e| !e.eq_ignore_ascii_case("4dproject"))
    {
        return Err(Failure::Internal(Cause::InvalidProjectPath));
    }
    // Fremde Bibliotheken werden erst nach dem identischen Runtime-Proof wie im Leseadapter geladen.
    let _held = runtime::verify_runtime_mounts(Path::new("/runtime"), &request.runtime)
        .map_err(runtime_read_failure)?;
    if request.parent_net.len() > 128
        || fs::read_link("/proc/self/ns/net")
            .map_err(io)?
            .to_string_lossy()
            == request.parent_net
    {
        return Err(Failure::Internal(Cause::NetworkNamespace));
    }
    if fs::read_to_string("/proc/net/dev")
        .map_err(io)?
        .lines()
        .skip(2)
        .filter_map(|l| l.split_once(':'))
        .any(|(name, _)| name.trim() != "lo")
    {
        return Err(Failure::Internal(Cause::Loopback));
    }
    let meta = fs::symlink_metadata("/engine").map_err(io)?;
    if !meta.is_dir() || (meta.dev(), meta.ino()) != request.project_identity {
        return Err(Failure::Internal(Cause::EngineReplaced));
    }
    let project = Path::new("/engine").join(project);
    let _project = crate::open_path(&project, false).map_err(io)?;
    if !_project.metadata().map_err(io)?.is_file() {
        return Err(Failure::Internal(Cause::ProjectNotFile));
    }
    let input = Path::new("/output/input.4dm");
    let output = Path::new("/output/output.4dm");
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(input)
        .map_err(io)?
        .write_all(request.code.as_bytes())
        .map_err(io)?;
    let args = arguments(&project, input, output, &request.variant, &request.method)?;
    let result = process::run_in(
        process::Domain::Isolated,
        Path::new("/runtime/tool4d"),
        Path::new("/tmp"),
        &args,
        Policy {
            timeout: TIMEOUT,
            termination_grace: Duration::from_millis(100),
            stdout_bytes: 32 * 1024,
            stderr_bytes: 32 * 1024,
        },
        &process::Cancellation::default(),
        &Environment {
            remove_prefixes: vec!["LD_".into(), "GCONV_PATH".into()],
            set: vec![("LD_LIBRARY_PATH".into(), "/runtime/lib".into())],
        },
    );
    // Auch eine früh geschriebene OK-Datei macht einen abgebrochenen/ausufernden Lauf nicht vollständig.
    let process = result.map_err(|e| process_failure(e, TIMEOUT.as_secs()))?;
    finish_worker_process(&process, || {
        let status = bounded_file(
            Path::new("/output/output.4dm.status"),
            ResultFileKind::Status,
            STATUS_LIMIT,
        )?;
        let output = if status.as_deref().is_some_and(|s| s.trim() == "OK") {
            bounded_file(output, ResultFileKind::Output, OUTPUT_LIMIT)?
        } else {
            None
        };
        Ok((status, output))
    })
}

#[cfg(windows)]
fn run(request: Request) -> Result<Outcome, Failure> {
    validate(&request.variant, &request.method)?;
    if request.code.len() > SOURCE_LIMIT || request.token.is_empty() || request.token.len() > 128 {
        return Err(Failure::Internal(Cause::RequestLimit));
    }
    let project = Path::new(&request.project);
    if project
        .components()
        .any(|c| !matches!(c, std::path::Component::Normal(_)))
        || project
            .extension()
            .is_none_or(|e| !e.eq_ignore_ascii_case("4dproject"))
    {
        return Err(Failure::Internal(Cause::InvalidProjectPath));
    }
    let runtime = runtime::runtime(&request.runtime_path).map_err(runtime_read_failure)?;
    if runtime.proofs() != request.runtime {
        return Err(Failure::Internal(Cause::RuntimeExecutable));
    }
    let work = std::env::current_dir().map_err(io)?;
    let engine = work.join("engine");
    let (_parents, engine_dir) = crate::secure_path::open_chain(&engine, true).map_err(io)?;
    if crate::secure_path::fingerprint(&engine_dir)
        .map_err(io)?
        .identity
        != request.project_identity
    {
        return Err(Failure::Internal(Cause::EngineReplaced));
    }
    let project = engine.join(project);
    // Die Engine darf ihre private Projektkopie während der Ausführung aktualisieren.
    crate::secure_path::open_chain(&project, false).map_err(io)?;
    drop(engine_dir);
    drop(_parents);
    let files = tempfile::Builder::new()
        .prefix(".fastra-output-")
        .tempdir_in(&engine)
        .map_err(io)?;
    let input = files.path().join("input.4dm");
    let output = files.path().join("output.4dm");
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&input)
        .map_err(io)?
        .write_all(request.code.as_bytes())
        .map_err(io)?;
    let mut launch = vec![
        "--fastra-appcontainer-engine".into(),
        request.appcontainer.into(),
        runtime.executable.path.as_os_str().to_owned(),
    ];
    launch.extend(arguments(
        &project,
        &input,
        &output,
        &request.variant,
        &request.method,
    )?);
    let result = process::run_in(
        process::Domain::Isolated,
        &std::env::current_exe().map_err(io)?,
        &engine,
        &launch,
        Policy {
            timeout: TIMEOUT,
            termination_grace: Duration::from_millis(100),
            stdout_bytes: 32 * 1024,
            stderr_bytes: 32 * 1024,
        },
        &process::Cancellation::default(),
        &crate::windows::private_environment(&engine, &runtime.executable.path)
            .map_err(|error| process_failure(error, TIMEOUT.as_secs()))?,
    )
    .map_err(|error| process_failure(error, TIMEOUT.as_secs()))?;
    finish_worker_process(&result, || {
        let status = bounded_file(
            &files.path().join("output.4dm.status"),
            ResultFileKind::Status,
            STATUS_LIMIT,
        )?;
        let output = if status.as_deref().is_some_and(|s| s.trim() == "OK") {
            bounded_file(&output, ResultFileKind::Output, OUTPUT_LIMIT)?
        } else {
            None
        };
        Ok((status, output))
    })
}
