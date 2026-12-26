//! Privater libexec-Einstieg für den vom Host-Git gestarteten Commit-Hook.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    std::process::exit(fastra_git::commit_hook_entry().unwrap_or(2));
}
