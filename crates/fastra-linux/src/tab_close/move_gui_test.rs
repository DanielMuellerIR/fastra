use super::{drag_gui_test, reorder_gui_test::drag, *};
use std::{
    cell::{Cell, RefCell},
    process::Command,
    time::{Duration, Instant},
};

thread_local! {
    static STARTED: Cell<bool> = const { Cell::new(false) };
}

fn header(ui: &Ui, doc: &Document) -> gtk::Widget {
    crate::chrome::tab_header(ui, doc)
}

fn marker(ui: &Ui) -> gtk::Widget {
    header(ui, &ui.active().unwrap())
        .ancestor(gtk::Overlay::static_type())
        .and_then(|area| {
            crate::chrome::children(&area)
                .into_iter()
                .find(|child| child.widget_name() == "fastra-tab-insertion-mark")
        })
        .unwrap()
}

fn docs(ui: &Ui, expected: &[&Rc<Document>]) {
    let owned = ui.documents.borrow();
    assert_eq!(owned.len(), expected.len());
    assert_eq!(ui.tabs.n_pages() as usize, expected.len());
    for (index, (doc, expected)) in owned.iter().zip(expected).enumerate() {
        assert!(Rc::ptr_eq(doc, expected), "wrong document at index {index}");
        assert_eq!(ui.tabs.page_num(&doc.container), Some(index as u32));
        assert!(std::ptr::eq(doc.owner.upgrade().unwrap().as_ref(), ui));
    }
}

