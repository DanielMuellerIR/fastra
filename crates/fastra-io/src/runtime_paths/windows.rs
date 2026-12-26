use crate::windows::{fs, Error};
use std::{fs::File, io, path::Path};

pub fn initialize_runtime_policy() -> io::Result<()> {
    // Die Linux-Laufzeitmarker dürfen unter Windows keine alternative Dateisicht aktivieren.
    if std::env::var_os("FASTRA_NATIVE_RUNTIME").is_some()
        || std::env::var_os("FASTRA_NATIVE_SHADOW_MANIFEST").is_some()
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Linux runtime policy on Windows",
        ));
    }
    Ok(())
}

pub fn check_runtime_path(path: &Path) -> io::Result<()> {
    initialize_runtime_policy()?;
    let path = fs::normalize(path).map_err(io_error)?;
    let mut existing = path.as_path();
    // Ein noch nicht vorhandener Endname ist ein legitimes Speicherziel.
    loop {
        if existing.parent().is_none() {
            return fs::Directory::open(existing).map(|_| ()).map_err(io_error);
        }
        match fs::Directory::split(existing)
            .and_then(|(directory, name)| directory.exists(&name).map(|_| ()))
        {
            Err(Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
                existing = existing.parent().expect("checked parent");
            }
            result => return result.map_err(io_error),
        }
    }
}

pub fn check_runtime_file(file: &File) -> io::Result<()> {
    initialize_runtime_policy()?;
    fs::check_kind(file, None)
        .and_then(|_| fs::check_fixed_handle(file))
        .map_err(io_error)
}

pub(crate) fn io_error(error: Error) -> io::Error {
    match error {
        Error::Io(error) => error,
        other => io::Error::new(io::ErrorKind::PermissionDenied, other),
    }
}
