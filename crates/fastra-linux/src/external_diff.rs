//! Externe Vergleiche besitzen eigene readonly Fenster und keine Editor-Dokumente.
use super::{diff_view, git_view as support, Language};
use fastra_diff_helper::Request;
#[cfg(unix)]
use fastra_diff_helper::PATH;
use gtk::{gio, glib, prelude::*};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};
struct WorkerPermit(std::sync::Arc<std::sync::atomic::AtomicUsize>);
#[cfg(windows)]
impl WorkerPermit {
    fn acquire(workers: &Arc<AtomicUsize>) -> Option<Self> {
        workers
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |count| {
                (count < 4).then_some(count + 1)
            })
            .ok()?;
        Some(Self(workers.clone()))
    }
}
impl Drop for WorkerPermit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}
struct State {
    accepted: HashMap<String, Request>,
    windows: HashMap<String, gtk::ApplicationWindow>,
    #[cfg(unix)]
    pending: usize,
    #[cfg(unix)]
    validators: Arc<AtomicUsize>,
    readers: Arc<AtomicUsize>,
    #[cfg(unix)]
    registration: Option<gio::RegistrationId>,
    #[cfg(windows)]
    stop: Arc<std::sync::atomic::AtomicBool>,
    hold: Option<gio::ApplicationHoldGuard>,
}
thread_local! {static SERVICE: RefCell<Option<Rc<RefCell<State>>>>=const{RefCell::new(None)};}
#[cfg(unix)]
fn reply(invocation: gio::DBusMethodInvocation, code: i32) {
    invocation.return_value(Some(&(code,).to_variant()));
}
#[cfg(unix)]
pub(super) fn start(app: &gtk::Application) {
    let Some(connection) = app.dbus_connection() else {
        return;
    };
    let info=gio::DBusNodeInfo::for_xml("<node><interface name='org.fastra.Diff1'><method name='Deliver'><arg type='s' direction='in'/><arg type='i' direction='out'/></method></interface></node>").expect("constant diff interface");
    let state = Rc::new(RefCell::new(State {
        accepted: HashMap::new(),
        windows: HashMap::new(),
        pending: 0,
        validators: Arc::default(),
        readers: Arc::default(),
        registration: None,
        hold: None,
    }));
    let target = state.clone();
    let weak_app = app.downgrade();
    let registered = connection
        .register_object(PATH, &info.interfaces()[0])
        .method_call(move |_, _, _, _, method, parameters, invocation| {
            if method != "Deliver" {
                reply(invocation, 4);
                return;
            }
            if parameters.size() > fastra_diff_helper::MAX_MESSAGE + 8 {
                reply(invocation, 2);
                return;
            }
            let Some((payload,)) = parameters.get::<(String,)>() else {
                reply(invocation, 4);
                return;
            };
            let request = match Request::decode(&payload) {
                Ok(r) => r,
                Err(code) => {
                    reply(invocation, code);
                    return;
                }
            };
            {
                let mut s = target.borrow_mut();
                let at = fastra_diff_helper::now();
                s.accepted.retain(|_, r| r.deadline + 60. > at);
                if let Some(old) = s.accepted.get(&request.id) {
                    reply(invocation, if old == &request { 0 } else { 6 });
                    return;
                }
                if let Err(code) = request.validate(at) {
                    reply(invocation, code);
                    return;
                }
                if s.pending >= 4
                    || s.validators.load(Ordering::Acquire) >= 4
                    || s.accepted.len() >= 4096
                    || s.windows.len() >= 64
                {
                    reply(invocation, 6);
                    return;
                }
                s.pending += 1;
                s.validators.fetch_add(1, Ordering::AcqRel);
            }
            let Some(app) = weak_app.upgrade() else {
                target.borrow_mut().pending -= 1;
                target.borrow().validators.fetch_sub(1, Ordering::AcqRel);
                reply(invocation, 6);
                return;
            };
            let hold = app.hold();
            let (tx, rx) = mpsc::sync_channel(1);
            let check = request.clone();
            let pending = target.borrow().validators.clone();
            std::thread::spawn(move || {
                let _permit = WorkerPermit(pending);
                let result = check.validate_files();
                let _ = tx.send(result);
            });
            let target = target.clone();
            let invocation = RefCell::new(Some(invocation));
            let held = RefCell::new(Some(hold));
            let deadline = Instant::now()
                + Duration::from_secs_f64((request.deadline - fastra_diff_helper::now()).max(0.));
            glib::timeout_add_local(Duration::from_millis(10), move || {
                let code = if Instant::now() >= deadline {
                    Some(6)
                } else {
                    match rx.try_recv() {
                        Ok(Ok(())) => Some(0),
                        Ok(Err(code)) => Some(code),
                        Err(mpsc::TryRecvError::Empty) => None,
                        Err(_) => Some(6),
                    }
                };
                let Some(mut code) = code else {
                    return glib::ControlFlow::Continue;
                };
                target.borrow_mut().pending -= 1;
                if code == 0 {
                    let old = target.borrow().accepted.get(&request.id).cloned();
                    if let Some(old) = old {
                        if old != request {
                            code = 6;
                        }
                    } else if request.deadline <= fastra_diff_helper::now()
                        || target.borrow().windows.len() >= 64
                        || target.borrow().accepted.len() >= 4096
                    {
                        code = 6;
                    } else {
                        let window = open(&app, &request, &target);
                        if target.borrow().hold.is_none() {
                            target.borrow_mut().hold = Some(app.hold());
                        }
                        target
                            .borrow_mut()
                            .accepted
                            .insert(request.id.clone(), request.clone());
                        target
                            .borrow_mut()
                            .windows
                            .insert(request.id.clone(), window);
                    }
                }
                if let Some(inv) = invocation.borrow_mut().take() {
                    reply(inv, code);
                }
                held.borrow_mut().take();
                glib::ControlFlow::Break
            });
        })
        .build();
    if let Ok(id) = registered {
        state.borrow_mut().registration = Some(id);
        SERVICE.with(|s| *s.borrow_mut() = Some(state));
        #[cfg(debug_assertions)]
        if std::env::var_os("FASTRA_EXTERNAL_DIFF_SELFTEST").is_some() {
            super::diff_view::ReadOnly::start_test(app);
        }
    }
}
#[cfg(windows)]
fn validate_until(
    permit: WorkerPermit,
    deadline: Instant,
    check: impl FnOnce() -> Result<(), i32> + Send + 'static,
) -> Result<(), i32> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(6);
    }
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .spawn(move || {
            // Auch nach einem Timeout zählt ein im Betriebssystem blockierter Pfad weiter.
            let result = check();
            drop(permit);
            let _ = sender.send(result);
        })
        .map_err(|_| 6)?;
    let result = receiver.recv_timeout(deadline.saturating_duration_since(Instant::now()));
    if Instant::now() >= deadline {
        return Err(6);
    }
    result.map_err(|_| 6)?
}

