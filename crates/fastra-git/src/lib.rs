//! Dünner, synchroner Git-CLI-Adapter. Der Host ruft ihn auf einer Worker-Queue auf.
#![cfg(unix)]
mod commit;
mod commit_hook;
pub use commit::{CommitPreview, CommitReport};
pub use commit_hook::entry as commit_hook_entry;
mod push;
pub use push::{PushPreview, PushTarget};
mod pull;
pub use pull::{PullPreview, PullReport, PullState, PullStrategy};
mod switch;
pub use switch::{SwitchPreview, SwitchState, SwitchReport};
mod branches;
pub use branches::{BranchCreationPreview, LocalBranches};
mod fetch;
pub use fetch::{FetchPlan, FetchReport, FetchSelection, OperationLease, RemoteFetch};
mod history;
pub use history::{
    Commit, CommitChanges, HistoricalBlob, HistoricalChange, HistoricalPair, History,
    MAX_HISTORY_SEARCH_MATCHES,
};
mod mutation;
mod status;
mod tree_status;
pub use mutation::{
    ExternalIndexEdit, ExternalIndexUndo, IndexAction, IndexPreview, IndexProjection,
    MAX_EXTERNAL_INDEX_FILES,
};
pub use status::{parse_status, Change, ChangeKind, Status};
pub use tree_status::{is_git_metadata_path, TreeGitIndex, TreeGitRowStyle, TreeGitState};
use std::{
    collections::HashSet,
    ffi::OsString,
    fs,
    os::unix::{ffi::OsStringExt, fs::MetadataExt},
    path::{Path, PathBuf},
    time::Instant,
};

