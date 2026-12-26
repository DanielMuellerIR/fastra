use super::{
    diff_view, project_changed, project_view, support, Cancellation, GitSelection, Language,
    Snapshot, Source, Ui,
};
use fastra_core::external_git_hunk::{
    proposed_index, Failure, Hunk, Version, MAX_BYTES, MAX_LINES,
};
use fastra_git::{
    Error, ExternalIndexEdit, ExternalIndexUndo, Git, IndexPreview, Policy, RepoPath, Repository,
};
use gtk::{glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

#[derive(Clone)]
pub(super) struct Target {
    pub before: Source,
    pub after: Source,
}

enum State {
    Preparing,
    Ready(Arc<(Repository, IndexPreview)>),
    Invalid(String),
    Applied(Arc<(Repository, ExternalIndexUndo)>),
    Finished,
}

type Update = (State, Vec<diff_view::ReadOnlyData>);

struct StageWindow {
    project: project_view::Binding,
    lang: Language,
    block_count: usize,
    status: gtk::Label,
    panes: Vec<Rc<diff_view::ReadOnly>>,
    notebook: gtk::Notebook,
    selection: Rc<GitSelection>,
    visited: Cell<u8>,
    incomplete_review: gtk::Label,
    approved: gtk::CheckButton,
    apply: gtk::Button,
    undo: gtk::Button,
    state: RefCell<State>,
    running: RefCell<Option<Cancellation>>,
    window: glib::WeakRef<gtk::Window>,
}

fn project_relative_path(path: &Path, root: &Path) -> Option<PathBuf> {
    fastra_io::normalize_local_path(path.to_owned())
        .strip_prefix(root)
        .ok()
        .map(Path::to_path_buf)
}

fn unsupported_text(lang: Language) -> &'static str {
    lang.text(
        "Die Git-Freigabe benötigt UTF-8 mit LF, höchstens 256 KiB und 8.192 Zeilen je Fassung.",
        "Git approval requires UTF-8 with LF, up to 256 KiB and 8,192 lines per version.",
    )
}

fn block_error(error: Failure, path: &str, lang: Language) -> String {
    match error {
        Failure::UnsupportedText => unsupported_text(lang).into(),
        Failure::AmbiguousContext => lang.text(
            "Die Blockauswahl lässt sich im Index nicht eindeutig und unverändert zuordnen. Die vorhandenen Änderungen bleiben erhalten.",
            "The selected blocks could not be matched unambiguously to unchanged index text. Existing changes were preserved.",
        ).into(),
        Failure::LineLimit { version, actual_lines } => {
            let detail = match version {
                Version::Reviewed => lang.text(
                    "Eine geprüfte Fassung von „{path}“ enthält {actual} logische Zeilen. Unterstützt werden bis zu {maximum} logische Zeilen je Fassung.",
                    "A reviewed version of “{path}” contains {actual} logical lines. Staging supports up to {maximum} logical lines per version.",
                ),
                Version::Index => lang.text(
                    "Die Indexfassung von „{path}“ enthält {actual} logische Zeilen. Unterstützt werden bis zu {maximum} logische Zeilen je Fassung.",
                    "The index version of “{path}” contains {actual} logical lines. Staging supports up to {maximum} logical lines per version.",
                ),
                Version::ProposedIndex => lang.text(
                    "Die vorgesehene Indexfassung von „{path}“ enthält {actual} logische Zeilen. Unterstützt werden bis zu {maximum} logische Zeilen je Fassung.",
                    "The proposed index version of “{path}” contains {actual} logical lines. Staging supports up to {maximum} logical lines per version.",
                ),
            };
            detail.replace("{actual}", &actual_lines.to_string())
                .replace("{maximum}", &MAX_LINES.to_string())
                .replace("{path}", path)
        }
        Failure::InvalidSelection | Failure::NoChange => lang.text(
            "Die ausgewählten Blöcke ergeben keine geprüfte Indexänderung.",
            "The selected blocks do not produce a reviewed index change.",
        ).into(),
    }
}

