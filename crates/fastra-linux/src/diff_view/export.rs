use super::*;
use fastra_io::save_target::Target;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

fn protect_sources(
    sources: &[PathBuf],
    identities: &[fastra_io::FileIdentity],
    destination: &Path,
    lang: Language,
) -> Result<(), String> {
    protect_inputs(
        sources,
        identities,
        destination,
        lang.text(
            "Der Bericht darf keine Vergleichsquelle überschreiben. Wähle eine andere Datei.",
            "The report must not overwrite a comparison source. Choose another file.",
        ),
    )
}

fn protect_inputs(
    sources: &[PathBuf],
    identities: &[fastra_io::FileIdentity],
    destination: &Path,
    message: &str,
) -> Result<(), String> {
    let resolve = |path: &Path| -> std::io::Result<PathBuf> {
        match std::fs::canonicalize(path) {
            Ok(path) => Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let parent = path.parent().ok_or(error)?;
                Ok(std::fs::canonicalize(parent)?
                    .join(path.file_name().ok_or(std::io::ErrorKind::InvalidInput)?))
            }
            Err(error) => Err(error),
        }
    };
    let target = resolve(destination).map_err(|e| e.to_string())?;
    let identity = |path: &Path| -> Result<Option<fastra_io::FileIdentity>, String> {
        #[cfg(unix)]
        match std::fs::metadata(path) {
            Ok(m) => Ok(Some(fastra_io::FileIdentity {
                device: m.dev(),
                inode: m.ino(),
            })),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
        }
        #[cfg(windows)]
        match crate::windows_native::files::open(path, false)
            .and_then(|file| crate::windows_native::files::stamp(&file))
        {
            Ok(stamp) => Ok(Some(fastra_io::FileIdentity {
                device: stamp.0,
                inode: stamp.1,
            })),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    };
    let rejected = || message.to_owned();
    let target_id = identity(&target)?;
    // Gespeicherte Identitäten bleiben auch nach Umbenennen oder Entfernen des Quellordners gültig.
    if target_id.is_some_and(|id| identities.contains(&id)) {
        return Err(rejected());
    }
    for source in sources {
        let resolved = match resolve(source) {
            Ok(path) => Some(path),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.to_string()),
        };
        let current_id = identity(source)?;
        if source == destination
            || resolved.as_ref() == Some(&target)
            || target_id.is_some_and(|id| current_id == Some(id))
        {
            return Err(rejected());
        }
    }
    Ok(())
}
pub(super) fn report(
    comparison: &fastra_diff::Comparison,
    names: &[String; 2],
    paths: &[Option<PathBuf>; 2],
    file_sources: [bool; 2],
    annotations: Option<&annotations::Annotations>,
    lang: Language,
    cancel: &fastra_diff::Cancellation,
) -> Result<String, String> {
    let limit = fastra_diff::Limits::default()
        .max_report_bytes
        .min(Target::MAX_BYTES);
    let mut output = String::new();
    let mut append = |text: &str| -> Result<(), String> {
        cancel.check().map_err(|error| diff_error(lang, error))?;
        if output.len().saturating_add(text.len()) > limit {
            return Err(lang
                .text(
                    "Der vollständige Bericht überschreitet die Exportgrenze von 32 MiB. Nichts exportiert.",
                    "The complete report exceeds the 32 MiB export limit. Nothing exported.",
                )
                .into());
        }
        output.push_str(text);
        Ok(())
    };
    append(lang.text("Fastra — Differenzen-Liste\nBericht aus der fertigen Vergleichsbasis; gefaltete Zeilen ändern die Liste nicht.\n\n", "Fastra — Difference list\nReport from the completed comparison; folded lines do not change the list.\n\n"))?;
    for (side, name) in names.iter().enumerate() {
        append(&format!(
            "{}: {:?} — {}\n",
            if side == 0 {
                lang.text("Links", "Left")
            } else {
                lang.text("Rechts", "Right")
            },
            name,
            if file_sources[side] {
                lang.text("Datei", "File")
            } else {
                lang.text("Editorinhalt", "Editor content")
            }
        ))?;
        if let Some(path) = &paths[side] {
            append(&format!("{path:?}\n"))?;
        }
    }
    let options = view::options_summary(comparison.options(), lang);
    if !options.is_empty() {
        append(&format!("{options}\n"))?;
    }
    let yes = |value| {
        if value {
            lang.text("ja", "yes")
        } else {
            lang.text("nein", "no")
        }
    };
    let blocks = annotations.map_or_else(
        || {
            comparison
                .blocks()
                .iter()
                .map(|block| block.rows.clone())
                .collect()
        },
        |annotations| annotations.blocks.clone(),
    );
    append(&format!(
        "{}: {}\n{}: {}\n{}: {}\n",
        lang.text("Unterschiede", "Differences"),
        blocks.len(),
        lang.text(
            "Vergleichstexte exakt gleich",
            "Comparison texts exactly equal"
        ),
        yes(comparison.byte_identical()),
        lang.text("Abweichende Zeilenenden", "Different line endings"),
        yes(comparison.rows().iter().any(|row| row.terminators_differ))
    ))?;
    if !comparison.byte_identical() && blocks.is_empty() {
        append(lang.text("Die ursprünglichen Texte unterscheiden sich; unter den aktiven Vergleichsregeln gibt es keine Unterschiedsblöcke.\n", "The original texts differ; the active comparison rules produce no difference blocks.\n"))?;
    }
    for (index, block) in blocks.into_iter().enumerate() {
        append(&format!(
            "\n{} {}: {}\n",
            lang.text("Unterschied", "Difference"),
            index + 1,
            result::block_label_for_rows(&comparison.rows()[block.clone()], lang)
        ))?;
        for index in block {
            let row = &comparison.rows()[index];
            for (side, (marker, number)) in [("-", row.left_line), ("+", row.right_line)]
                .into_iter()
                .enumerate()
            {
                if let Some(number) = number {
                    let text = annotations
                        .map_or_else(
                            || comparison.content(side == 0, number),
                            |annotations| annotations.rows[index][side].as_deref(),
                        )
                        .unwrap();
                    append(&format!("{marker} {number} | {text}\n"))?;
                }
            }
        }
    }
    append(lang.text("\n- bezeichnet die linke/vorherige Zeile; + die rechte/neue Zeile. Zeilennummern beginnen bei 1.\n", "\n- denotes the left/before line; + the right/after line. Line numbers begin at 1.\n"))?;
    Ok(output)
}
pub(super) fn open(state: &Rc<State>) {
    if state.busy.get() || !state.active() {
        return;
    }
    let Some(model) = state.model.borrow().clone() else {
        return;
    };
    let names = state
        .view
        .names
        .each_ref()
        .map(|label| label.text().to_string());
    let owner = Rc::downgrade(state);
    let lang = state.lang;
    let mut sources = state
        .choices
        .borrow()
        .iter()
        .flatten()
        .filter_map(|choice| choice.path())
        .collect::<Vec<_>>();
    sources.extend(model.paths.iter().flatten().cloned());
    sources.sort();
    sources.dedup();
    let mut identities = model
        .inputs
        .iter()
        .filter_map(|input| input.file.as_ref())
        .map(|file| fastra_io::FileIdentity {
            device: file.identity().device(),
            inode: file.identity().inode(),
        })
        .collect::<Vec<_>>();
    for origin in state.origins.borrow().iter().flatten() {
        identities.extend(origin.protected_identities());
    }
    support::background(
        move || {
            report(
                &model.comparison,
                &names,
                &model.paths,
                model.inputs.each_ref().map(|input| input.file.is_some()),
                None,
                lang,
                &fastra_diff::Cancellation::default(),
            )
        },
        move |result| {
            let Some(state) = owner.upgrade().filter(|state| state.active()) else {
                return;
            };
            let report = match result {
                Ok(report) => report,
                Err(error) => {
                    state.error(&error);
                    return;
                }
            };
            let Some(ui) = state.live() else { return };
            let target = Rc::downgrade(&ui);
            prompt(
                &ui.window,
                report.into(),
                sources,
                identities,
                lang,
                move |message| {
                    if let Some(ui) = target.upgrade() {
                        ui.status.set_text(&message);
                    }
                },
            );
        },
    );
}
pub(super) fn prompt(
    window: &impl IsA<gtk::Window>,
    report: Arc<str>,
    sources: Vec<PathBuf>,
    identities: Vec<fastra_io::FileIdentity>,
    lang: Language,
    done: impl FnOnce(String) + 'static,
) {
    prompt_document(
        window,
        report,
        sources,
        identities,
        lang,
        DocumentExport {
            title: lang.text("Vergleich exportieren", "Export comparison"),
            file_name: "Fastra-Diff.txt".into(),
            initial_folder: None,
            success: lang.text("Vergleich exportiert.", "Comparison exported."),
            protection_error: None,
        },
        done,
    );
}

