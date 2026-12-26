use crate::{tree::windows as paths, Error, Importer};
use serde::Deserialize;
use std::{
    env,
    ffi::OsString,
    io::Read,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr::null_mut,
};
use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};

const PROGRAM: &str = "poormans-text.exe";

fn installed() -> Option<PathBuf> {
    let subkey: Vec<u16> = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\PoorMansText"
        .encode_utf16()
        .chain([0])
        .collect();
    let value: Vec<u16> = "InstallLocation".encode_utf16().chain([0]).collect();
    let mut buffer = vec![0u16; 32_768];
    let mut bytes = (buffer.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 || bytes % 2 != 0 {
        return None;
    }
    let data = buffer.get(..bytes as usize / 2)?.strip_suffix(&[0])?;
    if data.is_empty() || data.contains(&0) {
        return None;
    }
    // Vor join prüfen, damit etwa ein laufwerksrelativer Registry-Wert relativ bleibt.
    let directory = paths::normalize_absolute(Path::new(&OsString::from_wide(data))).ok()?;
    Some(directory.join(PROGRAM))
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct State {
    active: Active,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Active {
    directory: PathBuf,
}
fn state_candidate(root: &Path) -> Option<PathBuf> {
    const MAX_STATE: u64 = 256 * 1024;
    let root = paths::normalize_absolute(root).ok()?.join("PoorMansText");
    let application = root.join("Application");
    let state = paths::regular_file(&root.join("Installer").join("state.json")).ok()?;
    let mut bytes = Vec::new();
    state.take(MAX_STATE + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_STATE {
        return None;
    }
    let state: State = serde_json::from_slice(&bytes).ok()?;
    let active = state.active.directory;
    let directory = if active.is_absolute() {
        let active = paths::normalize_absolute(&active).ok()?;
        paths::safe_relative(active.strip_prefix(&application).ok()?).ok()?;
        active
    } else {
        paths::safe_relative(&active).ok()?;
        application.join(active)
    };
    Some(directory.join(PROGRAM))
}

impl Importer {
    /// Sucht PMT in der Benutzerinstallation und zuletzt im lokalen Suchpfad.
    pub fn discover() -> Result<Option<Self>, Error> {
        if let Some(path) = env::var_os("FASTRA_POORMANS_TEXT") {
            return Self::new(path.into()).map(Some);
        }
        if let Some(importer) = installed().and_then(|path| Self::new(path).ok()) {
            return Ok(Some(importer));
        }
        if let Some(importer) = env::var_os("LOCALAPPDATA")
            .and_then(|value| state_candidate(Path::new(&value)))
            .and_then(|path| Self::new(path).ok())
        {
            return Ok(Some(importer));
        }
        Ok(env::var_os("PATH").and_then(|path| {
            env::split_paths(&path).find_map(|candidate| {
                let directory = paths::normalize_absolute(&candidate).ok()?;
                Self::new(directory.join(PROGRAM)).ok()
            })
        }))
    }
}
