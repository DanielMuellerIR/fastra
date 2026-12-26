use super::{diff_view, git_view as support, project_view, Language, Ui};
use fastra_core::{encoding, Cancellation};
use fastra_git::MAX_EXTERNAL_INDEX_FILES;
use fastra_io::{local_control::hash, FileIdentity, Snapshot};
use gtk::{gio, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    ops::Range,
    path::{Path, PathBuf},
    rc::{Rc, Weak},
    sync::{mpsc, Arc},
    time::Duration,
};

mod stage;

const MAX_FILES: usize = 8;
const MAX_FILE_BYTES: usize = 4 * 1024 * 1024;
const MAX_MARKED_BLOCKS: usize = 2;
const POLL: Duration = Duration::from_millis(20);

#[derive(Clone)]
struct Source {
    path: PathBuf,
    text: String,
    hash: String,
    binding: [u8; 32],
    identity: FileIdentity,
}

struct JumpTarget {
    project: project_view::Binding,
    path: PathBuf,
    fingerprint: [u8; 32],
}

impl JumpTarget {
    fn open(&self, ui: Weak<Ui>, window: &gtk::Window, range: Range<usize>, button: &gtk::Button) {
        let Some(editor) = ui.upgrade() else { return };
        let lang = editor.lang;
        let cancel = Cancellation::default();
        let stale = lang.text(
            "Die geprüfte Datei hat sich geändert. Prüfe die externen Änderungen erneut.",
            "The reviewed file changed. Review the external changes again.",
        );
        let Ok(binding) = self.project.work(&cancel) else {
            gtk::AlertDialog::builder()
                .message(project_changed(lang))
                .build()
                .show(Some(window));
            return;
        };
        let path = self.path.clone();
        let expected = self.fingerprint;
        let (sender, receiver) = mpsc::channel();
        let worker_cancel = cancel.clone();
        std::thread::spawn(move || {
            let result = binding.validate().and_then(|()| {
                let snapshot = Snapshot::read_bounded(&path, MAX_FILE_BYTES, &worker_cancel)
                    .map_err(|_| stale)?;
                if snapshot.binding_digest().map_err(|_| stale)? != expected {
                    return Err(stale.into());
                }
                let decoded = encoding::decode(snapshot.bytes(), None).map_err(|_| stale)?;
                let prefix = decoded.text().get(..range.start).ok_or(stale)?;
                let line = decoded.text().get(range).ok_or(stale)?;
                let start = prefix.chars().count() as i32;
                let end = start + line.chars().count() as i32;
                binding.validate()?;
                Ok((snapshot, Arc::new(decoded), (start, end)))
            });
            let _ = sender.send(result);
        });
        button.set_sensitive(false);
        let window = window.downgrade();
        let button = button.downgrade();
        let project = self.project.clone();
        glib::timeout_add_local(POLL, move || {
            let Some(window) = window.upgrade().filter(|w| w.is_visible()) else {
                cancel.cancel();
                return glib::ControlFlow::Break;
            };
            let message = if let Some(editor) = ui
                .upgrade()
                .filter(|editor| project.is_current() && !editor.close_committed.get())
            {
                match receiver.try_recv() {
                    Ok(Ok((snapshot, decoded, range))) => {
                        if let Some(button) = button.upgrade() {
                            button.set_sensitive(true);
                        }
                        if project_view::jump_to_snapshot(&editor, snapshot, decoded, range) {
                            return glib::ControlFlow::Break;
                        }
                        lang.text(
                            "Der Editor zeigt einen anderen Dateistand. Der Sprung wurde verworfen.",
                            "The editor shows a different file version. No jump was made.",
                        ).to_owned()
                    }
                    Ok(Err(message)) => message,
                    Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                    Err(mpsc::TryRecvError::Disconnected) => stale.to_owned(),
                }
            } else {
                cancel.cancel();
                project_changed(lang).to_owned()
            };
            if let Some(button) = button.upgrade() {
                button.set_sensitive(true);
            }
            gtk::AlertDialog::builder()
                .message(message)
                .build()
                .show(Some(&window));
            glib::ControlFlow::Break
        });
    }
}

