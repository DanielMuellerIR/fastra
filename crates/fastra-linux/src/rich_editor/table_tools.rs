use super::*;
use crate::editor_options::rich_table_tools as preference;
use std::rc::Weak;

#[cfg(debug_assertions)]
pub(super) mod gui_test;

#[derive(Default)]
struct PreferenceState {
    loaded: bool,
    busy: bool,
    shown: bool,
    editors: Vec<Weak<RichEditor>>,
}

impl PreferenceState {
    fn live_editors(&self) -> Vec<Rc<RichEditor>> {
        self.editors.iter().filter_map(Weak::upgrade).collect()
    }
}

thread_local! {
    static PREFERENCE: RefCell<PreferenceState> = RefCell::new(PreferenceState::default());
}

pub(super) struct TableTools {
    pub(super) toggle: gtk::ToggleButton,
    row: gtk::FlowBoxChild,
    restriction: gtk::Label,
    context: RefCell<Option<(u64, Value)>>,
    pending: RefCell<Option<(u64, Value)>>,
    actions: RefCell<Vec<(gtk::Button, Option<&'static str>)>>,
    menus: Vec<gtk::MenuButton>,
}

impl TableTools {
    pub(super) fn new(lang: Language, toolbar: &gtk::FlowBox) -> Self {
        let label = lang.text("Tabellenwerkzeuge", "Table tools");
        let toggle = gtk::ToggleButton::with_label(label);
        toggle.add_css_class("rich-table-toggle");
        toggle.set_sensitive(false);
        toggle.set_focus_on_click(false);
        toggle.set_tooltip_text(Some(lang.text(
            "Tabellenwerkzeuge für die aktuelle Tabelle ein- oder ausblenden.",
            "Show or hide table tools for the current table.",
        )));
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        let menus: Vec<_> = [
            lang.text("Zeile", "Row"),
            lang.text("Spalte", "Column"),
            lang.text("Ausrichtung", "Alignment"),
        ]
        .into_iter()
        .map(|label| {
            let menu = gtk::MenuButton::builder().label(label).build();
            row.append(&menu);
            menu
        })
        .collect();
        let restriction = gtk::Label::new(None);
        restriction.set_visible(false);
        row.append(&restriction);
        let wrapper = gtk::FlowBoxChild::new();
        wrapper.set_child(Some(&row));
        wrapper.set_visible(false);
        toolbar.insert(&wrapper, 0);
        Self {
            toggle,
            row: wrapper,
            restriction,
            context: RefCell::new(None),
            pending: RefCell::new(None),
            actions: RefCell::new(Vec::new()),
            menus,
        }
    }

    pub(super) fn install(editor: &Rc<RichEditor>) {
        let tools = &editor.table_tools;
        type Action = (
            &'static str,
            &'static str,
            &'static str,
            Option<&'static str>,
        );
        let groups: &[&[Action]] = &[
            &[
                (
                    "Zeile darüber einfügen",
                    "Insert row above",
                    "rowBefore",
                    Some("canAddRowBefore"),
                ),
                (
                    "Zeile darunter einfügen",
                    "Insert row below",
                    "rowAfter",
                    Some("canAddRowAfter"),
                ),
                (
                    "Zeile nach oben verschieben",
                    "Move row up",
                    "rowUp",
                    Some("canMoveRowUp"),
                ),
                (
                    "Zeile nach unten verschieben",
                    "Move row down",
                    "rowDown",
                    Some("canMoveRowDown"),
                ),
                (
                    "Zeile löschen",
                    "Delete row",
                    "deleteRow",
                    Some("canDeleteRow"),
                ),
            ],
            &[
                (
                    "Spalte links einfügen",
                    "Insert column to the left",
                    "columnBefore",
                    Some("canAddColBefore"),
                ),
                (
                    "Spalte rechts einfügen",
                    "Insert column to the right",
                    "columnAfter",
                    Some("canAddColAfter"),
                ),
                (
                    "Spalte nach links verschieben",
                    "Move column left",
                    "columnLeft",
                    Some("canMoveColLeft"),
                ),
                (
                    "Spalte nach rechts verschieben",
                    "Move column right",
                    "columnRight",
                    Some("canMoveColRight"),
                ),
                (
                    "Spalte löschen",
                    "Delete column",
                    "deleteColumn",
                    Some("canDeleteCol"),
                ),
            ],
            &[
                (
                    "Standardausrichtung",
                    "Default alignment",
                    "alignDefault",
                    None,
                ),
                ("Linksbündig", "Align left", "alignLeft", None),
                ("Zentriert", "Align center", "alignCenter", None),
                ("Rechtsbündig", "Align right", "alignRight", None),
            ],
        ];
        for (index, (menu, actions)) in tools.menus.iter().zip(groups).enumerate() {
            let popover = gtk::Popover::new();
            let entries = gtk::Box::new(gtk::Orientation::Vertical, 4);
            for &(de, en, command, capability) in *actions {
                let button = gtk::Button::with_label(editor.text(de, en));
                let weak = Rc::downgrade(editor);
                let popup = popover.downgrade();
                button.connect_clicked(move |_| {
                    if let Some(popup) = popup.upgrade() {
                        popup.popdown();
                    }
                    if let Some(editor) = weak.upgrade() {
                        editor.table_command(command);
                    }
                });
                entries.append(&button);
                tools.actions.borrow_mut().push((button, capability));
            }
            let hint = match index {
                0 => editor.text(
                    "Die Kopfzeile bleibt an erster Stelle.",
                    "The header row stays first.",
                ),
                1 => editor.text(
                    "Die letzte Spalte bleibt erhalten. Verschieben endet am Tabellenrand.",
                    "The last column is retained. Columns can move within the table.",
                ),
                _ => "",
            };
            if !hint.is_empty() {
                let hint = gtk::Label::new(Some(hint));
                hint.set_wrap(true);
                hint.set_max_width_chars(32);
                entries.append(&hint);
            }
            popover.set_child(Some(&entries));
            menu.set_popover(Some(&popover));
        }
        let weak = Rc::downgrade(editor);
        tools.toggle.connect_toggled(move |toggle| {
            if let Some(editor) = weak.upgrade() {
                set_preference(&editor, toggle.is_active());
            }
        });

        let load = PREFERENCE.with_borrow_mut(|state| {
            state.editors.retain(|editor| editor.strong_count() > 0);
            state.editors.push(Rc::downgrade(editor));
            if state.loaded || state.busy {
                return false;
            }
            state.busy = true;
            true
        });
        if load {
            crate::git_view::background(preference::load, finish_preference);
        } else {
            tools.refresh(editor);
        }
    }

