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
            #[cfg(windows)]
            let _held = crate::secure_path::open_chain(&dir, true).ok()?;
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
        let root = fastra_io::normalize_local_path(root.to_path_buf());
        let mut basis = Self {
            inputs: BTreeMap::new(),
            sources: BTreeSet::new(),
        };
        let mut bytes = 0;
        visit_inputs(
            &root,
            cancel,
            #[cfg(windows)]
            None,
            |path, source| {
                #[cfg(windows)]
                let _held = crate::secure_path::open_chain(path, false).map_err(io_error)?;
                let file = fastra_io::Snapshot::read_bounded(
                    path,
                    MAX_SOURCE.min(MAX_PROJECT_BYTES - bytes),
                    cancel,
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
                basis
                    .inputs
                    .insert(path.to_path_buf(), file.binding_digest().map_err(io_error)?);
                bytes += file.bytes().len();
                if source {
                    basis.sources.insert(path.to_path_buf());
                }
                Ok(())
            },
        )?;
        if basis.sources.is_empty() {
            return Err(error(
                ErrorKind::NoDiagnostics,
                "No saved 4D methods in project Sources",
            ));
        }
        Ok(basis)
    }

    pub(super) fn bind(
        self,
        root: &Path,
        reports: Vec<Report>,
        workspace_uri: &str,
    ) -> Result<ProjectDiagnostics> {
        let root = fastra_io::normalize_local_path(root.to_path_buf());
        let mut expected = BTreeMap::new();
        for path in &self.sources {
            let relative = path
                .strip_prefix(&root)
                .map_err(io_error)?
                .to_str()
                .ok_or_else(|| error(ErrorKind::Source, "Method path must be UTF-8"))?;
            #[cfg(unix)]
            let relative = relative.to_owned();
            #[cfg(windows)]
            let relative = relative.replace('\\', "/");
            expected.insert(relative, path);
        }
        let mut files = Vec::new();
        let mut findings = 0;
        for report in reports {
            let relative = relative_uri(&report.uri, workspace_uri)?;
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

// Diagnose und private LSP-Kopie müssen dieselben Projekteingaben auswählen.
fn visit_inputs(
    root: &Path,
    cancel: &Cancellation,
    #[cfg(windows)] target: Option<&Path>,
    visit: impl FnMut(&Path, bool) -> Result<()>,
) -> Result<()> {
    check(cancel)?;
    #[cfg(windows)]
    let (_parents, directory) = crate::secure_path::open_chain(root, true).map_err(io_error)?;
    #[cfg(windows)]
    let before = crate::secure_path::fingerprint(&directory).map_err(io_error)?;
    let project = project_file(root)?;
    #[cfg(windows)]
    let (_project_parents, project_dir) =
        crate::secure_path::open_chain(project.parent().unwrap(), true).map_err(io_error)?;
    #[cfg(windows)]
    let project_before = crate::secure_path::fingerprint(&project_dir).map_err(io_error)?;
    let mut walk = Walk {
        root,
        cancel,
        visit,
        entries: 0,
        inputs: BTreeSet::new(),
        sources: 0,
    };
    walk.input(&project, false)?;
    walk.directory(&project.with_file_name("Sources"), true, 0)?;
    let derived = project.with_file_name("DerivedData");
    walk.directory(&derived, false, 0)?;
    let root_derived = root.join("DerivedData");
    if root_derived != derived {
        walk.directory(&root_derived, false, 0)?;
    }
    walk.directory(&root.join("Components"), false, 0)?;
    #[cfg(windows)]
    if let Some(target) = target {
        // Auch eine einzeln geöffnete Methode, die der Scan überspringt, gehört in die Kopie.
        if !walk.inputs.contains(target) {
            let _held = crate::secure_path::open_chain(target, false).map_err(io_error)?;
            let actual = fastra_io::canonicalize_local(target).map_err(io_error)?;
            if !walk.inputs.contains(&actual) {
                walk.input(&actual, true)?;
            }
        }
    }
    #[cfg(windows)]
    if crate::secure_path::fingerprint(&directory).map_err(io_error)? != before
        || crate::secure_path::fingerprint(&project_dir).map_err(io_error)? != project_before
    {
        return Err(error(ErrorKind::Stale, "4D project directory changed"));
    }
    Ok(())
}

struct Walk<'a, F> {
    root: &'a Path,
    cancel: &'a Cancellation,
    visit: F,
    entries: usize,
    inputs: BTreeSet<PathBuf>,
    sources: usize,
}

impl<F: FnMut(&Path, bool) -> Result<()>> Walk<'_, F> {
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
        #[cfg(unix)]
        let valid =
            metadata.file_type().is_dir() && fs::canonicalize(path).map_err(io_error)? == path;
        #[cfg(windows)]
        let valid = metadata.is_dir() && !crate::secure_path::reparse(&metadata);
        if !valid {
            return Err(error(
                ErrorKind::Source,
                "4D project source folder must be a local directory",
            ));
        }
        #[cfg(windows)]
        let (_parents, directory) = crate::secure_path::open_chain(path, true).map_err(io_error)?;
        #[cfg(windows)]
        let before = crate::secure_path::fingerprint(&directory).map_err(io_error)?;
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
            #[cfg(unix)]
            let special = kind.is_symlink();
            #[cfg(windows)]
            let special = crate::secure_path::reparse(&item.metadata().map_err(io_error)?);
            if special {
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
        #[cfg(windows)]
        if crate::secure_path::fingerprint(&directory).map_err(io_error)? != before {
            return Err(error(
                ErrorKind::Stale,
                "4D project input directory changed",
            ));
        }
        Ok(())
    }

    fn input(&mut self, path: &Path, source: bool) -> Result<()> {
        if self.inputs.len() >= MAX_INPUTS || (source && self.sources >= MAX_PROJECT_SOURCES) {
            return Err(error(
                ErrorKind::Limit,
                "4D project: 2000 methods and queries / 4000 inputs",
            ));
        }
        if !path.starts_with(self.root) {
            return Err(error(ErrorKind::Source, "4D input outside workspace"));
        }
        (self.visit)(path, source)?;
        self.inputs.insert(path.to_path_buf());
        self.sources += usize::from(source);
        Ok(())
    }
}

