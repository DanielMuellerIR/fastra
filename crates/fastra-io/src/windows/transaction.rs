use super::*;
use std::{
    collections::{BTreeMap, HashSet},
    fs::OpenOptions,
    os::windows::fs::OpenOptionsExt,
};

const INTENT: &str = "intent.json";
const LOCK: &str = "transaction.lock";
const PREFIX: &str = ".fastra-transaction-";
const CLEANUP_DATA: &str = ":fastra-cleanup-intent";
const CLEANUP_READY: &str = ":fastra-cleanup-ready";
const MAX_CLEANUP: usize = MAX_MANIFEST + 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Prepared,
    Applying,
    Applied,
    Undoing,
    Undone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileState {
    Original,
    Replaced,
    /// Das Original ist sicher im Journal, der Zielname ist noch frei.
    Missing,
    Conflict,
}

#[derive(Debug)]
pub struct RecoveryFile {
    path: PathBuf,
    state: FileState,
    current: Arc<Vec<u8>>,
    original: Option<Arc<Vec<u8>>>,
}

impl RecoveryFile {
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn state(&self) -> FileState {
        self.state
    }
    pub fn current_bytes(&self) -> &[u8] {
        &self.current
    }
    pub fn original_bytes(&self) -> &[u8] {
        self.original.as_deref().map_or(&[], Vec::as_slice)
    }
    /// Beim Aufräumen eines abgeschlossenen Speichervorgangs kann das Original
    /// bereits entfernt worden sein.
    pub fn has_original_bytes(&self) -> bool {
        self.original.is_some()
    }
}

#[derive(Debug)]
pub struct RecoveryPreview {
    journal: NtfsIdentity,
    intent: Fingerprint,
    phase: Phase,
    cleanup_only: bool,
    targets: Vec<Option<Fingerprint>>,
    files: Vec<RecoveryFile>,
}

