//! Privater libexec-Einstieg; der Sandboxvertrag benötigt ausschließlich Standardpipes.
fn main() {
    #[cfg(windows)]
    if let Some(code) = fastra_four_d_runtime::windows::bootstrap() {
        std::process::exit(code);
    }

    #[cfg(windows)]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--fastra-4d-worker"))
        && !fastra_four_d_runtime::windows::has_restricted_token()
    {
        std::process::exit(2);
    }
    if fastra_process::host::is_active().unwrap_or(true) {
        std::process::exit(2);
    }
    // Auch ein versehentlich ohne Marker geerbter Hostkanal darf die Sandbox nicht erreichen.
    #[cfg(target_os = "linux")]
    if unsafe { libc::close_range(3, u32::MAX, 0) } != 0 {
        std::process::exit(1);
    }
    let result = fastra_four_d_runtime::read::worker_entry()
        .or_else(fastra_four_d_runtime::macro_run::worker_entry);
    std::process::exit(result.unwrap_or(2));
}
