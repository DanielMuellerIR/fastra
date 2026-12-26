//! Lokale Pfade mit unverändertem XDG-Format für Unix und Testumgebungen.
use std::path::{Path, PathBuf};

pub(crate) fn base(variable: &str, unix_default: &str) -> Option<PathBuf> {
    std::env::var_os(variable).map(PathBuf::from).or_else(|| {
        #[cfg(unix)]
        return std::env::var_os("HOME").map(|home| PathBuf::from(home).join(unix_default));
        #[cfg(windows)]
        {
            let _ = unix_default;
            let name = if variable == "XDG_CONFIG_HOME" {
                "APPDATA"
            } else {
                "LOCALAPPDATA"
            };
            std::env::var_os(name)
                .map(PathBuf::from)
                .map(|path| path.join("Fastra"))
        }
    })
}

pub(crate) fn app_home(variable: &str, unix_default: &str) -> Option<PathBuf> {
    let path = base(variable, unix_default)?;
    if !path.is_absolute() {
        return None;
    }
    #[cfg(windows)]
    if std::env::var_os(variable).is_none() {
        return Some(path);
    }
    Some(path.join("fastra"))
}

pub(crate) fn raw(path: &Path) -> Vec<u8> {
    path.as_os_str().as_encoded_bytes().to_vec()
}

pub(crate) fn path(bytes: &[u8]) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
    }
    #[cfg(windows)]
    {
        // Persistierte Bytes werden validiert, bevor daraus ein Win32-Pfad wird.
        // UTF-16-Surrogatpaare sind in WTF-8 als ein einzelner Codepoint kodiert.
        use std::os::windows::ffi::OsStringExt;
        let mut output = Vec::new();
        let mut remaining = bytes;
        while !remaining.is_empty() {
            match std::str::from_utf8(remaining) {
                Ok(text) => {
                    output.extend(text.encode_utf16());
                    break;
                }
                Err(error) => {
                    let (valid, suffix) = remaining.split_at(error.valid_up_to());
                    output.extend(std::str::from_utf8(valid).unwrap().encode_utf16());
                    let [0xed, second @ 0xa0..=0xbf, third @ 0x80..=0xbf, rest @ ..] = suffix
                    else {
                        return PathBuf::new();
                    };
                    output
                        .push(0xd000 | (u16::from(*second & 0x3f) << 6) | u16::from(*third & 0x3f));
                    remaining = rest;
                }
            }
        }
        PathBuf::from(std::ffi::OsString::from_wide(&output))
    }
}

pub(crate) fn directory_location(file: &std::fs::File) -> std::io::Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        Ok(PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd())))
    }
    #[cfg(windows)]
    crate::windows_native::files::path(file)
}

pub(crate) fn read_regular(path: &Path) -> std::io::Result<std::fs::File> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(path)
    }
    #[cfg(windows)]
    crate::windows_native::files::open(path, false)
}

pub(crate) fn git_path(path: &Path) -> Vec<u8> {
    #[cfg(unix)]
    return raw(path);
    #[cfg(windows)]
    raw(path)
        .into_iter()
        .map(|byte| if byte == b'\\' { b'/' } else { byte })
        .collect()
}