#[cfg(windows)]
pub(super) fn start(app: &gtk::Application) {
    use fastra_diff_helper::windows::{Delivery, Listener};
    use std::io::ErrorKind;
    let mut listener = match Listener::bind() {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("Fastra external diff: {error}");
            return;
        }
    };
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let state = Rc::new(RefCell::new(State {
        accepted: HashMap::new(),
        windows: HashMap::new(),
        readers: Arc::default(),
        stop: stop.clone(),
        hold: None,
    }));
    let (sender, receiver) = mpsc::sync_channel::<Delivery>(4);
    let validators = Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        while !stop.load(Ordering::Acquire) {
            let client = match listener.accept(Instant::now() + Duration::from_millis(250)) {
                Ok(client) => client,
                Err(error)
                    if matches!(
                        error.kind(),
                        ErrorKind::TimedOut
                            | ErrorKind::BrokenPipe
                            | ErrorKind::ConnectionAborted
                            | ErrorKind::ConnectionReset
                            | ErrorKind::PermissionDenied
                            | ErrorKind::WouldBlock
                    ) =>
                {
                    continue
                }
                Err(error) => {
                    eprintln!("Fastra external diff: {error}");
                    break;
                }
            };
            let Some(permit) = WorkerPermit::acquire(&validators) else {
                continue;
            };
            let sender = sender.clone();
            let deadline = Instant::now() + Duration::from_secs(2);
            let _ = std::thread::Builder::new().spawn(move || {
                let Ok(delivery) = client.receive(deadline) else {
                    return;
                };
                let request = delivery.request.clone();
                if let Err(code) =
                    validate_until(permit, delivery.deadline, move || request.validate_files())
                {
                    let _ = delivery.acknowledge(code);
                    return;
                }
                if let Err(
                    mpsc::TrySendError::Full(delivery) | mpsc::TrySendError::Disconnected(delivery),
                ) = sender.try_send(delivery)
                {
                    let _ = delivery.acknowledge(6);
                }
            });
        }
        stop.store(true, Ordering::Release);
    });
    let owner = app.downgrade();
    let target = Rc::downgrade(&state);
    glib::timeout_add_local(Duration::from_millis(15), move || {
        let (Some(app), Some(target)) = (owner.upgrade(), target.upgrade()) else {
            return glib::ControlFlow::Break;
        };
        while let Ok(delivery) = receiver.try_recv() {
            let request = &delivery.request;
            let at = fastra_diff_helper::now();
            let valid = Instant::now() < delivery.deadline && request.validate(at).is_ok();
            target
                .borrow_mut()
                .accepted
                .retain(|_, old| old.deadline + 60. > at);
            let existing = target.borrow().accepted.contains_key(&request.id);
            let can_open = {
                let state = target.borrow();
                valid && !existing && state.windows.len() < 64 && state.accepted.len() < 4096
            };
            let window = if can_open {
                let window = open(&app, request, &target);
                let mut state = target.borrow_mut();
                state.accepted.insert(request.id.clone(), request.clone());
                state.windows.insert(request.id.clone(), window.clone());
                if state.hold.is_none() {
                    state.hold = Some(app.hold());
                }
                Some(window)
            } else {
                None
            };
            if let Some(window) = window.filter(|_| delivery.wait) {
                let (closed, wait) = mpsc::sync_channel(1);
                window.connect_destroy(move |_| {
                    let _ = closed.try_send(());
                });
                std::thread::spawn(move || {
                    let Ok(Some(completion)) = delivery.acknowledge(0) else {
                        return;
                    };
                    while completion.is_connected() {
                        match wait.recv_timeout(Duration::from_millis(250)) {
                            Err(mpsc::RecvTimeoutError::Timeout) => continue,
                            _ => {
                                let _ =
                                    completion.finish(0, Instant::now() + Duration::from_secs(2));
                                return;
                            }
                        }
                    }
                });
            } else {
                std::thread::spawn(move || {
                    let _ = delivery.acknowledge(if can_open { 0 } else { 6 });
                });
            }
        }
        glib::ControlFlow::Continue
    });
    SERVICE.with(|slot| *slot.borrow_mut() = Some(state));
}