pub(crate) struct DocumentExport {
    pub title: &'static str,
    pub file_name: String,
    pub initial_folder: Option<PathBuf>,
    pub success: &'static str,
    pub protection_error: Option<&'static str>,
}

fn publish_report(
    target: Target,
    report: &str,
    cancel: &fastra_core::Cancellation,
) -> Result<(), fastra_io::Error> {
    target
        .publish_checked(report.as_bytes(), cancel)
        .map(drop)
        .map_err(|failure| failure.error)
}

fn export_error(lang: Language, error: fastra_io::Error) -> String {
    match error {
        fastra_io::Error::Limit => lang
            .text(
                "Der Export und die gewählte Zieldatei dürfen jeweils höchstens 32 MiB groß sein.",
                "The export and the selected destination must each be at most 32 MiB.",
            )
            .into(),
        fastra_io::Error::Stale => lang
            .text(
                "Das gewählte Ziel hat sich geändert. Bitte wähle es erneut.",
                "The selected destination changed. Select it again.",
            )
            .into(),
        error => crate::io_error_text(lang, &error),
    }
}

pub(crate) fn prompt_document(
    window: &impl IsA<gtk::Window>,
    report: Arc<str>,
    sources: Vec<PathBuf>,
    identities: Vec<fastra_io::FileIdentity>,
    lang: Language,
    presentation: DocumentExport,
    done: impl FnOnce(String) + 'static,
) {
    let target = window.as_ref().downgrade();
    let chooser = gtk::FileDialog::builder()
        .title(presentation.title)
        .initial_name(&presentation.file_name)
        .build();
    if let Some(directory) = presentation.initial_folder {
        chooser.set_initial_folder(Some(&gio::File::for_path(directory)));
    }
    chooser.save(Some(window), None::<&gio::Cancellable>, move |result| {
        let Ok(file) = result else { return };
        let Some(window) = target.upgrade().filter(|window| window.is_visible()) else {
            return;
        };
        let Some(path) = file.path() else {
            done(
                lang.text(
                    "Für den Export eine lokale Datei wählen.",
                    "Choose a local file for export.",
                )
                .into(),
            );
            return;
        };
        let hold = window.application().map(|app| app.hold());
        let protect = move |destination: &Path| match presentation.protection_error {
            Some(message) => protect_inputs(&sources, &identities, destination, message),
            None => protect_sources(&sources, &identities, destination, lang),
        };
        support::background(
            move || {
                let cancel = fastra_core::Cancellation::default();
                let target = Target::capture(&path, &cancel);
                protect(&path)?;
                let target = target.map_err(|error| export_error(lang, error))?;
                publish_report(target, &report, &cancel).map_err(|error| export_error(lang, error))
            },
            move |result| {
                done(match result {
                    Ok(()) => presentation.success.into(),
                    Err(error) => format!(
                        "{} {error}",
                        lang.text("Export nicht möglich:", "Cannot export:")
                    ),
                });
                drop(hold);
            },
        );
    });
}

