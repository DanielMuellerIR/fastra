use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_PROJECT_SOURCES: usize = 2_000;
pub const MAX_PROJECT_BYTES: usize = 64 * 1024 * 1024;
const MAX_INPUTS: usize = 4_000;
const MAX_ENTRIES: usize = 12_000;
const MAX_DIAGNOSTICS: usize = 200;

#[derive(Clone, Debug)]
pub struct ProjectFileDiagnostics {
    pub path: PathBuf,
    pub fingerprint: [u8; 32],
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug)]
pub struct ProjectDiagnostics {
    pub checked_files: usize,
    pub files: Vec<ProjectFileDiagnostics>,
}

#[derive(PartialEq, Eq)]
pub(super) struct Basis {
    inputs: BTreeMap<PathBuf, [u8; 32]>,
    sources: BTreeSet<PathBuf>,
}

pub(super) fn project_file(root: &Path) -> Result<PathBuf> {
    [root.join("Project"), root.to_path_buf()]
        .into_iter()
        .find_map(|dir| {
            fs::read_dir(dir)
                .ok()?
                .take(256)
                .filter_map(std::result::Result::ok)
                .find(|entry| {
                    entry
                        .path()
                        .extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("4dproject"))
                })
                .map(|entry| entry.path())
        })
        .ok_or_else(|| {
            error(
                ErrorKind::Source,
                "No project file in the selected workspace",
            )
        })
}

impl Basis {
    pub(super) fn read(root: &Path, cancel: &Cancellation) -> Result<Self> {
        let project = project_file(root)?;
        let mut walk = Walk {
            root,
            cancel,
            entries: 0,
            bytes: 0,
            basis: Self {
                inputs: BTreeMap::new(),
                sources: BTreeSet::new(),
            },
        };
        walk.input(&project, false)?;
        walk.directory(&project.with_file_name("Sources"), true, 0)?;
        walk.directory(&project.with_file_name("DerivedData"), false, 0)?;
        walk.directory(&root.join("Components"), false, 0)?;
        if walk.basis.sources.is_empty() {
            return Err(error(
                ErrorKind::NoDiagnostics,
                "No saved 4D methods in project Sources",
            ));
        }
        Ok(walk.basis)
    }

    pub(super) fn bind(self, root: &Path, reports: Vec<Report>) -> Result<ProjectDiagnostics> {
        let mut expected = BTreeMap::new();
        for path in &self.sources {
            let relative = path
                .strip_prefix(root)
                .map_err(io_error)?
                .to_str()
                .ok_or_else(|| error(ErrorKind::Source, "Method path must be UTF-8"))?;
            expected.insert(relative, path);
        }
        let mut files = Vec::new();
        let mut findings = 0;
        for report in reports {
            let relative = relative_uri(&report.uri)?;
            let path = expected.remove(relative.as_str()).ok_or_else(|| {
                error(
                    ErrorKind::NoDiagnostics,
                    "Unbound or duplicate workspace report",
                )
            })?;
            if !report.diagnostics.is_empty() {
                findings += report.diagnostics.len();
                if findings > MAX_DIAGNOSTICS {
                    return Err(error(
                        ErrorKind::Limit,
                        "At most 200 project diagnostics; no partial result",
                    ));
                }
                files.push(ProjectFileDiagnostics {
                    path: path.clone(),
                    fingerprint: self.inputs[path],
                    diagnostics: report.diagnostics,
                });
            }
        }
        if !expected.is_empty() {
            return Err(error(
                ErrorKind::NoDiagnostics,
                format!(
                    "Missing reports for {} of {} saved sources",
                    expected.len(),
                    self.sources.len()
                ),
            ));
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(ProjectDiagnostics {
            checked_files: self.sources.len(),
            files,
        })
    }
}

/// Der Engine wird der gespeicherte Stand überlassen. Die Bindung erkennt auch
/// Änderungen an lokalen Komponenten und Projektmetadaten während der Abfrage.
struct Walk<'a> {
    root: &'a Path,
    cancel: &'a Cancellation,
    entries: usize,
    bytes: usize,
    basis: Basis,
}

