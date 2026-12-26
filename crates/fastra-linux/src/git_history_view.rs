//! Historische Objekte bleiben rein lesend; keine Übernahme in Editor oder Arbeitsbaum.
use super::{git_view as support, project_view, Language, Ui};
use gtk::{glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::{Rc, Weak},
    sync::Arc,
};
const HISTORY_PAGE_SIZE: usize = 200;

struct State {
    ui: Weak<Ui>,
    window: gtk::Window,
    root: PathBuf,
    repository_identity: Cell<Option<(u64, u64)>>,
    program: PathBuf,
    commits: gtk::DropDown,
    parents: gtk::DropDown,
    files: gtk::DropDown,
    reload: gtk::Button,
    search_text: gtk::Entry,
    search_button: gtk::Button,
    search_result: gtk::Label,
    query: RefCell<Option<String>>,
    match_page: Cell<usize>,
    match_navigation: gtk::Box,
    newer_matches: gtk::Button,
    older_matches: gtk::Button,
    match_scroll: gtk::ScrolledWindow,
    cancel_button: gtk::Button,
    status: gtk::Label,
    graph: gtk::TextView,
    graph_tab: gtk::Label,
    history_surface: gtk::Stack,
    matches: gtk::ListBox,
    history_warning: gtk::Label,
    before: gtk::TextView,
    after: gtk::TextView,
    report: gtk::TextView,
    pages: gtk::Notebook,
    history: RefCell<Option<Arc<fastra_git::History>>>,
    changes: RefCell<Option<Arc<fastra_git::CommitChanges>>>,
    pair: RefCell<Option<fastra_git::HistoricalPair>>,
    changing: Cell<bool>,
    busy: Cell<bool>,
    generation: Cell<u64>,
    cancel: RefCell<fastra_git::Cancellation>,
    diff_cancel: RefCell<fastra_diff::Cancellation>,
    parent_handler: RefCell<Option<glib::SignalHandlerId>>,
    job_selection: Cell<(u32, u32, u32)>,
}
impl Drop for State {
    fn drop(&mut self) {
        self.cancel.get_mut().cancel();
        self.diff_cancel.get_mut().cancel();
        if let (Some(ui), Some(id)) = (self.ui.upgrade(), self.parent_handler.get_mut().take()) {
            ui.window.disconnect(id);
        }
    }
}
fn visible(s: &str) -> String {
    s.chars().flat_map(|c|if c.is_control()&&!matches!(c,'\n'|'\t')||matches!(c,'\u{061c}'|'\u{200e}'|'\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'){c.escape_default().collect::<Vec<_>>()}else{vec![c]}).collect()
}
fn raw_path(bytes: &[u8]) -> String {
    project_view::display(&crate::platform::path(bytes))
}
fn blob_description(blob: &fastra_git::HistoricalBlob, lang: Language) -> String {
    let Some(oid) = &blob.oid else {
        return lang.text("nicht vorhanden", "absent").into();
    };
    if blob.mode == "160000" {
        format!(
            "{oid} · {}",
            lang.text("Gitlink; kein Blob gelesen", "Gitlink; no blob read")
        )
    } else {
        format!("{oid} · {} · {} B", blob.mode, blob.bytes.len())
    }
}
fn policy() -> fastra_git::Policy {
    fastra_git::Policy {
        stdout_bytes: 2 * 1024 * 1024,
        stderr_bytes: 64 * 1024,
        timeout: std::time::Duration::from_secs(15),
        ..Default::default()
    }
}
fn search_failure(error: fastra_git::Error, lang: Language) -> String {
    use fastra_git::Error;
    match error {
        Error::TimedOut(_) => lang
            .text(
                "Die Verlaufssuche hat nach 15 Sekunden abgebrochen. Schränke den Suchtext ein.",
                "History search stopped after 15 seconds. Narrow the search text.",
            )
            .into(),
        Error::OutputLimit(output) if output.stdout_truncated => lang
            .text(
                "Die Verlaufssuche überschreitet 2 MiB Git-Ausgabe. Schränke den Suchtext ein.",
                "History search exceeded 2 MiB of Git output. Narrow the search text.",
            )
            .into(),
        Error::OutputLimit(_) => lang
            .text(
                "Die Verlaufssuche überschreitet 64 KiB Git-Diagnosen. Prüfe das Repository.",
                "History search exceeded 64 KiB of Git diagnostics. Check the repository.",
            )
            .into(),
        Error::InvalidInput("history search text") => lang
            .text(
                "Die Verlaufssuche unterstützt Suchtext bis 4.096 UTF-8-Bytes ohne Nullzeichen.",
                "History search accepts up to 4,096 UTF-8 bytes without null characters.",
            )
            .into(),
        other => failure(other, lang),
    }
}
fn failure(e: fastra_git::Error, lang: Language) -> String {
    match e {
        fastra_git::Error::GitFailed(o)
        | fastra_git::Error::NotRepository(o)
        | fastra_git::Error::Cancelled(o)
        | fastra_git::Error::TimedOut(o)
        | fastra_git::Error::OutputLimit(o) => format!(
            "{} {:?}\n{}\n{}",
            lang.text(
                "Git-Aufruf beendet; keine vollständige Ansicht",
                "Git call ended; no complete view"
            ),
            o.exit_code,
            visible(&support::bytes(&o.stderr)),
            visible(&support::bytes(&o.stdout))
        ),
        fastra_git::Error::HistoricalBlobTooLarge { actual_bytes, maximum_bytes } => {
            lang.text(
                "Eine gewählte Dateifassung enthält {actual} Byte. Der historische Vergleich unterstützt bis zu {maximum} Byte je Fassung.",
                "One selected file version contains {actual} bytes. The historical comparison supports up to {maximum} bytes per version.",
            )
            .replace("{actual}", &actual_bytes.to_string())
            .replace("{maximum}", &maximum_bytes.to_string())
        }
        other => format!(
            "{}: {other}",
            lang.text("Historie nicht verfügbar", "History unavailable")
        ),
    }
}
fn comparison_failure(error: fastra_diff::Error, lang: Language) -> String {
    match error {
        fastra_diff::Error::Limit("diff work") => lang.text(
            "Die beiden Dateifassungen liegen innerhalb der Größenbeschränkung. Ihre Textdifferenz überschreitet das Rechenbudget des historischen Vergleichs.",
            "Both file versions are within the size limit. Their text difference exceeds the historical comparison's processing budget.",
        ).into(),
        fastra_diff::Error::Limit("line count") => lang.text(
            "Der historische Vergleich unterstützt höchstens 50.000 Zeilen je Dateifassung.",
            "History comparison supports up to 50,000 lines per file version.",
        ).into(),
        fastra_diff::Error::Limit("diff report bytes") => lang.text(
            "Der Differenzbericht überschreitet die Grenze von 2 MiB.",
            "The difference report exceeds the 2 MiB limit.",
        ).into(),
        fastra_diff::Error::Limit(_) => lang.text(
            "Der historische Vergleich hat seine Darstellungsgrenze erreicht.",
            "The historical comparison reached its display limit.",
        ).into(),
        other => other.to_string(),
    }
}
fn commit_labels(commits: &[fastra_git::Commit]) -> Vec<String> {
    commits
        .iter()
        .map(|commit| {
            format!(
                "{} · {} · {}",
                &commit.oid[..12],
                visible(&commit.date),
                visible(&commit.subject)
            )
        })
        .collect()
}
fn choices(drop: &gtk::DropDown, items: &[String]) {
    let model = gtk::StringList::new(&items.iter().map(String::as_str).collect::<Vec<_>>());
    drop.set_model(Some(&model));
    drop.set_selected(if items.is_empty() {
        gtk::INVALID_LIST_POSITION
    } else {
        0
    });
}
impl State {
    fn error(&self, text: &str) {
        self.pair.borrow_mut().take();
        self.before.buffer().set_text("");
        self.after.buffer().set_text("");
        self.report.buffer().set_text(text);
        self.pages.set_current_page(Some(2));
        self.status.set_text(self.lang().text(
            "Keine vollständige Ansicht. Vollständige Diagnose im Reiter Differenzblöcke.",
            "No complete view. Full diagnostic in the Difference blocks tab.",
        ));
    }
    fn lang(&self) -> Language {
        self.ui.upgrade().map_or(Language(false), |u| u.lang)
    }
    fn current(&self) -> bool {
        self.window.is_visible() && self.ui.upgrade().is_some_and(|u| u.window.is_visible())
    }
    fn busy(&self, value: bool) {
        self.busy.set(value);
        for w in [&self.commits, &self.parents, &self.files] {
            w.set_sensitive(!value);
        }
        self.reload.set_sensitive(!value);
        self.search_text.set_sensitive(!value);
        self.search_button.set_sensitive(!value);
        self.matches.set_sensitive(!value);
        self.match_navigation.set_sensitive(!value);
        self.cancel_button.set_sensitive(value);
    }
    fn stop(&self) {
        self.cancel.borrow().cancel();
        self.diff_cancel.borrow().cancel();
    }
    fn job(&self) -> Option<(u64, fastra_git::Cancellation, fastra_diff::Cancellation)> {
        if self.busy.get() || !self.current() {
            return None;
        }
        self.stop();
        let cancel = fastra_git::Cancellation::default();
        let diff = fastra_diff::Cancellation::default();
        *self.cancel.borrow_mut() = cancel.clone();
        *self.diff_cancel.borrow_mut() = diff.clone();
        let id = self.generation.get().wrapping_add(1);
        self.generation.set(id);
        self.job_selection.set((
            self.commits.selected(),
            self.parents.selected(),
            self.files.selected(),
        ));
        self.busy(true);
        self.status.set_text(
            self.lang()
                .text("Git-Objekte werden gelesen …", "Reading Git objects …"),
        );
        Some((id, cancel, diff))
    }
    fn completed(&self, id: u64) -> bool {
        if self.generation.get() != id {
            return false;
        }
        self.busy(false);
        self.current()
            && !self.cancel.borrow().is_cancelled()
            && self.job_selection.get()
                == (
                    self.commits.selected(),
                    self.parents.selected(),
                    self.files.selected(),
                )
    }
    fn clear_match_rows(&self) {
        while let Some(row) = self.matches.first_child() {
            self.matches.remove(&row);
        }
    }

