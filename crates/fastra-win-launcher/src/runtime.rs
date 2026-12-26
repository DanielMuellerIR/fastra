//! Der Launcher und der direkt gestartete Editor brauchen dieselben
//! Paketpfade, bevor GTK oder die Bedienungshilfen initialisiert werden.
use std::{env, fs, io, path::Path};

pub(crate) fn configure_runtime(directory: &Path, portable: bool) -> io::Result<()> {
    env::set_var("XDG_DATA_DIRS", directory.join("share"));
    env::set_var(
        "GSETTINGS_SCHEMA_DIR",
        directory.join("share/glib-2.0/schemas"),
    );
    let pixbuf = directory.join("lib/gdk-pixbuf-2.0");
    for abi in fs::read_dir(pixbuf)? {
        let cache = abi?.path().join("loaders.cache");
        if cache.is_file() {
            env::set_var("GDK_PIXBUF_MODULE_FILE", cache);
            break;
        }
    }
    if portable {
        env::set_var("FASTRA_PORTABLE", "1");
        env::set_var("FASTRA_DISABLE_UPDATES", "1");
    }
    Ok(())
}
