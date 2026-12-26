use super::MarkdownView;
use crate::Language;
use gtk::{gio, glib, prelude::*};
use std::{cell::RefCell, rc::Rc};
#[cfg(unix)]
mod portal;
use crate::web::ViewExt as _;

pub(crate) fn allowed_uri(value: &str) -> bool {
    if value.bytes().any(|byte| byte < 0x20 || byte == 0x7f) {
        return false;
    }
    let Ok(uri) = glib::Uri::parse(value, glib::UriFlags::NONE) else {
        return false;
    };
    match uri.scheme().to_ascii_lowercase().as_str() {
        "http" | "https" => uri.host().is_some_and(|host| !host.is_empty()),
        "mailto" => !uri.path().is_empty(),
        _ => false,
    }
}

pub(super) fn install(preview: &Rc<MarkdownView>) {
    let pending = Rc::new(RefCell::new(None::<Request>));
    let pending_unmap = pending.clone();
    preview.view.connect_unmap(move |_| {
        pending_unmap.borrow_mut().take();
    });
    let weak = Rc::downgrade(preview);
    preview.view.connect_external_link(move |uri| {
        if !allowed_uri(uri) {
            return;
        }
        let Some(preview) = weak
            .upgrade()
            .filter(|preview| preview.visible.get() && preview.view.is_mapped())
        else {
            return;
        };
        let generation = preview.generation.get();
        if preview.rendered.borrow().is_none() {
            return;
        }
        let weak = Rc::downgrade(&preview);
        pending.borrow_mut().take();
        *pending.borrow_mut() = launch(uri, &preview.status, move || {
            weak.upgrade().is_some_and(|preview| {
                preview.generation.get() == generation
                    && preview.visible.get()
                    && preview.view.is_mapped()
            })
        });
    });
}

pub(crate) struct Request {
    #[cfg(unix)]
    _pending: portal::Pending,
    #[cfg(windows)]
    cancel: gio::Cancellable,
}

#[cfg(windows)]
impl Drop for Request {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

pub(crate) fn launch(
    uri: &str,
    status: &gtk::Label,
    alive: impl Fn() -> bool + 'static,
) -> Option<Request> {
    if !allowed_uri(uri) {
        return None;
    }
    let german = Language::from_environment().0;
    let label = status.downgrade();
    let alive = Rc::new(alive);
    #[cfg(unix)]
    if std::env::var("FASTRA_NATIVE_RUNTIME").as_deref() == Ok("1") {
        let check = alive.clone();
        let request = portal::open(
            uri,
            move || check(),
            move |result| {
                if let (Err(error), Some(label)) = (result, label.upgrade()) {
                    if alive() {
                        label.set_text(&error.message(german));
                    }
                }
            },
        );
        return Some(Request { _pending: request });
    }
    #[cfg(windows)]
    {
        let lang = Language(german);
        let parent = status.root()?.downcast::<gtk::Window>().ok()?;
        let cancel = gio::Cancellable::new();
        let uri = uri.to_owned();
        let dialog = gtk::AlertDialog::builder()
            .modal(true)
            .message(lang.text("Externen Link öffnen?", "Open external link?"))
            .detail(&uri)
            .buttons([
                lang.text("Abbrechen", "Cancel"),
                lang.text("Öffnen", "Open"),
            ])
            .cancel_button(0)
            .default_button(0)
            .build();
        dialog.choose(Some(&parent), Some(&cancel), move |result| {
            if matches!(result, Ok(1)) && alive() {
                launch_system(&uri, german, label, alive);
            }
        });
        Some(Request { cancel })
    }
    #[cfg(unix)]
    {
        launch_system(uri, german, label, alive);
        None
    }
}

fn launch_system(
    uri: &str,
    german: bool,
    label: glib::WeakRef<gtk::Label>,
    alive: Rc<dyn Fn() -> bool>,
) {
    let context = gtk::gdk::Display::default().map(|display| display.app_launch_context());
    gio::AppInfo::launch_default_for_uri_async(
        uri,
        context.as_ref(),
        gio::Cancellable::NONE,
        move |result| {
            if let (Err(error), Some(label)) = (result, label.upgrade()) {
                if alive() {
                    let message = if german {
                        "Link konnte nicht geöffnet werden"
                    } else {
                        "Could not open link"
                    };
                    label.set_text(&format!("{message}: {error}"));
                }
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_complete_external_web_or_mail_links_are_allowed() {
        for uri in [
            "https://example.invalid/path?q=1#fragment",
            "HTTP://example.invalid/",
            "mailto:person@example.invalid?body=line%0Abreak",
        ] {
            assert!(allowed_uri(uri), "{uri}");
        }
        for uri in [
            "javascript:alert(1)",
            "data:text/html,hi",
            "file:///tmp/a",
            "fastra-preview://document/page",
            "//example.invalid",
            "https:",
            "mailto:",
            "mailto:?subject=test",
            "https://example.invalid/\n",
            "\thttps://example.invalid",
            "https://example.invalid/\0",
        ] {
            assert!(!allowed_uri(uri), "{uri}");
        }
    }
}
