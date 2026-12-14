use super::{model, Package};
use crate::{
    diff_view::{ReadOnly, ReadOnlyData},
    git_view as support, Language,
};
use fastra_core::{local_control::Failure, Cancellation};
use fastra_diff::{Comparison, TextSnapshot};
use gtk::{glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
    sync::Arc,
};

struct Preview {
    data: ReadOnlyData,
    mark: Option<ReviewMark>,
}

struct ReviewMark {
    side: usize,
    spans: Vec<(usize, Range<usize>)>,
}

type FirstPreviewCallback = Box<dyn FnOnce(Result<(), Failure>)>;

pub(crate) struct Player {
    package: Arc<Package>,
    diff: Rc<ReadOnly>,
    window: glib::WeakRef<gtk::Window>,
    status: gtk::Label,
    description: gtk::Label,
    location: gtk::Label,
    changed_files: gtk::DropDown,
    findings: gtk::DropDown,
    previous: gtk::Button,
    next: gtk::Button,
    selected: Cell<Option<usize>>,
    busy: Cell<bool>,
    updating: Cell<bool>,
    generation: Cell<u64>,
    cancel: RefCell<Cancellation>,
    first: RefCell<Option<FirstPreviewCallback>>,
    lang: Language,
}

fn names(package: &Package, index: usize, lang: Language) -> [String; 2] {
    let change = &package.changes.changes()[index];
    [
        if change.old_mode == "000000" {
            lang.text("Leere Ausgangsfassung", "Empty base version")
                .to_owned()
        } else {
            support::bytes(change.old_path.bytes())
        },
        if change.new_mode == "000000" {
            lang.text("Gelöschte Datei", "Deleted file").to_owned()
        } else {
            support::bytes(change.new_path.bytes())
        },
    ]
}

fn prepare(
    package: &Package,
    file: usize,
    finding: Option<usize>,
    core: &Cancellation,
) -> Result<Preview, Failure> {
    let token = fastra_diff::Cancellation::from_shared_flag(core.shared_flag());
    let git = fastra_git::Cancellation::from_shared_flag(core.shared_flag());
    let input = package.text_for_change(file, &git)?;
    let snapshot = |side: usize| TextSnapshot {
        document_id: format!("review:{file}:{side}"),
        revision: 0,
        text: input[side].to_string(),
    };
    let comparison = Comparison::compare(
        snapshot(0),
        snapshot(1),
        0,
        Default::default(),
        fastra_diff::Limits {
            max_lines: 8192,
            ..Default::default()
        },
        &token,
    )
    .map_err(|error| map_diff_failure(&error, core))?;
    let mark = if let Some(index) = finding {
        let item = &package.manifest.findings[index];
        let (start, end) = (
            item.location as usize,
            (item.location + item.length) as usize,
        );
        let side = item.side.index();
        let spans = comparison
            .review_spans(side == 0, start..end, &token)
            .map_err(|error| map_diff_failure(&error, core))?;
        if spans.is_empty() {
            return Err(Failure::new("invalidRange"));
        }
        Some(ReviewMark { side, spans })
    } else {
        None
    };
    let data = ReadOnlyData::prepare_review(&comparison, &token).map_err(
        |_| {
            Failure::new(if core.check().is_err() {
                "interrupted"
            } else {
                "reviewLimit"
            })
        },
    )?;
    Ok(Preview { data, mark })
}

fn map_diff_failure(error: &fastra_diff::Error, core: &Cancellation) -> Failure {
    Failure::new(if core.check().is_err() {
        "interrupted"
    } else if matches!(error, fastra_diff::Error::Limit(_)) {
        "reviewLimit"
    } else {
        "reviewSource"
    })
}

pub(crate) fn message(error: Option<&Failure>, lang: Language) -> &'static str {
    match error.map(|e| e.code.as_str()) {
        Some("reviewRepository") => lang.text(
            "Das lokale Git-Repository stimmt nicht mit dem Review-Paket überein.",
            "The local Git repository does not match the review package.",
        ),
        Some("reviewParent") => lang.text(
            "Der gewählte Ausgangs-Commit ist kein Parent des geprüften Commits.",
            "The selected base is not a parent of the reviewed commit.",
        ),
        Some("reviewSource") => lang.text(
            "Eine geprüfte Git-Dateifassung fehlt oder ist kein unterstützter UTF-8-Text.",
            "A reviewed Git file version is missing or is not supported UTF-8 text.",
        ),
        Some("reviewLimit") => lang.text(
            "Das Review überschreitet eine Ladegrenze. Hilfe → Commit-Review nennt die Grenzen.",
            "The review exceeds a loading limit. See Help → Commit Review for limits.",
        ),
        Some("stale") => lang.text(
            "Eine Git-Dateifassung stimmt nicht mit der gespeicherten Prüfsumme überein.",
            "A Git file version does not match the recorded checksum.",
        ),
        Some("invalidRange") => lang.text(
            "Eine Markierung liegt außerhalb des Texts oder teilt ein Zeichen.",
            "A highlight is outside the text or splits a character.",
        ),
        Some("expired") => lang.text(
            "Das Commit-Review hat seine Zeitgrenze überschritten.",
            "The commit review exceeded its time limit.",
        ),
        Some("capacity") => lang.text(
            "Zu viele Steuerungsaufträge oder Quellen. Bitte später erneut versuchen.",
            "Too many control jobs or sources. Try again later.",
        ),
        None | Some("interrupted") => {
            lang.text("Commit-Review abgebrochen.", "Commit review cancelled.")
        }
        _ => lang.text(
            "Das Commit-Review-Paket hat ein ungültiges Format.",
            "The commit review package has an invalid format.",
        ),
    }
}

