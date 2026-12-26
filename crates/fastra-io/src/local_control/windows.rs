use super::*;
use crate::windows::{
    fs::{self, Directory, Stamp},
    security,
};
use std::ffi::{OsStr, OsString};
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, WAIT_OBJECT_0},
    Storage::FileSystem::SYNCHRONIZE,
    System::Threading::{OpenProcess, WaitForSingleObject},
};

// Die plattformübergreifende JSON-Syntax verlangt einen führenden Schrägstrich.
pub fn wire_path(path: &Path) -> Result<String> {
    let path = fs::normalize(path).map_err(source)?;
    let text = path.to_str().ok_or_else(|| source(()))?;
    Ok(format!("/{}", text.replace('\\', "/")))
}

pub(super) fn host_path(path: &str) -> &Path {
    Path::new(path.strip_prefix('/').unwrap_or(path))
}

pub(super) fn open(path: &Path) -> Result<File> {
    let (parent, name) = Directory::split(path).map_err(source)?;
    parent.regular(&name).map_err(source)
}

/// Die stabile Rust-Metadaten-API liefert unter Windows keine Datei-ID.
/// Die Generation wird aus dem Handle der bereits geöffneten Datei gewonnen.
pub fn generation(file: &File) -> std::io::Result<SourceGeneration> {
    fn timestamp(value: i64) -> (i64, i64) {
        const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
        let ticks = value.saturating_sub(UNIX_EPOCH_TICKS);
        (
            ticks.div_euclid(10_000_000),
            ticks.rem_euclid(10_000_000) * 100,
        )
    }
    crate::check_runtime_file(file)?;
    let stamp = Stamp::capture(file).map_err(std::io::Error::other)?;
    let modified = timestamp(stamp.modified);
    let change = timestamp(fs::change_time(file).map_err(std::io::Error::other)?);
    let id = stamp.identity.public();
    Ok(SourceGeneration {
        device: id.device,
        inode: id.inode,
        size: stamp.size,
        modification_seconds: modified.0,
        modification_nanoseconds: modified.1,
        change_seconds: change.0,
        change_nanoseconds: change.1,
    })
}

pub(super) fn file_generation(
    file: &File,
    _metadata: &std::fs::Metadata,
) -> Result<SourceGeneration> {
    generation(file).map_err(source)
}

const PREFIX: &str = "FastraSourceSnapshot-v1-";
const OWNER: &str = "owner.json";
const SNAPSHOT: &str = "source.snapshot";

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Marker {
    schema: u32,
    owner_pid: u32,
    identifier: UUID,
}

struct PrivateCopy {
    root: Arc<Directory>,
    name: OsString,
    directory: Option<Directory>,
    artifacts: Vec<(&'static str, crate::windows::NtfsIdentity)>,
}

impl PrivateCopy {
    fn new(root: &Path, id: &UUID) -> Result<Self> {
        let root = Arc::new(Directory::open(root).map_err(source)?);
        let name = OsString::from(format!("{PREFIX}{}", id.as_str()));
        let security = security::UserSecurity::new(true).map_err(source)?;
        let file = root
            .create_directory(&name, security.descriptor())
            .map_err(source)?;
        let expected = fs::identity(&file).map_err(source)?;
        drop(file);
        let directory = root.subdir(&name).map_err(source)?;
        if directory.identity != expected {
            return Err(Failure::new("stale"));
        }
        security::verify_private(fs::raw(&directory.file), true).map_err(source)?;
        Ok(Self {
            root,
            name,
            directory: Some(directory),
            artifacts: Vec::new(),
        })
    }

    fn path(&self) -> PathBuf {
        self.root.path.join(&self.name).join(SNAPSHOT)
    }

