//! Signierter ZIP-Kanal für per Benutzer installierte Windows-Builds.
#[path = "ed25519.rs"]
mod ed25519;
#[path = "https.rs"]
mod https;

use crate::{git_view, windows_native::files, Language, Ui};
use gtk::{glib, prelude::*};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha512};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Component, Path, PathBuf},
    rc::Rc,
};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH},
    System::Registry::{
        RegCloseKey, RegGetValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ, RRF_NOEXPAND, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
    },
};

const FEED: &str =
    "https://github.com/DanielMuellerIR/fastra/releases/download/windows-stable/windows-feed.json";
const PUBLIC_KEY: &str = "Yo814iJMK/ZhDswOUNHuY+fW7ZxD3fRz9jFJRxnPeYY=";
const MAX_FEED: u64 = 128 * 1024;
const MAX_ARCHIVE: u64 = 512 * 1024 * 1024;
const MAX_UNPACKED: u64 = 2 * 1024 * 1024 * 1024;
const ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "x64"
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Feed {
    date: String,
    packages: Packages,
    signature: String,
    version: String,
}

// Feldreihenfolge und kompakte UTF-8-Kodierung entsprechen sort_keys=True in windows/sign-feed.py.
#[derive(Serialize)]
struct Payload<'a> {
    date: &'a str,
    packages: &'a Packages,
    version: &'a str,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Packages {
    arm64: Package,
    x64: Package,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Package {
    sha256: String,
    size: u64,
    url: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Marker {
    product: String,
    arch: String,
    root_files: BTreeMap<String, Vec<String>>,
}

struct Installation {
    root: PathBuf,
    marker: Marker,
    current: Version,
    pointer_hash: String,
    isolated: bool,
}

enum Source {
    Https(String),
    Local(PathBuf),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PackageKind {
    Setup,
    OfflinePayload,
}

struct Ticket {
    root: PathBuf,
    version: Version,
    date: String,
    package: Package,
    source: Source,
    kind: PackageKind,
}

fn base64<const N: usize>(text: &str) -> Option<[u8; N]> {
    let bytes = text.as_bytes();
    if bytes.len() != N.div_ceil(3) * 4
        || !bytes.ends_with(match N % 3 {
            1 => b"==",
            2 => b"=",
            _ => b"",
        })
    {
        return None;
    }
    let encoded = bytes
        .strip_suffix(b"==")
        .or_else(|| bytes.strip_suffix(b"="))
        .unwrap_or(bytes);
    let mut output = [0; N];
    let (mut value, mut bits, mut written) = (0u16, 0, 0);
    for &byte in encoded {
        let digit = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        value = (value << 6) | u16::from(digit);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            *output.get_mut(written)? = (value >> bits) as u8;
            written += 1;
        }
    }
    (written == N && value & ((1 << bits) - 1) == 0).then_some(output)
}

fn local_url(url: &str) -> Option<PathBuf> {
    if url
        .chars()
        .any(|c| c.is_ascii_control() || matches!(c, ' ' | '\\' | '?' | '#'))
    {
        return None;
    }
    let path = url
        .get(..8)
        .filter(|prefix| prefix.eq_ignore_ascii_case("file:///"))
        .map(|_| &url[8..])?;
    if !matches!(path.as_bytes(), [drive, b':', b'/', ..] if drive.is_ascii_alphabetic()) {
        return None;
    }
    let decoded = glib::Uri::unescape_string(path, None)?;
    if decoded[3..].is_empty()
        || decoded[3..].contains(':')
        || decoded.chars().any(|c| c.is_control() || c == '\\')
    {
        return None;
    }
    safe_archive_name(&decoded[3..]).then(|| PathBuf::from(decoded.as_str()))
}

fn feed_source(isolated: bool) -> Result<Source, String> {
    let Some(value) = std::env::var_os("FASTRA_WINDOWS_UPDATE_FEED") else {
        return Ok(Source::Https(FEED.into()));
    };
    if let Some(value) = value.to_str().filter(|value| value.starts_with("https://")) {
        return Ok(Source::Https(value.into()));
    }
    if !isolated {
        return Err("Local update feeds require an isolated FASTRA_WINDOWS_UPDATE_ROOT".into());
    }
    if let Some(path) = value.to_str().and_then(local_url) {
        return Ok(Source::Local(path));
    }
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        return Err("FASTRA_WINDOWS_UPDATE_FEED requires HTTPS or an absolute local path".into());
    }
    Ok(Source::Local(path))
}

fn read_local(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    if files::open(path, false)?
        .take(limit + 1)
        .read_to_end(&mut bytes)? as u64
        > limit
    {
        return Err(io::Error::other("Update file exceeds byte limit"));
    }
    Ok(bytes)
}

fn production_root() -> io::Result<PathBuf> {
    use windows_sys::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath, KF_FLAG_DONT_VERIFY},
    };
    let mut path = std::ptr::null_mut();
    let result = unsafe {
        SHGetKnownFolderPath(
            &FOLDERID_LocalAppData,
            KF_FLAG_DONT_VERIFY as u32,
            std::ptr::null_mut(),
            &mut path,
        )
    };
    if result < 0 || path.is_null() {
        return Err(io::Error::other(format!(
            "LocalAppData HRESULT 0x{result:08X}"
        )));
    }
    let length = (0..).take_while(|&i| unsafe { *path.add(i) } != 0).count();
    let directory =
        std::ffi::OsString::from_wide(unsafe { std::slice::from_raw_parts(path, length) });
    unsafe { CoTaskMemFree(path.cast()) };
    Ok(PathBuf::from(directory).join("Fastra"))
}

fn same_path(left: &Path, right: &Path) -> bool {
    use windows_sys::Win32::Globalization::{CompareStringOrdinal, CSTR_EQUAL};
    let (left, right) = (
        files::wide(left.as_os_str()),
        files::wide(right.as_os_str()),
    );
    unsafe { CompareStringOrdinal(left.as_ptr(), -1, right.as_ptr(), -1, 1) == CSTR_EQUAL }
}