fn message(error: Error, lang: Language) -> String {
    match error {
        Error::StalePreview | Error::StaleRepository => lang.text(
            "Index, Branch oder Arbeitsdatei hat sich geändert. Prüfe die Auswahl erneut.",
            "The index, branch or working file changed. Review the selection again.").into(),
        Error::ExternalIndexProjection(detail) => detail,
        Error::ExternalIndexBlobTooLarge { path, actual_bytes, maximum_bytes } => {
            let path = project_view::display(&crate::platform::path(path.bytes()));
            lang.text(
                "Die Indexfassung von „{path}“ enthält {actual} Byte. Unterstützt werden bis zu {maximum} Byte je Fassung.",
                "The index version of “{path}” contains {actual} bytes. Staging supports up to {maximum} bytes per version.",
            ).replace("{actual}", &actual_bytes.to_string())
                .replace("{maximum}", &maximum_bytes.to_string())
                .replace("{path}", &path)
        }
        Error::InvalidInput("external index selection cannot replace skip-worktree or assume-unchanged entries") => lang.text(
            "Der Indexeintrag verwendet skip-worktree oder assume-unchanged. Die Bereitstellung ist gesperrt.",
            "The index entry uses skip-worktree or assume-unchanged. Staging is blocked.").into(),
        other => support::error(other, lang),
    }
}

impl StageWindow {
    fn controls(&self) {
        let current = self.project.is_current()
            && self.selection.active.get()
            && self.running.borrow().is_none();
        let state = self.state.borrow();
        let ready = matches!(*state, State::Ready(_));
        let all_opened = self.visited.get().count_ones() as usize == self.panes.len();
        self.incomplete_review.set_visible(ready && !all_opened);
        self.approved.set_visible(ready);
        self.approved.set_sensitive(current && all_opened);
        self.apply.set_visible(ready);
        self.apply
            .set_sensitive(ready && current && all_opened && self.approved.is_active());
        self.undo.set_visible(matches!(*state, State::Applied(_)));
        self.undo.set_sensitive(current);
    }

    fn start(
        self: &Rc<Self>,
        text: &str,
        operation: impl FnOnce(project_view::WorkBinding, Cancellation) -> Result<Update, String>
            + Send
            + 'static,
    ) {
        let cancel = Cancellation::default();
        if !self.selection.active.get() {
            self.status.set_text(self.lang.text(
                "Prüfe die externen Änderungen erneut.",
                "Review the external changes again.",
            ));
            self.controls();
            return;
        }
        let Ok(binding) = self.project.work(&cancel) else {
            self.status.set_text(project_changed(self.lang));
            self.controls();
            return;
        };
        self.status.set_text(text);
        *self.running.borrow_mut() = Some(cancel.clone());
        self.controls();
        let weak = Rc::downgrade(self);
        support::background(
            move || operation(binding, cancel),
            move |result| {
                let Some(this) = weak
                    .upgrade()
                    .filter(|s| s.window.upgrade().is_some_and(|w| w.is_visible()))
                else {
                    return;
                };
                this.running.borrow_mut().take();
                match result {
                    Ok((state, pages)) if !pages.is_empty() => {
                        let pending = Rc::new(RefCell::new(Some((pages.len(), state))));
                        for (pane, data) in this.panes.iter().zip(pages) {
                            let weak = Rc::downgrade(&this);
                            let pending = pending.clone();
                            pane.install_with(data, move || {
                                let mut pending = pending.borrow_mut();
                                if let Some((remaining, _)) = pending.as_mut() {
                                    *remaining -= 1;
                                    if *remaining == 0 {
                                        if let Some((this, (_, state))) =
                                            weak.upgrade().zip(pending.take())
                                        {
                                            this.finish(state);
                                        }
                                    }
                                }
                            });
                        }
                    }
                    Ok((state, _)) => this.finish(state),
                    Err(error) => {
                        this.status.set_text(&error);
                        if matches!(*this.state.borrow(), State::Preparing) {
                            for pane in &this.panes {
                                pane.error(&error);
                            }
                        }
                    }
                }
                this.controls();
            },
        );
    }

    fn finish(&self, state: State) {
        let lang = self.lang;
        if matches!(state, State::Ready(_)) {
            self.visited
                .set(1 << self.notebook.current_page().unwrap_or(0));
        }
        self.status.set_text(match &state {
            State::Invalid(problem) => problem,
            State::Ready(_) => lang.text(
                "Prüfe den vollständigen Diff des vorgesehenen Indexstands.",
                "Review the full diff of the proposed index.",
            ),
            State::Applied(_) if self.block_count == 3 => {
                lang.text("Drei Blöcke bereitgestellt.", "Three blocks staged.")
            }
            State::Applied(_) if self.block_count == 2 => {
                lang.text("Beide Blöcke bereitgestellt.", "Both blocks staged.")
            }
            State::Applied(_) => lang.text(
                "Ausgewählter Block bereitgestellt.",
                "Selected block staged.",
            ),
            State::Finished => lang.text(
                "Vorheriger Index wiederhergestellt.",
                "Previous index restored.",
            ),
            State::Preparing => unreachable!(),
        });
        *self.state.borrow_mut() = state;
        self.controls();
    }