impl Walk<'_> {
    fn directory(&mut self, path: &Path, host_sources: bool, depth: usize) -> Result<()> {
        check(self.cancel)?;
        if depth > 32 {
            return Err(error(ErrorKind::Limit, "4D project directory depth: 32"));
        }
        let metadata = match fs::symlink_metadata(path) {
            Ok(value) => value,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !host_sources => return Ok(()),
            Err(e) => return Err(io_error(e)),
        };
        if !metadata.file_type().is_dir() || fs::canonicalize(path).map_err(io_error)? != path {
            return Err(error(
                ErrorKind::Source,
                "4D project source folder must be a local directory",
            ));
        }
        for item in fs::read_dir(path).map_err(io_error)? {
            check(self.cancel)?;
            self.entries += 1;
            if self.entries > MAX_ENTRIES {
                return Err(error(ErrorKind::Limit, "4D project scan: 12000 entries"));
            }
            let item = item.map_err(io_error)?;
            let name = item.file_name();
            if name.as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let child = item.path();
            let kind = item.file_type().map_err(io_error)?;
            if kind.is_symlink() {
                return Err(error(
                    ErrorKind::Source,
                    "Symbolic links in 4D project inputs are unsupported",
                ));
            }
            if kind.is_dir() {
                if host_sources || !matches!(name.to_str(), Some("Data" | "Resources" | "Trash")) {
                    self.directory(&child, host_sources, depth + 1)?;
                }
                continue;
            }
            let extension = child
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            let source = matches!(extension.as_str(), "4dm" | "4qs");
            if kind.is_file()
                && (source
                    || matches!(
                        extension.as_str(),
                        "4dproject" | "4dcatalog" | "4dform" | "4dsettings" | "json" | "xml"
                    ))
            {
                self.input(&child, host_sources && source)?;
            }
        }
        Ok(())
    }

    fn input(&mut self, path: &Path, source: bool) -> Result<()> {
        if self.basis.inputs.len() >= MAX_INPUTS
            || (source && self.basis.sources.len() >= MAX_PROJECT_SOURCES)
        {
            return Err(error(
                ErrorKind::Limit,
                "4D project: 2000 methods and queries / 4000 inputs",
            ));
        }
        if !path.starts_with(self.root) {
            return Err(error(ErrorKind::Source, "4D input outside workspace"));
        }
        let file = fastra_io::Snapshot::read_bounded(
            path,
            MAX_SOURCE.min(MAX_PROJECT_BYTES - self.bytes),
            self.cancel,
        )
        .map_err(|e| {
            if matches!(e, fastra_io::Error::Limit) {
                error(
                    ErrorKind::Limit,
                    "4D project input: 1 MiB per file / 64 MiB total",
                )
            } else {
                io_error(e)
            }
        })?;
        if file.path() != path {
            return Err(error(ErrorKind::Stale, "4D project input path changed"));
        }
        let digest = file.binding_digest().map_err(io_error)?;
        self.basis.inputs.insert(path.to_path_buf(), digest);
        self.bytes += file.bytes().len();
        if source {
            self.basis.sources.insert(path.to_path_buf());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Report {
    pub uri: String,
    pub diagnostics: Vec<Diagnostic>,
}

fn relative_uri(uri: &str) -> Result<String> {
    let invalid = || {
        error(
            ErrorKind::NoDiagnostics,
            "Workspace report must identify a local project method",
        )
    };
    let relative = uri.strip_prefix("file:///workspace/").ok_or_else(invalid)?;
    let mut decoded = Vec::new();
    let mut bytes = relative.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = bytes
                .next()
                .and_then(|b| (b as char).to_digit(16))
                .ok_or_else(invalid)?;
            let low = bytes
                .next()
                .and_then(|b| (b as char).to_digit(16))
                .ok_or_else(invalid)?;
            decoded.push(((high << 4) | low) as u8);
        } else {
            decoded.push(byte);
        }
    }
    String::from_utf8(decoded).map_err(|_| invalid())
}
