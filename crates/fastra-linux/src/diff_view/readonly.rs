use super::*;
#[cfg(debug_assertions)]
thread_local! { static LAST: RefCell<Weak<ReadOnly>> = const { RefCell::new(Weak::new()) }; }
#[cfg(debug_assertions)]
mod selftest;

pub(crate) struct ReadOnlyData {
    presentation: presentation::Presentation,
    report: Arc<str>,
    sources: Vec<PathBuf>,
    identities: Vec<fastra_io::FileIdentity>,
}
impl ReadOnlyData {
    pub fn prepare(
        comparison: &fastra_diff::Comparison,
        paths: [Option<PathBuf>; 2],
        identities: Vec<fastra_io::FileIdentity>,
        names: &[String; 2],
        lang: Language,
        cancel: &fastra_diff::Cancellation,
    ) -> Result<Self, String> {
        let presentation = presentation::Presentation::build(comparison, cancel)?;
        let report = export::report(comparison, names, &paths, [true; 2], None, lang, cancel)?;
        Ok(Self {
            presentation,
            report: report.into(),
            sources: paths.into_iter().flatten().collect(),
            identities,
        })
    }
    pub fn prepare_external_changes(
        comparison: &fastra_diff::Comparison,
        paths: [Option<PathBuf>; 2],
        identities: Vec<fastra_io::FileIdentity>,
        names: &[String; 2],
        lang: Language,
        cancel: &fastra_diff::Cancellation,
    ) -> Result<(Self, Vec<std::ops::Range<usize>>), String> {
        if comparison.byte_identical() {
            return Err(lang.text(
                "Der gelesene Text ist gleich, die gespeicherten Bytes unterscheiden sich. Ein Textvergleich kann etwa eine Änderung der Kodierung oder Byte-Reihenfolge-Markierung nicht darstellen.",
                "The decoded text is the same and the stored bytes differ. A text comparison cannot show changes such as a different encoding or byte order mark.",
            ).into());
        }
        let annotations = annotations::Annotations::build(comparison, cancel).map_err(|error| match error {
            fastra_diff::Error::Limit("annotation bytes") => lang.text(
                "Mit den Markierungen überschreitet der Vergleich 32 MiB je Spalte. Vergleiche kleinere Abschnitte.",
                "With annotations, the comparison exceeds 32 MiB per column. Compare smaller sections.",
            ).into(),
            error => diff_error(lang, error),
        })?;
        let presentation = presentation::Presentation::build_annotated(comparison, &annotations, cancel)?;
        let report = export::report(comparison, names, &paths, [true; 2], Some(&annotations), lang, cancel)?;
        Ok((Self {
            presentation,
            report: report.into(),
            sources: paths.into_iter().flatten().collect(),
            identities,
        }, annotations.blocks))
    }
    pub fn prepare_review(
        comparison: &fastra_diff::Comparison,
        cancel: &fastra_diff::Cancellation,
    ) -> Result<Self, String> {
        Ok(Self {
            presentation: presentation::Presentation::build_review(comparison, cancel)?,
            report: Arc::from(""),
            sources: Vec::new(),
            identities: Vec::new(),
        })
    }
}
pub(crate) struct ReadOnly {
    pub root: gtk::Box,
    view: Rc<view::View>,
    window: glib::WeakRef<gtk::Window>,
    report: RefCell<Option<Report>>,
    closed: Cell<bool>,
    exportable: bool,
    lang: Language,
}
struct Report {
    text: Arc<str>,
    sources: Vec<PathBuf>,
    identities: Vec<fastra_io::FileIdentity>,
}
impl ReadOnly {
    #[cfg(debug_assertions)]
    pub(crate) fn start_test(app: &gtk::Application) {
        selftest::start(app);
    }
    pub fn new(window: &impl IsA<gtk::Window>, names: &[String; 2], lang: Language) -> Rc<Self> {
        Self::configure(window, names, lang, true)
    }
    pub fn new_review(
        window: &impl IsA<gtk::Window>,
        names: &[String; 2],
        lang: Language,
    ) -> Rc<Self> {
        Self::configure(window, names, lang, false)
    }
    fn configure(
        window: &impl IsA<gtk::Window>,
        names: &[String; 2],
        lang: Language,
        exportable: bool,
    ) -> Rc<Self> {
        let view = if exportable {
            view::View::new(lang, window)
        } else {
            view::View::new_review(lang, window)
        };
        view.show_transfer_controls(false);
        view.export.set_sensitive(false);
        view.export.set_visible(exportable);
        for (label, name) in view.names.iter().zip(names) {
            label.set_text(name);
            label.set_tooltip_text(Some(name));
        }
        let this = Rc::new(Self {
            root: view.root.clone(),
            view,
            window: window.as_ref().downgrade(),
            report: RefCell::new(None),
            closed: Cell::new(false),
            exportable,
            lang,
        });
        #[cfg(debug_assertions)]
        LAST.with(|last| *last.borrow_mut() = Rc::downgrade(&this));
        this.view.loading(lang);
        let weak = Rc::downgrade(&this);
        this.view.export.connect_clicked(move |_| {
            let Some(this) = weak.upgrade().filter(|this| !this.closed.get()) else {
                return;
            };
            let Some(window) = this.window.upgrade() else {
                return;
            };
            let Some((report, sources, identities)) = this.report.borrow().as_ref().map(|report| {
                (
                    report.text.clone(),
                    report.sources.clone(),
                    report.identities.clone(),
                )
            }) else {
                return;
            };
            let weak = Rc::downgrade(&this);
            export::prompt(
                &window,
                report,
                sources,
                identities,
                this.lang,
                move |message| {
                    if let Some(this) = weak.upgrade().filter(|this| !this.closed.get()) {
                        this.view.error(&message);
                    }
                },
            );
        });
        if exportable {
            let weak = Rc::downgrade(&this);
            preferences::submit_window(window, None, move |result| {
                if let (Err(error), Some(this)) =
                    (result, weak.upgrade().filter(|this| !this.closed.get()))
                {
                    this.view.error(&preferences::message(lang, &error));
                }
            });
        }
        this
    }
    pub fn install(self: &Rc<Self>, data: ReadOnlyData) {
        self.install_with(data, || {});
    }
    pub(crate) fn install_with(
        self: &Rc<Self>,
        data: ReadOnlyData,
        ready: impl FnOnce() + 'static,
    ) {
        if self.closed.get() {
            return;
        }
        let labels = data.presentation.labels(self.lang);
        *self.report.borrow_mut() = Some(Report {
            text: data.report,
            sources: data.sources,
            identities: data.identities,
        });
        let weak = Rc::downgrade(self);
        self.view
            .install(data.presentation, labels, self.lang, move || {
                if let Some(this) = weak.upgrade().filter(|this| !this.closed.get()) {
                    this.view.export.set_sensitive(this.exportable);
                    ready();
                }
            });
    }
    pub fn review_loading(&self, names: &[String; 2]) {
        for (label, name) in self.view.names.iter().zip(names) {
            label.set_text(name);
            label.set_tooltip_text(Some(name));
        }
        self.view.loading(self.lang);
    }

