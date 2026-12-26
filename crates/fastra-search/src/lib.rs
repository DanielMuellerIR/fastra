//! Begrenzte Ordnersuche mit unveränderlicher Trefferbasis und expliziter Freigabe.
#![cfg(any(target_os = "linux", windows))]
use fastra_core::{
    encoding, Cancellation, Limits, PreparedSearch, Preview, SearchFlags, SearchMode, SearchRequest,
};
use fastra_io::{Change, FileBasis, Snapshot, Transaction, MAX_READ_BASIS_FILES};
use std::sync::Arc;
use std::{
    collections::HashSet,
    ffi::OsStr,
    fs::{self, File, Metadata},
    path::{Component, Path, PathBuf},
    time::{Duration, Instant},
};
#[cfg(unix)]
use std::{
    ffi::CString,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{ffi::OsStrExt, fs::MetadataExt},
    },
};
#[cfg(unix)]
type DirHandle = File;
#[cfg(windows)]
mod windows;
use unicode_normalization::UnicodeNormalization;
#[cfg(windows)]
use windows::{open_dir, writable, DirHandle, Stamp};

#[derive(Debug, Clone, Copy)]
pub enum Capacity {
    ExclusionRules,
    ExclusionBytes,
    Seconds,
    CheckedFiles,
    WorkflowFiles,
    WorkflowSourceBytes,
    WorkflowOutputBytes,
    WorkflowPreviewBytes,
    WorkflowReadBytes,
    Matches,
    Captures,
    Depth,
    Directories,
    Entries,
}

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Core(fastra_core::Error),
    File(fastra_io::Error),
    Stale,
    Limit {
        resource: Capacity,
        maximum: usize,
    },
    InvalidRoots,
    SavedFolder {
        path: PathBuf,
        status: fastra_workflow::search_locations::FolderStatus,
    },
    SavedFile(PathBuf),
    InvalidApproval,
    Incomplete,
    OutputLimit {
        path: PathBuf,
        maximum_bytes: usize,
    },
    PreviewBudget {
        checked_files: usize,
        maximum_bytes: usize,
    },
    Workflow {
        path: PathBuf,
        error: fastra_workflow::Error,
    },
    Encoding {
        path: PathBuf,
        error: encoding::EncodingError,
    },
    WorkflowInput {
        path: PathBuf,
        message: String,
    },
}
fn capacity(resource: Capacity, maximum: usize) -> Error {
    Error::Limit { resource, maximum }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<fastra_core::Error> for Error {
    fn from(e: fastra_core::Error) -> Self {
        Self::Core(e)
    }
}
impl From<fastra_io::Error> for Error {
    fn from(e: fastra_io::Error) -> Self {
        Self::File(e)
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
mod selection;
type Result<T> = std::result::Result<T, Error>;
const MAX_SEARCH_FILE_BYTES: usize = 8 * 1024 * 1024;
const MAX_SEARCH_OUTPUT_BYTES: usize = 8 * 1024 * 1024;
const MAX_WORKFLOW_FILE_BYTES: usize = 4 * 1024 * 1024;
const MAX_PREVIEW_BYTES: usize = 128 * 1024 * 1024;

#[derive(Clone)]
pub struct Request {
    pub roots: Vec<PathBuf>,
    pub search: SearchRequest,
    pub flags: SearchFlags,
    pub exclusions: Vec<String>,
    pub include_hidden: bool,
    pub known_text_only: bool,
}
/// Ein expliziter Dateisatz oder eine Ordnerwurzel; dieselben gebundenen Reader wie die Suche.
/// Fehler einer ausgewählten Eingabe verweigern den vollständigen Workflowplan.
#[derive(Clone)]
pub struct WorkflowRequest {
    pub roots: Vec<PathBuf>,
    pub files: Vec<PathBuf>,
    pub exclusions: Vec<String>,
    pub known_text_only: bool,
    pub definition: fastra_workflow::Workflow,
    pub locale: Option<fastra_core::text_operations::TitlecaseLocale>,
}
#[derive(Clone, Debug)]
struct WorkflowContext {
    definition: fastra_workflow::Workflow,
    locale: Option<fastra_core::text_operations::TitlecaseLocale>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    LinkOrSpecial,
    Binary,
    Undecodable,
    Unreadable,
    TooLarge,
    SnapshotLimit,
    LongLine,
    NonUnicodePath,
    UnsupportedFile,
}
impl SkipReason {
    pub fn blocks_approval(self) -> bool {
        !matches!(self, Self::Binary | Self::LinkOrSpecial)
    }
}
#[derive(Debug)]
pub struct Skipped {
    pub path: PathBuf,
    pub reason: SkipReason,
}
pub struct FilePreview {
    snapshot: Snapshot,
    preview: Arc<Preview>,
    workflow: Option<Arc<fastra_workflow::Preview>>,
}
impl std::fmt::Debug for FilePreview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FilePreview")
            .field("snapshot", &self.snapshot)
            .field("preview", &self.preview)
            .finish_non_exhaustive()
    }
}
impl FilePreview {
    pub fn snapshot_binding(&self) -> std::result::Result<[u8; 32], fastra_io::Error> {
        self.snapshot.binding_digest()
    }

    pub fn workflow_preview(&self) -> Option<&Arc<fastra_workflow::Preview>> {
        self.workflow.as_ref()
    }
    pub fn path(&self) -> PathBuf {
        self.snapshot.path()
    }
    pub fn file_identity(&self) -> fastra_io::FileIdentity {
        self.snapshot.file_identity()
    }
    pub fn preview(&self) -> &Preview {
        &self.preview
    }
    pub fn shared_preview(&self) -> Arc<Preview> {
        self.preview.clone()
    }
    pub fn after(&self, approved: &[usize], cancel: &Cancellation) -> Result<String> {
        self.preview
            .apply(
                self.preview.source(),
                0,
                self.preview.generation(),
                approved,
                cancel,
            )
            .map_err(|error| match error {
                fastra_core::Error::Limit => self.output_limit(),
                error => error.into(),
            })
    }

    fn output_limit(&self) -> Error {
        Error::OutputLimit {
            path: self.path(),
            maximum_bytes: self.preview.maximum_output_bytes(),
        }
    }
}
#[derive(Debug)]
struct Directory {
    path: PathBuf,
    stamp: Stamp,
}
#[cfg(unix)]
#[derive(Debug, PartialEq, Eq)]
struct Stamp {
    device: u64,
    inode: u64,
    mtime: i64,
    mtime_ns: i64,
    ctime: i64,
    ctime_ns: i64,
}
#[cfg(unix)]
fn stamp(m: &Metadata) -> Stamp {
    Stamp {
        device: m.dev(),
        inode: m.ino(),
        mtime: m.mtime(),
        mtime_ns: m.mtime_nsec(),
        ctime: m.ctime(),
        ctime_ns: m.ctime_nsec(),
    }
}
#[cfg(unix)]
fn owned(fd: i32) -> Result<File> {
    if fd < 0 {
        Err(std::io::Error::last_os_error().into())
    } else {
        Ok(unsafe { File::from_raw_fd(fd) })
    }
}
#[cfg(unix)]
fn open_child(parent: &File, name: &OsStr) -> Result<File> {
    fastra_io::check_runtime_path(
        &PathBuf::from(format!("/proc/self/fd/{}", parent.as_raw_fd())).join(name),
    )?;
    let name = CString::new(name.as_bytes()).map_err(|_| Error::InvalidRoots)?;
    let file = owned(unsafe {
        libc::openat(
            parent.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC | libc::O_DIRECTORY | libc::O_NOFOLLOW,
        )
    })?;
    fastra_io::check_runtime_file(&file)?;
    Ok(file)
}
#[cfg(unix)]
fn open_dir(path: &Path) -> Result<File> {
    fastra_io::check_runtime_path(path)?;
    if !path.is_absolute() {
        return Err(Error::InvalidRoots);
    }
    let mut file = owned(unsafe {
        libc::open(
            c"/".as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC | libc::O_DIRECTORY,
        )
    })?;
    for part in path.components() {
        match part {
            Component::RootDir => {}
            Component::Normal(name) => file = open_child(&file, name)?,
            _ => return Err(Error::InvalidRoots),
        }
    }
    Ok(file)
}
fn directory_stamp(file: &DirHandle) -> Result<Stamp> {
    #[cfg(unix)]
    {
        Ok(stamp(&file.metadata()?))
    }
    #[cfg(windows)]
    {
        windows::stamp(file)
    }
}
impl Directory {
    fn validate(&self) -> Result<()> {
        if directory_stamp(&open_dir(&self.path)?)? != self.stamp {
            return Err(Error::Stale);
        }
        Ok(())
    }
}
#[derive(Debug)]
pub struct FolderPreview {
    files: Vec<FilePreview>,
    read_basis: Vec<FileBasis>,
    directories: Vec<Directory>,
    saved_folders: Vec<fastra_workflow::search_locations::SavedFolder>,
    skipped: Vec<Skipped>,
    generation: u64,
    matches: usize,
    workflow: Option<WorkflowContext>,
}
impl FolderPreview {
    pub fn workflow_locale(&self) -> Option<&fastra_core::text_operations::TitlecaseLocale> {
        self.workflow.as_ref().and_then(|w| w.locale.as_ref())
    }
    pub fn files(&self) -> &[FilePreview] {
        &self.files
    }
    pub fn checked_file_count(&self) -> usize {
        self.files.len() + self.read_basis.len()
    }
    pub fn skipped(&self) -> &[Skipped] {
        &self.skipped
    }
    pub fn is_complete(&self) -> bool {
        !self
            .skipped
            .iter()
            .any(|skipped| skipped.reason.blocks_approval())
    }
    pub fn matches(&self) -> usize {
        self.matches
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn changed_paths(
        &self,
        generation: u64,
        approved: &[Vec<usize>],
        cancel: &Cancellation,
    ) -> Result<Vec<PathBuf>> {
        self.changed_paths_checked(generation, approved, cancel, |_| Ok(()))
    }

    pub fn changed_paths_checked<E: From<Error>>(
        &self,
        generation: u64,
        approved: &[Vec<usize>],
        cancel: &Cancellation,
        validate: impl FnMut(&str) -> std::result::Result<(), E>,
    ) -> std::result::Result<Vec<PathBuf>, E> {
        self.changed_files_checked(generation, approved, cancel, validate)
            .map(|files| files.into_iter().map(|(_, path)| path).collect())
    }

    pub fn changed_files_checked<E: From<Error>>(
        &self,
        generation: u64,
        approved: &[Vec<usize>],
        cancel: &Cancellation,
        mut validate: impl FnMut(&str) -> std::result::Result<(), E>,
    ) -> std::result::Result<Vec<(fastra_io::FileIdentity, PathBuf)>, E> {
        cancel.check().map_err(Error::from)?;
        if generation != self.generation {
            return Err(Error::Stale.into());
        }
        if !self.is_complete() {
            return Err(Error::Incomplete.into());
        }
        if approved.len() != self.files.len() {
            return Err(Error::InvalidApproval.into());
        }
        let mut paths = Vec::new();
        for (file, indices) in self.files.iter().zip(approved) {
            let after = file.after(indices, cancel)?;
            validate(&after)?;
            if after != file.preview.source() {
                paths.push((file.file_identity(), file.path()));
            }
        }
        Ok(paths)
    }
    pub fn apply(
        &self,
        generation: u64,
        approved: &[Vec<usize>],
        cancel: &Cancellation,
    ) -> Result<Option<Transaction>> {
        cancel.check()?;
        if generation != self.generation {
            return Err(Error::Stale);
        }
        if !self.is_complete() {
            return Err(Error::Incomplete);
        }
        if approved.len() != self.files.len() {
            return Err(Error::InvalidApproval);
        }
        for dir in &self.directories {
            cancel.check()?;
            dir.validate()?;
        }
        if let Some(context) = &self.workflow {
            for file in &self.files {
                file.workflow
                    .as_ref()
                    .ok_or(Error::Stale)?
                    .apply_with_locale(
                        file.preview.source(),
                        0,
                        generation,
                        &context.definition,
                        None,
                        context.locale.as_ref(),
                        cancel,
                    )
                    .map_err(|e| Error::Workflow {
                        path: file.path(),
                        error: e,
                    })?;
            }
        }
        let mut changes = Vec::with_capacity(self.files.len());
        // Auch abgewählte und wirkungslose Treffer bleiben im abschließenden Platten-Preflight.
        for (file, indices) in self.files.iter().zip(approved) {
            let change = Change::from_preview(
                file.snapshot.clone(),
                &file.preview,
                0,
                generation,
                indices,
                cancel,
            )
            .map_err(|error| match error {
                fastra_io::Error::Core(fastra_core::Error::Limit) => file.output_limit(),
                error => error.into(),
            })?;
            changes.push(change);
        }
        for folder in &self.saved_folders {
            cancel.check()?;
            check_saved_folder(folder)?;
        }
        Ok(Transaction::apply_with_read_basis(
            changes,
            &self.read_basis,
            cancel,
        )?)
    }
}
#[cfg(unix)]
fn writable(path: &Path) -> bool {
    CString::new(path.as_os_str().as_bytes()).is_ok_and(|path| unsafe {
        libc::faccessat(
            libc::AT_FDCWD,
            path.as_ptr(),
            libc::W_OK,
            libc::AT_EACCESS | libc::AT_SYMLINK_NOFOLLOW,
        ) == 0
    })
}
struct Rule {
    path: bool,
    search: PreparedSearch,
}
/// Gemeinsame projektbezogene Pfadfilter für Suche und lokale Analyse.
pub struct Exclusions(Vec<Rule>);
impl Exclusions {
    pub fn new(patterns: &[String], cancel: &Cancellation) -> Result<Self> {
        if patterns.len() > 256 {
            return Err(capacity(Capacity::ExclusionRules, 256));
        }
        let mut rules = Vec::new();
        for raw in patterns {
            let raw = raw.trim();
            if raw.is_empty() {
                continue;
            }
            if raw.len() > 4096 {
                return Err(capacity(Capacity::ExclusionBytes, 4096));
            }
            #[cfg(windows)]
            let normalized = raw.replace('\\', "/");
            #[cfg(windows)]
            let raw = normalized.as_str();
            let mut pattern: String = raw.nfc().collect();
            if pattern.starts_with('.') && pattern.len() > 1 && !pattern.contains(['/', '*', '?']) {
                pattern.insert(0, '*');
            }
            let mut regex = String::from("^");
            let mut chars = pattern.chars().peekable();
            while let Some(c) = chars.next() {
                match c {
                    '*' if chars.peek() == Some(&'*') => {
                        chars.next();
                        regex.push_str(".*");
                    }
                    '*' => regex.push_str("[^/]*"),
                    '?' => regex.push_str("[^/]"),
                    c => {
                        if ".+()[]{}^$|\\".contains(c) {
                            regex.push('\\');
                        }
                        regex.push(c);
                    }
                }
            }
            regex.push('$');
            let search = PreparedSearch::new(
                &SearchRequest {
                    pattern: regex,
                    replacement: String::new(),
                    mode: SearchMode::Regex,
                    case_sensitive: true,
                    range: None,
                },
                SearchFlags::default(),
                Limits::default(),
                cancel,
            )?;
            rules.push(Rule {
                path: pattern.contains('/'),
                search,
            });
        }
        Ok(Self(rules))
    }
    pub fn matches(&self, relative: &Path) -> Result<bool> {
        if self.0.is_empty() {
            return Ok(false);
        }
        let value = relative.to_str().ok_or(Error::InvalidRoots)?;
        #[cfg(windows)]
        let normalized = value.replace('\\', "/");
        #[cfg(windows)]
        let value = normalized.as_str();
        let value: String = value.nfc().collect();
        for rule in &self.0 {
            if rule.path {
                if !rule.search.preview(&value, 0, 0)?.matches().is_empty() {
                    return Ok(true);
                }
            } else {
                for component in value.split('/') {
                    if !rule.search.preview(component, 0, 0)?.matches().is_empty() {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }
}
struct Walker<'a> {
    request: &'a Request,
    selection: selection::Selection,
    search: Option<PreparedSearch>,
    workflow: Option<WorkflowContext>,
    retained: usize,
    source_bytes: usize,
    output_bytes: usize,
    exclude: Exclusions,
    cancel: &'a Cancellation,
    start: Instant,
    result: FolderPreview,
    #[cfg(unix)]
    seen: HashSet<PathBuf>,
    #[cfg(windows)]
    seen: std::collections::BTreeSet<windows::PathKey>,
    #[cfg(windows)]
    visited_directories: HashSet<windows::FileId>,
    entries: usize,
    bytes: usize,
    captures: usize,
}
impl Walker<'_> {
    fn check(&self) -> Result<()> {
        self.cancel.check()?;
        if self.start.elapsed() > Duration::from_secs(30) {
            return Err(capacity(Capacity::Seconds, 30));
        }
        Ok(())
    }
    fn skip(&mut self, path: PathBuf, reason: SkipReason) -> Result<()> {
        if self.workflow.is_some() {
            return Err(Error::WorkflowInput {
                path,
                message: format!("{reason:?}"),
            });
        }
        self.result.skipped.push(Skipped { path, reason });
        Ok(())
    }
    fn unreadable(&mut self, path: &Path, error: Error) -> Result<()> {
        // Synthetische Pfadverbote der Laufzeit bleiben Fehler.
        let is_system_error = match &error {
            Error::Io(error) | Error::File(fastra_io::Error::Io(error)) => {
                error.raw_os_error().is_some()
            }
            _ => false,
        };
        if self.workflow.is_some() || !is_system_error {
            return Err(error);
        }
        self.skip(path.to_owned(), SkipReason::Unreadable)
    }
    fn account_preview_bytes(&mut self, bytes: usize) -> Result<()> {
        self.bytes = self
            .bytes
            .checked_add(bytes)
            .filter(|retained| *retained <= MAX_PREVIEW_BYTES)
            .ok_or_else(|| Error::PreviewBudget {
                checked_files: self.result.checked_file_count(),
                maximum_bytes: MAX_PREVIEW_BYTES,
            })?;
        Ok(())
    }

    fn retain_file_basis(&mut self, snapshot: Snapshot) -> Result<()> {
        let basis = snapshot.into_file_basis();
        self.account_preview_bytes(basis.retained_bytes())?;
        if self.result.checked_file_count() >= MAX_READ_BASIS_FILES {
            return Err(capacity(Capacity::CheckedFiles, MAX_READ_BASIS_FILES));
        }
        self.result.read_basis.push(basis);
        Ok(())
    }
    fn file(&mut self, child: PathBuf, size: u64) -> Result<()> {
        self.check()?;
        #[cfg(unix)]
        fastra_io::check_runtime_path(&child)?;
        #[cfg(unix)]
        let unique = self.seen.insert(child.clone());
        #[cfg(windows)]
        let file = match windows::open_regular(&child) {
            Ok(file) => file,
            Err(error) => return self.unreadable(&child, error.into()),
        };
        #[cfg(windows)]
        let key = match windows::path_key(&child, &file) {
            Ok(key) => key,
            Err(error) => return self.unreadable(&child, error.into()),
        };
        #[cfg(windows)]
        let expected = key.id;
        #[cfg(windows)]
        let unique = self.seen.insert(key);
        if !unique {
            if self.workflow.is_some() {
                return Err(Error::WorkflowInput {
                    path: child,
                    message: "DuplicateInput".into(),
                });
            }
            return Ok(());
        }
        let file_limit = if self.workflow.is_some() {
            MAX_WORKFLOW_FILE_BYTES
        } else {
            MAX_SEARCH_FILE_BYTES
        };
        if size > file_limit as u64 {
            return self.skip(child, SkipReason::TooLarge);
        }
        let snapshot = match Snapshot::read_bounded(&child, file_limit, self.cancel) {
            Ok(s) => s,
            Err(fastra_io::Error::UnsupportedMetadata) => {
                return self.skip(child, SkipReason::UnsupportedFile);
            }
            Err(fastra_io::Error::Limit) if self.workflow.is_none() => {
                return self.skip(child, SkipReason::SnapshotLimit);
            }
            Err(error) => return self.unreadable(&child, error.into()),
        };
        #[cfg(windows)]
        if !expected.matches_snapshot(snapshot.file_identity()) {
            return Err(Error::Stale);
        }
        let decoded = match encoding::decode(snapshot.bytes(), None) {
            Ok(d) => d,
            Err(_) if self.workflow.is_some() => return self.skip(child, SkipReason::Binary),
            Err(encoding::EncodingError::Binary)
                if encoding::detect_bom(snapshot.bytes()).1.is_none() =>
            {
                self.skip(child, SkipReason::Binary)?;
                return self.retain_file_basis(snapshot);
            }
            Err(_) => return self.skip(child, SkipReason::Undecodable),
        };
        if decoded.text().contains('\0') {
            return self.skip(
                child,
                if self.workflow.is_some() {
                    SkipReason::Binary
                } else {
                    SkipReason::Undecodable
                },
            );
        }
        if self.workflow.is_none() && decoded.text().len() > file_limit {
            return self.skip(child, SkipReason::TooLarge);
        }
        if decoded
            .text()
            .split(['\r', '\n'])
            .any(|line| line.len() > 64 * 1024)
        {
            self.skip(child, SkipReason::LongLine)?;
            return Ok(());
        }
        let (preview, workflow) = if let Some(context) = &self.workflow {
            if self.result.files.len() >= 32 {
                return Err(capacity(Capacity::WorkflowFiles, 32));
            }
            let flow = fastra_workflow::preview_with_locale(
                &context.definition,
                decoded.text(),
                None,
                0,
                self.result.generation,
                context.locale.as_ref(),
                self.cancel,
            )
            .map_err(|e| Error::Workflow {
                path: child.clone(),
                error: e,
            })?;
            let encoded = decoded.encode(flow.output()).map_err(|e| Error::Encoding {
                path: child.clone(),
                error: e,
            })?;
            if encoded != snapshot.bytes()
                && (!writable(&child) || !child.parent().is_some_and(writable))
            {
                return Err(Error::WorkflowInput {
                    path: child.clone(),
                    message: "NotWritable".into(),
                });
            }
            const WORKFLOW_TEXT_BYTES: usize = 16 * 1024 * 1024;
            const WORKFLOW_PREVIEW_BYTES: usize = 32 * 1024 * 1024;
            self.source_bytes = self
                .source_bytes
                .checked_add(snapshot.bytes().len().max(decoded.text().len()))
                .filter(|total| *total <= WORKFLOW_TEXT_BYTES)
                .ok_or_else(|| capacity(Capacity::WorkflowSourceBytes, WORKFLOW_TEXT_BYTES))?;
            self.output_bytes = self
                .output_bytes
                .checked_add(encoded.len().max(flow.output().len()))
                .filter(|total| *total <= WORKFLOW_TEXT_BYTES)
                .ok_or_else(|| capacity(Capacity::WorkflowOutputBytes, WORKFLOW_TEXT_BYTES))?;
            let mut seen = HashSet::new();
            for step in &flow.steps {
                for text in [&step.before, &step.after] {
                    self.cancel.check()?;
                    if text.contains('\0')
                        || text
                            .split(['\r', '\n', '\u{85}', '\u{2028}', '\u{2029}'])
                            .any(|line| line.len() > 64 * 1024)
                    {
                        return Err(Error::WorkflowInput {
                            path: child.clone(),
                            message: "NUL/long line".into(),
                        });
                    }
                    if seen.insert((text.as_ptr() as usize, text.len())) {
                        self.retained = self
                            .retained
                            .checked_add(text.len())
                            .filter(|total| *total <= WORKFLOW_PREVIEW_BYTES)
                            .ok_or_else(|| {
                                capacity(Capacity::WorkflowPreviewBytes, WORKFLOW_PREVIEW_BYTES)
                            })?;
                    }
                }
            }
            let batch = fastra_core::batch::BatchPreview::from_replacements(
                vec![fastra_core::batch::DocumentSnapshot {
                    id: "file".into(),
                    revision: 0,
                    text: decoded.text().into(),
                }],
                vec![flow.output().into()],
                self.result.generation,
                fastra_core::batch::BatchLimits {
                    max_documents: 1,
                    max_source_bytes: 4 * 1024 * 1024,
                    max_preview_bytes: 8 * 1024 * 1024,
                    max_plan_bytes: 4 * 1024 * 1024,
                    max_matches: 1,
                },
                self.cancel,
            )?;
            (batch.documents()[0].preview(), Some(Arc::new(flow)))
        } else {
            (
                Arc::new(self.search.as_ref().unwrap().preview(
                    decoded.text(),
                    0,
                    self.result.generation,
                )?),
                None,
            )
        };
        if self.workflow.is_none() && preview.matches().is_empty() {
            return self.retain_file_basis(snapshot);
        }
        self.account_preview_bytes(snapshot.retained_bytes() + decoded.text().len())?;
        self.result.matches += preview.matches().len();
        self.captures += preview
            .matches()
            .iter()
            .map(|m| m.captures.len())
            .sum::<usize>();
        if self.result.matches > 10_000 {
            return Err(capacity(Capacity::Matches, 10_000));
        }
        if self.captures > 1_000_000 {
            return Err(capacity(Capacity::Captures, 1_000_000));
        }
        let replacements = preview
            .matches()
            .iter()
            .map(|m| {
                m.replacement.len()
                    + m.captures.len() * std::mem::size_of::<Option<fastra_core::Utf16Range>>()
            })
            .sum::<usize>();
        self.account_preview_bytes(replacements)?;
        if self.result.checked_file_count() >= MAX_READ_BASIS_FILES {
            return Err(capacity(Capacity::CheckedFiles, MAX_READ_BASIS_FILES));
        }
        if self.workflow.is_some() && self.bytes > 32 * 1024 * 1024 {
            return Err(capacity(Capacity::WorkflowReadBytes, 32 * 1024 * 1024));
        }
        self.result.files.push(FilePreview {
            snapshot,
            preview,
            workflow,
        });

        Ok(())
    }
    fn walk(&mut self, root: &Path, path: &Path, handle: DirHandle, depth: usize) -> Result<()> {
        self.check()?;
        #[cfg(unix)]
        {
            fastra_io::check_runtime_path(path)?;
            fastra_io::check_runtime_file(&handle)?;
        }
        if depth > 128 {
            return Err(capacity(Capacity::Depth, 128));
        }
        if self.result.directories.len() >= 10_000 {
            return Err(capacity(Capacity::Directories, 10_000));
        }
        let before = directory_stamp(&handle)?;
        let mut children = Vec::new();
        #[cfg(windows)]
        if !self.visited_directories.insert(before.id) {
            return Ok(());
        }
        #[cfg(unix)]
        let listing = fs::read_dir(format!("/proc/self/fd/{}", handle.as_raw_fd()));
        #[cfg(windows)]
        let listing = fs::read_dir(path);
        let listing = match listing {
            Ok(listing) => listing,
            Err(error) => return self.unreadable(path, error.into()),
        };
        for child in listing {
            self.check()?;
            self.entries += 1;
            if self.entries > 100_000 {
                return Err(capacity(Capacity::Entries, 100_000));
            }
            match child {
                Ok(child) => children.push(child),
                Err(error) => {
                    self.unreadable(path, error.into())?;
                    break;
                }
            }
        }
        children.sort_by_key(|entry| entry.file_name());
        for entry in children {
            self.check()?;
            let name = entry.file_name();
            let child = path.join(&name);
            let relative = child.strip_prefix(root).map_err(|_| Error::InvalidRoots)?;
            #[cfg(unix)]
            let hidden = !self.request.include_hidden && name.as_bytes().starts_with(b".");
            #[cfg(windows)]
            let hidden = !self.request.include_hidden && windows::hidden(&entry);
            if self.workflow.is_none() && hidden {
                continue;
            }
            let kind = match entry.file_type() {
                Ok(kind) => kind,
                Err(error) => {
                    self.unreadable(&child, error.into())?;
                    continue;
                }
            };
            #[cfg(windows)]
            let reparse = match windows::reparse(&entry) {
                Ok(reparse) => reparse,
                Err(error) => {
                    self.unreadable(&child, error.into())?;
                    continue;
                }
            };
            #[cfg(windows)]
            if reparse {
                if self.selection.visit(root, relative, kind.is_dir())
                    && !hidden
                    && !self.exclude.matches(relative)?
                {
                    self.skip(child, SkipReason::LinkOrSpecial)?;
                }
                continue;
            }
            if !self.selection.visit(root, relative, kind.is_dir()) {
                continue;
            }
            #[cfg(unix)]
            fastra_io::check_runtime_path(&child)?;
            let excluded_type =
                kind.is_file() && self.request.known_text_only && !is_known_text(&child);
            if self.workflow.is_none() && excluded_type {
                continue;
            }
            if relative.to_str().is_none() && !self.exclude.0.is_empty() {
                let reason = if self.workflow.is_none() && !kind.is_dir() && !kind.is_file() {
                    SkipReason::LinkOrSpecial
                } else {
                    SkipReason::NonUnicodePath
                };
                self.skip(child, reason)?;
                continue;
            }
            if hidden || self.exclude.matches(relative)? {
                continue;
            }
            if kind.is_dir() {
                #[cfg(unix)]
                let opened = open_child(&handle, &name);
                #[cfg(windows)]
                let opened = open_dir(&child);
                match opened {
                    Ok(next) => self.walk(root, &child, next, depth + 1)?,
                    Err(error) => self.unreadable(&child, error)?,
                }
            } else if kind.is_file() {
                if excluded_type {
                    continue;
                }
                match entry.metadata() {
                    Ok(metadata) => self.file(child, metadata.len())?,
                    Err(error) => self.unreadable(&child, error.into())?,
                }
            } else {
                self.skip(child, SkipReason::LinkOrSpecial)?
            }
        }
        self.record_directory(path, &handle, before)?;
        Ok(())
    }

    fn record_directory(&mut self, path: &Path, handle: &DirHandle, before: Stamp) -> Result<()> {
        if directory_stamp(&handle)? != before {
            return Err(Error::Stale);
        }
        let directory = Directory {
            path: path.to_owned(),
            stamp: before,
        };
        directory.validate()?;
        self.result.directories.push(directory);
        Ok(())
    }
}
pub fn preview(request: &Request, generation: u64, cancel: &Cancellation) -> Result<FolderPreview> {
    preview_selected(request, None, generation, cancel)
}
/// Projekt-relative Datei-Sets begrenzen den Lauf vor dem Öffnen der Eingaben.
/// Eine explizit leere oder ungültige Auswahl wird niemals zur Gesamtsuche.
pub fn preview_selected(
    request: &Request,
    paths: Option<&[PathBuf]>,
    generation: u64,
    cancel: &Cancellation,
) -> Result<FolderPreview> {
    preview_folder_request(request, paths, &[], &[], generation, cancel)
}

pub fn preview_saved_folders(
    request: &Request,
    folders: &[fastra_workflow::search_locations::SavedFolder],
    generation: u64,
    cancel: &Cancellation,
) -> Result<FolderPreview> {
    if folders.is_empty()
        || !folders
            .iter()
            .map(|member| member.path())
            .eq(request.roots.iter().cloned())
    {
        return Err(Error::InvalidRoots);
    }
    preview_folder_request(request, None, folders, &[], generation, cancel)
}

pub fn preview_saved_files(
    request: &Request,
    files: &[PathBuf],
    generation: u64,
    cancel: &Cancellation,
) -> Result<FolderPreview> {
    if !request.roots.is_empty() || files.is_empty() || files.len() > 10_000 {
        return Err(Error::InvalidRoots);
    }
    preview_folder_request(request, None, &[], files, generation, cancel)
}

fn check_saved_folder(folder: &fastra_workflow::search_locations::SavedFolder) -> Result<()> {
    use fastra_workflow::search_locations::FolderStatus;
    let status = folder.status();
    if status != FolderStatus::Available {
        return Err(Error::SavedFolder {
            path: folder.path(),
            status,
        });
    }
    Ok(())
}

fn preview_folder_request(
    request: &Request,
    paths: Option<&[PathBuf]>,
    folders: &[fastra_workflow::search_locations::SavedFolder],
    files: &[PathBuf],
    generation: u64,
    cancel: &Cancellation,
) -> Result<FolderPreview> {
    let selection = selection::Selection::new(paths, request.roots.len())?;
    if (request.roots.is_empty() && files.is_empty())
        || request.roots.len() > 64
        || request.search.range.is_some()
    {
        return Err(Error::InvalidRoots);
    }
    let search = PreparedSearch::new(
        &request.search,
        request.flags,
        Limits {
            max_matches: 10_000,
            max_text_bytes: MAX_SEARCH_FILE_BYTES,
            max_output_bytes: MAX_SEARCH_OUTPUT_BYTES,
            ..Limits::default()
        },
        cancel,
    )?;
    preview_inner(
        request,
        generation,
        Some(search),
        None,
        PreviewInputs {
            files,
            selection,
            saved_folders: folders,
        },
        cancel,
    )
}
/// Rechnet alle Stufen und prüft die Rückkodierung, bevor ein freigabefähiger Plan entsteht.
/// Apply/Undo bleiben beim vorhandenen FolderPreview und der gemeinsamen IO-Transaktion.
pub fn preview_workflow(
    request: &WorkflowRequest,
    generation: u64,
    cancel: &Cancellation,
) -> Result<FolderPreview> {
    if request.roots.len() > 1
        || request.files.len() > 32
        || (request.roots.is_empty() && request.files.is_empty())
    {
        return Err(Error::InvalidRoots);
    }
    let source = Request {
        roots: request.roots.clone(),
        exclusions: request.exclusions.clone(),
        known_text_only: request.known_text_only,
        include_hidden: false,
        flags: SearchFlags::default(),
        search: SearchRequest {
            pattern: String::new(),
            replacement: String::new(),
            mode: SearchMode::Literal,
            case_sensitive: true,
            range: None,
        },
    };
    preview_inner(
        &source,
        generation,
        None,
        Some(WorkflowContext {
            definition: request.definition.clone(),
            locale: request.locale.clone(),
        }),
        PreviewInputs {
            files: &request.files,
            selection: selection::Selection::new(None, source.roots.len())?,
            saved_folders: &[],
        },
        cancel,
    )
}

struct PreviewInputs<'a> {
    files: &'a [PathBuf],
    selection: selection::Selection,
    saved_folders: &'a [fastra_workflow::search_locations::SavedFolder],
}

fn preview_inner(
    request: &Request,
    generation: u64,
    search: Option<PreparedSearch>,
    workflow: Option<WorkflowContext>,
    inputs: PreviewInputs<'_>,
    cancel: &Cancellation,
) -> Result<FolderPreview> {
    let PreviewInputs {
        files,
        selection,
        saved_folders,
    } = inputs;
    let mut walker = Walker {
        request,
        selection,
        search,
        workflow: workflow.clone(),
        retained: 0,
        source_bytes: 0,
        output_bytes: 0,
        exclude: Exclusions::new(&request.exclusions, cancel)?,
        cancel,
        start: Instant::now(),
        result: FolderPreview {
            files: vec![],
            read_basis: vec![],
            directories: vec![],
            saved_folders: saved_folders.to_vec(),
            skipped: vec![],
            generation,
            matches: 0,
            workflow,
        },
        seen: Default::default(),
        #[cfg(windows)]
        visited_directories: HashSet::new(),
        entries: 0,
        bytes: 0,
        captures: 0,
    };
    let mut roots = Vec::new();
    for folder in saved_folders {
        walker.check()?;
        check_saved_folder(folder)?;
    }
    for (index, root) in request.roots.iter().enumerate() {
        let saved = saved_folders.get(index);
        #[cfg(unix)]
        let normalized = {
            fastra_io::check_runtime_path(root)?;
            if saved.is_some() {
                Ok(root.clone())
            } else {
                fastra_io::canonicalize_local(root).map_err(Error::from)
            }
        };
        #[cfg(windows)]
        let normalized = windows::canonical_root(root);
        let root = match normalized {
            Ok(root) => root,
            Err(error) => {
                walker.unreadable(root, error)?;
                continue;
            }
        };
        if saved.is_some() || !roots.iter().any(|(path, _)| path == &root) {
            roots.push((root, saved));
        }
    }
    roots.sort_by(|(left, _), (right, _)| left.cmp(right));
    #[cfg(windows)]
    let mut visited_roots = HashSet::new();
    for (root, saved) in roots {
        #[cfg(windows)]
        walker.visited_directories.clear();
        match open_dir(&root) {
            Ok(directory) => {
                if let Some(folder) = saved {
                    if !folder.matches(&directory.metadata()?) {
                        return Err(Error::SavedFolder {
                            path: folder.path(),
                            status: fastra_workflow::search_locations::FolderStatus::Replaced,
                        });
                    }
                }
                #[cfg(windows)]
                if !visited_roots.insert(directory_stamp(&directory)?.id) {
                    continue;
                }
                walker.walk(&root, &root, directory, 0)?;
            }
            Err(error) => walker.unreadable(&root, error)?,
        }
    }
    for path in files {
        walker.check()?;
        #[cfg(unix)]
        fastra_io::check_runtime_path(path)?;
        #[cfg(windows)]
        let normalized = windows::absolute(path)?;
        #[cfg(windows)]
        let path = &normalized;
        if walker.workflow.is_none() && path.to_str().is_none() && !walker.exclude.0.is_empty() {
            walker.skip(path.clone(), SkipReason::NonUnicodePath)?;
            continue;
        }
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(_) if walker.workflow.is_none() => return Err(Error::SavedFile(path.clone())),
            Err(error) => return Err(error.into()),
        };
        #[cfg(unix)]
        let regular = metadata.is_file();
        #[cfg(windows)]
        let regular = windows::regular(&metadata);
        if !regular {
            if walker.workflow.is_none() {
                return Err(Error::SavedFile(path.clone()));
            }
            return Err(Error::WorkflowInput {
                path: path.clone(),
                message: "not a regular file".into(),
            });
        }
        let parent = path.parent().ok_or(Error::InvalidRoots)?;
        let handle = open_dir(parent).map_err(|error| {
            if walker.workflow.is_none() {
                Error::SavedFile(path.clone())
            } else {
                error
            }
        })?;
        if walker.workflow.is_none()
            && ((request.known_text_only && !is_known_text(path))
                || excluded_explicit_path(&walker.exclude, path)?)
        {
            continue;
        }
        let before = directory_stamp(&handle)?;
        walker.file(path.clone(), metadata.len())?;
        walker.record_directory(parent, &handle, before)?;
    }
    for directory in &walker.result.directories {
        walker.check()?;
        directory.validate()?;
    }
    for folder in saved_folders {
        walker.check()?;
        check_saved_folder(folder)?;
    }
    walker.check()?;
    Ok(walker.result)
}

fn excluded_explicit_path(exclude: &Exclusions, path: &Path) -> Result<bool> {
    #[cfg(unix)]
    {
        exclude.matches(path.strip_prefix("/").map_err(|_| Error::InvalidRoots)?)
    }
    #[cfg(windows)]
    {
        let relative: PathBuf = path
            .components()
            .filter_map(|part| match part {
                Component::Normal(name) => Some(name),
                _ => None,
            })
            .collect();
        exclude.matches(&relative)
    }
}
/// Dieselbe bewusste Textendungs-Auswahl wie im Mac-Ordnerfilter.
pub fn is_known_text(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(OsStr::to_str) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "txt"
            | "md"
            | "markdown"
            | "rst"
            | "log"
            | "swift"
            | "py"
            | "rb"
            | "js"
            | "ts"
            | "tsx"
            | "jsx"
            | "mjs"
            | "cjs"
            | "java"
            | "kt"
            | "kts"
            | "go"
            | "rs"
            | "c"
            | "cc"
            | "cpp"
            | "h"
            | "hpp"
            | "m"
            | "mm"
            | "cs"
            | "php"
            | "lua"
            | "pl"
            | "r"
            | "scala"
            | "sh"
            | "bash"
            | "zsh"
            | "fish"
            | "ps1"
            | "bat"
            | "cmd"
            | "html"
            | "htm"
            | "xhtml"
            | "xml"
            | "css"
            | "scss"
            | "sass"
            | "less"
            | "vue"
            | "svelte"
            | "json"
            | "jsonl"
            | "yaml"
            | "yml"
            | "toml"
            | "ini"
            | "conf"
            | "env"
            | "csv"
            | "tsv"
            | "tab"
            | "sql"
            | "graphql"
            | "gql"
            | "gitignore"
            | "gitattributes"
            | "dockerignore"
            | "editorconfig"
            | "tex"
            | "bib"
            | "rtf"
            | "adoc"
            | "asciidoc"
    )
}
