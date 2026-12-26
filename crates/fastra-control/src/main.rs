//! JSON-Helfer ohne GTK und ohne frei konfigurierbare Programmausführung.
use fastra_core::local_control::*;
use fastra_io::local_control::{now, transport};
#[cfg(unix)]
use std::fs::OpenOptions;
use std::{
    fs::File,
    io::{Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
fn invalid() -> Failure {
    Failure::new("invalidRequest")
}
#[cfg(unix)]
fn input(path: &std::ffi::OsStr, deadline: Instant) -> Result<Vec<u8>> {
    use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};
    let file = if path == "-" {
        let fd = unsafe { libc::fcntl(libc::STDIN_FILENO, libc::F_DUPFD_CLOEXEC, 3) };
        if fd < 0 {
            return Err(invalid());
        }
        use std::os::fd::FromRawFd;
        unsafe { File::from_raw_fd(fd) }
    } else {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(path)
            .map_err(|_| invalid())?;
        if !file.metadata().map_err(|_| invalid())?.is_file() {
            return Err(invalid());
        }
        file
    };
    let mut file = file;
    let mut bytes = Vec::new();
    let mut block = [0u8; 4096];
    loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(|| Failure::new("delivery"))?;
        let mut poll = libc::pollfd {
            fd: file.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let result = unsafe {
            libc::poll(
                &mut poll,
                1,
                remaining.as_millis().min(i32::MAX as u128) as i32,
            )
        };
        if result == 0 {
            return Err(Failure::new("delivery"));
        }
        if result < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Err(invalid());
        }
        let count = block.len().min(MAX_REQUEST + 1 - bytes.len());
        let n = file.read(&mut block[..count]).map_err(|_| invalid())?;
        if n == 0 {
            return Ok(bytes);
        }
        bytes.extend_from_slice(&block[..n]);
        if bytes.len() > MAX_REQUEST {
            return Err(invalid());
        }
    }
}
#[cfg(windows)]
fn input(path: &std::ffi::OsStr, deadline: Instant) -> Result<Vec<u8>> {
    let path = path.to_owned();
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    // Auch ein blockierendes stdin darf die Zustellfrist des Aufrufs nicht verlängern.
    std::thread::spawn(move || {
        fn read_bounded(reader: impl Read) -> Result<Vec<u8>> {
            let mut bytes = Vec::new();
            reader
                .take((MAX_REQUEST + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| invalid())?;
            if bytes.len() > MAX_REQUEST {
                return Err(invalid());
            }
            Ok(bytes)
        }
        let result = if path == "-" {
            read_bounded(std::io::stdin().lock())
        } else {
            let path = std::path::Path::new(&path);
            // Metadatenprüfung vor open hält Geräte und Named Pipes aus dem Dateimodus heraus.
            std::fs::metadata(path)
                .map_err(|_| invalid())
                .and_then(|metadata| {
                    if !metadata.is_file() {
                        return Err(invalid());
                    }
                    let file = File::open(path).map_err(|_| invalid())?;
                    if !file.metadata().map_err(|_| invalid())?.is_file() {
                        return Err(invalid());
                    }
                    read_bounded(file)
                })
        };
        let _ = sender.send(result);
    });
    receiver
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|_| Failure::new("delivery"))?
}
#[cfg(windows)]
fn configure_windows_application(
    command: &mut Command,
    application: &std::path::Path,
) -> std::io::Result<()> {
    if !application
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("fastra-app.exe"))
    {
        return Ok(());
    }
    let directory = application
        .parent()
        .ok_or(std::io::ErrorKind::InvalidInput)?;
    // Beim direkten Start dieselben GTK-Pfade und Portabel-Optionen wie im Launcher setzen.
    command.env("XDG_DATA_DIRS", directory.join("share")).env(
        "GSETTINGS_SCHEMA_DIR",
        directory.join("share/glib-2.0/schemas"),
    );
    for abi in std::fs::read_dir(directory.join("lib/gdk-pixbuf-2.0"))? {
        let cache = abi?.path().join("loaders.cache");
        if cache.is_file() {
            command.env("GDK_PIXBUF_MODULE_FILE", cache);
            break;
        }
    }
    if directory.join(".portable").is_file() {
        command
            .env("FASTRA_PORTABLE", "1")
            .env("FASTRA_DISABLE_UPDATES", "1");
    }
    Ok(())
}

#[cfg(any(windows, test))]
fn windows_application(directory: &std::path::Path) -> Option<std::path::PathBuf> {
    for name in ["fastra-app.exe", "Fastra.exe", "fastra.exe"] {
        let path = directory.join(name);
        if path.is_file() {
            return Some(path);
        }
    }

    fn version_name(version: &str) -> bool {
        version.len() <= 64
            && version.split('.').count() == 3
            && version
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
    }

    // Nur ein Versionshelfer darf auf einen Launcher im Installationsstamm ausweichen.
    let versions = directory.parent()?;
    if !versions.file_name()?.eq_ignore_ascii_case("versions")
        || !version_name(directory.file_name()?.to_str()?)
    {
        return None;
    }
    let root = versions.parent()?;
    let mut marker = String::new();
    std::fs::File::open(root.join("current-version.txt"))
        .ok()?
        .take(81)
        .read_to_string(&mut marker)
        .ok()?;
    let version = marker.strip_suffix('\n').unwrap_or(&marker);
    let version = version.strip_suffix('\r').unwrap_or(version);
    let launcher = root.join("Fastra.exe");
    (version_name(version)
        && !root.join(".portable").is_file()
        && versions.join(version).join("fastra-app.exe").is_file()
        && launcher.is_file())
    .then_some(launcher)
}