    fn apply(self: &Rc<Self>) {
        if !self.approved.is_active()
            || self.running.borrow().is_some()
            || self.visited.get().count_ones() as usize != self.panes.len()
        {
            return;
        }
        let data = match &*self.state.borrow() {
            State::Ready(data) => Arc::clone(data),
            _ => return,
        };
        let lang = self.lang;
        self.start(
            lang.text(
                "Git-Index wird erneut geprüft …",
                "Rechecking the Git index …",
            ),
            move |binding, cancel| {
                binding.validate()?;
                let token = fastra_git::Cancellation::from_shared_flag(cancel.shared_flag());
                let (repository, preview) = data.as_ref();
                let state =
                    match repository.apply_external_index(preview, Policy::default(), &token) {
                        Ok(undo) => State::Applied(Arc::new((repository.clone(), undo))),
                        Err(
                            error @ (Error::StalePreview
                            | Error::StaleRepository
                            | Error::IndexPublished(_)),
                        ) => State::Invalid(message(error, lang)),
                        Err(error) => return Err(message(error, lang)),
                    };
                Ok((state, Vec::new()))
            },
        );
    }

    fn undo(self: &Rc<Self>) {
        if self.running.borrow().is_some() {
            return;
        }
        let data = match &*self.state.borrow() {
            State::Applied(data) => Arc::clone(data),
            _ => return,
        };
        let lang = self.lang;
        self.start(
            lang.text(
                "Vorheriger Index wird geprüft …",
                "Checking the previous index …",
            ),
            move |binding, cancel| {
                binding.validate()?;
                let (repository, undo) = data.as_ref();
                let token = fastra_git::Cancellation::from_shared_flag(cancel.shared_flag());
                let state = match repository.undo_external_index(undo, Policy::default(), &token) {
                    Ok(()) => State::Finished,
                    Err(
                        error @ (Error::StalePreview
                        | Error::StaleRepository
                        | Error::IndexPublished(_)),
                    ) => State::Invalid(message(error, lang)),
                    Err(error) => return Err(message(error, lang)),
                };
                Ok((state, Vec::new()))
            },
        );
    }
}

