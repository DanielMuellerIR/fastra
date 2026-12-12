use gtk::{gio, glib, prelude::*};
use std::{cell::RefCell, ffi::CString, os::unix::ffi::OsStrExt};

#[link(name = "fontconfig")]
unsafe extern "C" {
    fn FcConfigGetCurrent() -> *mut std::ffi::c_void;
    fn FcConfigAppFontAddFile(config: *mut std::ffi::c_void, file: *const u8) -> libc::c_int;
}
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
pub(crate) fn cleanup() {
    DIRECTORY.with(|storage| {
        storage.borrow_mut().take();
    });
}
const SORA: &[u8] = include_bytes!("../../../app/Sources/Fastra/Resources/Brand/Sora-SemiBold.ttf");
pub(crate) fn web_style(scheme: &str) -> String {
    // Interne WOFF2-Routen verzichten auf eckige Klammern, damit WebKit keine
    // Prozentkodierung an den Originaldateinamen vornimmt.
    format!(
        "@font-face{{font-family:'Fastra UI';font-style:normal;font-weight:100 900;src:url('{scheme}://document/font/Geist-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Fastra UI';font-style:italic;font-weight:100 900;src:url('{scheme}://document/font/Geist-Italic-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Geist';font-style:normal;font-weight:100 900;src:url('{scheme}://document/font/Geist-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Geist';font-style:italic;font-weight:100 900;src:url('{scheme}://document/font/Geist-Italic-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Fastra Mono';font-style:normal;font-weight:100 900;src:url('{scheme}://document/font/GeistMono-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Fastra Mono';font-style:italic;font-weight:100 900;src:url('{scheme}://document/font/GeistMono-Italic-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Geist Mono';font-style:normal;font-weight:100 900;src:url('{scheme}://document/font/GeistMono-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Geist Mono';font-style:italic;font-weight:100 900;src:url('{scheme}://document/font/GeistMono-Italic-Variable.woff2') format('woff2')}}\n\
         @font-face{{font-family:'Sora';font-style:normal;font-weight:600;src:url('{scheme}://document/font/Sora-SemiBold.ttf') format('truetype')}}\n\
         body{{font-family:'Fastra UI',system-ui,sans-serif}}\n\
         code,pre{{font-family:'Fastra Mono','Geist Mono',ui-monospace,monospace}}"
    )
}
pub(crate) fn serve(request: &webkit6::URISchemeRequest, scheme: &str) -> bool {
    let Some(uri) = request.uri() else {
        return false;
    };
    let prefix = format!("{scheme}://document/font/");
    let (bytes, mime) = match uri.strip_prefix(prefix.as_str()) {
        Some("Geist-Variable.woff2") => (NORMAL, "font/woff2"),
        Some("Geist-Italic-Variable.woff2") => (ITALIC, "font/woff2"),
        Some("GeistMono-Variable.woff2") => (MONO_NORMAL, "font/woff2"),
        Some("GeistMono-Italic-Variable.woff2") => (MONO_ITALIC, "font/woff2"),
        Some("Sora-SemiBold.ttf") => (SORA, "font/ttf"),
        _ => return false,
    };
    let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from_static(bytes));
    request.finish(&stream, bytes.len() as i64, Some(mime));
    true
}

#[cfg(debug_assertions)]
pub(super) mod selftest;