fn install_root() -> Result<Installation, String> {
    let unavailable = "Updates require the active installed Fastra version";
    if ["FASTRA_PORTABLE", "FASTRA_DISABLE_UPDATES"]
        .iter()
        .any(|name| std::env::var_os(name).is_some())
        || std::env::var_os("FASTRA_LAUNCHER_MODE").is_some_and(|mode| mode != "installed")
    {
        return Err(unavailable.into());
    }
    let production = production_root().map_err(|error| error.to_string())?;
    let override_root = std::env::var_os("FASTRA_WINDOWS_UPDATE_ROOT").map(PathBuf::from);
    let root = override_root.as_deref().unwrap_or(&production);
    if !root.is_absolute() {
        return Err(unavailable.into());
    }
    let root = files::path(&files::open(root, true).map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?;
    let isolated = if override_root.is_some() {
        // Auch Aliasnamen des echten Installationspfads dürfen keinen Testfeed aktivieren.
        let production = match fs::canonicalize(&production) {
            Ok(path) => path,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::canonicalize(production.parent().unwrap())
                    .map_err(|error| error.to_string())?
                    .join("Fastra")
            }
            Err(error) => return Err(error.to_string()),
        };
        if root.ancestors().any(|path| same_path(path, &production)) {
            return Err(
                "FASTRA_WINDOWS_UPDATE_ROOT must be outside the production installation".into(),
            );
        }
        true
    } else {
        false
    };
    for name in [".portable", ".fastra-uninstall-version"] {
        match fs::symlink_metadata(root.join(name)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            _ => return Err(unavailable.into()),
        }
    }
    let marker: Marker = serde_json::from_slice(
        &read_local(&root.join(".fastra-install.json"), MAX_FEED)
            .map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    if marker.product != "Fastra"
        || marker.arch != ARCH
        || !marker.root_files.values().all(|hashes| {
            (1..=2).contains(&hashes.len())
                && hashes.iter().all(|hash| {
                    hash.len() == 64 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'A'..=b'F'))
                })
        })
    {
        return Err("Invalid Fastra installation marker".into());
    }
    let pointer =
        read_local(&root.join("current-version.txt"), 128).map_err(|error| error.to_string())?;
    let pointer_hash = format!("{:X}", Sha256::digest(&pointer));
    if !marker
        .root_files
        .get("current-version.txt")
        .is_some_and(|hashes| hashes.contains(&pointer_hash))
    {
        return Err("Fastra cannot verify ownership of current-version.txt".into());
    }
    let current = version(
        std::str::from_utf8(&pointer)
            .map_err(|error| error.to_string())?
            .trim_end_matches(['\r', '\n']),
    )?;
    let current_exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let actual_file = files::open(&current_exe, false).map_err(|error| error.to_string())?;
    let actual = files::path(&actual_file).map_err(|error| error.to_string())?;
    let expected = root
        .join("versions")
        .join(current.to_string())
        .join("fastra-app.exe");
    if !same_path(&actual, &expected) {
        return Err(unavailable.into());
    }
    let expected_file = files::open(&expected, false).map_err(|error| error.to_string())?;
    let identity = |file| fastra_io::file_identity(file).map_err(|error| error.to_string());
    if identity(&actual_file)? != identity(&expected_file)? {
        return Err(unavailable.into());
    }
    Ok(Installation {
        root,
        marker,
        current,
        pointer_hash,
        isolated,
    })
}

fn signed_feed(raw: &[u8], key: &str, lang: Language) -> Result<Feed, String> {
    let feed: Feed = serde_json::from_slice(raw).map_err(|error| error.to_string())?;
    let payload = serde_json::to_vec(&Payload {
        date: &feed.date,
        packages: &feed.packages,
        version: &feed.version,
    })
    .map_err(|error| error.to_string())?;
    let invalid_signature = || {
        lang.text(
            "Ungültige Ed25519-Signatur des Updatefeeds.",
            "Invalid Ed25519 update-feed signature.",
        )
        .to_owned()
    };
    let public = base64::<32>(key).ok_or_else(invalid_signature)?;
    let signature = base64::<64>(&feed.signature).ok_or_else(invalid_signature)?;
    let mut hash = Sha512::new();
    hash.update(&signature[..32]);
    hash.update(public);
    hash.update(payload);
    if !ed25519::verify_challenge(&public, &signature, &hash.finalize().into()) {
        return Err(invalid_signature());
    }
    if !valid_date(&feed.date) {
        return Err("Invalid Windows release date".into());
    }
    Ok(feed)
}

fn valid_date(date: &str) -> bool {
    if !matches!(date.as_bytes(), [_, _, _, _, b'-', _, _, b'-', _, _])
        || !date.bytes().all(|b| b.is_ascii_digit() || b == b'-')
    {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        date[..4].parse::<u32>(),
        date[5..7].parse::<u32>(),
        date[8..].parse::<u32>(),
    ) else {
        return false;
    };
    let max = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    year != 0 && (1..=max).contains(&day)
}

fn package_source(
    package: &Package,
    version: &Version,
    arch: &str,
    local: bool,
) -> Result<(Source, PackageKind), String> {
    let invalid = || "Invalid signed Windows update package".to_owned();
    let url = &package.url;
    if !(1..=MAX_ARCHIVE).contains(&package.size)
        || package.sha256.len() != 64
        || !package
            .sha256
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        || url
            .chars()
            .any(|c| c.is_ascii_control() || matches!(c, ' ' | '\\' | '?' | '#'))
    {
        return Err(invalid());
    }
    let setup = format!("Fastra-{version}-windows-{arch}-setup.zip");
    if local {
        let path = local_url(url).ok_or_else(invalid)?;
        let kind = match path.file_name().and_then(|name| name.to_str()) {
            Some("payload.zip") => PackageKind::OfflinePayload,
            Some(name) if name == setup => PackageKind::Setup,
            _ => return Err(invalid()),
        };
        return Ok((Source::Local(path), kind));
    }
    let uri = glib::Uri::parse(url, glib::UriFlags::ENCODED).map_err(|_| invalid())?;
    let path = glib::Uri::unescape_string(&uri.path(), None).ok_or_else(invalid)?;
    if uri.scheme().as_str() != "https"
        || uri.host().is_none_or(|host| host.is_empty())
        || uri.userinfo().is_some()
        || !path.starts_with('/')
        || path.chars().any(|c| c.is_ascii_control() || c == '\\')
        || path.rsplit('/').next() != Some(setup.as_str())
    {
        return Err(invalid());
    }
    Ok((Source::Https(url.clone()), PackageKind::Setup))
}

fn check(automatic: bool, lang: Language) -> Result<Option<Ticket>, String> {
    // Beim Start den Zeiger und die Metadaten unter derselben Sperre lesen wie beim Update.
    let startup_lock = automatic.then(InstallLock::acquire).and_then(Result::ok);
    let installation = match install_root() {
        Ok(installation) => installation,
        Err(_) if automatic => return Ok(None),
        Err(error) => return Err(error),
    };
    if startup_lock.is_some() {
        sync_managed_metadata(installation.isolated, || {
            sync_uninstall_version(&installation.root, &installation.current)
        });
    }
    drop(startup_lock);
    let source = feed_source(installation.isolated)?;
    let local = matches!(source, Source::Local(_));
    if automatic && local {
        return Ok(None);
    }
    let raw = match source {
        Source::Https(url) => {
            let mut raw = Vec::new();
            https::copy(&url, MAX_FEED, &mut raw).map_err(|error| error.to_string())?;
            raw
        }
        Source::Local(path) => read_local(&path, MAX_FEED).map_err(|error| error.to_string())?,
    };
    // Testschlüssel autorisieren nur lokale Pakete in der isolierten Installation.
    let key = (local && installation.isolated)
        .then(|| std::env::var("FASTRA_WINDOWS_UPDATE_PUBKEY").ok())
        .flatten();
    let feed = signed_feed(&raw, key.as_deref().unwrap_or(PUBLIC_KEY), lang)?;
    let candidate = version(&feed.version)?;
    let arm64 = package_source(&feed.packages.arm64, &candidate, "arm64", local)?;
    let x64 = package_source(&feed.packages.x64, &candidate, "x64", local)?;
    if candidate <= installation.current || candidate <= version(env!("FASTRA_PRODUCT_VERSION"))? {
        return Ok(None);
    }
    let (package, (source, kind)) = if ARCH == "arm64" {
        (feed.packages.arm64, arm64)
    } else {
        (feed.packages.x64, x64)
    };
    Ok(Some(Ticket {
        root: installation.root,
        version: candidate,
        date: feed.date,
        package,
        source,
        kind,
    }))
}