#[cfg(windows)]
pub(super) fn service_ready() -> Result<(), String> {
    if SERVICE.with(|slot| {
        slot.borrow()
            .as_ref()
            .is_some_and(|state| !state.borrow().stop.load(Ordering::Acquire))
    }) {
        return Ok(());
    }
    Err(Language::from_environment()
        .text(
            "Der Dienst für externe Vergleiche wurde nicht gestartet.",
            "The external diff service did not start.",
        )
        .into())
}

pub(super) fn shutdown(_app: &gtk::Application) {
    SERVICE.with(|slot| {
        if let Some(s) = slot.borrow_mut().take() {
            let mut s = s.borrow_mut();
            #[cfg(unix)]
            if let (Some(c), Some(id)) = (_app.dbus_connection(), s.registration.take()) {
                let _ = c.unregister_object(id);
            }
            #[cfg(windows)]
            s.stop.store(true, Ordering::Release);
            let windows = std::mem::take(&mut s.windows);
            s.hold.take();
            drop(s);
            for (_, window) in windows {
                window.destroy();
            }
        }
    });
}
fn open(
    app: &gtk::Application,
    request: &Request,
    state: &Rc<RefCell<State>>,
) -> gtk::ApplicationWindow {
    let language = Language::from_environment();
    let names = [request.left_label.clone(), request.right_label.clone()];
    let title = format!("Diff: {} ↔ {}", names[0], names[1]);
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(&title)
        .default_width(1100)
        .default_height(720)
        .build();
    window.set_size_request(940, 420);
    super::chrome::theme(&window);
    let menu = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .build();
    menu.set_tooltip_text(Some(language.text("Fastra-Menü", "Fastra menu")));
    let popover = gtk::Popover::new();
    let commands = gtk::Box::new(gtk::Orientation::Vertical, 0);
    commands.add_css_class("command-menu");
    let quit = gtk::Button::with_label(language.text("Fastra beenden", "Quit Fastra"));
    let weak = popover.downgrade();
    quit.connect_clicked(move |_| {
        if let Some(popover) = weak.upgrade() {
            popover.popdown();
        }
        super::application_lifecycle::request_quit();
    });
    commands.append(&quit);
    popover.set_child(Some(&commands));
    menu.set_popover(Some(&popover));
    super::chrome::dialog::decorate_with_accessory(
        window.upcast_ref(),
        &title,
        language,
        Some(menu.upcast_ref()),
    );
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let notice = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    notice.add_css_class("diff-readonly-banner");
    let lock = gtk::Image::from_icon_name("changes-prevent-symbolic");
    lock.set_pixel_size(12);
    notice.append(&lock);
    notice.append(&gtk::Label::new(Some(
        language.text("Schreibgeschützter Vergleich", "Read-only comparison"),
    )));
    root.append(&notice);
    let comparison = super::diff_view::ReadOnly::new(&window, &names, language);
    root.append(&comparison.root);
    window.set_child(Some(&root));
    let cancel = fastra_core::Cancellation::default();
    let diff_cancel = fastra_diff::Cancellation::default();
    let io_cancel = cancel.clone();
    let computation_cancel = diff_cancel.clone();
    let view = comparison.clone();
    let destroy_io = cancel.clone();
    let destroy_diff = diff_cancel.clone();
    let destroyed = comparison.clone();
    window.connect_destroy(move |_| {
        destroy_io.cancel();
        destroy_diff.cancel();
        destroyed.close();
    });
    let target = Rc::downgrade(state);
    let id = request.id.clone();
    window.connect_close_request(move |_| {
        io_cancel.cancel();
        computation_cancel.cancel();
        view.close();
        if let Some(s) = target.upgrade() {
            let mut state = s.borrow_mut();
            state.windows.remove(&id);
            #[cfg(windows)]
            if state.windows.is_empty() {
                state.hold.take();
            }
        }
        glib::Propagation::Proceed
    });
    let focus = request.focus_diff;
    let request = request.clone();
    let weak = window.downgrade();
    let readers = state.borrow().readers.clone();
    if readers.load(Ordering::Acquire) >= 4 {
        comparison.error(language.text(
            "Vergleichsleser sind noch beschäftigt. Fenster schließen und später erneut aufrufen.",
            "Comparison readers are still busy. Close this window and retry later.",
        ));
        if focus {
            window.present();
        } else {
            window.set_visible(true);
        }
        return window;
    }
    // Nur Main startet Leser; Worker geben ihre Belegung erst nach dem tatsächlichen Ende frei.
    readers.fetch_add(1, Ordering::AcqRel);
    support::background(
        move || {
            let _permit = WorkerPermit(readers);
            compute(&request, &cancel, &diff_cancel, language)
        },
        move |result| {
            let Some(window) = weak.upgrade().filter(|w| w.is_visible()) else {
                return;
            };
            match result {
                Ok(data) => comparison.install(data),
                Err(error) => comparison.error(&error),
            }
            window.queue_draw();
        },
    );
    // Ohne Fokuswunsch wird weder present() noch ein Aktivierungstoken angefordert.
    if focus {
        window.present();
    } else {
        window.set_visible(true);
    }
    window
}
fn compute(
    request: &Request,
    io: &fastra_core::Cancellation,
    cancel: &fastra_diff::Cancellation,
    language: Language,
) -> Result<super::diff_view::ReadOnlyData, String> {
    let limits = fastra_diff::Limits::default();
    let load = |path: &str| -> Result<fastra_document::ReadOnlyTextDocument, String> {
        io.check().map_err(|e| e.to_string())?;
        fastra_document::ReadOnlyTextDocument::open_bounded(
            std::path::Path::new(path),
            None,
            limits.max_text_bytes,
            io,
        )
        .map_err(|error| diff_view::document_error(language, error))
    };
    let left = load(&request.left_path)?;
    let right = load(&request.right_path)?;
    let snap = |side: &str, text: &str| fastra_diff::TextSnapshot {
        document_id: side.into(),
        revision: 0,
        text: text.into(),
    };
    let comparison = fastra_diff::Comparison::compare(
        snap("left", left.text()),
        snap("right", right.text()),
        0,
        Default::default(),
        limits,
        cancel,
    )
    .map_err(|error| diff_view::diff_error(language, error))?;
    let data = super::diff_view::ReadOnlyData::prepare(
        &comparison,
        [
            Some(std::path::PathBuf::from(&request.left_path)),
            Some(std::path::PathBuf::from(&request.right_path)),
        ],
        [&left, &right]
            .map(|file| fastra_io::FileIdentity {
                device: file.identity().device(),
                inode: file.identity().inode(),
            })
            .to_vec(),
        &[request.left_label.clone(), request.right_label.clone()],
        language,
        cancel,
    )?;
    left.verify_current(io)
        .map_err(|error| diff_view::document_error(language, error))?;
    right
        .verify_current(io)
        .map_err(|error| diff_view::document_error(language, error))?;
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fmt::Write, fs};

    #[cfg(windows)]
    #[test]
    fn stalled_diff_validation_times_out_with_capacity_for_a_local_diff() {
        let directory = tempfile::tempdir_in(".").unwrap();
        let root = fs::canonicalize(directory.path()).unwrap();
        let left = root.join("left.txt");
        let right = root.join("right.txt");
        fs::write(&left, b"left").unwrap();
        fs::write(&right, b"right").unwrap();
        let request = Request::parse(
            &[
                "--".into(),
                left.to_str().unwrap().into(),
                right.to_str().unwrap().into(),
            ],
            &root,
        )
        .unwrap()
        .unwrap();

        let validators = Arc::new(AtomicUsize::new(0));
        let stalled = WorkerPermit::acquire(&validators).unwrap();
        let (entered, wait) = mpsc::sync_channel(1);
        let (release, blocked) = mpsc::sync_channel(1);
        let (status, received) = mpsc::sync_channel(1);
        let worker = std::thread::spawn(move || {
            let result = validate_until(
                stalled,
                Instant::now() + Duration::from_millis(500),
                move || {
                    entered.send(()).unwrap();
                    let _ = blocked.recv_timeout(Duration::from_secs(5));
                    Ok(())
                },
            );
            status.send(result).unwrap();
        });
        wait.recv_timeout(Duration::from_secs(2)).unwrap();
        let local = WorkerPermit::acquire(&validators).unwrap();
        assert_eq!(
            validate_until(local, Instant::now() + Duration::from_secs(2), move || {
                request.validate_files()
            }),
            Ok(())
        );
        assert_eq!(
            received.recv_timeout(Duration::from_secs(2)).unwrap(),
            Err(6)
        );
        assert_eq!(validators.load(Ordering::Acquire), 1);
        release.send(()).unwrap();
        worker.join().unwrap();
    }

    #[test]
    fn external_comparison_accepts_ten_thousand_lines_per_file() {
        let directory = tempfile::tempdir().unwrap();
        let left = directory.path().join("left.txt");
        let right = directory.path().join("right.txt");
        let mut original = String::new();
        let mut modified = String::new();
        for line in 0..10_000 {
            writeln!(original, "row {line:05} value original line").unwrap();
            let value = if line % 83 == 0 {
                "revised!"
            } else {
                "original"
            };
            writeln!(modified, "row {line:05} value {value} line").unwrap();
        }
        fs::write(&left, original).unwrap();
        fs::write(&right, modified).unwrap();
        let request = Request::parse(
            &[
                "--".into(),
                left.to_str().unwrap().into(),
                right.to_str().unwrap().into(),
            ],
            directory.path(),
        )
        .unwrap()
        .unwrap();
        compute(
            &request,
            &fastra_core::Cancellation::default(),
            &fastra_diff::Cancellation::default(),
            Language(false),
        )
        .unwrap();
    }
}
