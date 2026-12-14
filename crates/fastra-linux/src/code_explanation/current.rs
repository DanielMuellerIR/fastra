use super::*;
use crate::{diff_view, project_view};
use fastra_core::{encoding, Cancellation};
use fastra_io::{local_control::hash, Snapshot};
use std::{path::Path, rc::Weak, sync::mpsc};

/// Ausschließlich das Projekt, aus dessen Dateimenü die Erklärung geöffnet wurde.
#[derive(Clone)]
pub(crate) struct Origin {
    editor: Weak<Ui>,
    project: project_view::Binding,
}

impl Origin {
    pub(crate) fn from_project(editor: &Rc<Ui>) -> Option<Self> {
        Some(Self {
            editor: Rc::downgrade(editor),
            project: project_view::current_binding(editor)?,
        })
    }

    fn editor(&self) -> Option<Rc<Ui>> {
        self.editor.upgrade().filter(|editor| {
            self.project.is_current() && !editor.close_committed.get()
        })
    }
}

enum CurrentFile {
    Text {
        snapshot: Snapshot,
        decoded: Arc<encoding::Decoded>,
        range: (i32, i32),
    },
    Changed {
        data: Box<diff_view::ReadOnlyData>,
        names: [String; 2],
    },
}

fn changed_project(lang: Language) -> &'static str {
    lang.text(
        "Das Projekt wurde gewechselt. Öffne die Erklärung im aktuellen Projekt erneut.",
        "The project changed. Reopen the explanation in the current project.",
    )
}

fn load_current(
    path: &Path,
    root: &Path,
    source: &fastra_io::code_explanation::Source,
    range: (usize, usize),
    lang: Language,
    cancel: &Cancellation,
    diff_cancel: &fastra_diff::Cancellation,
) -> Result<CurrentFile, String> {
    let path = std::fs::canonicalize(path).map_err(|error| error.to_string())?;
    if path == root || !path.starts_with(root) {
        return Err(lang.text(
            "Wähle eine Datei aus dem Projekt, in dem du die Erklärung geöffnet hast.",
            "Choose a file inside the project where you opened the explanation.",
        ).into());
    }
    let unavailable = lang.text(
        "Die Projektdatei muss eine lesbare Textdatei mit höchstens 256 KiB sein.",
        "Choose a readable project text file no larger than 256 KiB.",
    );
    let snapshot = Snapshot::read_bounded(&path, fastra_core::local_control::MAX_SNAPSHOT, cancel)
        .map_err(|_| unavailable.to_owned())?;
    let decoded = encoding::decode(snapshot.bytes(), None).map_err(|_| unavailable.to_owned())?;
    if hash(snapshot.bytes()) == source.sha256 {
        if decoded.text() != source.text.as_ref() {
            return Err(unavailable.into());
        }
        return Ok(CurrentFile::Text {
            snapshot,
            decoded: Arc::new(decoded),
            range: (offset(&source.text, range.0), offset(&source.text, range.1)),
        });
    }
    let file_name = project_view::display(Path::new(path.file_name().unwrap_or_default()));
    let names = [
        lang.text("Erklärter Snapshot", "Explained snapshot").into(),
        format!("{} {file_name}", lang.text("Gespeichert:", "Saved:")),
    ];
    let compare = fastra_diff::Comparison::compare(
        fastra_diff::TextSnapshot {
            document_id: "explanation".into(),
            revision: 0,
            text: source.text.to_string(),
        },
        fastra_diff::TextSnapshot {
            document_id: "saved-project-file".into(),
            revision: 0,
            text: decoded.text().to_owned(),
        },
        0,
        Default::default(),
        fastra_diff::Limits::default(),
        diff_cancel,
    ).map_err(|error| diff_view::diff_error(lang, error))?;
    let data = diff_view::ReadOnlyData::prepare(
        &compare,
        [None, Some(path)],
        vec![snapshot.file_identity()],
        &names,
        lang,
        diff_cancel,
    )?;
    Ok(CurrentFile::Changed {
        data: Box::new(data),
        names,
    })
}

