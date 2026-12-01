use super::{drag_gui_test, *};
use std::{
    cell::Cell,
    process::Command,
    time::{Duration, Instant},
};

pub(super) fn drag(source: &gtk::Widget, target: &gtk::Widget, fraction: f32, cancel: bool) {
    let point = |widget: &gtk::Widget, fraction| {
        let surface = widget.native().unwrap();
        let window = surface
            .clone()
            .downcast::<gtk::ApplicationWindow>()
            .unwrap();
        let (a, b) = surface.surface_transform();
        let p = widget
            .compute_point(
                &window,
                &gtk::graphene::Point::new(
                    widget.width() as f32 * fraction,
                    widget.height() as f32 / 2.,
                ),
            )
            .unwrap();
        (
            (p.x() as f64 - a).round() as i32,
            (p.y() as f64 - b).round() as i32,
        )
    };
    let (start_x, start_y) = point(source, 0.5);
    let (end_x, end_y) = point(target, fraction);
    let id = drag_gui_test::xid(source);
    let target_id = drag_gui_test::xid(target);
    std::thread::spawn(move || {
        let mut mouse = Command::new("xdotool");
        mouse.args(["windowfocus", "--sync", &id]);
        let step = if start_x < end_x { 20 } else { -20 };
        let positions = [
            (&id, start_x, start_y),
            (&id, start_x + step, start_y),
            (&target_id, end_x, end_y),
            (&target_id, end_x - 2, end_y),
        ];
        for (index, (window, x, y)) in positions.into_iter().enumerate() {
            mouse.args([
                "mousemove",
                "--window",
                window,
                &x.to_string(),
                &y.to_string(),
            ]);
            if index == 0 {
                mouse.args(["mousedown", "1"]);
            }
            mouse.args(["sleep", if index == 3 { "0.75" } else { "0.12" }]);
        }
        if cancel {
            mouse.args(["key", "Escape", "sleep", "0.12"]);
        }
        assert!(mouse.args(["mouseup", "1"]).status().unwrap().success());
    });
}

