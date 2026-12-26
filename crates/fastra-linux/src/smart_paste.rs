//! Markdown-Zwischenablage über den installierten md-clip-Helfer.
use super::{editor_options, git_view, source_panes, text_limits, Language, Ui};
use gtk::prelude::*;
use std::{path::PathBuf, rc::Rc, time::Duration};
use windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber;

fn discover() -> Option<PathBuf> {
    use std::{env, ffi::OsStr, path::Path};
    let resolve = |path: &OsStr| fastra_process::host::resolve_program(path).ok().flatten();
    if let Some(path) = env::var_os("FASTRA_MD_CLIP")
        .filter(|value| Path::new(value).is_absolute())
        .and_then(|value| resolve(&value))
    {
        return Some(path);
    }
    for (variable, suffix) in [
        ("LOCALAPPDATA", "Programs/md-clip/md-clip.exe"),
        ("USERPROFILE", "bin/md-clip.exe"),
    ] {
        if let Some(path) = env::var_os(variable)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .and_then(|path| resolve(path.join(suffix).as_os_str()))
        {
            return Some(path);
        }
    }
    resolve(OsStr::new("md-clip.exe"))
}

pub(super) fn button(ui: &Rc<Ui>) -> gtk::Button {
    let button = gtk::Button::with_label(
        ui.lang
            .text("Als Markdown einfügen", "Smart Paste (Markdown)"),
    );
    button.set_tooltip_text(Some(ui.lang.text(
        "Aus Zwischenablage als Markdown einfügen (Ctrl+Shift+V)",
        "Paste clipboard as Markdown (Ctrl+Shift+V)",
    )));
    let weak = Rc::downgrade(ui);
    button.connect_clicked(move |_| {
        if let Some(ui) = weak.upgrade() {
            if !paste(&ui, false) {
                ui.status.set_text(ui.lang.text(
                    "Zum Einfügen als Markdown einen bearbeitbaren Markdown-Quelltext öffnen.",
                    "Open an editable Markdown source document to paste as Markdown.",
                ));
            }
        }
    });
    button
}

fn markdown(sequence: u32, lang: Language) -> Result<String, String> {
    let tool = discover().ok_or_else(|| lang.text(
        "md-clip.exe wurde nicht gefunden. Installiere md-clip oder setze FASTRA_MD_CLIP auf seinen vollständigen Pfad.",
        "md-clip.exe was not found. Install md-clip or set FASTRA_MD_CLIP to its full path.",
    ).to_owned())?;
    if sequence == 0 || unsafe { GetClipboardSequenceNumber() } != sequence {
        return Err(lang
            .text(
                "Die Zwischenablage hat sich geändert.",
                "The clipboard changed.",
            )
            .into());
    }
    let output = fastra_process::run(
        &tool,
        tool.parent().expect("absolute helper path"),
        &["--quiet".into()],
        fastra_process::Policy {
            timeout: Duration::from_secs(10),
            stdout_bytes: 16 * 1024 * 1024,
            stderr_bytes: 16 * 1024,
            ..Default::default()
        },
        &Default::default(),
        &Default::default(),
    )
    .map_err(|error| error.to_string())?;
    if unsafe { GetClipboardSequenceNumber() } != sequence {
        return Err(lang
            .text(
                "Die Zwischenablage hat sich geändert.",
                "The clipboard changed.",
            )
            .into());
    }
    if !output.success() || output.stdout_truncated {
        return Err(git_view::bytes(&output.stderr));
    }
    String::from_utf8(output.stdout).map_err(|error| error.to_string())
}

pub(super) fn paste_from_keyboard(ui: &Rc<Ui>) -> bool {
    paste(ui, true)
}

fn paste(ui: &Rc<Ui>, require_focus: bool) -> bool {
    let Some(doc) = ui
        .active()
        .filter(|doc| editor_options::markdown_preview::eligible(doc))
    else {
        return false;
    };
    let focused =
        |doc: &crate::Document| source_panes::active_view(doc).is_some_and(|view| view.has_focus());
    if require_focus && !focused(&doc) {
        return false;
    }
    let Some(target) = source_panes::capture(&doc).filter(|target| target.valid(&doc)) else {
        return false;
    };
    let sequence = unsafe { GetClipboardSequenceNumber() };
    let (start, end) = target.offsets();
    let weak_ui = Rc::downgrade(ui);
    let weak_doc = Rc::downgrade(&doc);
    let lang = ui.lang;
    git_view::background(
        move || markdown(sequence, lang),
        move |result| {
            let (Some(ui), Some(doc)) = (weak_ui.upgrade(), weak_doc.upgrade()) else {
                return;
            };
            if !target.valid(&doc) || (require_focus && !focused(&doc)) {
                return;
            }
            let result = result.and_then(|markdown| {
                if unsafe { GetClipboardSequenceNumber() } != sequence {
                    return Err(lang
                        .text(
                            "Die Zwischenablage hat sich geändert.",
                            "The clipboard changed.",
                        )
                        .into());
                }
                if markdown.is_empty() {
                    return Err(lang
                        .text(
                            "Die Zwischenablage enthält kein Markdown.",
                            "The clipboard contains no Markdown.",
                        )
                        .into());
                }
                let mut first = target.buffer.iter_at_offset(start);
                let mut last = target.buffer.iter_at_offset(end);
                let prefix = target
                    .buffer
                    .text(&target.buffer.start_iter(), &first, true);
                let suffix = target.buffer.text(&last, &target.buffer.end_iter(), true);
                let text = [prefix.as_str(), &markdown, suffix.as_str()].concat();
                text_limits::validate(&text, lang)?;
                target.buffer.begin_user_action();
                if start != end {
                    target.buffer.delete(&mut first, &mut last);
                }
                target.buffer.insert(&mut first, &markdown);
                target.buffer.place_cursor(&first);
                target.buffer.end_user_action();
                Ok(())
            });
            if let Err(error) = result {
                ui.status.set_text(&format!(
                    "{} {error}",
                    lang.text(
                        "Markdown-Einfügen fehlgeschlagen.",
                        "Markdown paste failed."
                    )
                ));
            }
        },
    );
    true
}
