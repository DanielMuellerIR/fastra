use gtk::prelude::*;
#[cfg(unix)]
use gtk::{gio, glib};
use std::cell::RefCell;
#[cfg(unix)]
use std::{ffi::CString, os::unix::ffi::OsStrExt};

#[cfg(unix)]
#[link(name = "fontconfig")]
unsafe extern "C" {
    fn FcConfigGetCurrent() -> *mut std::ffi::c_void;
    fn FcConfigAppFontAddFile(config: *mut std::ffi::c_void, file: *const u8) -> libc::c_int;
}
#[cfg(unix)]
#[link(name = "pangoft2-1.0")]
unsafe extern "C" {
    fn pango_fc_font_map_config_changed(map: *mut std::ffi::c_void);
}
thread_local! {
    static DIRECTORY: RefCell<Option<tempfile::TempDir>> = const { RefCell::new(None) };
}
const NORMAL: &[u8] = include_bytes!("../resources/fonts/geist-1.10.0/Geist[wght].woff2");
const ITALIC: &[u8] = include_bytes!("../resources/fonts/geist-1.10.0/Geist-Italic[wght].woff2");
const MONO_NORMAL: &[u8] = include_bytes!("../resources/fonts/geist-1.10.0/GeistMono[wght].woff2");
const MONO_ITALIC: &[u8] =
    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-Italic[wght].woff2");

#[cfg(unix)]
pub(crate) fn register() {
    DIRECTORY.with(|storage| {
        if storage.borrow().is_some() {
            return;
        }
        let result = (|| -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
            let mut builder = tempfile::Builder::new();
            builder.prefix("fastra-fonts-");
            let directory = if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
                builder.tempdir_in(runtime)?
            } else {
                builder.tempdir()?
            };
            let files: [(&str, &[u8]); 13] = [
                (
                    "Sora-SemiBold.ttf",
                    include_bytes!("../../../app/Sources/Fastra/Resources/Brand/Sora-SemiBold.ttf"),
                ),
                (
                    "Geist-Regular.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-Regular.otf"),
                ),
                (
                    "Geist-Italic.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-Italic.otf"),
                ),
                (
                    "Geist-Medium.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-Medium.otf"),
                ),
                (
                    "Geist-SemiBold.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-SemiBold.otf"),
                ),
                (
                    "Geist-Bold.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-Bold.otf"),
                ),
                (
                    "Geist-BoldItalic.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-BoldItalic.otf"),
                ),
                (
                    "GeistMono-Regular.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-Regular.otf"),
                ),
                (
                    "GeistMono-Italic.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-Italic.otf"),
                ),
                (
                    "GeistMono-Medium.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-Medium.otf"),
                ),
                (
                    "GeistMono-SemiBold.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-SemiBold.otf"),
                ),
                (
                    "GeistMono-Bold.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-Bold.otf"),
                ),
                (
                    "GeistMono-BoldItalic.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-BoldItalic.otf"),
                ),
            ];
            for (name, bytes) in files {
                std::fs::write(directory.path().join(name), bytes)?;
            }
            for (name, _) in files {
                let path = directory.path().join(name);
                let path = CString::new(path.as_os_str().as_bytes())?;
                // Nur diese Anwendung erhält die Schriften. Registrierte Dateien
                // auch bei einem Teilfehler bis zum Prozessende behalten.
                if unsafe { FcConfigAppFontAddFile(FcConfigGetCurrent(), path.as_ptr().cast()) }
                    == 0
                {
                    eprintln!("Fastra font registration failed: {name}");
                }
            }
            // GTK kann die Schriftliste bereits vor dem Startup zwischenspeichern.
            let map = pangocairo::FontMap::default();
            unsafe {
                pango_fc_font_map_config_changed(map.as_ptr().cast());
            }
            Ok(directory)
        })();
        match result {
            Ok(directory) => *storage.borrow_mut() = Some(directory),
            Err(error) => eprintln!("Fastra fonts: {error}"),
        }
    });
}
#[cfg(windows)]
thread_local! {
    static REGISTRATION: RefCell<Result<(), String>> =
        RefCell::new(Err("Pango font registration has not run".into()));
}

#[cfg(windows)]
pub(crate) fn registration_status() -> Result<(), String> {
    REGISTRATION.with(|status| status.borrow().clone())
}

#[cfg(windows)]
fn record_registration(result: Result<(), String>) {
    if let Err(error) = &result {
        eprintln!("Fastra fonts: {error}");
    }
    REGISTRATION.with(|status| *status.borrow_mut() = result);
}

