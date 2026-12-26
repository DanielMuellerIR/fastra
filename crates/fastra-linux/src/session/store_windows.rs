use super::{Archive, Session, MAX_JSON};
use crate::windows_native::files::PrivateDirectory;
use std::{
    fs::{self, File},
    io,
    path::Path,
    sync::{Arc, Mutex},
};

#[derive(Debug)]
pub struct Directory {
    inner: PrivateDirectory,
}

impl Directory {
    pub fn open(base: &Path) -> Result<Arc<Self>, String> {
        let inner =
            PrivateDirectory::open(&base.join("sessions")).map_err(|error| error.to_string())?;
        Ok(Arc::new(Self { inner }))
    }

    fn lock_directory(&self) -> Result<File, String> {
        for _ in 0..50 {
            match self
                .inner
                .lock(".directory.lock", false)
                .map_err(|error| error.to_string())?
            {
                Some(lock) => return Ok(lock),
                None => std::thread::sleep(std::time::Duration::from_millis(10)),
            }
        }
        Err("Session directory busy".into())
    }

    pub fn create(self: &Arc<Self>) -> Result<Lease, String> {
        let _directory_lock = self.lock_directory()?;
        for _ in 0..8 {
            let name = format!("session-{}.json", gtk::glib::uuid_string_random());
            let lock_name = format!("{name}.lock");
            let lock = match self.inner.lock(&lock_name, true) {
                Ok(Some(lock)) => lock,
                Ok(None) => continue,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.to_string()),
            };
            let exists = self.inner.location().join(&name).try_exists();
            if !matches!(&exists, Ok(false)) {
                // Der Verzeichnis-Lock bleibt beim Schließen und Löschen des neuen Locks aktiv.
                drop(lock);
                self.inner
                    .remove(&lock_name)
                    .map_err(|error| error.to_string())?;
                exists.map_err(|error| error.to_string())?;
                continue;
            }
            return Ok(Lease {
                directory: self.clone(),
                name,
                lock: Mutex::new(Some(lock)),
            });
        }
        Err("Session lease collision limit: 8".into())
    }

    pub fn inactive(self: &Arc<Self>) -> Result<Vec<Archive>, String> {
        let _directory_lock = self.lock_directory()?;
        let mut archives = Vec::new();
        let mut remaining = MAX_JSON;
        let entries = fs::read_dir(self.inner.location()).map_err(|error| error.to_string())?;
        for (index, entry) in entries.enumerate() {
            if index >= 256 {
                return Err("Session directory entry limit: 256".into());
            }
            let name = match entry {
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                entry => entry,
            }
            .map_err(|error| error.to_string())?
            .file_name();
            let Some(name) = name.to_str() else {
                return Err("Unknown session filename".into());
            };
            let record = name.strip_suffix(".lock").unwrap_or(name);
            if !record.starts_with("session-") || !record.ends_with(".json") {
                continue;
            }
            if archives
                .iter()
                .any(|archive: &Archive| archive.lease.name == record)
            {
                continue;
            }
            let lock_name = format!("{record}.lock");
            let Some(lock) = self
                .inner
                .lock(&lock_name, false)
                .map_err(|error| error.to_string())?
            else {
                continue;
            };
            let lease = Lease {
                directory: self.clone(),
                name: record.into(),
                lock: Mutex::new(Some(lock)),
            };
            let Some(bytes) = self
                .inner
                .read(record, remaining)
                .map_err(|error| error.to_string())?
            else {
                lease.retire()?;
                continue;
            };
            remaining -= bytes.len();
            let session = decode(&bytes)?;
            if session.tab_count() == 0 && session.recovery_journals.is_empty() {
                lease.retire()?;
                continue;
            }
            if archives.len() >= 16 {
                return Err("Inactive session limit: 16".into());
            }
            archives.push(Archive { lease, session });
        }
        archives.sort_by(|left, right| left.lease.name.cmp(&right.lease.name));
        Ok(archives)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_session() -> Session {
        Session {
            version: 1,
            active: 0,
            width: 800,
            height: 700,
            documents: vec![],
            read_only_sources: vec![],
            recovery_journals: vec![],
        }
    }

    fn assert_removed(directory: &Directory, name: &str) {
        assert!(!directory.inner.location().join(name).exists());
        assert!(!directory
            .inner
            .location()
            .join(format!("{name}.lock"))
            .exists());
    }

    #[test]
    fn consecutive_launches_remove_the_session_and_its_lock() {
        let fixture = tempfile::tempdir_in(".").unwrap();
        let base = fs::canonicalize(fixture.path()).unwrap();
        for _ in 0..2 {
            let directory = Directory::open(&base).unwrap();
            let lease = directory.create().unwrap();
            lease.write(&empty_session()).unwrap();
            assert!(directory.inactive().unwrap().is_empty());
            assert!(lease.read_optional().unwrap().is_some());
            lease.remove().unwrap();
            assert_removed(&directory, &lease.name);
        }
    }

    #[test]
    fn inactive_removes_an_orphaned_empty_session() {
        let fixture = tempfile::tempdir_in(".").unwrap();
        let base = fs::canonicalize(fixture.path()).unwrap();
        let directory = Directory::open(&base).unwrap();
        let lease = directory.create().unwrap();
        lease.write(&empty_session()).unwrap();
        let name = lease.name.clone();
        drop(lease);
        assert!(directory.inactive().unwrap().is_empty());
        assert_removed(&directory, &name);
    }
}

fn decode(bytes: &[u8]) -> Result<Session, String> {
    let session: Session = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    session.validate()?;
    Ok(session)
}

#[derive(Debug)]
pub struct Lease {
    directory: Arc<Directory>,
    pub name: String,
    lock: Mutex<Option<File>>,
}

impl Lease {
    pub fn read_optional(&self) -> Result<Option<Session>, String> {
        let _lock = self.held()?;
        self.directory
            .inner
            .read(&self.name, MAX_JSON)
            .map_err(|error| error.to_string())?
            .as_deref()
            .map(decode)
            .transpose()
    }

    pub fn write(&self, session: &Session) -> Result<(), String> {
        let _lock = self.held()?;
        session.validate()?;
        let bytes = serde_json::to_vec(session).map_err(|error| error.to_string())?;
        if bytes.len() > MAX_JSON {
            return Err("Session JSON limit: 64 MiB".into());
        }
        self.directory
            .inner
            .publish(&self.name, &bytes)
            .map_err(|error| error.to_string())
    }

    pub fn remove(&self) -> Result<(), String> {
        let _directory_lock = self.directory.lock_directory()?;
        self.retire()
    }

    fn held(&self) -> Result<std::sync::MutexGuard<'_, Option<File>>, String> {
        let lock = self.lock.lock().map_err(|error| error.to_string())?;
        if lock.is_none() {
            return Err("Session lease closed".into());
        }
        Ok(lock)
    }

    fn retire(&self) -> Result<(), String> {
        let mut lock = self.held()?;
        self.directory
            .inner
            .remove(&self.name)
            .map_err(|error| error.to_string())?;
        // Kein anderer Fastra-Prozess öffnet die Lock-Datei zwischen
        // Schließen und Entfernen, solange der Verzeichnis-Lock gehalten wird.
        lock.take();
        self.directory
            .inner
            .remove(&format!("{}.lock", self.name))
            .map_err(|error| error.to_string())
    }
}
