use super::*;
use std::{collections::HashSet, io, mem::MaybeUninit, os::windows::io::AsRawHandle};
use windows_sys::Win32::Storage::FileSystem::{
    FileIdInfo, GetFileInformationByHandleEx, FILE_ID_INFO,
};

pub fn discover() -> Option<PathBuf> {
    discover_with_path(None)
}

/// Ein gesetzter Pfad hat Vorrang. Ein ungültiger Eintrag löst keine automatische Suche aus.
pub fn discover_with_path(configured: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = configured {
        return runtime(path).ok().map(|runtime| runtime.executable.path);
    }
    let mut candidates = Vec::new();
    let mut budget = 8192;
    let mut roots = HashSet::new();
    for variable in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
        let Some(root) = std::env::var_os(variable).map(PathBuf::from) else {
            continue;
        };
        let path = root.join("4D");
        let Ok((_parents, dir)) = crate::secure_path::open_chain(&path, true) else {
            continue;
        };
        let Ok(id) = directory_id(&dir) else {
            continue;
        };
        if roots.insert(id) {
            collect(&path, 0, &[], &mut budget, &mut candidates);
        }
        if budget == 0 {
            break;
        }
    }
    candidates.sort_by(|(a, ap), (b, bp)| b.cmp(a).then_with(|| ap.cmp(bp)));
    candidates
        .into_iter()
        .find_map(|(_, path)| runtime(&path).ok().map(|runtime| runtime.executable.path))
        .or_else(|| {
            process::host::resolve_program(std::ffi::OsStr::new("tool4d.exe"))
                .ok()
                .flatten()
                .and_then(|path| runtime(&path).ok().map(|runtime| runtime.executable.path))
        })
}

fn directory_id(file: &fs::File) -> io::Result<(u64, [u8; 16])> {
    let mut info = MaybeUninit::<FILE_ID_INFO>::uninit();
    if unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FileIdInfo,
            info.as_mut_ptr().cast(),
            size_of::<FILE_ID_INFO>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    let info = unsafe { info.assume_init() };
    Ok((info.VolumeSerialNumber, info.FileId.Identifier))
}

fn version(name: &str) -> Option<Vec<u32>> {
    let name = name.trim().to_ascii_lowercase();
    let name = name
        .strip_prefix("4d")
        .unwrap_or(&name)
        .trim_start_matches([' ', '-', '_']);
    let name = name.strip_prefix('v').unwrap_or(name);
    let digits = name
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .next()?;
    let mut components: Vec<u32> = digits
        .split('.')
        .map(str::parse)
        .collect::<std::result::Result<_, _>>()
        .ok()?;
    while components.last() == Some(&0) {
        components.pop();
    }
    (!components.is_empty()).then_some(components)
}

fn collect(
    path: &Path,
    depth: usize,
    inherited: &[u32],
    budget: &mut usize,
    found: &mut Vec<(Vec<u32>, PathBuf)>,
) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries {
        if *budget == 0 {
            return;
        }
        *budget -= 1;
        let Ok(entry) = entry else { continue };
        let Ok(meta) = entry.metadata() else { continue };
        if crate::secure_path::reparse(&meta) {
            continue;
        }
        let name = entry.file_name();
        if meta.is_dir() && depth < 4 {
            let child = entry.path();
            let Ok(_held) = crate::secure_path::open_one(&child, true) else {
                continue;
            };
            let own = version(&name.to_string_lossy()).filter(|_| inherited.is_empty());
            collect(
                &child,
                depth + 1,
                own.as_deref().unwrap_or(inherited),
                budget,
                found,
            );
        } else if meta.is_file() && name.eq_ignore_ascii_case("tool4d.exe") {
            found.push((inherited.to_vec(), entry.path()));
        }
    }
}

// tool4d fragt den echten Windows-Profilpfad trotz umgeleitetem APPDATA ab.
// Fehlt der leere Ordner, beendet sich der Sprachserver schon vor dem ersten
// LSP-Paket mit Exit 0. Nur der Aufrufer darf ihn mit normalen Rechten anlegen.
fn roaming_app_data() -> io::Result<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr::null_mut};
    use windows_sys::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{FOLDERID_RoamingAppData, SHGetKnownFolderPath, KF_FLAG_DONT_VERIFY},
    };
    let mut raw = null_mut();
    // Windows soll ein umgeleitetes Profil nicht schon bei der Pfadabfrage
    // auf einem Server suchen. Erst fastra-io prüft den Speicherort.
    let result = unsafe {
        SHGetKnownFolderPath(
            &FOLDERID_RoamingAppData,
            KF_FLAG_DONT_VERIFY as u32,
            null_mut(),
            &mut raw,
        )
    };
    if result < 0 || raw.is_null() {
        unsafe { CoTaskMemFree(raw.cast()) };
        return Err(io::Error::other(format!(
            "RoamingAppData HRESULT {result:#010x}"
        )));
    }
    let len = (0..).take_while(|&i| unsafe { *raw.add(i) } != 0).count();
    let path = OsString::from_wide(unsafe { std::slice::from_raw_parts(raw, len) });
    unsafe { CoTaskMemFree(raw.cast()) };
    Ok(PathBuf::from(path))
}

