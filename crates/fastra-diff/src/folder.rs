//! Lesender Ordnervergleich: rohe relative Pfade, gestreamte Inhalte, abschließende Validierung.
use crate::{Cancellation, Error};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};
#[cfg(target_os = "linux")]
mod unix;
#[cfg(windows)]
mod windows;
#[cfg(target_os = "linux")]
use unix::*;
#[cfg(windows)]
use windows::*;
#[derive(Debug, Clone, Copy)]
pub struct FolderLimits {
    pub max_entries: usize,
    pub max_visited: usize,
    pub max_depth: usize,
    pub max_path_bytes: usize,
    pub max_file_bytes: u64,
    pub max_total_bytes: u64,
    pub max_memory_bytes: usize,
    pub include_hidden: bool,
}
impl Default for FolderLimits {
    fn default() -> Self {
        Self {
            max_entries: 20_000,
            max_visited: 100_000,
            max_depth: 64,
            max_path_bytes: 4096,
            max_file_bytes: 256 * 1024 * 1024,
            max_total_bytes: 2 * 1024 * 1024 * 1024,
            max_memory_bytes: 128 * 1024 * 1024,
            include_hidden: false,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    OnlyLeft,
    OnlyRight,
    Identical,
    Different,
    Unavailable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentKind {
    Directory,
    Text,
    BinaryOrNonUtf8,
    Special,
    Unknown,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderRow {
    pub relative_path: PathBuf,
    pub right_relative_path: Option<PathBuf>,
    pub status: Status,
    pub kind: ContentKind,
    pub issue: Option<String>,
}
impl FolderRow {
    pub fn right_path(&self) -> &Path {
        self.right_relative_path
            .as_deref()
            .unwrap_or(&self.relative_path)
    }
}
#[derive(Debug)]
pub struct FolderResult {
    pub left_root: PathBuf,
    pub right_root: PathBuf,
    pub rows: Vec<FolderRow>,
    pub issues: Vec<String>,
    pub bytes_read: u64,
}
impl FolderResult {
    pub fn complete(&self) -> bool {
        self.issues.is_empty() && !self.rows.iter().any(|r| r.status == Status::Unavailable)
    }
}
struct Entry {
    path: PathBuf,
    version: Option<Version>,
    issue: Option<String>,
}
struct Tree {
    root: PathBuf,
    handle: File,
    version: Version,
    entries: BTreeMap<Key, Entry>,
}
struct ScanBudget {
    visited: usize,
    entries: usize,
    memory: usize,
}
fn io(error: std::io::Error) -> Error {
    Error::Io(error.to_string())
}
fn hash(
    tree: &Tree,
    entry: &Entry,
    limits: FolderLimits,
    cancel: &Cancellation,
    total: &mut u64,
) -> Result<([u8; 32], ContentKind), Error> {
    cancel.check()?;
    let expected = entry.version.as_ref().ok_or(Error::Stale)?;
    let mut file = open_entry(tree, &entry.path, false)?;
    if &version(&file)? != expected {
        return Err(Error::Stale);
    }
    if expected.len > limits.max_file_bytes {
        return Err(Error::Limit("folder file bytes"));
    }
    let mut digest = Sha256::new();
    let mut read_total = 0u64;
    let mut buffer = [0u8; 65536];
    let mut binary = false;
    let mut carry = Vec::new();
    loop {
        cancel.check()?;
        let count = file.read(&mut buffer).map_err(io)?;
        if count == 0 {
            break;
        }
        *total = total
            .checked_add(count as u64)
            .ok_or(Error::Limit("folder total bytes"))?;
        read_total += count as u64;
        if read_total > expected.len {
            return Err(Error::Stale);
        }
        if *total > limits.max_total_bytes || read_total > limits.max_file_bytes {
            return Err(Error::Limit("folder read bytes"));
        }
        digest.update(&buffer[..count]);
        if !binary {
            binary = buffer[..count].contains(&0);
            carry.extend_from_slice(&buffer[..count]);
            if let Err(error) = std::str::from_utf8(&carry) {
                if error.error_len().is_some() {
                    binary = true;
                    carry.clear();
                } else {
                    carry.drain(..error.valid_up_to());
                }
            } else {
                carry.clear();
            }
        }
    }
    if &version(&file)? != expected || read_total != expected.len {
        return Err(Error::Stale);
    }
    Ok((
        digest.finalize().into(),
        if binary || !carry.is_empty() {
            ContentKind::BinaryOrNonUtf8
        } else {
            ContentKind::Text
        },
    ))
}
pub fn compare_folders(
    left: &Path,
    right: &Path,
    limits: FolderLimits,
    cancel: &Cancellation,
) -> Result<FolderResult, Error> {
    compare_internal(left, right, limits, cancel, || {})
}
fn compare_internal(
    left: &Path,
    right: &Path,
    limits: FolderLimits,
    cancel: &Cancellation,
    before_validation: impl FnOnce(),
) -> Result<FolderResult, Error> {
    let max = FolderLimits::default();
    if limits.max_entries > max.max_entries
        || limits.max_visited > max.max_visited
        || limits.max_depth > max.max_depth
        || limits.max_path_bytes > max.max_path_bytes
        || limits.max_file_bytes > max.max_file_bytes
        || limits.max_total_bytes > max.max_total_bytes
        || limits.max_memory_bytes > max.max_memory_bytes
    {
        return Err(Error::Limit("invalid folder limits"));
    }
    let mut budget = ScanBudget {
        visited: 0,
        entries: 0,
        memory: 0,
    };
    let a = scan(left, limits, cancel, &mut budget)?;
    let b = scan(right, limits, cancel, &mut budget)?;
    let keys: BTreeSet<_> = a.entries.keys().chain(b.entries.keys()).cloned().collect();
    let mut rows = Vec::with_capacity(keys.len());
    let mut bytes_read = 0;
    let mut issues = Vec::new();
    for entry_key in keys {
        cancel.check()?;
        let left = a.entries.get(&entry_key);
        let right = b.entries.get(&entry_key);
        let entry = left.or(right).ok_or(Error::Internal("folder key"))?;
        let mut row = FolderRow {
            relative_path: entry.path.clone(),
            right_relative_path: right
                .filter(|right| right.path != entry.path)
                .map(|right| right.path.clone()),
            status: Status::Unavailable,
            kind: ContentKind::Unknown,
            issue: None,
        };
        if let Some(issue) = left
            .and_then(|e| e.issue.clone())
            .or_else(|| right.and_then(|e| e.issue.clone()))
        {
            row.issue = Some(issue);
            row.kind = ContentKind::Special;
        } else if let (Some(left), Some(right)) = (left, right) {
            let l = left.version.as_ref().ok_or(Error::Stale)?;
            let r = right.version.as_ref().ok_or(Error::Stale)?;
            if l.dir() != r.dir() {
                row.status = Status::Different;
                row.issue = Some("file and directory at same relative path".into());
            } else if l.dir() {
                row.status = Status::Identical;
                row.kind = ContentKind::Directory;
            } else {
                match hash(&a, left, limits, cancel, &mut bytes_read)
                    .and_then(|x| hash(&b, right, limits, cancel, &mut bytes_read).map(|y| (x, y)))
                {
                    Ok((x, y)) => {
                        row.status = if x.0 == y.0 {
                            Status::Identical
                        } else {
                            Status::Different
                        };
                        row.kind = if x.1 == ContentKind::Text && y.1 == ContentKind::Text {
                            ContentKind::Text
                        } else {
                            ContentKind::BinaryOrNonUtf8
                        };
                    }
                    Err(Error::Cancelled) => return Err(Error::Cancelled),
                    Err(Error::Limit(reason)) => return Err(Error::Limit(reason)),
                    Err(error) => row.issue = Some(error.to_string()),
                }
            }
        } else {
            let missing_tree = if left.is_none() { &a } else { &b };
            let mut parent = entry.path.parent();
            let mut uncertain = false;
            while let Some(path) = parent {
                if path.as_os_str().is_empty() {
                    break;
                }
                if missing_tree
                    .entries
                    .get(&key(path))
                    .is_some_and(|e| e.issue.is_some())
                {
                    uncertain = true;
                    break;
                }
                parent = path.parent();
            }
            if uncertain {
                row.issue = Some("counterpart ancestor is unavailable".into());
                rows.push(row);
                continue;
            }
            row.status = if left.is_some() {
                Status::OnlyLeft
            } else {
                Status::OnlyRight
            };
            row.kind = if entry.version.as_ref().is_some_and(Version::dir) {
                ContentKind::Directory
            } else {
                ContentKind::Unknown
            };
        }
        rows.push(row);
    }
    before_validation();
    // Fehlende Einträge dürfen nach unvollständiger/veränderter Struktur nicht als sicher fehlen gelten.
    let mut tree_changed = false;
    let mut root_replaced = false;
    let mut changed = BTreeSet::new();
    for tree in [&a, &b] {
        cancel.check()?;
        let current_root = root_version(&tree.root);
        if current_root
            .as_ref()
            .is_none_or(|root| !same_identity(root, &tree.version) || !root.dir())
        {
            root_replaced = true;
        }
        if current_root.as_ref() != Some(&tree.version) {
            tree_changed = true;
            issues.push("comparison root changed".into());
        }
        for (key, entry) in &tree.entries {
            cancel.check()?;
            if let Some(expected) = &entry.version {
                let current =
                    open_entry(tree, &entry.path, expected.dir()).and_then(|file| version(&file));
                if current.as_ref().ok() != Some(expected) {
                    changed.insert(key.clone());
                    tree_changed |= expected.dir();
                }
            }
        }
    }
    for row in &mut rows {
        if root_replaced
            || changed.contains(&key(&row.relative_path))
            || tree_changed
                && (matches!(row.status, Status::OnlyLeft | Status::OnlyRight)
                    || row.kind == ContentKind::Directory)
        {
            row.status = Status::Unavailable;
            row.issue = Some("source changed during comparison".into());
        }
    }
    // Pro Kind nur seine Vorfahren besuchen: O(Einträge × Tiefe), kein quadratischer Rollup.
    let indexes: BTreeMap<Key, usize> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| (key(&row.relative_path), i))
        .collect();
    for index in (0..rows.len()).rev() {
        cancel.check()?;
        let state = rows[index].status;
        if state == Status::Identical {
            continue;
        }
        let mut parent = rows[index].relative_path.parent().map(Path::to_owned);
        while let Some(path) = parent {
            cancel.check()?;
            if path.as_os_str().is_empty() {
                break;
            }
            if let Some(&target) = indexes.get(&key(&path)) {
                if rows[target].kind == ContentKind::Directory {
                    if state == Status::Unavailable {
                        rows[target].status = Status::Unavailable;
                        rows[target]
                            .issue
                            .get_or_insert_with(|| "contains unavailable descendants".into());
                    } else if rows[target].status == Status::Identical {
                        rows[target].status = Status::Different;
                    }
                }
            }
            parent = path.parent().map(Path::to_owned);
        }
    }
    Ok(FolderResult {
        left_root: a.root,
        right_root: b.root,
        rows,
        issues,
        bytes_read,
    })
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::{
        ffi::{CString, OsString},
        fs,
        os::unix::ffi::{OsStrExt, OsStringExt},
    };
    fn pair() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let a = root.path().join("a");
        let b = root.path().join("b");
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        (root, a, b)
    }
    fn put(root: &Path, path: &str, bytes: &[u8]) {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    fn row<'a>(result: &'a FolderResult, path: &str) -> &'a FolderRow {
        result
            .rows
            .iter()
            .find(|r| r.relative_path == Path::new(path))
            .unwrap()
    }
    #[test]
    fn folders_compare_binary_missing_and_exact_relative_names_without_writes() {
        let (_root, a, b) = pair();
        put(&a, "same", b"same\r\n");
        put(&b, "same", b"same\r\n");
        put(&a, "dir/different", b"old");
        put(&b, "dir/different", b"new");
        put(&a, "left", b"left");
        put(&b, "right", b"right");
        put(&a, "binary", b"\0\xff");
        put(&b, "binary", b"\0\xfe");
        put(&a, ".hidden", b"left");
        put(&b, ".hidden", b"right");
        let result =
            compare_folders(&a, &b, FolderLimits::default(), &Cancellation::default()).unwrap();
        assert!(result.complete());
        assert_eq!(row(&result, "same").status, Status::Identical);
        assert_eq!(row(&result, "same").kind, ContentKind::Text);
        assert_eq!(row(&result, "dir").status, Status::Different);
        assert_eq!(row(&result, "left").status, Status::OnlyLeft);
        assert_eq!(row(&result, "right").status, Status::OnlyRight);
        assert_eq!(row(&result, "binary").kind, ContentKind::BinaryOrNonUtf8);
        assert_eq!(row(&result, "binary").status, Status::Different);
        assert!(!result
            .rows
            .iter()
            .any(|r| r.relative_path == Path::new(".hidden")));
        assert_eq!(fs::read(a.join("dir/different")).unwrap(), b"old");
    }
    #[test]
    fn byte_distinct_unicode_and_non_utf8_paths_stay_distinct() {
        let (_root, a, b) = pair();
        put(&a, "é", b"same");
        put(&b, "e\u{301}", b"same");
        let name = OsString::from_vec(b"raw\xff\nfile".to_vec());
        fs::write(a.join(&name), b"same").unwrap();
        fs::write(b.join(&name), b"same").unwrap();
        let result =
            compare_folders(&a, &b, FolderLimits::default(), &Cancellation::default()).unwrap();
        assert_eq!(result.rows.len(), 3);
        assert_eq!(row(&result, "é").status, Status::OnlyLeft);
        assert_eq!(row(&result, "e\u{301}").status, Status::OnlyRight);
        assert!(result
            .rows
            .iter()
            .any(|r| r.relative_path.as_os_str() == name && r.status == Status::Identical));
    }
    #[test]
    fn symlinks_and_fifos_are_unavailable_and_never_followed() {
        let (root, a, b) = pair();
        let foreign = root.path().join("foreign");
        fs::create_dir(&foreign).unwrap();
        put(&foreign, "secret", b"foreign");
        std::os::unix::fs::symlink(&foreign, a.join("dir")).unwrap();
        put(&b, "dir/secret", b"other");
        let fifo = CString::new(a.join("fifo").as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        let result =
            compare_folders(&a, &b, FolderLimits::default(), &Cancellation::default()).unwrap();
        assert!(!result.complete());
        assert_eq!(row(&result, "dir").status, Status::Unavailable);
        assert_eq!(row(&result, "dir/secret").status, Status::Unavailable);
        assert_eq!(row(&result, "fifo").status, Status::Unavailable);
        assert_eq!(fs::read(foreign.join("secret")).unwrap(), b"foreign");
    }
    #[test]
    fn directory_rollup_handles_interleaved_prefix_names() {
        let (_root, a, b) = pair();
        put(&a, "a/child", b"old");
        put(&b, "a/child", b"new");
        put(&a, "a!", b"same");
        put(&b, "a!", b"same");
        let result =
            compare_folders(&a, &b, FolderLimits::default(), &Cancellation::default()).unwrap();
        assert_eq!(row(&result, "a").status, Status::Different);
    }
    #[test]
    fn mutations_after_read_are_honest_and_do_not_assert_missing() {
        let (_root, a, b) = pair();
        put(&a, "same", b"same");
        put(&b, "same", b"same");
        put(&a, "left", b"left");
        let result = compare_internal(
            &a,
            &b,
            FolderLimits::default(),
            &Cancellation::default(),
            || {
                fs::write(b.join("same"), b"changed").unwrap();
                put(&b, "new-unenumerated", b"new");
            },
        )
        .unwrap();
        assert!(!result.complete());
        assert_eq!(row(&result, "same").status, Status::Unavailable);
        assert_eq!(row(&result, "left").status, Status::Unavailable);
    }
    #[test]
    fn utf8_detection_spans_chunks_without_misclassifying_unicode() {
        let (_root, a, b) = pair();
        let text = "a".repeat(65535) + "😀é";
        put(&a, "text", text.as_bytes());
        put(&b, "text", text.as_bytes());
        let result =
            compare_folders(&a, &b, FolderLimits::default(), &Cancellation::default()).unwrap();
        assert_eq!(row(&result, "text").kind, ContentKind::Text);
    }
    #[test]
    fn folder_limits_and_precancellation_never_return_partial_success() {
        let (_root, a, b) = pair();
        put(&a, "dir/x", b"12345");
        put(&b, "dir/x", b"12345");
        for limits in [
            FolderLimits {
                max_entries: 1,
                ..FolderLimits::default()
            },
            FolderLimits {
                max_total_bytes: 3,
                ..FolderLimits::default()
            },
            FolderLimits {
                max_file_bytes: 2,
                ..FolderLimits::default()
            },
            FolderLimits {
                max_depth: 0,
                ..FolderLimits::default()
            },
            FolderLimits {
                max_memory_bytes: 1,
                ..FolderLimits::default()
            },
        ] {
            assert!(matches!(
                compare_folders(&a, &b, limits, &Cancellation::default()),
                Err(Error::Limit(_))
            ));
        }
        let cancel = Cancellation::default();
        cancel.cancel();
        assert!(matches!(
            compare_folders(&a, &b, FolderLimits::default(), &cancel),
            Err(Error::Cancelled)
        ));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod replacement_tests {
    use super::*;
    use std::fs;
    #[test]
    fn replacing_a_root_invalidates_even_previously_equal_file_rows() {
        let fixture = tempfile::tempdir().unwrap();
        let a = fixture.path().join("a");
        let b = fixture.path().join("b");
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        fs::write(a.join("same"), b"old").unwrap();
        fs::write(b.join("same"), b"old").unwrap();
        let result = compare_internal(
            &a,
            &b,
            FolderLimits::default(),
            &Cancellation::default(),
            || {
                fs::rename(&b, fixture.path().join("previous")).unwrap();
                fs::create_dir(&b).unwrap();
                fs::write(b.join("same"), b"new").unwrap();
            },
        )
        .unwrap();
        assert!(!result.complete());
        assert!(result
            .rows
            .iter()
            .all(|row| row.status == Status::Unavailable));
    }
}
