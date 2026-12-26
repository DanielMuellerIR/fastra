#![cfg(windows)]

use fastra_git::{
    Cancellation, DiffTarget, Error, FetchSelection, Git, IndexAction, Policy, RepoPath,
};
use std::{
    ffi::OsStr,
    fs,
    path::Path,
    time::{Duration, UNIX_EPOCH},
};

fn cli(executable: &Path, directory: &Path, arguments: &[&OsStr]) -> Vec<u8> {
    let output = fastra_process::run(
        executable,
        directory,
        &arguments
            .iter()
            .map(|arg| arg.to_os_string())
            .collect::<Vec<_>>(),
        Policy::default(),
        &Cancellation::default(),
        &fastra_process::Environment {
            remove_prefixes: vec!["GIT_".into()],
            set: vec![
                ("GIT_CONFIG_GLOBAL".into(), "NUL".into()),
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                ("GIT_TERMINAL_PROMPT".into(), "0".into()),
            ],
        },
    )
    .unwrap();
    assert!(
        output.success(),
        "{arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn git(executable: &Path, directory: &Path, arguments: &[&str]) -> Vec<u8> {
    cli(
        executable,
        directory,
        &arguments.iter().map(OsStr::new).collect::<Vec<_>>(),
    )
}

fn check_discovery(scratch: &Path) {
    // Relative PATH-Einträge und Installationswurzeln dürfen hier nie treffen.
    let relative = scratch.file_name().unwrap();
    let relative_bin = Path::new(relative).join("bin");
    fs::create_dir(&relative_bin).unwrap();
    fs::write(relative_bin.join("git.exe"), []).unwrap();
    let program_files = scratch.join("Programme ü");
    let fallback = program_files.join("Git/cmd/git.exe");
    fs::create_dir_all(fallback.parent().unwrap()).unwrap();
    fs::write(&fallback, []).unwrap();

    let variables = ["PATH", "ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"];
    let previous = variables.map(std::env::var_os);
    std::env::set_var("PATH", &relative_bin);
    std::env::set_var("ProgramFiles", relative);
    std::env::remove_var("ProgramFiles(x86)");
    std::env::remove_var("LOCALAPPDATA");
    let absent = Git::from_system();
    std::env::set_var("ProgramFiles", program_files);
    let present = Git::from_system();

    for (variable, value) in variables.into_iter().zip(previous) {
        if let Some(value) = value {
            std::env::set_var(variable, value);
        } else {
            std::env::remove_var(variable);
        }
    }
    assert!(matches!(absent, Err(Error::Unavailable)));
    assert_eq!(present.unwrap().executable(), fallback);
}

#[test]
fn windows_repository_index_and_commit_hook() {
    let scratch = tempfile::Builder::new()
        .prefix("windows-git-")
        .tempdir_in(".")
        .unwrap();
    let scratch_root = std::path::absolute(scratch.path()).unwrap();
    check_discovery(&scratch_root);
    let model = match Git::from_system() {
        Ok(git) => git,
        Err(Error::Unavailable) => {
            eprintln!("Windows-Git-Test übersprungen: git.exe fehlt");
            return;
        }
        Err(error) => panic!("Git-Suche fehlgeschlagen: {error}"),
    };
    let executable = model.executable();
    let fixture_home = scratch_root.join("home");
    let fixture_temp = scratch_root.join("temp");
    fs::create_dir(&fixture_home).unwrap();
    fs::create_dir(&fixture_temp).unwrap();
    // Auch die vom Adapter angelegten Vorschauen bleiben in der Fixture.
    // Diese Binärdatei enthält nur diesen Test.
    for variable in ["HOME", "XDG_CONFIG_HOME"] {
        std::env::set_var(variable, &fixture_home);
    }
    for variable in ["TMP", "TEMP"] {
        std::env::set_var(variable, &fixture_temp);
    }
    let root = scratch_root.join("Fastra ü 🧪");
    let hooks = root.join("Hooks ü");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&hooks).unwrap();

    let policy = Policy::default();
    let cancellation = Cancellation::default();
    assert!(matches!(
        Git::new(root.join("missing.exe")),
        Err(Error::Unavailable)
    ));
    git(executable, &root, &["init", "-q", "--initial-branch=main"]);
    for (key, value) in [
        ("user.name", "Fastra Ü"),
        ("user.email", "fastra@example.invalid"),
        ("core.hooksPath", "Hooks ü"),
        ("core.autocrlf", "false"),
        ("core.quotePath", "true"),
        ("core.checkStat", "minimal"),
        ("core.trustctime", "false"),
        ("commit.gpgSign", "false"),
    ] {
        git(executable, &root, &["config", "--local", key, value]);
    }
    let file = "Änderung 🧪.txt";
    let working = root.join(file);
    let mtime = UNIX_EPOCH + Duration::from_secs(1_750_000_000);
    let write_at_same_time = |bytes: &str| {
        fs::write(&working, bytes).unwrap();
        fs::File::options()
            .write(true)
            .open(&working)
            .unwrap()
            .set_modified(mtime)
            .unwrap();
    };
    write_at_same_time("alt\n");
    git(executable, &root, &["add", "--", file]);
    git(executable, &root, &["commit", "-qm", "Start"]);
    let repository = model.discover(&root, policy, &cancellation).unwrap();
    let path = RepoPath::new(file.as_bytes().to_vec()).unwrap();
    // Gleiche Größe und Stat-Daten. Der Originalindex muss den Inhalt
    // prüfen, während eine jüngere Kopie die Änderung übersehen würde.
    write_at_same_time("neu\n");
    fs::File::options()
        .write(true)
        .open(root.join(".git/index"))
        .unwrap()
        .set_modified(mtime)
        .unwrap();
    assert!(repository
        .status(policy, &cancellation)
        .unwrap()
        .value
        .changes
        .iter()
        .any(|change| change.path == path));
    let diff = repository
        .diff(DiffTarget::WorkingTree, Some(&path), policy, &cancellation)
        .unwrap();
    assert!(String::from_utf8(diff.stdout).unwrap().contains(file));
    for malformed in [
        b"sub\\..\\file".as_slice(),
        b"file:stream",
        b"dir./file",
        b"\xff",
    ] {
        assert!(RepoPath::new(malformed.to_vec()).is_err());
    }

    let attributes = root.join(".gitattributes");
    git(
        executable,
        &root,
        &[
            "config",
            "--local",
            "filter.demo.clean",
            "touch filter-ran",
        ],
    );
    fs::write(&attributes, "other.txt filter=demo\n").unwrap();
    repository.index_status(policy, &cancellation).unwrap();

    let index = repository.git_directory().join("index");
    let lock = repository.git_directory().join("index.lock");
    let original = fs::read(&index).unwrap();
    let prepare = || {
        repository
            .prepare_index(
                IndexAction::Stage,
                std::slice::from_ref(&path),
                policy,
                &cancellation,
            )
            .unwrap()
    };
    let unfiltered = prepare();
    fs::write(&attributes, "*.txt filter=demo\n").unwrap();
    let filter_error = Error::InvalidInput("external clean/process filters require the Git CLI");
    assert!(matches!(
        repository.prepare_index(IndexAction::Stage, std::slice::from_ref(&path), policy, &cancellation),
        Err(error) if error == filter_error
    ));
    assert_eq!(
        repository.apply_index(unfiltered, policy, &cancellation),
        Err(filter_error)
    );
    assert!(!root.join("filter-ran").exists());
    assert_eq!(fs::read(&index).unwrap(), original);
    fs::write(&attributes, "*.txt filter=demo\n*.txt -filter\n").unwrap();

    let preview = prepare();
    fs::write(&lock, "anderer Prozess").unwrap();
    assert_eq!(
        repository.apply_index(preview, policy, &cancellation),
        Err(Error::IndexLocked)
    );
    assert_eq!(fs::read(&lock).unwrap(), "anderer Prozess".as_bytes());
    assert_eq!(fs::read(&index).unwrap(), original);
    fs::remove_file(&lock).unwrap();

    let preview = prepare();
    fs::write(root.join(file), "erneut geändert\n").unwrap();
    assert_eq!(
        repository.apply_index(preview, policy, &cancellation),
        Err(Error::StalePreview)
    );
    assert!(!lock.exists());
    assert_eq!(fs::read(&index).unwrap(), original);
    repository
        .apply_index(prepare(), policy, &cancellation)
        .unwrap();
    assert!(!lock.exists());
    assert_eq!(
        git(executable, &root, &["show", &format!(":{file}")]),
        "erneut geändert\n".as_bytes()
    );

    let helper = scratch_root.join("Fastra Helfer ü 🧪.exe");
    fs::copy(env!("CARGO_BIN_EXE_fastra-git-commit-hook"), &helper).unwrap();
    fs::write(
        hooks.join("pre-commit"),
        b"#!/bin/sh\nprintf ok > pre-commit-ran\n",
    )
    .unwrap();
    fs::write(
        hooks.join("reference-transaction"),
        b"#!/bin/sh\nread old new ref || exit 1\nprintf '%s' \"$1\" > reference-transaction-ran\n",
    )
    .unwrap();
    let message = "Fastra testet UTF-8 🧪\n";
    let preview = repository
        .prepare_commit(message.as_bytes().to_vec(), helper, policy, &cancellation)
        .unwrap();
    let report = preview.execute(policy, &cancellation, &mut |_| {});
    assert!(report.result.is_ok(), "{report:?}");
    assert!(report.published.is_some());
    assert_eq!(fs::read(root.join("pre-commit-ran")).unwrap(), b"ok");
    assert_eq!(
        fs::read(root.join("reference-transaction-ran")).unwrap(),
        b"committed"
    );

    let linked = scratch_root.join("Arbeitsbaum ü");
    cli(
        executable,
        &root,
        &[
            OsStr::new("worktree"),
            OsStr::new("add"),
            OsStr::new("-qb"),
            OsStr::new("linked"),
            linked.as_os_str(),
        ],
    );
    let linked = model.discover(&linked, policy, &cancellation).unwrap();
    assert_eq!(
        linked.operation_identity().unwrap(),
        repository.operation_identity().unwrap()
    );
    let lease = repository.try_operation().unwrap();
    assert!(linked.try_operation().is_err());
    drop(lease);

    let remote = scratch_root.join("Lokales Remote ü");
    fs::create_dir(&remote).unwrap();
    git(executable, &remote, &["init", "--bare", "-q"]);
    let remote = remote.to_str().unwrap().replace('\\', "/");
    git(executable, &root, &["push", "-q", "--", &remote, "main"]);
    git(executable, &root, &["remote", "add", "lokal", &remote]);
    let plan = repository
        .prepare_fetch(
            FetchSelection::Remote(b"lokal".to_vec()),
            false,
            policy,
            &cancellation,
        )
        .unwrap();
    let report = plan.execute(policy, &cancellation, &mut |_, _| {}).unwrap();
    assert!(report.success(), "{report:?}");
}