fn jump_ranges(comparison: &fastra_diff::Comparison, blocks: &[Range<usize>]) -> Vec<Option<Range<usize>>> {
    let rows = comparison.rows();
    let right_line = |row: &fastra_diff::Row| row.right_line;
    blocks.iter()
        .map(|block| {
            // Bei einer Löschung markiert die nächste erhaltene Zeile die Stelle.
            let line = rows[block.clone()]
                .iter()
                .find_map(right_line)
                .or_else(|| rows[block.end..].iter().find_map(right_line))
                .or_else(|| rows[..block.start].iter().rev().find_map(right_line))
                .unwrap_or(1);
            comparison.content_range(false, line)
        })
        .collect()
}

fn stage_hunks(comparison: &fastra_diff::Comparison, blocks: &[Range<usize>]) -> Vec<fastra_core::external_git_hunk::Hunk> {
    let rows = comparison.rows();
    blocks.iter().map(|block| {
        let line_range = |line: fn(&fastra_diff::Row) -> Option<usize>| {
            let start = rows[..block.start].iter().rev().find_map(line).unwrap_or(0);
            let end = rows[block.clone()].iter().rev().find_map(line).unwrap_or(start);
            start..end
        };
        fastra_core::external_git_hunk::Hunk {
            before_lines: line_range(|row| row.left_line),
            after_lines: line_range(|row| row.right_line),
        }
    }).collect()
}

#[derive(Clone)]
struct MarkedBlock {
    target: Rc<stage::Target>,
    index: usize,
    hunk: fastra_core::external_git_hunk::Hunk,
}

impl MarkedBlock {
    fn is(&self, target: &stage::Target, index: usize) -> bool {
        self.target.after.path == target.after.path && self.index == index
    }
}

type MarkListener = Box<dyn Fn() -> bool>;

struct GitSelection {
    active: Cell<bool>,
    marked: RefCell<Vec<MarkedBlock>>,
    listeners: RefCell<Vec<MarkListener>>,
}

impl GitSelection {
    fn new() -> Self {
        Self {
            active: Cell::new(true),
            marked: RefCell::new(Vec::new()),
            listeners: RefCell::new(Vec::new()),
        }
    }

    fn update_controls(&self) {
        self.listeners.borrow_mut().retain(|update| update());
    }

    fn toggle(&self, block: MarkedBlock) {
        let mut marked = self.marked.borrow_mut();
        if let Some(position) = marked.iter().position(|mark| mark.is(&block.target, block.index)) {
            marked.remove(position);
        } else if marked.len() < MAX_MARKED_BLOCKS {
            marked.push(block);
        }
        drop(marked);
        self.update_controls();
    }

    fn invalidate(&self) {
        self.active.set(false);
        self.marked.borrow_mut().clear();
        self.update_controls();
    }
}

fn can_review_jointly(marked: &[MarkedBlock], target: &stage::Target, index: usize) -> bool {
    !marked.is_empty()
        && !marked.iter().any(|block| block.is(target, index))
        && marked.iter().map(|block| block.target.after.path.as_path())
            .chain(std::iter::once(target.after.path.as_path()))
            .collect::<HashSet<_>>()
            .len() <= MAX_EXTERNAL_INDEX_FILES
}

pub(super) struct Review {
    owner: Weak<Ui>,
    project: project_view::Binding,
    window: glib::WeakRef<gtk::Window>,
    lang: Language,
    baseline: RefCell<Option<Arc<Vec<Source>>>>,
    reviewed: RefCell<Option<Arc<Vec<Source>>>>,
    git_selection: RefCell<Rc<GitSelection>>,
    list: gtk::Box,
    status: gtk::Label,
    choose: gtk::Button,
    compare: gtk::Button,
    cancel: gtk::Button,
    running: RefCell<Option<Cancellation>>,
}

fn project_changed(lang: Language) -> &'static str {
    lang.text(
        "Das Projekt wurde gewechselt. Erfasse einen neuen Ausgangsstand.",
        "The project changed. Capture a new baseline.",
    )
}