pub(super) fn run(ui: Rc<Ui>) {
    assert_eq!(std::env::var("FASTRA_ISOLATED_DISPLAY").as_deref(), Ok("1"));
    let fixture = tempfile::tempdir_in(std::env::var_os("FASTRA_UI_TEST_ROOT").unwrap()).unwrap();
    let path = fixture.path().join("first.txt");
    std::fs::write(&path, "First saved\n").unwrap();
    ui.add_document("First", "First saved\n");
    let first = ui.active().unwrap();
    *first.snapshot.borrow_mut() =
        Some(fastra_io::Snapshot::read(&path, &crate::Cancellation::default()).unwrap());
    first.buffer.insert_at_cursor("Dirty ");
    first.update_label();
    ui.add_document("Second", "Second\n");
    let second = ui.active().unwrap();
    ui.add_document("Third", "Third unsaved\n");
    let third = ui.active().unwrap();
    first.buffer.select_range(
        &first.buffer.iter_at_offset(1),
        &first.buffer.iter_at_offset(5),
    );
    super::activate(&ui, &second);

    let phase = Cell::new(0);
    let ran = Instant::now();
    let pause = Cell::new(ran);
    let saw_marker = Cell::new(false);
    let fixture = std::cell::RefCell::new(Some(fixture));
    glib::timeout_add_local(Duration::from_millis(50), move || {
        assert!(
            ran.elapsed() < Duration::from_secs(16),
            "native tab reorder phase {}",
            phase.get()
        );
        let first_header = crate::chrome::tab_header(&ui, &first);
        let marker = first_header
            .ancestor(gtk::Overlay::static_type())
            .and_then(|area| {
                crate::chrome::children(&area)
                    .into_iter()
                    .find(|child| child.widget_name() == "fastra-tab-insertion-mark")
            })
            .unwrap();
        if pause.get().elapsed() > Duration::from_millis(380)
            && marker.is_mapped()
            && marker.width() > 0
            && !saw_marker.replace(true)
        {
            assert!(marker.width() >= 3 && marker.height() >= 23);
            if phase.get() == 1 {
                crate::git_view::capture(ui.window.upcast_ref(), "tab-reorder-insertion");
            }
        }
        let order = |docs: [&Rc<Document>; 3], count| {
            assert!(Rc::ptr_eq(&ui.active().unwrap(), &second));
            let documents = ui.documents.borrow();
            assert_eq!(documents.len(), count);
            assert_eq!(ui.tabs.n_pages() as usize, count);
            for (index, doc) in docs.iter().enumerate() {
                assert!(Rc::ptr_eq(&documents[index + 1], doc));
                assert_eq!(ui.tabs.page_num(&doc.container), Some(index as u32 + 1));
            }
            let centers = docs.map(|doc| {
                crate::chrome::tab_header(&ui, doc)
                    .compute_bounds(&ui.window)
                    .unwrap()
                    .x()
            });
            assert!(
                centers[0] < centers[1] && centers[1] < centers[2],
                "{centers:?}"
            );
            assert!(first.buffer.is_modified() && first.buffer.can_undo());
            assert_eq!(crate::buffer_text(&first.buffer), "Dirty First saved\n");
            let (start, end) = first.buffer.selection_bounds().unwrap();
            assert_eq!((start.offset(), end.offset()), (1, 5));
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "First saved\n");
            assert!(!marker.is_mapped());
        };
        let start = |source: &gtk::Widget, doc, fraction, cancel| {
            saw_marker.set(false);
            drag(
                source,
                &crate::chrome::tab_header(&ui, doc),
                fraction,
                cancel,
            );
            pause.set(Instant::now());
            phase.set(phase.get() + 1);
        };
        match phase.get() {
            0 if pause.get().elapsed() > Duration::from_millis(400) => {
                order([&first, &second, &third], 4);
                start(&drag_gui_test::title(&ui, &first), &third, 0.85, false);
            }
            1 if pause.get().elapsed() > Duration::from_millis(1350) => {
                assert!(saw_marker.get(), "no insertion mark during the first drag");
                order([&second, &third, &first], 4);
                start(&drag_gui_test::title(&ui, &third), &second, 0.15, false);
            }
            2 if pause.get().elapsed() > Duration::from_millis(1350) => {
                assert!(
                    saw_marker.get(),
                    "no insertion mark during the reverse drag"
                );
                order([&third, &second, &first], 4);
                start(&drag_gui_test::handle(&ui, &first), &third, 0.15, false);
            }
            3 if pause.get().elapsed() > Duration::from_millis(1350) => {
                assert!(
                    saw_marker.get(),
                    "no insertion mark when dragging the file handle"
                );
                order([&first, &third, &second], 4);
                start(&drag_gui_test::title(&ui, &first), &second, 0.85, true);
            }
            4 if pause.get().elapsed() > Duration::from_millis(1350) => {
                assert!(saw_marker.get(), "no insertion mark before cancelling");
                order([&first, &third, &second], 4);
                for index in 1..=12 {
                    ui.add_document(&format!("Overflow document {index}.txt"), "Test\n");
                }
                super::activate(&ui, &second);
                pause.set(Instant::now());
                phase.set(5);
            }
            5 if pause.get().elapsed() > Duration::from_millis(450) => {
                let scroll = first_header
                    .ancestor(gtk::ScrolledWindow::static_type())
                    .unwrap()
                    .downcast::<gtk::ScrolledWindow>()
                    .unwrap();
                let adj = scroll.hadjustment();
                assert!(adj.upper() - adj.page_size() > 200.);
                assert_eq!(adj.value(), adj.lower());
                drag(
                    &drag_gui_test::title(&ui, &first),
                    &scroll.child().unwrap(),
                    0.99,
                    true,
                );
                pause.set(Instant::now());
                phase.set(6);
            }
            6 if pause.get().elapsed() > Duration::from_millis(1450) => {
                let scroll = first_header
                    .ancestor(gtk::ScrolledWindow::static_type())
                    .unwrap()
                    .downcast::<gtk::ScrolledWindow>()
                    .unwrap();
                assert!(
                    scroll.hadjustment().value() > 100.,
                    "near edge did not scroll"
                );
                order([&first, &third, &second], 16);
                fixture.borrow_mut().take();
                println!(
                    "PASS native tab reorder: XTest drag both directions via titles and file handle, visible insertion mark, Escape, scrolling, unchanged active tab, buffer selection, dirty state, Undo and saved bytes"
                );
                std::process::exit(0);
            }
            _ => {}
        }
        glib::ControlFlow::Continue
    });
}
