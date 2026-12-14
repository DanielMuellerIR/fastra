use super::*;
#[test]
fn original_arguments_variants_and_exceptions() {
    for variant in VARIANTS {
        let actual = arguments(
            Path::new("/engine/Project/E.4DProject"),
            Path::new("/output/in.4dm"),
            Path::new("/output/out.4dm"),
            variant,
            "Übersicht",
        )
        .unwrap();
        assert_eq!(
            actual,
            vec![
                "--project",
                "/engine/Project/E.4DProject",
                "--dataless",
                "--skip-onstartup",
                "--opening-mode",
                "interpreted",
                "--startup-method",
                "MacroRun",
                "--user-param",
                &format!("/output/in.4dm|/output/out.4dm|{variant}|Übersicht")
            ]
            .into_iter()
            .map(OsString::from)
            .collect::<Vec<_>>()
        );
    }
    for method in ["00_DM_Info", "Compiler_Test", "a|b", "bad\nname", ""] {
        assert!(validate(VARIANTS[0], method).is_err());
    }
    assert!(validate("future", "Method").is_err());
    assert!(arguments(
        Path::new("/p"),
        Path::new("/a|b"),
        Path::new("/o"),
        VARIANTS[0],
        "Method"
    )
    .is_err());
}
#[test]
fn original_status_is_authoritative_and_missing_empty_or_foreign_status_fails() {
    assert_eq!(
        interpret_detailed("OK\n", Some("new".into())).unwrap(),
        Outcome::Changed("new".into())
    );
    assert_eq!(
        interpret_detailed("UNVERAENDERT\n", None).unwrap(),
        Outcome::Unchanged
    );
    assert_eq!(
        interpret_detailed(" FEHLER details ", None).unwrap_err(),
        Failure::External("details".into())
    );
    assert_eq!(
        interpret_detailed("FEHLER runtime configuration invalid", None).unwrap_err(),
        Failure::External("runtime configuration invalid".into())
    );
    assert_eq!(
        interpret_detailed("FEHLER Anfang\0Ende", None).unwrap_err(),
        Failure::External("Anfang\0Ende".into())
    );
    assert_eq!(
        interpret_detailed("unexpected", None).unwrap_err(),
        Failure::UnrecognizedStatus("unexpected".into())
    );
    assert_eq!(
        process_failure(process::Error::TimedOut(process::Output::empty()), 60),
        Failure::TimedOut(60)
    );
    assert_eq!(
        process_failure(process::Error::TimedOut(process::Output::empty()), 65),
        Failure::TimedOut(65)
    );
    assert_eq!(
        worker_discovery_failure(process::Error::TimedOut(process::Output::empty())),
        Failure::Internal(Cause::DiscoveryTimeout)
    );
    let stdin_capture = process_failure(
        process::Error::Capture {
            message: "child stdin: broken pipe".into(),
            output: process::Output::empty(),
        },
        65,
    );
    assert_eq!(
        stdin_capture,
        Failure::ProcessCapture {
            cause: CaptureCause::Stdin,
            message: "broken pipe".into(),
            stderr: String::new(),
        }
    );
    assert!(stdin_capture.to_string().contains("child stdin: broken pipe"));
    assert!(!stdin_capture.to_string().contains("child stdin: child stdin:"));
    let host_capture = process_failure(
        process::Error::Capture {
            message: "private host channel: peer closed".into(),
            output: process::Output::empty(),
        },
        65,
    );
    assert!(host_capture
        .to_string()
        .contains("private host channel: peer closed"));
    assert_eq!(
        process_failure(
            process::Error::Launch("invalid private host descriptor".into()),
            65
        ),
        Failure::ProcessLaunch {
            cause: LaunchCause::PrivateChannel,
            message: "invalid private host descriptor".into()
        }
    );
    assert_eq!(
        core_failure(fastra_core::Error::Engine(7)),
        Failure::CoreEngine(7)
    );
    assert_eq!(
        core_failure(fastra_core::Error::Regex { code: 3, offset: 9 }),
        Failure::CoreRegex { code: 3, offset: 9 }
    );
    assert_eq!(
        runtime_read_failure(runtime::Error {
            kind: runtime::ErrorKind::Stale,
            detail: "Mounted runtime binding changed: tool4d".into(),
        }),
        Failure::RuntimeBindingChanged("tool4d".into())
    );
    let mut capture_out = process::Output::empty();
    capture_out.stderr = b"  indented\n  second line  ".to_vec();
    assert_eq!(
        process_failure(
            process::Error::Capture {
                message: "child exited before complete stdin".into(),
                output: capture_out,
            },
            65
        ),
        Failure::ProcessCapture {
            cause: CaptureCause::IncompleteInput,
            message: "child exited before complete stdin".into(),
            stderr: "  indented\n  second line  ".into(),
        }
    );
    let mut signaled_out = process::Output::empty();
    signaled_out.signal = Some(9);
    signaled_out.stderr = b"  killed mid-write".to_vec();
    assert_eq!(
        finish_worker_process(&signaled_out, || {
            panic!("must not read status or output files after signal termination")
        })
        .unwrap_err(),
        Failure::Signaled {
            signal: 9,
            stderr: "  killed mid-write".into(),
        }
    );
    let mut nonzero_out = process::Output::empty();
    nonzero_out.exit_code = Some(1);
    assert_eq!(
        finish_worker_process(&nonzero_out, || Ok((
            Some("OK".into()),
            Some("complete".into())
        )))
        .unwrap(),
        Outcome::Changed("complete".into())
    );
    let envelope = Envelope {
        version: 1,
        token: "1-1".into(),
        result: Err(Failure::MissingStatus {
            exit_code: Some(1),
            stderr: "tool4d stderr".into(),
        }),
    };
    let encoded = serde_json::to_vec(&envelope).unwrap();
    let decoded: Envelope = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(decoded.result, envelope.result);
    assert_eq!(
        finish_worker_process(&nonzero_out, || Ok((None, None))).unwrap_err(),
        Failure::MissingStatus {
            exit_code: Some(1),
            stderr: String::new()
        }
    );
    for status in ["", "unexpected", "FEHLER"] {
        assert!(interpret_detailed(status, None).is_err());
    }
    for output in [None, Some(String::new())] {
        assert!(interpret_detailed("OK", output).is_err());
    }
}
#[test]
fn worker_exit_overrides_a_valid_response_and_keeps_signal_without_stderr() {
    let mut output = process::Output::empty();
    let failure = Failure::Internal(Cause::CopyBudget);
    output.stdout = serde_json::to_vec(&Envelope {
        version: 1,
        token: "check".into(),
        result: Err(failure.clone()),
    })
    .unwrap();
    output.exit_code = Some(0);
    assert_eq!(sandbox::worker_response(&output, "check"), Err(failure));
    assert_eq!(
        sandbox::worker_response(&output, "other"),
        Err(Failure::Internal(Cause::ForeignResponse))
    );
    for (exit_code, signal) in [(None, Some(9)), (Some(128), None)] {
        output.exit_code = exit_code;
        output.signal = signal;
        assert_eq!(
            sandbox::worker_response(&output, "check"),
            Err(Failure::SandboxExit {
                exit_code,
                signal,
                stderr: String::new(),
            })
        );
    }
}

