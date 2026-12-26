//! Die vollständige Vorschau hält die Kandidaten- und Referenzbasis fest.
use crate::{
    editor_options, git_view, project_view, rich_editor::asset_refs, windows_native::files,
    Language, Ui,
};
use gtk::prelude::*;
use std::{
    fs::{self, File, OpenOptions},
    io,
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    path::{Path, PathBuf},
    rc::Rc,
};
use windows_sys::Win32::Storage::FileSystem::*;

type Stamp = (u64, u64, u64, i64, i64, i64, u32);
const MAX_ENTRIES: usize = 1024;

#[derive(Debug, PartialEq, Eq)]
struct Candidate {
    path: PathBuf,
    stamp: Stamp,
}

fn candidates(folder: &Path, protection: &asset_refs::Protection) -> io::Result<Vec<Candidate>> {
    let dir = match files::open(folder, true) {
        Ok(dir) => dir,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let folder = files::path(&dir)?;
    let mut list = Vec::new();
    for (index, entry) in fs::read_dir(&folder)?.enumerate() {
        if index >= MAX_ENTRIES {
            return Err(io::Error::other("Images folder limit: 1,024 entries"));
        }
        let entry = entry?;
        let path = entry.path();
        if !entry.file_type()?.is_file()
            || !path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    matches!(
                        ext.to_ascii_lowercase().as_str(),
                        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg"
                    )
                })
        {
            continue;
        }
        let file = files::open(&path, false)?;
        // Dieselbe Windows-Pfadnormalisierung wie für Markdown-Verweise.
        // Der zweite Handle bindet das Ergebnis an die geprüfte NTFS-Datei.
        let canonical = fs::canonicalize(&path)?;
        if fastra_io::file_identity(&file)?
            != fastra_io::file_identity(&files::open(&canonical, false)?)?
        {
            return Err(io::Error::other("Image changed during reference scan"));
        }
        let stamp = files::stamp(&file)?;
        if stamp.6 == 1 && !protection.protects(std::iter::once(canonical)) {
            list.push(Candidate { path, stamp });
        }
    }
    list.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(list)
}

fn delete(
    plan: Vec<Candidate>,
    folder: &Path,
    protection: &asset_refs::Protection,
    lang: Language,
) -> Result<String, String> {
    let stale = || {
        lang.text(
            "Die Dateibasis hat sich geändert. Vorschau erneut öffnen.",
            "The file basis changed. Open the preview again.",
        )
        .to_owned()
    };
    let _folder = files::open(folder, true).map_err(|error| error.to_string())?;
    if candidates(folder, protection).map_err(|error| error.to_string())? != plan {
        return Err(stale());
    }
    let mut files_to_delete: Vec<(&Path, File)> = Vec::new();
    for candidate in &plan {
        let file = OpenOptions::new()
            .access_mode(DELETE | FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&candidate.path)
            .map_err(|error| format!("{} · {error}", project_view::display(&candidate.path)))?;
        fastra_io::check_runtime_file(&file).map_err(|error| error.to_string())?;
        if files::stamp(&file).map_err(|error| error.to_string())? != candidate.stamp {
            return Err(stale());
        }
        files_to_delete.push((&candidate.path, file));
    }
    if !protection.current(&Default::default()) {
        return Err(stale());
    }
    let mut results = Vec::new();
    for (path, file) in files_to_delete {
        let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
        let ok = unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfo,
                (&disposition as *const FILE_DISPOSITION_INFO).cast(),
                size_of_val(&disposition) as u32,
            )
        } != 0;
        let error = (!ok).then(io::Error::last_os_error);
        drop(file);
        let path = project_view::display(path);
        results.push(match error {
            None => format!("{} {path}", lang.text("Entfernt", "Removed")),
            Some(error) => format!("{} {path} · {error}", lang.text("Erhalten", "Retained")),
        });
    }
    Ok(results.join("\n"))
}

