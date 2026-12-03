use super::*;

impl Controls {
    pub(crate) fn edit_folder_set(self: &Rc<Self>, matches: Option<MatchScopeDraft>) {
        let Some(parent) = self.owner.upgrade() else {
            return;
        };
        let (paths, query, is_current) = if let Some(matches) = matches {
            (matches.paths, Some(matches.query), Some(matches.is_current))
        } else {
            (Self::checked_folders(&self.settings.borrow()), None, None)
        };
        if paths.is_empty() || self.busy() {
            return;
        }

        let lang = self.lang();
        let title = if query.is_some() {
            lang.text("Trefferdateien speichern", "Save Matching Files")
        } else {
            lang.text("Ordnerauswahl speichern", "Save Folder Selection")
        };
        let window = gtk::Window::builder()
            .title(title)
            .transient_for(&parent)
            .modal(true)
            .default_width(520)
            .default_height(300)
            .build();
        chrome::dialog::decorate(&window, title, lang);
        let root = git_view::column();
        root.set_spacing(12);
        root.append(&git_view::label(title));
        let name = gtk::Entry::new();
        let name_label = lang.text("Name des Suchbereichs", "Search scope name");
        name.set_placeholder_text(Some(name_label));
        name.update_property(&[gtk::accessible::Property::Label(name_label)]);
        name.set_activates_default(true);
        root.append(&name);
        let labels = paths
            .iter()
            .map(|path| project_view::display(path))
            .collect::<Vec<_>>()
            .join("\n");
        let members = gtk::TextView::builder()
            .editable(false)
            .monospace(true)
            .vexpand(true)
            .build();
        members.buffer().set_text(&labels);
        root.append(&git_view::scroll(&members));
        let feedback = git_view::label("");
        feedback.set_wrap(true);
        feedback.set_visible(false);
        feedback.connect_label_notify(|label| label.set_visible(!label.text().is_empty()));
        root.append(&feedback);
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        actions.set_halign(gtk::Align::End);
        let cancel = gtk::Button::with_label(lang.text("Abbrechen", "Cancel"));
        let save = gtk::Button::with_label(lang.text("Speichern", "Save"));
        save.add_css_class("suggested-action");
        save.set_sensitive(false);
        actions.append(&cancel);
        actions.append(&save);
        root.append(&actions);
        window.set_default_widget(Some(&save));
        window.set_child(Some(&root));
        let target = window.downgrade();
        cancel.connect_clicked(move |_| {
            if let Some(window) = target.upgrade() {
                window.close();
            }
        });
        let button = save.downgrade();
        name.connect_changed(move |name| {
            if let Some(button) = button.upgrade() {
                button.set_sensitive(!name.text().trim().is_empty());
            }
        });
        let owner = Rc::downgrade(self);
        let target = window.downgrade();
        save.connect_clicked(move |save| {
            let (Some(s), Some(window)) = (owner.upgrade(), target.upgrade()) else {
                return;
            };
            let text = name.text().trim().to_owned();
            if text.is_empty() || s.busy() {
                return;
            }
            if query.is_none() && paths.len() > 64 {
                feedback.set_text(lang.text(
                    "Höchstens 64 Ordner gleichzeitig auswählen.",
                    "Select at most 64 folders at once.",
                ));
                return;
            }
            if s.settings
                .borrow()
                .folder_sets
                .iter()
                .any(|set| set.name == text)
            {
                feedback.set_text(lang.text(
                    "Ein Suchbereich mit diesem Namen ist bereits gespeichert.",
                    "A search scope with this name is already saved.",
                ));
                return;
            }
            save.set_sensitive(false);
            name.set_sensitive(false);
            let paths = paths.clone();
            let query = query.clone();
            let is_current = is_current.clone();
            let target = window.downgrade();
            let owner = Rc::downgrade(&s);
            let name = name.clone();
            let save = save.clone();
            let feedback = feedback.clone();
            git_view::background(
                move || {
                    let id = glib::uuid_string_random().to_string();
                    if let Some(query) = query {
                        return Ok(SavedFolderSet::from_matches(id, text, query, &paths));
                    }
                    SavedFolderSet::capture(id, text, &paths).map_err(|path| {
                            format!(
                                "{} {}",
                                project_view::display(&path),
                                lang.text("Fehlt oder nicht zugänglich", "Missing or inaccessible")
                            )
                        })
                },
                move |result| {
                    let (Some(s), Some(window)) =
                        (owner.upgrade(), target.upgrade().filter(|w| w.is_visible()))
                    else {
                        return;
                    };
                    match result {
                        Err(message) => {
                            feedback.set_text(&message);
                            name.set_sensitive(true);
                            save.set_sensitive(true);
                        }
                        Ok(_) if is_current.as_ref().is_some_and(|check| !check()) => {
                            feedback.set_text(lang.text(
                                "Die Trefferliste hat sich geändert. Öffne den Speicherdialog erneut.",
                                "The match list changed. Open the save dialog again.",
                            ));
                        }
                        Ok(set) => {
                            let id = set.id.clone();
                            s.enqueue(Some(Change::AddFolderSet(set)));
                            let target = window.downgrade();
                            glib::timeout_add_local(Duration::from_millis(40), move || {
                                let (Some(s), Some(window)) = (owner.upgrade(), target.upgrade())
                                else {
                                    return glib::ControlFlow::Break;
                                };
                                if s.busy() {
                                    return glib::ControlFlow::Continue;
                                }
                                if s.settings
                                    .borrow()
                                    .folder_sets
                                    .iter()
                                    .any(|set| set.id == id)
                                {
                                    window.close();
                                } else {
                                    feedback.set_text(&s.feedback.text());
                                    name.set_sensitive(true);
                                    save.set_sensitive(true);
                                }
                                glib::ControlFlow::Break
                            });
                        }
                    }
                },
            );
        });
        window.present();
    }
}