fn version(text: &str) -> Result<Version, String> {
    let version = Version::parse(text).map_err(|error| error.to_string())?;
    if !version.pre.is_empty() || !version.build.is_empty() {
        return Err("Invalid Windows release version".into());
    }
    Ok(version)
}

fn safe_member(path: &Path) -> bool {
    if path.components().count() > 64 || path.as_os_str().as_encoded_bytes().len() > 4096 {
        return false;
    }
    path.components().all(|part| {
        let Component::Normal(name) = part else {
            return false;
        };
        let Some(name) = name.to_str() else {
            return false;
        };
        if name.is_empty()
            || name.ends_with(['.', ' '])
            || name
                .chars()
                .any(|c| c.is_control() || "<>:\"|?*~".contains(c))
        {
            return false;
        }
        let stem = name
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_end()
            .to_ascii_uppercase();
        !matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) && !["COM", "LPT"].into_iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|number| {
                matches!(
                    number,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        })
    })
}

fn safe_archive_name(name: &str) -> bool {
    let name = name.strip_suffix('/').unwrap_or(name);
    !name.contains('\\')
        && name.split('/').all(|part| !matches!(part, "" | "." | ".."))
        && safe_member(Path::new(name))
}

fn checked_archive(file: File) -> Result<zip::ZipArchive<File>, String> {
    let archive = zip::ZipArchive::new(file).map_err(|error| error.to_string())?;
    if archive.is_empty() || archive.len() > 8192 {
        return Err("Windows archive file count limit".into());
    }
    Ok(archive)
}

fn check_entry(
    entry: &zip::read::ZipFile<'_, File>,
    remaining: u64,
    names: &mut std::collections::HashSet<String>,
) -> Result<(), String> {
    if !safe_archive_name(entry.name())
        || entry.enclosed_name().is_none()
        || entry.is_symlink()
        || entry.size() > remaining
        || !names.insert(entry.name().trim_end_matches('/').to_lowercase())
        || entry
            .unix_mode()
            .is_some_and(|mode| !matches!(mode & 0o170000, 0 | 0o040000 | 0o100000))
        || (entry.is_dir() && entry.size() != 0)
    {
        return Err("Unsafe or duplicate Windows archive entry".into());
    }
    Ok(())
}

#[derive(Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct VersionFile {
    path: String,
    sha256: String,
}

#[derive(Deserialize, Serialize)]
struct VersionMarker {
    payload: String,
    files: Vec<VersionFile>,
}

const VERSION_MARKER: &str = ".fastra-files.json";

#[derive(Deserialize)]
struct Bundle {
    version: String,
    date: String,
    arch: String,
}

// Auch ältere Updater liefern den Editor aus, lassen aber die Skripte
// im Installationsordner unverändert. Die Vorlagen reisen deshalb im
// signierten Programm mit und benötigen beim Start keinen Netzzugriff.
const EMBEDDED_SCRIPTS: [(&str, &[u8]); 3] = [
    (
        "install-common.ps1",
        include_bytes!("../../../../windows/install-common.ps1"),
    ),
    (
        "uninstall.ps1",
        include_bytes!("../../../../windows/uninstall.ps1"),
    ),
    (
        "uninstall.cmd",
        include_bytes!("../../../../windows/uninstall.cmd"),
    ),
];
const MAX_SCRIPT: u64 = 1024 * 1024;

struct Script {
    name: &'static str,
    bytes: Vec<u8>,
}

fn unpack(
    archive: File,
    output: &Path,
    stage: &Path,
    digest: String,
    version: &Version,
    date: &str,
) -> Result<Vec<Script>, String> {
    let mut zip = checked_archive(archive)?;
    let mut names = std::collections::HashSet::new();
    for index in 0..zip.len() {
        let entry = zip.by_index(index).map_err(|error| error.to_string())?;
        check_entry(&entry, MAX_ARCHIVE, &mut names)?;
    }
    let wrapped = names.contains("payload.zip");
    let mut scripts = Vec::new();
    let payload_digest = if wrapped {
        for (name, _) in EMBEDDED_SCRIPTS {
            let entry = zip.by_name(name).map_err(|error| error.to_string())?;
            let size = entry.size();
            if !(1..=MAX_SCRIPT).contains(&size) {
                return Err(format!("Invalid setup script size: {name}"));
            }
            let mut bytes = Vec::new();
            entry
                .take(size + 1)
                .read_to_end(&mut bytes)
                .map_err(|error| error.to_string())?;
            if bytes.len() as u64 != size {
                return Err(format!("Incomplete setup script: {name}"));
            }
            scripts.push(Script { name, bytes });
        }
        let mut payload = zip
            .by_name("payload.zip")
            .map_err(|error| error.to_string())?;
        let mut nested = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(stage.join("payload.zip"))
            .map_err(|error| error.to_string())?;
        copy_entry(&mut payload, &mut nested)?;
        drop(payload);
        nested.rewind().map_err(|error| error.to_string())?;
        let mut hash = Sha256::new();
        io::copy(&mut nested, &mut hash).map_err(|error| error.to_string())?;
        nested.rewind().map_err(|error| error.to_string())?;
        zip = checked_archive(nested)?;
        format!("{:x}", hash.finalize())
    } else {
        digest
    };
    let versioned = zip.file_names().any(|name| name.starts_with("version/"));
    if wrapped && !versioned {
        return Err("Setup payload lacks the version directory".into());
    }
    let mut journal = VersionMarker {
        payload: payload_digest,
        files: Vec::new(),
    };
    let mut remaining = MAX_UNPACKED;
    names.clear();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|error| error.to_string())?;
        check_entry(&entry, remaining, &mut names)?;
        remaining -= entry.size();
        let name = entry.name();
        let relative = if versioned {
            // Der Launcher bleibt stabil. Die Skripte aus dem äußeren Archiv
            // werden erst nach Prüfung des gesamten Pakets übernommen.
            if name == "Fastra.exe" || name == "version/" {
                continue;
            }
            name.strip_prefix("version/")
                .ok_or("Unexpected setup payload entry")?
        } else {
            name
        };
        if relative
            .split('/')
            .next()
            .is_some_and(|name| name.eq_ignore_ascii_case(VERSION_MARKER))
        {
            return Err("Reserved installer metadata filename".into());
        }
        let target = output.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|error| error.to_string())?;
            continue;
        }
        let relative = relative.to_owned();
        fs::create_dir_all(target.parent().unwrap()).map_err(|error| error.to_string())?;
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(target)
            .map_err(|error| error.to_string())?;
        copy_entry(&mut entry, &mut file)?;
        file.sync_all().map_err(|error| error.to_string())?;
        file.rewind().map_err(|error| error.to_string())?;
        let mut hash = Sha256::new();
        io::copy(&mut file, &mut hash).map_err(|error| error.to_string())?;
        journal.files.push(VersionFile {
            path: relative,
            sha256: format!("{:X}", hash.finalize()),
        });
    }
    validate_binary(&output.join("fastra-app.exe"))?;
    let metadata =
        read_local(&output.join("bundle.json"), 16384).map_err(|error| error.to_string())?;
    let bundle: Bundle = serde_json::from_slice(&metadata).map_err(|error| error.to_string())?;
    if bundle.version != version.to_string() || bundle.date != date || bundle.arch != ARCH {
        return Err("Windows bundle metadata differs from the signed feed".into());
    }
    journal.files.sort();
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output.join(VERSION_MARKER))
        .map_err(|error| error.to_string())?;
    serde_json::to_writer(&mut file, &journal).map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())?;
    Ok(scripts)
}