pub(super) fn open(
    ui: &Rc<Ui>,
    project: &project_view::Binding,
    targets: Vec<(Rc<Target>, Vec<Hunk>)>,
    selection: Rc<GitSelection>,
) {
    let lang = ui.lang;
    if !project.is_current() || targets.is_empty() {
        return;
    }
    let multi = targets.len() > 1;
    let block_count = targets.iter().map(|(_, hunks)| hunks.len()).sum::<usize>();
    let title = if targets.len() == 3 {
        lang.text(
            "Git-Blöcke aus drei Dateien bereitstellen",
            "Stage Git Blocks from Three Files",
        )
    } else if multi {
        lang.text(
            "Git-Blöcke aus zwei Dateien bereitstellen",
            "Stage Git Blocks from Two Files",
        )
    } else if block_count == 3 {
        lang.text("Drei Git-Blöcke bereitstellen", "Stage Three Git Blocks")
    } else if block_count == 2 {
        lang.text("Zwei Git-Blöcke bereitstellen", "Stage Two Git Blocks")
    } else {
        lang.text("Git-Block bereitstellen", "Stage Git Block")
    };
    let window = support::window(ui, title, false);
    window.set_default_size(1040, 670);
    let root = support::column();
    let status = support::label("");
    root.append(&status);
    let names = [
        lang.text("Aktueller Index", "Current Index").into(),
        lang.text("Vorgesehener Index", "Proposed Index").into(),
    ];
    let notebook = gtk::Notebook::new();
    notebook.set_scrollable(true);
    notebook.set_vexpand(true);
    let panes: Vec<_> = targets
        .iter()
        .map(|(target, _)| {
            let path = &target.after.path;
            let relative = project_relative_path(path, &project.root.path);
            let display = project_view::display(relative.as_deref().unwrap_or(path));
            let pane = diff_view::ReadOnly::new_review(&window, &names, lang);
            if multi {
                let label = gtk::Label::new(Some(&display));
                label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
                label.set_max_width_chars(40);
                label.set_tooltip_text(Some(&display));
                notebook.append_page(&pane.root, Some(&label));
            } else {
                let heading = support::label(&display);
                heading.add_css_class("title-4");
                root.prepend(&heading);
                root.append(&pane.root);
            }
            pane
        })
        .collect();
    if multi {
        root.append(&notebook);
    }
    let incomplete_review = support::label(lang.text(
        "Öffne den Index-Diff für jede Datei.",
        "Open the index diff for each file.",
    ));
    root.append(&incomplete_review);
    let approved = gtk::CheckButton::with_label(lang.text(
        "Vollständigen Index-Diff geprüft",
        "Reviewed the complete index diff",
    ));
    root.append(&approved);
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    actions.set_halign(gtk::Align::End);
    let apply = gtk::Button::with_label(match block_count {
        3 => lang.text("Drei Blöcke bereitstellen", "Stage Three Blocks"),
        2 => lang.text("Beide Blöcke bereitstellen", "Stage Both Blocks"),
        _ => lang.text("Block bereitstellen", "Stage Block"),
    });
    apply.add_css_class("suggested-action");
    let undo = gtk::Button::with_label(lang.text("Bereitstellung zurücknehmen", "Undo Staging"));
    let close = gtk::Button::with_label(lang.text("Schließen", "Close"));
    actions.append(&close);
    actions.append(&apply);
    actions.append(&undo);
    root.append(&actions);
    window.set_child(Some(&root));
    let state = Rc::new(StageWindow {
        project: project.clone(),
        lang,
        block_count,
        status,
        panes,
        notebook: notebook.clone(),
        selection,
        visited: Cell::new(0),
        incomplete_review,
        approved,
        apply,
        undo,
        state: RefCell::new(State::Preparing),
        running: RefCell::new(None),
        window: window.downgrade(),
    });
    let weak = Rc::downgrade(&state);
    notebook.connect_switch_page(move |_, _, page| {
        if let Some(state) = weak
            .upgrade()
            .filter(|state| matches!(*state.state.borrow(), State::Ready(_)))
        {
            state.visited.set(state.visited.get() | (1 << page));
            state.controls();
        }
    });
    let weak = Rc::downgrade(&state);
    state
        .selection
        .listeners
        .borrow_mut()
        .push(Box::new(move || {
            if let Some(state) = weak.upgrade() {
                state.controls();
                true
            } else {
                false
            }
        }));
    let weak = Rc::downgrade(&state);
    state.approved.connect_toggled(move |_| {
        if let Some(state) = weak.upgrade() {
            state.controls();
        }
    });
    let weak = Rc::downgrade(&state);
    state.apply.connect_clicked(move |_| {
        if let Some(state) = weak.upgrade() {
            state.apply();
        }
    });
    let weak = Rc::downgrade(&state);
    state.undo.connect_clicked(move |_| {
        if let Some(state) = weak.upgrade() {
            state.undo();
        }
    });
    let weak = window.downgrade();
    close.connect_clicked(move |_| {
        if let Some(window) = weak.upgrade() {
            window.close();
        }
    });
    let closing = state.clone();
    window.connect_close_request(move |_| {
        if let Some(cancel) = closing.running.borrow_mut().take() {
            cancel.cancel();
        }
        for pane in &closing.panes {
            pane.close();
        }
        glib::Propagation::Proceed
    });
    window.present();
    let root_path = state.project.root.path.clone();
    let targets: Vec<_> = targets
        .into_iter()
        .map(|(target, hunks)| ((*target).clone(), hunks))
        .collect();
    state.start(
        lang.text(
            "Index-Diff wird vorbereitet …",
            "Preparing the index diff …",
        ),
        move |binding, cancel| {
            binding.validate()?;
            let validate_sources = || {
                for (target, _) in &targets {
                    let old = &target.before;
                    let new = &target.after;
                    let size = old.text.len().max(new.text.len());
                    if size > MAX_BYTES {
                        let relative = project_relative_path(&new.path, &root_path);
                        return Err(lang.text(
                            "Eine geprüfte Fassung von „{path}“ enthält {actual} Byte. Unterstützt werden bis zu {maximum} Byte je Fassung.",
                            "A reviewed version of “{path}” contains {actual} bytes. Staging supports up to {maximum} bytes per version.",
                        ).replace("{actual}", &size.to_string())
                            .replace("{maximum}", &MAX_BYTES.to_string())
                            .replace("{path}", &project_view::display(relative.as_deref().unwrap_or(&new.path))));
                    }
                    if super::hash(old.text.as_bytes()) != old.hash || super::hash(new.text.as_bytes()) != new.hash
                    {
                        return Err(unsupported_text(lang).into());
                    }
                    let snapshot = Snapshot::read_bounded(&new.path, MAX_BYTES, &cancel)
                        .map_err(|_| message(Error::StalePreview, lang))?;
                    if snapshot.binding_digest().ok() != Some(new.binding) {
                        return Err(message(Error::StalePreview, lang));
                    }
                }
                Ok(())
            };
            validate_sources()?;
            let token = fastra_git::Cancellation::from_shared_flag(cancel.shared_flag());
            let policy = Policy::default();
            let program = support::find_program("git").ok_or_else(|| message(Error::Unavailable, lang))?;
            let repository = Git::new(program)
                .and_then(|git| git.discover(&root_path, policy, &token))
                .map_err(|error| message(error, lang))?;
            if fastra_io::normalize_local_path(repository.root().to_owned()) != root_path {
                return Err(lang.text("Öffne die Git-Wurzel als Projekt.", "Open the Git root as the project.").into());
            }
            let paths = targets.iter().map(|(target, _)| {
                let path = project_relative_path(&target.after.path, &root_path).ok_or_else(|| project_changed(lang))?;
                RepoPath::new(crate::platform::git_path(&path)).map_err(|error| message(error, lang))
            }).collect::<Result<Vec<_>, _>>()?;
            let projections: Vec<_> = targets.iter().map(|(target, hunks)| {
                let relative = project_relative_path(&target.after.path, &root_path);
                let display = project_view::display(relative.as_deref().unwrap_or(&target.after.path));
                move |index: &[u8]| {
                    proposed_index(hunks, target.before.text.as_bytes(), target.after.text.as_bytes(), index)
                        .map_err(|error| Error::ExternalIndexProjection(block_error(error, &display, lang)))
                }
            }).collect();
            let edits: Vec<_> = targets.iter().zip(&paths).zip(&projections).map(|(((target, _), path), projection)| {
                ExternalIndexEdit { path, expected_working: target.after.text.as_bytes(), project_index: projection }
            }).collect();
            let preview = repository.prepare_external_index_set(&edits, policy, &token)
                .map_err(|error| message(error, lang))?;
            validate_sources()?;
            binding.validate()?;
            let token = fastra_diff::Cancellation::from_shared_flag(cancel.shared_flag());
            let data = preview.external_texts().iter().map(|[before, after]| {
                let snapshot = |label: &str, bytes: &[u8]| {
                    let text = std::str::from_utf8(bytes)
                        .map_err(|_| unsupported_text(lang).to_owned())?;
                    Ok::<_, String>(fastra_diff::TextSnapshot {
                        document_id: label.into(),
                        revision: 0,
                        text: text.into(),
                    })
                };
                let comparison = fastra_diff::Comparison::compare(
                    snapshot("current-index", before)?,
                    snapshot("proposed-index", after)?,
                    0,
                    Default::default(),
                    Default::default(),
                    &token,
                ).map_err(|error| diff_view::diff_error(lang, error))?;
                diff_view::ReadOnlyData::prepare_review(&comparison, &token)
            }).collect::<Result<Vec<_>, _>>()?;
            Ok((State::Ready(Arc::new((repository, preview))), data))
        },
    );
}

#[cfg(all(test, windows))]
#[test]
fn staging_binds_local_paths_to_the_same_git_root() {
    let root = Path::new(r"C:\Projekt");
    assert_eq!(
        project_relative_path(Path::new(r"\\?\c:\Projekt\Sources\Method.4dm"), root).unwrap(),
        Path::new(r"Sources\Method.4dm")
    );
    assert!(project_relative_path(Path::new(r"C:\Projekt-alt\Method.4dm"), root).is_none());
    assert!(project_relative_path(Path::new(r"\\?\UNC\srv\Projekt\Method.4dm"), root).is_none());
}
