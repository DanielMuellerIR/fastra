#[cfg(debug_assertions)]
use super::project_view;
use super::{git_view, Ui};
#[cfg(windows)]
use gtk::glib;
use gtk::{gio, prelude::*};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    rc::{Rc, Weak},
};

const MAX_ITEMS: usize = 32;
struct Items {
    files: Vec<PathBuf>,
    project: Option<PathBuf>,
}
fn inspect(paths: Vec<PathBuf>) -> Result<Items, String> {
    if paths.is_empty() || paths.len() > MAX_ITEMS {
        return Err("1–32".into());
    }
    let mut seen = HashSet::new();
    let mut items = Items {
        files: Vec::new(),
        project: None,
    };
    for path in paths {
        #[cfg(windows)]
        let path = {
            let path = if path.is_absolute() {
                path
            } else {
                std::env::current_dir()
                    .map_err(|e| e.to_string())?
                    .join(path)
            };
            fastra_io::check_runtime_path(&path).map_err(|e| e.to_string())?;
            path
        };
        let path = fastra_io::canonicalize_local(&path).map_err(|e| e.to_string())?;
        if !seen.insert(path.clone()) {
            continue;
        }
        let metadata = std::fs::metadata(&path).map_err(|e| e.to_string())?;
        if metadata.is_file() {
            items.files.push(path);
        } else if metadata.is_dir() && items.project.is_none() {
            items.project = Some(path);
        } else {
            return Err("Regular files and at most one directory required".into());
        }
    }
    Ok(items)
}
struct StartupLoad {
    ui: Weak<Ui>,
    // Der Ladeauftrag hält das Ticket bis zur Übernahme, Ablehnung oder zum
    // Abbruch. Währenddessen kann das Dokument im Fenster noch keinen Pfad melden.
    ticket: Weak<()>,
}

#[derive(Default)]
pub(super) struct StartupLoads(RefCell<HashMap<PathBuf, StartupLoad>>);
impl StartupLoads {
    pub(super) fn active(&self) -> bool {
        let mut paths = self.0.borrow_mut();
        paths.retain(|_, load| {
            load.ticket.strong_count() > 0
                && load.ui.upgrade().is_some_and(|ui| ui.window.is_visible())
        });
        !paths.is_empty()
    }

    pub(super) fn clear(&self) {
        self.0.borrow_mut().clear();
    }

    fn contains(&self, path: &Path) -> bool {
        self.0.borrow().contains_key(path)
    }

    fn track(&self, path: &Path, ui: &Rc<Ui>) -> Rc<()> {
        let ticket = Rc::new(());
        self.0.borrow_mut().insert(
            path.to_path_buf(),
            StartupLoad {
                ui: Rc::downgrade(ui),
                ticket: Rc::downgrade(&ticket),
            },
        );
        ticket
    }
}
fn open_items(
    ui: &Rc<Ui>,
    items: Items,
    current: impl Fn() -> bool + Clone + 'static,
    startup: Option<&StartupLoads>,
) {
    ui.status.set_text(ui.lang.text(
        "Geprüfte Auswahl öffnen; Dateien erhalten eigene Tabs, ein Ordner den Projektbaum.",
        "Opening checked selection; files use separate tabs and a folder uses the project tree.",
    ));
    if let Some(path) = items.project {
        super::import_view::route_open(ui, path, None, Rc::new(current.clone()), None);
    }
    // Alle Pfade sofort reservieren. Nur der jeweils erste Auftrag liest,
    // damit weder das Importformat noch die Dateigröße die Tabfolge bestimmt.
    let files = items
        .files
        .into_iter()
        .map(|path| {
            let ticket = startup.map(|startup| startup.track(&path, ui));
            (path, ticket)
        })
        .collect();
    Selection {
        ui: Rc::downgrade(ui),
        current: Rc::new(current),
        files,
    }
    .next_file();
}

struct Selection {
    ui: Weak<Ui>,
    current: Rc<dyn Fn() -> bool>,
    files: std::collections::VecDeque<(PathBuf, Option<Rc<()>>)>,
}

