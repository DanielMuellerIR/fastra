use fastra_diff_helper::*;
#[cfg(unix)]
use gio::{
    glib::{self, prelude::*},
    prelude::*,
};
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};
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
    use std::io::Read as _;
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

fn application() -> Result<std::path::PathBuf, i32> {
    #[cfg(target_os = "linux")]
    if fastra_io::local_control::transport::service_target().map_err(|_| 5)?
        == fastra_io::local_control::transport::ServiceTarget::Native
    {
        return fastra_io::local_control::transport::native_launcher("fastra-diff").map_err(|_| 5);
    }
    let executable = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .map_err(|_| 5)?;
    let directory = executable.parent().ok_or(5)?;
    #[cfg(windows)]
    return windows_application(directory).ok_or(5);
    #[cfg(not(windows))]
    Ok(directory.join("fastra-linux"))
}

fn execute() -> Result<(), i32> {
    #[cfg(target_os = "linux")]
    fastra_io::local_control::transport::service_target().map_err(|_| 5)?;
    let started_wall = now();
    let deadline = Instant::now() + Duration::from_secs(10);
    let args = std::env::args_os()
        .skip(1)
        .map(|v| v.into_string().map_err(|_| 2))
        .collect::<Result<Vec<_>, _>>()?;
    if args == ["--capabilities", "--json"] {
        std::io::stdout()
            .lock()
            .write_all(format!("{CAPABILITIES}\n").as_bytes())
            .map_err(|_| 6)?;
        return Ok(());
    }
    #[cfg(windows)]
    let (args, wait) = windows_options(args)?;
    let Some(mut request) = Request::parse(&args, &std::env::current_dir().map_err(|_| 2)?)? else {
        std::io::stdout()
            .lock()
            .write_all(format!("{CAPABILITIES}\n").as_bytes())
            .map_err(|_| 6)?;
        return Ok(());
    };
    request.deadline = started_wall + 10.;
    let (tx, rx) = mpsc::sync_channel(1);
    let files = request.clone();
    std::thread::spawn(move || {
        let _ = tx.send(files.validate_files());
    });
    rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|_| 6)??;
    #[cfg(windows)]
    return deliver_windows(&request, wait, deadline);
    #[cfg(unix)]
    return deliver_unix(&request, deadline);
}

#[cfg(unix)]
fn deliver_unix(request: &Request, deadline: Instant) -> Result<(), i32> {
    let bus = bus()?;
    let application = application()?;
    if !application.is_file() {
        return Err(5);
    }
    let cancel = gio::Cancellable::new();
    let timer = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
        timer.cancel();
    });
    let address =
        gio::dbus_address_get_for_bus_sync(gio::BusType::Session, Some(&cancel)).map_err(|_| 6)?;
    if !local_bus_address(&address) {
        return Err(6);
    }
    let connection = gio::bus_get_sync(gio::BusType::Session, Some(&cancel)).map_err(|_| 6)?;
    let payload = request.encode()?;
    let mut launched = false;
    while Instant::now() < deadline {
        let remaining = deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(i32::MAX as u128) as i32;
        let owner = connection
            .call_sync(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                "org.freedesktop.DBus",
                "NameHasOwner",
                Some(&(bus,).to_variant()),
                None,
                gio::DBusCallFlags::NONE,
                remaining,
                Some(&cancel),
            )
            .ok()
            .and_then(|v| v.get::<(bool,)>())
            .is_some_and(|v| v.0);
        if owner {
            if let Ok(reply) = connection.call_sync(
                Some(bus),
                PATH,
                INTERFACE,
                "Deliver",
                Some(&(payload.as_str(),).to_variant()),
                Some(glib::VariantTy::new("(i)").unwrap()),
                gio::DBusCallFlags::NONE,
                remaining,
                Some(&cancel),
            ) {
                let (code,) = reply.get::<(i32,)>().ok_or(6)?;
                return match code {
                    0 => Ok(()),
                    2..=4 => Err(code),
                    _ => Err(6),
                };
            }
        }
        if !launched && !owner && Instant::now() < deadline {
            let mut child = Command::new(&application)
                .arg("--external-diff-service")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| 5)?;
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            launched = true;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    Err(6)
}
#[cfg(windows)]
fn windows_options(args: Vec<String>) -> Result<(Vec<String>, bool), i32> {
    let mut wait = false;
    let mut options = true;
    let mut values = args.into_iter();
    let mut request_args = Vec::new();
    while let Some(arg) = values.next() {
        if options && arg == "--wait" {
            if wait {
                return Err(2);
            }
            wait = true;
            continue;
        }
        let label = options && matches!(arg.as_str(), "--left-label" | "--right-label");
        options &= arg != "--";
        request_args.push(arg);
        if label {
            request_args.push(values.next().ok_or(2)?);
        }
    }
    if wait && request_args == ["--capabilities", "--json"] {
        return Err(2);
    }
    Ok((request_args, wait))
}

#[cfg(windows)]
fn deliver_windows(request: &Request, wait: bool, deadline: Instant) -> Result<(), i32> {
    let mut launched = false;
    while Instant::now() < deadline {
        match windows::Client::connect() {
            Ok(Some(client)) => return client.deliver(request, wait, deadline),
            Ok(None) if !launched => {
                let application = application()?;
                let mut command = Command::new(&application);
                configure_windows_application(&mut command, &application).map_err(|_| 5)?;
                let mut child = command
                    .arg("--external-diff-service")
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|_| 5)?;
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                launched = true;
            }
            Ok(None) => {}
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(_) => return Err(6),
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    Err(6)
}
fn main() {
    if let Err(code) = execute() {
        eprintln!("fastra-diff: {}", diagnostic(code));
        std::process::exit(code);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn wait_is_only_recognized_in_option_position() {
        let args = [
            "--left-label",
            "--wait",
            "--wait",
            "--",
            "/c/Foo Ä.txt",
            "--wait",
        ];
        let (args, wait) = windows_options(args.map(str::to_owned).into()).unwrap();
        let request = Request::parse(&args, std::path::Path::new(r"D:\work"))
            .unwrap()
            .unwrap();
        assert!(wait);
        assert_eq!(request.left_label, "--wait");
        assert_eq!(request.left_path, r"C:\Foo Ä.txt");
        assert_eq!(request.right_path, r"D:\work\--wait");
    }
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