pub(super) fn run(source: Rc<Ui>) {
    if STARTED.with(|started| started.replace(true)) {
        return;
    }
    assert_eq!(std::env::var("FASTRA_ISOLATED_DISPLAY").as_deref(), Ok("1"));
    let target = crate::build(&source.window.application().unwrap());
    let pristine = target.active().unwrap();
    let home = source.active().unwrap();
    let root = std::path::PathBuf::from(std::env::var_os("FASTRA_UI_TEST_ROOT").unwrap());
    let path = root.join("transfer.txt");
    let saved = "Disk version.\n";
    let dirty = "Unsaved Disk version.\n";
    std::fs::write(&path, saved).unwrap();
    let open = move |ui: &Rc<Ui>| {
        ui.add_loaded_text(
            "transfer.txt",
            std::sync::Arc::new(fastra_core::encoding::decode(saved.as_bytes(), None).unwrap()),
            fastra_io::Snapshot::read(&path, &crate::Cancellation::default()).unwrap(),
        )
    };
    let doc = open(&source);
    assert!(!Rc::ptr_eq(&doc, &home));
    doc.buffer.begin_user_action();
    doc.buffer.insert_at_cursor("Unsaved ");
    doc.buffer.end_user_action();
    doc.buffer
        .select_range(&doc.buffer.iter_at_offset(7), &doc.buffer.iter_at_offset(1));
    let page = doc.container.clone();
    let buffer = doc.buffer.clone();
    let initial_revision = doc.revision.get();
    let phase = Cell::new(0);
    let began = Instant::now();
    let pause = Cell::new(began);
    let saw_marker = Cell::new(false);
    let backup = RefCell::new(None::<Rc<Document>>);
    let draft = RefCell::new(None::<Rc<Document>>);
    let rich_doc = RefCell::new(None::<Rc<Document>>);
    let rich_editor = RefCell::new(None::<Rc<crate::rich_editor::RichEditor>>);
    let rich_content = Rc::new(RefCell::new(None::<Option<serde_json::Value>>));
    glib::timeout_add_local(Duration::from_millis(50), move || {
        assert!(
            began.elapsed() < Duration::from_secs(22),
            "tab transfer phase {}",
            phase.get()
        );
        let watched = if phase.get() == 3 { &source } else { &target };
        let insertion = marker(watched);
        if phase.get() > 0
            && insertion.is_mapped()
            && insertion.width() > 0
            && !saw_marker.replace(true)
            && phase.get() == 2
        {
            crate::git_view::capture(target.window.upcast_ref(), "tab-move-insertion");
        }
        let dragged =
            |from: &Rc<Ui>, item: &Rc<Document>, into: &Rc<Ui>, before: bool, cancel: bool| {
                saw_marker.set(false);
                drag(
                    &drag_gui_test::title(from, item),
                    &header(into, &into.active().unwrap()),
                    if before { 0.2 } else { 0.8 },
                    cancel,
                );
                pause.set(Instant::now());
                phase.set(phase.get() + 1);
            };
        let stable = || {
            assert_eq!(doc.container, page);
            assert_eq!(doc.buffer, buffer);
            assert_eq!(doc.revision.get(), initial_revision);
            assert_eq!(crate::buffer_text(&buffer), dirty);
            assert!(buffer.is_modified() && buffer.can_undo());
            assert_eq!(buffer.cursor_position(), 7);
            let (start, end) = buffer.selection_bounds().unwrap();
            assert_eq!((start.offset(), end.offset()), (1, 7));
            assert_eq!(
                std::fs::read_to_string(doc.disk_path().unwrap()).unwrap(),
                saved
            );
        };
        match phase.get() {
            0 if began.elapsed() > Duration::from_millis(500) => {
                let source_id = drag_gui_test::xid(source.window.upcast_ref());
                let target_id = drag_gui_test::xid(target.window.upcast_ref());
                // Die Titelleisten beider Fenster bleiben im privaten Display frei.
                assert!(Command::new("xdotool")
                    .args([
                        "windowmove",
                        &source_id,
                        "0",
                        "0",
                        "windowmove",
                        &target_id,
                        "0",
                        "140",
                        "windowraise",
                        &source_id,
                        "windowraise",
                        &target_id
                    ])
                    .status()
                    .unwrap()
                    .success());
                stable();
                dragged(&source, &doc, &target, false, true);
            }
            1 if pause.get().elapsed() > Duration::from_millis(1500) => {
                assert!(
                    saw_marker.get(),
                    "cross-window cancellation had no insertion mark"
                );
                docs(&source, &[&doc]);
                docs(&target, &[&pristine]);
                stable();
                dragged(&source, &doc, &target, false, false);
            }
            2 if pause.get().elapsed() > Duration::from_millis(1500) => {
                assert!(saw_marker.get(), "cross-window move had no insertion mark");
                let scratch = source
                    .active()
                    .expect("last source tab left a welcome page");
                assert!(source.window.is_visible() && crate::chrome::is_pristine(&scratch));
                assert!(scratch.welcome_placeholder.get() && !Rc::ptr_eq(&scratch, &home));
                docs(&source, &[&scratch]);
                docs(&target, &[&doc]);
                stable();
                let duplicate = open(&source);
                duplicate.buffer.insert_at_cursor("Duplicate ");
                *backup.borrow_mut() = Some(duplicate);
                dragged(&target, &doc, &source, true, false);
            }
            3 if pause.get().elapsed() > Duration::from_millis(1500) => {
                let stored = backup.borrow();
                let duplicate = stored.as_ref().unwrap();
                assert!(!saw_marker.get(), "duplicate was offered a drop position");
                docs(&source, &[duplicate]);
                docs(&target, &[&doc]);
                assert_eq!(
                    crate::buffer_text(&duplicate.buffer),
                    "Duplicate Disk version.\n"
                );
                stable();
                source.add_document("Unsaved note", "");
                let created = source.active().unwrap();
                created.buffer.insert_at_cursor("Draft survives");
                *draft.borrow_mut() = Some(created.clone());
                pause.set(Instant::now());
                phase.set(4);
            }
            4 if pause.get().elapsed() > Duration::from_millis(350) => {
                dragged(
                    &source,
                    draft.borrow().as_ref().unwrap(),
                    &target,
                    true,
                    false,
                );
            }
            5 if pause.get().elapsed() > Duration::from_millis(1500) => {
                assert!(
                    saw_marker.get(),
                    "unsaved draft was not offered a drop position"
                );
                let draft = draft.borrow();
                let draft = draft.as_ref().unwrap();
                docs(&source, &[backup.borrow().as_ref().unwrap()]);
                docs(&target, &[draft, &doc]);
                assert!(Rc::ptr_eq(&target.active().unwrap(), draft));
                assert_eq!(crate::buffer_text(&draft.buffer), "Draft survives");
                assert!(draft.buffer.is_modified() && draft.buffer.can_undo());
                let source_generation = source.generation.get();
                let target_generation = target.generation.get();
                draft.buffer.undo();
                assert_eq!(crate::buffer_text(&draft.buffer), "");
                assert!(draft.buffer.can_redo());
                assert_eq!(source.generation.get(), source_generation);
                assert_ne!(target.generation.get(), target_generation);
                stable();
                super::activate(&target, &doc);
                buffer.place_cursor(&buffer.end_iter());
                buffer.insert_at_cursor("Saved from the destination.\n");
                target.save_document();
                phase.set(6);
            }
            6 if !doc.saving.get() => {
                let expected = format!("{dirty}Saved from the destination.\n");
                assert_eq!(
                    std::fs::read_to_string(doc.disk_path().unwrap()).unwrap(),
                    expected
                );
                assert_eq!(&*doc.original.borrow(), &expected);
                assert!(!doc.buffer.is_modified());
                assert_eq!(
                    crate::buffer_text(&backup.borrow().as_ref().unwrap().buffer),
                    "Duplicate Disk version.\n"
                );
                source.add_document("Rich transfer.md", "# Rich transfer\n\nVisual content.\n");
                let markdown = source.active().unwrap();
                markdown
                    .rich_toggle
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .set_active(true);
                *rich_doc.borrow_mut() = Some(markdown);
                pause.set(Instant::now());
                phase.set(7);
            }
            7 if pause.get().elapsed() > Duration::from_millis(450) => {
                let rich_doc = rich_doc.borrow();
                let markdown = rich_doc.as_ref().unwrap();
                let Some(editor) = markdown
                    .rich
                    .borrow()
                    .clone()
                    .filter(|editor| editor.ready_for_saved_source())
                else {
                    return glib::ControlFlow::Continue;
                };
                *rich_editor.borrow_mut() = Some(editor);
                dragged(&source, markdown, &target, false, false);
            }
            8 if pause.get().elapsed() > Duration::from_millis(1500) => {
                assert!(saw_marker.get(), "Rich tab had no insertion mark");
                let rich_doc = rich_doc.borrow();
                let markdown = rich_doc.as_ref().unwrap();
                docs(&target, &[draft.borrow().as_ref().unwrap(), &doc, markdown]);
                docs(&source, &[backup.borrow().as_ref().unwrap()]);
                assert!(Rc::ptr_eq(&target.active().unwrap(), markdown));
                let editor = markdown.rich.borrow().clone().unwrap();
                assert!(Rc::ptr_eq(rich_editor.borrow().as_ref().unwrap(), &editor));
                assert!(editor.ready_for_saved_source() && editor.view.is_mapped());
                let result = rich_content.clone();
                editor.evaluate(
                    "return JSON.stringify(document.querySelector('#fastra-visual').innerText);",
                    move |value| *result.borrow_mut() = Some(value),
                );
                phase.set(9);
            }
            9 if rich_content.borrow().is_some() => {
                let result = rich_content.borrow();
                let text = result.as_ref().unwrap().as_ref().unwrap().as_str().unwrap();
                assert!(text.contains("Rich transfer") && text.contains("Visual content."));
                println!("PASS native tab transfer: existing GTK windows, Escape, empty target, source welcome page, duplicate refusal, insertion, retained payload, selection and Undo, save from destination, retained Rich WebView");
                std::process::exit(0);
            }
            _ => {}
        }
        glib::ControlFlow::Continue
    });
}