// Auch bei Lesefehlern und abgebrochenen Importdialogen gibt der letzte
// Besitzer den nächsten Auftrag frei. Nicht in einem GTK-Abbau rückrufen.
struct ContinueSelection(Option<Selection>);
impl Drop for ContinueSelection {
    fn drop(&mut self) {
        if let Some(selection) = self.0.take() {
            gtk::glib::idle_add_local_once(move || selection.next_file());
        }
    }
}

impl Selection {
    fn next_file(mut self) {
        let Some(ui) = self.ui.upgrade() else { return };
        if !ui.window.is_visible() || !(self.current)() {
            return;
        }
        let Some((path, ticket)) = self.files.pop_front() else { return };
        let current = self.current.clone();
        let pending = ContinueSelection((!self.files.is_empty()).then_some(self));
        ui.load_path_owned(
            path,
            Rc::new(move || {
                let _keep = (&ticket, &pending);
                current()
            }),
        );
    }
}
struct State {
    ui: std::rc::Weak<Ui>,
    generation: Cell<u64>,
}
impl State {
    fn cancel(&self) {
        self.generation.set(self.generation.get().wrapping_add(1));
    }
    fn request(self: &Rc<Self>, files: &[gio::File]) -> bool {
        let Some(ui) = self.ui.upgrade().filter(|ui| ui.window.is_visible()) else {
            return false;
        };
        self.cancel();
        let generation = self.generation.get();
        if files.is_empty() || files.len() > MAX_ITEMS {
            ui.status.set_text(ui.lang.text(
                "Öffnen abgewiesen: 1–32 lokale Dateien und höchstens ein Ordner pro Vorgang.",
                "Open refused: 1–32 local files and at most one folder per operation.",
            ));
            return false;
        }
        let paths: Option<Vec<PathBuf>> = files.iter().map(gio::File::path).collect();
        let Some(paths) = paths else {
            ui.status.set_text(ui.lang.text(
                "Nur lokale Dateien und Ordner öffnen; entfernte Adressen werden nicht geladen.",
                "Only local files and folders can be opened; remote addresses are not loaded.",
            ));
            return false;
        };
        ui.status.set_text(ui.lang.text(
            "Lokale Dateien prüfen … Ordner werden als Projekt geöffnet.",
            "Checking local files … Folders open as projects.",
        ));
        let state = self.clone();
        git_view::background(
            move || inspect(paths),
            move |result| {
                let Some(ui) = state
                    .ui
                    .upgrade()
                    .filter(|ui| ui.window.is_visible() && state.generation.get() == generation)
                else {
                    return;
                };
                match result {
                Ok(items) => open_items(&ui, items, move || state.generation.get() == generation, None),
                Err(error) => ui.status.set_text(&format!("{} {error}", ui.lang.text("Öffnen abgewiesen; reguläre Dateien und höchstens ein Ordner erforderlich:", "Open refused; regular files and at most one folder required:"))),
            }
            },
        );
        true
    }
}
fn state(ui: &Rc<Ui>) -> Rc<State> {
    let state = Rc::new(State {
        ui: Rc::downgrade(ui),
        generation: Cell::new(0),
    });
    let weak = Rc::downgrade(&state);
    ui.window.connect_visible_notify(move |window| {
        if !window.is_visible() {
            if let Some(state) = weak.upgrade() {
                state.cancel();
            }
        }
    });
    state
}
pub(super) fn open_files(ui: &Rc<Ui>, files: &[gio::File]) {
    state(ui).request(files);
}
pub(crate) type InitialDocument = (PathBuf, crate::viewer::Loaded);
type LoadedPath = (PathBuf, Result<crate::viewer::Loaded, crate::viewer::Error>);

