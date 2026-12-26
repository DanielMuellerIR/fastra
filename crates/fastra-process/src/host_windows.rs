use crate::Error;
use std::{
    env,
    ffi::{OsStr, OsString},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
};

/// Windows führt Hostwerkzeuge im lokalen Prozesskontext aus.
pub fn is_active() -> Result<bool, Error> {
    Ok(false)
}

/// Sucht ausführbare Dateien in absoluten PATH-Einträgen oder unter einem absoluten Pfad.
pub fn resolve_program(name: &OsStr) -> Result<Option<PathBuf>, Error> {
    Ok(resolve(name, env::var_os("PATH").as_deref()))
}

pub(crate) fn resolve(name: &OsStr, path: Option<&OsStr>) -> Option<PathBuf> {
    let candidate = Path::new(name);
    if name.is_empty() || name.encode_wide().any(|unit| unit == 0) {
        return None;
    }
    if candidate.is_absolute() {
        return executable(candidate.to_owned());
    }
    // Treiber-relative Pfade, alternative Datenströme und CWD-Einträge auslassen.
    if name.encode_wide().any(|unit| matches!(unit, 47 | 58 | 92)) {
        return None;
    }
    env::split_paths(path?)
        .filter(|directory| directory.is_absolute())
        .find_map(|directory| executable(directory.join(name)))
}

fn executable(path: PathBuf) -> Option<PathBuf> {
    let mut path = path;
    if path.file_name()?.encode_wide().any(|unit| unit == 58) {
        return None;
    }
    match path.extension() {
        Some(extension) if extension.eq_ignore_ascii_case("exe") => {}
        Some(_) => return None,
        None => {
            let mut name = OsString::from(path.file_name()?);
            name.push(".exe");
            path.set_file_name(name);
        }
    }
    path.is_file().then_some(path)
}