pub use fastra_process::{Cancellation, Output as GitOutput, Policy};
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Unavailable,
    Launch(String),
    InvalidPolicy,
    InvalidInput(&'static str),
    HistoricalBlobTooLarge { actual_bytes: usize, maximum_bytes: usize },
    ExternalIndexBlobTooLarge { path: RepoPath, actual_bytes: usize, maximum_bytes: usize },
    ExternalIndexProjection(String),
    StaleRepository,
    StalePreview,
    IndexLocked,
    IndexPublished(String),
    MalformedOutput(&'static str),
    Io(String),
    NotRepository(GitOutput),
    GitFailed(GitOutput),
    Cancelled(GitOutput),
    TimedOut(GitOutput),
    OutputLimit(GitOutput),
    Capture { message: String, output: GitOutput },
}
// Configwerte können Zugangsdaten außerhalb von URLs enthalten.
fn clear_config_stdout(mut error: Error) -> Error {
    match &mut error {
        Error::GitFailed(out) | Error::Cancelled(out) | Error::TimedOut(out)
        | Error::OutputLimit(out) | Error::Capture { output: out, .. } => out.stdout.clear(),
        _ => {}
    }
    error
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
impl From<fastra_process::Error> for Error {
    fn from(error: fastra_process::Error) -> Self {
        match error {
            fastra_process::Error::Unavailable => Self::Unavailable,
            fastra_process::Error::Launch(message) => Self::Launch(message),
            fastra_process::Error::InvalidPolicy => Self::InvalidPolicy,
            fastra_process::Error::Cancelled(output) => Self::Cancelled(output),
            fastra_process::Error::TimedOut(output) => Self::TimedOut(output),
            fastra_process::Error::OutputLimit(output) => Self::OutputLimit(output),
            fastra_process::Error::Capture { message, output } => Self::Capture { message, output },
        }
    }
}
/// Rohbytes bleiben Identität. Eine verlustbehaftete Anzeige ist Sache des Hosts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoPath(Vec<u8>);
impl RepoPath {
    pub fn new(bytes: Vec<u8>) -> Result<Self, Error> {
        if bytes.is_empty()
            || bytes.contains(&0)
            || bytes.starts_with(b"/")
            || bytes
                .split(|b| *b == b'/')
                .any(|part| part.is_empty() || part == b".." || part == b".")
        {
            return Err(Error::InvalidInput("invalid repository-relative path"));
        }
        Ok(Self(bytes))
    }
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
    fn argument(&self) -> OsString {
        OsString::from_vec(self.0.clone())
    }
}
/// Auch erfolgreich geparste Antworten behalten Warnungen und die Rohantwort.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadResult<T> {
    pub value: T,
    pub output: GitOutput,
}

/// Der Status bleibt bei einem Fehler der Ignore-Abfrage verfügbar.
pub type TreeStatusAndIgnored = (Status, Result<HashSet<Vec<u8>>, Error>);

#[derive(Debug, Clone)]
pub struct Git {
    executable: PathBuf,
    terminate_on_parent_loss: bool,
}
impl Git {
    /// Kein stiller Ersatz, wenn das konfigurierte CLI fehlt.
    pub fn new(executable: PathBuf) -> Result<Self, Error> {
        if !executable.is_absolute() {
            return Err(Error::InvalidInput("Git executable must be absolute"));
        }
        Ok(Self { executable, terminate_on_parent_loss: false })
    }
    pub fn discover(
        &self,
        directory: &Path,
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<Repository, Error> {
        let directory =
            fs::canonicalize(directory).map_err(|error| Error::Io(error.to_string()))?;
        // Git verwendet Exit 128 auch für andere Fehler. Nur die eindeutige
        // Diagnose dieser Abfrage kennzeichnet einen Ordner ohne Repository.
        let root = self
            .checked_env(
                &directory,
                &["rev-parse".into(), "--show-toplevel".into()],
                policy,
                cancellation,
                &[("LC_ALL".into(), "C".into())],
            )
            .map_err(|error| match error {
                Error::GitFailed(output) if not_repository(&output) => Error::NotRepository(output),
                other => other,
            })?;
        let root = output_path(&root.stdout)?;
        let git_dir = self.checked(
            &root,
            &["rev-parse".into(), "--absolute-git-dir".into()],
            policy,
            cancellation,
        )?;
        let git_dir = output_path(&git_dir.stdout)?;
        let root_identity = identity(&root)?;
        let git_identity = identity(&git_dir)?;
        Ok(Repository {
            git: self.clone(),
            root,
            git_dir,
            root_identity,
            git_identity,
        })
    }
    fn checked(
        &self,
        directory: &Path,
        arguments: &[OsString],
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<GitOutput, Error> {
        self.checked_env(directory, arguments, policy, cancellation, &[])
    }
    fn standard_command(
        arguments: &[OsString],
        extra: &[(OsString, OsString)],
    ) -> (Vec<OsString>, fastra_process::Environment) {
        let mut all: Vec<OsString> = [
            "--no-pager",
            "-c",
            "color.ui=false",
            "-c",
            "core.fsmonitor=false",
        ]
        .into_iter()
        .map(Into::into)
        .collect();
        all.extend_from_slice(arguments);
        let mut environment = fastra_process::Environment {
            remove_prefixes: vec!["GIT_".into()],
            set: [
                ("GIT_TERMINAL_PROMPT", "0"),
                ("GIT_NO_LAZY_FETCH", "1"),
                ("GIT_ALLOW_PROTOCOL", ""),
                ("GIT_ASKPASS", "/usr/bin/false"),
                ("SSH_ASKPASS", "/usr/bin/false"),
                ("SSH_ASKPASS_REQUIRE", "never"),
                ("GIT_LITERAL_PATHSPECS", "1"),
                ("GIT_OPTIONAL_LOCKS", "0"),
                ("GIT_EDITOR", "/usr/bin/false"),
                ("GIT_SEQUENCE_EDITOR", "/usr/bin/false"),
            ]
            .into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect(),
        };
        environment.set.extend_from_slice(extra);
        (all, environment)
    }
    fn checked_env(
        &self,
        directory: &Path,
        arguments: &[OsString],
        policy: Policy,
        cancellation: &Cancellation,
        extra: &[(OsString, OsString)],
    ) -> Result<GitOutput, Error> {
        let (all, environment) = Self::standard_command(arguments, extra);
        let result = if self.terminate_on_parent_loss {
            fastra_process::run_with_stderr(&self.executable,directory,&all,policy,cancellation,&environment,fastra_process::ParentLoss::Terminate,&mut |_|{})?
        } else {
            fastra_process::run(&self.executable,directory,&all,policy,cancellation,&environment)?
        };
        if result.success() {
            Ok(result)
        } else {
            Err(Error::GitFailed(result))
        }
    }
    fn run_with_input(
        &self,
        directory: &Path,
        arguments: &[OsString],
        input: &[u8],
        policy: Policy,
        cancellation: &Cancellation,
        extra: &[(OsString, OsString)],
    ) -> Result<GitOutput, Error> {
        let (all, environment) = Self::standard_command(arguments, extra);
        Ok(fastra_process::run_with_input(
            &self.executable,
            directory,
            &all,
            input,
            policy,
            cancellation,
            &environment,
        )?)
    }
}
fn is_check_ignore_path_error(output: &GitOutput) -> bool {
    if output.exit_code != Some(128) {
        return false;
    }
    let stderr = &output.stderr;
    stderr.windows(b"beyond a symbolic link".len()).any(|w| w == b"beyond a symbolic link")
        || stderr.windows(b"outside repository".len()).any(|w| w == b"outside repository")
        || stderr.windows(b"is in submodule".len()).any(|w| w == b"is in submodule")
        || stderr.windows(b"Invalid path".len()).any(|w| w == b"Invalid path")
        || stderr.windows(b"invalid path".len()).any(|w| w == b"invalid path")
}

fn is_splittable_check_ignore_error(error: &Error) -> bool {
    match error {
        Error::GitFailed(output) => is_check_ignore_path_error(output),
        Error::Capture { message, output } => {
            (message.starts_with("child stdin:")
                || message == "child exited before complete stdin")
                && is_check_ignore_path_error(output)
        }
        _ => false,
    }
}

fn not_repository(output: &GitOutput) -> bool {
    let diagnostic = &output.stderr;
    let outside = b"fatal: not a git repository (or any of the parent directories): .git\n";
    let boundary_start = b"fatal: not a git repository (or any parent up to mount point ";
    let boundary_end = b")\nStopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).\n";
    output.exit_code == Some(128)
        && output.stdout.is_empty()
        && !output.stderr_truncated
        && (diagnostic == outside
            || (diagnostic.starts_with(boundary_start) && diagnostic.ends_with(boundary_end)))
}
fn output_path(bytes: &[u8]) -> Result<PathBuf, Error> {
    let path = bytes
        .strip_suffix(b"\n")
        .ok_or(Error::MalformedOutput("unterminated Git path"))?;
    if path.is_empty() || path.contains(&0) {
        return Err(Error::MalformedOutput("invalid Git path"));
    }
    let path = PathBuf::from(OsString::from_vec(path.to_vec()));
    if !path.is_absolute() {
        return Err(Error::MalformedOutput("nonabsolute Git path"));
    }
    Ok(path)
}
fn identity(path: &Path) -> Result<(u64, u64), Error> {
    let metadata = fs::metadata(path).map_err(|error| Error::Io(error.to_string()))?;
    if !metadata.is_dir() {
        return Err(Error::StaleRepository);
    }
    Ok((metadata.dev(), metadata.ino()))
}
#[derive(Debug, Clone)]
pub struct Repository {
    git: Git,
    root: PathBuf,
    git_dir: PathBuf,
    root_identity: (u64, u64),
    git_identity: (u64, u64),
}
#[derive(Debug, Clone, Copy)]
pub enum DiffTarget {
    WorkingTree,
    Index,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branch {
    pub full_name: Vec<u8>,
    pub oid: Vec<u8>,
    pub current: bool,
    pub worktree_path: Vec<u8>,
}
impl Repository {
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn git_directory(&self) -> &Path {
        &self.git_dir
    }
    fn verify(&self, policy: Policy, cancellation: &Cancellation) -> Result<(), Error> {
        if identity(&self.root)? != self.root_identity
            || identity(&self.git_dir)? != self.git_identity
        {
            return Err(Error::StaleRepository);
        }
        let actual = self.git.checked(
            &self.root,
            &["rev-parse".into(), "--absolute-git-dir".into()],
            policy,
            cancellation,
        )?;
        if output_path(&actual.stdout)? != self.git_dir {
            return Err(Error::StaleRepository);
        }
        Ok(())
    }
    fn read(
        &self,
        arguments: &[OsString],
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<GitOutput, Error> {
        self.verify(policy, cancellation)?;
        self.git
            .checked(&self.root, arguments, policy, cancellation)
    }
    /// Schneller Status für die Projekt-Seitenleiste: zusammengefasste
    /// unversionierte Ordner (`--untracked-files=normal`) wie auf macOS.
    pub fn tree_status(
        &self,
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<ReadResult<Status>, Error> {
        let output = self.read(
            &[
                "--no-optional-locks".into(),
                "status".into(),
                "--porcelain=v2".into(),
                "--untracked-files=normal".into(),
                "-z".into(),
            ],
            policy,
            cancellation,
        )?;
        Ok(ReadResult {
            value: parse_status(&output.stdout)?,
            output,
        })
    }
    /// Kombiniert Status- und `.gitignore`-Abfrage für die Seitenleiste nach einer
    /// einzigen Repository-Verifikation, um redundante `rev-parse`-Subprozesse zu sparen.
    pub fn tree_status_and_ignored(
        &self,
        relative_paths: &[Vec<u8>],
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<TreeStatusAndIgnored, Error> {
        let status = self.tree_status(policy, cancellation)?.value;
        if relative_paths.is_empty() {
            return Ok((status, Ok(HashSet::new())));
        }
        if identity(&self.root)? != self.root_identity
            || identity(&self.git_dir)? != self.git_identity
        {
            return Err(Error::StaleRepository);
        }
        let ignored = self.check_ignored_verified(relative_paths, policy, cancellation);
        Ok((status, ignored))
    }
    /// Fragt Git per `check-ignore --stdin -z`, welche repo-relativen Pfade
    /// ignoriert sind. Ohne `--no-index`, damit `git add -f`-Dateien nicht
    /// fälschlich als ignoriert gemeldet werden.
    pub fn check_ignored(
        &self,
        relative_paths: &[Vec<u8>],
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<HashSet<Vec<u8>>, Error> {
        self.verify(policy, cancellation)?;
        self.check_ignored_verified(relative_paths, policy, cancellation)
    }
    fn check_ignored_verified(
        &self,
        relative_paths: &[Vec<u8>],
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<HashSet<Vec<u8>>, Error> {
        const MAX_SPLIT_RUNS: usize = 64;
        let mut ignored = HashSet::new();
        let arguments: [OsString; 5] = [
            "--no-optional-locks".into(),
            "--no-literal-pathspecs".into(),
            "check-ignore".into(),
            "--stdin".into(),
            "-z".into(),
        ];
        let extra_env: [(OsString, OsString); 1] = [("LC_ALL".into(), "C".into())];
        let deadline = Instant::now() + policy.timeout;
        let mut split_budget = MAX_SPLIT_RUNS;
        // Bei sehr großen Ordnern in Stücke unterhalb von MAX_INPUT_BYTES teilen.
        let max_chunk_bytes = fastra_process::MAX_INPUT_BYTES / 2;
        let mut chunk = Vec::new();
        let run_batch = |paths: &[Vec<u8>], ignored: &mut HashSet<Vec<u8>>| -> Result<(), Error> {
            let input = tree_status::encode_check_ignore_input(paths);
            if input.is_empty() {
                return Ok(());
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(Error::TimedOut(GitOutput::empty()));
            }
            let step_policy = Policy {
                timeout: remaining.min(policy.timeout),
                ..policy
            };
            let output = self.git.run_with_input(
                &self.root,
                &arguments,
                &input,
                step_policy,
                cancellation,
                &extra_env,
            )?;
            match output.exit_code {
                Some(0) => {
                    ignored.extend(tree_status::parse_check_ignore_output(&output.stdout));
                    Ok(())
                }
                Some(1) => Ok(()),
                _ => Err(Error::GitFailed(output)),
            }
        };
        let run_resilient = |batch: &[Vec<u8>],
                             ignored: &mut HashSet<Vec<u8>>,
                             split_budget: &mut usize|
         -> Result<(), Error> {
            if batch.is_empty() {
                return Ok(());
            }
            let mut stack: Vec<&[Vec<u8>]> = vec![batch];
            while let Some(slice) = stack.pop() {
                if cancellation.is_cancelled() {
                    return Err(Error::Cancelled(GitOutput::empty()));
                }
                match run_batch(slice, ignored) {
                    Ok(()) => {}
                    Err(error) if is_splittable_check_ignore_error(&error) => {
                        // Einzelnen ungültigen Symlink-/Submodul-Pfad überspringen;
                        // größere Batches per binärer Teilung im Budget eingrenzen,
                        // damit alle gültigen Nachbarpfade erhalten bleiben.
                        if slice.len() <= 1 {
                            continue;
                        }
                        if *split_budget == 0 {
                            return Err(error);
                        }
                        *split_budget -= 1;
                        let mid = slice.len() / 2;
                        stack.push(&slice[mid..]);
                        stack.push(&slice[..mid]);
                    }
                    Err(error) => return Err(error),
                }
            }
            Ok(())
        };
        let mut chunk_bytes = 0usize;
        for path in relative_paths {
            let needed = path.len().saturating_add(3);
            if !chunk.is_empty() && chunk_bytes.saturating_add(needed) > max_chunk_bytes {
                let batch = std::mem::take(&mut chunk);
                run_resilient(&batch, &mut ignored, &mut split_budget)?;
                chunk_bytes = 0;
            }
            chunk.push(path.clone());
            chunk_bytes = chunk_bytes.saturating_add(needed);
        }
        if !chunk.is_empty() {
            let batch = std::mem::take(&mut chunk);
            run_resilient(&batch, &mut ignored, &mut split_budget)?;
        }
        Ok(ignored)
    }
    pub fn status(
        &self,
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<ReadResult<Status>, Error> {
        let output = self.read(
            &[
                "--no-optional-locks".into(),
                "status".into(),
                "--porcelain=v2".into(),
                "--branch".into(),
                "--untracked-files=all".into(),
                "-z".into(),
            ],
            policy,
            cancellation,
        )?;
        Ok(ReadResult {
            value: parse_status(&output.stdout)?,
            output,
        })
    }
    pub fn diff(
        &self,
        target: DiffTarget,
        path: Option<&RepoPath>,
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<GitOutput, Error> {
        let mut arguments: Vec<OsString> = ["diff", "--no-ext-diff", "--no-textconv", "--no-color"]
            .into_iter()
            .map(Into::into)
            .collect();
        if matches!(target, DiffTarget::Index) {
            arguments.push("--cached".into());
        }
        arguments.push("--".into());
        if let Some(path) = path {
            arguments.push(path.argument());
        }
        self.read(&arguments, policy, cancellation)
    }
    /// Roher, begrenzter Verlauf wie im bestehenden Git-Text-Tab.
    pub fn log(
        &self,
        count: u32,
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<GitOutput, Error> {
        if count == 0 || count > 10_000 {
            return Err(Error::InvalidInput("invalid log count"));
        }
        self.read(
            &[
                "log".into(),
                "--graph".into(),
                "--oneline".into(),
                "--decorate".into(),
                "--all".into(),
                "--no-color".into(),
                format!("-{count}").into(),
                "--".into(),
            ],
            policy,
            cancellation,
        )
    }
    pub fn branches(
        &self,
        policy: Policy,
        cancellation: &Cancellation,
    ) -> Result<ReadResult<Vec<Branch>>, Error> {
        let output = self.read(
            &[
                "for-each-ref".into(),
                "--format=%(refname)%00%(objectname)%00%(HEAD)%00%(worktreepath)%00".into(),
                "--sort=refname".into(),
                "refs/heads".into(),
                "refs/remotes".into(),
            ],
            policy,
            cancellation,
        )?;
        Ok(ReadResult {
            value: parse_branches(&output.stdout)?,
            output,
        })
    }
}
pub(crate) fn check_oid(value: &[u8]) -> Result<(), Error> {
    if !matches!(value.len(), 40 | 64) || !value.iter().all(u8::is_ascii_hexdigit) {
        return Err(Error::MalformedOutput("invalid object ID"));
    }
    Ok(())
}
fn parse_branches(output: &[u8]) -> Result<Vec<Branch>, Error> {
    let mut remaining = output;
    let mut branches = Vec::new();
    while !remaining.is_empty() {
        let mut fields = Vec::new();
        for _ in 0..4 {
            let end = remaining
                .iter()
                .position(|b| *b == 0)
                .ok_or(Error::MalformedOutput("unterminated branch field"))?;
            fields.push(&remaining[..end]);
            remaining = &remaining[end + 1..];
        }
        if !remaining.starts_with(b"\n") {
            return Err(Error::MalformedOutput("missing branch terminator"));
        }
        remaining = &remaining[1..];
        if !(fields[0].starts_with(b"refs/heads/") || fields[0].starts_with(b"refs/remotes/"))
            || fields[0].contains(&b'\n')
        {
            return Err(Error::MalformedOutput("invalid branch ref"));
        }
        check_oid(fields[1])?;
        if fields[2] != b"*" && fields[2] != b" " {
            return Err(Error::MalformedOutput("invalid current branch marker"));
        }
        branches.push(Branch {
            full_name: fields[0].to_vec(),
            oid: fields[1].to_vec(),
            current: fields[2] == b"*",
            worktree_path: fields[3].to_vec(),
        });
    }
    Ok(branches)
}
