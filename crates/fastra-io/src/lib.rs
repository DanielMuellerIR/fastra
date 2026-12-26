//! Dateisnapshots und explizite Vorschautransaktionen; keine neue Suche beim Apply.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(any(target_os = "linux", windows))]
pub mod code_explanation;

#[cfg(any(target_os = "linux", windows))]
pub mod local_control;

#[cfg(any(target_os = "linux", windows))]
#[cfg_attr(windows, path = "runtime_paths/windows.rs")]
mod runtime_paths;
#[cfg(any(target_os = "linux", windows))]
pub use runtime_paths::{check_runtime_file, check_runtime_path, initialize_runtime_policy};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::fs::file_identity;
#[cfg(windows)]
pub use windows::*;

use std::path::{Path, PathBuf};

/// Vereinheitlicht lokale Windows-Laufwerkspfade, ohne andere Namensräume umzudeuten.
pub fn normalize_local_path(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    if let Some(normalized) = windows::fs::normalize_local_path(&path) {
        return normalized;
    }
    path
}

/// Kanonisiert einen Pfad. Vor dieser Funktion nötige Reparse-Prüfungen separat ausführen.
pub fn canonicalize_local(path: &Path) -> std::io::Result<PathBuf> {
    std::fs::canonicalize(path).map(normalize_local_path)
}

#[cfg(windows)]
pub use windows::fs::{open_or_create_local_directory, resolve_local_path};

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn only_safe_local_drive_paths_are_normalized() {
        assert_eq!(
            normalize_local_path(r"\\?\c:\Foo\bar".into()),
            Path::new(r"C:\Foo\bar")
        );
        assert_eq!(
            normalize_local_path("c:/Foo/bar".into()),
            Path::new(r"C:\Foo\bar")
        );
        assert_eq!(
            normalize_local_path(r"\\?\c:\Foo/bar".into()),
            Path::new(r"C:\Foo\bar")
        );
        for path in [
            r"\\?\UNC\srv\share",
            r"\\.\C:\Foo",
            r"\\?\C:\Foo.",
            r"\\?\C:\Foo ",
        ] {
            assert_eq!(
                normalize_local_path(path.into()).as_os_str(),
                Path::new(path).as_os_str()
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn normalization_preserves_unix_names() {
        let path = PathBuf::from(r"./c:\Foo\bar ");
        assert_eq!(
            normalize_local_path(path.clone()).as_os_str(),
            path.as_os_str()
        );
    }
}
