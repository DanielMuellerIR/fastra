pub(super) mod player;
use fastra_core::{
    commit_review::{self as model, FilePair, Manifest},
    local_control::Failure,
    Cancellation,
};
use fastra_git::{CommitChanges, HistoricalBlob, HistoricalChange, HistoricalPair, Policy};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

pub(super) struct Pair {
    pub change: usize,
    pub text: [Arc<str>; 2],
}

pub(super) struct Package {
    pub manifest: Manifest,
    pub changes: CommitChanges,
    pub pairs: Vec<Pair>,
}

fn policy() -> Policy {
    Policy {
        stdout_bytes: 1024 * 1024,
        stderr_bytes: 64 * 1024,
        timeout: Duration::from_secs(5),
        ..Default::default()
    }
}

fn git_failure(error: fastra_git::Error) -> Failure {
    Failure::new(match error {
        fastra_git::Error::Cancelled(_) => "interrupted",
        fastra_git::Error::StaleRepository | fastra_git::Error::NotRepository(_) => {
            "reviewRepository"
        }
        fastra_git::Error::InvalidInput("review parent") => "reviewParent",
        fastra_git::Error::HistoricalBlobTooLarge { .. }
        | fastra_git::Error::OutputLimit(_) => "reviewLimit",
        _ => "reviewSource",
    })
}

fn same_path(expected: Option<&model::Source>, mode: &str, path: &fastra_git::RepoPath) -> bool {
    match expected {
        Some(source) => {
            matches!(mode, "100644" | "100755") && source.path.as_bytes() == path.bytes()
        }
        None => mode == "000000",
    }
}

fn matching(target: &FilePair, change: &HistoricalChange) -> bool {
    same_path(target.old.as_ref(), &change.old_mode, &change.old_path)
        && same_path(target.new.as_ref(), &change.new_mode, &change.new_path)
}

fn source_text(blob: &HistoricalBlob) -> Result<Arc<str>, Failure> {
    if blob.bytes.len() > model::MAX_BLOB_BYTES {
        return Err(Failure::new("reviewLimit"));
    }
    let text = blob.text().ok_or_else(|| Failure::new("reviewSource"))?;
    Ok(Arc::from(text.strip_prefix('\u{feff}').unwrap_or(text)))
}

fn validate(blob: &HistoricalBlob, expected: Option<&model::Source>) -> Result<Arc<str>, Failure> {
    let text = source_text(blob)?;
    match expected {
        Some(source) => {
            if blob.oid.as_ref() != Some(&source.blob_oid)
                || format!("{:x}", Sha256::digest(&blob.bytes)) != source.sha256
            {
                return Err(Failure::new("stale"));
            }
        }
        None if blob.oid.is_none() && blob.bytes.is_empty() => {}
        None => return Err(Failure::new("reviewSource")),
    }
    Ok(text)
}

impl Package {
    pub fn load(path: &Path, git: PathBuf, cancel: &Cancellation) -> Result<Self, Failure> {
        use fastra_io::code_explanation::{read_package_manifest, Error as ReadError};
        let raw =
            read_package_manifest(path, model::MAX_MANIFEST_BYTES, cancel).map_err(|error| {
                Failure::new(match error {
                    ReadError::Limit => "reviewLimit",
                    ReadError::Cancelled => "interrupted",
                    ReadError::Changed => "stale",
                    _ => "invalidReview",
                })
            })?;
        let manifest = Manifest::parse(&raw)?;
        let expected = &manifest.repository;
        let work_tree = Path::new(&expected.work_tree);
        let token = fastra_git::Cancellation::from_shared_flag(cancel.shared_flag());
        let repo = fastra_git::Git::new(git)
            .and_then(|git| git.discover(work_tree, policy(), &token))
            .map_err(|error| match error {
                fastra_git::Error::Cancelled(_) => Failure::new("interrupted"),
                _ => Failure::new("reviewRepository"),
            })?;
        let bound = || -> Result<(), Failure> {
            let (git_dir, (device, inode), format) = repo
                .review_identity(policy(), &token)
                .map_err(git_failure)?;
            if repo.root() == work_tree
                && git_dir == Path::new(&expected.git_directory)
                && device.to_string() == expected.device
                && inode.to_string() == expected.inode
                && format == expected.object_format
            {
                Ok(())
            } else {
                Err(Failure::new("reviewRepository"))
            }
        };
        bound()?;
        let changes = repo
            .review_changes(
                &manifest.commit_oid,
                manifest.parent_oid.as_deref(),
                policy(),
                &token,
            )
            .map_err(git_failure)?;
        if changes.changes().len() > model::MAX_CHANGED_FILES {
            return Err(Failure::new("reviewLimit"));
        }
        let mut total = 0;
        let mut pairs = Vec::with_capacity(manifest.files.len());
        for target in &manifest.files {
            let change = changes
                .changes()
                .iter()
                .position(|change| matching(target, change))
                .ok_or_else(|| Failure::new("reviewSource"))?;
            let pair = changes
                .pair(change, policy(), &token)
                .map_err(git_failure)?;
            total += pair.before.bytes.len() + pair.after.bytes.len();
            if total > model::MAX_TOTAL_BYTES {
                return Err(Failure::new("reviewLimit"));
            }
            pairs.push(Pair {
                change,
                text: [
                    validate(&pair.before, target.old.as_ref())?,
                    validate(&pair.after, target.new.as_ref())?,
                ],
            });
        }
        for finding in &manifest.findings {
            finding
                .selection()
                .validate(&pairs[finding.file].text[finding.side.index()], cancel)?;
        }
        bound()?;
        Ok(Self {
            manifest,
            changes,
            pairs,
        })
    }

    pub fn text_for_change(
        &self,
        index: usize,
        token: &fastra_git::Cancellation,
    ) -> Result<[Arc<str>; 2], Failure> {
        if let Some(pair) = self.pairs.iter().find(|pair| pair.change == index) {
            return Ok(pair.text.clone());
        }
        let HistoricalPair { before, after, .. } = self
            .changes
            .pair(index, policy(), token)
            .map_err(git_failure)?;
        Ok([source_text(&before)?, source_text(&after)?])
    }

    pub fn focused_text(&self, index: usize) -> Option<&str> {
        let finding = self.manifest.findings.get(index)?;
        let pair = self.pairs.get(finding.file)?;
        Some(&pair.text[finding.side.index()])
    }
}
