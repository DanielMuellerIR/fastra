#![cfg(unix)]

use fastra_git::*;
use std::{
    ffi::{OsStr, OsString},
    fs,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

fn git(directory: &Path, args: &[&OsStr]) -> Vec<u8> {
    let output = Command::new("/usr/bin/git")
        .current_dir(directory)
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgSign=false",
            "-c",
            "core.fsmonitor=false",
        ])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{:?}: {:?}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}
fn cli(directory: &Path, args: &[&str]) -> Vec<u8> {
    git(directory, &args.iter().map(OsStr::new).collect::<Vec<_>>())
}
fn fixture() -> TempDir {
    let directory = tempfile::tempdir().unwrap();
    cli(directory.path(), &["init", "-q", "-b", "main"]);
    fs::write(directory.path().join("tracked"), "original\n").unwrap();
    cli(directory.path(), &["add", "--", "tracked"]);
    cli(directory.path(), &["commit", "-q", "-m", "initial"]);
    directory
}
fn adapter() -> Git {
    Git::new(PathBuf::from("/usr/bin/git")).unwrap()
}
fn discover(path: &Path) -> Repository {
    adapter()
        .discover(path, Policy::default(), &Cancellation::default())
        .unwrap()
}
#[test]
fn discovery_preserves_newline_and_non_utf8_roots() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent
        .path()
        .join(OsString::from_vec(b"repo\n\xff".to_vec()));
    fs::create_dir(&root).unwrap();
    cli(&root, &["init", "-q", "-b", "main"]);
    fs::create_dir(root.join("nested")).unwrap();
    let repository = discover(&root.join("nested"));
    assert_eq!(repository.root(), root);
    let status = repository
        .status(Policy::default(), &Cancellation::default())
        .unwrap()
        .value;
    assert_eq!(status.branch.as_deref(), Some(&b"main"[..]));
    assert_eq!(status.head_oid, None);
}
#[test]
fn porcelain_preserves_staged_unstaged_rename_and_raw_names() {
    let directory = fixture();
    cli(directory.path(), &["mv", "tracked", "renamed\nwith\ttab"]);
    fs::write(
        directory.path().join("renamed\nwith\ttab"),
        "original\nmodified\n",
    )
    .unwrap();
    let raw = OsString::from_vec(b"raw\xff\nfile".to_vec());
    fs::write(directory.path().join(&raw), "untracked").unwrap();
    fs::write(directory.path().join(":(glob)*"), "literal").unwrap();
    let repository = discover(directory.path());
    let status = repository
        .status(Policy::default(), &Cancellation::default())
        .unwrap()
        .value;
    let rename = status
        .changes
        .iter()
        .find(|change| change.path.bytes() == b"renamed\nwith\ttab")
        .unwrap();
    assert_eq!(rename.xy, *b"RM");
    assert!(
        matches!(&rename.kind, ChangeKind::RenameOrCopy { original, .. } if original.bytes() == b"tracked")
    );
    assert!(status.changes.iter().any(
        |change| change.path.bytes() == raw.as_bytes() && change.kind == ChangeKind::Untracked
    ));
    let staged = repository
        .diff(
            DiffTarget::Index,
            None,
            Policy::default(),
            &Cancellation::default(),
        )
        .unwrap();
    assert!(String::from_utf8_lossy(&staged.stdout).contains("rename to"));
    let path = RepoPath::new(b"renamed\nwith\ttab".to_vec()).unwrap();
    let unstaged = repository
        .diff(
            DiffTarget::WorkingTree,
            Some(&path),
            Policy::default(),
            &Cancellation::default(),
        )
        .unwrap();
    assert!(String::from_utf8_lossy(&unstaged.stdout).contains("+modified"));
}
#[test]
fn nested_repository_keeps_status_and_staging_of_other_files_available() {
    let directory = fixture();
    let nested = directory.path().join("nested repo");
    fs::create_dir(&nested).unwrap();
    cli(&nested, &["init", "-q", "-b", "main"]);
    fs::write(directory.path().join("tracked"), "modified\n").unwrap();

    let repository = discover(directory.path());
    let policy = Policy::default();
    let cancel = Cancellation::default();
    let status = repository.status(policy, &cancel).unwrap().value;
    assert_eq!(status.branch.as_deref(), Some(&b"main"[..]));
    assert!(status.changes.iter().any(|change| {
        change.kind == ChangeKind::UntrackedDirectory
            && change.path.bytes() == b"nested repo"
            && change.raw_record == b"? nested repo/"
    }));
    let nested_path = RepoPath::new(b"nested repo".to_vec()).unwrap();
    assert!(matches!(
        repository.prepare_index(IndexAction::Stage, &[nested_path], policy, &cancel),
        Err(Error::InvalidInput(
            "untracked directories are not stageable here"
        ))
    ));
    let tracked = RepoPath::new(b"tracked".to_vec()).unwrap();
    assert!(repository
        .prepare_index(IndexAction::Stage, &[tracked], policy, &cancel)
        .is_ok());
    let ignored = parse_status(b"! ignored/\0").unwrap();
    assert_eq!(ignored.changes[0].path.bytes(), b"ignored");
    assert_eq!(ignored.changes[0].kind, ChangeKind::Ignored);
    assert!(parse_status(b"? nested//repo/\0").is_err());
    assert!(RepoPath::new(b"nested repo/".to_vec()).is_err());
}