impl RecoveryPreview {
    pub fn files(&self) -> &[RecoveryFile] {
        &self.files
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn cleanup_only(&self) -> bool {
        self.cleanup_only
    }
    pub fn can_restore(&self) -> bool {
        self.phase != Phase::Undone && !self.cleanup_only
    }
    pub fn can_cleanup(&self) -> bool {
        self.phase == Phase::Undone || self.cleanup_only
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Purpose {
    Replace,
    SaveDocument,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Versions {
    replacement: Fingerprint,
    backup: Fingerprint,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    parent: Vec<u16>,
    parent_id: NtfsIdentity,
    name: Vec<u16>,
    original: Fingerprint,
    versions: Option<Versions>,
}

impl Entry {
    fn binding(&self) -> DirectoryBinding {
        DirectoryBinding {
            path: PathBuf::from(OsString::from_wide(&self.parent)),
            identity: self.parent_id,
        }
    }

    fn name(&self) -> OsString {
        OsString::from_wide(&self.name)
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    parent: NtfsIdentity,
    journal: NtfsIdentity,
    purpose: Purpose,
    entries: Vec<Entry>,
}

type CleanupMarkers = [Option<NtfsIdentity>; PHASE_MARKERS.len()];
type CleanupIntent = (Phase, Fingerprint, CleanupMarkers, Manifest);

#[derive(Debug)]
struct Journal {
    parent: Arc<Directory>,
    directory: Option<Directory>,
    basename: OsString,
    owned: Vec<(OsString, NtfsIdentity)>,
    lock: Option<File>,
    keep: bool,
}

impl Journal {
    fn directory(&self) -> &Directory {
        self.directory.as_ref().expect("open journal")
    }

    fn create(parent: Arc<Directory>) -> Result<Self> {
        let basename = random_name(PREFIX)?;
        let descriptor = security::UserSecurity::new(true)?;
        let file = parent.create_directory(&basename, descriptor.descriptor())?;
        let expected = fs::identity(&file)?;
        security::verify_private(fs::raw(&file), true)?;
        drop(file);
        let directory = parent.subdir(&basename)?;
        if directory.identity != expected {
            return Err(Error::Stale);
        }
        let mut journal = Self {
            parent,
            directory: Some(directory),
            basename,
            owned: Vec::new(),
            lock: None,
            keep: false,
        };
        journal.open_lock(true)?;
        Ok(journal)
    }

    fn reopen(path: &Path) -> Result<Self> {
        let (parent, basename) = Directory::split(path)?;
        if !basename
            .to_str()
            .and_then(|n| n.strip_prefix(PREFIX))
            .is_some_and(|suffix| {
                suffix.len() == 32 && suffix.bytes().all(|b| b.is_ascii_hexdigit())
            })
        {
            return Err(Error::InvalidJournal);
        }
        let parent = Arc::new(parent);
        let directory = parent.subdir(&basename)?;
        security::verify_private(fs::raw(&directory.file), true)
            .map_err(|_| Error::InvalidJournal)?;
        let mut journal = Self {
            parent,
            directory: Some(directory),
            basename,
            owned: Vec::new(),
            lock: None,
            keep: true,
        };
        match journal.open_lock(false) {
            Err(Error::Io(error))
                if error.kind() == io::ErrorKind::NotFound && journal.cleanup_ready()? =>
            {
                journal.open_lock(true)?;
            }
            result => result?,
        }
        Ok(journal)
    }

    fn cleanup_stream(&self, suffix: &str, create: bool) -> Result<File> {
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_FLAG_WRITE_THROUGH,
            FILE_SHARE_READ,
        };
        let dir = self.directory();
        let mut path = dir.path.as_os_str().to_owned();
        path.push(suffix);
        let file = OpenOptions::new()
            .read(true)
            .write(create)
            .create(create)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_WRITE_THROUGH,
            )
            .open(path)?;
        if fs::identity(&file)? != dir.identity {
            return Err(Error::InvalidJournal);
        }
        Ok(file)
    }

    fn cleanup_ready(&self) -> Result<bool> {
        match self.cleanup_stream(CLEANUP_READY, false) {
            Ok(_) => Ok(true),
            Err(Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn read_cleanup(&self) -> Result<CleanupIntent> {
        let mut bytes = Vec::new();
        self.cleanup_stream(CLEANUP_DATA, false)?
            .take((MAX_CLEANUP + 1) as u64)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_CLEANUP {
            return Err(Error::InvalidJournal);
        }
        serde_json::from_slice(&bytes).map_err(|_| Error::InvalidJournal)
    }

    fn begin_cleanup(
        &self,
        phase: Phase,
        intent: &Fingerprint,
        manifest: &Manifest,
    ) -> Result<CleanupMarkers> {
        let dir = self.directory();
        let mut markers = [None; PHASE_MARKERS.len()];
        for ((name, _), identity) in PHASE_MARKERS.iter().zip(&mut markers) {
            let name = OsStr::new(name);
            if dir.exists(name)? {
                let file = dir.lock_read(name)?;
                *identity = Some(Stamp::capture(&file)?.identity);
            }
        }
        let bytes = serde_json::to_vec(&(phase, intent, markers, manifest))
            .map_err(|_| Error::InvalidJournal)?;
        if bytes.len() > MAX_CLEANUP {
            return Err(Error::Limit);
        }
        // Die zwei NTFS-Datenströme bleiben bis zur Löschung des Journalordners
        // erhalten. Ein unvollständiges Intent ohne Ready-Marker ist wiederholbar.
        let mut data = self.cleanup_stream(CLEANUP_DATA, true)?;
        data.set_len(0)?;
        data.write_all(&bytes)?;
        data.sync_all()?;
        drop(data);
        self.cleanup_stream(CLEANUP_READY, true)?.sync_all()?;
        Ok(markers)
    }

    fn open_lock(&mut self, create: bool) -> Result<()> {
        let lock = self.directory().lock_journal(OsStr::new(LOCK), create)?;
        if Stamp::capture(&lock)?.links != 1 {
            return Err(Error::InvalidJournal);
        }
        security::verify_private(fs::raw(&lock), false)?;
        self.lock = Some(lock);
        Ok(())
    }

    fn create_file(&mut self, name: &OsStr, restore_acl: bool) -> Result<File> {
        let file = if restore_acl {
            self.directory().create_with_security(name)?
        } else {
            self.directory().create(name, 0o600)?
        };
        self.owned.push((name.to_owned(), fs::identity(&file)?));
        Ok(file)
    }

    fn prepared(&mut self, manifest: &Manifest, cancel: &Cancellation) -> Result<Fingerprint> {
        struct Bounded(Vec<u8>);
        impl Write for Bounded {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                if bytes.len() > MAX_MANIFEST - self.0.len() {
                    return Err(io::Error::other("manifest limit"));
                }
                self.0.extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut out = Bounded(Vec::new());
        serde_json::to_writer(&mut out, manifest).map_err(|_| Error::Limit)?;
        let name = OsStr::new("intent.next");
        let file = self.create_file(name, false)?;
        fs::write_sync(&file, &out.0, cancel)?;
        fs::rename(&file, self.directory(), OsStr::new(INTENT))?;
        self.owned.last_mut().expect("owned intent").0 = INTENT.into();
        drop(file);
        self.read_intent(cancel).map(|(_, fingerprint)| fingerprint)
    }

    fn read_intent(&self, cancel: &Cancellation) -> Result<(Vec<u8>, Fingerprint)> {
        let file = self.directory().regular(OsStr::new(INTENT))?;
        security::verify_private(fs::raw(&file), false).map_err(|_| Error::InvalidJournal)?;
        let (bytes, fingerprint) = read_file(&file, cancel, MAX_MANIFEST, false)?;
        if fingerprint.stamp.links != 1 {
            return Err(Error::InvalidJournal);
        }
        Ok((bytes, fingerprint))
    }

    fn phases(&self) -> Result<Phase> {
        let mut phase = Phase::Prepared;
        for (marker, next) in PHASE_MARKERS {
            if !self.directory().exists(OsStr::new(marker))? {
                continue;
            }
            let file = self.directory().regular(OsStr::new(marker))?;
            security::verify_private(fs::raw(&file), false).map_err(|_| Error::InvalidJournal)?;
            let stamp = Stamp::capture(&file)?;
            if stamp.size != 0
                || stamp.links != 1
                || next == Phase::Applied && phase != Phase::Applying
                || next == Phase::Undone && phase != Phase::Undoing
            {
                return Err(Error::InvalidJournal);
            }
            phase = next;
        }
        Ok(phase)
    }

    fn mark(&mut self, phase: Phase) -> Result<()> {
        let (marker, _) = PHASE_MARKERS
            .iter()
            .find(|(_, value)| *value == phase)
            .ok_or(Error::InvalidJournal)?;
        let file = self.create_file(OsStr::new(marker), false)?;
        file.sync_all()?;
        Ok(())
    }

    fn remove_file(&self, name: &OsStr, expected: NtfsIdentity) -> Result<()> {
        let dir = self.directory();
        if !dir.exists(name)? {
            return Ok(());
        }
        let file = dir.lock_move(name)?;
        let stamp = Stamp::capture(&file)?;
        if stamp.identity != expected || stamp.links != 1 {
            return Err(Error::Stale);
        }
        fs::delete(&file)
    }

    fn remove_directory(&mut self) -> Result<()> {
        if let Some(lock) = self.lock.take() {
            fs::delete(&lock)?;
        }
        let directory = self.directory.take().ok_or(Error::InvalidJournal)?;
        let expected = directory.identity;
        drop(directory);
        self.parent.remove_directory(&self.basename, expected)
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        if !self.keep {
            for (name, identity) in &self.owned {
                let _ = self.remove_file(name, *identity);
            }
            let _ = self.remove_directory();
        }
    }
}

const PHASE_MARKERS: [(&str, Phase); 4] = [
    ("applying", Phase::Applying),
    ("applied", Phase::Applied),
    ("undoing", Phase::Undoing),
    ("undone", Phase::Undone),
];

fn stage(index: usize) -> OsString {
    format!("replacement-{index}").into()
}
fn held(index: usize) -> OsString {
    format!("original-held-{index}").into()
}
fn backup(index: usize) -> OsString {
    format!("original-copy-{index}").into()
}

struct Locked {
    parent: Directory,
    name: OsString,
    file: File,
}

impl Locked {
    fn check(&self, expected: &Fingerprint, cancel: &Cancellation) -> Result<()> {
        self.parent
            .verify_name(&self.name, expected.stamp.identity)?;
        verify(&self.file, expected, cancel)
    }
}

fn verify(file: &File, expected: &Fingerprint, cancel: &Cancellation) -> Result<()> {
    if read_file(file, cancel, MAX_BYTES, expected.security.is_some())?.1 != *expected {
        return Err(Error::Stale);
    }
    Ok(())
}

#[derive(Debug)]
pub struct Transaction {
    journal: Journal,
    manifest: Manifest,
    intent: Fingerprint,
    phase: Phase,
    cleanup: Option<CleanupMarkers>,
}

type Observer<'a> = dyn FnMut(&str, usize, &Transaction) + 'a;

impl Transaction {
    pub fn path(&self) -> &Path {
        &self.journal.directory().path
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    fn recovery(&self) -> Error {
        Error::RecoveryRequired(self.path().to_owned())
    }

    fn mark(&mut self, phase: Phase) -> Result<()> {
        self.journal.mark(phase).map_err(|_| self.recovery())?;
        self.phase = phase;
        Ok(())
    }

    pub fn apply(changes: Vec<Change>, cancel: &Cancellation) -> Result<Option<Self>> {
        Self::apply_with_read_basis(changes, &[], cancel)
    }

    pub fn apply_with_read_basis(
        changes: Vec<Change>,
        read_basis: &[FileBasis],
        cancel: &Cancellation,
    ) -> Result<Option<Self>> {
        Self::apply_inner(
            changes,
            read_basis,
            Purpose::Replace,
            cancel,
            &mut |_, _, _| {},
        )
    }

    pub fn save_document(
        snapshot: Snapshot,
        bytes: &[u8],
        cancel: &Cancellation,
    ) -> Result<Option<Self>> {
        if bytes.len() > MAX_BYTES {
            return Err(Error::Limit);
        }
        Self::apply_inner(
            vec![Change {
                snapshot,
                replacement: bytes.to_owned(),
            }],
            &[],
            Purpose::SaveDocument,
            cancel,
            &mut |_, _, _| {},
        )
    }

    pub fn save_new_document(path: &Path, bytes: &[u8], cancel: &Cancellation) -> Result<Snapshot> {
        cancel.check()?;
        let (parent, name) = Directory::split(path)?;
        Self::save_new_document_bound(Arc::new(parent), name, bytes, cancel)
    }

    pub(super) fn save_new_document_bound(
        parent: Arc<Directory>,
        name: OsString,
        bytes: &[u8],
        cancel: &Cancellation,
    ) -> Result<Snapshot> {
        cancel.check()?;
        if bytes.len() > MAX_BYTES {
            return Err(Error::Limit);
        }
        let path = parent.path.join(&name);
        super::name(&name)?;
        parent.bound()?;
        if parent.exists(&name)? {
            return Err(Error::Stale);
        }
        let temporary = random_name(".fastra-new-")?;
        let file = parent.create(&temporary, 0o666)?;
        let prepared = (|| {
            fs::write_sync(&file, bytes, cancel)?;
            let (actual, expected) = read_file(&file, cancel, MAX_BYTES, true)?;
            if actual != bytes {
                return Err(Error::Stale);
            }
            parent.verify_name(&temporary, expected.stamp.identity)?;
            parent.bound()?;
            cancel.check()?;
            fs::rename(&file, &parent, &name)?;
            Ok(expected)
        })();
        let expected = match prepared {
            Ok(expected) => expected,
            Err(error) => {
                fs::delete(&file)
                    .map_err(|_| Error::RecoveryRequired(parent.path.join(temporary)))?;
                return Err(error);
            }
        };
        file.sync_all()
            .map_err(|_| Error::RecoveryRequired(path.clone()))?;
        drop(file);
        let result = fingerprint(&parent, &name, &Cancellation::default());
        if !matches!(result, Ok(ref actual) if actual == &expected) {
            return Err(Error::RecoveryRequired(path));
        }
        Ok(Snapshot {
            parent: parent.binding(),
            name,
            bytes: Arc::new(bytes.to_owned()),
            fingerprint: expected,
        })
    }

    fn apply_inner(
        changes: Vec<Change>,
        read_basis: &[FileBasis],
        purpose: Purpose,
        cancel: &Cancellation,
        observe: &mut Observer<'_>,
    ) -> Result<Option<Self>> {
        let (mut locks, ordered) = Self::lock_basis(&changes, read_basis, cancel)?;
        if changes
            .iter()
            .all(|c| c.snapshot.bytes.as_slice() == c.replacement)
        {
            return Ok(None);
        }
        let parent = Arc::new(changes[0].snapshot.parent.open()?);
        let mut journal = Journal::create(parent.clone())?;
        let mut manifest = Manifest {
            version: 1,
            parent: parent.identity,
            journal: journal.directory().identity,
            purpose,
            entries: Vec::with_capacity(changes.len()),
        };
        for (index, change) in changes.iter().enumerate() {
            cancel.check()?;
            let snapshot = &change.snapshot;
            let versions = if snapshot.bytes.as_slice() != change.replacement {
                let source = &locks[&snapshot.fingerprint.stamp.identity].file;
                let replacement = Self::stage_file(
                    &mut journal,
                    &stage(index),
                    &change.replacement,
                    Some((source, &snapshot.fingerprint.stamp)),
                    cancel,
                )?;
                let backup =
                    Self::stage_file(&mut journal, &backup(index), snapshot.bytes(), None, cancel)?;
                Some(Versions {
                    replacement,
                    backup,
                })
            } else {
                None
            };
            manifest.entries.push(Entry {
                parent: snapshot.parent.path.as_os_str().encode_wide().collect(),
                parent_id: snapshot.parent.identity,
                name: snapshot.name.encode_wide().collect(),
                original: snapshot.fingerprint.clone(),
                versions,
            });
        }
        let intent = journal.prepared(&manifest, cancel)?;
        let mut tx = Self {
            journal,
            manifest,
            intent,
            phase: Phase::Prepared,
            cleanup: None,
        };
        observe("prepared", 0, &tx);
        let mut staged = BTreeMap::new();
        let mut backups = BTreeMap::new();
        for &index in &ordered {
            let Some(versions) = &tx.manifest.entries[index].versions else {
                continue;
            };
            let file = tx.journal.directory().lock_move(&stage(index))?;
            verify(&file, &versions.replacement, cancel)?;
            let copy = tx.journal.directory().lock_read(&backup(index))?;
            security::verify_private(fs::raw(&copy), false)?;
            verify(&copy, &versions.backup, cancel)?;
            backups.insert(index, copy);
            staged.insert(index, file);
        }
        // Bis zur ersten Bewegung bleiben auch wirkungslose Vorschauquellen offen.
        for change in &changes {
            locks[&change.snapshot.fingerprint.stamp.identity]
                .check(&change.snapshot.fingerprint, cancel)?;
        }
        for snapshot in read_basis {
            Self::check_basis(
                snapshot,
                &locks[&snapshot.fingerprint.stamp.identity],
                cancel,
            )?;
        }
        cancel.check()?;
        tx.journal.mark(Phase::Applying)?;
        tx.phase = Phase::Applying;
        tx.journal.keep = true;
        let mut moved = Vec::new();
        let operation = (|| {
            for index in ordered {
                let entry = &tx.manifest.entries[index];
                let Some(file) = staged.get(&index) else {
                    continue;
                };
                let target = &locks[&entry.original.stamp.identity];
                target.check(&entry.original, cancel)?;
                cancel.check()?;
                // Rename bindet die Quelle, bietet aber keinen Vergleich mit der Ziel-ID.
                // Das geprüfte Original zuerst sichern und den freien Namen exklusiv belegen.
                fs::rename(&target.file, tx.journal.directory(), &held(index))?;
                moved.push((index, false));
                observe("original-held", index, &tx);
                fs::rename(file, &target.parent, &target.name)?;
                moved.last_mut().expect("held entry").1 = true;
                target
                    .parent
                    .verify_name(&target.name, fs::identity(file)?)?;
                observe("published", index, &tx);
            }
            for (index, entry) in tx.manifest.entries.iter().enumerate() {
                let target = &locks[&entry.original.stamp.identity];
                if let Some(versions) = &entry.versions {
                    target
                        .parent
                        .verify_name(&target.name, versions.replacement.stamp.identity)?;
                    verify(&staged[&index], &versions.replacement, cancel)?;
                    verify(&backups[&index], &versions.backup, cancel)?;
                    tx.journal
                        .directory()
                        .verify_name(&held(index), entry.original.stamp.identity)?;
                    verify(&target.file, &entry.original, cancel)?;
                } else {
                    target.check(&entry.original, cancel)?;
                }
            }
            let replaced: HashSet<_> = moved
                .iter()
                .map(|&(index, _)| tx.manifest.entries[index].original.stamp.identity)
                .collect();
            for snapshot in read_basis {
                // Überlappende Vorschauquellen wurden vor dem Rename am Original geprüft.
                let id = snapshot.fingerprint.stamp.identity;
                if !replaced.contains(&id) {
                    Self::check_basis(snapshot, &locks[&id], cancel)?;
                }
            }
            cancel.check()?;
            tx.journal.mark(Phase::Applied)
        })();
        if let Err(error) = operation {
            let rollback = Cancellation::default();
            let mut failed = false;
            for (index, published) in moved.into_iter().rev() {
                // Auch nach einem Konflikt die übrigen Originale zurücklegen.
                failed |= tx
                    .rollback_entry(index, published, &locks, &staged, &rollback)
                    .is_err();
            }
            if failed {
                return Err(tx.recovery());
            }
            // Die Journaldateien können erst nach Freigabe der Bewegungshandles weg.
            drop((locks, staged, backups));
            let path = tx.path().to_owned();
            let cleanup = (|| {
                tx.journal.mark(Phase::Undoing)?;
                tx.journal.mark(Phase::Undone)?;
                tx.phase = Phase::Undone;
                tx.clean_artifacts(true)
            })();
            if let Err(cause) = cleanup {
                return Err(io::Error::other(format!(
                    "{error}. Original files restored. Journal cleanup at {} failed: {cause}",
                    path.display()
                ))
                .into());
            }
            return Err(error);
        }
        tx.phase = Phase::Applied;
        locks.clear();
        Ok(Some(tx))
    }

    fn rollback_entry(
        &self,
        index: usize,
        published: bool,
        locks: &BTreeMap<NtfsIdentity, Locked>,
        staged: &BTreeMap<usize, File>,
        cancel: &Cancellation,
    ) -> Result<()> {
        let entry = &self.manifest.entries[index];
        let target = &locks[&entry.original.stamp.identity];
        let journal = self.journal.directory();
        journal.verify_name(&held(index), entry.original.stamp.identity)?;
        verify(&target.file, &entry.original, cancel)?;
        if published {
            let replacement = &entry.versions.as_ref().expect("moved entry").replacement;
            target
                .parent
                .verify_name(&target.name, replacement.stamp.identity)?;
            fs::rename(&staged[&index], journal, &stage(index))?;
        }
        fs::rename(&target.file, &target.parent, &target.name)?;
        target
            .parent
            .verify_name(&target.name, entry.original.stamp.identity)
    }

    fn stage_file(
        journal: &mut Journal,
        name: &OsStr,
        bytes: &[u8],
        source: Option<(&File, &Stamp)>,
        cancel: &Cancellation,
    ) -> Result<Fingerprint> {
        let file = journal.create_file(name, source.is_some())?;
        fs::write_sync(&file, bytes, cancel)?;
        if let Some((source, stamp)) = source {
            fs::preserve_basic(&file, stamp)?;
            security::file_security(source)?.restore_on(&file)?;
            file.sync_all()?;
        }
        let id = fs::identity(&file)?;
        drop(file);
        let (actual, fingerprint) =
            read_file(&journal.directory().regular(name)?, cancel, MAX_BYTES, true)?;
        if actual != bytes || fingerprint.stamp.identity != id {
            return Err(Error::Stale);
        }
        Ok(fingerprint)
    }

    fn lock_basis(
        changes: &[Change],
        read_basis: &[FileBasis],
        cancel: &Cancellation,
    ) -> Result<(BTreeMap<NtfsIdentity, Locked>, Vec<usize>)> {
        cancel.check()?;
        if changes.len() > MAX_FILES
            || changes.len().saturating_add(read_basis.len()) > MAX_READ_BASIS_FILES
        {
            return Err(Error::Limit);
        }
        let mut bytes = 0usize;
        let mut targets = BTreeMap::new();
        let mut order = Vec::new();
        let volume = changes
            .first()
            .map(|change| change.snapshot.parent.identity.device);
        for (index, change) in changes.iter().enumerate() {
            let snapshot = &change.snapshot;
            bytes += snapshot.bytes.len() + change.replacement.len();
            if bytes > MAX_TRANSACTION_BYTES {
                return Err(Error::Limit);
            }
            let id = snapshot.fingerprint.stamp.identity;
            if Some(id.device) != volume || id.device != snapshot.parent.identity.device {
                return Err(Error::UnsupportedFilesystem);
            }
            let moved = snapshot.bytes.as_slice() != change.replacement;
            if targets
                .insert(
                    id,
                    (
                        &snapshot.parent,
                        &snapshot.name,
                        &snapshot.fingerprint,
                        moved,
                    ),
                )
                .is_some()
            {
                return Err(Error::InvalidPath);
            }
            order.push((id, index));
        }
        for basis in read_basis {
            bytes = bytes
                .checked_add(basis.retained_bytes())
                .ok_or(Error::Limit)?;
            if bytes > MAX_TRANSACTION_BYTES {
                return Err(Error::Limit);
            }
            targets.entry(basis.fingerprint.stamp.identity).or_insert((
                &basis.parent,
                &basis.name,
                &basis.fingerprint,
                false,
            ));
        }
        let mut locks = BTreeMap::new();
        for (id, (binding, name, expected, moved)) in targets {
            cancel.check()?;
            let parent = binding.open()?;
            let file = if moved {
                parent.lock_move(name)?
            } else {
                parent.lock_read(name)?
            };
            let lock = Locked {
                parent,
                name: name.clone(),
                file,
            };
            lock.check(expected, cancel)?;
            locks.insert(id, lock);
        }
        for basis in read_basis {
            Self::check_basis(basis, &locks[&basis.fingerprint.stamp.identity], cancel)?;
        }
        order.sort_unstable();
        Ok((locks, order.into_iter().map(|(_, index)| index).collect()))
    }

    fn check_basis(basis: &FileBasis, lock: &Locked, cancel: &Cancellation) -> Result<()> {
        basis
            .parent
            .open()?
            .verify_name(&basis.name, basis.fingerprint.stamp.identity)?;
        verify(&lock.file, &basis.fingerprint, cancel)
    }

    pub fn reopen(path: &Path) -> Result<Self> {
        let journal = Journal::reopen(path)?;
        let (phase, intent, cleanup, manifest) = if journal.cleanup_ready()? {
            let (phase, intent, markers, manifest) = journal.read_cleanup()?;
            if phase != Phase::Undone
                && !(phase == Phase::Applied && manifest.purpose == Purpose::SaveDocument)
            {
                return Err(Error::InvalidJournal);
            }
            (phase, intent, Some(markers), manifest)
        } else {
            let (bytes, intent) = journal.read_intent(&Cancellation::default())?;
            let manifest = serde_json::from_slice(&bytes).map_err(|_| Error::InvalidJournal)?;
            (journal.phases()?, intent, None, manifest)
        };
        manifest.validate(&journal)?;
        Ok(Self {
            journal,
            manifest,
            intent,
            phase,
            cleanup,
        })
    }

    fn check_journal(&self, cancel: &Cancellation) -> Result<()> {
        self.journal.directory().bound()?;
        if self.journal.cleanup_ready()? != self.cleanup.is_some() {
            return Err(Error::Stale);
        }
        if let Some(markers) = self.cleanup {
            let (phase, intent, recorded_markers, manifest) = self.journal.read_cleanup()?;
            if (phase, &intent, recorded_markers, &manifest)
                != (self.phase, &self.intent, markers, &self.manifest)
            {
                return Err(Error::Stale);
            }
        } else if self.journal.read_intent(cancel)?.1 != self.intent
            || self.journal.phases()? != self.phase
        {
            return Err(Error::Stale);
        }
        Ok(())
    }

    fn lock_entries(&self, moving: bool, cancel: &Cancellation) -> Result<Vec<Placement>> {
        self.check_journal(cancel)?;
        let mut order: Vec<_> = (0..self.manifest.entries.len()).collect();
        order.sort_unstable_by_key(|&i| self.manifest.entries[i].original.stamp.identity);
        let mut result = BTreeMap::new();
        for index in order {
            cancel.check()?;
            result.insert(index, self.placement(index, moving, cancel)?);
        }
        Ok(result.into_values().collect())
    }

    fn placement(&self, index: usize, moving: bool, cancel: &Cancellation) -> Result<Placement> {
        let entry = &self.manifest.entries[index];
        let parent = entry.binding().open()?;
        let name = entry.name();
        let target = match open_optional(&parent, &name, moving && entry.versions.is_some(), cancel)
        {
            Ok(target) => target,
            Err(Error::UnsupportedMetadata | Error::UnsafePath | Error::Limit) => {
                return Ok(Placement {
                    parent,
                    name,
                    target: None,
                    original: None,
                    state: FileState::Conflict,
                });
            }
            Err(error) => return Err(error),
        };
        let Some(versions) = &entry.versions else {
            let state = if matches_version(&target, &entry.original) {
                FileState::Original
            } else {
                FileState::Conflict
            };
            return Ok(Placement {
                parent,
                name,
                target,
                original: None,
                state,
            });
        };
        let dir = self.journal.directory();
        let original = open_optional(dir, &held(index), moving, cancel)?;
        let replacement = open_optional(dir, &stage(index), false, cancel)?;
        let copy = open_optional(dir, &backup(index), false, cancel)?;
        let state = if self.cleanup.is_some() {
            let backup_valid = copy.is_none() || matches_version(&copy, &versions.backup);
            if backup_valid
                && self.phase == Phase::Undone
                && matches_version(&target, &entry.original)
                && original.is_none()
                && (replacement.is_none() || matches_version(&replacement, &versions.replacement))
            {
                FileState::Original
            } else if backup_valid
                && self.phase == Phase::Applied
                && matches_version(&target, &versions.replacement)
                && replacement.is_none()
                && (original.is_none() || matches_version(&original, &entry.original))
            {
                FileState::Replaced
            } else {
                FileState::Conflict
            }
        } else if !matches_version(&copy, &versions.backup) {
            FileState::Conflict
        } else if matches_version(&target, &entry.original)
            && original.is_none()
            && matches_version(&replacement, &versions.replacement)
        {
            FileState::Original
        } else if matches_version(&target, &versions.replacement)
            && replacement.is_none()
            && matches_version(&original, &entry.original)
        {
            FileState::Replaced
        } else if target.is_none()
            && matches_version(&original, &entry.original)
            && matches_version(&replacement, &versions.replacement)
        {
            FileState::Missing
        } else {
            FileState::Conflict
        };
        Ok(Placement {
            parent,
            name,
            target,
            original,
            state,
        })
    }

    pub fn inspect(&self, cancel: &Cancellation) -> Result<Vec<FileState>> {
        Ok(self
            .lock_entries(false, cancel)?
            .into_iter()
            .map(|p| p.state)
            .collect())
    }

    pub fn recovery_preview(&self, cancel: &Cancellation) -> Result<RecoveryPreview> {
        let cleanup_only = self.cleanup.is_some()
            && self.phase == Phase::Applied
            && self.manifest.purpose == Purpose::SaveDocument;
        let placements = self.lock_entries(false, cancel)?;
        let mut files = Vec::with_capacity(placements.len());
        let mut targets = Vec::with_capacity(placements.len());
        for (index, placement) in placements.into_iter().enumerate() {
            if placement.state == FileState::Conflict {
                return Err(self.recovery());
            }
            let (bytes, target) = match placement.target {
                Some(version) => (version.bytes, Some(version.fingerprint)),
                None => (Arc::new(Vec::new()), None),
            };
            let original = if placement.state == FileState::Original {
                Some(bytes.clone())
            } else {
                let versions = self.manifest.entries[index]
                    .versions
                    .as_ref()
                    .ok_or(Error::InvalidJournal)?;
                let backup =
                    open_optional(self.journal.directory(), &backup(index), false, cancel)?;
                match backup {
                    Some(version) if version.fingerprint == versions.backup => Some(version.bytes),
                    None if cleanup_only => None,
                    _ => return Err(self.recovery()),
                }
            };
            targets.push(target);
            files.push(RecoveryFile {
                path: placement.parent.path.join(placement.name),
                state: placement.state,
                current: bytes,
                original,
            });
        }
        Ok(RecoveryPreview {
            journal: self.journal.directory().identity,
            intent: self.intent.clone(),
            phase: self.phase,
            cleanup_only,
            targets,
            files,
        })
    }

    pub fn undo_approved(
        &mut self,
        preview: &RecoveryPreview,
        cancel: &Cancellation,
    ) -> Result<()> {
        self.undo_inner(Some(preview), cancel, &mut |_, _, _| {})
    }

    pub fn undo(&mut self, cancel: &Cancellation) -> Result<()> {
        self.undo_inner(None, cancel, &mut |_, _, _| {})
    }

    fn undo_inner(
        &mut self,
        preview: Option<&RecoveryPreview>,
        cancel: &Cancellation,
        observe: &mut Observer<'_>,
    ) -> Result<()> {
        if self.cleanup.is_some() && self.phase != Phase::Undone {
            return Err(self.recovery());
        }
        let placements = self.lock_entries(true, cancel)?;
        if let Some(preview) = preview {
            if preview.journal != self.journal.directory().identity
                || preview.intent != self.intent
                || preview.phase != self.phase
                || preview.targets.len() != placements.len()
                || placements
                    .iter()
                    .zip(&preview.targets)
                    .any(|(placement, expected)| {
                        placement
                            .target
                            .as_ref()
                            .map(|current| &current.fingerprint)
                            != expected.as_ref()
                    })
            {
                return Err(Error::Stale);
            }
        }
        if placements.iter().any(|p| p.state == FileState::Conflict) {
            return Err(self.recovery());
        }
        if self.phase == Phase::Undone {
            return Ok(());
        }
        cancel.check()?;
        if self.phase != Phase::Undoing {
            self.mark(Phase::Undoing)?;
        }
        for (index, placement) in placements.iter().enumerate().rev() {
            let Some(original) = &placement.original else {
                continue;
            };
            verify(&original.file, &original.fingerprint, cancel)?;
            if let Some(replacement) = &placement.target {
                placement
                    .parent
                    .verify_name(&placement.name, replacement.fingerprint.stamp.identity)?;
                verify(&replacement.file, &replacement.fingerprint, cancel)?;
            }
            cancel.check()?;
            let operation = (|| {
                if let Some(replacement) = &placement.target {
                    fs::rename(&replacement.file, self.journal.directory(), &stage(index))?;
                    observe("replacement-held", index, self);
                }
                fs::rename(&original.file, &placement.parent, &placement.name)?;
                placement
                    .parent
                    .verify_name(&placement.name, original.fingerprint.stamp.identity)?;
                Ok::<_, Error>(())
            })();
            operation.map_err(|_| self.recovery())?;
            observe("restored", index, self);
        }
        for (placement, entry) in placements.iter().zip(&self.manifest.entries) {
            placement
                .parent
                .verify_name(&placement.name, entry.original.stamp.identity)
                .map_err(|_| self.recovery())?;
        }
        self.mark(Phase::Undone)
    }

    pub fn applied_snapshots(&self, cancel: &Cancellation) -> Result<Vec<Snapshot>> {
        if self.phase != Phase::Applied {
            return Err(Error::InvalidJournal);
        }
        self.snapshots(false, cancel)
    }

    pub fn restored_snapshots(&self, cancel: &Cancellation) -> Result<Vec<Snapshot>> {
        if self.phase != Phase::Undone {
            return Err(Error::InvalidJournal);
        }
        self.snapshots(true, cancel)
    }

    fn snapshots(&self, restored: bool, cancel: &Cancellation) -> Result<Vec<Snapshot>> {
        let placements = self.lock_entries(false, cancel)?;
        placements
            .into_iter()
            .zip(&self.manifest.entries)
            .map(|(placement, entry)| {
                if placement.state != expected_state(entry, restored) {
                    return Err(self.recovery());
                }
                let target = placement.target.ok_or_else(|| self.recovery())?;
                Ok(Snapshot {
                    parent: placement.parent.binding(),
                    name: placement.name,
                    bytes: target.bytes,
                    fingerprint: target.fingerprint,
                })
            })
            .collect()
    }

    pub fn saved_document_snapshot(&self, cancel: &Cancellation) -> Result<Snapshot> {
        if self.manifest.purpose != Purpose::SaveDocument || self.phase != Phase::Applied {
            return Err(Error::InvalidJournal);
        }
        self.applied_snapshots(cancel)?
            .pop()
            .ok_or(Error::InvalidJournal)
    }

    pub fn finish_document_save(self, cancel: &Cancellation) -> Result<()> {
        if self.manifest.purpose != Purpose::SaveDocument || self.phase != Phase::Applied {
            return Err(self.recovery());
        }
        self.clean(false, cancel)
    }

    pub fn discard(self, cancel: &Cancellation) -> Result<()> {
        if self.phase != Phase::Undone {
            return Err(self.recovery());
        }
        self.clean(true, cancel)
    }

    fn clean(mut self, restored: bool, cancel: &Cancellation) -> Result<()> {
        let mut placements = self.lock_entries(false, cancel)?;
        if placements
            .iter()
            .zip(&self.manifest.entries)
            .any(|(p, e)| p.state != expected_state(e, restored))
        {
            return Err(self.recovery());
        }
        let path = self.path().to_owned();
        cancel.check()?;
        // Die Ziele bleiben geprüft und offen. Die Originale im Journal
        // werden zur Identitätsprüfung mit Löschzugriff erneut geöffnet.
        for placement in &mut placements {
            placement.original = None;
        }
        self.clean_artifacts(restored)
            .map_err(|_| Error::RecoveryRequired(path))
    }

    fn clean_artifacts(&mut self, restored: bool) -> Result<()> {
        let markers = match self.cleanup {
            Some(markers) => markers,
            None => self
                .journal
                .begin_cleanup(self.phase, &self.intent, &self.manifest)?,
        };
        for (index, entry) in self.manifest.entries.iter().enumerate() {
            let Some(versions) = &entry.versions else {
                continue;
            };
            let (name, fingerprint) = if restored {
                (stage(index), &versions.replacement)
            } else {
                (held(index), &entry.original)
            };
            self.journal
                .remove_file(&name, fingerprint.stamp.identity)?;
            self.journal
                .remove_file(&backup(index), versions.backup.stamp.identity)?;
        }
        for ((marker, _), identity) in PHASE_MARKERS.iter().zip(markers) {
            if let Some(identity) = identity {
                self.journal.remove_file(OsStr::new(marker), identity)?;
            }
        }
        self.journal
            .remove_file(OsStr::new(INTENT), self.intent.stamp.identity)?;
        self.journal.remove_directory()
    }
}

struct Version {
    file: File,
    bytes: Arc<Vec<u8>>,
    fingerprint: Fingerprint,
}

fn open_optional(
    parent: &Directory,
    name: &OsStr,
    moving: bool,
    cancel: &Cancellation,
) -> Result<Option<Version>> {
    let file = match if moving {
        parent.lock_move(name)
    } else {
        parent.lock_read(name)
    } {
        Ok(file) => file,
        Err(Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let (bytes, fingerprint) = read_file(&file, cancel, MAX_BYTES, true)?;
    Ok(Some(Version {
        file,
        bytes: Arc::new(bytes),
        fingerprint,
    }))
}

fn matches_version(version: &Option<Version>, expected: &Fingerprint) -> bool {
    version
        .as_ref()
        .is_some_and(|version| &version.fingerprint == expected)
}

struct Placement {
    parent: Directory,
    name: OsString,
    target: Option<Version>,
    original: Option<Version>,
    state: FileState,
}

fn expected_state(entry: &Entry, restored: bool) -> FileState {
    if restored || entry.versions.is_none() {
        FileState::Original
    } else {
        FileState::Replaced
    }
}

impl Manifest {
    fn validate(&self, journal: &Journal) -> Result<()> {
        let device = journal.parent.identity.device;
        if self.version != 1
            || self.parent != journal.parent.identity
            || self.journal != journal.directory().identity
            || self.entries.is_empty()
            || self.entries.len() > MAX_FILES
            || self.entries.iter().all(|entry| entry.versions.is_none())
            || self.purpose == Purpose::SaveDocument && self.entries.len() != 1
        {
            return Err(Error::InvalidJournal);
        }
        let mut total = 0u64;
        let mut identities = HashSet::new();
        let mut targets = HashSet::new();
        for entry in &self.entries {
            name(&entry.name()).map_err(|_| Error::InvalidJournal)?;
            if entry.parent_id.device != device
                || entry.parent_id == self.journal
                || !targets.insert((entry.parent_id, &entry.name))
            {
                return Err(Error::InvalidJournal);
            }
            let extra = if let Some(versions) = &entry.versions {
                if versions.backup.stamp.size != entry.original.stamp.size
                    || versions.backup.digest != entry.original.digest
                    || versions.replacement.security != entry.original.security
                {
                    return Err(Error::InvalidJournal);
                }
                vec![&versions.replacement, &versions.backup]
            } else {
                Vec::new()
            };
            for version in std::iter::once(&entry.original).chain(extra) {
                if version.stamp.size > MAX_BYTES as u64
                    || version.stamp.identity.device != device
                    || version.stamp.links != 1
                    || version.security.is_none()
                    || !identities.insert(version.stamp.identity)
                {
                    return Err(Error::InvalidJournal);
                }
            }
            total += entry.original.stamp.size
                + entry
                    .versions
                    .as_ref()
                    .map_or(entry.original.stamp.size, |versions| {
                        versions.replacement.stamp.size
                    });
            if total > MAX_TRANSACTION_BYTES as u64 {
                return Err(Error::InvalidJournal);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
