//! Eine native GApplication pro Desktop-Sitzung, mit gemeinsamem Fensterinventar.
use super::{build_window, local_control, Ui};
use glib::translate::ToGlibPtr;
use gtk::{gio, glib, prelude::*};
use std::{cell::RefCell, rc::Rc};
#[cfg(windows)]
#[path = "windows_native/instance.rs"]
mod instance;
#[cfg(windows)]
thread_local! {
    static PRIMARY: RefCell<Option<instance::Primary>> = const { RefCell::new(None) };
}
mod quit;
pub(super) use quit::{
    abort as abort_quit, finish_open, ordinary_windows, prompt_active as quit_prompt_active,
    in_progress as quit_in_progress, request as request_quit, shortcut as quit_shortcut,
};

#[cfg(windows)]
pub(super) enum ForwardOutcome {
    Primary,
    Forwarded(glib::ExitCode),
}

#[cfg(windows)]
pub(super) fn windows_instance() -> std::io::Result<ForwardOutcome> {
    match instance::elect()? {
        instance::Election::Primary(primary) => {
            PRIMARY.with(|slot| *slot.borrow_mut() = Some(primary));
            Ok(ForwardOutcome::Primary)
        }
        instance::Election::Forwarded(code) => Ok(ForwardOutcome::Forwarded(code)),
    }
}

type ServiceHold = Rc<RefCell<Option<gio::ApplicationHoldGuard>>>;

fn service_option_error(local: bool, external: bool, has_paths: bool) -> Option<&'static str> {
    if local && external {
        Some("--local-control-service and --external-diff-service cannot be used together.")
    } else if (local || external) && has_paths {
        Some("Service options cannot be combined with file arguments.")
    } else {
        None
    }
}

fn dispatch_service(
    app: &gtk::Application,
    hold: &ServiceHold,
    local_control_service: bool,
    external_diff_service: bool,
    has_paths: bool,
) -> Option<Result<(), String>> {
    if let Some(error) =
        service_option_error(local_control_service, external_diff_service, has_paths)
    {
        return Some(Err(error.into()));
    }
    if external_diff_service {
        #[cfg(windows)]
        if let Err(error) = super::external_diff::service_ready() {
            return Some(Err(error));
        }
        let hold = app.hold();
        glib::timeout_add_local_once(std::time::Duration::from_secs(11), move || drop(hold));
    } else if local_control_service {
        if let Err(error) = local_control::service_ready() {
            return Some(Err(error));
        }
        if hold.borrow().is_none() {
            *hold.borrow_mut() = Some(app.hold());
        }
    } else {
        return None;
    }
    Some(Ok(()))
}

#[cfg(windows)]
struct InstalledInstance {
    primary: Rc<instance::Primary>,
    source: Rc<RefCell<Option<glib::SourceId>>>,
}

#[cfg(windows)]
fn install_instance(app: &gtk::Application, service_hold: &ServiceHold) -> Option<InstalledInstance> {
    let primary = Rc::new(PRIMARY.with(|slot| slot.borrow_mut().take())?);
    let source = Rc::new(RefCell::new(None));
    let installed = source.clone();
    let dispatch = Rc::downgrade(&primary);
    let service_hold = service_hold.clone();
    app.connect_startup(move |app| {
        let Some(primary) = dispatch.upgrade() else {
            return;
        };
        let app = app.downgrade();
        let service_hold = service_hold.clone();
        *installed.borrow_mut() = Some(glib::timeout_add_local(
            std::time::Duration::from_millis(15),
            move || {
                if let Some(app) = app.upgrade() {
                    primary.dispatch_pending(|request| {
                        if let Some(result) = dispatch_service(
                            &app,
                            &service_hold,
                            request.local_control_service,
                            request.external_diff_service,
                            !request.paths.is_empty(),
                        ) {
                            return result;
                        }
                        if request.activate {
                            app.activate();
                        } else {
                            let files: Vec<_> =
                                request.paths.iter().map(gio::File::for_path).collect();
                            app.open(&files, "");
                        }
                        Ok(())
                    });
                }
                glib::ControlFlow::Continue
            },
        ));
    });
    Some(InstalledInstance { primary, source })
}

pub(super) fn quit_button(ui: &Rc<Ui>, toolbar: &gtk::FlowBox) {
    let button = gtk::Button::with_label(ui.lang.text("Fastra beenden", "Quit Fastra"));
    button.set_tooltip_text(Some(ui.lang.text(
        "Alle Fastra-Fenster sicher schließen (Ctrl+Shift+Q)",
        "Safely close all Fastra windows (Ctrl+Shift+Q)",
    )));
    button.connect_clicked(|_| request_quit());
    toolbar.insert(&button, -1);
}