pub(super) fn open_after_restore(
    files: Vec<gio::File>,
    during_start: bool,
    startup: Rc<StartupLoads>,
    current: impl Fn() -> bool + 'static,
    create: impl FnOnce(Option<InitialDocument>) -> Rc<Ui> + 'static,
    done: impl FnOnce() + 'static,
) {
    let current = Rc::new(current);
    let paths: Option<Vec<_>> = files.iter().map(gio::File::path).collect();
    git_view::background(
        move || inspect(paths.unwrap_or_default()),
        after_quit::<Items>(current.clone(), move |result| {
            let Ok(mut items) = result else {
                open_files(&create(None), &files);
                done();
                return;
            };
            let mut target = None;
            // Bei einer gemeinsamen Ordner-/Dateiauswahl gehören die Tabs in
            // das neue Projektfenster.
            if during_start && items.project.is_none() {
                startup.active();
                let windows = super::application_lifecycle::ordinary_windows().unwrap_or_default();
                items.files.retain(|path| {
                    for ui in windows.iter().filter(|ui| ui.window.is_visible()) {
                        let doc = ui
                            .documents
                            .borrow()
                            .iter()
                            .find(|doc| {
                                doc.comparison.borrow().is_none()
                                    && doc.disk_path().as_ref() == Some(path)
                            })
                            .cloned();
                        if let Some(doc) = doc {
                            target = Some((ui.clone(), doc));
                            return false;
                        }
                    }
                    !startup.contains(path)
                });
            }
            if items.project.is_none() && items.files.is_empty() {
                if let Some((ui, doc)) = target {
                    super::tab_close::activate(&ui, &doc);
                    ui.window.present();
                    super::tab_close::focus(&ui, &doc);
                }
            } else if items.project.is_none()
                && items.files.len() == 1
                && crate::import_view::plain_text(&items.files[0])
            {
                // Erst nach dem Abgleich mit der wiederhergestellten Sitzung lesen.
                // Das erste sichtbare Fenster enthält sofort das Dokument. Ein
                // nachträglicher Tabtausch kann AccessKit unter Windows beim
                // Aufbau des ersten Bedienungshilfenbaums zum Absturz bringen.
                let path = items.files.remove(0);
                git_view::background(
                    move || {
                        let loaded = crate::viewer::load(&path, None, &Default::default());
                        #[cfg(all(debug_assertions, unix))]
                        crate::application_lifecycle::hold_worker("single-open");
                        Ok((path, loaded))
                    },
                    after_quit::<LoadedPath>(current, move |result| {
                        match result {
                            Ok((path, Ok(loaded))) => {
                                create(Some((path, loaded)));
                            }
                            Ok((path, Err(error))) => {
                                // Erst das Fenster samt Statusanzeige einrichten.
                                let ui = create(None);
                                ui.status.set_text(&format!(
                                    "{}: {}: {}",
                                    ui.lang.text("Datei nicht geöffnet", "File not opened"),
                                    crate::project_view::display(&path),
                                    error.message(ui.lang.0)
                                ));
                            }
                            Err(error) => create(None).status.set_text(&error),
                        }
                        done();
                    }),
                );
                return;
            } else {
                let ui = create(None);
                let owner = state(&ui);
                let generation = owner.generation.get();
                open_items(
                    &ui,
                    items,
                    move || current() && owner.generation.get() == generation,
                    during_start.then_some(startup.as_ref()),
                );
            }
            done();
        }),
    );
}
fn after_quit<T: 'static>(
    current: Rc<impl Fn() -> bool + 'static>,
    deliver: impl FnOnce(Result<T, String>) + 'static,
) -> impl FnOnce(Result<T, String>) {
    move |result| {
        // Alte Worker aus einem abgeschlossenen Beenden dürfen keinen noch
        // gültigen Auftrag verdrängen, wenn inzwischen wieder beendet wird.
        if current() {
            super::application_lifecycle::finish_open(move || deliver(result));
        }
    }
}