#[cfg(windows)]
pub(crate) fn register() {
    type AddFont = unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *const std::ffi::c_char,
        *mut *mut gtk::glib::ffi::GError,
    ) -> i32;
    DIRECTORY.with(|storage| {
        if storage.borrow().is_some() {
            return;
        }
        let Some(address) =
            crate::windows_native::symbol("libpango-1.0-0.dll", c"pango_font_map_add_font_file")
        else {
            record_registration(Err("Pango entry point pango_font_map_add_font_file is missing (requires Pango 1.59 or newer)".into()));
            return;
        };
        let add: AddFont = unsafe { std::mem::transmute(address) };
        let result = (|| -> Result<(tempfile::TempDir, Vec<String>), Box<dyn std::error::Error>> {
            let directory = tempfile::Builder::new().prefix("fastra-fonts-").tempdir()?;
            let private = crate::windows_native::files::PrivateDirectory::open(
                &directory.path().join("faces"),
            )?;
            // Pango benötigt für native GTK-Schriften ein vom Windows-Backend
            // lesbares OpenType-Format. Die Webansicht verwendet die WOFF2-Dateien.
            let faces: [(&str, &[u8]); 13] = [
                (
                    "Geist-Regular.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-Regular.otf"),
                ),
                (
                    "Geist-Italic.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-Italic.otf"),
                ),
                (
                    "Geist-SemiBold.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-SemiBold.otf"),
                ),
                (
                    "Geist-Bold.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-Bold.otf"),
                ),
                (
                    "GeistMono-Regular.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-Regular.otf"),
                ),
                (
                    "GeistMono-Italic.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-Italic.otf"),
                ),
                (
                    "GeistMono-Bold.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-Bold.otf"),
                ),
                (
                    "GeistMono-BoldItalic.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-BoldItalic.otf"),
                ),
                (
                    "Geist-Medium.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-Medium.otf"),
                ),
                (
                    "Geist-BoldItalic.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/Geist-BoldItalic.otf"),
                ),
                (
                    "GeistMono-Medium.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-Medium.otf"),
                ),
                (
                    "GeistMono-SemiBold.otf",
                    include_bytes!("../resources/fonts/geist-1.10.0/GeistMono-SemiBold.otf"),
                ),
                ("Sora-SemiBold.ttf", SORA),
            ];
            let mut paths = Vec::new();
            for (name, data) in faces {
                private.publish(name, data)?;
                let path = private.location().join(name);
                paths.push(std::ffi::CString::new(
                    path.to_str().ok_or("Invalid UTF-8 font directory")?,
                )?);
            }
            let map = pangocairo::FontMap::default();
            let mut failed = Vec::new();
            for path in paths {
                if unsafe { add(map.as_ptr().cast(), path.as_ptr(), std::ptr::null_mut()) } == 0 {
                    failed.push(path.to_string_lossy().into_owned());
                }
            }
            Ok((directory, failed))
        })();
        match result {
            Ok((directory, failed)) => {
                // Pango kann auch bei Teilfehlern bereits registrierte Dateien verwenden.
                *storage.borrow_mut() = Some(directory);
                record_registration(if failed.is_empty() {
                    Ok(())
                } else {
                    Err(format!("Pango font registration failed: {}", failed.join(", ")))
                });
            }
            Err(error) => record_registration(Err(error.to_string())),
        }
    });
}

pub(crate) fn cleanup() {
    DIRECTORY.with(|storage| {
        storage.borrow_mut().take();
    });
}
const SORA: &[u8] = include_bytes!("../../../app/Sources/Fastra/Resources/Brand/Sora-SemiBold.ttf");
pub(crate) fn web_style(scheme: &str) -> String {
    web_style_base(&format!("{scheme}://document"))
}
pub(crate) fn web_style_base(base: &str) -> String {
    let base = base.trim_end_matches('/');
    // Interne WOFF2-Routen verzichten auf eckige Klammern, damit WebKit keine
    // Prozentkodierung an den Originaldateinamen vornimmt.
    format!(
        "@font-face{{font-family:'Fastra UI';font-style:normal;font-weight:100 900;src:url('{base}/font/Geist-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Fastra UI';font-style:italic;font-weight:100 900;src:url('{base}/font/Geist-Italic-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Geist';font-style:normal;font-weight:100 900;src:url('{base}/font/Geist-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Geist';font-style:italic;font-weight:100 900;src:url('{base}/font/Geist-Italic-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Fastra Mono';font-style:normal;font-weight:100 900;src:url('{base}/font/GeistMono-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Fastra Mono';font-style:italic;font-weight:100 900;src:url('{base}/font/GeistMono-Italic-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Geist Mono';font-style:normal;font-weight:100 900;src:url('{base}/font/GeistMono-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Geist Mono';font-style:italic;font-weight:100 900;src:url('{base}/font/GeistMono-Italic-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Sora';font-style:normal;font-weight:600;src:url('{base}/font/Sora-SemiBold.ttf') format('truetype')}}\n\
         body{{font-family:'Fastra UI',system-ui,sans-serif}}\n\
         code,pre{{font-family:'Fastra Mono','Geist Mono',ui-monospace,monospace}}"
    )
}
pub(crate) fn web_font_asset(name: &str) -> Option<(&'static [u8], &'static str)> {
    Some(match name {
        "Geist-Variable.woff2" => (NORMAL, "font/woff2"),
        "Geist-Italic-Variable.woff2" => (ITALIC, "font/woff2"),
        "GeistMono-Variable.woff2" => (MONO_NORMAL, "font/woff2"),
        "GeistMono-Italic-Variable.woff2" => (MONO_ITALIC, "font/woff2"),
        "Sora-SemiBold.ttf" => (SORA, "font/ttf"),
        _ => return None,
    })
}

#[cfg(unix)]
pub(crate) fn serve(request: &webkit6::URISchemeRequest, scheme: &str) -> bool {
    let prefix = format!("{scheme}://document/font/");
    let Some((bytes, mime)) = request
        .uri()
        .and_then(|uri| uri.strip_prefix(&prefix).and_then(web_font_asset))
    else {
        return false;
    };
    let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from_static(bytes));
    request.finish(&stream, bytes.len() as i64, Some(mime));
    true
}

#[cfg(debug_assertions)]
pub(super) mod selftest;
