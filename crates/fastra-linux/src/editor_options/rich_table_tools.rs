use super::{config_root, store::Store};
use serde::{Deserialize, Serialize};

const FILE: &str = "rich-table-tools.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Preference {
    version: u32,
    shown: bool,
}

fn read(store: &Store) -> Result<bool, String> {
    let Some(bytes) = store.bytes(FILE)? else {
        return Ok(false);
    };
    if bytes.len() > 4096 {
        return Err("Rich table tools preference exceeds 4 KiB".into());
    }
    let preference: Preference =
        serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if preference.version != 1 {
        return Err("Unsupported rich table tools preference version".into());
    }
    Ok(preference.shown)
}

pub(crate) fn load() -> Result<bool, String> {
    read(&Store::open(&config_root()?)?)
}

pub(crate) fn save(shown: bool) -> Result<(), String> {
    let store = Store::open(&config_root()?)?;
    let lock = store.wait_lock()?;
    read(&store)?;
    let preference = Preference { version: 1, shown };
    let bytes = serde_json::to_vec(&preference).map_err(|error| error.to_string())?;
    store.write(FILE, &bytes, &lock)
}