    fn write(&mut self, name: &'static str, bytes: &[u8], cancel: &Cancellation) -> Result<()> {
        let directory = self.directory.as_ref().ok_or_else(|| source(()))?;
        let file = directory.create(OsStr::new(name), 0o600).map_err(source)?;
        self.artifacts
            .push((name, fs::identity(&file).map_err(source)?));
        fs::write_sync(&file, bytes, cancel).map_err(source)
    }
}

impl Drop for PrivateCopy {
    fn drop(&mut self) {
        if let Some(directory) = self.directory.take() {
            for (name, id) in &self.artifacts {
                let _ = remove_copy_file(&directory, name, *id);
            }
            let id = directory.identity;
            drop(directory);
            let _ = self.root.remove_directory(&self.name, id);
        }
    }
}

fn remove_copy_file(
    directory: &Directory,
    name: &str,
    id: crate::windows::NtfsIdentity,
) -> Result<()> {
    let file = directory.lock_move(OsStr::new(name)).map_err(source)?;
    let stamp = Stamp::capture(&file).map_err(source)?;
    if stamp.identity != id || stamp.links != 1 {
        return Err(Failure::new("stale"));
    }
    security::verify_private(fs::raw(&file), false).map_err(source)?;
    fs::delete(&file).map_err(source)
}

pub struct Adopted {
    pub loaded: Loaded,
    pub provenance: Provenance,
    owned: PrivateCopy,
}

impl Adopted {
    pub fn adopt(request: &Request, temp_root: &Path, cancel: &Cancellation) -> Result<Self> {
        request.validate(now(), true)?;
        let provenance = request
            .provenance
            .clone()
            .ok_or_else(|| Failure::new("invalidRequest"))?;
        verify_outer(&provenance, cancel)?;
        let path = host_path(request.path.as_deref().ok_or_else(|| source(()))?);
        let bytes = bounded(open(path)?, MAX_SNAPSHOT, cancel)?;
        if Some(hash(&bytes)).as_ref() != request.sha256.as_ref() {
            return Err(Failure::new("stale"));
        }
        let name = provenance
            .hit_identity
            .archive_members
            .last()
            .cloned()
            .unwrap_or_else(|| {
                host_path(&provenance.hit_identity.filesystem_path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            });
        let loaded = Loaded::from_bytes(
            &bytes,
            name,
            request.text_encoding.as_deref(),
            &request.selection(),
            cancel,
        )?;
        let id = uuid();
        let mut owned = PrivateCopy::new(temp_root, &id)?;
        let marker = serde_json::to_vec(&Marker {
            schema: 1,
            owner_pid: std::process::id(),
            identifier: id,
        })
        .map_err(source)?;
        owned.write(OWNER, &marker, cancel)?;
        owned.write(SNAPSHOT, &bytes, cancel)?;
        if bounded(open(&owned.path())?, MAX_SNAPSHOT, cancel)? != bytes {
            return Err(Failure::new("stale"));
        }
        verify_outer(&provenance, cancel)?;
        check(cancel)?;
        Ok(Self {
            loaded,
            provenance,
            owned,
        })
    }

    pub fn path(&self) -> PathBuf {
        self.owned.path()
    }
}

fn process_gone(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        return std::io::Error::last_os_error().raw_os_error()
            == Some(ERROR_INVALID_PARAMETER as i32);
    }
    let gone = unsafe { WaitForSingleObject(handle, 0) } == WAIT_OBJECT_0;
    unsafe { CloseHandle(handle) };
    gone
}

pub fn prune_abandoned(path: &Path) {
    let (Ok(root), Ok(children)) = (Directory::open(path), std::fs::read_dir(path)) else {
        return;
    };
    let root = Arc::new(root);
    for child in children.flatten() {
        let name = child.file_name();
        let Some(id) = name
            .to_str()
            .and_then(|name| name.strip_prefix(PREFIX))
            .and_then(UUID::parse)
        else {
            continue;
        };
        let Ok(directory) = root.subdir(&name) else {
            continue;
        };
        if security::verify_private(fs::raw(&directory.file), true).is_err() {
            continue;
        }
        let Ok(file) = directory.lock_read(OsStr::new(OWNER)) else {
            continue;
        };
        if security::verify_private(fs::raw(&file), false).is_err() {
            continue;
        }
        let Ok(marker_id) = fs::identity(&file) else {
            continue;
        };
        let Ok(bytes) = bounded(file, 4096, &Cancellation::default()) else {
            continue;
        };
        let Ok(marker) = serde_json::from_slice::<Marker>(&bytes) else {
            continue;
        };
        if marker.schema != 1 || marker.identifier != id || !process_gone(marker.owner_pid) {
            continue;
        }
        let mut owned = PrivateCopy {
            root: root.clone(),
            name,
            directory: Some(directory),
            artifacts: vec![(OWNER, marker_id)],
        };
        if let Some(directory) = &owned.directory {
            if let Ok(file) = directory.regular(OsStr::new(SNAPSHOT)) {
                if let Ok(id) = fs::identity(&file) {
                    owned.artifacts.push((SNAPSHOT, id));
                }
            }
        }
    }
}
