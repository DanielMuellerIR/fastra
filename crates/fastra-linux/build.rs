#[path = "build/native_cmark.rs"]
mod native_cmark;
use std::{env, path::PathBuf, process::Command};
fn main() {
    let metadata = "../../app/Info.plist";
    println!("cargo:rerun-if-changed={metadata}");
    let info = std::fs::read_to_string(metadata).ok();
    let value = |key| {
        info.as_deref()?
            .split_once(&format!("<key>{key}</key>"))?
            .1
            .trim_start()
            .strip_prefix("<string>")?
            .split_once("</string>")
            .map(|(value, _)| value.trim())
            .filter(|value| !value.is_empty())
    };
    let fallback = env::var("CARGO_PKG_VERSION").expect("Cargo package version");
    let product = value("CFBundleShortVersionString").unwrap_or(&fallback);
    println!("cargo:rustc-env=FASTRA_PRODUCT_VERSION={product}");
    let date = value("FastraVersionDate").expect("FastraVersionDate");
    assert!(
        date.len() == 10
            && date
                .bytes()
                .enumerate()
                .all(|(index, value)| if index == 4 || index == 7 {
                    value == b'-'
                } else {
                    value.is_ascii_digit()
                }),
        "ISO version date"
    );
    println!("cargo:rustc-env=FASTRA_VERSION_DATE={date}");
    native_cmark::build();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:warning=The Windows package supplies the application icon and installer manifest. This source build uses GTK resources.");
    }
    let resource = "resources/fastra.gresource.xml";
    println!("cargo:rerun-if-changed={resource}");
    println!("cargo:rerun-if-changed=resources/language-specs/fastra-4d.lang");
    println!("cargo:rerun-if-changed=resources/icons");
    let target =
        PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR")).join("fastra.gresource");
    println!("cargo:rerun-if-env-changed=GLIB_COMPILE_RESOURCES");
    let compiler = env::var_os("GLIB_COMPILE_RESOURCES").unwrap_or_else(|| {
        if cfg!(windows) {
            "glib-compile-resources.exe"
        } else {
            "glib-compile-resources"
        }
        .into()
    });
    let status = Command::new(compiler)
        .args([resource, "--sourcedir=resources", "--target"])
        .arg(target)
        .status()
        .expect("glib-compile-resources is required (GLib development tools)");
    assert!(
        status.success(),
        "Cannot compile bundled Fastra language resources"
    );
}