pub(super) fn preview(ui: &Rc<Ui>) {
    let lang = ui.lang;
    let Some(doc) = ui
        .active()
        .filter(|doc| editor_options::markdown_preview::eligible(doc) && !doc.saving.get())
    else {
        ui.status.set_text(lang.text(
            "Zuerst das Markdown-Dokument speichern.",
            "Save the Markdown document first.",
        ));
        return;
    };
    let Some(path) = doc.disk_path() else {
        ui.status.set_text(lang.text(
            "Zuerst das Markdown-Dokument speichern.",
            "Save the Markdown document first.",
        ));
        return;
    };
    // Für geöffnete Rich-Dokumente kann der Bild-Undo-Verlauf weitere
    // Referenzen halten, die im gespeicherten Quelltext fehlen.
    if editor_options::markdown_preview::owners()
        .iter()
        .any(|(_, doc)| {
            doc.rich.borrow().is_some()
                && doc
                    .disk_path()
                    .and_then(|path| path.parent().map(Path::to_owned))
                    .as_deref()
                    == path.parent()
        })
    {
        ui.status.set_text(lang.text(
            "Schließe zuerst die Rich-Markdown-Tabs für diesen Ordner.",
            "Close the Rich Markdown tabs for this folder first.",
        ));
        return;
    }
    let Some(folder) = path.parent().map(|parent| parent.join("images")) else {
        return;
    };
    let open = asset_refs::capture(&doc);
    let mut texts = open.texts.clone();
    let mut complete = open.complete;
    // capture hält die Revision des aktiven Dokuments fest und lässt dessen
    // Text aus. Sowohl die aktuelle Fassung als auch die Datei sind relevant.
    if doc.buffer.char_count() <= 262_144 {
        let text = crate::buffer_text(&doc.buffer);
        if texts.iter().map(|(_, text)| text.len()).sum::<usize>() + text.len() <= 8 * 1024 * 1024 {
            texts.push((path.clone(), text));
        } else {
            complete = false;
        }
    } else {
        complete = false;
    }
    let basis_folder = folder.clone();
    let weak = Rc::downgrade(ui);
    git_view::background(
        move || {
            let path = fs::canonicalize(path).map_err(|error| error.to_string())?;
            let protection =
                asset_refs::Protection::scan(&path, &texts, complete, &Default::default());
            let plan = candidates(&basis_folder, &protection).map_err(|error| error.to_string())?;
            Ok((plan, protection))
        },
        move |result| {
            let Some(ui) = weak
                .upgrade()
                .filter(|ui| ui.window.is_visible() && open.current())
            else {
                return;
            };
            let (plan, protection) = match result {
                Ok((plan, protection)) if !plan.is_empty() => (plan, protection),
                Ok(_) => {
                    ui.status.set_text(lang.text(
                        "Keine entfernbaren Dateien im Bilderordner gefunden.",
                        "No removable files found in the images folder.",
                    ));
                    return;
                }
                Err(error) => {
                    ui.status.set_text(&error);
                    return;
                }
            };
            let window = git_view::window(
                &ui,
                lang.text("Vorschau · Bilderordner", "Preview · Images folder"),
                true,
            );
            let root = git_view::column();
            root.append(&git_view::label(lang.text(
            "Die folgenden Dateien werden dauerhaft entfernt. Die Vorschau wird vor dem Entfernen erneut geprüft.",
            "These files will be permanently removed. Fastra rechecks the preview before removing them.",
        )));
            let list = git_view::output();
            list.buffer().set_text(
                &plan
                    .iter()
                    .map(|item| project_view::display(&item.path))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            let scroll = git_view::scroll(&list);
            scroll.set_min_content_height(260);
            root.append(&scroll);
            let apply = gtk::Button::with_label(
                lang.text("Angezeigte Dateien entfernen", "Remove listed files"),
            );
            let close = gtk::Button::with_label(lang.text("Schließen", "Close"));
            root.append(&apply);
            root.append(&close);
            let weak = window.downgrade();
            close.connect_clicked(move |_| {
                if let Some(window) = weak.upgrade() {
                    window.close();
                }
            });
            let result_view = list.downgrade();
            let ticket = std::cell::RefCell::new(Some((plan, protection)));
            apply.connect_clicked(move |button| {
                let Some((plan, protection)) = ticket.borrow_mut().take() else {
                    return;
                };
                button.set_sensitive(false);
                if !open.current() {
                    if let Some(view) = result_view.upgrade() {
                        view.buffer().set_text(
                            lang.text("Die Vorschau ist veraltet.", "The preview is out of date."),
                        );
                    }
                    return;
                }
                let folder = folder.clone();
                let view = result_view.clone();
                git_view::background(
                    move || delete(plan, &folder, &protection, lang),
                    move |result| {
                        if let Some(view) = view.upgrade() {
                            view.buffer()
                                .set_text(&result.unwrap_or_else(|error| error));
                        }
                    },
                );
            });
            window.set_child(Some(&root));
            window.present();
        },
    );
}