fn copy_entry(entry: &mut zip::read::ZipFile<'_, File>, output: &mut File) -> Result<(), String> {
    let size = entry.size();
    let count = io::copy(&mut entry.take(size + 1), output).map_err(|error| error.to_string())?;
    if count != size {
        return Err("Windows archive length mismatch".into());
    }
    Ok(())
}

fn validate_binary(path: &Path) -> Result<(), String> {
    let mut file = files::open(path, false).map_err(|error| error.to_string())?;
    let mut header = [0; 64];
    file.read_exact(&mut header)
        .map_err(|error| error.to_string())?;
    if &header[..2] != b"MZ" {
        return Err("Missing Windows executable".into());
    }
    let offset = u32::from_le_bytes(header[60..64].try_into().unwrap());
    file.seek(SeekFrom::Start(u64::from(offset)))
        .map_err(|error| error.to_string())?;
    let mut pe = [0; 6];
    file.read_exact(&mut pe)
        .map_err(|error| error.to_string())?;
    let expected = if ARCH == "arm64" { 0xaa64u16 } else { 0x8664 };
    if &pe[..4] != b"PE\0\0" || u16::from_le_bytes(pe[4..].try_into().unwrap()) != expected {
        return Err("Executable architecture does not match the update".into());
    }
    Ok(())
}

fn same_release(prepared: &Path, installed: &Path) -> io::Result<bool> {
    let mut budget = MAX_UNPACKED;
    let mut pending = vec![(prepared.to_owned(), installed.to_owned())];
    let mut visited = 0;
    while let Some((left, right)) = pending.pop() {
        let _left = files::open(&left, true)?;
        let _right = files::open(&right, true)?;
        let mut names = std::collections::HashSet::new();
        for entry in fs::read_dir(&left)? {
            visited += 1;
            if visited > 8192 {
                return Err(io::Error::other("Windows archive file count limit"));
            }
            let entry = entry?;
            let name = entry.file_name();
            let target = right.join(&name);
            names.insert(name);
            if entry.file_type()?.is_dir() {
                pending.push((entry.path(), target));
                continue;
            }
            if entry.path() == prepared.join(VERSION_MARKER) {
                let read = |path| -> io::Result<VersionMarker> {
                    let bytes = read_local(path, 40 * 1024 * 1024)?;
                    serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes))
                        .map_err(io::Error::other)
                };
                let (mut source, mut target) = (read(&entry.path())?, read(&target)?);
                source.files.sort();
                target.files.sort();
                if source.payload != target.payload || source.files != target.files {
                    return Ok(false);
                }
                continue;
            }
            let source = files::open(&entry.path(), false)?;
            let target = files::open(&target, false)?;
            let bytes = source.metadata()?.len();
            if bytes > budget || target.metadata()?.len() != bytes {
                return Ok(false);
            }
            budget -= bytes;
            let digest = |file: File| -> io::Result<[u8; 32]> {
                let mut sha = Sha256::new();
                if io::copy(&mut file.take(bytes + 1), &mut sha)? != bytes {
                    return Err(io::Error::other("Version file changed during verification"));
                }
                Ok(sha.finalize().into())
            };
            if digest(source)? != digest(target)? {
                return Ok(false);
            }
        }
        for entry in fs::read_dir(&right)? {
            if !names.remove(&entry?.file_name()) {
                return Ok(false);
            }
        }
        if !names.is_empty() {
            return Ok(false);
        }
    }
    Ok(true)
}

struct InstallLock(OwnedHandle);

impl InstallLock {
    fn acquire() -> Result<Self, String> {
        Self::wait(10_000)?.ok_or_else(|| "Another Fastra install or uninstall is running".into())
    }

    fn wait(timeout_ms: u32) -> Result<Option<Self>, String> {
        use windows_sys::Win32::{
            Foundation::{WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT},
            System::Threading::{CreateMutexW, WaitForSingleObject},
        };
        let sid = crate::windows_native::current_user_sid().map_err(|error| error.to_string())?;
        let name = crate::windows_native::wide(&format!(r"Global\Fastra.Install.{sid}"));
        let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        if mutex.is_null() {
            return Err(io::Error::last_os_error().to_string());
        }
        let mutex = unsafe { OwnedHandle::from_raw_handle(mutex) };
        match unsafe { WaitForSingleObject(mutex.as_raw_handle(), timeout_ms) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => Ok(Some(Self(mutex))),
            WAIT_TIMEOUT => Ok(None),
            _ => Err(io::Error::last_os_error().to_string()),
        }
    }
}

impl Drop for InstallLock {
    fn drop(&mut self) {
        use windows_sys::Win32::System::Threading::ReleaseMutex;
        unsafe { ReleaseMutex(self.0.as_raw_handle()) };
    }
}

fn move_file(source: &Path, target: &Path, flags: u32) -> Result<(), String> {
    if unsafe {
        MoveFileExW(
            files::wide(source.as_os_str()).as_ptr(),
            files::wide(target.as_os_str()).as_ptr(),
            flags,
        )
    } == 0
    {
        Err(io::Error::last_os_error().to_string())
    } else {
        Ok(())
    }
}

fn replace(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut temp = tempfile::Builder::new()
        .prefix(".fastra-")
        .tempfile_in(path.parent().unwrap())
        .map_err(|error| error.to_string())?;
    temp.write_all(bytes).map_err(|error| error.to_string())?;
    temp.as_file()
        .sync_all()
        .map_err(|error| error.to_string())?;
    let temp = temp.into_temp_path();
    move_file(
        &temp,
        path,
        MOVEFILE_WRITE_THROUGH | MOVEFILE_REPLACE_EXISTING,
    )
}

fn write_marker(root: &Path, marker: &Marker) -> Result<(), String> {
    let bytes = serde_json::to_vec(marker).map_err(|error| error.to_string())?;
    replace(&root.join(".fastra-install.json"), &bytes)
}

fn script_hash(root: &Path, name: &str) -> Result<String, String> {
    let bytes = read_local(&root.join(name), MAX_SCRIPT).map_err(|error| error.to_string())?;
    Ok(format!("{:X}", Sha256::digest(bytes)))
}

fn prepare_scripts(root: &Path, marker: &mut Marker, scripts: &[Script]) -> Result<(), String> {
    // Erst alle Ziele prüfen. read_local lehnt auch Verzeichnisse und
    // Reparse-Points ab. Fehlende Skripte kann das vollständige Setup reparieren.
    for script in scripts {
        let old = script_hash(root, script.name)?;
        let hashes = marker
            .root_files
            .get_mut(script.name)
            .filter(|known| known.contains(&old))
            .ok_or_else(|| format!("Fastra cannot verify ownership of {}", script.name))?;
        let new = format!("{:X}", Sha256::digest(&script.bytes));
        *hashes = if new == old {
            vec![new]
        } else {
            vec![new, old]
        };
    }
    Ok(())
}