fn read_all(
    paths: Vec<PathBuf>,
    project: &Path,
    lang: Language,
    cancel: &Cancellation,
) -> Result<Vec<Source>, String> {
    let invalid = lang.text(
        "Wähle lesbare Textdateien im Projekt mit höchstens 4 MiB je Datei.",
        "Choose readable text files inside the project, no larger than 4 MiB each.",
    );
    let mut sources = Vec::new();
    let mut seen = HashSet::new();
    for path in paths {
        cancel.check().map_err(|error| error.to_string())?;
        let path = fastra_io::canonicalize_local(&path).map_err(|_| invalid)?;
        if path == project || !path.starts_with(project) || !seen.insert(path.clone()) {
            return Err(invalid.into());
        }
        let snapshot =
            Snapshot::read_bounded(&path, MAX_FILE_BYTES, cancel).map_err(|_| invalid)?;
        let decoded = encoding::decode(snapshot.bytes(), None).map_err(|_| invalid)?;
        sources.push(Source {
            path,
            text: decoded.text().to_owned(),
            hash: hash(snapshot.bytes()),
            binding: snapshot.binding_digest().map_err(|_| invalid)?,
            identity: snapshot.file_identity(),
        });
    }
    let stale = lang.text(
        "Dateien wurden während der Prüfung geändert. Starte die Prüfung erneut.",
        "Files changed during the check. Run it again.",
    );
    for source in &sources {
        let current = Snapshot::read_bounded(&source.path, MAX_FILE_BYTES, cancel)
            .and_then(|current| current.binding_digest())
            .map_err(|_| stale)?;
        if current != source.binding {
            return Err(stale.into());
        }
    }
    Ok(sources)
}

impl Review {
    fn project_current(&self) -> bool {
        self.owner
            .upgrade()
            .is_some_and(|ui| self.project.is_current() && !ui.close_committed.get())
    }

    fn set_busy(&self, busy: bool) {
        self.choose.set_sensitive(!busy);
        self.compare
            .set_sensitive(!busy && self.baseline.borrow().is_some());
        self.cancel.set_visible(busy);
    }

    fn choose(self: &Rc<Self>) {
        if !self.project_current() {
            self.status.set_text(project_changed(self.lang));
            return;
        }
        let Some(window) = self.window.upgrade() else {
            return;
        };
        let dialog = gtk::FileDialog::builder()
            .title(self.lang.text(
                "Dateien für den Ausgangsstand wählen",
                "Choose files for the baseline",
            ))
            .initial_folder(&gio::File::for_path(&self.project.root.path))
            .build();
        let weak = Rc::downgrade(self);
        dialog.open_multiple(Some(&window), None::<&gio::Cancellable>, move |answer| {
            let (Some(review), Ok(files)) = (weak.upgrade(), answer) else {
                return;
            };
            if !(1..=MAX_FILES as u32).contains(&files.n_items()) {
                review.status.set_text(review.lang.text(
                    "Wähle eine bis acht Projektdateien.",
                    "Choose one to eight project files.",
                ));
                return;
            }
            let paths = (0..files.n_items())
                .map(|index| files.item(index)?.downcast::<gio::File>().ok()?.path())
                .collect::<Option<Vec<_>>>();
            if let Some(paths) = paths {
                review.read(paths, None);
            } else {
                review.status.set_text(review.lang.text(
                    "Wähle lokale Projektdateien.",
                    "Choose local project files.",
                ));
            }
        });
    }