impl Player {
    pub fn new(
        window: &gtk::Window,
        package: Package,
        lang: Language,
        first: impl FnOnce(Result<(), Failure>) + 'static,
    ) -> Rc<Self> {
        let manifest = &package.manifest;
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let header = gtk::Box::new(gtk::Orientation::Vertical, 7);
        header.set_margin_top(10);
        header.set_margin_bottom(10);
        header.set_margin_start(12);
        header.set_margin_end(12);
        let title = support::label(lang.text(
            "Schreibgeschütztes Commit-Review",
            "Read-only commit review",
        ));
        title.add_css_class("title-3");
        header.append(&title);
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let base = manifest
            .parent_oid
            .as_deref()
            .map(|hash| &hash[..12])
            .unwrap_or_else(|| lang.text("Leerer Baum", "Empty tree"));
        let binding = support::label(&format!("{base} → {}", &manifest.commit_oid[..12]));
        binding.set_tooltip_text(Some(&format!(
            "{} → {}",
            manifest.parent_oid.as_deref().unwrap_or(base),
            manifest.commit_oid
        )));
        row.append(&binding);
        let files = (0..package.changes.changes().len())
            .map(|index| {
                let [old, new] = names(&package, index, lang);
                let change = &package.changes.changes()[index];
                if change.old_mode == "000000" {
                    new
                } else if change.new_mode == "000000" || old == new {
                    old
                } else {
                    format!("{old} → {new}")
                }
            })
            .collect::<Vec<_>>();
        let changed_files =
            gtk::DropDown::from_strings(&files.iter().map(String::as_str).collect::<Vec<_>>());
        changed_files.set_hexpand(true);
        row.append(&gtk::Label::new(Some(lang.text("Datei", "File"))));
        row.append(&changed_files);
        header.append(&row);

        let nav = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let previous = gtk::Button::with_label(lang.text("Zurück", "Back"));
        let next = gtk::Button::with_label(lang.text("Weiter", "Next"));
        nav.append(&previous);
        let options = std::iter::once(lang.text("Dateiübersicht", "Changed files").to_owned())
            .chain(
                manifest
                    .findings
                    .iter()
                    .enumerate()
                    .map(|(index, item)| format!("{}. {}", index + 1, item.title)),
            )
            .collect::<Vec<_>>();
        let findings =
            gtk::DropDown::from_strings(&options.iter().map(String::as_str).collect::<Vec<_>>());
        findings.set_hexpand(true);
        nav.append(&gtk::Label::new(Some(lang.text("Befund", "Finding"))));
        nav.append(&findings);
        nav.append(&next);
        header.append(&nav);
        let location = support::label("");
        location.add_css_class("dim-label");
        location.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        header.append(&location);
        let description = support::label("");
        description.set_wrap(true);
        description.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        description.set_selectable(true);
        let prose = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .max_content_height(100)
            .propagate_natural_height(true)
            .child(&description)
            .build();
        header.append(&prose);
        let status = support::label("");
        status.set_wrap(true);
        header.append(&status);
        root.append(&header);
        root.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

        let first_change = package.pairs[manifest.findings[0].file].change;
        let diff = ReadOnly::new_review(window, &names(&package, first_change, lang), lang);
        root.append(&diff.root);
        window.set_title(Some(&format!(
            "{}: {}",
            lang.text("Commit-Review", "Commit Review"),
            manifest.title
        )));
        window.set_default_size(1100, 770);
        window.set_child(Some(&root));
        let player = Rc::new(Self {
            package: Arc::new(package),
            diff,
            window: window.downgrade(),
            status,
            description,
            location,
            changed_files,
            findings,
            previous,
            next,
            selected: Cell::new(Some(0)),
            busy: Cell::new(true),
            updating: Cell::new(false),
            generation: Cell::new(0),
            cancel: RefCell::new(Cancellation::default()),
            first: RefCell::new(Some(Box::new(first))),
            lang,
        });
        player.bind();
        player
    }