fn update_scripts(root: &Path, marker: &mut Marker, scripts: &[Script]) -> Result<(), String> {
    // Bei Unterbrechung bleibt für jedes Skript sowohl die alte als auch
    // die neue Fassung nachweisbar. Der Versionszeiger wechselt erst danach.
    if scripts
        .iter()
        .any(|script| marker.root_files[script.name].len() == 2)
    {
        write_marker(root, marker)?;
        for script in scripts {
            let hashes = marker.root_files.get_mut(script.name).unwrap();
            if hashes.len() == 2 {
                if script_hash(root, script.name)? != hashes[1] {
                    return Err(format!("Installation file changed: {}", script.name));
                }
                replace(&root.join(script.name), &script.bytes)?;
                hashes.truncate(1);
            }
        }
    }
    Ok(())
}

fn scripts_current(marker: &Marker) -> bool {
    EMBEDDED_SCRIPTS.iter().all(|(name, bytes)| {
        marker.root_files.get(*name).is_some_and(|hashes| {
            hashes.len() == 1 && hashes[0] == format!("{:X}", Sha256::digest(bytes))
        })
    })
}

fn repair_scripts(root: &Path, marker: &mut Marker) -> Result<(), String> {
    if scripts_current(marker) {
        return Ok(());
    }
    let scripts = EMBEDDED_SCRIPTS.map(|(name, bytes)| Script {
        name,
        bytes: bytes.to_vec(),
    });
    prepare_scripts(root, marker, &scripts)?;
    update_scripts(root, marker, &scripts)?;
    write_marker(root, marker)
}

pub(crate) fn repair_on_start() {
    let Ok(installed) = install_root() else {
        return;
    };
    if scripts_current(&installed.marker) {
        return;
    }
    // Eine weiterleitende Instanz beendet sich sofort. Ein eigener Prozess
    // überlebt das Ende beider Editoren und wartet außerhalb des UI-Threads.
    let started = std::env::current_exe().and_then(|path| {
        std::process::Command::new(path)
            .arg("--repair-install-scripts")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
    });
    if let Err(error) = started {
        repair_failed(&error.to_string());
    }
}

fn repair_failed(error: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, MB_OK};
    eprintln!("Fastra: could not refresh uninstall scripts: {error}");
    let title = crate::windows_native::wide("Fastra");
    let message = crate::windows_native::wide(concat!(
        "Die Deinstallationsskripte konnten nicht erneuert werden. ",
        "Bitte Fastra vor der Deinstallation erneut starten.\n\n",
        "Could not refresh the uninstall scripts. Please restart Fastra before uninstalling."
    ));
    unsafe {
        MessageBoxW(std::ptr::null_mut(), message.as_ptr(), title.as_ptr(), MB_OK | MB_ICONWARNING);
    }
}

pub(crate) fn repair_worker() -> i32 {
    let repair = || -> Result<(), String> {
        // Die aktive Installation kann sich während der Wartezeit ändern.
        // Niemals Vorlagen einer inzwischen abgelösten Version schreiben.
        for _ in 0..12 {
            let Some(_lock) = InstallLock::wait(10_000)? else {
                continue;
            };
            let mut active = install_root()?;
            if active.current == version(env!("FASTRA_PRODUCT_VERSION"))? {
                repair_scripts(&active.root, &mut active.marker)?;
            }
            return Ok(());
        }
        Err("Another Fastra install or uninstall is running".into())
    };
    if let Err(error) = repair() {
        repair_failed(&error);
        return 1;
    }
    0
}

struct RegistryKey(HKEY);

impl Drop for RegistryKey {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

impl RegistryKey {
    fn read_string(&self, name: &str) -> io::Result<Option<OsString>> {
        let name = files::wide(OsStr::new(name));
        let mut buffer = vec![0u16; 32_768];
        let mut bytes = (buffer.len() * size_of::<u16>()) as u32;
        let status = unsafe {
            RegGetValueW(
                self.0,
                std::ptr::null(),
                name.as_ptr(),
                RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND,
                std::ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        match status {
            ERROR_SUCCESS if bytes % 2 == 0 => buffer
                .get(..bytes as usize / 2)
                .and_then(|value| value.strip_suffix(&[0]))
                .filter(|value| !value.contains(&0))
                .map(|value| Some(OsString::from_wide(value)))
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "Invalid registry string")
                }),
            ERROR_SUCCESS => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid registry string length",
            )),
            ERROR_FILE_NOT_FOUND => Ok(None),
            error => Err(io::Error::from_raw_os_error(error as i32)),
        }
    }

    fn write_string(&self, name: &str, value: &OsStr) -> io::Result<()> {
        let name = files::wide(OsStr::new(name));
        let value = files::wide(value);
        let status = unsafe {
            RegSetValueExW(
                self.0,
                name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * size_of::<u16>()) as u32,
            )
        };
        match status {
            ERROR_SUCCESS => Ok(()),
            error => Err(io::Error::from_raw_os_error(error as i32)),
        }
    }
}

fn sync_uninstall_version(root: &Path, version: &Version) -> io::Result<()> {
    sync_uninstall_version_at(
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Fastra",
        root,
        version,
    )
}

fn sync_uninstall_version_at(subkey: &str, root: &Path, version: &Version) -> io::Result<()> {
    let subkey = files::wide(OsStr::new(subkey));
    let mut handle = std::ptr::null_mut();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_SET_VALUE,
            &mut handle,
        )
    };
    let key = match status {
        ERROR_SUCCESS => RegistryKey(handle),
        ERROR_FILE_NOT_FOUND => return Ok(()),
        error => return Err(io::Error::from_raw_os_error(error as i32)),
    };
    let Some(location) = key.read_string("InstallLocation")? else {
        return Ok(());
    };
    let location = Path::new(&location);
    if !location.is_absolute() {
        return Ok(());
    }
    // Beide Verzeichnisse über offene Handles vergleichen und bis zum Schreiben offen halten.
    let (Ok(registered), Ok(installed)) = (files::open(location, true), files::open(root, true))
    else {
        return Ok(());
    };
    let (Ok(registered_id), Ok(installed_id)) = (
        fastra_io::file_identity(&registered),
        fastra_io::file_identity(&installed),
    ) else {
        return Ok(());
    };
    if registered_id == installed_id
        && key
            .read_string("DisplayName")?
            .is_none_or(|name| name == "Fastra")
        && key
            .read_string("Publisher")?
            .is_none_or(|publisher| publisher == "Fastra" || publisher == "Daniel Mueller")
    {
        let version = version.to_string();
        let wanted = OsStr::new(&version);
        if key.read_string("DisplayVersion")?.as_deref() != Some(wanted) {
            key.write_string("DisplayVersion", wanted)?;
        }
    }
    Ok(())
}

fn sync_managed_metadata(isolated: bool, sync: impl FnOnce() -> io::Result<()>) {
    if !isolated {
        if let Err(error) = sync() {
            eprintln!(
                "Fastra update metadata warning: could not synchronize DisplayVersion: {error}"
            );
        }
    }
}

