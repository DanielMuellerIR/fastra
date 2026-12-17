use super::*;
use crate::markdown::{external_links, references::markdown_target};

pub(super) fn renderable(href: &str) -> bool {
    // Beim Rendern ist nur die Endung wichtig. Erst beim Öffnen relativ zum Dokument auflösen.
    safe_link(href) || markdown_target(href, Some(std::path::Path::new("source.md"))).is_some()
}

impl RichEditor {
    fn link_origin(&self) -> Option<(Rc<Ui>, Rc<Document>)> {
        let ui = self.ui.upgrade()?;
        let doc = self.bound()?;
        (self.ready.get() && self.view.is_mapped() && Rc::ptr_eq(&doc, &ui.active()?))
            .then_some((ui, doc))
    }

    pub(super) fn close_link_menu(&self) {
        // Borrow vor popdown()/unparent() freigeben, falls `closed` synchron feuert.
        let menu = self.link_popover.borrow_mut().take();
        if let Some(menu) = menu {
            menu.popdown();
            if menu.parent().is_some() {
                menu.unparent();
            }
        }
    }

    pub(super) fn link_menu(self: &Rc<Self>, value: &Value) {
        let (Some((_, doc)), Some(href), Some(x), Some(y)) = (
            self.link_origin(),
            value["href"].as_str(),
            value["x"].as_f64(),
            value["y"].as_f64(),
        ) else {
            return;
        };
        self.close_link_menu();
        let menu = gtk::Popover::new();
        menu.set_parent(&self.view);
        menu.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        let items = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let add = |title: &str, action: fn(&Rc<Self>, &str)| {
            let item = gtk::Button::with_label(title);
            item.add_css_class("flat");
            let weak = Rc::downgrade(self);
            let close = menu.downgrade();
            let href = href.to_owned();
            item.connect_clicked(move |_| {
                if let Some(menu) = close.upgrade() {
                    menu.popdown();
                }
                if let Some(editor) = weak.upgrade().filter(|e| e.link_origin().is_some()) {
                    action(&editor, &href);
                }
            });
            items.append(&item);
        };
        if external_links::allowed_uri(href) {
            let title = if href.to_ascii_lowercase().starts_with("mailto:") {
                self.text("Im Mailprogramm öffnen", "Open in Mail App")
            } else {
                self.text("Im Standardbrowser öffnen", "Open in Default Browser")
            };
            add(title, |editor, uri| {
                let weak = Rc::downgrade(editor);
                editor.link_request.borrow_mut().take();
                editor.link_request.replace(external_links::launch(
                    uri,
                    &editor.status,
                    move || weak.upgrade().and_then(|e| e.link_origin()).is_some(),
                ));
            });
        } else if markdown_target(href, doc.disk_path().as_deref()).is_some() {
            add(
                self.text("Als separate Datei öffnen", "Open as Separate File"),
                Self::open_markdown,
            );
        }
        add(self.text("Link kopieren", "Copy Link"), |editor, href| {
            editor.view.clipboard().set_text(href);
        });
        menu.set_child(Some(&items));
        let weak = Rc::downgrade(self);
        menu.connect_closed(move |menu| {
            if let Some(editor) = weak.upgrade() {
                let mut current = editor.link_popover.borrow_mut();
                if current.as_ref().is_some_and(|open| open == menu) {
                    current.take();
                }
            }
            if menu.parent().is_some() {
                menu.unparent();
            }
        });
        *self.link_popover.borrow_mut() = Some(menu.clone());
        menu.popup();
    }

    fn open_markdown(self: &Rc<Self>, href: &str) {
        let Some((_, doc)) = self.link_origin() else {
            return;
        };
        let origin = doc.disk_path();
        let Some(path) = markdown_target(href, origin.as_deref()) else {
            return;
        };
        let weak = Rc::downgrade(self);
        self.synchronize(
            false,
            Box::new(move |ok| {
                let Some((ui, doc)) = weak.upgrade().and_then(|e| e.link_origin()) else {
                    return;
                };
                if ok && doc.disk_path() == origin {
                    ui.load_path(path);
                }
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn markdown_table_links_keep_their_relative_target() {
        let href = "../Ziel%201.md#abschnitt";
        let document = Path::new("/notes/sub/start.md");
        for prefix in ["", "$x$\n\n"] {
            let source = format!("{prefix}| Titel |\n| --- |\n| [Text]({href}) |\n");
            let rendered = page(&source, "links", false, false).unwrap();
            assert!(rendered.fragment.contains(&format!("href=\"{href}\"")));
        }
        assert_eq!(
            markdown_target(href, Some(document)).as_deref(),
            Some(Path::new("/notes/sub/../Ziel 1.md"))
        );
        assert!(markdown_target(href, None).is_none());
        for blocked in [
            "",
            "   ",
            " javascript:alert(1)//.md",
            " file:///etc/secret.md",
            " //host/share/a.md",
            "https://example.org/a.md",
            "javascript:x.md",
            "//host/file.md",
            "image.png",
            "#a",
            " #a",
            "file://host/a.md",
        ] {
            assert!(markdown_target(blocked, Some(document)).is_none(), "{blocked:?}");
        }
        assert!(!renderable(""));
        assert!(!renderable(" javascript:alert(1)//.md"));
        assert!(!renderable(" file:///etc/secret.md"));
        assert!(!renderable(" //host/share/a.md"));
        for target in ["2026:Notiz.md", "./2026:Notiz.md"] {
            assert!(renderable(target));
            assert_eq!(
                markdown_target(target, Some(document)).as_deref(),
                Some(Path::new("/notes/sub/2026:Notiz.md"))
            );
        }
    }
}