    fn read(self: &Rc<Self>, paths: Vec<PathBuf>, before: Option<Arc<Vec<Source>>>) {
        if self.running.borrow().is_some() {
            return;
        }
        let cancel = Cancellation::default();
        let Ok(binding) = self.project.work(&cancel) else {
            self.status.set_text(project_changed(self.lang));
            return;
        };
        let lang = self.lang;
        let root = self.project.root.path.clone();
        self.git_selection.replace(Rc::new(GitSelection::new())).invalidate();
        self.reviewed.borrow_mut().take();
        self.render();
        self.status
            .set_text(lang.text("Projektdateien werden geprüft…", "Checking project files…"));
        self.set_busy(true);
        *self.running.borrow_mut() = Some(cancel.clone());
        let (sender, receiver) = mpsc::channel();
        let worker_cancel = cancel.clone();
        std::thread::spawn(move || {
            let result = binding.validate().and_then(|()| {
                let result = read_all(paths, &root, lang, &worker_cancel)?;
                binding.validate()?;
                Ok(result)
            });
            let _ = sender.send(result);
        });
        let weak = Rc::downgrade(self);
        glib::timeout_add_local(POLL, move || {
            let Some(review) = weak.upgrade() else {
                cancel.cancel();
                return glib::ControlFlow::Break;
            };
            if review
                .window
                .upgrade()
                .is_none_or(|window| !window.is_visible())
            {
                cancel.cancel();
                review.running.borrow_mut().take();
                return glib::ControlFlow::Break;
            }
            if cancel.check().is_err() {
                review
                    .status
                    .set_text(lang.text("Prüfung abgebrochen.", "Check cancelled."));
            } else if !review.project_current() {
                cancel.cancel();
                review.status.set_text(project_changed(lang));
            } else {
                match receiver.try_recv() {
                    Ok(Ok(files)) => review.finish(Arc::new(files), before.as_ref()),
                    Ok(Err(message)) => review.status.set_text(&message),
                    Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                    Err(mpsc::TryRecvError::Disconnected) => review.status.set_text(lang.text(
                        "Dateiprüfung konnte nicht abgeschlossen werden.",
                        "The file check could not be completed.",
                    )),
                }
            }
            review.running.borrow_mut().take();
            review.set_busy(false);
            glib::ControlFlow::Break
        });
    }

    fn finish(self: &Rc<Self>, files: Arc<Vec<Source>>, before: Option<&Arc<Vec<Source>>>) {
        let count = files.len();
        if let Some(before) = before {
            if before
                .iter()
                .zip(files.iter())
                .any(|(old, new)| old.path != new.path)
            {
                self.status.set_text(self.lang.text(
                    "Die Dateipfade haben sich geändert. Erfasse einen neuen Ausgangsstand.",
                    "File paths changed. Capture a new baseline.",
                ));
                return;
            }
            let changed = before
                .iter()
                .zip(files.iter())
                .filter(|(old, new)| old.hash != new.hash)
                .count();
            self.status.set_text(&match self.lang.0 {
                true => format!("{changed} von {count} Dateien seit dem Ausgangsstand geändert."),
                false => format!("{changed} of {count} files changed since the baseline."),
            });
            *self.reviewed.borrow_mut() = Some(files);
        } else {
            *self.baseline.borrow_mut() = Some(files);
            self.status.set_text(&match self.lang.0 {
                true => format!("Ausgangsstand für {count} Dateien erfasst."),
                false => format!("Captured a baseline for {count} files."),
            });
        }
        self.render();
    }

    fn render(self: &Rc<Self>) {
        let after = self.reviewed.borrow().clone();
        while let Some(row) = self.list.first_child() {
            self.list.remove(&row)
        }
        let Some(baseline) = self.baseline.borrow().clone() else {
            return;
        };
        for (index, source) in baseline.iter().enumerate() {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let shown = source
                .path
                .strip_prefix(&self.project.root.path)
                .unwrap_or(&source.path);
            let label = support::label(&project_view::display(shown));
            label.set_hexpand(true);
            row.append(&label);
            if let Some(after) = after
                .as_ref()
                .filter(|after| source.hash != after[index].hash)
            {
                let button = gtk::Button::with_label(self.lang.text("Diff öffnen", "Open diff"));
                row.append(&button);
                let weak = Rc::downgrade(self);
                let before = baseline.clone();
                let after = after.clone();
                button.connect_clicked(move |_| {
                    if let Some(review) = weak.upgrade().filter(|r| r.project_current()) {
                        review.show_diff(&before[index], &after[index]);
                    }
                });
            }
            self.list.append(&row);
        }
    }

