#![cfg(windows)]

use fastra_process::{
    host, run, run_with_input, run_with_stderr, Cancellation, Environment, Error, ParentLoss,
    Policy,
};
use std::{
    env,
    ffi::{OsStr, OsString},
    fs,
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::Threading::{OpenProcess, WaitForSingleObject, CREATE_NO_WINDOW, PROCESS_SYNCHRONIZE},
};

fn fixture() -> tempfile::TempDir {
    tempfile::tempdir_in(env::current_dir().unwrap()).unwrap()
}

fn powershell() -> PathBuf {
    PathBuf::from(env::var_os("SystemRoot").unwrap())
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe")
}

fn script(code: &str) -> Vec<OsString> {
    ["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", code]
        .into_iter()
        .map(OsString::from)
        .collect()
}

fn policy() -> Policy {
    Policy {
        timeout: Duration::from_secs(15),
        ..Policy::default()
    }
}

fn wait_for_pids(root: &Path) -> Vec<OwnedHandle> {
    let started = Instant::now();
    loop {
        if let Ok(pids) = fs::read_to_string(root.join("pids")) {
            let pids: Vec<u32> = pids
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            if pids.len() == 2 {
                return pids
                    .into_iter()
                    .map(|pid| {
                        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
                        assert!(!handle.is_null(), "process {pid} exited before the stop");
                        let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
                        assert_eq!(
                            unsafe { WaitForSingleObject(handle.as_raw_handle(), 0) },
                            WAIT_TIMEOUT
                        );
                        handle
                    })
                    .collect();
            }
        }
        assert!(
            started.elapsed() < Duration::from_secs(8),
            "missing process IDs"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

fn assert_dead(processes: Vec<OwnedHandle>) {
    for handle in processes {
        assert_eq!(
            unsafe { WaitForSingleObject(handle.as_raw_handle(), 3000) },
            WAIT_OBJECT_0
        );
    }
}

const TREE: &str = "
$ErrorActionPreference = 'Stop'
$child = Start-Process -FilePath (Join-Path $PSHOME 'powershell.exe') -NoNewWindow -PassThru -ArgumentList '-NoProfile -NonInteractive -Command Start-Sleep -Seconds 30'
[IO.File]::WriteAllText('pids', ([string]$PID + ' ' + $child.Id))
Start-Sleep -Seconds 30
";

#[test]
fn timeout_and_cancellation_kill_the_entire_job() {
    for cancel_case in [false, true] {
        let root = fixture();
        let directory = root.path().to_owned();
        let cancellation = Cancellation::default();
        let trigger = cancellation.clone();
        let worker = thread::spawn(move || {
            run(
                &powershell(),
                &directory,
                &script(TREE),
                Policy {
                    timeout: Duration::from_secs(10),
                    ..policy()
                },
                &cancellation,
                &Environment::default(),
            )
        });
        let processes = wait_for_pids(root.path());
        if cancel_case {
            trigger.cancel();
        }
        let result = worker.join().unwrap();
        if cancel_case {
            assert!(matches!(result, Err(Error::Cancelled(_))), "{result:?}");
        } else {
            assert!(matches!(result, Err(Error::TimedOut(_))), "{result:?}");
        }
        assert_dead(processes);
    }
}

#[test]
fn owner_driver() {
    let Some(directory) = env::var_os("FASTRA_WINDOWS_TEST_OWNER") else {
        return;
    };
    let result = run(
        &powershell(),
        Path::new(&directory),
        &script(TREE),
        Policy {
            timeout: Duration::from_secs(25),
            ..policy()
        },
        &Cancellation::default(),
        &Environment::default(),
    );
    panic!("owner unexpectedly returned: {result:?}");
}

#[test]
fn owner_loss_kills_the_job() {
    let root = fixture();
    let mut owner = Command::new(env::current_exe().unwrap())
        .args(["--exact", "owner_driver"])
        .env("FASTRA_WINDOWS_TEST_OWNER", root.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .unwrap();
    let processes = wait_for_pids(root.path());
    owner.kill().unwrap();
    owner.wait().unwrap();
    assert_dead(processes);
}

#[test]
fn parent_loss_job_closes_stdin_for_an_ordinary_reader() {
    let root = fixture();
    let output = run_with_stderr(
        &powershell(),
        root.path(),
        &script("if ([Console]::OpenStandardInput().ReadByte() -ne -1) { exit 1 }"),
        policy(),
        &Cancellation::default(),
        &Environment {
            remove_prefixes: vec!["PMT_CANCEL_ON_STDIN_EOF".into()],
            ..Environment::default()
        },
        ParentLoss::Terminate,
        &mut |_| {},
    )
    .unwrap();
    assert!(output.success());
}

#[test]
fn cancellation_delivers_eof_before_terminating_job() {
    let root = fixture();
    let cancel = Cancellation::default();
    let trigger = cancel.clone();
    let ready = root.path().join("ready");
    let result = run_with_stderr(
        &powershell(),
        root.path(),
        &script(
            "
[Console]::Error.Write('ready')
if ([Console]::OpenStandardInput().ReadByte() -ne -1) { exit 1 }
[IO.File]::WriteAllText('ready', 'EOF')
exit 23
",
        ),
        Policy {
            termination_grace: Duration::from_secs(2),
            ..policy()
        },
        &cancel,
        &Environment {
            set: vec![("PMT_CANCEL_ON_STDIN_EOF".into(), "1".into())],
            ..Environment::default()
        },
        ParentLoss::Terminate,
        &mut |bytes| {
            assert!(!ready.exists());
            if !bytes.is_empty() {
                trigger.cancel();
            }
        },
    );
    let Err(Error::Cancelled(output)) = result else {
        panic!("{result:?}")
    };
    assert_eq!(output.exit_code, Some(23));
    assert_eq!(fs::read_to_string(ready).unwrap(), "EOF");
}

#[test]
fn two_busy_pipes_keep_exact_budgets_and_stream_stderr() {
    let root = fixture();
    let mut seen = Vec::new();
    let result = run_with_stderr(
        &powershell(),
        root.path(),
        &script(
            "
$stdout = [Console]::OpenStandardOutput()
$stderr = [Console]::OpenStandardError()
$stderr.WriteByte(112)
while (-not [IO.File]::Exists('continue')) { Start-Sleep -Milliseconds 5 }
$bytes = New-Object byte[] 8192
while ($true) { $stderr.Write($bytes, 0, $bytes.Length); $stdout.Write($bytes, 0, $bytes.Length) }
",
        ),
        Policy {
            stdout_bytes: 4096,
            stderr_bytes: 512,
            ..policy()
        },
        &Cancellation::default(),
        &Environment::default(),
        ParentLoss::Unchanged,
        &mut |bytes| {
            if seen.is_empty() {
                assert_eq!(bytes, b"p");
                fs::write(root.path().join("continue"), "").unwrap();
            }
            seen.extend_from_slice(bytes);
        },
    );
    let Err(Error::OutputLimit(output)) = result else {
        panic!("{result:?}")
    };
    assert_eq!(seen, output.stderr);
    assert_eq!(output.stderr.len(), 512);
    assert!(output.stderr_truncated);
    assert!(output.stdout.len() <= 4096);
}

#[test]
fn binary_input_and_large_output_are_full_duplex() {
    let root = fixture();
    let input: Vec<u8> = (0..256)
        .cycle()
        .take(1024 * 1024)
        .map(|byte| byte as u8)
        .collect();
    let output = run_with_input(
        &powershell(),
        root.path(),
        &script(
            "
$bytes = New-Object byte[] 8192
$stderr = [Console]::OpenStandardError()
for ($i = 0; $i -lt 128; $i++) { $stderr.Write($bytes, 0, $bytes.Length) }
[Console]::OpenStandardInput().CopyTo([Console]::OpenStandardOutput())
",
        ),
        &input,
        policy(),
        &Cancellation::default(),
        &Environment::default(),
    )
    .unwrap();
    assert!(output.success());
    assert!(
        output.stdout == input,
        "binary stdin was changed or truncated"
    );
    assert_eq!(output.stderr.len(), 1024 * 1024);
}

#[test]
fn discovery_uses_exe_and_rejects_implicit_cwd_lookup() {
    let root = fixture();
    let exe = root.path().join("fastra-discovery-test.exe");
    fs::write(&exe, "").unwrap();
    assert_eq!(
        host::resolve_program(exe.with_extension("").as_os_str()).unwrap(),
        Some(exe)
    );
    assert!(!host::is_active().unwrap());
    assert_eq!(
        host::resolve_program(OsStr::new(r".\fastra-discovery-test")).unwrap(),
        None
    );

    let cmd = PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32");
    let environment = Environment {
        set: vec![(
            "Path".into(),
            env::join_paths([Path::new("."), cmd.as_path()]).unwrap(),
        )],
        ..Environment::default()
    };
    fs::write(root.path().join("cmd.exe"), "").unwrap();
    let output = run(
        Path::new("cmd"),
        root.path(),
        &["/D".into(), "/C".into(), "exit".into(), "23".into()],
        policy(),
        &Cancellation::default(),
        &environment,
    )
    .unwrap();
    assert_eq!(output.exit_code, Some(23));
}

#[test]
fn full_stdin_pipe_cannot_prevent_timeout() {
    let root = fixture();
    let result = run_with_input(
        &powershell(),
        root.path(),
        &script("[Console]::Error.Write('ready'); Start-Sleep -Seconds 30"),
        &vec![0; fastra_process::MAX_INPUT_BYTES],
        Policy {
            timeout: Duration::from_secs(5),
            ..policy()
        },
        &Cancellation::default(),
        &Environment::default(),
    );
    let Err(Error::TimedOut(output)) = result else {
        panic!("{result:?}")
    };
    assert_eq!(output.stderr, b"ready");
}

#[test]
fn stdout_budget_terminates_a_writer() {
    let root = fixture();
    let result = run(
        &powershell(),
        root.path(),
        &script(
            "
$stdout = [Console]::OpenStandardOutput()
$bytes = New-Object byte[] 8192
while ($true) { $stdout.Write($bytes, 0, $bytes.Length) }
",
        ),
        Policy {
            stdout_bytes: 4096,
            ..policy()
        },
        &Cancellation::default(),
        &Environment::default(),
    );
    let Err(Error::OutputLimit(output)) = result else {
        panic!("{result:?}")
    };
    assert_eq!(output.stdout.len(), 4096);
    assert!(output.stdout_truncated);
}
