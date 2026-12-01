use crate::{chrome, close_protocol, editor_options, session, tab_close, Document, Ui};
use gtk::prelude::*;
use std::rc::Rc;

pub(super) fn allowed(source: &Ui, target: &Ui, doc: &Document) -> bool {
    let application = source.window.application();
    if application.is_none()
        || application != target.window.application()
        || !source.window.is_visible()
        || !target.window.is_visible()
        || [source, target].into_iter().any(|ui| {
            ui.close_committed.get() || ui.window_close_dialog.get() || close_protocol::active(ui)
        })
        || doc.comparison.borrow().is_some()
        || doc.saving.get()
        || crate::asset_io::pending()
        || crate::git_pull::pending()
        || doc
            .rich
            .borrow()
            .as_ref()
            .is_some_and(|editor| editor.pending())
        || doc
            .hex_editor
            .borrow()
            .as_ref()
            .is_some_and(|editor| editor.pending())
    {
        return false;
    }
    let path = doc.disk_path();
    let identity = doc.source_identity();
    !target.documents.borrow().iter().any(|open| {
        (path.is_some() && open.disk_path() == path)
            || (identity.is_some() && open.source_identity() == identity)
    })
}

fn remove(ui: &Ui, index: usize) {
    ui.documents.borrow_mut().remove(index);
    ui.tabs.remove_page(Some(index as u32));
}

pub(super) fn move_document(
    source: &Rc<Ui>,
    target: &Rc<Ui>,
    doc: &Rc<Document>,
    from: usize,
    to: usize,
) -> bool {
    if !allowed(source, target, doc) || to > target.documents.borrow().len() {
        return false;
    }
    let Some(source_label) = source.tabs.tab_label(&doc.container) else {
        return false;
    };
    let source_active = source.active();
    let source_view = crate::source_panes::active_view(doc);
    let target_active = target.active();
    let target_placeholder = target_active
        .as_ref()
        .filter(|active| {
            target.documents.borrow().len() == 1
                && active.welcome_placeholder.get()
                && chrome::is_pristine(active)
        })
        .cloned();
    let remaining = source_active
        .as_ref()
        .filter(|active| !Rc::ptr_eq(active, doc))
        .cloned()
        .or_else(|| {
            source
                .tab_mru
                .borrow()
                .iter()
                .rev()
                .filter_map(std::rc::Weak::upgrade)
                .find(|open| {
                    !Rc::ptr_eq(open, doc) && source.tabs.page_num(&open.container).is_some()
                })
        });

    editor_options::document_owner_changing(doc);
    // GTK erlaubt nur einen Elterncontainer. Bis das Ziel die Seite annimmt,
    // hält der Aufrufer das Dokument und wir behalten das alte Tab-Label für die Rückgabe.
    remove(source, from);
    doc.owner.set(target);
    let target_label = tab_close::header(target, doc);
    target.documents.borrow_mut().insert(to, doc.clone());
    target
        .tabs
        .insert_page(&doc.container, Some(&target_label), Some(to as u32));
    if target.tabs.page_num(&doc.container) != Some(to as u32) {
        if let Some(page) = target.tabs.page_num(&doc.container) {
            target.tabs.remove_page(Some(page));
        }
        target.documents.borrow_mut().remove(to);
        doc.owner.set(source);
        source.documents.borrow_mut().insert(from, doc.clone());
        source
            .tabs
            .insert_page(&doc.container, Some(&source_label), Some(from as u32));
        editor_options::document_owner_changed(doc, source);
        if let Some(active) = source_active.as_ref() {
            tab_close::activate(source, active);
        }
        if let Some(active) = target_active.as_ref() {
            tab_close::activate(target, active);
        }
        return false;
    }

    editor_options::document_owner_changed(doc, target);
    crate::markdown_navigation::document_owner_changed(doc, target);
    if let Some(editor) = doc.hex_editor.borrow().as_ref() {
        editor.change_parent(target);
    }
    if let Some(placeholder) = target_placeholder.as_ref() {
        if let Some(index) = target.tabs.page_num(&placeholder.container) {
            remove(target, index as usize);
        }
    }
    source
        .tab_mru
        .borrow_mut()
        .retain(|weak| weak.upgrade().is_some_and(|open| !Rc::ptr_eq(&open, doc)));
    if source.documents.borrow().is_empty() {
        source.add_welcome();
    } else if let Some(active) = remaining.as_ref() {
        tab_close::activate(source, active);
    }
    tab_close::activate(target, doc);

    for ui in [source, target] {
        editor_options::startup::interrupt(ui);
        session::changed(ui);
        ui.invalidate();
        tab_close::remember_active(ui);
        // Die Fußleiste des bewegten Tabs wird zuerst aus dem Quellfenster gelöst.
        chrome::refresh(ui);
    }
    target.window.present();
    if !doc.is_rich_active()
        && source_view.is_some_and(|view| view.is_mapped() && view.grab_focus())
    {
        return true;
    }
    tab_close::focus(target, doc);
    true
}