fn prepare_tool4d_profile(roaming: impl FnOnce() -> io::Result<PathBuf>) -> io::Result<fs::File> {
    // Vor der Profilabfrage abbrechen. Die spätere Prüfung im Launcher
    // käme für eine Änderung am echten Benutzerprofil zu spät.
    crate::windows::check_lsp_caller()?;
    open_tool4d_profile(&roaming()?)
}

fn open_tool4d_profile(roaming: &Path) -> io::Result<fs::File> {
    fastra_io::open_or_create_local_directory(roaming, "tool4d".as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool4d_profile_is_created_once_and_never_replaces_files() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("tool4d");
        fs::write(&path, "existing file").unwrap();
        assert!(open_tool4d_profile(temp.path()).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "existing file");
        fs::remove_file(&path).unwrap();
        let directory = open_tool4d_profile(temp.path()).unwrap();
        assert_eq!(fs::read_dir(&path).unwrap().count(), 0);
        assert!(fs::remove_dir(&path).is_err());
        drop(directory);
        let marker = path.join("existing");
        fs::write(&marker, "keep").unwrap();
        drop(open_tool4d_profile(temp.path()).unwrap());
        assert_eq!(fs::read_to_string(marker).unwrap(), "keep");
    }

    #[test]
    fn tool4d_profile_rejects_unc_paths() {
        for path in [
            r"\\localhost\share\roaming",
            r"\\?\UNC\localhost\share\roaming",
        ] {
            let error = open_tool4d_profile(Path::new(path)).unwrap_err();
            assert!(matches!(
                error
                    .get_ref()
                    .and_then(|e| e.downcast_ref::<fastra_io::Error>()),
                Some(fastra_io::Error::UnsafePath)
            ));
        }
    }

    #[test]
    #[ignore = "set FASTRA_TEST_NETWORK_DRIVE to a mapped drive root, e.g. Z:\\"]
    fn tool4d_profile_rejects_network_drive() {
        use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
        const DRIVE_REMOTE: u32 = 4;
        let root = std::env::var("FASTRA_TEST_NETWORK_DRIVE").unwrap();
        let wide: Vec<_> = root.encode_utf16().chain([0]).collect();
        assert_eq!(unsafe { GetDriveTypeW(wide.as_ptr()) }, DRIVE_REMOTE);
        // Keine Testdaten auf dem Server ablegen. Schon die Laufwerkswurzel
        // muss abgelehnt werden, bevor ein fehlender Elternordner auffällt.
        let temp = tempfile::tempdir().unwrap();
        let path = Path::new(&root).join(temp.path().file_name().unwrap());
        let error = open_tool4d_profile(&path).unwrap_err();
        assert!(matches!(
            error
                .get_ref()
                .and_then(|e| e.downcast_ref::<fastra_io::Error>()),
            Some(fastra_io::Error::UnsupportedFilesystem)
        ));
    }

    #[test]
    #[ignore = "requires an elevated Windows process"]
    fn elevated_caller_cannot_query_or_create_tool4d_profile() {
        let temp = tempfile::tempdir().unwrap();
        let mut queried = false;
        let error = prepare_tool4d_profile(|| {
            queried = true;
            Ok(temp.path().to_owned())
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert!(!queried);
        assert!(!temp.path().join("tool4d").exists());
    }

    #[test]
    fn discovery_budget_preserves_candidates_already_collected() {
        let root = tempfile::tempdir_in(".").unwrap();
        let first = root.path().join("first");
        let second = root.path().join("second");
        fs::create_dir(&first).unwrap();
        fs::create_dir(&second).unwrap();
        fs::write(first.join("tool4d.exe"), []).unwrap();
        fs::write(second.join("tool4d.exe"), []).unwrap();
        let mut budget = 1;
        let mut found = Vec::new();
        collect(&first, 0, &[20], &mut budget, &mut found);
        collect(&second, 0, &[21], &mut budget, &mut found);
        assert_eq!(found, [(vec![20], first.join("tool4d.exe"))]);
    }
}

pub(crate) struct Runtime {
    pub(crate) executable: RuntimeBinding,
    _parents: Vec<fs::File>,
    parent: RuntimeProof,
}

impl Runtime {
    pub(crate) fn proofs(&self) -> RuntimeProofs {
        RuntimeProofs {
            executable: self.executable.proof.clone(),
            resources: self.parent.clone(),
            lib: None,
        }
    }
}

fn proof(file: &fs::File) -> io::Result<RuntimeProof> {
    let data = crate::secure_path::fingerprint(file)?;
    Ok(RuntimeProof {
        device: data.identity.0,
        inode: data.identity.1,
        mode: data.attributes,
        bytes: data.len,
        ctime: data.changed,
        ctime_ns: data.modified,
    })
}

pub(crate) fn runtime(path: &Path) -> Result<Runtime> {
    if !path
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("tool4d.exe"))
    {
        return Err(error(ErrorKind::Layout, "Runtime executable name"));
    }
    let (parents, file) = crate::secure_path::open_chain(path, false).map_err(io_error)?;
    let parent = proof(
        parents
            .last()
            .ok_or_else(|| error(ErrorKind::Layout, "Runtime parent missing"))?,
    )
    .map_err(io_error)?;
    let proof = proof(&file).map_err(io_error)?;
    Ok(Runtime {
        executable: RuntimeBinding {
            path: path.to_owned(),
            _file: file,
            proof,
        },
        _parents: parents,
        parent,
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn execute(
    runtime_path: &Path,
    root: &Path,
    root_identity: (u64, u64),
    snapshot: &fastra_io::Snapshot,
    source: &str,
    operation: Operation,
    token: &str,
    relative: String,
    cursor: Position,
    cancel: &Cancellation,
    process_cancel: &process::Cancellation,
) -> Result<(process::Output, String)> {
    use sha2::{Digest, Sha256};
    let runtime = runtime(runtime_path)?;
    let (_parents, original) = crate::secure_path::open_chain(root, true).map_err(io_error)?;
    if crate::secure_path::fingerprint(&original)
        .map_err(io_error)?
        .identity
        != root_identity
    {
        return Err(error(ErrorKind::Stale, "Project identity changed"));
    }
    let directory = tempfile::Builder::new()
        .prefix("fastra-4d-")
        .tempdir()
        .map_err(io_error)?;
    crate::windows::allow_private_writes(directory.path()).map_err(io_error)?;
    let workspace = directory.path().join("workspace");
    project::copy_lsp_project(root, &relative, &workspace, cancel)?;
    let workspace_uri = super::worker::file_uri(&workspace)?;
    let source_file = crate::secure_path::open_chain(&workspace.join(&relative), false)
        .map_err(io_error)?
        .1;
    let source_identity = crate::secure_path::fingerprint(&source_file)
        .map_err(io_error)?
        .identity;
    drop(source_file);
    let root_identity = crate::secure_path::fingerprint(
        &crate::secure_path::open_chain(&workspace, true)
            .map_err(io_error)?
            .1,
    )
    .map_err(io_error)?
    .identity;
    let request = Request {
        runtime: runtime.proofs(),
        runtime_path: runtime.executable.path.clone(),
        root_identity,
        source_identity,
        source_bytes: snapshot.bytes().len(),
        source_hash: Sha256::digest(snapshot.bytes()).into(),
        token: token.into(),
        source: if matches!(operation, Operation::ProjectDiagnostics) {
            std::str::from_utf8(snapshot.bytes())
                .map_err(io_error)?
                .into()
        } else {
            source.into()
        },
        relative,
        operation,
        cursor: Some(cursor),
    };
    let bytes = crate::windows::frame(&serde_json::to_vec(&request).map_err(io_error)?);
    if bytes.len() > MAX_JSON {
        return Err(error(ErrorKind::Limit, "Input JSON: 8 MiB"));
    }
    check(cancel)?;
    let _profile = prepare_tool4d_profile(roaming_app_data).map_err(io_error)?;
    let output = crate::windows::run_worker(
        "--fastra-4d-worker",
        directory.path(),
        runtime_path,
        &bytes,
        Policy {
            timeout: Duration::from_secs(25),
            termination_grace: Duration::from_millis(100),
            stdout_bytes: MAX_OUTPUT + 64,
            stderr_bytes: 16 * 1024,
        },
        process_cancel,
    )
    .map_err(process_error)?;
    Ok((output, workspace_uri))
}
