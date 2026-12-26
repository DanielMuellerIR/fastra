//! Begrenzter Projektbaum; Pfade bleiben rohe Unix-Pfade und werden nicht aus Labels rekonstruiert.
use super::{git_view as support, DocumentOwner, Ui};
use gtk::prelude::*;
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    ffi::OsStr,
    fs::{self, File, Metadata},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
#[cfg(unix)]
use std::{
    ffi::CString,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::fs::{MetadataExt, OpenOptionsExt},
    },
};
#[path = "recent_projects.rs"]
mod recent_projects;
const MAX_ENTRIES: usize = 4000;
const MAX_DEPTH: usize = 32;
const MAX_NAMES: usize = 1024 * 1024;
const MAX_DIRECT_ENTRIES: usize = 20_000;
const MAX_DIRECT_NAMES: usize = 4 * 1024 * 1024;
const DIRECTORY_PAGE_SIZE: usize = 250;
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    relative: PathBuf,
    depth: usize,
    directory: bool,
    openable: bool,
    identity: (u64, u64, u64, i64, i64),
}
impl Entry {
    #[cfg(unix)]
    fn new(relative: PathBuf, depth: usize, metadata: &Metadata) -> Self {
        Self {
            relative,
            depth,
            directory: metadata.is_dir(),
            openable: metadata.is_file(),
            identity: (
                metadata.dev(),
                metadata.ino(),
                metadata.len(),
                metadata.mtime(),
                metadata.mtime_nsec(),
            ),
        }
    }
}

fn entry_from_path(relative: PathBuf, depth: usize, path: &Path) -> std::io::Result<Entry> {
    let metadata = fs::symlink_metadata(path)?;
    #[cfg(unix)]
    return Ok(Entry::new(relative, depth, &metadata));
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Ok(Entry {
                relative,
                depth,
                directory: false,
                openable: false,
                identity: (0, 0, 0, 0, 0),
            });
        }
        let directory = metadata.is_dir();
        let file = crate::windows_native::files::open(path, directory)?;
        let stamp = crate::windows_native::files::stamp(&file)?;
        Ok(Entry {
            relative,
            depth,
            directory,
            openable: metadata.is_file(),
            identity: (stamp.0, stamp.1, stamp.2, stamp.3, stamp.4),
        })
    }
}

fn file_key(file: &File) -> std::io::Result<(u64, u64)> {
    #[cfg(unix)]
    {
        let meta = file.metadata()?;
        Ok((meta.dev(), meta.ino()))
    }
    #[cfg(windows)]
    {
        let stamp = crate::windows_native::files::stamp(file)?;
        Ok((stamp.0, stamp.1))
    }
}

fn directory_stamp(file: &File) -> std::io::Result<(i64, i64, i64, i64)> {
    #[cfg(unix)]
    {
        let meta = file.metadata()?;
        Ok((
            meta.mtime(),
            meta.mtime_nsec(),
            meta.ctime(),
            meta.ctime_nsec(),
        ))
    }
    #[cfg(windows)]
    {
        let stamp = crate::windows_native::files::stamp(file)?;
        Ok((stamp.3, stamp.4, stamp.5, 0))
    }
}

fn open_directory(path: &Path) -> std::io::Result<File> {
    #[cfg(unix)]
    return fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path);
    #[cfg(windows)]
    crate::windows_native::files::open(path, true)
}

#[derive(Clone, Debug)]
struct OpenDirectory {
    root: RootBinding,
    ancestors: Vec<Entry>,
}

#[derive(Debug, PartialEq, Eq)]
struct DirectDirectory {
    relative: PathBuf,
    issue: Option<DirectIssue>,
}

#[derive(Debug, PartialEq, Eq)]
enum DirectIssue {
    Size,
    Time,
    Unreadable(String),
}