    fn show_diff(&self, before: &Source, after: &Source) {
        let Some(ui) = self.owner.upgrade() else {
            return;
        };
        let lang = self.lang;
        let window = support::window(
            &ui,
            lang.text(
                "Änderungen seit dem Ausgangsstand",
                "Changes since the baseline",
            ),
            false,
        );
        window.set_default_size(1100, 800);
        let name = after
            .path
            .file_name()
            .map(|name| project_view::display(Path::new(name)))
            .unwrap_or_default();
        let names = [
            format!("{} {name}", lang.text("Ausgangsstand:", "Baseline:")),
            format!("{} {name}", lang.text("Geprüfter Stand:", "Reviewed:")),
        ];
        let view = diff_view::ReadOnly::new(&window, &names, lang);
        window.set_child(Some(&view.root));
        let cancel = fastra_diff::Cancellation::default();
        let worker_cancel = cancel.clone();
        let left = before.text.clone();
        let right = after.text.clone();
        let protected = vec![before.identity, after.identity];
        let paths = [Some(before.path.clone()), Some(after.path.clone())];
        let target = JumpTarget {
            project: self.project.clone(),
            path: after.path.clone(),
            fingerprint: after.binding,
        };
        let stage_target = Rc::new(stage::Target { before: before.clone(), after: after.clone() });
        let project = self.project.clone();
        let selection = self.git_selection.borrow().clone();
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let as_snapshot = |id: &str, text| fastra_diff::TextSnapshot {
                document_id: id.into(),
                revision: 0,
                text,
            };
            let result = fastra_diff::Comparison::compare(
                as_snapshot("baseline", left),
                as_snapshot("reviewed", right),
                0,
                Default::default(),
                Default::default(),
                &worker_cancel,
            )
            .map_err(|error| diff_view::diff_error(lang, error))
            .and_then(|comparison| {
                let (data, blocks) = diff_view::ReadOnlyData::prepare_external_changes(
                    &comparison,
                    paths,
                    protected,
                    &names,
                    lang,
                    &worker_cancel,
                )?;
                Ok((data, jump_ranges(&comparison, &blocks), stage_hunks(&comparison, &blocks)))
            });
            let _ = sender.send(result);
        });
        let weak = Rc::downgrade(&view);
        let weak_window = window.downgrade();
        let owner = self.owner.clone();
        let target = Rc::new(target);
        glib::timeout_add_local(POLL, move || {
            let Some(view) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            match receiver.try_recv() {
                Ok(Ok((data, ranges, hunks))) => {
                    if !ranges.is_empty() {
                        let target = target.clone();
                        let weak_window = weak_window.clone();
                        let jump_owner = owner.clone();
                        view.add_block_action(
                            lang.text(
                                "Geprüfte Zeile im Editor öffnen",
                                "Open Reviewed Line in Editor",
                            ),
                            move |index, button| {
                                if let Some((range, window)) = ranges
                                    .get(index)
                                    .and_then(|r| r.clone())
                                    .zip(weak_window.upgrade())
                                {
                                    target.open(jump_owner.clone(), &window, range, button);
                                }
                            },
                        );
                    }
                    let (owner, project, selection, target) =
                        (owner.clone(), project.clone(), selection.clone(), stage_target.clone());
                    let installed = Rc::downgrade(&view);
                    view.install_with(data, move || {
                        if let Some(view) = installed.upgrade().filter(|_| !hunks.is_empty()) {
                            git_controls(&view, owner, project, selection, target, hunks, lang);
                        }
                    });
                }
                Ok(Err(message)) => view.error(&message),
                Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                Err(mpsc::TryRecvError::Disconnected) => view.error(lang.text(
                    "Vergleich konnte nicht abgeschlossen werden.",
                    "The comparison could not be completed.",
                )),
            }
            glib::ControlFlow::Break
        });
        window.connect_close_request(move |_| {
            cancel.cancel();
            view.close();
            glib::Propagation::Proceed
        });
        window.present();
    }
}