#[cfg(windows)]
pub(super) fn copy_lsp_project(
    root: &Path,
    relative_target: &str,
    workspace: &Path,
    cancel: &Cancellation,
) -> Result<()> {
    use crate::macro_run::{private_project::lsp_input_copier, Cause, Failure};

    validate_relative(relative_target)?;
    check(cancel)?;
    let root = fastra_io::normalize_local_path(root.to_path_buf());
    let target = root.join(relative_target);
    fs::create_dir(workspace).map_err(io_error)?;
    let mut copy = lsp_input_copier(workspace, cancel);
    visit_inputs(&root, cancel, Some(&target), |path, _| {
        let relative = path.strip_prefix(&root).map_err(io_error)?;
        match copy(path, relative) {
            Ok(()) => Ok(()),
            Err(Failure::Internal(Cause::CopyBudget)) => Err(error(
                ErrorKind::Limit,
                format!(
                    "{}: {}",
                    relative.display(),
                    Failure::Internal(Cause::CopyBudget)
                ),
            )),
            Err(failure) => {
                check(cancel)?;
                Err(io_error(failure))
            }
        }
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Report {
    pub uri: String,
    pub diagnostics: Vec<Diagnostic>,
}

fn relative_uri(uri: &str, workspace_uri: &str) -> Result<String> {
    let invalid = || {
        error(
            ErrorKind::NoDiagnostics,
            "Workspace report must identify a local project method",
        )
    };
    #[cfg(unix)]
    {
        let relative = uri
            .strip_prefix(workspace_uri)
            .and_then(|tail| tail.strip_prefix('/'))
            .ok_or_else(invalid)?;
        percent_decode(relative).ok_or_else(invalid)
    }
    #[cfg(windows)]
    {
        let decode = |uri: &str| {
            let path = uri.strip_prefix("file:///")?;
            if path.contains(['?', '#', '\\']) {
                return None;
            }
            let path = percent_decode(path)?;
            if path.contains(['\0', '\\']) {
                return None;
            }
            Some(path)
        };
        let path = decode(uri).ok_or_else(invalid)?;
        let workspace = decode(workspace_uri).ok_or_else(invalid)?;
        let prefix = path.get(..workspace.len()).ok_or_else(invalid)?;
        if !prefix.eq_ignore_ascii_case(&workspace) {
            return Err(invalid());
        }
        let relative = path[workspace.len()..]
            .strip_prefix('/')
            .ok_or_else(invalid)?;
        validate_relative(relative)?;
        Ok(relative.to_owned())
    }
}

fn percent_decode(relative: &str) -> Option<String> {
    let mut decoded = Vec::new();
    let mut bytes = relative.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = bytes.next().and_then(|b| (b as char).to_digit(16))?;
            let low = bytes.next().and_then(|b| (b as char).to_digit(16))?;
            decoded.push(((high << 4) | low) as u8);
        } else {
            decoded.push(byte);
        }
    }
    String::from_utf8(decoded).ok()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_basis_binds_verbatim_roots_to_local_snapshot_paths() {
        let temp = tempfile::tempdir_in(".").unwrap();
        let raw = fs::canonicalize(temp.path()).unwrap();
        let relative = "Project/Sources/Methods/Probe.4dm";
        fs::create_dir_all(raw.join("Project/Sources/Methods")).unwrap();
        fs::write(raw.join("Project/Test.4DProject"), "{}").unwrap();
        fs::write(raw.join(relative), "// method").unwrap();
        let cancel = Cancellation::default();
        let basis = Basis::read(&raw, &cancel).unwrap();
        let snapshot = fastra_io::Snapshot::read(&raw.join(relative), &cancel).unwrap();
        assert!(basis.sources.contains(&snapshot.path()));
        let reports = vec![Report {
            uri: format!("file:///C:/workspace/{relative}"),
            diagnostics: vec![],
        }];
        let bound = basis.bind(&raw, reports, "file:///C:/workspace").unwrap();
        assert_eq!(bound.checked_files, 1);
    }

    #[test]
    fn lsp_copy_skips_database_files_and_names_over_budget_inputs() {
        let temp = tempfile::tempdir_in(".").unwrap();
        let parent = fastra_io::canonicalize_local(temp.path()).unwrap();
        let root = parent.join("original");
        let target = "Project/Sources/Methods/Probe.4dm";
        for folder in [
            "Project/Sources/Methods",
            "Project/DerivedData",
            "DerivedData",
            "Data",
            "Logs",
        ] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        for file in ["Data/Test.4DD", "Big.4DD", "Logs/Trace.journal"] {
            fs::File::create(root.join(file))
                .unwrap()
                .set_len(33 * 1024 * 1024)
                .unwrap();
        }
        for file in [
            "Project/Test.4DProject",
            "Project/DerivedData/info.json",
            "DerivedData/info.json",
            target,
        ] {
            fs::write(root.join(file), "project").unwrap();
        }
        let cancel = Cancellation::default();
        let workspace = parent.join("workspace");
        copy_lsp_project(&root, target, &workspace, &cancel).unwrap();
        for file in [
            "Project/Test.4DProject",
            "Project/DerivedData/info.json",
            "DerivedData/info.json",
            target,
        ] {
            assert_eq!(fs::read(workspace.join(file)).unwrap(), b"project");
        }
        for path in ["Data", "Big.4DD", "Logs"] {
            assert!(!workspace.join(path).exists());
        }

        let hidden = "Project/Sources/Methods/.Open.4dm";
        fs::write(root.join(hidden), "open method").unwrap();
        let workspace = parent.join("hidden-workspace");
        copy_lsp_project(&root, hidden, &workspace, &cancel).unwrap();
        assert_eq!(fs::read(workspace.join(hidden)).unwrap(), b"open method");

        fs::File::options()
            .write(true)
            .open(root.join(target))
            .unwrap()
            .set_len(33 * 1024 * 1024)
            .unwrap();
        let failure =
            copy_lsp_project(&root, target, &parent.join("over-budget"), &cancel).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::Limit);
        assert!(failure.detail.replace('\\', "/").contains(target));
    }

    #[test]
    fn windows_report_uri_binds_only_under_the_workspace() {
        let root = "file:///C:/Work%20Tree";
        let uri = "file:///c%3A/Work%20Tree/Project/Sources/M%C3%A9thode.4dm";
        assert_eq!(
            relative_uri(uri, root).unwrap(),
            "Project/Sources/Méthode.4dm"
        );
        assert!(relative_uri("file:///C:/Work%20TreeElse/Project/Sources/A.4dm", root).is_err());
        assert!(relative_uri("file:///C:/Work%20Tree/%2E%2E/Project/Sources/A.4dm", root).is_err());
    }
}