pub(super) fn install(app: &gtk::Application) {
    super::editor_options::zoom::install(app);
    super::editor_options::printing::install(app);
    super::editor_options::appearance::install(app);
    super::editor_options::reading_font::install(app);
    super::editor_options::markdown_preview::install(app);
    super::editor_options::markdown_mode::install(app);
    app.add_main_option(
        "local-control-service",
        glib::Char::from(0),
        glib::OptionFlags::HIDDEN,
        glib::OptionArg::None,
        "Run the local read-only controller without opening an editor window",
        None,
    );
    app.add_main_option(
        "external-diff-service",
        glib::Char::from(0),
        glib::OptionFlags::HIDDEN,
        glib::OptionArg::None,
        "Receive external read-only comparisons without opening an editor",
        None,
    );
    let windows: Rc<RefCell<Vec<Rc<Ui>>>> = Rc::default();
    quit::install(app, &windows);
    let states = windows.clone();
    let factory: super::editor_options::startup::WindowFactory = Rc::new(move |app, initial| {
        let ui = build_window(app, initial);
        local_control::register(&ui);
        states.borrow_mut().push(ui.clone());
        ui
    });
    super::editor_options::startup::install(app, factory);
    app.connect_activate(super::editor_options::startup::activate);
    app.connect_open(|app, files, _| super::editor_options::startup::open(app, files));
    let states = windows.clone();
    app.connect_window_removed(move |_, window| {
        // close-request kann wegen ungesicherter Änderungen abgewiesen werden.
        // Erst GTKs tatsächliches Entfernen gibt den zugehörigen Zustand frei.
        states.borrow_mut().retain(|ui| ui.window != *window);
    });
    let service_hold = ServiceHold::default();
    #[cfg(windows)]
    let shutdown_instance = RefCell::new(install_instance(app, &service_hold));
    let hold = service_hold.clone();
    app.connect_command_line(move |app, command| {
        // GApplication übermittelt rohe Unixargumente samt Arbeitsverzeichnis.
        // create_file_for_arg löst relative Pfade beim Aufrufer auf, nicht hier.
        let mut arguments = command.arguments();
        // GLib erhält den Separator vor Bindestrich-Dateinamen auch hinter anderen
        // Pfaden. Nur diesen einen Eintrag entfernen; eine echte Datei "--" bleibt.
        if let Some(index) = arguments.iter().skip(1).position(|arg| arg == "--") {
            arguments.remove(index + 1);
        }
        let options = command.options_dict();
        if let Some(result) = dispatch_service(
            app,
            &hold,
            options.contains("local-control-service"),
            options.contains("external-diff-service"),
            arguments.len() > 1,
        ) {
            if let Err(error) = result {
                #[cfg(windows)]
                super::windows_native::attach_parent_console();
                let message = std::ffi::CString::new(format!("{error}\n")).unwrap_or_else(|_| {
                    std::ffi::CString::new("Local-control startup failed.\n").unwrap()
                });
                // GIO vor 2.80 bietet nur die variadische API. Der konstante Formatstring
                // schützt Prozentzeichen und liefert den Fehler auch an Remote-Aufrufer.
                unsafe {
                    gio::ffi::g_application_command_line_printerr(
                        command.to_glib_none().0,
                        c"%s".as_ptr(),
                        message.as_ptr(),
                    );
                }
                return glib::ExitCode::FAILURE;
            }
            return glib::ExitCode::SUCCESS;
        }
        let files: Vec<_> = arguments
            .iter()
            .skip(1)
            .map(|arg| command.create_file_for_arg(arg))
            .collect();
        if files.is_empty() {
            app.activate();
        } else {
            app.open(&files, "");
        }
        glib::ExitCode::SUCCESS
    });
    let shutdown_hold = service_hold.clone();
    let shutdown_windows = windows.clone();
    app.connect_shutdown(move |app| {
        #[cfg(windows)]
        let instance = shutdown_instance.borrow_mut().take();
        #[cfg(windows)]
        if let Some(instance) = &instance {
            instance.primary.begin_shutdown();
        }
        super::external_diff::shutdown(app);
        local_control::shutdown();
        shutdown_windows.borrow_mut().clear();
        shutdown_hold.borrow_mut().take();
        #[cfg(windows)]
        if let Some(instance) = instance {
            if let Some(source) = instance.source.borrow_mut().take() {
                source.remove();
            }
        }
    });
    #[cfg(all(debug_assertions, unix))]
    {
        // Nur der primäre Prozess darf den gemeinsamen Beobachtungsstand schreiben.
        let observed_windows = windows.clone();
        let observed_hold = service_hold.clone();
        app.connect_startup(move |app| selftest::install(app, &observed_windows, &observed_hold));
    }
}

#[cfg(all(debug_assertions, unix))]
mod quit_observe;
#[cfg(all(debug_assertions, unix))]
mod selftest;
#[cfg(all(debug_assertions, unix))]
pub(crate) use selftest::hold_worker;


#[cfg(test)]
#[test]
fn service_options_reject_other_services_and_file_arguments() {
    let combinations = service_option_error(true, true, false).unwrap();
    assert!(combinations.contains("cannot be used together"));
    for (local, external) in [(true, false), (false, true)] {
        assert!(service_option_error(local, external, true)
            .unwrap()
            .contains("file arguments"));
        assert!(service_option_error(local, external, false).is_none());
    }
    assert!(service_option_error(false, false, true).is_none());
}
