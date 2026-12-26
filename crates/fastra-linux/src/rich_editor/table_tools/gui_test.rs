use super::*;
use std::time::{Duration, Instant};

fn select(editor: &RichEditor, selector: &str) {
    editor.view.grab_focus();
    editor.evaluate(
        &format!(
            "const target = document.querySelector({}); getSelection().collapse(target.firstChild || target, 0); return JSON.stringify(true);",
            json!(selector)
        ),
        |_| {},
    );
}

fn check_more(editor: &RichEditor) {
    let toolbar = editor.widget.first_child().unwrap();
    let more = crate::rich_editor::gui_test::menu(
        &toolbar,
        editor.text("Weitere Rich-Aktionen", "More rich actions"),
    )
    .unwrap();
    let bounds = more.compute_bounds(&toolbar).unwrap();
    assert_eq!(more.parent().as_ref(), Some(&toolbar));
    assert!(bounds.width() > 0. && bounds.x() + bounds.width() <= toolbar.width() as f32);
}

pub(in crate::rich_editor) fn run(ui: Rc<Ui>) {
    assert_eq!(std::env::var("FASTRA_ISOLATED_DISPLAY").as_deref(), Ok("1"));
    let width = std::env::var("FASTRA_RICH_WIDTH")
        .ok()
        .and_then(|width| width.parse().ok())
        .unwrap_or(crate::MIN_WINDOW_WIDTH);
    let mut resize_requested = false;
    ui.add_document(
        "table-tools.md",
        "Before the table.\n\n| Item | Value |\n| --- | --- |\n| Delete this row | 12 |\n| Keep this row | 34 |\n\nAfter the table.\n",
    );
    let doc = ui.active().unwrap();
    doc.rich_toggle.borrow().as_ref().unwrap().set_active(true);
    let started = Instant::now();
    let mut stage = 0;
    let mut original = None;
    let mut changed_at = started;
    let capture = RefCell::new(None);
    let cross_cell = Rc::new(RefCell::new(None));
    glib::timeout_add_local(Duration::from_millis(40), move || {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "Table tools stage {stage}"
        );
        if changed_at.elapsed() < Duration::from_millis(120) {
            return glib::ControlFlow::Continue;
        }
        let Some(editor) = doc
            .rich
            .borrow()
            .clone()
            .filter(|e| e.ready.get() && e.view.is_mapped())
        else {
            return glib::ControlFlow::Continue;
        };
        // Erst nach dem ersten Layout verkleinern. Die Startgröße des
        // bereits präsentierten Fensters kann die Vorgabe sonst überholen.
        if !resize_requested {
            resize_requested = true;
            ui.window.set_default_size(width, 650);
            changed_at = Instant::now();
            return glib::ControlFlow::Continue;
        }
        let tools = &editor.table_tools;
        let bounds = editor.view.compute_bounds(&ui.window).unwrap();
        let menu = &tools.menus[0];
        match stage {
            0 => {
                assert_eq!(ui.window.width(), width, "Fensterbreite nicht erreicht");
                check_more(&editor);
                assert!(!tools.toggle.is_sensitive());
                assert!(!tools.toggle.is_active());
                assert!(!menu.is_mapped());
                original = Some(bounds);
                select(&editor, "tbody td");
            }
            1 if tools.toggle.is_sensitive() => {
                assert!(!menu.is_mapped());
                assert_eq!(Some(bounds), original);
                crate::rich_editor::gui_test::input(&tools.toggle, true, &[]);
            }
            2 if menu.is_mapped() => {
                check_more(&editor);
                assert!(tools.toggle.is_active());
                assert_eq!(Some(bounds), original);
                assert_eq!(preference::load(), Ok(true));
                assert_eq!(ui.window.width(), width);
                if !crate::rich_editor::gui_test::capture(&ui.window, "table-tools", &capture) {
                    return glib::ControlFlow::Continue;
                }
                editor.view.grab_focus();
                let result = cross_cell.clone();
                editor.evaluate_result(
                    r#"
                    const cells = document.querySelectorAll('td');
                    const text = cell => document.createTreeWalker(cell, NodeFilter.SHOW_TEXT).nextNode();
                    const range = document.createRange();
                    range.setStart(text(cells[0]), 0);
                    range.setEnd(text(cells[1]), 1);
                    cells[0].dispatchEvent(new MouseEvent('mousedown', {bubbles:true, button:0, buttons:1}));
                    getSelection().removeAllRanges();
                    getSelection().addRange(range);
                    document.dispatchEvent(new MouseEvent('mouseup', {bubbles:true, button:0}));
                    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
                    return JSON.stringify({state:fastraVisual.tableState(), selected:getSelection().toString()});
                    "#,
                    move |reply| *result.borrow_mut() = Some(reply),
                );
            }
            3 => {
                let reply = cross_cell.borrow();
                let Some(reply) = reply.as_ref() else {
                    return glib::ControlFlow::Continue;
                };
                let reply = reply.as_ref().expect("WebKit cross-cell selection");
                assert_eq!(reply["state"]["context"]["reason"], "selection", "{reply}");
                if !tools.restriction.is_mapped() {
                    return glib::ControlFlow::Continue;
                }
                assert_eq!(
                    tools.restriction.text(),
                    editor.table_restriction("selection")
                );
                assert!(!menu.is_sensitive());
                assert_eq!(Some(bounds), original);
                select(&editor, "#fastra-visual > p");
            }
            4 if !tools.toggle.is_sensitive() => {
                assert!(!menu.is_mapped());
                assert!(tools.toggle.is_active());
                assert_eq!(Some(bounds), original);
                select(&editor, "tbody td");
            }
            5 if menu.is_mapped() && menu.is_sensitive() => {
                assert_eq!(Some(bounds), original);
                let actions = tools.actions.borrow();
                let (delete, _) = actions
                    .iter()
                    .find(|(button, _)| {
                        button.label().as_deref()
                            == Some(editor.text("Zeile löschen", "Delete row"))
                    })
                    .unwrap();
                assert!(delete.is_sensitive());
                crate::rich_editor::gui_test::input(delete, true, &[]);
            }
            6 if !buffer_text(&doc.buffer).contains("Delete this row") => {
                let source = buffer_text(&doc.buffer);
                assert!(source.contains("Keep this row") && source.contains("Item"));
                editor.message(json!({"session": editor.session, "kind": "protectedFormat"}));
            }
            7 => {
                assert!(editor.status.is_mapped());
                let label = editor.status.compute_bounds(&ui.window).unwrap();
                assert!(label.y() + label.height() <= bounds.y());
                assert_eq!(Some(bounds), original);
                let close = crate::rich_editor::gui_test::button(
                    editor.widget.upcast_ref(),
                    editor.text("Hinweis ausblenden", "Dismiss notice"),
                )
                .unwrap();
                crate::rich_editor::gui_test::input(&close, true, &[]);
            }
            8 if !editor.status.is_mapped() => {
                assert_eq!(Some(bounds), original);
                assert!(tools.toggle.is_sensitive());
                crate::rich_editor::gui_test::input(&tools.toggle, true, &[]);
            }
            9 if tools.toggle.is_sensitive() && !tools.toggle.is_active() => {
                assert!(!menu.is_mapped());
                assert_eq!(Some(bounds), original);
                assert_eq!(preference::load(), Ok(false));
                editor.fail("Bearbeitung gesperrt.", "Editing locked.");
            }
            10 => {
                assert!(editor.status.is_mapped());
                assert!(!editor.status_dismiss.is_mapped());
                assert_eq!(Some(bounds), original);
            }
            11..=14 => {
                let chrome = doc.chrome.borrow();
                let scroll = chrome
                    .as_ref()
                    .unwrap()
                    .footer
                    .first_child()
                    .unwrap()
                    .downcast::<gtk::ScrolledWindow>()
                    .unwrap();
                let details = scroll
                    .child()
                    .unwrap()
                    .downcast::<gtk::Viewport>()
                    .unwrap()
                    .child()
                    .unwrap();
                let menus: Vec<_> = crate::chrome::children(&details)
                    .into_iter()
                    .filter_map(|child| child.downcast::<gtk::MenuButton>().ok())
                    .collect();
                assert!(menus.len() >= 2);
                // Erst zum Formatmenü scrollen, dann zurück zur Kodierung.
                let button = &menus[usize::from(stage < 13)];
                let rect = button.compute_bounds(&details).unwrap();
                if stage == 11 || stage == 13 {
                    scroll.hadjustment().set_value(rect.x() as f64);
                } else {
                    let bounds = button.compute_bounds(&scroll).unwrap();
                    assert!(
                        bounds.width() > 0.
                            && bounds.x() >= -1.
                            && bounds.x() + bounds.width() <= scroll.width() as f32 + 1.
                    );
                    assert!(button.is_mapped() && button.is_sensitive());
                }
            }
            15 => {
                println!("PASS Rich table tools GTK: default off, remembered setting, cross-cell restriction, delete row, dismissible notice, retained lock reason, unchanged editor allocation");
                ui.window.application().unwrap().quit();
                return glib::ControlFlow::Break;
            }
            _ => return glib::ControlFlow::Continue,
        }
        stage += 1;
        changed_at = Instant::now();
        glib::ControlFlow::Continue
    });
}