pub(super) fn install(ui: &Rc<Ui>) {
    let state = state(ui);
    let target = gtk::DropTarget::new(
        gtk::gdk::FileList::static_type(),
        gtk::gdk::DragAction::COPY,
    );
    target.set_propagation_phase(gtk::PropagationPhase::Capture);
    // Fastra-Tabs werden ausschließlich von der Tableiste angenommen.
    target.connect_accept(move |target, drop| {
        drop.actions().intersects(target.actions())
            && drop
                .formats()
                .contains_type(gtk::gdk::FileList::static_type())
            && !super::chrome::tab_reorder::is_tab_drag(drop)
    });
    let weak = Rc::downgrade(ui);
    target.connect_drop(move |_, value, x, y| {
        if crate::application_lifecycle::quit_prompt_active() {
            return false;
        }
        value.get::<gtk::gdk::FileList>().is_ok_and(|list| {
            let files = list.files();
            if weak
                .upgrade()
                .is_some_and(|ui| crate::rich_editor::drop_files_at(&ui, &files, x, y))
            {
                return true;
            }
            state.request(&files)
        })
    });
    ui.window.add_controller(target);
}

#[cfg(all(debug_assertions, unix))]
mod gui_test;
#[cfg(all(debug_assertions, unix))]
pub(super) use gui_test::run;
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn local_drop_plan_preserves_raw_paths_deduplicates_and_rejects_whole_invalid_input() {
        use std::os::unix::{ffi::OsStringExt, fs::symlink};
        let root = tempfile::tempdir().unwrap();
        let file = root
            .path()
            .join(std::ffi::OsString::from_vec(b"a#%\\\n\xff".to_vec()));
        std::fs::write(&file, b"unchanged").unwrap();
        let alias = root.path().join("alias");
        symlink(&file, &alias).unwrap();
        let a = root.path().join("a");
        let b = root.path().join("b");
        std::fs::create_dir(&a).unwrap();
        std::fs::create_dir(&b).unwrap();
        let plan = inspect(vec![file.clone(), alias, a.clone()]).unwrap();
        assert_eq!(plan.files, vec![file.clone()]);
        assert_eq!(plan.project, Some(a.clone()));
        assert!(inspect(vec![file.clone(), root.path().join("missing")]).is_err());
        assert!(inspect(vec![a, b]).is_err());
        let fifo = root.path().join("fifo");
        let path = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
        assert!(inspect(vec![fifo]).is_err());
        assert!(inspect(vec![file.clone(); MAX_ITEMS + 1]).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"unchanged");
    }
}

#[cfg(windows)]
pub(crate) fn open_web_url(parent: &impl IsA<gtk::Native>, address: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let uri = glib::Uri::parse(address, glib::UriFlags::NONE).map_err(|error| error.to_string())?;
    if !matches!(uri.scheme().as_str(), "http" | "https")
        || uri.host().is_none_or(|host| host.is_empty())
        || uri.userinfo().is_some()
        || address
            .chars()
            .any(|character| character.is_control() || matches!(character, '\\' | '"'))
    {
        return Err("Only absolute HTTP and HTTPS addresses are supported".into());
    }
    let address = crate::windows_native::wide(&uri.to_string());
    let open = crate::windows_native::wide("open");
    let result = unsafe {
        ShellExecuteW(
            crate::windows_native::hwnd(parent).unwrap_or(std::ptr::null_mut()),
            open.as_ptr(),
            address.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    if result <= 32 {
        Err(format!("Windows Shell {result}"))
    } else {
        Ok(())
    }
}

#[cfg(all(test, windows))]
#[test]
fn desktop_open_deduplicates_verbatim_and_snapshot_paths() {
    let dir = tempfile::tempdir_in(".").unwrap();
    let file = dir.path().join("test.txt");
    std::fs::write(&file, "test").unwrap();
    let verbatim = std::fs::canonicalize(&file).unwrap();
    let snapshot =
        fastra_io::Snapshot::read(&verbatim, &fastra_core::Cancellation::default()).unwrap();
    let result = inspect(vec![verbatim, snapshot.path()]).unwrap();
    assert_eq!(result.files, [snapshot.path()]);
}
