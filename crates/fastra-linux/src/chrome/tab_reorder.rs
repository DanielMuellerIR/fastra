use super::{Document, Shell, Ui};
use gtk::{gdk, glib, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
mod transfer;

#[derive(Clone, glib::Boxed)]
#[boxed_type(name = "FastraTabDrag")]
struct TabDrag {
    owner: Weak<Ui>,
    document: Weak<Document>,
}

pub(crate) fn install_source(
    ui: &Rc<Ui>,
    doc: &Rc<Document>,
    widget: &impl IsA<gtk::Widget>,
    show_file_error: bool,
) {
    // Nach außen bietet auch der Tabtitel nur Kopieren des gespeicherten Pfads an.
    let source = gtk::DragSource::builder()
        .actions(gdk::DragAction::COPY)
        .propagation_phase(gtk::PropagationPhase::Capture)
        .build();
    let ui = Rc::downgrade(ui);
    let doc = Rc::downgrade(doc);
    let owner = ui.clone();
    source.connect_drag_begin(move |source, _| {
        if let Some(ui) = owner.upgrade() {
            if let Some(shell) = ui.chrome.borrow().as_ref() {
                shell.tab_drag_source.set(Some(source));
            }
        }
    });
    source.connect_prepare(move |_, _, _| {
        let (ui, doc) = (ui.upgrade()?, doc.upgrade()?);
        position(&ui, &doc)?;
        let tab = gdk::ContentProvider::for_value(
            &TabDrag {
                owner: Rc::downgrade(&ui),
                document: Rc::downgrade(&doc),
            }
            .to_value(),
        );
        let file = crate::tab_close::file_drag_content(&ui, &doc, show_file_error);
        Some(match file {
            Some(file) => gdk::ContentProvider::new_union(&[tab, file]),
            None => tab,
        })
    });
    widget.add_controller(source);
}

pub(crate) fn is_tab_drag(drop: &gdk::Drop) -> bool {
    drop.drag()
        .and_then(|drag| drag.content().value(TabDrag::static_type()).ok())
        .and_then(|value| value.get::<TabDrag>().ok())
        .is_some()
}

fn position(ui: &Ui, doc: &Rc<Document>) -> Option<usize> {
    if !ui.window.is_visible()
        || ui.window_close_dialog.get()
        || crate::application_lifecycle::quit_prompt_active()
        || doc.close_pending.get()
    {
        return None;
    }
    let index = ui.tabs.page_num(&doc.container)? as usize;
    ui.documents
        .borrow()
        .get(index)
        .filter(|item| Rc::ptr_eq(item, doc))
        .map(|_| index)
}

fn destination(
    ui: &Ui,
    shell: &Shell,
    area: &gtk::Overlay,
    x: f32,
    from: Option<usize>,
) -> Option<(usize, f32)> {
    let headers = shell.headers.borrow();
    let documents = ui.documents.borrow();
    if headers.len() != documents.len()
        || documents
            .iter()
            .zip(headers.iter())
            .any(|(doc, (header_doc, _))| header_doc.as_ptr() != Rc::as_ptr(doc))
    {
        return None;
    }
    let rtl = area.direction() == gtk::TextDirection::Rtl;
    let width = area.width() as f32;
    let x = if rtl { width - x } else { x };
    let mut previous_end = None;
    for (index, (_, header)) in headers.iter().enumerate() {
        let bounds = header.compute_bounds(area)?;
        let start = if rtl {
            width - bounds.x() - bounds.width()
        } else {
            bounds.x()
        };
        if x < start + bounds.width() / 2. {
            let gap = previous_end.map_or(start - 3., |end| (end + start) / 2.);
            let to = index - usize::from(from.is_some_and(|from| from < index));
            return (Some(to) != from).then_some((to, gap));
        }
        previous_end = Some(start + bounds.width());
    }
    let to = headers.len() - usize::from(from.is_some());
    (Some(to) != from).then_some((to, previous_end.map_or(10., |end| end + 3.)))
}

fn reorder(ui: &Rc<Ui>, shell: &Shell, doc: &Document, from: usize, to: usize) {
    {
        let mut documents = ui.documents.borrow_mut();
        let moved = documents.remove(from);
        documents.insert(to, moved);
    }
    // GTK behält das aktuelle Seiten-Widget und berechnet dessen Index neu.
    ui.tabs.reorder_child(&doc.container, Some(to as u32));
    {
        let mut headers = shell.headers.borrow_mut();
        let moved = headers.remove(from);
        let previous = to.checked_sub(1).map(|index| &headers[index].1);
        shell.tabs.reorder_child_after(&moved.1, previous);
        headers.insert(to, moved);
    }
    crate::editor_options::startup::interrupt(ui);
    crate::session::changed(ui);
}

fn pointer_in_strip(
    window: &gtk::ApplicationWindow,
    scroll: &gtk::ScrolledWindow,
    area: &gtk::Overlay,
    point: &gtk::graphene::Point,
) -> Option<(f32, f32)> {
    let viewport = scroll.child()?;
    let in_viewport = window.compute_point(&viewport, point)?;
    let in_strip = window.compute_point(area, point)?;
    (in_viewport.x() >= 0.
        && in_viewport.x() < viewport.width() as f32
        && in_viewport.y() >= 0.
        && in_viewport.y() < viewport.height() as f32
        && in_strip.y() >= 0.
        && in_strip.y() < area.height() as f32)
        .then_some((in_viewport.x(), in_strip.x()))
}

pub(super) fn install_target(ui: &Rc<Ui>, region: &gtk::Box) -> gtk::ScrolledWindow {
    let area = gtk::Overlay::new();
    area.set_child(Some(region));
    let marker = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    marker.set_widget_name("fastra-tab-insertion-mark");
    marker.add_css_class("tab-insertion-mark");
    marker.set_halign(gtk::Align::Start);
    marker.set_valign(gtk::Align::Center);
    marker.set_can_target(false);
    marker.set_visible(false);
    area.add_overlay(&marker);
    let scroll = gtk::ScrolledWindow::builder()
        .child(&area)
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hexpand(true)
        .build();

    let target = gtk::DropTarget::new(TabDrag::static_type(), gdk::DragAction::COPY);
    target.set_propagation_phase(gtk::PropagationPhase::Capture);
    target.connect_accept(|_, drop| is_tab_drag(drop));
    target.set_preload(true);
    let feedback = Rc::new(Feedback {
        owner: Rc::downgrade(ui),
        area,
        marker,
        scroll: scroll.downgrade(),
        pointer: Cell::new(None),
        ticker: RefCell::new(None),
    });
    let entered = feedback.clone();
    target.connect_enter(move |target, x, y| {
        let (x, y) = if x == 0. && y == 0. {
            // X11 kann das initiale Crossing ohne Position melden.
            entered.native_position(target).unwrap_or((x, y))
        } else {
            (x, y)
        };
        // GTK kann erneut enter melden, ohne zuvor leave zu senden.
        entered.stop();
        let controller = target.downgrade();
        let state = entered.clone();
        if let Some(scroll) = entered.scroll.upgrade() {
            let last_time = Cell::new(None);
            *entered.ticker.borrow_mut() = Some(scroll.add_tick_callback(move |scroll, clock| {
                let Some(target) = controller.upgrade() else {
                    return glib::ControlFlow::Break;
                };
                let Some((x, y)) = state.pointer.get() else {
                    return glib::ControlFlow::Continue;
                };
                let now = clock.frame_time();
                let elapsed = last_time
                    .replace(Some(now))
                    .map_or(0, |time| (now - time).min(50_000));
                state.update(&target, x, y);
                state.scroll_at_edge(scroll, elapsed as f64 / 1_000_000.);
                glib::ControlFlow::Continue
            }));
        }
        entered.update(target, x, y)
    });
    let moved = feedback.clone();
    target.connect_motion(move |target, x, y| moved.update(target, x, y));
    let left = feedback.clone();
    target.connect_leave(move |_| left.stop());
    target.connect_drop(move |_, value, x, y| {
        feedback.stop();
        let Some(hit) = feedback.drag_info(value, x, y) else {
            return false;
        };
        let Some((to, _)) = hit.destination(&feedback.area) else {
            return false;
        };
        if hit.same_window() {
            reorder(&hit.window, &hit.shell, &hit.document, hit.from, to);
            true
        } else {
            transfer::move_document(&hit.source, &hit.window, &hit.document, hit.from, to)
        }
    });
    // GTK kann das Betreten eines Targets unterhalb des Fensters überspringen,
    // wenn sich die Maus beim Dragstart schon innerhalb desselben Teilbaums befindet.
    let active_target = target.downgrade();
    ui.window.add_controller(target);
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let owner = Rc::downgrade(ui);
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            let source = owner
                .upgrade()
                .and_then(|ui| ui.chrome.borrow().as_ref()?.tab_drag_source.upgrade());
            let drag = source
                .and_then(|source| source.drag())
                .or_else(|| active_target.upgrade()?.current_drop()?.drag());
            if let Some(drag) = drag {
                // Unter X11 beendet der GDK-Abbruch auch den Pointer-Grab.
                // GtkDragSource::drag_cancel allein lässt ihn in GTK 4.14 bestehen.
                drag.emit_by_name::<()>("cancel", &[&gdk::DragCancelReason::UserCancelled]);
                return glib::Propagation::Stop;
            }
        }
        glib::Propagation::Proceed
    });
    ui.window.add_controller(keys);
    scroll
}