fn install(ticket: Ticket, lang: Language) -> Result<(), String> {
    let _lock = InstallLock::acquire()?;
    let Installation {
        root,
        mut marker,
        current,
        pointer_hash,
        isolated,
    } = install_root()?;
    if !same_path(&root, &ticket.root)
        || (matches!(&ticket.source, Source::Local(_)) && !isolated)
        || ticket.version <= current
        || ticket.version <= version(env!("FASTRA_PRODUCT_VERSION"))?
    {
        return Err("The active Fastra installation changed after the update check".into());
    }
    let versions = root.join("versions");
    match fs::create_dir(&versions) {
        Ok(()) => (),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
        Err(error) => return Err(error.to_string()),
    }
    let _versions = files::open(&versions, true).map_err(|error| error.to_string())?;
    let stage = tempfile::Builder::new()
        .prefix(".fastra-update-")
        .tempdir_in(&versions)
        .map_err(|error| error.to_string())?;
    use std::os::windows::fs::OpenOptionsExt;
    let archive_path = stage.path().join("package.zip");
    let mut archive = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(archive_path)
        .map_err(|error| error.to_string())?;
    let count = match ticket.source {
        Source::Local(path) => {
            let input = files::open(&path, false).map_err(|error| error.to_string())?;
            io::copy(&mut input.take(ticket.package.size + 1), &mut archive)
                .map_err(|error| error.to_string())?
        }
        Source::Https(url) => https::copy(&url, ticket.package.size, &mut archive)
            .map_err(|error| error.to_string())?,
    };
    if count != ticket.package.size {
        return Err("Windows archive size mismatch".into());
    }
    archive.rewind().map_err(|error| error.to_string())?;
    let mut digest = Sha256::new();
    io::copy(&mut archive, &mut digest).map_err(|error| error.to_string())?;
    let digest = format!("{:x}", digest.finalize());
    if digest != ticket.package.sha256 {
        return Err(lang
            .text(
                "SHA-256 des Updatearchivs stimmt nicht.",
                "Update archive SHA-256 does not match.",
            )
            .into());
    }
    archive.rewind().map_err(|error| error.to_string())?;
    let prepared = stage.path().join("release");
    fs::create_dir(&prepared).map_err(|error| error.to_string())?;
    let scripts = unpack(
        archive,
        &prepared,
        stage.path(),
        digest,
        &ticket.version,
        &ticket.date,
    )?;
    if scripts.is_empty() && ticket.kind == PackageKind::Setup {
        return Err("Windows setup archive lacks installation scripts".into());
    }
    prepare_scripts(&root, &mut marker, &scripts)?;
    let destination = versions.join(ticket.version.to_string());
    if destination
        .try_exists()
        .map_err(|error| error.to_string())?
    {
        // Nach einem Abbruch zwischen Veröffentlichung und Zeigerwechsel
        // kann dieselbe vollständig geprüfte Version wiederverwendet werden.
        if !same_release(&prepared, &destination).map_err(|error| error.to_string())? {
            return Err(
                "The existing Windows version directory differs from the verified release".into(),
            );
        }
    } else {
        move_file(&prepared, &destination, MOVEFILE_WRITE_THROUGH)?;
    }

    update_scripts(&root, &mut marker, &scripts)?;
    let current = root.join("current-version.txt");
    let new_pointer = format!("{}\n", ticket.version);
    let new_hash = format!("{:X}", Sha256::digest(new_pointer.as_bytes()));
    // Wie Set-OwnedFile im Installer bleiben beide Hashes gültig, wenn der Prozess
    // zwischen den beiden atomaren Ersetzungen beendet wird.
    marker.root_files.insert(
        "current-version.txt".into(),
        vec![new_hash.clone(), pointer_hash],
    );
    write_marker(&root, &marker)?;
    replace(&current, new_pointer.as_bytes())?;
    sync_managed_metadata(isolated, || sync_uninstall_version(&root, &ticket.version));
    marker
        .root_files
        .insert("current-version.txt".into(), vec![new_hash]);
    if let Err(error) = write_marker(&root, &marker) {
        eprintln!("Fastra update: could not finalize the pointer ownership marker: {error}");
    }
    Ok(())
}

pub(crate) fn button(ui: &Rc<Ui>) -> gtk::Button {
    let label = ui.lang.text("Updates …", "Updates …");
    let button = gtk::Button::with_label(label);
    let weak = Rc::downgrade(ui);
    button.connect_clicked(move |_| {
        if let Some(ui) = weak.upgrade() {
            dialog(&ui, None);
        }
    });
    use std::sync::atomic::{AtomicBool, Ordering};
    static SCHEDULED: AtomicBool = AtomicBool::new(false);
    if SCHEDULED.swap(true, Ordering::Relaxed) {
        return button;
    }
    let lang = ui.lang;
    let weak = Rc::downgrade(ui);
    glib::timeout_add_local_once(std::time::Duration::from_secs(3), move || {
        git_view::background(
            move || check(true, lang),
            move |result| {
                if let (Ok(Some(ticket)), Some(ui)) =
                    (result, weak.upgrade().filter(|ui| ui.window.is_visible()))
                {
                    dialog(&ui, Some(ticket));
                }
            },
        );
    });
    button
}

fn set_status(row: &gtk::Box, text: &str) {
    // AccessKit liefert bei geänderten GTK-Labels weiter den ersten Text,
    // selbst mit explizitem zugänglichem Namen. Nur das nicht fokussierbare
    // Label austauschen. Die Statuszeile und die Bedienelemente bleiben stabil.
    if let Some(previous) = row.first_child() {
        row.remove(&previous);
    }
    row.append(&git_view::label(text));
}

