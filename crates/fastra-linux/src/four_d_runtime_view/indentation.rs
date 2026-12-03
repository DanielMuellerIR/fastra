use super::*;
use fastra_io::Snapshot;

pub(super) struct Preview {
    original: String,
    formatted: String,
    snapshot: Snapshot,
    diff: diff_view::ReadOnlyData,
}

fn names(lang: Language) -> [String; 2] {
    [
        lang.text("Aktueller Puffer", "Current buffer").into(),
        lang.text("Formatierter Puffer", "Formatted buffer")
            .into(),
    ]
}

pub(super) fn prepare(
    source: &str,
    snapshot: &Snapshot,
    response: &Response,
    lang: Language,
    cancel: &Cancellation,
    diff_cancel: &fastra_diff::Cancellation,
) -> Result<Option<Preview>, runtime::Error> {
    let invalid = |detail: String| runtime::Error {
        kind: runtime::ErrorKind::NoFormatting,
        detail,
    };
    let proposed = response
        .formatting
        .as_deref()
        .ok_or_else(|| invalid("Missing proposal".into()))?;
    let formatted =
        fastra_core::four_d::checked_formatting(source, proposed, runtime::MAX_SOURCE, cancel)
            .map_err(|error| invalid(error.to_string()))?
            .ok_or_else(|| {
                invalid(
                    lang.text(
                        "Zeilen des Vorschlags weichen vom geprüften Eingabetext ab.",
                        "Proposal lines differ from the checked source.",
                    )
                    .into(),
                )
            })?;
    if source == formatted {
        return Ok(None);
    }
    let text = |id: &str, content: &str| fastra_diff::TextSnapshot {
        document_id: id.into(),
        revision: 0,
        text: content.into(),
    };
    let comparison = fastra_diff::Comparison::compare(
        text("before", source),
        text("formatted", &formatted),
        0,
        Default::default(),
        Default::default(),
        diff_cancel,
    )
    .map_err(|error| invalid(diff_view::diff_error(lang, error)))?;
    let diff = diff_view::ReadOnlyData::prepare(
        &comparison,
        [Some(snapshot.path()), None],
        vec![snapshot.file_identity()],
        &names(lang),
        lang,
        diff_cancel,
    )
    .map_err(invalid)?;
    Ok(Some(Preview {
        original: source.into(),
        formatted,
        snapshot: snapshot.clone(),
        diff,
    }))
}

pub(super) fn show(state: &Rc<State>, target: source_panes::Target, preview: Preview) {
    let Some((ui, doc)) = state.owner() else {
        return;
    };
    if !target.valid_document(&doc) {
        state.stale();
        return;
    }
    let generation = state.generation.get();
    let lang = state.lang();
    let window = git_view::window(
        &ui,
        lang.text("4D · Formatierungsvorschau", "4D · Formatting Preview"),
        true,
    );
    window.set_transient_for(Some(&state.window));
    let view = diff_view::ReadOnly::new(&window, &names(lang), lang);
    let info = git_view::label(lang.text(
        "Formatierung prüfen. Übernehmen ändert den Puffer in einem Rücknahmeschritt.",
        "Review formatting. Apply changes the buffer as one undo step.",
    ));
    info.set_hexpand(true);
    let apply = gtk::Button::with_label(lang.text("Übernehmen", "Apply"));
    apply.set_sensitive(false);
    let close = gtk::Button::with_label(lang.text("Abbrechen", "Cancel"));
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    buttons.set_margin_start(10);
    buttons.set_margin_end(10);
    buttons.set_margin_bottom(10);
    buttons.append(&info);
    buttons.append(&close);
    buttons.append(&apply);
    view.root
        .append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    view.root.append(&buttons);
    window.set_child(Some(&view.root));

    let Preview {
        original,
        formatted,
        snapshot,
        diff,
    } = preview;
    let snapshot = Rc::new(snapshot);
    let cancel = Cancellation::default();
    let origin = Rc::downgrade(state);
    let weak_window = window.downgrade();
    let approval_cancel = cancel.clone();
    apply.connect_clicked(move |button| {
        let Some(state) = origin.upgrade() else {
            return;
        };
        let stale = lang.text(
            "Dokument oder Dateistand geändert. Erstelle eine neue Formatierungsvorschau.",
            "The document or saved version changed. Create a new formatting preview.",
        );
        if !state.current() || state.generation.get() != generation {
            button.set_sensitive(false);
            info.set_text(stale);
            return;
        }
        let Some(work) = state
            .project
            .borrow()
            .as_ref()
            .and_then(|binding| binding.work(&approval_cancel).ok())
        else {
            button.set_sensitive(false);
            info.set_text(stale);
            return;
        };
        button.set_sensitive(false);
        let expected = snapshot.as_ref().clone();
        let cancel = approval_cancel.clone();
        let weak_window = weak_window.clone();
        let origin = origin.clone();
        let target = target.clone();
        let original = original.clone();
        let formatted = formatted.clone();
        let info = info.clone();
        git_view::background(
            move || {
                work.validate()?;
                let current =
                    Snapshot::read_bounded(&expected.path(), expected.bytes().len(), &cancel)
                        .map_err(|_| stale)?;
                let matches = current.binding_digest().map_err(|_| stale)?
                    == expected.binding_digest().map_err(|_| stale)?;
                work.validate()?;
                Ok(matches)
            },
            move |result| {
                let Some(window) = weak_window.upgrade().filter(|w| w.is_visible()) else {
                    return;
                };
                let Some(state) = origin.upgrade() else {
                    return;
                };
                if let Some((ui, doc)) = state.owner().filter(|(_, doc)| {
                    matches!(result, Ok(true))
                        && state.current()
                        && state.generation.get() == generation
                        && target.valid_document(doc)
                        && buffer_text(&target.buffer) == original
                }) {
                    source_panes::replace_result(&target.buffer, &formatted);
                    doc.update_saved_baseline_status(&formatted);
                    ui.status.set_text(lang.text(
                        "Formatierung übernommen. Die Datei ist noch nicht gespeichert.",
                        "Formatting applied. The file is not saved yet.",
                    ));
                    window.close();
                    state.window.close();
                    ui.window.present();
                    target.view.grab_focus();
                } else {
                    info.set_text(stale);
                }
            },
        );
    });
    let close_window = window.downgrade();
    close.connect_clicked(move |_| {
        if let Some(window) = close_window.upgrade() {
            window.close();
        }
    });
    let ready = apply.downgrade();
    view.install_with(diff, move || {
        if let Some(button) = ready.upgrade() {
            button.set_sensitive(true);
        }
    });
    window.connect_close_request(move |_| {
        cancel.cancel();
        view.close();
        glib::Propagation::Proceed
    });
    window.present();
}