    fn set_match_page(self: &Rc<Self>, page: usize, history: &fastra_git::History) {
        let start = page * HISTORY_PAGE_SIZE;
        let count = history.commits.len();
        let end = (start + HISTORY_PAGE_SIZE).min(count);
        let Some(commits) = history.commits.get(start..end) else {
            return;
        };
        let labels = commit_labels(commits);
        self.match_page.set(page);
        self.changing.set(true);
        choices(&self.commits, &labels);
        choices(&self.parents, &[]);
        choices(&self.files, &[]);
        self.changing.set(false);
        self.clear_match_rows();
        for label in &labels {
            let item = support::label(label);
            item.set_margin_start(8);
            item.set_margin_end(8);
            item.set_margin_top(4);
            item.set_margin_bottom(4);
            self.matches.append(&item);
        }
        self.match_scroll.vadjustment().set_value(0.0);
        let lang = self.lang();
        let paged = count > HISTORY_PAGE_SIZE;
        let title = lang.text("Passende Commits", "Matching commits");
        let message = if count == 0 {
            lang.text(
                "Keine Commits ändern die Anzahl der Vorkommen.",
                "No commits change the number of occurrences.",
            )
            .to_owned()
        } else if paged {
            let of = lang.text("von", "of");
            let suffix = if history.has_more { "+" } else { "" };
            format!("{title} · {}–{end} {of} {count}{suffix}", start + 1)
        } else {
            format!("{title} · {count}")
        };
        let query = self.query.borrow();
        let bound_query = visible(query.as_deref().unwrap_or_default());
        self.search_result.set_tooltip_text(Some(&bound_query));
        let excerpt = bound_query.chars().take(70).collect::<String>();
        let suffix = if excerpt.len() < bound_query.len() {
            "…"
        } else {
            ""
        };
        self.search_result
            .set_text(&format!("{message} · «{excerpt}{suffix}»"));
        self.search_result.set_visible(true);
        self.match_navigation.set_visible(paged);
        self.newer_matches.set_sensitive(page > 0);
        self.older_matches.set_sensitive(end < count);
        self.pages.set_current_page(Some(0));
        self.commit();
    }