#[test]
fn raw_non_utf8_paths_are_actionable_as_exact_cli_arguments() {
    let directory = fixture();
    let raw = OsString::from_vec(b"bad\xfe.txt".to_vec());
    fs::write(directory.path().join(&raw), "first\n").unwrap();
    git(
        directory.path(),
        &[OsStr::new("add"), OsStr::new("--"), &raw],
    );
    cli(directory.path(), &["commit", "-q", "-m", "raw"]);
    fs::write(directory.path().join(&raw), "second\n").unwrap();
    let output = discover(directory.path())
        .diff(
            DiffTarget::WorkingTree,
            Some(&RepoPath::new(raw.as_bytes().to_vec()).unwrap()),
            Policy::default(),
            &Cancellation::default(),
        )
        .unwrap();
    assert!(String::from_utf8_lossy(&output.stdout).contains("+second"));
}
#[test]
fn branch_worktree_paths_and_log_are_not_split_at_newlines() {
    let directory = fixture();
    cli(directory.path(), &["branch", "topic"]);
    let parent = tempfile::tempdir().unwrap();
    let worktree = parent.path().join("work\ntree\tpath");
    git(
        directory.path(),
        &[
            OsStr::new("worktree"),
            OsStr::new("add"),
            OsStr::new("-q"),
            worktree.as_os_str(),
            OsStr::new("topic"),
        ],
    );
    let repository = discover(directory.path());
    let branches = repository
        .branches(Policy::default(), &Cancellation::default())
        .unwrap()
        .value;
    assert_eq!(branches.len(), 2);
    assert!(branches
        .iter()
        .any(|branch| branch.full_name == b"refs/heads/main" && branch.current));
    assert!(branches
        .iter()
        .any(|branch| branch.full_name == b"refs/heads/topic"
            && branch.worktree_path == worktree.as_os_str().as_bytes()));
    let log = repository
        .log(10, Policy::default(), &Cancellation::default())
        .unwrap();
    assert!(String::from_utf8_lossy(&log.stdout).contains("initial"));
    // Auch der verknüpfte Worktree muss sein eigenes Git-Verzeichnis entdecken.
    let linked = discover(&worktree);
    assert_ne!(linked.git_directory(), repository.git_directory());
}
#[test]
fn local_remote_ahead_behind_is_read_only() {
    let directory = fixture();
    let remote = tempfile::tempdir().unwrap();
    cli(remote.path(), &["init", "--bare", "-q"]);
    git(
        directory.path(),
        &[
            OsStr::new("remote"),
            OsStr::new("add"),
            OsStr::new("fixture"),
            remote.path().as_os_str(),
        ],
    );
    cli(directory.path(), &["push", "-q", "-u", "fixture", "main"]);
    fs::write(directory.path().join("tracked"), "new\n").unwrap();
    cli(directory.path(), &["commit", "-q", "-am", "second"]);
    let status = discover(directory.path())
        .status(Policy::default(), &Cancellation::default())
        .unwrap()
        .value;
    assert_eq!(status.upstream.as_deref(), Some(&b"fixture/main"[..]));
    assert_eq!((status.ahead, status.behind), (1, 0));
    let remote_head = cli(remote.path(), &["rev-parse", "refs/heads/main"]);
    assert_ne!(remote_head, cli(directory.path(), &["rev-parse", "HEAD"]));
}
#[test]
fn malformed_and_truncated_status_is_rejected() {
    for invalid in [
        b"? path".as_slice(),
        b"2 R. N... 100644 100644 100644 abc def R100 target\0",
        b"? ../outside\0",
        b"1 XX N... 0 0 0 a b path\0",
    ] {
        assert!(parse_status(invalid).is_err());
    }
    let conflict =
        parse_status(b"u UU N... 100644 100644 100644 100644 a b c conflicted\0").unwrap();
    assert_eq!(conflict.changes[0].kind, ChangeKind::Unmerged);
}
#[test]
fn missing_git_and_real_git_errors_remain_distinct() {
    let directory = tempfile::tempdir().unwrap();
    assert_eq!(
        Git::new(PathBuf::from("/not-a-real-git"))
            .unwrap()
            .discover(
                directory.path(),
                Policy::default(),
                &Cancellation::default()
            )
            .unwrap_err(),
        Error::Unavailable
    );
    match adapter().discover(
        directory.path(),
        Policy::default(),
        &Cancellation::default(),
    ) {
        Err(Error::NotRepository(output)) => {
            assert_eq!(output.exit_code, Some(128));
            assert!(!output.stderr.is_empty());
            assert!(!output.stderr_truncated);
        }
        other => panic!("{other:?}"),
    }
    cli(directory.path(), &["init", "-q", "--bare"]);
    match adapter().discover(
        directory.path(),
        Policy::default(),
        &Cancellation::default(),
    ) {
        Err(Error::GitFailed(output)) => {
            assert_eq!(output.exit_code, Some(128));
            assert!(!output.stderr.is_empty());
        }
        other => panic!("{other:?}"),
    }
}
#[test]
fn moved_or_replaced_repository_handles_are_stale() {
    let directory = fixture();
    let repository = discover(directory.path());
    fs::rename(
        directory.path().join(".git"),
        directory.path().join("previous-git"),
    )
    .unwrap();
    cli(directory.path(), &["init", "-q"]);
    assert_eq!(
        repository.status(Policy::default(), &Cancellation::default()),
        Err(Error::StaleRepository)
    );
}
#[test]
fn external_diff_is_never_launched() {
    let directory = fixture();
    cli(
        directory.path(),
        &["config", "diff.external", "/not-a-real-external-program"],
    );
    fs::write(directory.path().join("tracked"), "changed\n").unwrap();
    assert!(discover(directory.path())
        .diff(
            DiffTarget::WorkingTree,
            None,
            Policy::default(),
            &Cancellation::default()
        )
        .unwrap()
        .success());
}