fn git_controls(
    view: &Rc<diff_view::ReadOnly>,
    owner: Weak<Ui>,
    project: project_view::Binding,
    selection: Rc<GitSelection>,
    target: Rc<stage::Target>,
    hunks: Vec<fastra_core::external_git_hunk::Hunk>,
    lang: Language,
) {
    let controls = gtk::Box::new(gtk::Orientation::Vertical, 6);
    controls.set_margin_top(8);
    controls.set_margin_start(12);
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let single = gtk::Button::with_label(lang.text("Ausgewählten Block für Git prüfen", "Review Selected Block for Git"));
    let mark = gtk::Button::new();
    let joint = gtk::Button::new();
    buttons.append(&single);
    buttons.append(&mark);
    buttons.append(&joint);
    controls.append(&buttons);
    let status = support::label("");
    controls.append(&status);
    view.root.prepend(&controls);

    let update = {
        let (controls, status, mark, joint) =
            (controls.downgrade(), status.downgrade(), mark.downgrade(), joint.downgrade());
        let target = target.clone();
        let (view, selection) = (Rc::downgrade(view), Rc::downgrade(&selection));
        let root = project.root.path.clone();
        move || {
            let Some((view, selection)) = view.upgrade().zip(selection.upgrade()) else { return false };
            let (Some(controls), Some(status), Some(mark), Some(joint)) =
                (controls.upgrade(), status.upgrade(), mark.upgrade(), joint.upgrade())
                else { return false };
            controls.set_visible(selection.active.get());
            let marks = selection.marked.borrow();
            let index = view.selected_block();
            let is_marked = index.is_some_and(|index| marks.iter().any(|block| block.is(&target, index)));
            mark.set_label(if is_marked { lang.text("Vormerkung entfernen", "Clear Mark") }
                else { lang.text("Block für gemeinsame Git-Prüfung vormerken", "Mark Block for Joint Git Review") });
            mark.set_sensitive(index.is_some() && (is_marked || marks.len() < MAX_MARKED_BLOCKS));
            joint.set_label(if marks.len() == 1 {
                lang.text("Beide Blöcke für Git prüfen", "Review Both Blocks for Git")
            } else {
                lang.text("Drei Blöcke für Git prüfen", "Review Three Blocks for Git")
            });
            joint.set_visible(!marks.is_empty());
            joint.set_sensitive(index.is_some_and(|index| can_review_jointly(&marks, &target, index)));
            status.set_visible(!marks.is_empty());
            if !marks.is_empty() {
                let mut lines: Vec<_> = marks.iter().map(|block| {
                    let path = &block.target.after.path;
                    let path = project_view::display(path.strip_prefix(&root).unwrap_or(path));
                    let number = block.index + 1;
                    if lang.0 { format!("{path} · Block {number} vorgemerkt") }
                    else { format!("{path} · Block {number} marked") }
                }).collect();
                lines.push(lang.text("Bis zu drei Blöcke aus höchstens drei Dateien.",
                    "Up to three blocks from at most three files.").into());
                status.set_text(&lines.join("\n"));
            }
            true
        }
    };
    update();
    let changed = update.clone();
    view.on_block_selection(move || { changed(); });
    selection.listeners.borrow_mut().push(Box::new(update));

    let chosen = {
        let view = Rc::downgrade(view);
        let target = target.clone();
        move || {
            let index = view.upgrade()?.selected_block()?;
            Some(MarkedBlock { target: target.clone(), index, hunk: hunks.get(index)?.clone() })
        }
    };
    let choose_mark = chosen.clone();
    let marks = selection.clone();
    mark.connect_clicked(move |_| {
        if let Some(block) = choose_mark().filter(|_| marks.active.get()) {
            marks.toggle(block);
        }
    });
    let open = move |include_marked| {
        let Some((ui, block)) = owner.upgrade().zip(chosen()).filter(|_| selection.active.get())
            else { return };
        let mut blocks = if include_marked {
            let marked = selection.marked.borrow();
            if !can_review_jointly(&marked, &block.target, block.index) { return; }
            marked.clone()
        } else {
            Vec::new()
        };
        blocks.push(block);
        let mut targets: Vec<(Rc<stage::Target>, Vec<_>)> = Vec::new();
        for block in blocks {
            if let Some((_, hunks)) = targets.iter_mut()
                .find(|(target, _)| target.after.path == block.target.after.path) {
                hunks.push(block.hunk);
            } else {
                targets.push((block.target, vec![block.hunk]));
            }
        }
        stage::open(&ui, &project, targets, selection.clone());
    };
    let open_single = open.clone();
    single.connect_clicked(move |_| open_single(false));
    joint.connect_clicked(move |_| open(true));
}

