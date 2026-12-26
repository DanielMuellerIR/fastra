//! Windows-Editoraktionen in bestehenden Menüs und Dialogen.
pub(super) mod gitignore;
mod images;
mod structured;

use crate::{buffer_text, editor_options, git_view, source_panes, text_limits, Ui};
use gtk::prelude::*;
use std::rc::Rc;

fn attach_action(
    menu: &gtk::Box,
    popover: &gtk::Popover,
    ui: &Rc<Ui>,
    label: &str,
    action: impl Fn(&Rc<Ui>) + 'static,
) {
    let button = gtk::Button::with_label(label);
    let weak = Rc::downgrade(ui);
    let popup = popover.downgrade();
    button.connect_clicked(move |_| {
        if let Some(popup) = popup.upgrade() {
            popup.popdown();
        }
        if let Some(ui) = weak.upgrade() {
            action(&ui);
        }
    });
    menu.append(&button);
}

pub(super) fn menu(ui: &Rc<Ui>) -> gtk::MenuButton {
    let lang = ui.lang;
    let menu = gtk::MenuButton::builder()
        .label(lang.text("Textwerkzeuge", "Text tools"))
        .build();
    let popup = gtk::Popover::new();
    let content = git_view::column();
    attach_action(
        &content,
        &popup,
        ui,
        lang.text(
            "Bis zur passenden Klammer auswählen",
            "Select to matching bracket",
        ),
        |ui| {
            if !select_brackets(ui) {
                ui.status.set_text(ui.lang.text(
                    "Keine passende Klammer an der Schreibmarke.",
                    "No matching bracket at the caret.",
                ));
            }
        },
    );
    for (operation, de, en) in [
        (
            structured::Operation::Format,
            "JSON oder XML formatieren",
            "Format JSON or XML",
        ),
        (
            structured::Operation::Lint,
            "JSON oder XML prüfen",
            "Validate JSON or XML",
        ),
        (
            structured::Operation::Minify,
            "JSON oder XML minifizieren",
            "Minify JSON or XML",
        ),
    ] {
        attach_action(&content, &popup, ui, lang.text(de, en), move |ui| {
            structured_edit(ui, operation)
        });
    }
    attach_action(
        &content,
        &popup,
        ui,
        lang.text(
            "Markdown-Bilderordner aufräumen …",
            "Clean up Markdown images folder …",
        ),
        images::preview,
    );
    popup.set_child(Some(&content));
    menu.set_popover(Some(&popup));
    menu
}

pub(super) fn select_brackets(ui: &Rc<Ui>) -> bool {
    use sourceview5::prelude::BufferExt;
    let Some(doc) = ui
        .active()
        .filter(|doc| !editor_options::markdown_preview::eligible(doc))
    else {
        return false;
    };
    let Some(target) = source_panes::capture(&doc).filter(|target| target.valid_for_reading(&doc))
    else {
        return false;
    };
    let caret = target.buffer.cursor_position();
    let at = target.buffer.iter_at_offset(caret);
    let tokens = "()[]{}";
    let (begin, forwards) = [
        at.clone(),
        target.buffer.iter_at_offset(caret.saturating_sub(1)),
    ]
    .into_iter()
    .find_map(|iter| {
        let index = tokens.find(iter.char())?;
        if ["comment", "string"]
            .into_iter()
            .any(|name| target.buffer.iter_has_context_class(&iter, name))
        {
            return None;
        }
        Some((iter, index % 2 == 0))
    })
    .unwrap_or((at, true));
    let Some(index) = tokens.find(begin.char()) else {
        return false;
    };
    if ["comment", "string"]
        .into_iter()
        .any(|name| target.buffer.iter_has_context_class(&begin, name))
    {
        return false;
    }
    let mut stack = vec![index ^ 1];
    let mut end = begin.clone();
    for _ in 0..250_000 {
        if !(if forwards {
            end.forward_char()
        } else {
            end.backward_char()
        }) {
            break;
        }
        let Some(index) = tokens.find(end.char()) else {
            continue;
        };
        if ["comment", "string"]
            .into_iter()
            .any(|name| target.buffer.iter_has_context_class(&end, name))
        {
            continue;
        }
        if (index % 2 == 0) == forwards {
            stack.push(index ^ 1);
        } else if stack.pop() != Some(index) {
            return false;
        } else if stack.is_empty() {
            let (mut anchor, mut cursor) = (begin, end);
            if forwards {
                cursor.forward_char();
            } else {
                anchor.forward_char();
            }
            target.buffer.select_range(&cursor, &anchor);
            target.view.grab_focus();
            return true;
        }
    }
    false
}

