//! Gemeinsame private Byteablage für die Plattformen.
#[cfg(unix)]
#[path = "store_file/unix.rs"]
mod platform;
#[cfg(windows)]
#[path = "store_file/windows.rs"]
mod platform;
#[cfg(windows)]
pub(crate) use platform::directory_handle;
pub(crate) use platform::PrivateStore;