pub(super) fn open(ui: &Rc<Ui>) {
    let lang = ui.lang;
    let Some(project) = project_view::current_binding(ui) else {
        ui.status.set_text(lang.text(
            "Zuerst einen Projektordner wählen.",
            "Choose a project folder first.",
        ));
        return;
    };
    let previous = ui.external_changes.borrow().clone();
    let previous = previous
        .as_ref()
        .filter(|review| review.project.owner_id() == project.owner_id());
    if let Some(window) = previous
        .and_then(|review| review.window.upgrade())
        .filter(|w| w.is_visible())
    {
        window.present();
        return;
    }
    let window = support::window(
        ui,
        lang.text("Externe Änderungen prüfen", "Review external changes"),
        false,
    );
    window.set_default_size(620, 340);
    let root = support::column();
    root.append(&support::label(lang.text(
        "Erfasse bis zu acht gespeicherte Textdateien vor der Änderung. Prüfe danach dieselben Dateien erneut.",
        "Capture up to eight saved text files before the change. Check the same files again afterward.",
    )));
    let list = support::column();
    let scroll = support::scroll(&list);
    scroll.set_vexpand(true);
    root.append(&scroll);
    let status = support::label("");
    root.append(&status);
    let choose = gtk::Button::with_label(lang.text("Dateien wählen…", "Choose files…"));
    let compare = gtk::Button::with_label(lang.text("Änderungen prüfen", "Review Changes"));
    let cancel = gtk::Button::with_label(lang.text("Abbrechen", "Cancel"));
    let close = gtk::Button::with_label(lang.text("Schließen", "Close"));
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    for action in [&choose, &compare, &cancel, &close] {
        actions.append(action)
    }
    root.append(&actions);
    window.set_child(Some(&root));
    let review = Rc::new(Review {
        owner: Rc::downgrade(ui),
        project,
        window: window.downgrade(),
        lang,
        baseline: RefCell::new(previous.and_then(|p| p.baseline.borrow().clone())),
        reviewed: RefCell::new(previous.and_then(|p| p.reviewed.borrow().clone())),
        git_selection: RefCell::new(previous.map(|p| p.git_selection.borrow().clone())
            .unwrap_or_else(|| Rc::new(GitSelection::new()))),
        list,
        status,
        choose,
        compare,
        cancel,
        running: RefCell::new(None),
    });
    let weak = Rc::downgrade(&review);
    review.choose.connect_clicked(move |_| {
        if let Some(review) = weak.upgrade() {
            review.choose()
        }
    });
    let weak = Rc::downgrade(&review);
    review.compare.connect_clicked(move |_| {
        if let Some(review) = weak.upgrade() {
            let before = review.baseline.borrow().clone();
            if let Some(before) = before {
                review.read(
                    before.iter().map(|source| source.path.clone()).collect(),
                    Some(before),
                );
            }
        }
    });
    let weak = Rc::downgrade(&review);
    review.cancel.connect_clicked(move |_| {
        if let Some(review) = weak.upgrade() {
            if let Some(cancel) = review.running.borrow().as_ref() {
                cancel.cancel()
            }
        }
    });
    let owner = window.downgrade();
    close.connect_clicked(move |_| {
        if let Some(window) = owner.upgrade() {
            window.close()
        }
    });
    if let Some(previous) = previous.filter(|p| p.running.borrow().is_none()) {
        review.status.set_text(&previous.status.text());
    }
    review.render();
    review.set_busy(false);
    *ui.external_changes.borrow_mut() = Some(review);
    window.present();
}