struct Feedback {
    owner: Weak<Ui>,
    area: gtk::Overlay,
    marker: gtk::Box,
    scroll: glib::WeakRef<gtk::ScrolledWindow>,
    pointer: Cell<Option<(f64, f64)>>,
    ticker: RefCell<Option<gtk::TickCallbackId>>,
}

struct Hit {
    window: Rc<Ui>,
    shell: Rc<Shell>,
    source: Rc<Ui>,
    document: Rc<Document>,
    from: usize,
    strip_x: f32,
}

impl Hit {
    fn same_window(&self) -> bool {
        Rc::ptr_eq(&self.source, &self.window)
    }

    fn destination(&self, area: &gtk::Overlay) -> Option<(usize, f32)> {
        destination(
            &self.window,
            &self.shell,
            area,
            self.strip_x,
            self.same_window().then_some(self.from),
        )
    }
}

impl Feedback {
    fn native_position(&self, target: &gtk::DropTarget) -> Option<(f64, f64)> {
        let ui = self.owner.upgrade()?;
        let drop = target.current_drop()?;
        let (x, y, _) = drop.surface().device_position(&drop.device())?;
        let (offset_x, offset_y) = ui.window.surface_transform();
        Some((x + offset_x, y + offset_y))
    }

    fn drag_info(&self, value: &glib::Value, x: f64, y: f64) -> Option<Hit> {
        let ui = self.owner.upgrade()?;
        let scroll = self.scroll.upgrade()?;
        let point = gtk::graphene::Point::new(x as f32, y as f32);
        let (_, strip_x) = pointer_in_strip(&ui.window, &scroll, &self.area, &point)?;
        let tab = value.get::<TabDrag>().ok()?;
        let source = tab.owner.upgrade()?;
        let document = tab.document.upgrade()?;
        let from = position(&source, &document)?;
        if !Rc::ptr_eq(&source, &ui) && !transfer::allowed(&source, &ui, &document) {
            return None;
        }
        let shell = ui.chrome.borrow().clone()?;
        Some(Hit {
            window: ui,
            shell,
            source,
            document,
            from,
            strip_x,
        })
    }