#[cfg(test)]
mod publish_tests {
    use super::*;
    use std::fs;

    #[test]
    fn report_preserves_a_competing_file_at_a_vacant_target() {
        let directory = tempfile::tempdir_in(".").unwrap();
        let path = fs::canonicalize(directory.path())
            .unwrap()
            .join("report.txt");
        let cancel = fastra_core::Cancellation::default();
        let target = Target::capture(&path, &cancel).unwrap();
        fs::write(&path, b"competing").unwrap();
        assert!(matches!(
            publish_report(target, "new", &cancel),
            Err(fastra_io::Error::Stale)
        ));
        assert_eq!(fs::read(path).unwrap(), b"competing");
    }

    #[test]
    fn report_preserves_modified_and_replaced_targets() {
        let directory = tempfile::tempdir_in(".").unwrap();
        let root = fs::canonicalize(directory.path()).unwrap();
        let path = root.join("report.txt");
        let cancel = fastra_core::Cancellation::default();
        for replace in [false, true] {
            fs::write(&path, b"old").unwrap();
            let target = Target::capture(&path, &cancel).unwrap();
            if replace {
                fs::rename(&path, root.join("previous.txt")).unwrap();
            }
            fs::write(&path, b"changed").unwrap();
            assert!(matches!(
                publish_report(target, "new", &cancel),
                Err(fastra_io::Error::Stale)
            ));
            assert_eq!(fs::read(&path).unwrap(), b"changed");
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn report_cannot_replace_a_source_renamed_after_comparison() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.txt");
        let renamed = root.path().join("renamed.txt");
        std::fs::write(&source, "original").unwrap();
        let metadata = std::fs::metadata(&source).unwrap();
        let identity = fastra_io::FileIdentity {
            device: metadata.dev(),
            inode: metadata.ino(),
        };
        std::fs::rename(&source, &renamed).unwrap();
        assert!(protect_sources(&[source], &[identity], &renamed, Language(false)).is_err());
        assert_eq!(std::fs::read_to_string(renamed).unwrap(), "original");
    }
    #[test]
    fn missing_source_directory_allows_an_unrelated_report_but_not_the_moved_source() {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("old");
        std::fs::create_dir(&directory).unwrap();
        let source = directory.join("source.txt");
        std::fs::write(&source, "original").unwrap();
        let metadata = std::fs::metadata(&source).unwrap();
        let identity = fastra_io::FileIdentity {
            device: metadata.dev(),
            inode: metadata.ino(),
        };
        let moved = root.path().join("moved");
        std::fs::rename(&directory, &moved).unwrap();
        let alias = root.path().join("alias.txt");
        std::fs::hard_link(moved.join("source.txt"), &alias).unwrap();
        assert!(protect_sources(
            std::slice::from_ref(&source),
            &[identity],
            &alias,
            Language(true)
        )
        .is_err());
        assert!(protect_sources(
            &[source],
            &[identity],
            &root.path().join("report.txt"),
            Language(true)
        )
        .is_ok());
    }
    #[cfg(unix)]
    #[test]
    fn report_cannot_replace_a_source_through_a_name_symlink_or_hardlink() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.txt");
        std::fs::write(&source, "original").unwrap();
        let link = root.path().join("link.txt");
        std::os::unix::fs::symlink(&source, &link).unwrap();
        let hard = root.path().join("hard.txt");
        std::fs::hard_link(&source, &hard).unwrap();
        for target in [&source, &link, &hard] {
            assert!(
                protect_sources(std::slice::from_ref(&source), &[], target, Language(true))
                    .is_err()
            );
        }
        assert!(protect_sources(
            std::slice::from_ref(&source),
            &[],
            &root.path().join("report.txt"),
            Language(false)
        )
        .is_ok());
        assert_eq!(std::fs::read_to_string(source).unwrap(), "original");
    }
}