thread_local! {
    static INSTALLING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(crate) fn installation_pending() -> bool {
    INSTALLING.get()
}

fn dialog(ui: &Rc<Ui>, initial: Option<Ticket>) {
    let lang = ui.lang;
    let window = git_view::window(ui, lang.text("Fastra-Updates", "Fastra updates"), true);
    let root = git_view::column();
    root.append(&git_view::label(&format!(
        "Fastra {} · Windows {ARCH}",
        env!("FASTRA_PRODUCT_VERSION")
    )));
    let status = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .accessible_role(gtk::AccessibleRole::Status)
        .build();
    set_status(&status, "");
    root.append(&status);
    let check_button = gtk::Button::with_label(lang.text("Jetzt prüfen", "Check now"));
    let install_button = gtk::Button::with_label(lang.text(
        "Update laden und installieren",
        "Download and install update",
    ));
    let close = gtk::Button::with_label(lang.text("Schließen", "Close"));
    for button in [&check_button, &install_button, &close] {
        root.append(button);
    }
    let weak_window = window.downgrade();
    close.connect_clicked(move |_| {
        if let Some(window) = weak_window.upgrade() {
            window.close();
        }
    });
    let ticket = Rc::new(RefCell::new(None));
    let update = {
        let ticket = ticket.clone();
        let status = status.downgrade();
        let install = install_button.downgrade();
        move |result: Result<Option<Ticket>, String>| {
            let (Some(status), Some(install)) = (status.upgrade(), install.upgrade()) else {
                return;
            };
            match result {
                Ok(value) => {
                    let text = if let Some(value) = &value {
                        format!(
                            "{} {}",
                            lang.text("Neue Version verfügbar.", "New version available."),
                            value.version
                        )
                    } else {
                        lang.text("Diese Version ist aktuell.", "This version is up to date.")
                            .into()
                    };
                    set_status(&status, &text);
                    install.set_sensitive(value.is_some());
                    *ticket.borrow_mut() = value;
                }
                Err(error) => {
                    install.set_sensitive(false);
                    let message =
                        lang.text("Updateprüfung fehlgeschlagen.", "Update check failed.");
                    set_status(&status, &format!("{message} {error}"));
                }
            }
        }
    };
    install_button.set_sensitive(false);
    if initial.is_some() {
        update(Ok(initial));
    }
    let check_ticket = ticket.clone();
    let checking = status.downgrade();
    let during_check = install_button.downgrade();
    check_button.connect_clicked(move |button| {
        check_ticket.borrow_mut().take();
        button.set_sensitive(false);
        if let Some(install) = during_check.upgrade() {
            install.set_sensitive(false);
        }
        if let Some(status) = checking.upgrade() {
            set_status(
                &status,
                lang.text("Signierten Feed prüfen …", "Checking signed feed …"),
            );
        }
        let button = button.downgrade();
        let update = update.clone();
        git_view::background(
            move || check(false, lang),
            move |result| {
                if let Some(button) = button.upgrade() {
                    button.set_sensitive(true);
                }
                update(result);
            },
        );
    });
    let weak_status = status.downgrade();
    let weak_check = check_button.downgrade();
    install_button.connect_clicked(move |button| {
        if installation_pending() {
            if let Some(status) = weak_status.upgrade() {
                set_status(
                    &status,
                    lang.text("Ein Update läuft bereits.", "An update is already running."),
                );
            }
            return;
        }
        let Some(ticket) = ticket.borrow_mut().take() else {
            return;
        };
        button.set_sensitive(false);
        if let Some(check) = weak_check.upgrade() {
            check.set_sensitive(false);
        }
        let status = weak_status.clone();
        let check = weak_check.clone();
        if let Some(status) = status.upgrade() {
            set_status(
                &status,
                lang.text(
                    "Update wird geladen und geprüft …",
                    "Downloading and verifying the update …",
                ),
            );
        }
        // Auch beim Schließen des letzten Fensters den Worker bis zur
        // Bereinigung seines temporären Installationsordners laufen lassen.
        let hold = gtk::gio::Application::default().map(|app| app.hold());
        INSTALLING.set(true);
        crate::application_lifecycle::abort_quit();
        git_view::background(
            move || install(ticket, lang),
            move |result| {
                let _hold = hold;
                INSTALLING.set(false);
                if let Some(check) = check.upgrade() {
                    check.set_sensitive(true);
                }
                if let Some(status) = status.upgrade() {
                    let message = match result {
                        Ok(()) => lang
                            .text(
                                "Update installiert. Es wird beim nächsten Start verwendet.",
                                "Update installed. It will be used at the next launch.",
                            )
                            .into(),
                        Err(error) => format!(
                            "{} {error}",
                            lang.text("Installation fehlgeschlagen.", "Installation failed.")
                        ),
                    };
                    set_status(&status, &message);
                }
            },
        );
    });
    window.set_child(Some(&root));
    window.present();
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mit windows/sign-feed.py sign und einem separaten Ed25519-Testschlüssel erzeugt.
    const FIXTURE_KEY: &str = "Sb5rwJVdgnwhZpuU8rCKvdYmpZSJoM/dYlFYux7T9lY=";
    const FIXTURE: &str = r#"{
  "date": "2026-12-25",
  "packages": {
    "arm64": {
      "sha256": "1212121212121212121212121212121212121212121212121212121212121212",
      "size": 100,
      "url": "https://example.invalid/Pr\u00fcfung/Fastra-1.243.90-windows-arm64-setup.zip"
    },
    "x64": {
      "sha256": "abababababababababababababababababababababababababababababababab",
      "size": 200,
      "url": "https://example.invalid/Pr\u00fcfung/Fastra-1.243.90-windows-x64-setup.zip"
    }
  },
  "signature": "V3U1odXi+m1F7gxxoCu60ZkXS+YaNDzEKUtn+IDi7df+1qrg0Qa1JcEDxxZNC5USvdEJt9VmYwq5PjpCzaJ8Cw==",
  "version": "1.243.90"
}"#;

    #[test]
    fn verifies_canonical_signed_feed() {
        let lang = Language(false);
        let feed = signed_feed(FIXTURE.as_bytes(), FIXTURE_KEY, lang).unwrap();
        let candidate = version(&feed.version).unwrap();
        assert_eq!(candidate, Version::new(1, 243, 90));
        assert_eq!(feed.packages.x64.size, 200);
        assert!(package_source(&feed.packages.arm64, &candidate, "arm64", false).is_ok());
        let mut bare = feed.packages.arm64;
        bare.url = "https://example.invalid/payload.zip".into();
        assert!(package_source(&bare, &candidate, "arm64", false).is_err());
        bare.url = "file:///C:/Test/%70ayload.zip".into();
        assert_eq!(
            package_source(&bare, &candidate, "arm64", true).unwrap().1,
            PackageKind::OfflinePayload
        );
        let modified = FIXTURE.replace("2026-12-25", "2026-12-26");
        assert!(signed_feed(modified.as_bytes(), FIXTURE_KEY, lang).is_err());
    }

    #[test]
    fn uninstall_metadata_is_updated_only_for_owned_managed_installations() {
        use windows_sys::Win32::System::Registry::{
            RegCreateKeyExW, RegDeleteKeyW, REG_CREATED_NEW_KEY,
        };

        struct TestSubkey(Vec<u16>);
        impl Drop for TestSubkey {
            fn drop(&mut self) {
                unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, self.0.as_ptr()) };
            }
        }

        let fixture = tempfile::Builder::new()
            .prefix("FastraTest-")
            .tempdir_in(".")
            .unwrap();
        let root = fixture.path().canonicalize().unwrap();
        let foreign = root.join("foreign");
        fs::create_dir(&foreign).unwrap();
        let subkey = format!(
            r"Software\{}-{}",
            root.file_name().unwrap().to_string_lossy(),
            std::process::id()
        );
        let version = Version::new(1, 244, 1);

        sync_uninstall_version_at(&subkey, &root, &version).unwrap();
        let subkey_wide = files::wide(OsStr::new(&subkey));
        let mut handle = std::ptr::null_mut();
        let mut disposition = 0;
        assert_eq!(
            unsafe {
                RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    subkey_wide.as_ptr(),
                    0,
                    std::ptr::null(),
                    0,
                    KEY_QUERY_VALUE | KEY_SET_VALUE,
                    std::ptr::null(),
                    &mut handle,
                    &mut disposition,
                )
            },
            ERROR_SUCCESS
        );
        let key = RegistryKey(handle);
        assert_eq!(disposition, REG_CREATED_NEW_KEY);
        let _cleanup = TestSubkey(subkey_wide);

        key.write_string("DisplayVersion", OsStr::new("1.244.0"))
            .unwrap();
        key.write_string("InstallLocation", foreign.as_os_str())
            .unwrap();
        sync_uninstall_version_at(&subkey, &root, &version).unwrap();
        assert_eq!(
            key.read_string("DisplayVersion").unwrap(),
            Some("1.244.0".into())
        );

        // Die Registry enthält gewöhnlich einen DOS-Pfad, der Updater einen Handle-Pfad.
        let location = files::shell_path(&root);
        let location = OsString::from_wide(&location[..location.len() - 1]);
        key.write_string("InstallLocation", &location).unwrap();
        sync_managed_metadata(true, || sync_uninstall_version_at(&subkey, &root, &version));
        assert_eq!(
            key.read_string("DisplayVersion").unwrap(),
            Some("1.244.0".into())
        );

        for (field, owned) in [("DisplayName", "Fastra"), ("Publisher", "Daniel Mueller")] {
            key.write_string(field, OsStr::new("Other App")).unwrap();
            sync_uninstall_version_at(&subkey, &root, &version).unwrap();
            assert_eq!(
                key.read_string("DisplayVersion").unwrap(),
                Some("1.244.0".into()),
                "{field}"
            );
            key.write_string(field, OsStr::new(owned)).unwrap();
        }

        sync_uninstall_version_at(&subkey, &root, &version).unwrap();
        assert_eq!(
            key.read_string("DisplayVersion").unwrap(),
            Some("1.244.1".into())
        );
    }

    fn zip_fixture(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        for (name, bytes) in entries {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn setup_archives_publish_only_version_files() {
        let root = tempfile::tempdir_in(".").unwrap();
        let root_path = fastra_io::canonicalize_local(root.path()).unwrap();
        let mut app = [0; 70];
        app[..2].copy_from_slice(b"MZ");
        app[60] = 64;
        app[64..68].copy_from_slice(b"PE\0\0");
        let machine = if ARCH == "arm64" { 0xaa64u16 } else { 0x8664 };
        app[68..].copy_from_slice(&machine.to_le_bytes());
        let release_version = Version::new(1, 244, 8);
        let date = "2026-12-27";
        let metadata = serde_json::to_vec(&serde_json::json!({
            "version": release_version.to_string(), "date": date, "arch": ARCH
        }))
        .unwrap();
        let payload = zip_fixture(&[
            ("version/bundle.json", &metadata),
            ("Fastra.exe", b"launcher"),
            ("version/fastra-app.exe", &app),
        ]);
        let setup = zip_fixture(&[
            ("payload.zip", &payload),
            ("install-common.ps1", b"common"),
            ("uninstall.ps1", b"remove"),
            ("uninstall.cmd", b"cmd"),
        ]);
        let flat = zip_fixture(&[("fastra-app.exe", &app), ("bundle.json", &metadata)]);
        for (archive, expected) in [(&setup, &payload), (&payload, &payload), (&flat, &flat)] {
            let stage = tempfile::tempdir_in(&root_path).unwrap();
            let input = stage.path().join("package.zip");
            fs::write(&input, archive).unwrap();
            let release = stage.path().join("release");
            fs::create_dir(&release).unwrap();
            let digest = format!("{:x}", Sha256::digest(archive));
            let scripts = unpack(
                File::open(input).unwrap(),
                &release,
                stage.path(),
                digest,
                &release_version,
                date,
            )
            .unwrap();
            assert_eq!(scripts.len(), if archive == &setup { 3 } else { 0 });
            assert_eq!(fs::read(release.join("fastra-app.exe")).unwrap(), app);
            assert!(!release.join("Fastra.exe").exists());
            let journal: VersionMarker =
                serde_json::from_slice(&fs::read(release.join(VERSION_MARKER)).unwrap()).unwrap();
            assert_eq!(journal.payload, format!("{:x}", Sha256::digest(expected)));
            assert_eq!(journal.files.len(), 2);
            assert_eq!(journal.files[1].path, "fastra-app.exe");
        }
        for (version, expected_date) in [
            (Version::new(1, 244, 9), date),
            (release_version, "2026-12-28"),
        ] {
            let stage = tempfile::tempdir_in(&root_path).unwrap();
            let input = stage.path().join("package.zip");
            fs::write(&input, &setup).unwrap();
            let release = stage.path().join("release");
            fs::create_dir(&release).unwrap();
            let result = unpack(
                File::open(input).unwrap(),
                &release,
                stage.path(),
                String::new(),
                &version,
                expected_date,
            );
            assert!(matches!(result, Err(error) if error.contains("bundle metadata")));
            assert!(!release.join(VERSION_MARKER).exists());
        }
        assert!(!safe_archive_name("version/../fastra-app.exe"));
    }

    #[test]
    fn setup_scripts_require_ownership_and_allow_interrupted_updates() {
        let dir = tempfile::tempdir_in(".").unwrap();
        let root = fastra_io::canonicalize_local(dir.path()).unwrap();
        let mut marker = Marker {
            product: "Fastra".into(),
            arch: ARCH.into(),
            root_files: BTreeMap::new(),
        };
        let scripts = EMBEDDED_SCRIPTS.map(|(name, _)| Script {
            name,
            bytes: name.as_bytes().to_vec(),
        });
        for (name, _) in EMBEDDED_SCRIPTS {
            fs::write(root.join(name), b"old").unwrap();
            marker
                .root_files
                .insert(name.into(), vec![script_hash(&root, name).unwrap()]);
        }
        fs::write(root.join(scripts[2].name), b"private").unwrap();
        assert!(repair_scripts(&root, &mut marker).is_err());
        assert_eq!(fs::read(root.join(scripts[0].name)).unwrap(), b"old");
        assert_eq!(fs::read(root.join(scripts[2].name)).unwrap(), b"private");
        fs::write(root.join(scripts[2].name), b"old").unwrap();
        prepare_scripts(&root, &mut marker, &scripts).unwrap();
        update_scripts(&root, &mut marker, &scripts).unwrap();
        // Den Zwischenmarker mit einer noch ausstehenden Ersetzung erneut laden.
        let mut saved: Marker =
            serde_json::from_slice(&fs::read(root.join(".fastra-install.json")).unwrap()).unwrap();
        fs::write(root.join(scripts[1].name), b"old").unwrap();
        prepare_scripts(&root, &mut saved, &scripts).unwrap();
        update_scripts(&root, &mut saved, &scripts).unwrap();
        for script in scripts {
            assert_eq!(fs::read(root.join(script.name)).unwrap(), script.bytes);
            assert_eq!(
                saved.root_files[script.name],
                vec![script_hash(&root, script.name).unwrap()]
            );
        }

        // Wie nach einem Update mit einem alten Editor liegen jetzt noch
        // frühere, aber nachweislich von Fastra verwaltete Skripte vor.
        repair_scripts(&root, &mut saved).unwrap();
        let marker_path = root.join(".fastra-install.json");
        let mut final_marker: Marker =
            serde_json::from_slice(&fs::read(&marker_path).unwrap()).unwrap();
        assert!(scripts_current(&final_marker));
        for (name, bytes) in EMBEDDED_SCRIPTS {
            assert_eq!(fs::read(root.join(name)).unwrap(), bytes);
        }
        let modified = fs::metadata(&marker_path).unwrap().modified().unwrap();
        repair_scripts(&root, &mut final_marker).unwrap();
        assert_eq!(
            fs::metadata(marker_path).unwrap().modified().unwrap(),
            modified
        );
    }
}
