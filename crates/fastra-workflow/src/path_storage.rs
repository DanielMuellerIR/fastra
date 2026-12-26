use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

#[cfg(unix)]
pub(crate) fn encode_path(path: &Path) -> Cow<'_, [u8]> {
    use std::os::unix::ffi::OsStrExt;
    Cow::Borrowed(path.as_os_str().as_bytes())
}

#[cfg(unix)]
pub(crate) fn decode_path(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    std::ffi::OsString::from_vec(bytes.to_vec()).into()
}

#[cfg(unix)]
pub(crate) fn valid_absolute(bytes: &[u8]) -> bool {
    bytes.first() == Some(&b'/') && bytes.len() <= 4096 && !bytes.contains(&0)
}

// Windows-Pfade werden verlustfrei gespeichert, auch wenn sie ungepaarte Surrogate enthalten.
#[cfg(windows)]
pub(crate) fn encode_path(path: &Path) -> Cow<'_, [u8]> {
    use std::os::windows::ffi::OsStrExt;
    Cow::Owned(
        path.as_os_str()
            .encode_wide()
            .flat_map(u16::to_le_bytes)
            .collect(),
    )
}

#[cfg(windows)]
fn units(bytes: &[u8]) -> impl Iterator<Item = u16> + '_ {
    bytes
        .chunks_exact(2)
        .map(|p| u16::from_le_bytes([p[0], p[1]]))
}

#[cfg(windows)]
pub(crate) fn decode_path(bytes: &[u8]) -> PathBuf {
    use std::os::windows::ffi::OsStringExt;
    std::ffi::OsString::from_wide(&units(bytes).collect::<Vec<_>>()).into()
}

#[cfg(windows)]
pub(crate) fn valid_absolute(bytes: &[u8]) -> bool {
    bytes.len() <= 65_534
        && bytes.len() % 2 == 0
        && units(bytes).all(|u| u != 0)
        && decode_path(bytes).is_absolute()
}