fn execute() -> Result<Reply> {
    #[cfg(unix)]
    transport::service_target()?;
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    let no_launch = args.first().is_some_and(|s| s == "--no-launch");
    if no_launch {
        args.remove(0);
    }
    if args == ["--capabilities", "--json"] {
        let mut reply = Reply::new(None);
        reply.capabilities = Some(Capabilities::default());
        return Ok(reply);
    }
    if args.len() != 2 || args[0] != "--request" {
        return Err(invalid());
    }
    let bytes = input(&args[1], deadline)?;
    let request = Request::decode(&bytes)?;
    request.validate(now(), true)?;
    #[cfg(unix)]
    let native = if transport::service_target()? == transport::ServiceTarget::Native {
        Some(transport::native_launcher("fastra-control")?)
    } else {
        None
    };
    #[cfg(windows)]
    let native: Option<PathBuf> = None;
    let endpoint = transport::cli_endpoint()?;
    let mut launched = false;
    loop {
        if Instant::now() >= deadline {
            return Err(Failure::new("delivery"));
        }
        match transport::request(&endpoint, &bytes, deadline) {
            Ok(reply) => return Ok(reply),
            #[cfg(windows)]
            Err(error) if no_launch || error.code != "endpointMissing" => return Err(error),
            #[cfg(unix)]
            Err(_) if no_launch => return Err(Failure::new("delivery")),
            Err(_) => {}
        }
        if !launched {
            let application: PathBuf = if let Some(path) = &native {
                path.clone()
            } else {
                let executable = std::env::current_exe()
                    .and_then(std::fs::canonicalize)
                    .map_err(|_| Failure::new("delivery"))?;
                let directory = executable
                    .parent()
                    .ok_or_else(|| Failure::new("delivery"))?;
                #[cfg(windows)]
                let application =
                    windows_application(directory).ok_or_else(|| Failure::new("delivery"))?;
                #[cfg(not(windows))]
                let application = directory.join("fastra-linux");
                application
            };
            if !application.is_file() {
                return Err(Failure::new("delivery"));
            }
            let mut command = Command::new(&application);
            #[cfg(windows)]
            configure_windows_application(&mut command, &application)
                .map_err(|_| Failure::new("delivery"))?;
            let child = command
                .arg("--local-control-service")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| Failure::new("delivery"))?;
            std::thread::spawn(move || {
                let mut child = child;
                let _ = child.wait();
            });
            launched = true;
        }
        std::thread::sleep(
            deadline
                .saturating_duration_since(Instant::now())
                .min(Duration::from_millis(25)),
        );
    }
}
fn main() {
    let reply = execute().unwrap_or_else(|e| Reply::failure(None, e));
    let mut bytes = transport::encode_reply(&reply);
    bytes.push(b'\n');
    let success = reply.error.is_none();
    let written = std::io::stdout().lock().write_all(&bytes).is_ok();
    std::process::exit(if success && written { 0 } else { 1 });
}

#[cfg(test)]
mod application_tests {
    use super::windows_application;
    use std::fs;

    #[test]
    fn portable_prefers_the_app_and_falls_back_to_its_launcher() {
        let root = tempfile::tempdir_in(".").unwrap();
        let launcher = root.path().join("Fastra.exe");
        let app = root.path().join("fastra-app.exe");
        fs::write(&launcher, []).unwrap();
        fs::write(&app, []).unwrap();
        assert_eq!(windows_application(root.path()), Some(app.clone()));
        fs::remove_file(app).unwrap();
        assert_eq!(windows_application(root.path()), Some(launcher));
    }

    #[test]
    fn installed_uses_the_local_app_or_the_validated_root_launcher() {
        let root = tempfile::tempdir_in(".").unwrap();
        let current = root.path().join("versions/1.2.3");
        let previous = root.path().join("versions/1.2.2");
        fs::create_dir_all(&current).unwrap();
        fs::create_dir_all(&previous).unwrap();
        let app = current.join("fastra-app.exe");
        let launcher = root.path().join("Fastra.exe");
        let marker = root.path().join("current-version.txt");
        fs::write(&app, []).unwrap();
        fs::write(&launcher, []).unwrap();
        assert_eq!(windows_application(&current), Some(app));
        assert_eq!(windows_application(&previous), None);
        fs::write(&marker, "1.2.3\r\n").unwrap();
        assert_eq!(windows_application(&previous), Some(launcher));
        fs::write(&marker, "../1.2.3").unwrap();
        assert_eq!(windows_application(&previous), None);
    }
}