    fn bind(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.previous.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                p.show_finding(p.selected.get().unwrap_or(1).saturating_sub(1));
            }
        });
        let weak = Rc::downgrade(self);
        self.next.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                p.show_finding(p.selected.get().map_or(0, |i| i + 1));
            }
        });
        let weak = Rc::downgrade(self);
        self.findings.connect_selected_notify(move |choice| {
            if let Some(p) = weak
                .upgrade()
                .filter(|p| !p.updating.get() && !p.busy.get())
            {
                if let Some(index) = choice.selected().checked_sub(1) {
                    p.show_finding(index as usize);
                } else {
                    let file = p.changed_files.selected() as usize;
                    if p.package.changes.changes().get(file).is_some() {
                        p.show(file, None);
                    }
                }
            }
        });
        let weak = Rc::downgrade(self);
        self.changed_files.connect_selected_notify(move |choice| {
            if let Some(p) = weak
                .upgrade()
                .filter(|p| !p.updating.get() && !p.busy.get())
            {
                p.browse(choice.selected() as usize);
            }
        });
    }

    fn browse(self: &Rc<Self>, file: usize) {
        if self.package.changes.changes().get(file).is_none() {
            return;
        }
        let finding = self
            .package
            .manifest
            .findings
            .iter()
            .position(|item| self.package.pairs[item.file].change == file);
        self.show(file, finding);
    }

    pub fn show_finding(self: &Rc<Self>, index: usize) {
        if let Some(item) = self.package.manifest.findings.get(index) {
            self.show(self.package.pairs[item.file].change, Some(index));
        }
    }

    fn set_busy(&self, value: bool) {
        self.busy.set(value);
        self.previous
            .set_sensitive(!value && self.selected.get() != Some(0));
        self.next.set_sensitive(
            !value && self.selected.get() != Some(self.package.manifest.findings.len() - 1),
        );
        self.findings.set_sensitive(!value);
        self.changed_files.set_sensitive(!value);
    }

    fn show(self: &Rc<Self>, file: usize, finding: Option<usize>) {
        self.cancel.borrow().cancel();
        let token = Cancellation::default();
        *self.cancel.borrow_mut() = token.clone();
        let current = self.generation.get() + 1;
        self.generation.set(current);
        self.selected.set(finding);
        self.set_busy(true);
        self.status.set_text("");
        self.updating.set(true);
        self.changed_files.set_selected(file as u32);
        self.findings
            .set_selected(finding.map_or(0, |index| index as u32 + 1));
        self.updating.set(false);
        if let Some(item) = finding.map(|i| &self.package.manifest.findings[i]) {
            let file = self.package.manifest.files[item.file]
                .source(item.side)
                .unwrap();
            let side = match item.side {
                model::Side::Old => self.lang.text("Vorher", "Before"),
                model::Side::New => self.lang.text("Nachher", "After"),
            };
            self.location.set_text(&format!("{} · {side}", file.path));
            self.description.set_text(&item.text);
        } else {
            self.location.set_text("");
            self.description.set_text("");
        }
        self.diff
            .review_loading(&names(&self.package, file, self.lang));
        let package = self.package.clone();
        let weak = Rc::downgrade(self);
        support::background(
            move || Ok(prepare(&package, file, finding, &token)),
            move |result| {
                let Some(p) = weak.upgrade().filter(|p| p.current(current)) else {
                    return;
                };
                match result.unwrap_or_else(|_| Err(Failure::new("reviewSource"))) {
                    Ok(Preview { data, mark }) => {
                        let weak = Rc::downgrade(&p);
                        p.diff.install_with(data, move || {
                            let Some(p) = weak.upgrade().filter(|p| p.current(current)) else {
                                return;
                            };
                            if let Some(ReviewMark { side, spans }) = mark {
                                let weak = Rc::downgrade(&p);
                                p.diff.review_mark(side, &spans, move |ready| {
                                    if let Some(p) = weak.upgrade().filter(|p| p.current(current)) {
                                        p.finish(if ready {
                                            Ok(())
                                        } else {
                                            Err(Failure::new("interrupted"))
                                        });
                                    }
                                });
                            } else {
                                p.finish(Ok(()));
                            }
                        });
                    }
                    Err(error) => p.finish(Err(error)),
                }
            },
        );
    }

    fn current(&self, generation: u64) -> bool {
        self.generation.get() == generation
            && self
                .window
                .upgrade()
                .is_some_and(|window| window.is_visible())
    }

    fn finish(&self, result: Result<(), Failure>) {
        if let Err(error) = &result {
            self.status.set_text(message(Some(error), self.lang));
            self.diff.error(message(Some(error), self.lang));
        }
        self.set_busy(false);
        let first = self.first.borrow_mut().take();
        if let Some(first) = first {
            first(result);
        }
    }

    pub fn first_position(&self) -> Option<model::Position> {
        self.package.manifest.position(0)
    }

    pub fn fail(&self, error: Option<&Failure>) {
        self.first.borrow_mut().take();
        self.generation.set(self.generation.get() + 1);
        self.cancel.borrow().cancel();
        self.status.set_text(message(error, self.lang));
        self.diff.error(message(error, self.lang));
        self.set_busy(false);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.cancel.get_mut().cancel();
        self.diff.close();
    }
}