#[test]
fn tree_status_and_check_ignored_resolve_folder_rollup_untracked_dirs_and_force_tracked() {
    let directory = fixture();
    let root = directory.path();
    fs::write(
        root.join(".gitignore"),
        "*.log\n!keep.log\nbuild/\nforced_dir/\n:colon.txt\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("src/ui")).unwrap();
    fs::create_dir_all(root.join("build/nested")).unwrap();
    fs::create_dir_all(root.join("forced_dir")).unwrap();
    fs::create_dir_all(root.join("newdir/sub")).unwrap();
    fs::write(root.join("src/ui/view.rs"), "v1\n").unwrap();
    fs::write(root.join("src/removed.rs"), "gone\n").unwrap();
    fs::write(root.join("forced_dir/kept.txt"), "kept\n").unwrap();
    cli(
        root,
        &["add", ".gitignore", "src/ui/view.rs", "src/removed.rs"],
    );
    cli(root, &["add", "-f", "forced_dir/kept.txt"]);
    cli(root, &["commit", "-q", "-m", "tree fixture"]);

    // Arbeitsbaum-Änderungen erzeugen.
    fs::write(root.join("src/ui/view.rs"), "v2\n").unwrap();
    fs::write(root.join("src/ui/extra.rs"), "new\n").unwrap();
    fs::remove_file(root.join("src/removed.rs")).unwrap();
    fs::write(root.join("debug.log"), "log\n").unwrap();
    fs::write(root.join("keep.log"), "keep\n").unwrap();
    fs::write(root.join(":colon.txt"), "colon\n").unwrap();
    fs::write(root.join("build/nested/out.o"), "bin\n").unwrap();
    fs::write(root.join("forced_dir/other.txt"), "other\n").unwrap();
    fs::write(root.join("newdir/sub/file.txt"), "untracked\n").unwrap();
    fs::write(root.join("newdir/sub/ignored.log"), "ignored\n").unwrap();

    let repository = discover(root);
    let policy = Policy::default();
    let cancel = Cancellation::default();
    let status = repository.tree_status(policy, &cancel).unwrap().value;
    let index = fastra_git::TreeGitIndex::from_status(&status);

    let candidates: Vec<Vec<u8>> = [
        b"tracked".as_slice(),
        b"src",
        b"src/ui",
        b"src/ui/view.rs",
        b"src/ui/extra.rs",
        b"debug.log",
        b"keep.log",
        b":colon.txt",
        b"build",
        b"build/nested",
        b"build/nested/out.o",
        b"forced_dir",
        b"forced_dir/kept.txt",
        b"forced_dir/other.txt",
        b"newdir",
        b"newdir/sub",
        b"newdir/sub/file.txt",
        b"newdir/sub/ignored.log",
    ]
    .into_iter()
    .map(|p| p.to_vec())
    .collect();
    let ignored = repository
        .check_ignored(&candidates, policy, &cancel)
        .unwrap();

    let style = |path: &[u8], dir: bool| index.row_style(path, dir, ignored.contains(path));

    use fastra_git::{TreeGitRowStyle::*, TreeGitState::*};
    assert_eq!(style(b"tracked", false), Normal);
    assert_eq!(style(b"src/ui/view.rs", false), State(Modified));
    assert_eq!(style(b"src/ui/extra.rs", false), State(Untracked));
    // Ordner-Rollup mit Vorrang: Modified > Untracked, Deleted > Modified.
    assert_eq!(style(b"src/ui", true), State(Modified));
    assert_eq!(style(b"src", true), State(Deleted));
    // Ignorierte Dateien und Ordner (inkl. Unterordner und führender Doppelpunkt).
    assert_eq!(style(b"debug.log", false), Ignored);
    assert_eq!(style(b":colon.txt", false), Ignored);
    assert_eq!(style(b"build", true), Ignored);
    assert_eq!(style(b"build/nested", true), Ignored);
    assert_eq!(style(b"build/nested/out.o", false), Ignored);
    // Negierte Datei `!keep.log` ist nicht ignoriert, sondern unversioniert.
    assert_eq!(style(b"keep.log", false), State(Untracked));
    // Explizit per `git add -f` getrackter Pfad bleibt normal; Nachbardatei bleibt ignoriert.
    assert_eq!(style(b"forced_dir", true), Normal);
    assert_eq!(style(b"forced_dir/kept.txt", false), Normal);
    assert_eq!(style(b"forced_dir/other.txt", false), Ignored);
    // Unversionierter Ordner vererbt Untracked, aber nicht an ignorierte Kinder.
    assert_eq!(style(b"newdir", true), State(Untracked));
    assert_eq!(style(b"newdir/sub", true), State(Untracked));
    assert_eq!(style(b"newdir/sub/file.txt", false), State(Untracked));
    assert_eq!(style(b"newdir/sub/ignored.log", false), Ignored);
    // `.git` gilt als gedämpfte Metadaten.
    assert_eq!(style(b".git", true), Ignored);
    assert_eq!(style(b".git/HEAD", false), Ignored);

    // Geändertes Submodul (direkter Eintrag ohne Slash) färbt auch die Ordnerzeile selbst.
    let submodule_status = parse_status(
        b"1 .M S.M. 160000 160000 160000 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb deps/submod\0",
    )
    .unwrap();
    let submodule_index = fastra_git::TreeGitIndex::from_status(&submodule_status);
    assert_eq!(
        submodule_index.row_style(b"deps/submod", true, false),
        State(Modified)
    );
    assert_eq!(
        submodule_index.row_style(b"deps", true, false),
        State(Modified)
    );

    // Ein Symlink-Kindpfad mit Exit 128 darf gültige Ignore-Treffer anderer Ordner nicht verwerfen.
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("x.log"), "x\n").unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join("linkdir")).unwrap();
    let mixed_ignored = repository
        .check_ignored(
            &[
                b"linkdir/x.log".to_vec(),
                b"debug.log".to_vec(),
                b"build/nested/out.o".to_vec(),
            ],
            policy,
            &cancel,
        )
        .unwrap();
    assert!(mixed_ignored.contains(b"debug.log".as_slice()));
    assert!(mixed_ignored.contains(b"build/nested/out.o".as_slice()));

    // Großer Stdin-Batch (> 64 KiB) mit Symlink-Kindpfad ganz vorn provoziert vorzeitiges
    // Pipe-Ende (Error::Capture + Exit 128); binäre Teilung muss gültige Treffer retten.
    let mut large_batch = vec![b"linkdir/x.log".to_vec()];
    for i in 0..2500 {
        large_batch.push(
            format!("virtual/subdir_{i:04}/long_padding_filename_for_pipe_buffer_{i:04}.txt")
                .into_bytes(),
        );
    }
    large_batch.push(b"debug.log".to_vec());
    large_batch.push(b"build/nested/out.o".to_vec());
    let large_ignored = repository
        .check_ignored(&large_batch, policy, &cancel)
        .unwrap();
    assert!(large_ignored.contains(b"debug.log".as_slice()));
    assert!(large_ignored.contains(b"build/nested/out.o".as_slice()));
}