    fn update(&self, target: &gtk::DropTarget, x: f64, y: f64) -> gdk::DragAction {
        let hit = target
            .value()
            .and_then(|value| self.drag_info(&value, x, y));
        self.pointer.set(hit.as_ref().map(|_| (x, y)));
        let gap = hit
            .as_ref()
            .and_then(|hit| hit.destination(&self.area))
            .map(|(_, gap)| gap);
        self.marker.set_visible(gap.is_some());
        if let Some(gap) = gap {
            self.marker
                .set_margin_start((gap.round() as i32 - 1).max(0));
        }
        if hit.is_some() {
            gdk::DragAction::COPY
        } else {
            gdk::DragAction::empty()
        }
    }

    fn scroll_at_edge(&self, scroll: &gtk::ScrolledWindow, elapsed: f64) {
        let Some((x, y)) = self.pointer.get() else {
            return;
        };
        let Some(ui) = self.owner.upgrade() else {
            return;
        };
        let point = gtk::graphene::Point::new(x as f32, y as f32);
        let Some((x, _)) = pointer_in_strip(&ui.window, scroll, &self.area, &point) else {
            return;
        };
        let adj = scroll.hadjustment();
        let edge = 24.;
        let direction = if x < edge {
            -1.
        } else if x > adj.page_size() as f32 - edge {
            1.
        } else {
            return;
        };
        adj.set_value(adj.value() + direction * 360. * elapsed);
    }

    fn stop(&self) {
        self.pointer.set(None);
        self.marker.set_visible(false);
        if let Some(ticker) = self.ticker.borrow_mut().take() {
            ticker.remove();
        }
    }
}
