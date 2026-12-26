//! Dateizugriff auf lokale, feste NTFS-Volumes unter Windows 11.
use fastra_core::{Cancellation, Preview};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    sync::Arc,
};

pub(crate) mod fs;
pub(crate) mod security;
mod transaction;
pub use transaction::{FileState, Phase, RecoveryFile, RecoveryPreview, Transaction};

#[path = "markdown_assets.rs"]
pub mod markdown_assets;
#[path = "save_target.rs"]
pub mod save_target;

use fs::{name, random_name, Directory, DirectoryBinding, Stamp};
const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_MANIFEST: usize = 16 * 1024 * 1024;
const MAX_FILES: usize = 10_000;
pub const MAX_READ_BASIS_FILES: usize = 20_000;
const MAX_TRANSACTION_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Core(fastra_core::Error),
    Stale,
    InvalidPath,
    UnsafePath,
    SharingViolation,
    UnsupportedFilesystem,
    UnsupportedMetadata,
    UnsupportedEncoding,
    Encoding(fastra_core::encoding::EncodingError),
    InvalidJournal,
    Limit,
    RecoveryRequired(PathBuf),
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        use windows_sys::Win32::Foundation::{ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION};
        match error.raw_os_error().map(|code| code as u32) {
            Some(ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION) => Self::SharingViolation,
            _ => Self::Io(error),
        }
    }
}

impl From<fastra_core::Error> for Error {
    fn from(error: fastra_core::Error) -> Self {
        Self::Core(error)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SharingViolation => f.write_str(
                "Eine Datei wird von einem anderen Prozess verwendet. / A file is in use by another process.",
            ),
            _ => write!(f, "{self:?}"),
        }
    }
}