    pub(super) fn update(&self, editor: &RichEditor, message: &Value) {
        let Some(revision) = message["revision"].as_u64() else {
            return;
        };
        if revision < editor.input_revision.get() {
            return;
        }
        let report = (revision, message["context"].clone());
        // Die nächste Tabellenposition kann vor der zugehörigen Textänderung eintreffen.
        // Erst nach ihrer Übernahme darf ein Befehl für diese Position angeboten werden.
        if revision == editor.input_revision.get() {
            self.context.replace(Some(report));
            self.refresh(editor);
        } else {
            self.pending.replace(Some(report));
        }
    }

    pub(super) fn token(&self, editor: &RichEditor) -> Option<String> {
        let context = self.context.borrow();
        let (revision, context) = context.as_ref()?;
        if *revision != editor.input_revision.get() || context["reason"].as_str() != Some("") {
            return None;
        }
        context["token"]
            .as_str()
            .filter(|token| !token.is_empty())
            .map(str::to_owned)
    }

    pub(super) fn accepted(&self, editor: &RichEditor) {
        let revision = editor.input_revision.get();
        let mut pending = self.pending.borrow_mut();
        if pending.as_ref().is_some_and(|(next, _)| *next <= revision) {
            if let Some(report) = pending.take().filter(|(next, _)| *next == revision) {
                self.context.replace(Some(report));
            }
        }
        self.refresh(editor);
    }

    pub(super) fn refresh(&self, editor: &RichEditor) {
        let (shown, busy) = PREFERENCE.with_borrow(|state| (state.shown, state.busy));
        let stored = self.context.borrow();
        let current = stored.as_ref().and_then(|(revision, context)| {
            (*revision <= editor.input_revision.get() && context["inTable"] == true)
                .then_some(context)
        });
        let in_table = current.is_some() && editor.ready.get() && !editor.failed.get();
        let restriction = current
            .and_then(|context| context["reason"].as_str())
            .filter(|reason| !reason.is_empty());
        // Beim Tippen bleibt die Leiste an ihrem Platz. Aktionen warten auf den
        // Token der übernommenen Revision, den auch der WebEditor prüft.
        let enabled = in_table
            && stored.as_ref().is_some_and(|(revision, context)| {
                *revision == editor.input_revision.get()
                    && context["reason"].as_str() == Some("")
                    && context["token"]
                        .as_str()
                        .is_some_and(|token| !token.is_empty())
            });
        self.toggle.set_sensitive(in_table && !busy);
        if self.toggle.is_active() != shown {
            self.toggle.set_active(shown);
        }
        self.row.set_visible(in_table && shown);
        // Eine gesperrte Kopfzeile allein ist keine Größenbeschränkung.
        // Einfügen nach der Zeile bzw. Spalte scheitert dagegen nur am Limit.
        let restriction = restriction.or_else(|| {
            current.filter(|context| {
                context["canAddRowAfter"] == false || context["canAddColAfter"] == false
            }).map(|_| "size")
        });
        self.restriction.set_visible(restriction.is_some());
        if let Some(reason) = restriction {
            self.restriction.set_text(editor.table_restriction(reason));
        }
        for menu in &self.menus {
            menu.set_sensitive(enabled);
        }
        for (button, capability) in self.actions.borrow().iter() {
            button.set_sensitive(
                enabled
                    && capability
                        .is_none_or(|key| current.is_some_and(|context| context[key] == true)),
            );
        }
    }
}

fn finish_preference(result: Result<bool, String>) {
    let editors = PREFERENCE.with_borrow_mut(|state| {
        state.loaded = true;
        state.busy = false;
        if let Ok(shown) = result.as_ref() {
            state.shown = *shown;
        }
        state.live_editors()
    });
    for editor in editors {
        editor.table_tools.refresh(&editor);
        if result.is_err() && editor.focused() {
            editor.status.set_text(editor.text(
                "Einstellung für Tabellenwerkzeuge konnte nicht gelesen oder gespeichert werden.",
                "Could not read or save the table tools preference.",
            ));
        }
    }
}

fn set_preference(editor: &RichEditor, shown: bool) {
    let active = PREFERENCE.with_borrow_mut(|state| {
        if !state.loaded || state.busy || state.shown == shown {
            return None;
        }
        state.busy = true;
        Some(state.live_editors())
    });
    let Some(active) = active else {
        return;
    };
    for editor in active {
        editor.table_tools.refresh(&editor);
    }
    let hold = editor
        .ui
        .upgrade()
        .and_then(|ui| ui.window.application())
        .map(|app| app.hold());
    crate::git_view::background(
        move || preference::save(shown).map(|()| shown),
        move |result| {
            finish_preference(result);
            drop(hold);
        },
    );
}
