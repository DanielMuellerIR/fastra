use super::*;

pub(super) fn render(state: &Rc<State>, result: runtime::ProjectDiagnostics, server: &str) {
    let count: usize = result.files.iter().map(|file| file.diagnostics.len()).sum();
    let lang = state.lang();
    state.status.set_text(&format!(
        "{} {} · {} {count} · tool4d {}",
        lang.text("Gespeicherte Quellen geprüft:", "Saved sources checked:"),
        result.checked_files,
        lang.text("Befunde:", "Findings:"),
        visible(server),
    ));
    let project = state.project.borrow();
    let Some(binding) = project.as_ref() else {
        return;
    };
    let generation = state.generation.get();
    for file in result.files {
        let path = file
            .path
            .strip_prefix(&binding.root.path)
            .unwrap_or(&file.path);
        let heading = git_view::label(&project_view::display(path));
        heading.add_css_class("heading");
        state.list.append(&heading);
        for diagnostic in file.diagnostics {
            let text = visible(&diagnostic.message);
            let line = u64::from(diagnostic.range.start.line) + 1;
            let col = u64::from(diagnostic.range.start.character) + 1;
            let severity = match diagnostic.severity {
                1 => lang.text("Fehler", "Error"),
                2 => lang.text("Warnung", "Warning"),
                3 => lang.text("Information", "Information"),
                _ => lang.text("Hinweis", "Hint"),
            };
            let label = git_view::label(&format!("{line}:{col} · {severity} · {text}"));
            label.set_wrap(true);
            let button = gtk::Button::new();
            button.set_child(Some(&label));
            let weak = Rc::downgrade(state);
            let path = file.path.clone();
            let fingerprint = file.fingerprint;
            button.connect_clicked(move |button| {
                let Some(state) = weak.upgrade() else { return };
                navigate(
                    &state,
                    button,
                    generation,
                    path.clone(),
                    fingerprint,
                    diagnostic.range,
                );
            });
            state.list.append(&button);
        }
    }
}

fn navigate(
    state: &Rc<State>,
    button: &gtk::Button,
    generation: u64,
    path: PathBuf,
    fingerprint: [u8; 32],
    range: runtime::Range,
) {
    if state.generation.get() != generation || !state.current() {
        state.stale();
        return;
    }
    let Some(project) = state.project.borrow().clone() else {
        return;
    };
    let cancel = Cancellation::default();
    let Ok(work) = project.work(&cancel) else {
        state.stale();
        return;
    };
    let lang = state.lang();
    let stale = lang.text(
        "Die gespeicherte Methode weicht vom geprüften Stand ab. Prüfe das Projekt erneut.",
        "The saved method differs from the checked version. Run the project check again.",
    );
    let invalid = lang.text(
        "Dieser Befund verweist auf eine nicht vorhandene Position.",
        "This finding points to an invalid position.",
    );
    let weak = Rc::downgrade(state);
    let button = button.downgrade();
    if let Some(button) = button.upgrade() {
        button.set_sensitive(false);
    }
    git_view::background(
        move || {
            work.validate()?;
            let snapshot = fastra_io::Snapshot::read_bounded(&path, runtime::MAX_SOURCE, &cancel)
                .map_err(|_| stale.to_owned())?;
            if snapshot.binding_digest().map_err(|_| stale.to_owned())? != fingerprint {
                return Err(stale.to_owned());
            }
            let decoded = fastra_core::encoding::decode(snapshot.bytes(), None)
                .map_err(|_| invalid.to_owned())?;
            let index =
                SourceIndex::new(decoded.text(), &cancel).map_err(|_| invalid.to_owned())?;
            let span = index.span(range).ok_or_else(|| invalid.to_owned())?;
            work.validate()?;
            Ok((
                snapshot,
                std::sync::Arc::new(decoded),
                (span.start as i32, span.end as i32),
            ))
        },
        move |result| {
            let Some(state) = weak.upgrade() else { return };
            if let Some(button) = button.upgrade() {
                button.set_sensitive(true);
            }
            if state.generation.get() != generation || !state.current() || !project.is_current() {
                state.stale();
                return;
            }
            let Some(ui) = state.ui.upgrade() else { return };
            match result {
                Ok((snapshot, text, span)) => {
                    if project_view::jump_to_snapshot(&ui, snapshot, text, span) {
                        state.window.close();
                    } else {
                        state.status.set_text(stale);
                    }
                }
                Err(error) => state.status.set_text(&error),
            }
        },
    );
}