impl std::error::Error for Error {}

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileIdentity {
    pub device: u64,
    pub inode: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NtfsIdentity {
    pub(crate) device: u64,
    pub(crate) id: [u8; 16],
}

impl NtfsIdentity {
    pub(crate) fn public(self) -> FileIdentity {
        let mut inode = [0; 8];
        inode.copy_from_slice(&self.id[..8]);
        FileIdentity {
            device: self.device,
            inode: u64::from_le_bytes(inode),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fingerprint {
    stamp: Stamp,
    digest: [u8; 32],
    security: Option<[u8; 32]>,
}

fn read_file(
    mut file: &File,
    cancel: &Cancellation,
    limit: usize,
    writable: bool,
) -> Result<(Vec<u8>, Fingerprint)> {
    cancel.check()?;
    let before = Stamp::capture(file)?;
    if before.size > limit as u64 {
        return Err(Error::Limit);
    }
    let security = if writable {
        fs::check_writable(file, &before)?;
        Some(security::file_security(file)?.digest())
    } else {
        None
    };
    file.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::with_capacity(before.size as usize);
    let mut block = [0; 65536];
    loop {
        cancel.check()?;
        let count = file.read(&mut block)?;
        if count == 0 {
            break;
        }
        if count > limit - bytes.len() {
            return Err(Error::Limit);
        }
        bytes.extend_from_slice(&block[..count]);
    }
    if before != Stamp::capture(file)?
        || before.size != bytes.len() as u64
        || writable && security != Some(security::file_security(file)?.digest())
    {
        return Err(Error::Stale);
    }
    let digest = Sha256::digest(&bytes).into();
    Ok((
        bytes,
        Fingerprint {
            stamp: before,
            digest,
            security,
        },
    ))
}

fn fingerprint(dir: &Directory, value: &OsStr, cancel: &Cancellation) -> Result<Fingerprint> {
    read_file(&dir.regular(value)?, cancel, MAX_BYTES, true).map(|(_, fingerprint)| fingerprint)
}

#[derive(Debug, Clone)]
pub struct Snapshot {
    parent: DirectoryBinding,
    name: OsString,
    bytes: Arc<Vec<u8>>,
    fingerprint: Fingerprint,
}

#[derive(Debug)]
pub struct FileBasis {
    parent: DirectoryBinding,
    name: OsString,
    fingerprint: Fingerprint,
}

impl FileBasis {
    pub fn retained_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.parent.path.as_os_str().len() + self.name.len()
    }
}

impl Snapshot {
    pub fn read(path: &Path, cancel: &Cancellation) -> Result<Self> {
        Self::read_bounded(path, MAX_BYTES, cancel)
    }

    pub fn read_bounded(path: &Path, max_bytes: usize, cancel: &Cancellation) -> Result<Self> {
        Self::capture(path, max_bytes, cancel, true)
    }

    fn capture(
        path: &Path,
        max_bytes: usize,
        cancel: &Cancellation,
        writable: bool,
    ) -> Result<Self> {
        cancel.check()?;
        if max_bytes > MAX_BYTES {
            return Err(Error::Limit);
        }
        let (parent, name) = Directory::split(path)?;
        let file = parent.regular(&name)?;
        if writable {
            fs::verify_component(&file, &name)?;
        }
        let (bytes, fingerprint) = read_file(&file, cancel, max_bytes, writable)?;
        parent.verify_name(&name, fingerprint.stamp.identity)?;
        Ok(Self {
            parent: parent.binding(),
            name,
            bytes: Arc::new(bytes),
            fingerprint,
        })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn retained_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.parent.path.as_os_str().len()
            + self.name.len()
            + self.bytes.len()
    }

    pub fn into_file_basis(self) -> FileBasis {
        FileBasis {
            parent: self.parent,
            name: self.name,
            fingerprint: self.fingerprint,
        }
    }

    pub fn path(&self) -> PathBuf {
        self.parent.path.join(&self.name)
    }

    pub fn file_identity(&self) -> FileIdentity {
        self.fingerprint.stamp.identity.public()
    }

    pub fn binding_digest(&self) -> Result<[u8; 32]> {
        // UTF-16 erhält auch Namen mit ungepaarten Surrogaten.
        let record = (
            self.parent.identity,
            self.parent
                .path
                .as_os_str()
                .encode_wide()
                .collect::<Vec<_>>(),
            self.name.encode_wide().collect::<Vec<_>>(),
            &self.fingerprint,
        );
        let mut digest = Sha256::new();
        digest.update(b"Fastra-Snapshot-Binding-NTFS-v1\0");
        digest.update(serde_json::to_vec(&record).map_err(|_| Error::UnsupportedMetadata)?);
        Ok(digest.finalize().into())
    }

    fn verify(&self, cancel: &Cancellation) -> Result<()> {
        self.verify_in(&self.parent.open()?, cancel)
    }

    fn verify_in(&self, parent: &Directory, cancel: &Cancellation) -> Result<()> {
        if fingerprint(parent, &self.name, cancel)? != self.fingerprint {
            return Err(Error::Stale);
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct ReadSnapshot(Snapshot);

impl ReadSnapshot {
    pub fn read(path: &Path, cancel: &Cancellation) -> Result<Self> {
        Self::read_bounded(path, MAX_BYTES, cancel)
    }
    pub fn read_bounded(path: &Path, max_bytes: usize, cancel: &Cancellation) -> Result<Self> {
        Snapshot::capture(path, max_bytes, cancel, false).map(Self)
    }
    pub fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }
    pub fn path(&self) -> PathBuf {
        self.0.path()
    }
    pub fn file_identity(&self) -> FileIdentity {
        self.0.file_identity()
    }
    pub fn same_source(&self, other: &Self) -> bool {
        self.matches_writable_snapshot(&other.0)
    }
    pub fn verify_current(&self, cancel: &Cancellation) -> Result<()> {
        if !self.same_source(&Self::read(&self.path(), cancel)?) {
            return Err(Error::Stale);
        }
        Ok(())
    }
    pub fn matches_writable_snapshot(&self, other: &Snapshot) -> bool {
        self.0.parent == other.parent
            && self.0.name == other.name
            && self.0.fingerprint.stamp == other.fingerprint.stamp
            && self.0.bytes == other.bytes
    }
    pub fn into_file_basis(self) -> FileBasis {
        self.0.into_file_basis()
    }
}

#[derive(Debug)]
pub struct Change {
    snapshot: Snapshot,
    replacement: Vec<u8>,
}

impl Change {
    pub fn from_preview(
        snapshot: Snapshot,
        preview: &Preview,
        revision: u64,
        generation: u64,
        approved: &[usize],
        cancel: &Cancellation,
    ) -> Result<Self> {
        let decoded =
            fastra_core::encoding::decode(snapshot.bytes(), None).map_err(Error::Encoding)?;
        let text = preview.apply(decoded.text(), revision, generation, approved, cancel)?;
        let replacement = decoded.encode(&text).map_err(Error::Encoding)?;
        if replacement.len() > MAX_BYTES {
            return Err(Error::Limit);
        }
        Ok(Self {
            snapshot,
            replacement,
        })
    }
}