impl DirectIssue {
    fn message(&self, lang: super::Language) -> String {
        match self {
            Self::Size => lang.text(
                "Der Ordner überschreitet 20.000 Einträge oder 4 MiB Dateinamen.",
                "The folder exceeds 20,000 entries or 4 MiB of file names.",
            ).into(),
            Self::Time => lang.text(
                "Der Ordner konnte innerhalb von zwei Sekunden nicht vollständig gelesen werden.",
                "The folder could not be fully read within two seconds.",
            ).into(),
            Self::Unreadable(error) => format!(
                "{} {error}",
                lang.text("Ordner nicht vollständig gelesen.", "Folder not completely read."),
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TreeLimit {
    Entries,
    Depth,
    Time,
}

impl TreeLimit {
    fn message(self, lang: super::Language) -> &'static str {
        match self {
            Self::Entries => lang.text(
                "Der vollständige Baum überschreitet 4.000 Einträge oder 1 MiB Dateinamen.",
                "The full tree exceeds 4,000 entries or 1 MiB of file names.",
            ),
            Self::Depth => lang.text(
                "Der vollständige Baum hat mehr als 32 Ordnerebenen.",
                "The full tree exceeds 32 folder levels.",
            ),
            Self::Time => lang.text(
                "Der vollständige Baum konnte innerhalb von zwei Sekunden nicht gelesen werden.",
                "The full tree could not be read within two seconds.",
            ),
        }
    }
}

#[derive(Debug)]
enum TreeError {
    Limit(TreeLimit),
    Other(String),
}

impl From<String> for TreeError {
    fn from(error: String) -> Self {
        Self::Other(error)
    }
}
impl From<&str> for TreeError {
    fn from(error: &str) -> Self {
        Self::Other(error.into())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TreeGitData {
    /// Relatives Präfix von `repo.root()` zu `tree.root` (leer, wenn identisch).
    repo_prefix: PathBuf,
    index: fastra_git::TreeGitIndex,
    ignored: HashSet<Vec<u8>>,
}

impl TreeGitData {
    fn repo_relative_bytes(repo_prefix: &Path, relative: &Path) -> Vec<u8> {
        if repo_prefix.as_os_str().is_empty() {
            crate::platform::git_path(relative)
        } else {
            crate::platform::git_path(&repo_prefix.join(relative))
        }
    }

    fn row_style(&self, relative: &Path, is_directory: bool) -> fastra_git::TreeGitRowStyle {
        let repo_relative = Self::repo_relative_bytes(&self.repo_prefix, relative);
        let ignored = self.ignored.contains(&repo_relative);
        self.index.row_style(&repo_relative, is_directory, ignored)
    }
}

enum TreeGitOutcome {
    Loaded(TreeGitData),
    StatusOnly {
        repo_prefix: PathBuf,
        index: fastra_git::TreeGitIndex,
    },
    NotRepository,
    TransientError,
}

fn read_tree_git(root: &Path, entries: &[Entry], cancel: &Arc<AtomicBool>) -> TreeGitOutcome {
    if cancel.load(Ordering::Relaxed) {
        return TreeGitOutcome::TransientError;
    }
    if entries.is_empty() {
        return TreeGitOutcome::NotRepository;
    }
    let Some(git_binary) = support::find_program("git") else {
        return TreeGitOutcome::NotRepository;
    };
    let Ok(git) = fastra_git::Git::new(git_binary) else {
        return TreeGitOutcome::NotRepository;
    };
    let policy = fastra_git::Policy {
        timeout: Duration::from_secs(5),
        ..fastra_git::Policy::default()
    };
    let git_cancel = fastra_git::Cancellation::from_shared_flag(Arc::clone(cancel));
    let repo = match git.discover(root, policy, &git_cancel) {
        Ok(repo) => repo,
        Err(fastra_git::Error::NotRepository(_)) => return TreeGitOutcome::NotRepository,
        Err(_) => return TreeGitOutcome::TransientError,
    };
    if cancel.load(Ordering::Relaxed) {
        return TreeGitOutcome::TransientError;
    }
    let repo_root = fastra_io::normalize_local_path(repo.root().to_owned());
    let Ok(repo_prefix) = root.strip_prefix(&repo_root).map(Path::to_path_buf) else {
        return TreeGitOutcome::NotRepository;
    };
    let paths: Vec<Vec<u8>> = entries
        .iter()
        .map(|entry| TreeGitData::repo_relative_bytes(&repo_prefix, &entry.relative))
        .filter(|path| !fastra_git::is_git_metadata_path(path))
        .collect();
    let (status, ignored_result) = match repo.tree_status_and_ignored(&paths, policy, &git_cancel) {
        Ok(result) => result,
        Err(fastra_git::Error::NotRepository(_)) => return TreeGitOutcome::NotRepository,
        Err(_) => return TreeGitOutcome::TransientError,
    };
    let index = fastra_git::TreeGitIndex::from_status(&status);
    match ignored_result {
        Ok(ignored) => TreeGitOutcome::Loaded(TreeGitData {
            repo_prefix,
            index,
            ignored,
        }),
        Err(_) => TreeGitOutcome::StatusOnly { repo_prefix, index },
    }
}

fn merge_tree_git(tree: &mut Tree, outcome: TreeGitOutcome, previous: Option<&Tree>) {
    let same_root_git = previous
        .filter(|prev| prev.root == tree.root && prev.identity == tree.identity)
        .and_then(|prev| prev.git.as_ref());
    tree.git = match outcome {
        TreeGitOutcome::Loaded(data) => Some(data),
        TreeGitOutcome::NotRepository => None,
        TreeGitOutcome::TransientError => {
            if tree.entries.is_empty() {
                None
            } else {
                same_root_git.cloned()
            }
        }
        TreeGitOutcome::StatusOnly { repo_prefix, index } => {
            let current_paths: HashSet<Vec<u8>> = tree
                .entries
                .iter()
                .map(|entry| TreeGitData::repo_relative_bytes(&repo_prefix, &entry.relative))
                .collect();
            let ignored = same_root_git
                .filter(|prev| prev.repo_prefix == repo_prefix)
                .map(|prev| {
                    prev.ignored
                        .iter()
                        .filter(|path| current_paths.contains(*path))
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            Some(TreeGitData {
                repo_prefix,
                index,
                ignored,
            })
        }
    };
}

fn git_state_tooltip(state: fastra_git::TreeGitState, lang: super::Language) -> &'static str {
    use fastra_git::TreeGitState::*;
    match state {
        Modified => lang.text("Geändert (M)", "Modified (M)"),
        Added => lang.text("Neu, bereitgestellt (A)", "New, Staged (A)"),
        Deleted => lang.text("Gelöscht (D)", "Deleted (D)"),
        Untracked => lang.text("Nicht versioniert (U)", "Untracked (U)"),
        Renamed => lang.text("Umbenannt (R)", "Renamed (R)"),
        Conflicted => lang.text("Merge-Konflikt (!)", "Merge Conflict (!)"),
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Tree {
    root: PathBuf,
    identity: (u64, u64),
    entries: Vec<Entry>,
    issues: Vec<String>,
    branch_limit: Option<TreeLimit>,
    opened: HashSet<PathBuf>,
    direct: Option<DirectDirectory>,
    git: Option<TreeGitData>,
}
pub(super) fn display(path: &Path) -> String {
    match path.to_str() {
        Some(text) => text
            .chars()
            .flat_map(|c| {
                if c.is_control() || c == '\\' {
                    c.escape_default().collect::<Vec<_>>()
                } else {
                    vec![c]
                }
            })
            .collect(),
        None => support::bytes(path.as_os_str().as_encoded_bytes()),
    }
}
#[cfg(all(test, unix))]
fn scan(path: &Path, hidden: bool, cancel: &AtomicBool) -> Result<Tree, String> {
    scan_directories(path, hidden, cancel, None).map_err(|error| match error {
        TreeError::Limit(limit) => limit.message(super::Language(false)).to_owned(),
        TreeError::Other(text) => text,
    })
}

#[cfg(all(test, unix))]
fn scan_directories(
    path: &Path,
    hidden: bool,
    cancel: &AtomicBool,
    expanded: Option<&HashSet<PathBuf>>,
) -> Result<Tree, TreeError> {
    let (root, file) = open_project_root(path)?;
    scan_bound_directory(&root, file, hidden, cancel, expanded)
}

fn open_project_root(path: &Path) -> Result<(RootBinding, File), TreeError> {
    fastra_io::check_runtime_path(path).map_err(|e| e.to_string())?;
    let canonical = fastra_io::canonicalize_local(path).map_err(|e| e.to_string())?;
    fastra_io::check_runtime_path(&canonical).map_err(|e| e.to_string())?;
    let file = open_directory(&canonical).map_err(|e| e.to_string())?;
    fastra_io::check_runtime_file(&file).map_err(|e| e.to_string())?;
    let identity = file_key(&file).map_err(|error| error.to_string())?;
    Ok((
        RootBinding {
            path: canonical,
            identity,
        },
        file,
    ))
}

#[cfg(unix)]
fn open_child_directory(directory: &File, name: &OsStr) -> std::io::Result<File> {
    let name = CString::new(name.as_encoded_bytes())
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    // Gehaltene Verzeichnisdeskriptoren verhindern das Folgen ausgetauschter Symlinks.
    let fd = unsafe {
        libc::openat(
            directory.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(unsafe { File::from_raw_fd(fd) })
}

#[cfg(windows)]
fn open_child_directory(directory: &File, name: &OsStr) -> std::io::Result<File> {
    if !matches!(
        Path::new(name).components().collect::<Vec<_>>().as_slice(),
        [std::path::Component::Normal(_)]
    ) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    open_directory(&crate::platform::directory_location(directory)?.join(name))
}

fn open_checked_directory(root: &File, trail: &[Entry]) -> Result<File, String> {
    let mut directory = root.try_clone().map_err(|error| error.to_string())?;
    for entry in trail {
        let name = entry.relative.file_name().ok_or("Invalid folder name")?;
        directory = open_child_directory(&directory, name).map_err(|error| error.to_string())?;
        fastra_io::check_runtime_file(&directory).map_err(|error| error.to_string())?;
        if file_key(&directory).map_err(|error| error.to_string())?
            != (entry.identity.0, entry.identity.1)
        {
            return Err("Directory identity changed".into());
        }
    }
    Ok(directory)
}

fn order_component(directory: bool, name: &OsStr) -> (bool, String, Vec<u8>) {
    (
        !directory,
        display(Path::new(name)).to_lowercase(),
        name.as_encoded_bytes().to_vec(),
    )
}

fn scan_direct_index(
    root: &RootBinding,
    root_file: &File,
    trail: &[Entry],
    hidden: bool,
    cancel: &AtomicBool,
) -> Result<Tree, TreeError> {
    let relative = trail
        .last()
        .map(|entry| entry.relative.clone())
        .unwrap_or_default();
    let read = || -> Result<Vec<Entry>, DirectIssue> {
        let error = |error: std::io::Error| DirectIssue::Unreadable(error.to_string());
        let start = Instant::now();
        let directory =
            open_checked_directory(root_file, trail).map_err(DirectIssue::Unreadable)?;
        let before = directory_stamp(&directory).map_err(error)?;
        let fdpath = crate::platform::directory_location(&directory).map_err(error)?;
        let mut entries = Vec::new();
        let mut names = 0;
        for item in fs::read_dir(&fdpath).map_err(error)? {
            if cancel.load(Ordering::Relaxed) {
                return Err(DirectIssue::Unreadable("Cancelled".into()));
            }
            if start.elapsed() > Duration::from_secs(2) {
                return Err(DirectIssue::Time);
            }
            let name = item.map_err(error)?.file_name();
            if !hidden && name.as_encoded_bytes().first() == Some(&b'.') {
                continue;
            }
            names += name.as_encoded_bytes().len();
            if entries.len() >= MAX_DIRECT_ENTRIES || names > MAX_DIRECT_NAMES {
                return Err(DirectIssue::Size);
            }
            let child = relative.join(&name);
            #[cfg(unix)]
            fastra_io::check_runtime_path(&root.path.join(&child))
                .map_err(|error| DirectIssue::Unreadable(error.to_string()))?;
            entries.push(entry_from_path(child, 0, &fdpath.join(&name)).map_err(error)?);
        }
        let current = open_checked_directory(root_file, trail).map_err(DirectIssue::Unreadable)?;
        if directory_stamp(&current).map_err(error)? != before {
            return Err(DirectIssue::Unreadable(
                "Directory changed while reading".into(),
            ));
        }
        entries.sort_by_cached_key(|entry| {
            order_component(entry.directory, entry.relative.file_name().unwrap())
        });
        Ok(entries)
    };
    let result = read();
    if cancel.load(Ordering::Relaxed) {
        return Err("Cancelled".into());
    }
    root.validate()?;
    let (entries, issue) = match result {
        Ok(entries) => (entries, None),
        Err(issue) => (Vec::new(), Some(issue)),
    };
    Ok(Tree {
        root: root.path.clone(),
        identity: root.identity,
        entries,
        issues: Vec::new(),
        branch_limit: Some(TreeLimit::Entries),
        opened: HashSet::new(),
        direct: Some(DirectDirectory { relative, issue }),
        git: None,
    })
}

fn scan_bound_directory(
    root: &RootBinding,
    file: File,
    hidden: bool,
    cancel: &AtomicBool,
    expanded: Option<&HashSet<PathBuf>>,
) -> Result<Tree, TreeError> {
    let mut tree = Tree {
        root: root.path.clone(),
        identity: root.identity,
        entries: Vec::new(),
        issues: Vec::new(),
        branch_limit: None,
        opened: HashSet::new(),
        direct: None,
        git: None,
    };
    let started = Instant::now();
    let mut names = 0;
    fn walk(
        file: File,
        relative: &Path,
        depth: usize,
        tree: &mut Tree,
        hidden: bool,
        expanded: Option<&HashSet<PathBuf>>,
        budget: (&AtomicBool, Instant, &mut usize),
    ) -> Result<(), TreeError> {
        let (cancel, started, names) = budget;
        fastra_io::check_runtime_file(&file).map_err(|e| e.to_string())?;
        if depth > MAX_DEPTH {
            return Err(TreeError::Limit(TreeLimit::Depth));
        }
        let fdpath =
            crate::platform::directory_location(&file).map_err(|error| error.to_string())?;
        let mut children = Vec::new();
        for item in fs::read_dir(&fdpath).map_err(|e| e.to_string())? {
            if cancel.load(Ordering::Relaxed) {
                return Err("Cancelled".into());
            }
            if started.elapsed() > Duration::from_secs(2) {
                return Err(TreeError::Limit(TreeLimit::Time));
            }
            let item = item.map_err(|e| e.to_string())?;
            let name = item.file_name();
            #[cfg(unix)]
            fastra_io::check_runtime_path(&tree.root.join(relative).join(&name))
                .map_err(|e| e.to_string())?;
            if !hidden && name.as_encoded_bytes().first() == Some(&b'.') {
                continue;
            }
            *names += name.as_encoded_bytes().len();
            if tree.entries.len() + children.len() >= MAX_ENTRIES || *names > MAX_NAMES {
                return Err(TreeError::Limit(TreeLimit::Entries));
            }
            let entry = entry_from_path(relative.join(&name), depth, &fdpath.join(&name))
                .map_err(|error| error.to_string())?;
            children.push((name, entry));
        }
        children.sort_by(|(a, am), (b, bm)| {
            bm.directory
                .cmp(&am.directory)
                .then(a.as_encoded_bytes().cmp(b.as_encoded_bytes()))
        });
        for (name, entry) in children {
            if cancel.load(Ordering::Relaxed) {
                return Err("Cancelled".into());
            }
            if tree.entries.len() >= MAX_ENTRIES {
                return Err(TreeError::Limit(TreeLimit::Entries));
            }
            let child = entry.relative.clone();
            let directory = entry.directory;
            let identity = (entry.identity.0, entry.identity.1);
            tree.entries.push(entry);
            if directory && expanded.is_none_or(|paths| paths.contains(&child)) {
                let childfile = match open_child_directory(&file, &name) {
                    Ok(file) => file,
                    Err(error) => {
                        if tree.issues.len() >= 32 {
                            return Err("Too many unreadable directories (32)".into());
                        }
                        tree.issues.push(format!("{}: {error}", display(&child)));
                        continue;
                    }
                };
                fastra_io::check_runtime_file(&childfile).map_err(|e| e.to_string())?;
                if file_key(&childfile).map_err(|error| error.to_string())? != identity {
                    return Err("Directory changed during scan".into());
                }
                walk(
                    childfile,
                    &child,
                    depth + 1,
                    tree,
                    hidden,
                    expanded,
                    (cancel, started, names),
                )?;
            }
        }
        if expanded.is_some() && depth > 0 {
            tree.opened.insert(relative.to_path_buf());
        }
        Ok(())
    }
    let traversed = walk(
        file,
        Path::new(""),
        0,
        &mut tree,
        hidden,
        expanded,
        (cancel, started, &mut names),
    );
    root.validate()?;
    traversed?;
    Ok(tree)
}

fn read_view_tree(
    path: &Path,
    hidden: bool,
    cancel: &Arc<AtomicBool>,
    previous_limit: Option<(RootBinding, TreeLimit)>,
    expanded: &HashSet<PathBuf>,
    browse: Option<&OpenDirectory>,
    expanding: Option<&OpenDirectory>,
) -> Result<(Tree, TreeGitOutcome), TreeError> {
    let tree = read_view_tree_entries(
        path,
        hidden,
        cancel.as_ref(),
        previous_limit,
        expanded,
        browse,
        expanding,
    )?;
    let git_outcome = read_tree_git(&tree.root, &tree.entries, cancel);
    Ok((tree, git_outcome))
}

fn read_view_tree_entries(
    path: &Path,
    hidden: bool,
    cancel: &AtomicBool,
    previous_limit: Option<(RootBinding, TreeLimit)>,
    expanded: &HashSet<PathBuf>,
    browse: Option<&OpenDirectory>,
    expanding: Option<&OpenDirectory>,
) -> Result<Tree, TreeError> {
    let (root, file) = open_project_root(path)?;
    if let Some(browse) =
        browse.filter(|browse| browse.root == root && !browse.ancestors.is_empty())
    {
        return scan_direct_index(&root, &file, &browse.ancestors, hidden, cancel);
    }
    let read = |expanded| {
        let copy = file.try_clone().map_err(|error| error.to_string())?;
        scan_bound_directory(&root, copy, hidden, cancel, expanded)
    };
    let known = previous_limit
        .filter(|(previous, _)| *previous == root)
        .map(|(_, limit)| limit);
    let first_limit = if let Some(limit) = known {
        limit
    } else {
        match read(None) {
            Ok(tree) => return Ok(tree),
            Err(TreeError::Limit(limit)) => limit,
            Err(error) => return Err(error),
        }
    };
    let collapsed = HashSet::new();
    let mut listing = read(Some(expanded));
    let mut root_limited = expanded.is_empty();
    if matches!(listing, Err(TreeError::Limit(_))) && !expanded.is_empty() {
        match read(Some(&collapsed)) {
            Ok(tree) if known.is_none() => listing = Ok(tree),
            Ok(_) => {}
            Err(error) => {
                listing = Err(error);
                root_limited = true;
            }
        }
    }
    match listing {
        Ok(mut tree) => {
            tree.branch_limit = Some(first_limit);
            Ok(tree)
        }
        Err(TreeError::Limit(TreeLimit::Entries)) if root_limited => {
            scan_direct_index(&root, &file, &[], hidden, cancel)
        }
        Err(TreeError::Limit(limit)) if root_limited => {
            // Ein begrenzter Baum liefert keine Teilliste. Die Projektsuche
            // enumeriert die separat gebundene Wurzel mit ihren eigenen Grenzen.
            Ok(Tree {
                root: root.path,
                identity: root.identity,
                entries: Vec::new(),
                issues: Vec::new(),
                branch_limit: Some(limit),
                opened: HashSet::new(),
                direct: None,
                git: None,
            })
        }
        Err(TreeError::Limit(limit)) => {
            if let Some(target) = expanding.filter(|target| target.root == root) {
                scan_direct_index(&root, &file, &target.ancestors, hidden, cancel)
            } else {
                Err(TreeError::Limit(limit))
            }
        }
        result => result,
    }
}
fn validate_loaded(
    root: &Path,
    root_identity: (u64, u64),
    checked_path: &Path,
    expected: (u64, u64, u64, i64, i64),
    loaded: &super::viewer::Loaded,
) -> bool {
    let Ok(current_root) = open_directory(root).and_then(|file| file_key(&file)) else {
        return false;
    };
    let Ok(entry) = entry_from_path(PathBuf::new(), 0, checked_path) else {
        return false;
    };
    let loaded_identity = match loaded {
        super::viewer::Loaded::Editor(loaded) => match loaded {
            super::loader::Loaded::Text { snapshot, .. } => (
                snapshot.file_identity().device,
                snapshot.file_identity().inode,
            ),
            super::loader::Loaded::ReadOnlyText(source) => {
                (source.identity().device(), source.identity().inode())
            }
            super::loader::Loaded::Sections(source) | super::loader::Loaded::Hex(source) => {
                (source.identity().device(), source.identity().inode())
            }
        },
        super::viewer::Loaded::Visual(source) => (
            source.snapshot().file_identity().device,
            source.snapshot().file_identity().inode,
        ),
    };
    current_root == root_identity
        && entry.openable
        && entry.identity == expected
        && loaded_identity == (expected.0, expected.1)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RootBinding {
    pub(super) path: PathBuf,
    identity: (u64, u64),
}
impl RootBinding {
    pub(super) fn identity(&self) -> (u64, u64) {
        self.identity
    }
    pub(super) fn validate(&self) -> Result<(), String> {
        fastra_io::check_runtime_path(&self.path).map_err(|e| e.to_string())?;
        let file = open_directory(&self.path).map_err(|e| e.to_string())?;
        fastra_io::check_runtime_file(&file).map_err(|e| e.to_string())?;
        if file_key(&file).map_err(|error| error.to_string())? != self.identity {
            return Err("Project root identity changed".into());
        }
        Ok(())
    }
}
#[derive(Clone)]
pub(super) struct WorkBinding {
    root: RootBinding,
    cancel: Arc<fastra_core::Cancellation>,
}
impl WorkBinding {
    /// Dateisystemprüfung ausschließlich auf dem Worker ausführen.
    pub(super) fn validate(&self) -> Result<(), String> {
        self.cancel.check().map_err(|e| e.to_string())?;
        self.root.validate()?;
        self.cancel.check().map_err(|e| e.to_string())
    }
}
#[derive(Clone)]
pub(super) struct Binding {
    pub(super) root: RootBinding,
    generation: u64,
    owner: std::rc::Weak<State>,
}
impl Binding {
    pub(super) fn owner_id(&self) -> String {
        format!(
            "project-{:x}-{}-{}-{}",
            self.owner.as_ptr() as usize,
            self.generation,
            self.root.identity.0,
            self.root.identity.1
        )
    }
    pub(super) fn work(&self, cancel: &fastra_core::Cancellation) -> Result<WorkBinding, String> {
        if !self.is_current() {
            return Err("Project selection changed".into());
        }
        let owner = self.owner.upgrade().ok_or("Project closed")?;
        let mut work = owner.work.borrow_mut();
        work.retain(|w| w.strong_count() > 0);
        if work.len() >= 64 {
            return Err("Project operation limit: 64".into());
        }
        // Nur aktive Worker halten den Abbruch stark; erledigte Aufträge sammeln sich nicht im Projekt.
        let cancel = Arc::new(cancel.clone());
        work.push(Arc::downgrade(&cancel));
        Ok(WorkBinding {
            root: self.root.clone(),
            cancel,
        })
    }
    pub(super) fn is_current(&self) -> bool {
        self.owner.upgrade().is_some_and(|state| {
            state.root_generation.get() == self.generation
                && state.selected.borrow().as_ref() == Some(&self.root)
                && state.ui.upgrade().is_some_and(|ui| ui.window.is_visible())
        })
    }
}
pub(super) fn search(ui: &Rc<Ui>) {
    let current = ui.project.borrow().clone();
    if let Some(binding) = current.and_then(|state| state.binding()) {
        super::folder::open_project(ui, binding);
    } else {
        open(ui);
        ui.status.set_text(ui.lang.text(
            "Projektordner wählen. Danach Projekt durchsuchen.",
            "Choose a project folder. Then search the project.",
        ));
    }
}
pub(super) struct State {
    ui: std::rc::Weak<Ui>,
    window: gtk::Window,
    path: gtk::Entry,
    hidden: gtk::CheckButton,
    filter: gtk::Entry,
    filter_status: gtk::Label,
    directory_controls: gtk::Box,
    directory_up: gtk::Button,
    page_previous: gtk::Button,
    page_next: gtk::Button,
    list: gtk::ListBox,
    list_scroll: gtk::ScrolledWindow,
    rows: RefCell<Vec<(PathBuf, gtk::glib::WeakRef<gtk::Button>)>>,
    status: gtk::Label,
    tree: RefCell<Option<Tree>>,
    collapsed: RefCell<HashSet<PathBuf>>,
    browse: RefCell<Option<OpenDirectory>>,
    expanding: RefCell<Option<OpenDirectory>>,
    page: Cell<usize>,
    generation: Cell<u64>,
    request: Cell<u64>,
    busy: Cell<bool>,
    polling: Cell<bool>,
    // Filter und Baumansicht ändern die gewählte Projektidentität nicht.
    root_generation: Cell<u64>,
    work: RefCell<Vec<std::sync::Weak<fastra_core::Cancellation>>>,
    selected: RefCell<Option<RootBinding>>,
    search_project: gtk::Button,
    reveal: gtk::Button,
    reveal_request: Rc<super::file_manager::Request>,
    paused: Cell<bool>,
    root_path: RefCell<PathBuf>,
    setting_path: Cell<bool>,
    cancel: RefCell<Arc<AtomicBool>>,
    recent: RefCell<Option<Rc<recent_projects::Menu>>>,
    remember_choice: Cell<bool>,
}
impl State {
    pub(super) fn close_for_transition(&self) {
        self.invalidate_root();
        self.selected.borrow_mut().take();
        self.remember_choice.set(false);
        self.reveal_request.cancel();
        self.cancel.borrow().store(true, Ordering::Relaxed);
        self.request.set(self.request.get().wrapping_add(1));
        self.generation.set(self.generation.get().wrapping_add(1));
        self.paused.set(true);
        self.invalidate();
    }

    fn invalidate_root(&self) {
        self.reveal_request.cancel();
        self.reveal.set_sensitive(false);
        if let Some(ui) = self.ui.upgrade() {
            super::git_fetch::invalidate_owner(&ui);
            super::git_push::invalidate_owner(&ui);
            super::git_branches::invalidate_owner(&ui);
            super::git_switch::invalidate_owner(&ui);
            super::git_commit::invalidate_owner(&ui);
        }
        self.root_generation.set(self.root_generation.get() + 1);
        for cancel in self.work.borrow_mut().drain(..).filter_map(|w| w.upgrade()) {
            cancel.cancel();
        }
    }
    #[cfg(debug_assertions)]
    pub(super) fn test_binding(self: &Rc<Self>) -> Option<Binding> {
        self.binding()
    }
    fn binding(self: &Rc<Self>) -> Option<Binding> {
        Some(Binding {
            root: self.selected.borrow().clone()?,
            generation: self.root_generation.get(),
            owner: Rc::downgrade(self),
        })
    }
    fn reveal_root(self: &Rc<Self>) {
        if self.reveal_request.pending() || !self.window.is_visible() {
            return;
        }
        let Some(ui) = self.ui.upgrade().filter(|ui| ui.window.is_visible()) else {
            return;
        };
        let Some(binding) = self.binding() else {
            return;
        };
        let path = binding.root.path.clone();
        self.reveal.set_sensitive(false);
        let weak = Rc::downgrade(self);
        self.reveal_request.show(&ui.window, &path, move |result| {
            let Some(state) = weak.upgrade() else { return };
            if !state.window.is_visible() || !binding.is_current() {
                return;
            }
            state.reveal.set_sensitive(true);
            if let Err(error) = result {
                if let Some(ui) = state.ui.upgrade() {
                    state.status.set_text(&format!(
                        "{}: {}",
                        ui.lang.text(
                            "Dateimanager konnte den Projektordner nicht zeigen",
                            "The file manager could not show the project folder"
                        ),
                        error.message(ui.lang)
                    ));
                }
            }
        });
    }
    fn choose_root(self: &Rc<Self>, path: PathBuf) {
        self.set_root(path);
        self.remember_choice.set(true);
    }
    fn set_root(self: &Rc<Self>, path: PathBuf) {
        if let Some(ui) = self.ui.upgrade() {
            super::editor_options::startup::interrupt(&ui);
        }
        self.remember_choice.set(false);
        self.invalidate_root();
        self.selected.borrow_mut().take();
        self.search_project.set_sensitive(false);
        *self.root_path.borrow_mut() = path.clone();
        self.setting_path.set(true);
        self.path.set_text(&display(&path));
        self.setting_path.set(false);
        self.collapsed.borrow_mut().clear();
        self.browse.borrow_mut().take();
        self.page.set(0);
        self.paused.set(false);
        self.invalidate();
        self.refresh();
    }
    fn start_polling(self: &Rc<Self>) {
        if self.polling.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        gtk::glib::timeout_add_local(Duration::from_secs(3), move || {
            let Some(state) = weak.upgrade() else {
                return gtk::glib::ControlFlow::Break;
            };
            if !state.window.is_visible()
                || state.ui.upgrade().is_none_or(|ui| !ui.window.is_visible())
            {
                state.polling.set(false);
                return gtk::glib::ControlFlow::Break;
            }
            if !state.paused.get() {
                state.refresh();
            }
            gtk::glib::ControlFlow::Continue
        });
    }
    fn retire_scan(&self) {
        self.cancel.borrow().store(true, Ordering::Relaxed);
        self.request.set(self.request.get() + 1);
    }
    fn invalidate(&self) {
        self.retire_scan();
        self.expanding.borrow_mut().take();
        self.generation.set(self.generation.get() + 1);
        self.tree.borrow_mut().take();
        self.filter_status.set_visible(false);
        self.directory_controls.set_visible(false);
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
    }
    fn refresh(self: &Rc<Self>) {
        if self.busy.get()
            || !self.window.is_visible()
            || self.ui.upgrade().is_none_or(|ui| !ui.window.is_visible())
        {
            return;
        }
        let path = self.root_path.borrow().clone();
        if path.as_os_str().is_empty() {
            return;
        }
        let hidden = self.hidden.is_active();
        let tree = self.tree.borrow();
        let previous_limit = tree.as_ref().and_then(|tree| {
            tree.branch_limit.map(|limit| {
                (
                    RootBinding {
                        path: tree.root.clone(),
                        identity: tree.identity,
                    },
                    limit,
                )
            })
        });
        let had_limit = previous_limit.is_some();
        let browse = self.browse.borrow().clone();
        let expanding = self.expanding.borrow().clone();
        let collapsed = self.collapsed.borrow();
        let expanded: HashSet<_> = tree
            .iter()
            .filter(|tree| tree.direct.is_none())
            .flat_map(|tree| tree.entries.iter())
            .filter(|entry| entry.directory && !collapsed.contains(&entry.relative))
            .map(|entry| entry.relative.clone())
            .collect();
        drop(tree);
        drop(collapsed);
        let request = self.request.get() + 1;
        self.request.set(request);
        self.busy.set(true);
        let cancel = Arc::new(AtomicBool::new(false));
        *self.cancel.borrow_mut() = cancel.clone();
        let weak = Rc::downgrade(self);
        let Some(ui) = self.ui.upgrade() else { return };
        self.status
            .set_text(ui.lang.text("Projekt wird gelesen …", "Reading project …"));
        support::background(
            move || {
                Ok(read_view_tree(
                    &path,
                    hidden,
                    &cancel,
                    previous_limit,
                    &expanded,
                    browse.as_ref(),
                    expanding.as_ref(),
                ))
            },
            move |result| {
                let Some(state) = weak.upgrade() else { return };
                state.busy.set(false);
                if !state.window.is_visible()
                    || state.ui.upgrade().is_none_or(|ui| !ui.window.is_visible())
                {
                    return;
                }
                if state.request.get() != request {
                    if !state.paused.get() {
                        state.refresh();
                    }
                    return;
                }
                let Some(ui) = state.ui.upgrade() else { return };
                let expanding = state.expanding.borrow_mut().take();
                match result {
                    Ok(Ok((mut tree, git_outcome))) => {
                        {
                            let previous = state.tree.borrow();
                            merge_tree_git(&mut tree, git_outcome, previous.as_ref());
                        }
                        let tree_was_empty = state.tree.borrow().is_none();
                        if tree.direct.is_none() && (tree_was_empty || tree.branch_limit.is_some())
                        {
                            state.collapsed.borrow_mut().extend(
                                tree.entries
                                    .iter()
                                    .filter(|entry| {
                                        entry.directory && !tree.opened.contains(&entry.relative)
                                    })
                                    .map(|entry| entry.relative.clone()),
                            );
                        }
                        let selected = RootBinding {
                            path: tree.root.clone(),
                            identity: tree.identity,
                        };
                        if state.selected.borrow().as_ref() != Some(&selected) {
                            state.invalidate_root();
                            state.browse.borrow_mut().take();
                            state.page.set(0);
                            *state.selected.borrow_mut() = Some(selected.clone());
                        }
                        let entering = expanding.filter(|target| {
                            target.root == selected
                                && tree.direct.as_ref().is_some_and(|direct| {
                                    target
                                        .ancestors
                                        .last()
                                        .is_some_and(|entry| entry.relative == direct.relative)
                                })
                        });
                        let clear_filter = entering.is_some() && !state.filter.text().is_empty();
                        if let Some(target) = entering {
                            *state.browse.borrow_mut() = Some(target);
                            state.page.set(0);
                        }
                        state.search_project.set_sensitive(true);
                        state.reveal.set_sensitive(!state.reveal_request.pending());
                        if state.remember_choice.replace(false) {
                            if let Some(recent) = state.recent.borrow().as_ref() {
                                recent.remember(tree.root.clone());
                            }
                        }
                        let changed = state.tree.borrow().as_ref() != Some(&tree);
                        let message = format!(
                            "{} · {} {}\n{}",
                            display(&tree.root),
                            tree.entries.len(),
                            ui.lang.text(
                                "Einträge · Symlinks/Spezialdateien nicht geöffnet",
                                "entries · symlinks/special files are not opened"
                            ),
                            tree.issues.join("\n")
                        );
                        state.status.set_text(&message);
                        if changed {
                            state.generation.set(state.generation.get() + 1);
                            *state.tree.borrow_mut() = Some(tree);
                            if clear_filter {
                                state.filter.set_text("");
                            } else {
                                state.render();
                            }
                        }
                    }
                    Ok(Err(TreeError::Limit(limit))) if had_limit => {
                        let current = state.tree.borrow();
                        if let Some(tree) = current.as_ref() {
                            state.collapsed.borrow_mut().extend(
                                tree.entries
                                    .iter()
                                    .filter(|entry| {
                                        entry.directory && !tree.opened.contains(&entry.relative)
                                    })
                                    .map(|entry| entry.relative.clone()),
                            );
                        }
                        drop(current);
                        state.render();
                        let message = format!(
                            "{} {}",
                            limit.message(ui.lang),
                            ui.lang.text(
                                "Einen kleineren Ordner öffnen oder einen anderen schließen.",
                                "Open a smaller folder or close another folder."
                            )
                        );
                        state.status.set_text(&message);
                        state.filter_status.set_text(&message);
                        state.filter_status.set_visible(true);
                    }
                    result => {
                        let error = match result {
                            Ok(Err(TreeError::Other(error))) | Err(error) => error,
                            Ok(Err(TreeError::Limit(limit))) => limit.message(ui.lang).into(),
                            Ok(Ok(_)) => unreachable!(),
                        };
                        state.invalidate_root();
                        state.selected.borrow_mut().take();
                        state.search_project.set_sensitive(false);
                        state.invalidate();
                        state.status.set_text(&format!(
                            "{}: {error}",
                            ui.lang.text(
                                "Projekt nicht vollständig gelesen",
                                "Project not completely read"
                            )
                        ));
                    }
                }
            },
        );
    }
    fn tree_branch(&self, entry: &Entry) -> Option<OpenDirectory> {
        let tree = self.tree.borrow();
        let tree = tree.as_ref()?;
        let root = self.selected.borrow().clone()?;
        let mut ancestors = entry
            .relative
            .ancestors()
            .skip(1)
            .take_while(|path| !path.as_os_str().is_empty())
            .map(|path| {
                tree.entries
                    .iter()
                    .find(|ancestor| ancestor.directory && ancestor.relative == path)
                    .cloned()
            })
            .collect::<Option<Vec<_>>>()?;
        ancestors.reverse();
        ancestors.push(entry.clone());
        Some(OpenDirectory { root, ancestors })
    }

    fn browse_to(self: &Rc<Self>, browse: OpenDirectory) {
        *self.browse.borrow_mut() = (!browse.ancestors.is_empty()).then_some(browse);
        self.page.set(0);
        self.paused.set(false);
        self.invalidate();
        self.filter.set_text("");
        self.refresh();
    }

    fn open_directory(self: &Rc<Self>, entry: Entry) {
        let Some(root) = self.selected.borrow().clone() else {
            return;
        };
        let mut browse = self
            .browse
            .borrow()
            .clone()
            .filter(|browse| browse.root == root)
            .unwrap_or(OpenDirectory {
                root,
                ancestors: Vec::new(),
            });
        let parent = browse
            .ancestors
            .last()
            .map_or(Path::new(""), |entry| entry.relative.as_path());
        if entry.relative.parent() != Some(parent) {
            return;
        }
        browse.ancestors.push(entry);
        self.browse_to(browse);
    }

    fn parent_directory(self: &Rc<Self>) {
        let Some(mut browse) = self.browse.borrow().clone() else {
            return;
        };
        browse.ancestors.pop();
        self.browse_to(browse);
    }

    fn change_page(self: &Rc<Self>, next: bool) {
        let page = self.page.get();
        self.page.set(if next {
            page + 1
        } else {
            page.saturating_sub(1)
        });
        self.generation.set(self.generation.get() + 1);
        self.render();
        self.list_scroll.vadjustment().set_value(0.0);
    }

    fn render(self: &Rc<Self>) {
        self.rows.borrow_mut().clear();
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        let tree = self.tree.borrow();
        let Some(tree) = tree.as_ref() else { return };
        let needle = self.filter.text().to_lowercase();
        let filtering = !needle.is_empty();
        let mut files = 0;
        let mut matching_files = 0;
        let direct = tree.direct.as_ref();
        let mut entries: Vec<_> = tree.entries.iter().collect();
        let mut shown = None;
        if let Some(directory) = direct {
            if filtering {
                entries.retain(|entry| {
                    display(Path::new(entry.relative.file_name().unwrap()))
                        .to_lowercase()
                        .contains(&needle)
                });
            }
            let count = entries.len();
            let page = self
                .page
                .get()
                .min(count.saturating_sub(1) / DIRECTORY_PAGE_SIZE);
            self.page.set(page);
            let start = page * DIRECTORY_PAGE_SIZE;
            let end = (start + DIRECTORY_PAGE_SIZE).min(count);
            shown = Some((start, end, count));
            entries = entries[start..end].to_vec();
            self.directory_up
                .set_visible(!directory.relative.as_os_str().is_empty());
            self.page_previous.set_visible(count > DIRECTORY_PAGE_SIZE);
            self.page_next.set_visible(count > DIRECTORY_PAGE_SIZE);
            self.page_previous.set_sensitive(start > 0);
            self.page_next.set_sensitive(end < count);
            self.directory_controls.set_visible(
                !directory.relative.as_os_str().is_empty() || count > DIRECTORY_PAGE_SIZE,
            );
        } else {
            self.directory_controls.set_visible(false);
            // Nur die Darstellung wird sprachfreundlich sortiert. Der geprüfte
            // Scan und sämtliche Dateibindungen behalten ihre unveränderten Pfade.
            entries.sort_by_cached_key(|entry| {
                let parts: Vec<_> = entry.relative.components().collect();
                parts
                    .iter()
                    .enumerate()
                    .map(|(index, part)| {
                        order_component(
                            index + 1 < parts.len() || entry.directory,
                            part.as_os_str(),
                        )
                    })
                    .collect::<Vec<_>>()
            });
        }
        for entry in entries {
            files += usize::from(entry.openable);
            if direct.is_none()
                && filtering
                && !display(&entry.relative).to_lowercase().contains(&needle)
            {
                continue;
            }
            if direct.is_none()
                && !filtering
                && entry
                    .relative
                    .ancestors()
                    .skip(1)
                    .any(|parent| self.collapsed.borrow().contains(parent))
            {
                continue;
            }
            matching_files += usize::from(entry.openable);
            let text = format!(
                "{} {}",
                if entry.directory {
                    if direct.is_some() || self.collapsed.borrow().contains(&entry.relative) {
                        "▸"
                    } else {
                        "▾"
                    }
                } else if entry.openable {
                    "·"
                } else {
                    "⊘"
                },
                display(Path::new(entry.relative.file_name().unwrap()))
            );
            let git_style = tree
                .git
                .as_ref()
                .map_or(fastra_git::TreeGitRowStyle::Normal, |git| {
                    git.row_style(&entry.relative, entry.directory)
                });
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            row.set_margin_start((entry.depth * 16) as i32);
            let disclosure = gtk::Image::from_icon_name(if entry.directory {
                if direct.is_some() || self.collapsed.borrow().contains(&entry.relative) {
                    "pan-end-symbolic"
                } else {
                    "pan-down-symbolic"
                }
            } else {
                ""
            });
            disclosure.set_pixel_size(10);
            disclosure.set_size_request(10, -1);
            row.append(&disclosure);
            let image = gtk::Image::from_icon_name(if entry.directory {
                "fastra-folder-symbolic"
            } else {
                "fastra-file-symbolic"
            });
            image.set_pixel_size(14);
            if !entry.directory {
                image.add_css_class("project-file-icon");
            }
            row.append(&image);
            let label = gtk::Label::new(Some(&display(Path::new(
                entry.relative.file_name().unwrap(),
            ))));
            label.set_xalign(0.);
            label.set_hexpand(true);
            label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            row.append(&label);
            let button = gtk::Button::new();
            let ui_ref = self.ui.upgrade();
            if let Some(ui) = ui_ref.as_ref() {
                if ui
                    .active()
                    .and_then(|doc| doc.disk_path())
                    .is_some_and(|path| path == tree.root.join(&entry.relative))
                {
                    button.add_css_class("project-selected");
                }
            }
            match git_style {
                fastra_git::TreeGitRowStyle::Normal => {}
                fastra_git::TreeGitRowStyle::Ignored => button.add_css_class("git-ignored"),
                fastra_git::TreeGitRowStyle::State(state) => {
                    button.add_css_class(state.css_class());
                    let tooltip = ui_ref.as_ref().map(|ui| git_state_tooltip(state, ui.lang));
                    if entry.directory {
                        let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                        dot.add_css_class("project-git-dot");
                        dot.set_valign(gtk::Align::Center);
                        dot.set_tooltip_text(tooltip);
                        row.append(&dot);
                    } else {
                        let badge = gtk::Label::new(Some(state.badge()));
                        badge.add_css_class("project-git-badge");
                        badge.set_tooltip_text(tooltip);
                        row.append(&badge);
                    }
                }
            }
            button.set_child(Some(&row));
            button.update_property(&[gtk::accessible::Property::Label(&text)]);
            button.set_tooltip_text(Some(&display(&entry.relative)));
            button.set_sensitive(entry.directory || entry.openable);
            self.rows
                .borrow_mut()
                .push((tree.root.join(&entry.relative), button.downgrade()));
            #[cfg(windows)]
            if let Some(ui) = ui_ref.as_ref() {
                let path = tree.root.join(&entry.relative);
                let untracked = entry.openable
                    && git_style
                        == fastra_git::TreeGitRowStyle::State(fastra_git::TreeGitState::Untracked);
                let popup = gtk::Popover::new();
                popup.set_parent(&button);
                button.connect_destroy({
                    let popup = popup.clone();
                    move |_| popup.unparent()
                });
                let actions = super::git_view::column();
                if untracked {
                    let ignore = gtk::Button::with_label(
                        ui.lang
                            .text("In .gitignore aufnehmen …", "Add to .gitignore …"),
                    );
                    let owner = Rc::downgrade(ui);
                    let path = path.clone();
                    let weak = popup.downgrade();
                    ignore.connect_clicked(move |_| {
                        if let Some(popup) = weak.upgrade() {
                            popup.popdown();
                        }
                        if let Some(ui) = owner.upgrade() {
                            super::parity::gitignore::request(&ui, path.clone());
                        }
                    });
                    actions.append(&ignore);
                }
                let terminal =
                    gtk::Button::with_label(ui.lang.text("Im Terminal öffnen", "Open in Terminal"));
                let owner = Rc::downgrade(ui);
                let weak = popup.downgrade();
                terminal.connect_clicked(move |_| {
                    if let Some(popup) = weak.upgrade() {
                        popup.popdown();
                    }
                    let owner = owner.clone();
                    let path = path.clone();
                    support::background(
                        move || super::file_manager::terminal(&path),
                        move |result| {
                            if let (Err(error), Some(ui)) = (result, owner.upgrade()) {
                                ui.status.set_text(&error);
                            }
                        },
                    );
                });
                actions.append(&terminal);
                popup.set_child(Some(&actions));
                let mouse = gtk::GestureClick::new();
                mouse.set_button(3);
                let weak = popup.downgrade();
                mouse.connect_pressed(move |_, _, x, y| {
                    if let Some(popup) = weak.upgrade() {
                        popup.set_pointing_to(Some(&gtk::gdk::Rectangle::new(
                            x as i32, y as i32, 1, 1,
                        )));
                        popup.popup();
                    }
                });
                button.add_controller(mouse);
            }
            let entry = entry.clone();
            let paged = direct.is_some();
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                let Some(state) = weak.upgrade() else { return };
                if entry.directory && paged {
                    state.open_directory(entry.clone());
                } else if entry.directory {
                    let opening = state.collapsed.borrow_mut().remove(&entry.relative);
                    if !opening {
                        state.collapsed.borrow_mut().insert(entry.relative.clone());
                    }
                    state.render();
                    if state
                        .tree
                        .borrow()
                        .as_ref()
                        .is_some_and(|tree| tree.branch_limit.is_some())
                    {
                        *state.expanding.borrow_mut() = if opening {
                            state.tree_branch(&entry)
                        } else {
                            None
                        };
                        state.retire_scan();
                        state.refresh();
                    }
                } else {
                    state.open_entry(&entry);
                }
            });
            self.list.append(&button);
        }
        if let Some(ui) = self.ui.upgrade() {
            if let Some((directory, (start, end, count))) = direct.zip(shown) {
                let name = if directory.relative.as_os_str().is_empty() {
                    ui.lang.text("Projektwurzel", "Project root").to_owned()
                } else {
                    display(&directory.relative)
                };
                let message = if let Some(issue) = &directory.issue {
                    issue.message(ui.lang)
                } else if count == 0 && filtering {
                    ui.lang
                        .text("Keine passenden Einträge", "No matching entries")
                        .into()
                } else if count == 0 {
                    ui.lang.text("Ordner leer", "Folder empty").into()
                } else {
                    let noun = if filtering {
                        ui.lang.text("Treffer", "Matches")
                    } else {
                        ui.lang.text("Einträge", "Entries")
                    };
                    let of = ui.lang.text("von", "of");
                    format!("{noun} {}–{end} {of} {count}", start + 1)
                };
                self.filter_status.set_text(&format!("{name} · {message}"));
                self.filter_status.set_visible(true);
                return;
            }
            let complete = tree.issues.is_empty() && tree.branch_limit.is_none();
            let counts = if filtering {
                match (ui.lang.0, complete) {
                    (true, true) => format!("{matching_files} von {files} Dateien"),
                    (false, true) => format!("{matching_files} of {files} files"),
                    (true, false) => format!("{matching_files} von {files} erfassten Dateien"),
                    (false, false) => format!("{matching_files} of {files} scanned files"),
                }
            } else {
                String::new()
            };
            let hint = tree.branch_limit.map(|limit| {
                let action = if tree.entries.is_empty() {
                    ui.lang.text(
                        "Die Projektsuche bleibt für diesen Ordner verfügbar.",
                        "Project search is available for this folder.",
                    )
                } else {
                    ui.lang.text(
                        "Ordner zum Lesen aufklappen. Der Filter erfasst geladene Einträge.",
                        "Expand folders to read them. The filter covers loaded entries.",
                    )
                };
                format!("{} {action}", limit.message(ui.lang))
            });
            let text = match (counts.is_empty(), hint) {
                (true, Some(hint)) => hint,
                (false, Some(hint)) => format!("{counts}\n{hint}"),
                (_, None) => counts,
            };
            self.filter_status.set_text(&text);
            self.filter_status
                .set_visible(filtering || tree.branch_limit.is_some());
        }
    }
    fn open_entry(self: &Rc<Self>, entry: &Entry) {
        let Some(ui) = self.ui.upgrade() else { return };
        let tree = self.tree.borrow();
        let Some(tree) = tree.as_ref() else { return };
        let path = tree.root.join(&entry.relative);
        let generation = self.generation.get();
        let weak = Rc::downgrade(self);
        // Der Guard bleibt bis zur tatsächlichen asynchronen Tab-Erzeugung wirksam.
        let root = tree.root.clone();
        let root_identity = tree.identity;
        let expected = entry.identity;
        let checked_path = path.clone();
        ui.load_path_validated(
            path,
            None,
            Rc::new(move || {
                weak.upgrade().is_some_and(|s| {
                    s.window.is_visible()
                        && s.ui.upgrade().is_some_and(|ui| ui.window.is_visible())
                        && s.generation.get() == generation
                })
            }),
            Some(Box::new(move |loaded| {
                validate_loaded(&root, root_identity, &checked_path, expected, loaded)
            })),
        );
    }
}
pub(super) fn jump_to_snapshot(
    editor: &Rc<Ui>,
    snapshot: fastra_io::Snapshot,
    decoded: Arc<fastra_core::encoding::Decoded>,
    range: (i32, i32),
) -> bool {
    let path = snapshot.path();
    let existing = editor
        .documents
        .borrow()
        .iter()
        .enumerate()
        .find(|(_, doc)| doc.disk_path().as_ref() == Some(&path))
        .map(|(index, doc)| (index, doc.clone()));
    let document = if let Some((index, document)) = existing {
        let same_version = document.snapshot.borrow().as_ref().is_some_and(|open| {
            snapshot
                .binding_digest()
                .ok()
                .zip(open.binding_digest().ok())
                .is_some_and(|(current, saved)| current == saved)
        });
        if !same_version
            || document.buffer.is_modified()
            || document.source_edits_locked()
            || document.close_pending.get()
            || document.saving.get()
        {
            return false;
        }
        editor.tabs.set_current_page(Some(index as u32));
        document
    } else {
        let name = path
            .file_name()
            .map(|name| display(Path::new(name)))
            .unwrap_or_default();
        editor.add_loaded_text(&name, decoded.clone(), snapshot)
    };
    let Some(target) = super::source_panes::capture(&document) else {
        return false;
    };
    if target
        .buffer
        .text(&target.buffer.start_iter(), &target.buffer.end_iter(), true)
        .as_str()
        != decoded.text()
    {
        return false;
    }
    let mut start = target.buffer.iter_at_offset(range.0);
    let end = target.buffer.iter_at_offset(range.1);
    target.buffer.select_range(&start, &end);
    editor.window.present();
    target.view.grab_focus();
    target.view.scroll_to_iter(&mut start, 0.15, false, 0., 0.);
    true
}

pub(super) fn open_path(ui: &Rc<Ui>, path: PathBuf) {
    open(ui).choose_root(path);
}

pub(super) fn welcome_recent(owner: DocumentOwner) -> gtk::Box {
    recent_projects::welcome(owner)
}

pub(super) fn refresh_selection(ui: &Ui) {
    if let Some(state) = ui.project.borrow().as_ref() {
        let selected = ui.active().and_then(|doc| doc.disk_path());
        for (path, row) in state.rows.borrow().iter() {
            if let Some(row) = row.upgrade() {
                if selected.as_ref() == Some(path) {
                    row.add_css_class("project-selected");
                } else {
                    row.remove_css_class("project-selected");
                }
            }
        }
    }
}

#[allow(deprecated)]
pub(super) fn open(ui: &Rc<Ui>) -> Rc<State> {
    let existing = ui.project.borrow().clone();
    if let Some(state) = existing {
        if ui.window.is_visible() {
            state.window.present();
            state.start_polling();
            if !state.paused.get() {
                state.refresh();
            }
        }
        return state;
    }
    let window = ui.window.clone().upcast::<gtk::Window>();
    let root = support::column();
    root.append(&support::label(ui.lang.text(
        "Lokaler Projektbaum · Nur reguläre Dateien öffnen · Bis 4.000 Einträge im Baum und 20.000 pro einzeln angezeigtem Ordner",
        "Local project tree · Open regular files only · Up to 4,000 tree entries or 20,000 in a single folder",
    )));
    let path = gtk::Entry::builder()
        .hexpand(true)
        .width_chars(12)
        .max_width_chars(24)
        .max_length(4096)
        .build();
    let choose = gtk::Button::with_label(ui.lang.text("Projekt wählen …", "Choose project …"));
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    line.append(&path);
    line.append(&choose);
    root.append(&line);
    let hidden =
        gtk::CheckButton::with_label(ui.lang.text("Unsichtbare anzeigen", "Show Hidden Files"));
    hidden.set_tooltip_text(Some(ui.lang.text(
        "Zeigt versteckte Dateien und Ordner im Dateibaum. (Strg+H)",
        "Shows hidden files and folders in the file tree. (Ctrl+H)",
    )));
    root.append(&hidden);
    let filter = gtk::Entry::builder()
        .max_length(256)
        .placeholder_text(ui.lang.text(
            "Angezeigte relative Pfade filtern",
            "Filter displayed relative paths",
        ))
        .build();
    root.append(&filter);
    let filter_status = gtk::Label::new(None);
    filter_status.set_wrap(true);
    filter_status.set_xalign(0.);
    filter_status.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    filter_status.set_visible(false);
    filter_status.add_css_class("sidebar-filter-status");
    let directory_controls = gtk::Box::new(gtk::Orientation::Horizontal, 3);
    directory_controls.set_margin_start(10);
    directory_controls.set_margin_end(10);
    directory_controls.set_margin_bottom(4);
    directory_controls.set_visible(false);
    let directory_up = super::chrome::icon(
        "go-up-symbolic",
        ui.lang.text("Übergeordneter Ordner", "Parent folder"),
    );
    let page_previous = super::chrome::icon(
        "go-previous-symbolic",
        ui.lang.text("Vorherige Seite", "Previous page"),
    );
    let page_next = super::chrome::icon(
        "go-next-symbolic",
        ui.lang.text("Nächste Seite", "Next page"),
    );
    for control in [&directory_up, &page_previous, &page_next] {
        directory_controls.append(control);
    }
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let refresh = gtk::Button::with_label(ui.lang.text("Aktualisieren", "Refresh"));
    let cancel = gtk::Button::with_label(ui.lang.text("Abbrechen", "Cancel"));
    actions.append(&refresh);
    actions.append(&cancel);
    let search_project =
        gtk::Button::with_label(ui.lang.text("Projekt durchsuchen …", "Search project …"));
    search_project.set_sensitive(false);
    actions.append(&search_project);
    root.append(&actions);
    #[cfg(windows)]
    let reveal = gtk::Button::with_label(ui.lang.text("Im Explorer zeigen", "Show in Explorer"));
    #[cfg(unix)]
    let reveal = gtk::Button::with_label(
        ui.lang
            .text("Im Dateimanager zeigen", "Show in file manager"),
    );
    reveal.set_tooltip_text(Some(ui.lang.text(
        "Den gewählten Projektordner im übergeordneten Ordner des Dateimanagers markieren.",
        "Select the chosen project folder in its parent folder in the file manager.",
    )));
    reveal.set_halign(gtk::Align::Start);
    reveal.set_sensitive(false);
    root.append(&reveal);
    let status = support::label(ui.lang.text(
        "Projektordner wählen. Automatische Aktualisierung alle 3 Sekunden.",
        "Choose a project folder. Automatic refresh every 3 seconds.",
    ));
    root.append(&status);
    let list = gtk::ListBox::new();
    list.set_selection_mode(gtk::SelectionMode::None);
    let list_scroll = support::scroll(&list);
    root.append(&list_scroll);
    let state = Rc::new(State {
        ui: Rc::downgrade(ui),
        window: window.clone(),
        path: path.clone(),
        hidden: hidden.clone(),
        filter: filter.clone(),
        filter_status: filter_status.clone(),
        directory_controls: directory_controls.clone(),
        directory_up: directory_up.clone(),
        page_previous: page_previous.clone(),
        page_next: page_next.clone(),
        list: list.clone(),
        list_scroll: list_scroll.clone(),
        rows: RefCell::new(Vec::new()),
        status,
        tree: RefCell::new(None),
        collapsed: RefCell::new(HashSet::new()),
        browse: RefCell::new(None),
        expanding: RefCell::new(None),
        page: Cell::new(0),
        generation: Cell::new(0),
        request: Cell::new(0),
        busy: Cell::new(false),
        polling: Cell::new(false),
        root_generation: Cell::new(0),
        work: RefCell::new(Vec::new()),
        selected: RefCell::new(None),
        search_project: search_project.clone(),
        reveal: reveal.clone(),
        reveal_request: Rc::default(),
        paused: Cell::new(false),
        root_path: RefCell::new(PathBuf::new()),
        setting_path: Cell::new(false),
        cancel: RefCell::new(Arc::new(AtomicBool::new(false))),
        recent: RefCell::new(None),
        remember_choice: Cell::new(false),
    });
    #[cfg(windows)]
    {
        let terminal =
            gtk::Button::with_label(ui.lang.text("Im Terminal öffnen", "Open in Terminal"));
        let weak = Rc::downgrade(&state);
        terminal.connect_clicked(move |_| {
            let Some(state) = weak.upgrade() else { return };
            let path = state.root_path.borrow().clone();
            if !path.is_absolute() {
                if let Some(ui) = state.ui.upgrade() {
                    state.status.set_text(ui.lang.text(
                        "Zuerst einen Projektordner wählen.",
                        "Choose a project folder first.",
                    ));
                }
                return;
            }
            let owner = Rc::downgrade(&state);
            support::background(
                move || super::file_manager::terminal(&path),
                move |result| {
                    if let (Err(error), Some(state)) = (result, owner.upgrade()) {
                        state.status.set_text(&error);
                    }
                },
            );
        });
        root.insert_child_after(&terminal, Some(&reveal));
    }
    let weak = Rc::downgrade(&state);
    let recent = recent_projects::Menu::new(
        ui,
        &window,
        Rc::new(move |path| {
            if let Some(state) = weak.upgrade() {
                if let Some(ui) = state.ui.upgrade() {
                    super::chrome::open_project(&ui, path);
                }
            }
        }),
    );
    root.insert_child_after(&recent.button, Some(&line));
    *state.recent.borrow_mut() = Some(recent);
    let weak = Rc::downgrade(&state);
    path.connect_activate(move |entry| {
        if let Some(state) = weak.upgrade() {
            // Ein angezeigter RawPath wird beim Bestätigen unverändert weitergereicht.
            let path = if display(&state.root_path.borrow()) == entry.text().as_str() {
                state.root_path.borrow().clone()
            } else {
                PathBuf::from(entry.text().as_str())
            };
            state.choose_root(path);
        }
    });
    let weak = Rc::downgrade(&state);
    path.connect_changed(move |entry| {
        if let Some(s) = weak.upgrade() {
            if !s.setting_path.get() {
                s.set_root(PathBuf::from(entry.text().as_str()));
            }
        }
    });
    let weak = Rc::downgrade(&state);
    hidden.connect_toggled(move |_| {
        if let Some(s) = weak.upgrade() {
            s.browse.borrow_mut().take();
            s.page.set(0);
            s.paused.set(false);
            s.invalidate();
            s.refresh();
        }
    });
    let weak = Rc::downgrade(&state);
    filter.connect_changed(move |_| {
        if let Some(s) = weak.upgrade() {
            s.page.set(0);
            s.generation.set(s.generation.get() + 1);
            s.render();
        }
    });
    let weak = Rc::downgrade(&state);
    directory_up.connect_clicked(move |_| {
        if let Some(state) = weak.upgrade() {
            state.parent_directory();
        }
    });
    for (button, next) in [(&page_previous, false), (&page_next, true)] {
        let weak = Rc::downgrade(&state);
        button.connect_clicked(move |_| {
            if let Some(state) = weak.upgrade() {
                state.change_page(next);
            }
        });
    }
    let weak = Rc::downgrade(&state);
    refresh.connect_clicked(move |_| {
        if let Some(s) = weak.upgrade() {
            s.paused.set(false);
            s.refresh();
        }
    });
    let weak = Rc::downgrade(&state);
    cancel.connect_clicked(move |_| {
        if let Some(s) = weak.upgrade() {
            s.remember_choice.set(false);
            s.paused.set(true);
            s.invalidate();
            if let Some(ui) = s.ui.upgrade() {
                s.status.set_text(ui.lang.text(
                    "Scan abgebrochen. Mit Aktualisieren fortsetzen.",
                    "Scan cancelled. Use Refresh to resume.",
                ));
            }
        }
    });
    let weak = Rc::downgrade(&state);
    choose.connect_clicked(move |_| {
        let Some(s) = weak.upgrade() else { return };
        let Some(ui) = s.ui.upgrade() else { return };
        let chooser = gtk::FileChooserNative::new(
            Some(ui.lang.text("Projekt wählen", "Choose project")),
            Some(&s.window),
            gtk::FileChooserAction::SelectFolder,
            Some(ui.lang.text("Öffnen", "Open")),
            Some(ui.lang.text("Abbrechen", "Cancel")),
        );
        let weak = Rc::downgrade(&s);
        chooser.connect_response(move |chooser, response| {
            if response == gtk::ResponseType::Accept {
                if let (Some(s), Some(path)) =
                    (weak.upgrade(), chooser.file().and_then(|f| f.path()))
                {
                    if s.window.is_visible()
                        && s.ui.upgrade().is_some_and(|ui| ui.window.is_visible())
                    {
                        if let Some(ui) = s.ui.upgrade() {
                            super::chrome::open_project(&ui, path);
                        }
                    }
                }
            }
            chooser.destroy();
        });
        chooser.show();
    });
    let weak = Rc::downgrade(&state);
    reveal.connect_clicked(move |_| {
        if let Some(state) = weak.upgrade() {
            state.reveal_root();
        }
    });
    let weak = Rc::downgrade(&state);
    search_project.connect_clicked(move |_| {
        if let Some(state) = weak.upgrade() {
            if let Some(ui) = state.ui.upgrade() {
                ui.scope.set_selected(3);
                search(&ui);
            }
        }
    });
    let weak = Rc::downgrade(&state);
    window.connect_hide(move |_| {
        if let Some(state) = weak.upgrade() {
            state.remember_choice.set(false);
            state.reveal_request.cancel();
            state
                .reveal
                .set_sensitive(state.selected.borrow().is_some());
            state.cancel.borrow().store(true, Ordering::Relaxed);
            state.request.set(state.request.get() + 1);
            state.generation.set(state.generation.get() + 1);
        }
    });
    *ui.project.borrow_mut() = Some(state.clone());
    super::chrome::sidebar(
        ui,
        super::chrome::SidebarWidgets {
            root: &root,
            path: &path,
            filter: &filter,
            hidden: &hidden,
            filter_status: &filter_status,
            directory_controls: &directory_controls,
            list: &list_scroll,
        },
    );
    state.start_polling();
    window.present();
    state
}

#[cfg(debug_assertions)]
fn click_button(widget: &gtk::Widget, label: &str) -> bool {
    if let Some(button) = widget.downcast_ref::<gtk::Button>() {
        if button.label().as_deref() == Some(label) {
            button.emit_clicked();
            return true;
        }
    }
    let mut child = widget.first_child();
    while let Some(item) = child {
        if click_button(&item, label) {
            return true;
        }
        child = item.next_sibling();
    }
    false
}
#[cfg(debug_assertions)]
pub(super) fn selftest(ui: Rc<Ui>) {
    let fixture = PathBuf::from(std::env::var_os("FASTRA_PROJECT_FIXTURE").unwrap());
    let state = open(&ui);
    support::test_size(&state.window);
    state
        .path
        .set_text(fixture.join("project").to_str().unwrap());
    let phase = Cell::new(0);
    let deadline = Instant::now();
    let original_count = ui.documents.borrow().len();
    gtk::glib::timeout_add_local(Duration::from_millis(50), move || {
        assert!(
            deadline.elapsed() < Duration::from_secs(30),
            "project timeout phase{} {}",
            phase.get(),
            state.status.text()
        );
        if state.busy.get() || state.tree.borrow().is_none() {
            return gtk::glib::ControlFlow::Continue;
        }
        let target = state
            .tree
            .borrow()
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .find(|e| e.relative == Path::new("folder/target.txt"))
            .unwrap()
            .clone();
        match phase.get() {
            0 => {
                assert_eq!(state.tree.borrow().as_ref().unwrap().entries.len(), 5);
                state.filter.set_text("target.txt");
                let row = state
                    .list
                    .first_child()
                    .unwrap()
                    .downcast::<gtk::ListBoxRow>()
                    .unwrap();
                row.child()
                    .unwrap()
                    .downcast::<gtk::Button>()
                    .unwrap()
                    .emit_clicked();
                state.generation.set(state.generation.get() + 1);
                phase.set(1);
            }
            1 => {
                if deadline.elapsed() < Duration::from_millis(600) {
                    return gtk::glib::ControlFlow::Continue;
                }
                assert_eq!(
                    ui.documents.borrow().len(),
                    original_count,
                    "stale project load must not open tab"
                );
                state.open_entry(&target);
                phase.set(2);
            }
            2 => {
                if ui.active().and_then(|doc| doc.disk_path()).as_ref()
                    != Some(&fixture.join("project/folder/target.txt"))
                {
                    return gtk::glib::ControlFlow::Continue;
                }
                assert_eq!(
                    ui.documents.borrow().len(),
                    original_count,
                    "pristine scratch reused"
                );
                assert_eq!(
                    super::buffer_text(&ui.active().unwrap().buffer),
                    "target café\r\n"
                );
                state.filter.set_text("");
                state.hidden.set_active(true);
                phase.set(3);
            }
            3 => {
                assert_eq!(state.tree.borrow().as_ref().unwrap().entries.len(), 6);
                let directory = state
                    .list
                    .first_child()
                    .unwrap()
                    .downcast::<gtk::ListBoxRow>()
                    .unwrap()
                    .child()
                    .unwrap()
                    .downcast::<gtk::Button>()
                    .unwrap();
                assert!(state.collapsed.borrow().contains(Path::new("folder")));
                directory.emit_clicked();
                assert!(!state.collapsed.borrow().contains(Path::new("folder")));
                directory.emit_clicked();
                assert!(state.collapsed.borrow().contains(Path::new("folder")));
                click_button(
                    state.window.upcast_ref(),
                    ui.lang.text("Abbrechen", "Cancel"),
                );
                assert!(state.paused.get());
                assert!(state.tree.borrow().is_none());
                click_button(
                    state.window.upcast_ref(),
                    ui.lang.text("Aktualisieren", "Refresh"),
                );
                assert!(!state.paused.get());
                phase.set(4);
            }
            4 => {
                support::finish(state.window.clone(), ui.clone(), "project");
                return gtk::glib::ControlFlow::Break;
            }
            _ => unreachable!(),
        }
        gtk::glib::ControlFlow::Continue
    });
}

#[cfg(all(debug_assertions, unix))]
mod scope_test;
#[cfg(all(debug_assertions, unix))]
pub(super) fn scope_selftest(ui: Rc<Ui>) {
    scope_test::run(ui);
}

pub(super) fn toggle_hidden(ui: &Ui) -> bool {
    let Some(state) = ui.project.borrow().clone() else {
        return false;
    };
    if state.root_path.borrow().as_os_str().is_empty() {
        return false;
    }
    state.hidden.set_active(!state.hidden.is_active());
    true
}

pub(super) fn current_binding(ui: &Rc<Ui>) -> Option<Binding> {
    ui.project
        .borrow()
        .as_ref()
        .and_then(|state| state.binding())
}

#[cfg(all(debug_assertions, unix))]
pub(super) fn recent_selftest(ui: Rc<Ui>) {
    recent_projects::selftest(ui);
}

pub(super) fn context_id(ui: &Rc<Ui>) -> Option<String> {
    ui.project.borrow().as_ref().map(|state| {
        format!(
            "project-{:x}-{}",
            Rc::as_ptr(state) as usize,
            state.root_generation.get()
        )
    })
}

#[cfg(all(test, unix))]
mod tests {
    #[test]
    fn displayed_raw_paths_keep_literal_escape_names_distinct() {
        use std::os::unix::ffi::OsStrExt;
        let invalid = std::path::Path::new(std::ffi::OsStr::from_bytes(b"pair-\xff"));
        let literal = std::path::Path::new(r"pair-\xff");
        assert_ne!(super::display(invalid), super::display(literal));
        assert_eq!(super::display(std::path::Path::new("café/雪")), "café/雪");
        assert_eq!(
            super::display(std::path::Path::new("line\nname")),
            r"line\nname"
        );
    }

    use super::*;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::ffi::OsStringExt;
    #[test]
    fn raw_paths_hidden_special_and_cancel() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("folder")).unwrap();
        fs::write(dir.path().join("folder/a"), "x").unwrap();
        fs::write(dir.path().join(".gitignore"), "h").unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        fs::write(dir.path().join(".git/index"), "admin").unwrap();
        fs::write(dir.path().join("folder/.git"), "gitdir: ../.git").unwrap();
        let raw = std::ffi::OsString::from_vec(vec![b'x', 0xff]);
        fs::write(dir.path().join(&raw), "raw").unwrap();
        std::os::unix::fs::symlink("/", dir.path().join("escape")).unwrap();
        let cancel = AtomicBool::new(false);
        let tree = scan(dir.path(), false, &cancel).unwrap();
        assert_eq!(tree.entries.len(), 4);
        assert!(tree
            .entries
            .iter()
            .any(|e| e.relative.as_os_str() == raw.as_os_str()));
        assert!(
            !tree
                .entries
                .iter()
                .find(|e| e.relative == Path::new("escape"))
                .unwrap()
                .openable
        );
        let visible = scan(dir.path(), true, &cancel).unwrap();
        assert_eq!(visible.entries.len(), 8);
        assert!(visible
            .entries
            .iter()
            .any(|entry| entry.relative == Path::new(".gitignore")));
        assert!(visible
            .entries
            .iter()
            .any(|entry| entry.relative == Path::new(".git/index")));
        assert!(visible
            .entries
            .iter()
            .any(|entry| entry.relative == Path::new("folder/.git")));
        cancel.store(true, Ordering::Relaxed);
        assert!(scan(dir.path(), true, &cancel).is_err());
    }
    #[test]
    fn opened_branches_keep_root_files_and_skip_closed_directories() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join(".git/objects")).unwrap();
        fs::write(dir.path().join(".gitignore"), "target").unwrap();
        fs::write(dir.path().join(".git/config"), "metadata").unwrap();
        fs::write(dir.path().join(".git/objects/unopened"), "blob").unwrap();
        let open = HashSet::from([PathBuf::from(".git")]);
        let tree =
            scan_directories(dir.path(), true, &AtomicBool::new(false), Some(&open)).unwrap();
        assert_eq!(tree.opened, open);
        let entries = tree
            .entries
            .iter()
            .map(|item| item.relative.as_path())
            .collect::<HashSet<_>>();
        assert_eq!(
            entries,
            HashSet::from([
                Path::new(".git"),
                Path::new(".gitignore"),
                Path::new(".git/config"),
                Path::new(".git/objects"),
            ])
        );
    }
    #[test]
    fn bounds_stop_before_partial_tree_is_exposed() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..=MAX_ENTRIES {
            fs::write(dir.path().join(i.to_string()), []).unwrap();
        }
        assert!(scan(dir.path(), true, &AtomicBool::new(false)).is_err());
        let (tree, _) = read_view_tree(
            dir.path(),
            false,
            &Arc::new(AtomicBool::new(false)),
            None,
            &HashSet::new(),
            None,
            None,
        )
        .unwrap();
        assert_eq!(tree.branch_limit, Some(TreeLimit::Entries));
        assert_eq!(tree.entries.len(), MAX_ENTRIES + 1);
        assert!(tree
            .direct
            .is_some_and(|directory| directory.issue.is_none()));
        let root = RootBinding {
            path: tree.root,
            identity: tree.identity,
        };
        root.validate().unwrap();
    }
    #[test]
    fn large_visible_tree_starts_with_verified_root_and_nearby_entries() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("sources");
        fs::create_dir(&folder).unwrap();
        fs::write(dir.path().join("root.txt"), b"open").unwrap();
        for i in 0..=MAX_ENTRIES {
            fs::write(folder.join(i.to_string()), []).unwrap();
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let (tree, _) = read_view_tree(
            dir.path(),
            false,
            &cancel,
            None,
            &HashSet::new(),
            None,
            None,
        )
        .unwrap();
        assert_eq!(tree.branch_limit, Some(TreeLimit::Entries));
        assert_eq!(
            tree.entries
                .iter()
                .map(|entry| entry.relative.as_path())
                .collect::<Vec<_>>(),
            [Path::new("sources"), Path::new("root.txt")]
        );
        let root = RootBinding {
            path: tree.root,
            identity: tree.identity,
        };
        let expanded = HashSet::from([PathBuf::from("sources")]);
        assert!(matches!(
            read_view_tree(
                dir.path(),
                false,
                &cancel,
                Some((root.clone(), TreeLimit::Entries)),
                &expanded,
                None,
                None
            ),
            Err(TreeError::Limit(TreeLimit::Entries))
        ));
        let target = OpenDirectory {
            root: root.clone(),
            ancestors: vec![tree.entries[0].clone()],
        };
        let (direct, _) = read_view_tree(
            dir.path(),
            false,
            &cancel,
            Some((root.clone(), TreeLimit::Entries)),
            &expanded,
            None,
            Some(&target),
        )
        .unwrap();
        assert_eq!(direct.direct.unwrap().relative, Path::new("sources"));
        assert_eq!(direct.entries.len(), MAX_ENTRIES + 1);
        assert!(direct
            .entries
            .iter()
            .all(|entry| entry.relative.starts_with("sources")));
        assert_eq!(direct.root, root.path);
        root.validate().unwrap();
    }
    #[test]
    fn direct_limit_or_replaced_child_keeps_the_root_binding_and_hides_unchecked_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let child = path.join("folder");
        fs::create_dir(&child).unwrap();
        let entry = Entry::new("folder".into(), 0, &child.metadata().unwrap());
        let (root, root_file) = open_project_root(path).unwrap();
        let cancel = AtomicBool::new(false);
        for i in 0..=MAX_DIRECT_ENTRIES {
            fs::write(child.join(i.to_string()), []).unwrap();
        }
        let tree = scan_direct_index(
            &root,
            &root_file,
            std::slice::from_ref(&entry),
            false,
            &cancel,
        )
        .unwrap();
        assert_eq!(tree.direct.unwrap().issue, Some(DirectIssue::Size));
        assert!(tree.entries.is_empty());

        fs::rename(&child, path.join("old")).unwrap();
        fs::create_dir(&child).unwrap();
        fs::write(child.join("replacement.txt"), []).unwrap();
        let tree = scan_direct_index(&root, &root_file, &[entry], false, &cancel).unwrap();
        assert!(matches!(
            tree.direct.unwrap().issue,
            Some(DirectIssue::Unreadable(_))
        ));
        assert!(tree.entries.is_empty());
        root.validate().unwrap();
    }
    #[test]
    fn stale_file_and_root_cannot_validate_a_loaded_tab() {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("project");
        fs::create_dir(&root).unwrap();
        let path = root.join("a");
        fs::write(&path, "first").unwrap();
        let tree = scan(&root, true, &AtomicBool::new(false)).unwrap();
        let expected = tree.entries[0].identity;
        let loaded =
            super::super::viewer::Loaded::Editor(super::super::loader::read(&path).unwrap());
        assert!(validate_loaded(
            &root,
            tree.identity,
            &path,
            expected,
            &loaded
        ));
        fs::write(root.join("replacement"), "other").unwrap();
        fs::rename(root.join("replacement"), &path).unwrap();
        assert!(!validate_loaded(
            &root,
            tree.identity,
            &path,
            expected,
            &loaded
        ));
        fs::rename(&root, parent.path().join("renamed")).unwrap();
        fs::create_dir(&root).unwrap();
        fs::write(&path, "first").unwrap();
        assert!(!validate_loaded(
            &root,
            tree.identity,
            &path,
            expected,
            &loaded
        ));
    }
    #[test]
    fn git_tree_data_colors_tracked_ignored_and_subfolders_including_repo_subdirectory() {
        let Some(git) = support::find_program("git") else {
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let run = |args: &[&str]| {
            let status = std::process::Command::new(&git)
                .current_dir(root)
                .args(args)
                .env("GIT_AUTHOR_NAME", "Test")
                .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
                .env("GIT_COMMITTER_NAME", "Test")
                .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
                .status()
                .unwrap();
            assert!(status.success(), "git {:?} failed", args);
        };
        run(&["init", "-q", "-b", "main"]);
        fs::write(root.join(".gitignore"), "*.log\nbuild/\n").unwrap();
        fs::create_dir_all(root.join("sub/inner")).unwrap();
        fs::create_dir_all(root.join("build/nested")).unwrap();
        fs::write(root.join("sub/clean.txt"), "ok\n").unwrap();
        fs::write(root.join("sub/inner/mod.txt"), "v1\n").unwrap();
        run(&["add", ".gitignore", "sub/clean.txt", "sub/inner/mod.txt"]);
        run(&["commit", "-q", "-m", "init"]);

        fs::write(root.join("sub/inner/mod.txt"), "v2\n").unwrap();
        fs::write(root.join("sub/skip.log"), "ignored\n").unwrap();
        fs::write(root.join("build/nested/art.o"), "ignored\n").unwrap();

        let cancel = Arc::new(AtomicBool::new(false));
        let (mut tree, outcome) =
            read_view_tree(root, false, &cancel, None, &HashSet::new(), None, None).unwrap();
        merge_tree_git(&mut tree, outcome, None);
        let git_data = tree.git.as_ref().expect("git tree data");
        use fastra_git::{TreeGitRowStyle::*, TreeGitState::*};
        assert_eq!(
            git_data.row_style(Path::new("sub/clean.txt"), false),
            Normal
        );
        assert_eq!(
            git_data.row_style(Path::new("sub/inner/mod.txt"), false),
            State(Modified)
        );
        assert_eq!(
            git_data.row_style(Path::new("sub/inner"), true),
            State(Modified)
        );
        assert_eq!(git_data.row_style(Path::new("sub"), true), State(Modified));
        assert_eq!(
            git_data.row_style(Path::new("sub/skip.log"), false),
            Ignored
        );
        assert_eq!(git_data.row_style(Path::new("build"), true), Ignored);
        assert_eq!(
            git_data.row_style(Path::new("build/nested/art.o"), false),
            Ignored
        );

        // Transienter Fehler behält den letzten gültigen Git-Stand derselben Wurzel (kein Flackern).
        let previous = tree;
        let mut transient_tree = Tree {
            root: previous.root.clone(),
            identity: previous.identity,
            entries: previous.entries.clone(),
            issues: Vec::new(),
            branch_limit: None,
            opened: HashSet::new(),
            direct: None,
            git: None,
        };
        merge_tree_git(
            &mut transient_tree,
            TreeGitOutcome::TransientError,
            Some(&previous),
        );
        assert_eq!(transient_tree.git, previous.git);

        // Auch beim Öffnen eines Unterordners des Repos bleiben Status und Ignore korrekt.
        let (mut sub_tree, sub_outcome) = read_view_tree(
            &root.join("sub"),
            false,
            &cancel,
            None,
            &HashSet::new(),
            None,
            None,
        )
        .unwrap();
        merge_tree_git(&mut sub_tree, sub_outcome, None);
        let sub_git = sub_tree.git.as_ref().expect("sub git tree data");
        assert_eq!(sub_git.row_style(Path::new("clean.txt"), false), Normal);
        assert_eq!(sub_git.row_style(Path::new("inner"), true), State(Modified));
        assert_eq!(
            sub_git.row_style(Path::new("inner/mod.txt"), false),
            State(Modified)
        );
        assert_eq!(sub_git.row_style(Path::new("skip.log"), false), Ignored);
    }
}

#[cfg(all(test, unix))]
mod runtime_policy_tests {
    #[test]
    fn native_overlay_project_tree_is_not_partial() {
        if std::env::var("FASTRA_POLICY_TEST_CASE").as_deref() != Ok("overlay") {
            return;
        }
        let error = super::scan(
            std::path::Path::new("/usr/bin"),
            false,
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap_err();
        assert!(error.contains("runtime shadows"), "{error}");
        assert!(super::scan(
            std::path::Path::new("/usr/share/zoneinfo/Etc"),
            false,
            &std::sync::atomic::AtomicBool::new(false)
        )
        .is_ok());
    }
}

pub(crate) fn requested_path(ui: &Ui) -> Option<PathBuf> {
    ui.project.borrow().as_ref().and_then(|state| {
        if let Some(selected) = state.selected.borrow().as_ref() {
            return Some(selected.path.clone());
        }
        let path = state.root_path.borrow().clone();
        if path.as_os_str().is_empty() {
            None
        } else if path.is_absolute() {
            Some(path)
        } else {
            std::env::current_dir().ok().map(|root| root.join(path))
        }
    })
}

#[cfg(all(test, windows))]
#[test]
fn project_search_and_git_use_the_same_drive_path() {
    let dir = tempfile::tempdir_in(".").unwrap();
    let raw = fs::canonicalize(dir.path()).unwrap();
    let (root, _) = open_project_root(&raw).unwrap();
    let file = root.path.join("Method.4dm");
    fs::write(&file, "Test").unwrap();
    let cancel = fastra_core::Cancellation::default();
    let snapshot = fastra_io::Snapshot::read(&file, &cancel).unwrap();
    assert_eq!(
        snapshot.path().strip_prefix(&root.path).unwrap(),
        Path::new("Method.4dm")
    );

    let git = fastra_git::Git::from_system().expect("Git für den Projektpfadtest");
    let policy = fastra_process::Policy::default();
    let token = fastra_process::Cancellation::default();
    let result = std::process::Command::new(git.executable())
        .current_dir(&root.path)
        .args(["init", "--quiet"])
        .status()
        .unwrap();
    assert!(result.success());
    let repo = git.discover(&root.path, policy, &token).unwrap();
    assert_eq!(repo.root(), &root.path);
    assert_eq!(root.path.strip_prefix(repo.root()).unwrap(), Path::new(""));
}