impl Player {
    pub(super) fn choose_current_file(self: &Rc<Self>) {
        let Some(origin) = self.origin.as_ref() else { return };
        if origin.editor().is_none() {
            self.file_notice(changed_project(self.lang));
            return;
        }
        let step = &self.package.manifest.steps[self.index.get()];
        let Some(source) = self.package.manifest.sources.get(self.selected_source.get()) else { return };
        if source.id != step.source_id {
            return;
        }
        self.pause();
        let generation = self.generation.get();
        let source_id = source.id.clone();
        let range = (step.location, step.location + step.length);
        let dialog = gtk::FileDialog::builder()
            .title(self.lang.text(
                "Wähle die aktuelle Projektdatei zu dieser Erklärung.",
                "Choose the current project file for this explanation.",
            ))
            .initial_folder(&gio::File::for_path(&origin.project.root.path))
            .build();
        let weak = Rc::downgrade(self);
        dialog.open(Some(&self.window), None::<&gio::Cancellable>, move |result| {
            if let (Some(player), Some(path)) = (
                weak.upgrade().filter(|player| player.file_choice_current(generation)),
                result.ok().and_then(|file| file.path()),
            ) {
                player.check_current_file(path, source_id, range, generation);
            }
        });
    }

    fn file_choice_current(&self, generation: u64) -> bool {
        self.window.is_visible() && self.generation.get() == generation
    }

    fn file_notice(&self, message: &str) {
        gtk::AlertDialog::builder().message(message).build().show(Some(&self.window));
    }

    fn check_current_file(
        self: &Rc<Self>,
        path: PathBuf,
        source_id: fastra_core::local_control::UUID,
        range: (usize, usize),
        generation: u64,
    ) {
        let origin = self.origin.as_ref().unwrap();
        let cancel = Cancellation::default();
        let diff_cancel = fastra_diff::Cancellation::default();
        let Ok(binding) = origin.project.work(&cancel) else {
            self.file_notice(changed_project(self.lang));
            return;
        };
        let root = origin.project.root.path.clone();
        let lang = self.lang;
        let package = self.package.clone();
        let (sender, receiver) = mpsc::channel();
        let worker_cancel = cancel.clone();
        let worker_diff_cancel = diff_cancel.clone();
        std::thread::spawn(move || {
            let result = binding.validate().and_then(|()| {
                let result = load_current(
                    &path, &root, &package.sources[&source_id], range, lang,
                    &worker_cancel, &worker_diff_cancel,
                )?;
                binding.validate()?;
                Ok(result)
            });
            let _ = sender.send(result);
        });
        let weak = Rc::downgrade(self);
        glib::timeout_add_local(Duration::from_millis(20), move || {
            let Some(player) = weak.upgrade().filter(|player| player.file_choice_current(generation)) else {
                cancel.cancel();
                diff_cancel.cancel();
                return glib::ControlFlow::Break;
            };
            let Some(editor) = player.origin.as_ref().and_then(Origin::editor) else {
                cancel.cancel();
                diff_cancel.cancel();
                player.file_notice(changed_project(lang));
                return glib::ControlFlow::Break;
            };
            match receiver.try_recv() {
                Ok(Ok(CurrentFile::Text { snapshot, decoded, range })) => {
                    if !project_view::jump_to_snapshot(&editor, snapshot, decoded, range) {
                        player.file_notice(lang.text(
                            "Der Editor zeigt einen anderen Dateistand. Der Sprung wurde verworfen.",
                            "The editor shows a different file version. No jump was made.",
                        ));
                    }
                }
                Ok(Ok(CurrentFile::Changed { data, names })) => {
                    let window = support::window(
                        &editor,
                        lang.text("Erklärter Snapshot und gespeicherte Datei", "Explained snapshot and saved file"),
                        false,
                    );
                    window.set_default_size(1100, 800);
                    let view = diff_view::ReadOnly::new(&window, &names, lang);
                    window.set_child(Some(&view.root));
                    view.install(*data);
                    window.connect_close_request(move |_| {
                        view.close();
                        glib::Propagation::Proceed
                    });
                    window.present();
                }
                Ok(Err(message)) => player.file_notice(&message),
                Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                Err(mpsc::TryRecvError::Disconnected) => player.file_notice(lang.text(
                    "Die Projektdatei konnte nicht geprüft werden.",
                    "The project file could not be checked.",
                )),
            }
            glib::ControlFlow::Break
        });
    }
}