    fn move_match_page(self: &Rc<Self>, next: bool) {
        if self.busy.get() || !self.current() {
            return;
        }
        let Some(history) = self
            .history
            .borrow()
            .clone()
            .filter(|history| history.graph.is_none())
        else {
            return;
        };
        let page = self.match_page.get();
        let destination = if next {
            ((page + 1) * HISTORY_PAGE_SIZE < history.commits.len()).then_some(page + 1)
        } else {
            page.checked_sub(1)
        };
        if let Some(page) = destination {
            self.set_match_page(page, &history);
        }
    }

    fn selected_commit_index(&self) -> Option<usize> {
        let index = self.commits.selected();
        (index != gtk::INVALID_LIST_POSITION)
            .then(|| self.match_page.get() * HISTORY_PAGE_SIZE + index as usize)
    }

    fn load(self: &Rc<Self>, query: Option<String>) {
        let Some((id, cancel, _)) = self.job() else {
            return;
        };
        *self.query.borrow_mut() = query.clone();
        self.history.borrow_mut().take();
        self.changes.borrow_mut().take();
        self.pair.borrow_mut().take();
        self.search_result.set_visible(false);
        self.match_navigation.set_visible(false);
        self.match_page.set(0);
        self.changing.set(true);
        for dropdown in [&self.commits, &self.parents, &self.files] {
            choices(dropdown, &[]);
        }
        self.changing.set(false);
        self.job_selection.set((
            gtk::INVALID_LIST_POSITION,
            gtk::INVALID_LIST_POSITION,
            gtk::INVALID_LIST_POSITION,
        ));
        for view in [&self.graph, &self.before, &self.after, &self.report] {
            view.buffer().set_text("");
        }
        self.clear_match_rows();
        self.history_warning.set_visible(false);
        let root = self.root.clone();
        let program = self.program.clone();
        let lang = self.lang();
        let is_search = query.is_some();
        let weak = Rc::downgrade(self);
        support::background(
            move || {
                let repo = fastra_git::Git::new(program)
                    .and_then(|g| g.discover(&root, policy(), &cancel))
                    .map_err(|e| failure(e, lang))?;
                let identity = repo.operation_identity().map_err(|e| failure(e, lang))?;
                let history = match query {
                    Some(text) => repo.search_history(
                        &text,
                        fastra_git::MAX_HISTORY_SEARCH_MATCHES,
                        policy(),
                        &cancel,
                    ),
                    None => repo.history(200, policy(), &cancel),
                }
                .map_err(|e| {
                    if is_search {
                        search_failure(e, lang)
                    } else {
                        failure(e, lang)
                    }
                })?;
                Ok((identity, history))
            },
            move |result| {
                let Some(s) = weak.upgrade() else { return };
                if !s.completed(id) {
                    return;
                }
                match result {
                    Ok((identity, history)) => {
                        s.repository_identity.set(Some(identity));
                        s.changing.set(true);
                        let warnings = visible(&support::bytes(&history.metadata_output.stderr));
                        if let Some(graph) = &history.graph {
                            choices(&s.commits, &commit_labels(&history.commits));
                            s.graph.buffer().set_text(&format!(
                                "{}\n{}\n{warnings}",
                                visible(&support::bytes(&graph.stdout)),
                                visible(&support::bytes(&graph.stderr)),
                            ));
                        } else {
                            let mut warnings = warnings;
                            if history.has_more {
                                if !warnings.is_empty() {
                                    warnings.push('\n');
                                }
                                warnings.push_str(lang.text(
                                    "Nur die ersten 2.000 Treffer sind verfügbar. Schränke den Suchtext für weitere Treffer ein.",
                                    "Only the first 2,000 matches are available. Narrow the search text to reach more matches.",
                                ));
                            }
                            s.history_warning.set_text(&warnings);
                            s.history_warning.set_visible(!warnings.is_empty());
                        }
                        s.history_surface.set_visible_child_name(if is_search {
                            "matches"
                        } else {
                            "graph"
                        });
                        s.graph_tab.set_text(if is_search {
                            lang.text("Trefferliste", "Matching commits")
                        } else {
                            lang.text("Git-Graph", "Git graph")
                        });
                        s.status.set_text("");
                        let history = Arc::new(history);
                        *s.history.borrow_mut() = Some(history.clone());
                        s.changing.set(false);
                        if is_search {
                            s.set_match_page(0, &history);
                        } else {
                            s.pages.set_current_page(Some(0));
                            s.commit();
                        }
                    }
                    Err(e) => {
                        s.error(&e);
                        if is_search {
                            s.status.set_text(e.lines().next().unwrap_or(&e));
                        }
                    }
                }
            },
        );
    }
    fn commit(self: &Rc<Self>) {
        if self.changing.get() {
            return;
        }
        let Some(history) = self.history.borrow().clone() else {
            return;
        };
        let Some(commit) = self
            .selected_commit_index()
            .and_then(|index| history.commits.get(index))
        else {
            return;
        };
        self.changing.set(true);
        choices(
            &self.parents,
            &if commit.parents.is_empty() {
                vec![self
                    .lang()
                    .text(
                        "Root-Commit · leere Vorgängerseite",
                        "Root commit · empty previous side",
                    )
                    .into()]
            } else {
                commit
                    .parents
                    .iter()
                    .enumerate()
                    .map(|(i, p)| format!("{} · {}", i + 1, p))
                    .collect()
            },
        );
        self.changing.set(false);
        self.change();
    }
    fn change(self: &Rc<Self>) {
        if self.changing.get() {
            return;
        }
        let Some(history) = self.history.borrow().clone() else {
            return;
        };
        let Some(index) = self
            .selected_commit_index()
            .filter(|&index| index < history.commits.len())
        else {
            return;
        };
        let parent = self.parents.selected() as usize;
        let Some((id, cancel, _)) = self.job() else {
            return;
        };
        self.pair.borrow_mut().take();
        self.before.buffer().set_text("");
        self.after.buffer().set_text("");
        self.report.buffer().set_text("");
        self.changes.borrow_mut().take();
        let lang = self.lang();
        let weak = Rc::downgrade(self);
        support::background(
            move || {
                history
                    .commit_changes(index, parent, policy(), &cancel)
                    .map_err(|e| failure(e, lang))
            },
            move |result| {
                let Some(s) = weak.upgrade() else { return };
                if !s.completed(id) {
                    return;
                }
                match result {
                    Ok(changes) => {
                        s.changing.set(true);
                        choices(
                            &s.files,
                            &changes
                                .changes()
                                .iter()
                                .map(|c| {
                                    format!(
                                        "{} · {} → {}",
                                        c.status,
                                        raw_path(c.old_path.bytes()),
                                        raw_path(c.new_path.bytes())
                                    )
                                })
                                .collect::<Vec<_>>(),
                        );
                        s.changing.set(false);
                        s.status.set_text(&format!(
                            "{} · {} {}\n{}",
                            changes.commit.oid,
                            changes.changes().len(),
                            s.lang().text(
                                "geänderte Pfade · nur historische Objekte",
                                "changed paths · historical objects only"
                            ),
                            visible(&support::bytes(&changes.output.stderr))
                        ));
                        *s.changes.borrow_mut() = Some(Arc::new(changes));
                    }
                    Err(e) => s.error(&e),
                }
            },
        );
    }
    fn file(self: &Rc<Self>) {
        if self.changing.get() {
            return;
        }
        let Some(changes) = self.changes.borrow().clone() else {
            return;
        };
        let selected = self.files.selected() as usize;
        if changes.changes().get(selected).is_none() {
            return;
        }
        let Some((id, cancel, diff_cancel)) = self.job() else {
            return;
        };
        self.pair.borrow_mut().take();
        self.before.buffer().set_text("");
        self.after.buffer().set_text("");
        self.report.buffer().set_text("");
        let lang = self.lang();
        let weak = Rc::downgrade(self);
        support::background(
            move || {
                let pair = changes
                    .pair(selected, policy(), &cancel)
                    .map_err(|e| failure(e, lang))?;
                let report = if let (Some(a), Some(b)) = (pair.before.text(), pair.after.text()) {
                    let comparison = fastra_diff::Comparison::compare(
                        fastra_diff::TextSnapshot {
                            document_id: pair.before.oid.clone().unwrap_or_else(|| "absent".into()),
                            revision: 0,
                            text: a.into(),
                        },
                        fastra_diff::TextSnapshot {
                            document_id: pair.after.oid.clone().unwrap_or_else(|| "absent".into()),
                            revision: 0,
                            text: b.into(),
                        },
                        id,
                        Default::default(),
                        fastra_diff::Limits {
                            max_text_bytes: 1024 * 1024,
                            max_lines: 50000,
                            max_report_bytes: 2 * 1024 * 1024,
                            max_memory_bytes: 64 * 1024 * 1024,
                            max_work: 5000000,
                            ..Default::default()
                        },
                        &diff_cancel,
                    )
                    .map_err(|error| comparison_failure(error, lang))?;
                    comparison
                        .report("parent blob", "commit blob", &diff_cancel)
                        .map_err(|error| comparison_failure(error, lang))?
                } else {
                    lang.text("Nichttextuelles Objekt: Binärdaten, ungültiges UTF-8, Symlink oder Submodul. Keine Textdifferenz vorgetäuscht.","Non-text object: binary data, invalid UTF-8, symlink or submodule. No text difference claimed.").into()
                };
                let report = format!(
                    "Commit: {}\nParent: {:?}\nAuthor: {}\nDate: {}\nSubject: {}\n{}\n{}",
                    changes.commit.oid,
                    changes.parent,
                    visible(&changes.commit.author),
                    visible(&changes.commit.date),
                    visible(&changes.commit.subject),
                    report,
                    pair.warnings
                        .iter()
                        .map(|w| visible(&support::bytes(w)))
                        .collect::<Vec<_>>()
                        .join("\n")
                );
                if report.len() > 2 * 1024 * 1024 {
                    return Err(lang
                        .text(
                            "Vollständiger Bericht überschreitet 2 MiB.",
                            "Complete report exceeds 2 MiB.",
                        )
                        .into());
                }
                Ok((pair, report))
            },
            move |result| {
                let Some(s) = weak.upgrade() else { return };
                if !s.completed(id) {
                    return;
                }
                match result {
                    Ok((pair, report)) => {
                        for (view, blob) in [(&s.before, &pair.before), (&s.after, &pair.after)] {
                            view.buffer().set_text(blob.text().unwrap_or(""));
                        }
                        s.report.buffer().set_text(&report);
                        s.status.set_text(&format!(
                            "{}: {}\n{}: {}",
                            s.lang().text("Vorher", "Before"),
                            blob_description(&pair.before, s.lang()),
                            s.lang().text("Nachher", "After"),
                            blob_description(&pair.after, s.lang())
                        ));
                        *s.pair.borrow_mut() = Some(pair);
                        s.pages.set_current_page(Some(1));
                    }
                    Err(e) => {
                        s.pair.borrow_mut().take();
                        s.before.buffer().set_text("");
                        s.after.buffer().set_text("");
                        s.report.buffer().set_text("");
                        s.error(&e);
                    }
                }
            },
        );
    }
}
pub(super) fn open(ui: &Rc<Ui>, program: PathBuf, root_path: PathBuf) {
    if !ui.window.is_visible() {
        return;
    }
    let lang = ui.lang;
    let window = support::window(
        ui,
        lang.text(
            "Git · Historie und Objektvergleich",
            "Git · History and object comparison",
        ),
        false,
    );
    window.set_default_size(960, 780);
    let root = support::column();
    root.append(&support::label(lang.text("Nur lokale Historie. Keine Dateien, Index oder Referenzen werden geändert. Bis 200 Commits im Graphen, 2.000 Suchtreffer und 2.000 Pfade pro Vergleich. Je Blob 1 MiB. Merge-Eltern ausdrücklich wählen. Kein Transfer in den Editor.","Local history only. No files, index or references are changed. Up to 200 commits in the graph, 2,000 search matches and 2,000 paths per comparison. 1 MiB per blob. Choose merge parents explicitly. No transfer to editor.")));
    let path = support::label(&project_view::display(&root_path));
    path.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    path.set_max_width_chars(80);
    root.append(&path);
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let reload = gtk::Button::with_label(lang.text("Historie neu lesen", "Reload history"));
    let cancel_button = gtk::Button::with_label(lang.text("Abbrechen", "Cancel"));
    actions.append(&reload);
    actions.append(&cancel_button);
    root.append(&actions);
    let search_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let search_text = gtk::Entry::builder()
        .hexpand(true)
        .placeholder_text(lang.text("Wörtlicher Suchtext", "Literal search text"))
        .build();
    search_text.update_property(&[gtk::accessible::Property::Label(
        lang.text("Text für die Git-Verlaufssuche", "Git history search text"),
    )]);
    let search_button = gtk::Button::with_label(lang.text("Verlauf durchsuchen", "Search history"));
    let search_rule = lang.text(
        "Git prüft die Commits ab HEAD auf Änderungen der Anzahl dieses Textes pro Datei.",
        "Git checks commits reachable from HEAD for changes in the number of occurrences per file.",
    );
    search_text.set_tooltip_text(Some(search_rule));
    search_button.set_tooltip_text(Some(search_rule));
    search_row.append(&search_text);
    search_row.append(&search_button);
    root.append(&search_row);
    let search_result = support::label("");
    search_result.set_visible(false);
    root.append(&search_result);
    let match_navigation = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let newer_matches = gtk::Button::with_label(lang.text("Neuere Treffer", "Newer matches"));
    let older_matches = gtk::Button::with_label(lang.text("Ältere Treffer", "Older matches"));
    match_navigation.append(&newer_matches);
    match_navigation.append(&older_matches);
    match_navigation.set_visible(false);
    root.append(&match_navigation);
    let commits = support::file_dropdown();
    let parents = support::file_dropdown();
    let files = support::file_dropdown();
    for (title, drop) in [
        (lang.text("Commit", "Commit"), &commits),
        (
            lang.text("Vergleichselternteil", "Comparison parent"),
            &parents,
        ),
        (
            lang.text(
                "Geänderter Pfad · anklicken, dann Paar lesen",
                "Changed path · select, then read pair",
            ),
            &files,
        ),
    ] {
        root.append(&support::label(title));
        root.append(drop);
    }
    let read =
        gtk::Button::with_label(lang.text("Gewähltes Dateipaar lesen", "Read selected file pair"));
    root.append(&read);
    let status = support::label("");
    status.set_max_width_chars(90);
    status.set_lines(4);
    status.set_ellipsize(gtk::pango::EllipsizeMode::End);
    status.set_selectable(true);
    root.append(&status);
    let pages = gtk::Notebook::new();
    pages.set_vexpand(true);
    let graph = support::output();
    let graph_tab = gtk::Label::new(Some(lang.text("Git-Graph", "Git graph")));
    let history_surface = gtk::Stack::new();
    history_surface.add_named(&support::scroll(&graph), Some("graph"));
    let matching = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let matches = gtk::ListBox::new();
    matches.set_selection_mode(gtk::SelectionMode::None);
    matches.set_activate_on_single_click(true);
    let history_warning = support::label("");
    history_warning.set_visible(false);
    matching.append(&history_warning);
    matching.append(&matches);
    let match_scroll = support::scroll(&matching);
    history_surface.add_named(&match_scroll, Some("matches"));
    pages.append_page(&history_surface, Some(&graph_tab));
    let before = support::output();
    let after = support::output();
    let pair = gtk::Paned::new(gtk::Orientation::Horizontal);
    pair.set_start_child(Some(&support::scroll(&before)));
    pair.set_end_child(Some(&support::scroll(&after)));
    pair.add_tick_callback(|pane, _| {
        if pane.width() > 0 {
            pane.set_position(pane.width() / 2);
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
    pages.append_page(
        &pair,
        Some(&gtk::Label::new(Some(
            lang.text("Vorher / Nachher", "Before / After"),
        ))),
    );
    let report = support::output();
    pages.append_page(
        &support::scroll(&report),
        Some(&gtk::Label::new(Some(
            lang.text("Differenzblöcke", "Difference blocks"),
        ))),
    );
    root.append(&pages);
    window.set_child(Some(&root));
    let s = Rc::new(State {
        ui: Rc::downgrade(ui),
        window: window.clone(),
        root: root_path,
        repository_identity: Cell::new(None),
        program,
        commits,
        parents,
        files,
        reload: reload.clone(),
        search_text: search_text.clone(),
        search_button: search_button.clone(),
        search_result,
        query: RefCell::new(None),
        match_page: Cell::new(0),
        match_navigation,
        newer_matches: newer_matches.clone(),
        older_matches: older_matches.clone(),
        match_scroll,
        cancel_button: cancel_button.clone(),
        status,
        graph,
        graph_tab,
        history_surface,
        matches,
        history_warning,
        before,
        after,
        report,
        pages,
        history: RefCell::new(None),
        changes: RefCell::new(None),
        pair: RefCell::new(None),
        changing: Cell::new(false),
        busy: Cell::new(false),
        generation: Cell::new(0),
        cancel: RefCell::new(Default::default()),
        diff_cancel: RefCell::new(Default::default()),
        parent_handler: RefCell::new(None),
        job_selection: Cell::new((0, 0, 0)),
    });
    for (drop, action) in [(&s.commits, 0), (&s.parents, 1)] {
        let weak = Rc::downgrade(&s);
        drop.connect_selected_notify(move |_| {
            if let Some(s) = weak.upgrade() {
                if action == 0 {
                    s.commit();
                } else {
                    s.change();
                }
            }
        });
    }
    for (button, next) in [(&newer_matches, false), (&older_matches, true)] {
        let weak = Rc::downgrade(&s);
        button.connect_clicked(move |_| {
            if let Some(s) = weak.upgrade() {
                s.move_match_page(next);
            }
        });
    }
    let weak = Rc::downgrade(&s);
    s.matches.connect_row_activated(move |_, row| {
        if let Some(s) = weak.upgrade() {
            s.commits.set_selected(row.index() as u32);
        }
    });
    let weak = Rc::downgrade(&s);
    s.files.connect_selected_notify(move |_| {
        if let Some(s) = weak.upgrade() {
            if !s.changing.get() {
                s.stop();
                s.pair.borrow_mut().take();
                s.before.buffer().set_text("");
                s.after.buffer().set_text("");
                s.report.buffer().set_text("");
                s.status.set_text(s.lang().text(
                    "Dateiauswahl geändert. Gewähltes Paar ausdrücklich lesen.",
                    "File selection changed. Explicitly read the selected pair.",
                ));
            }
        }
    });
    let weak = Rc::downgrade(&s);
    read.connect_clicked(move |_| {
        if let Some(s) = weak.upgrade() {
            s.file();
        }
    });
    let weak = Rc::downgrade(&s);
    reload.connect_clicked(move |_| {
        if let Some(s) = weak.upgrade() {
            s.search_text.set_text("");
            s.load(None);
        }
    });
    let weak = Rc::downgrade(&s);
    search_button.connect_clicked(move |_| {
        let Some(s) = weak.upgrade() else { return };
        let query = s.search_text.text();
        if query.is_empty() || query.len() > 4096 {
            s.status.set_text(s.lang().text(
                "Gib einen Suchtext mit 1 bis 4.096 UTF-8-Bytes ein.",
                "Enter a search term of 1 to 4,096 UTF-8 bytes.",
            ));
        } else {
            s.load(Some(query.to_string()));
        }
    });
    let button = search_button.downgrade();
    search_text.connect_activate(move |_| {
        if let Some(button) = button.upgrade() {
            button.emit_clicked();
        }
    });
    let weak = Rc::downgrade(&s);
    cancel_button.connect_clicked(move |_| {
        if let Some(s) = weak.upgrade() {
            s.stop();
            s.status.set_text(s.lang().text(
                "Abbruch angefordert; keine alten Teilansichten werden übernommen.",
                "Cancellation requested; no stale partial view will be adopted.",
            ));
        }
    });
    let weak = Rc::downgrade(&s);
    *s.parent_handler.borrow_mut() = Some(ui.window.connect_visible_notify(move |w| {
        if !w.is_visible() {
            if let Some(s) = weak.upgrade() {
                s.stop();
                s.window.close();
            }
        }
    }));
    let weak = Rc::downgrade(&s);
    super::git_fetch::observe(&window, move |root, identity| {
        if let Some(s) = weak.upgrade() {
            if s.repository_identity.get() == Some(identity) || s.root.starts_with(root) {
                s.stop();
                s.busy(false);
                let query = s.query.borrow().clone();
                s.load(query);
            }
        }
    });
    support::hold(&window, s.clone(), State::stop);
    window.present();
    s.load(None);
    #[cfg(all(debug_assertions, unix))]
    if std::env::var_os("FASTRA_GIT_HISTORY_SELFTEST").is_some() {
        gui_test::run(s);
    }
}
#[cfg(all(debug_assertions, unix))]
mod gui_test;

#[cfg(all(debug_assertions, unix))]
pub(super) fn selftest(ui: Rc<Ui>) {
    gui_test::start(ui);
}
