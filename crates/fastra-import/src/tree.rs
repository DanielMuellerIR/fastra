use crate::{Cancellation, Error, Limits};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
pub(crate) mod windows;
#[cfg(target_os = "linux")]
use linux as platform;
pub(crate) use platform::{
    adoption_directory, directory, file_identity, output_directory, rename_no_replace,
    safe_relative, staging_identity, staging_valid, sync_directory, Handle, Identity,
};
use platform::{child, child_is_directory, create_file, names, snapshot, Signature};
#[cfg(windows)]
use windows as platform;

#[derive(PartialEq, Eq)]
struct Snapshot {
    device: u64,
    len: u64,
    signature: Signature,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRecord {
    pub bytes: u64,
    pub sha256: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EntryRecord {
    Directory,
    File(FileRecord),
}
pub(crate) type Manifest = BTreeMap<PathBuf, EntryRecord>;
fn io(error: std::io::Error) -> Error {
    Error::Io(error.to_string())
}
struct Budget {
    entries: usize,
    bytes: u64,
}
impl Budget {
    fn add_entry(&mut self, limits: Limits) -> Result<(), Error> {
        if self.entries >= limits.max_entries {
            return Err(Error::Limit("entry count"));
        }
        self.entries += 1;
        Ok(())
    }

    fn add_bytes(&mut self, count: &mut u64, read: usize, limits: Limits) -> Result<(), Error> {
        let read = read as u64;
        if read > limits.max_total_bytes - self.bytes || read > limits.max_file_bytes - *count {
            return Err(Error::Limit("output bytes"));
        }
        self.bytes += read;
        *count += read;
        Ok(())
    }
}
struct CopyState {
    budget: Budget,
    manifest: Manifest,
    device: u64,
}
fn copy_tree(
    source: &Handle,
    target: &Path,
    prefix: &Path,
    limits: Limits,
    cancel: &Cancellation,
    state: &mut CopyState,
    depth: usize,
) -> Result<(), Error> {
    crate::check_cancel(cancel)?;
    if depth > limits.max_depth {
        return Err(Error::Limit("directory depth"));
    }
    let before = snapshot(source)?;
    if before.device != state.device {
        return Err(Error::UnsafeTree("output crosses filesystem boundary"));
    }
    #[cfg(windows)]
    let _target = directory(target)?;
    for name in names(
        source,
        limits.max_entries.saturating_sub(state.budget.entries),
    )? {
        crate::check_cancel(cancel)?;
        state.budget.add_entry(limits)?;
        let is_directory = child_is_directory(source, &name)?;
        let relative = prefix.join(&name);
        if relative.as_os_str().as_encoded_bytes().len() > limits.max_path_bytes {
            return Err(Error::Limit("path length"));
        }
        if is_directory {
            let directory = child(source, &name, true)?;
            fs::create_dir(target.join(&name)).map_err(io)?;
            state
                .manifest
                .insert(relative.clone(), EntryRecord::Directory);
            copy_tree(
                &directory,
                &target.join(&name),
                &relative,
                limits,
                cancel,
                state,
                depth + 1,
            )?;
        } else {
            let mut input = child(source, &name, false)?;
            let before = snapshot(&input)?;
            if before.device != state.device {
                return Err(Error::UnsafeTree("file crosses filesystem boundary"));
            }
            if before.len > limits.max_file_bytes {
                return Err(Error::Limit("file size"));
            }
            let mut output = create_file(&target.join(&name))?;
            let mut digest = Sha256::new();
            let mut count = 0u64;
            let mut buffer = [0u8; 64 * 1024];
            loop {
                crate::check_cancel(cancel)?;
                let read = input.read(&mut buffer).map_err(io)?;
                if read == 0 {
                    break;
                }
                state.budget.add_bytes(&mut count, read, limits)?;
                digest.update(&buffer[..read]);
                output.write_all(&buffer[..read]).map_err(io)?;
            }
            if count != before.len || before != snapshot(&input)? {
                return Err(Error::UnsafeTree("file changed while copying"));
            }
            output.sync_all().map_err(io)?;
            state.manifest.insert(
                relative,
                EntryRecord::File(FileRecord {
                    bytes: count,
                    sha256: format!("{:x}", digest.finalize()),
                }),
            );
        }
    }
    if before != snapshot(source)? {
        return Err(Error::UnsafeTree("directory changed while copying"));
    }
    sync_directory(&directory(target)?).map_err(io)?;
    Ok(())
}
pub(crate) fn sealed_copy(
    source: &Handle,
    target: &Path,
    limits: Limits,
    cancel: &Cancellation,
) -> Result<Manifest, Error> {
    fs::DirBuilder::new().create(target).map_err(io)?;
    let mut state = CopyState {
        budget: Budget {
            entries: 0,
            bytes: 0,
        },
        manifest: Manifest::new(),
        device: snapshot(source)?.device,
    };
    copy_tree(source, target, Path::new(""), limits, cancel, &mut state, 0)?;
    Ok(state.manifest)
}
/// Kontrolliert die private Kopie erneut, ohne fremde Pfade als Quelle zu benutzen.
pub(crate) fn verify_tree(
    source: &Handle,
    limits: Limits,
    cancel: &Cancellation,
) -> Result<Manifest, Error> {
    fn walk(
        source: &Handle,
        prefix: &Path,
        limits: Limits,
        cancel: &Cancellation,
        budget: &mut Budget,
        manifest: &mut Manifest,
        depth: usize,
    ) -> Result<(), Error> {
        crate::check_cancel(cancel)?;
        if depth > limits.max_depth {
            return Err(Error::Limit("directory depth"));
        }
        let before = snapshot(source)?;
        for name in names(source, limits.max_entries.saturating_sub(budget.entries))? {
            crate::check_cancel(cancel)?;
            budget.add_entry(limits)?;
            let relative = prefix.join(&name);
            if child_is_directory(source, &name)? {
                let opened = child(source, &name, true)?;
                if snapshot(&opened)?.device != before.device {
                    return Err(Error::UnsafeTree(
                        "private directory crosses filesystem boundary",
                    ));
                }
                manifest.insert(relative.clone(), EntryRecord::Directory);
                walk(
                    &opened,
                    &relative,
                    limits,
                    cancel,
                    budget,
                    manifest,
                    depth + 1,
                )?;
            } else {
                let mut file = child(source, &name, false)?;
                let file_info = snapshot(&file)?;
                if file_info.device != before.device {
                    return Err(Error::UnsafeTree(
                        "private file crosses filesystem boundary",
                    ));
                }
                let before = file_info;
                if before.len > limits.max_file_bytes {
                    return Err(Error::Limit("file size"));
                }
                let mut hash = Sha256::new();
                let mut count = 0u64;
                let mut buffer = [0u8; 65536];
                loop {
                    crate::check_cancel(cancel)?;
                    let read = file.read(&mut buffer).map_err(io)?;
                    if read == 0 {
                        break;
                    }
                    budget.add_bytes(&mut count, read, limits)?;
                    hash.update(&buffer[..read]);
                }
                if count != before.len || before != snapshot(&file)? {
                    return Err(Error::UnsafeTree("private copy changed"));
                }
                manifest.insert(
                    relative,
                    EntryRecord::File(FileRecord {
                        bytes: count,
                        sha256: format!("{:x}", hash.finalize()),
                    }),
                );
            }
        }
        if before != snapshot(source)? {
            return Err(Error::UnsafeTree("private directory changed"));
        }
        Ok(())
    }
    let mut manifest = Manifest::new();
    walk(
        source,
        Path::new(""),
        limits,
        cancel,
        &mut Budget {
            entries: 0,
            bytes: 0,
        },
        &mut manifest,
        0,
    )?;
    Ok(manifest)
}

#[cfg(test)]
#[test]
fn nested_entries_spend_the_budget_of_later_siblings() {
    let fixture = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let source = fixture.path().join("source");
    fs::create_dir_all(source.join("a")).unwrap();
    fs::write(source.join("a").join("child.md"), b"child").unwrap();
    fs::write(source.join("z.md"), b"sibling").unwrap();
    let source = directory(&source).unwrap();
    let limits = Limits {
        max_entries: 2,
        ..Limits::default()
    };
    let cancel = Cancellation::default();
    let target = fixture.path().join("target");
    assert!(matches!(
        sealed_copy(&source, &target, limits, &cancel),
        Err(Error::Limit("entry count"))
    ));
    assert!(!target.join("z.md").exists());
    assert!(matches!(
        verify_tree(&source, limits, &cancel),
        Err(Error::Limit("entry count"))
    ));
}

pub(crate) fn read_text(
    root: &Handle,
    relative: &Path,
    max_bytes: u64,
    cancel: &Cancellation,
) -> Result<String, Error> {
    safe_relative(relative)?;
    let components: Vec<_> = relative.components().collect();
    let mut parent = root.try_clone().map_err(io)?;
    for component in &components[..components.len() - 1] {
        parent = child(&parent, Path::new(component.as_os_str()), true)?;
    }
    let mut file = child(
        &parent,
        Path::new(components[components.len() - 1].as_os_str()),
        false,
    )?;
    let before = snapshot(&file)?;
    if before.len > max_bytes {
        return Err(Error::Limit("Markdown bytes"));
    }
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 65536];
    loop {
        crate::check_cancel(cancel)?;
        let read = file.read(&mut buffer).map_err(io)?;
        if read == 0 {
            break;
        }
        if (bytes.len() as u64)
            .checked_add(read as u64)
            .filter(|n| *n <= max_bytes)
            .is_none()
        {
            return Err(Error::Limit("Markdown bytes"));
        }
        bytes.extend_from_slice(&buffer[..read]);
    }
    if before != snapshot(&file)? || bytes.len() as u64 != before.len {
        return Err(Error::UnsafeTree("Markdown changed while reading"));
    }
    String::from_utf8(bytes).map_err(|_| Error::Protocol("Markdown is not UTF-8".into()))
}