#[test]
fn bounded_result_rejects_symlink_fifo_invalid_utf8_and_oversize() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().unwrap();
    let p = root.path().join("out");
    fs::write(&p, b"\xef\xbb\xbfOK\n").unwrap();
    assert_eq!(
        bounded_file(&p, ResultFileKind::Status, 16)
            .unwrap()
            .as_deref(),
        Some("OK\n")
    );
    fs::write(&p, [255]).unwrap();
    assert!(bounded_file(&p, ResultFileKind::Status, 16).is_err());
    fs::write(&p, [0; 17]).unwrap();
    assert_eq!(
        bounded_file(&p, ResultFileKind::Status, 16),
        Err(Failure::ResultFileLimit {
            kind: ResultFileKind::Status,
            bytes: 16,
        })
    );
    fs::remove_file(&p).unwrap();
    symlink("/etc/passwd", &p).unwrap();
    assert!(bounded_file(&p, ResultFileKind::Status, 16384).is_err());
    fs::remove_file(&p).unwrap();
    let path = std::ffi::CString::new(p.as_os_str().as_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
    assert!(bounded_file(&p, ResultFileKind::Output, 16).is_err());
}

#[test]
fn engine_copy_depth_32_succeeds_and_33_returns_copy_depth_on_2mib_stack() {
    let (_dir, root) = fixture();
    let mut deep = root.clone();
    for i in 1..=32 {
        deep = deep.join(format!("d{i}"));
    }
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("leaf.txt"), b"ok").unwrap();
    let dest_ok = _dir.path().join("copy-ok");
    let root_ok = root.clone();
    let res_ok = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || private_project::copy(&root_ok, &dest_ok, &Cancellation::default()))
        .unwrap()
        .join()
        .unwrap();
    assert!(res_ok.is_ok(), "depth 32 should succeed: {res_ok:?}");

    let too_deep = deep.join("d33");
    fs::create_dir_all(&too_deep).unwrap();
    let dest_fail = _dir.path().join("copy-fail");
    let res_fail = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || private_project::copy(&root, &dest_fail, &Cancellation::default()))
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(res_fail, Err(Failure::Internal(Cause::CopyDepth)));
}
fn fixture() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("original");
    fs::create_dir_all(root.join("Project/Sources/Methods")).unwrap();
    fs::write(root.join("Project/Probe.4DProject"), "{}").unwrap();
    fs::write(
        root.join("Project/Sources/Methods/MacroRun.4dm"),
        "// synthetic",
    )
    .unwrap();
    (dir, root)
}
#[test]
fn engine_copy_preserves_original_watches_and_rejects_symlink_escape_and_large_files() {
    use std::os::unix::fs::symlink;
    let (dir, root) = fixture();
    fs::create_dir(root.join("userPreferences.original")).unwrap();
    let watches = root.join("userPreferences.original/debuggerWatches.json");
    fs::write(&watches, "original watches").unwrap();
    let copy = dir.path().join("copy");
    let project = private_project::copy(&root, &copy, &Cancellation::default()).unwrap();
    assert_eq!(project, Path::new("Project/Probe.4DProject"));
    assert!(!copy.join("userPreferences.original").exists());
    assert_eq!(fs::read_to_string(&watches).unwrap(), "original watches");
    fs::write(
        copy.join("Project/Sources/Methods/MacroRun.4dm"),
        "changed private copy",
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(root.join("Project/Sources/Methods/MacroRun.4dm")).unwrap(),
        "// synthetic"
    );
    symlink("/etc/passwd", root.join("outside")).unwrap();
    let symlink_err =
        private_project::copy(&root, &dir.path().join("escape"), &Cancellation::default())
            .unwrap_err();
    assert_eq!(symlink_err, Failure::Internal(Cause::UnsupportedFile));
    fs::remove_file(root.join("outside")).unwrap();
    let f = fs::File::create(root.join("large")).unwrap();
    f.set_len(32 * 1024 * 1024 + 1).unwrap();
    assert!(private_project::copy(
        &root,
        &dir.path().join("large-copy"),
        &Cancellation::default()
    )
    .is_err());
}
#[test]
fn fifo_serializes_and_cancelled_queued_owner_never_starts() {
    let first = Slot::acquire(&Cancellation::default()).unwrap();
    let cancelled = Cancellation::default();
    let child = cancelled.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let waiting = std::thread::spawn(move || {
        let result = Slot::acquire(&child);
        tx.send(result.is_ok()).unwrap();
    });
    std::thread::sleep(Duration::from_millis(30));
    assert!(rx.try_recv().is_err());
    cancelled.cancel();
    assert!(!rx.recv_timeout(Duration::from_secs(1)).unwrap());
    waiting.join().unwrap();
    drop(first);
    let _next = Slot::acquire(&Cancellation::default()).unwrap();
}
#[test]
fn stale_owner_is_rechecked_after_queue_before_any_files_or_runtime_are_opened() {
    let first = Slot::acquire(&Cancellation::default()).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let waiting = std::thread::spawn(move || {
        let result = execute(Query {
            runtime: Path::new("/never-open-runtime"),
            engine: Path::new("/never-open-engine"),
            original: "ALERT:C41(1)",
            variant: VARIANTS[0],
            method: "Method",
            cancel: &Cancellation::default(),
            process_cancel: &process::Cancellation::default(),
            should_start: &|| false,
        });
        tx.send(result.unwrap_err()).unwrap();
    });
    assert!(rx.recv_timeout(Duration::from_millis(30)).is_err());
    drop(first);
    assert!(rx
        .recv_timeout(Duration::from_secs(1))
        .unwrap()
        .contains("changed before MacroRun"));
    waiting.join().unwrap();
}
#[test]
fn invalid_worker_request_preserves_valid_token_for_authenticated_error_envelope() {
    let mut token = String::new();
    let err = worker::parse_request(br#"{"token":"tok-123","unexpected":true}"#, &mut token)
        .err()
        .unwrap();
    assert_eq!(token, "tok-123");
    assert_eq!(err, Failure::Internal(Cause::InvalidRequest));

    let mut unauthenticated = String::new();
    let err = worker::parse_request(b"not-json", &mut unauthenticated)
        .err()
        .unwrap();
    assert!(unauthenticated.is_empty());
    assert_eq!(err, Failure::Internal(Cause::InvalidRequest));

    let mut too_long = String::new();
    let payload = format!(r#"{{"token":"{}"}}"#, "x".repeat(129));
    let _ = worker::parse_request(payload.as_bytes(), &mut too_long);
    assert!(too_long.is_empty());
}
#[test]
fn runtime_layout_errors_keep_their_specific_cause() {
    for (detail, cause) in [
        ("Runtime parent missing", Cause::RuntimeParent),
        ("Runtime executable name", Cause::RuntimeExecutable),
        ("Runtime binding has wrong file type", Cause::RuntimeType),
    ] {
        let failure = runtime_read_failure(runtime::Error {
            kind: runtime::ErrorKind::Layout,
            detail: detail.into(),
        });
        assert_eq!(failure, Failure::Internal(cause));
    }
}

#[test]
#[ignore = "Requires explicitly provided external engine and a private destination"]
fn external_engine_private_copy_probe() {
    let source = PathBuf::from(std::env::var_os("FASTRA_MACRO_ENGINE_COPY_SOURCE").unwrap());
    let destination =
        PathBuf::from(std::env::var_os("FASTRA_MACRO_ENGINE_COPY_DESTINATION").unwrap());
    let relative = private_project::copy(&source, &destination, &Cancellation::default()).unwrap();
    fs::write(
        destination.parent().unwrap().join("project-relative.json"),
        serde_json::to_vec(&relative).unwrap(),
    )
    .unwrap();
}