    pub fn review_mark(
        self: &Rc<Self>,
        side: usize,
        spans: &[(usize, std::ops::Range<usize>)],
        done: impl FnOnce(bool) + 'static,
    ) {
        let Some(data) = self.view.data.borrow().clone() else {
            done(false);
            return;
        };
        let Some(column) = data.columns.get(side) else {
            done(false);
            return;
        };
        let text = &self.view.texts[side];
        let buffer = text.buffer();
        let tag = buffer
            .tag_table()
            .lookup("commit-review-focus")
            .or_else(|| {
                buffer.create_tag(
                    Some("commit-review-focus"),
                    &[("background", &"#315f94"), ("foreground", &"#ffffff")],
                )
            });
        let Some(tag) = tag else {
            done(false);
            return;
        };
        let mut first = None;
        for (number, span) in spans {
            let Some(line) = column
                .lines
                .iter()
                .find(|line| line.number == Some(*number))
            else {
                done(false);
                return;
            };
            if span.end > line.display.len() {
                done(false);
                return;
            }
            let start = line.display.start + span.start;
            let end = (line.display.start + span.end).max(start + 1);
            let a = buffer.iter_at_offset(start as i32);
            let b = buffer.iter_at_offset(end as i32);
            buffer.apply_tag(&tag, &a, &b);
            first.get_or_insert(start as i32);
        }
        let Some(first) = first else {
            done(false);
            return;
        };
        let weak = Rc::downgrade(self);
        let generation = self.view.render.get();
        let mut done = Some(done);
        let mut tries = 0;
        let mut confirmations = 0;
        let mut geometry = None;
        glib::timeout_add_local(std::time::Duration::from_millis(20), move || {
            let Some(this) = weak
                .upgrade()
                .filter(|this| !this.closed.get() && this.view.render.get() == generation)
            else {
                return glib::ControlFlow::Break;
            };
            let view = &this.view.texts[side];
            let start = view.buffer().iter_at_offset(first);
            let previous = geometry;
            geometry = this.view.reveal_review_position(side, &start, previous);
            tries += 1;
            let mut rect = view.iter_location(&start);
            rect.set_width(rect.width().max(1));
            rect.set_height(rect.height().max(1));
            if geometry.is_some()
                && geometry == previous
                && view.is_mapped()
                && start.has_tag(&tag)
                && rect.intersect(&view.visible_rect()).is_some()
            {
                confirmations += 1;
            } else {
                confirmations = 0;
            }
            if confirmations >= 2 || tries >= 180 {
                if confirmations >= 2 {
                    this.view.select_review_block(start.line() as usize);
                }
                if let Some(done) = done.take() {
                    done(confirmations >= 2);
                }
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
    }

    pub(crate) fn add_block_action(
        &self,
        title: &str,
        action: impl Fn(usize, &gtk::Button) + 'static,
    ) {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        row.set_margin_top(8);
        row.set_margin_start(12);
        let button = gtk::Button::with_label(title);
        row.append(&button);
        self.root.prepend(&row);
        let view = Rc::downgrade(&self.view);
        button.connect_clicked(move |button| {
            let Some(view) = view.upgrade().filter(|view| view.ready.get()) else {
                return;
            };
            let selected = view.selection.selected();
            if selected != gtk::INVALID_LIST_POSITION {
                action(selected as usize, button);
            }
        });
    }
    pub(crate) fn selected_block(&self) -> Option<usize> {
        let index = self.view.selection.selected();
        (self.view.ready.get() && index != gtk::INVALID_LIST_POSITION).then_some(index as usize)
    }

    pub(crate) fn on_block_selection(&self, update: impl Fn() + 'static) {
        self.view.selection.connect_selected_notify(move |_| update());
    }

    pub fn error(&self, error: &str) {
        if !self.closed.get() {
            self.view.error(error);
        }
    }
    pub fn close(&self) {
        self.closed.set(true);
        self.report.borrow_mut().take();
        self.view.cancel_render();
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use fastra_diff::{Cancellation, Comparison, TextSnapshot};

    #[test]
    fn external_report_contains_the_same_exact_blocks_as_the_preview() {
        let cancel = Cancellation::default();
        let snapshot = |text: &str| TextSnapshot {
            document_id: "review".into(),
            revision: 0,
            text: text.into(),
        };
        let comparison = Comparison::compare(
            snapshot("intro\nline ending\nanchor A\nCafé\nanchor B\nold\n"),
            snapshot("intro\nline ending\r\nanchor A\nCafe\u{301}\nanchor B\nnew\n"),
            0, Default::default(), Default::default(), &cancel,
        ).unwrap();
        assert_eq!(comparison.blocks().len(), 1);
        let (data, blocks) = ReadOnlyData::prepare_external_changes(
            &comparison, [None, None], vec![], &["Baseline".into(), "Reviewed".into()],
            Language(false), &cancel,
        ).unwrap();
        assert_eq!(blocks, [1..2, 3..4, 5..6]);
        assert_eq!(data.presentation.blocks.len(), 3);
        for line in [
            "- 2 | line ending ⟦LF⟧", "+ 2 | line ending ⟦CRLF⟧",
            "- 4 | Café ⟦Caf\\u{E9}⟧", "+ 4 | Cafe\u{301} ⟦Cafe\\u{301}⟧",
            "- 6 | old", "+ 6 | new",
        ] {
            assert!(data.report.lines().any(|entry| entry == line), "missing {line}");
        }
    }
}