fn structured_edit(ui: &Rc<Ui>, operation: structured::Operation) {
    let Some(doc) = ui.active() else { return };
    let Some(target) = source_panes::capture(&doc).filter(|target| target.valid_for_reading(&doc))
    else {
        ui.status.set_text(ui.lang.text(
            "Einen JSON- oder XML-Quelltext öffnen.",
            "Open a JSON or XML source document.",
        ));
        return;
    };
    let source = buffer_text(&target.buffer);
    let (start, end) = target.offsets();
    let (start, end) = if start == end || operation == structured::Operation::Lint {
        (0, source.len())
    } else {
        let byte = |index: i32| {
            source
                .char_indices()
                .nth(index as usize)
                .map_or(source.len(), |(offset, _)| offset)
        };
        (byte(start), byte(end))
    };
    use sourceview5::prelude::BufferExt;
    let format = target
        .buffer
        .language()
        .map(|language| language.id().to_string());
    let lang = ui.lang;
    let owner = Rc::downgrade(ui);
    let doc = Rc::downgrade(&doc);
    git_view::background(
        move || {
            let input = &source[start..end];
            let line = source.as_bytes()[..start]
                .iter()
                .filter(|byte| **byte == b'\n')
                .count();
            let kind = match format.as_deref() {
                Some("json") => structured::Kind::Json,
                Some("xml" | "html") => structured::Kind::Xml,
                _ if input.trim_start().starts_with('<') => structured::Kind::Xml,
                _ => structured::Kind::Json,
            };
            let changed = structured::apply(kind, operation, input, lang).map_err(|error| {
                let (row, column, message) = error;
                format!(
                    "{} {}, {} {column} · {message}",
                    lang.text("Zeile", "Line"),
                    line + row,
                    lang.text("Spalte", "column")
                )
            })?;
            let Some(changed) = changed else {
                return Ok(None);
            };
            let replacement = [&source[..start], &changed, &source[end..]].concat();
            text_limits::validate(&replacement, lang)?;
            Ok(Some(replacement))
        },
        move |result| {
            let (Some(ui), Some(doc)) = (owner.upgrade(), doc.upgrade()) else {
                return;
            };
            if !target.valid_for_reading(&doc) {
                return;
            }
            match result {
                Ok(Some(text)) if target.valid(&doc) => {
                    source_panes::replace_result(&target.buffer, &text)
                }
                Ok(Some(_)) => ui.status.set_text(lang.text(
                    "Das Dokument kann nicht bearbeitet werden.",
                    "The document is not editable.",
                )),
                Ok(None) => ui
                    .status
                    .set_text(lang.text("Syntax gültig.", "Syntax is valid.")),
                Err(error) => ui.status.set_text(&error),
            }
        },
    );
}

pub(super) fn about_button(ui: &Rc<Ui>) -> gtk::Button {
    let lang = ui.lang;
    let button = gtk::Button::with_label(lang.text("Über Fastra …", "About Fastra …"));
    let owner = Rc::downgrade(ui);
    button.connect_clicked(move |_| {
        let Some(ui) = owner.upgrade() else { return };
        let architecture = if cfg!(target_arch = "aarch64") {
            "ARM64"
        } else {
            "x64"
        };
        let gtk = format!(
            "GTK {}.{}.{}",
            gtk::major_version(),
            gtk::minor_version(),
            gtk::micro_version()
        );
        let web = webview2_version().unwrap_or_else(|| {
            lang.text(
                "Laufzeitstatus nicht verfügbar",
                "Runtime status unavailable",
            )
            .into()
        });
        let dialog = gtk::AboutDialog::builder()
            .transient_for(&ui.window)
            .modal(true)
            .program_name("Fastra")
            .version(format!(
                "{} · Windows {architecture}",
                env!("FASTRA_PRODUCT_VERSION")
            ))
            .license_type(gtk::License::MitX11)
            .comments(format!("{gtk}\nWebView2 {web}"))
            .build();
        dialog.present();
    });
    button
}

fn webview2_version() -> Option<String> {
    use windows_sys::Win32::{
        Foundation::FreeLibrary,
        System::{
            Com::CoTaskMemFree,
            LibraryLoader::{
                GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_APPLICATION_DIR,
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            },
        },
    };
    let dll = crate::windows_native::wide("WebView2Loader.dll");
    let handle = unsafe {
        LoadLibraryExW(
            dll.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_APPLICATION_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if handle.is_null() {
        return None;
    }
    let version = (|| {
        let symbol = unsafe {
            GetProcAddress(
                handle,
                c"GetAvailableCoreWebView2BrowserVersionString"
                    .as_ptr()
                    .cast(),
            )
        }?;
        type Query = unsafe extern "system" fn(*const u16, *mut *mut u16) -> i32;
        let query: Query = unsafe { std::mem::transmute(symbol) };
        let mut output = std::ptr::null_mut();
        if unsafe { query(std::ptr::null(), &mut output) } < 0 || output.is_null() {
            return None;
        }
        let length = (0..256).find(|index| unsafe { *output.add(*index) } == 0);
        let result = length.and_then(|length| {
            String::from_utf16(unsafe { std::slice::from_raw_parts(output, length) }).ok()
        });
        unsafe { CoTaskMemFree(output.cast()) };
        result
    })();
    unsafe { FreeLibrary(handle) };
    version
}
