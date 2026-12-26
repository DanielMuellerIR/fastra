//! WebView2 im GTK-Hauptthread. Der Browser erhält ausschließlich die lokale,
//! pro Ansicht freigegebene Dokumentabbildung.
use super::*;
use crate::Language;
use gtk::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ptr,
    rc::Rc,
    time::Duration,
};
use windows_sys::core::GUID;

mod abi;
mod native;
mod printing;
use abi::*;

pub(crate) type View = gtk::Widget;
const DATA: &str = "fastra-webview2";
const RUNTIME: &str = "https://developer.microsoft.com/microsoft-edge/webview2/";
const MAX_MESSAGE: usize = 32 * 1024 * 1024 + 1024;
const MAX_PENDING: usize = 256;
const JS_TIMEOUT: Duration = Duration::from_secs(16);
const INIT_TIMEOUT: Duration = Duration::from_secs(20);

type ResourceHandler = dyn Fn(&str) -> Option<Resource>;
type ViewHandler = Rc<dyn Fn(&View)>;
type LinkHandler = Rc<dyn Fn(&str)>;
type MessageHandler = Rc<dyn Fn(Option<&str>)>;
type Reply = Box<dyn FnOnce(Result<JsValue, String>)>;

struct Page {
    uri: String,
    html: glib::Bytes,
}
impl Page {
    fn matches(&self, uri: &str) -> bool {
        uri == self.uri
            || uri
                .strip_prefix(&self.uri)
                .is_some_and(|tail| tail.starts_with('#'))
    }
}

struct Pending {
    callback: Reply,
    uri: String,
}

struct Event {
    target: Com,
    remove: RemoveEvent,
    token: i64,
}
impl Event {
    fn new(target: &Com, add: AddEvent, remove: RemoveEvent, handler: &Com) -> Result<Self, Hr> {
        let mut token = 0;
        check(unsafe { add(target.raw(), handler.raw(), &mut token) })?;
        Ok(Self {
            target: target.clone(),
            remove,
            token,
        })
    }
}
impl Drop for Event {
    fn drop(&mut self) {
        unsafe { (self.remove)(self.target.raw(), self.token) };
    }
}

struct Session {
    events: Vec<Event>,
    web: Com,
    controller: Com,
    environment: Com,
    host: Rc<native::Host>,
}
impl Drop for Session {
    fn drop(&mut self) {
        self.events.clear();
        let _ = call!(self.controller.raw(), ICoreWebView2Controller, close);
    }
}

struct State {
    session: RefCell<Option<Rc<Session>>>,
    host: RefCell<Option<Rc<native::Host>>>,
    view: glib::WeakRef<View>,
    area: gtk::DrawingArea,
    diagnostic: gtk::Box,
    diagnostic_text: gtk::Label,
    runtime_link: gtk::LinkButton,
    mode: Mode,
    lang: Language,
    token: Result<String, Hr>,
    generation: Cell<u64>,
    initializing: Cell<bool>,
    failed: Cell<bool>,
    page: RefCell<Option<Page>>,
    navigation: Cell<Option<u64>>,
    loaded: Cell<bool>,
    loading: Cell<bool>,
    geometry: Cell<Option<(usize, [i32; 4], u32, (i32, i32))>>,
    background: Cell<Color>,
    dark: Cell<bool>,
    zoom: Cell<f64>,
    resource: Box<ResourceHandler>,
    on_load: RefCell<Vec<ViewHandler>>,
    on_failure: RefCell<Vec<ViewHandler>>,
    recover: RefCell<Option<ViewHandler>>,
    link: RefCell<Option<LinkHandler>>,
    messages: RefCell<HashMap<&'static str, (Channel, MessageHandler)>>,
    pending: RefCell<HashMap<u64, Pending>>,
    next_reply: Cell<u64>,
    print_job: RefCell<std::rc::Weak<printing::Job>>,
    #[cfg(debug_assertions)]
    start_scripts: RefCell<Vec<String>>,
}

fn lookup(view: &View) -> Option<Rc<State>> {
    // Die qdata wird einmalig gesetzt. Nur Widgets aus new() tragen diesen Schlüssel.
    unsafe { view.data::<Rc<State>>(DATA).map(|p| p.as_ref().clone()) }
}

pub(crate) fn is_view(widget: &gtk::Widget) -> bool {
    lookup(widget).is_some()
}

#[cfg(debug_assertions)]
pub(crate) fn surface_handle(surface: &gdk::Surface) -> Option<u64> {
    native::surface_handle(surface).map(|hwnd| hwnd as usize as u64)
}

pub(crate) fn set_recovery(view: &View, action: impl Fn(&View) + 'static) {
    if let Some(state) = lookup(view) {
        *state.recover.borrow_mut() = Some(Rc::new(action));
    }
}

pub(crate) fn new(mode: Mode, resource: impl Fn(&str) -> Option<Resource> + 'static) -> View {
    let lang = Language::from_environment();
    let wrapper = gtk::Box::new(gtk::Orientation::Vertical, 0);
    wrapper.set_hexpand(true);
    wrapper.set_vexpand(true);
    wrapper.set_focusable(true);
    let area = gtk::DrawingArea::new();
    area.set_hexpand(true);
    area.set_vexpand(true);
    wrapper.append(&area);
    let diagnostic = gtk::Box::new(gtk::Orientation::Vertical, 8);
    diagnostic.set_halign(gtk::Align::Center);
    diagnostic.set_valign(gtk::Align::Center);
    diagnostic.set_vexpand(true);
    diagnostic.set_margin_start(12);
    diagnostic.set_margin_end(12);
    diagnostic.set_visible(false);
    let label = gtk::Label::new(None);
    label.set_wrap(true);
    diagnostic.append(&label);
    let runtime_link = gtk::LinkButton::with_label(
        RUNTIME,
        lang.text("Offizielle WebView2-Runtime", "Official WebView2 Runtime"),
    );
    diagnostic.append(&runtime_link);
    let retry = gtk::Button::with_label(match mode {
        Mode::Preview => lang.text("Vorschau neu starten", "Restart preview"),
        Mode::Rich => lang.text("Zum Quelltext", "Return to source"),
    });
    diagnostic.append(&retry);
    wrapper.append(&diagnostic);
    let view: View = wrapper.upcast();
    let state = Rc::new(State {
        session: RefCell::new(None),
        host: RefCell::new(None),
        view: view.downgrade(),
        area,
        diagnostic,
        diagnostic_text: label,
        runtime_link,
        mode,
        lang,
        token: native::nonce(),
        generation: Cell::new(0),
        initializing: Cell::new(false),
        failed: Cell::new(false),
        page: RefCell::new(None),
        navigation: Cell::new(None),
        loaded: Cell::new(false),
        loading: Cell::new(false),
        geometry: Cell::new(None),
        dark: Cell::new(false),
        background: Cell::new(Color {
            a: 255,
            r: 255,
            g: 255,
            b: 255,
        }),
        zoom: Cell::new(1.0),
        resource: Box::new(resource),
        on_load: RefCell::new(Vec::new()),
        on_failure: RefCell::new(Vec::new()),
        recover: RefCell::new(None),
        link: RefCell::new(None),
        messages: RefCell::new(HashMap::new()),
        pending: RefCell::new(HashMap::new()),
        next_reply: Cell::new(0),
        print_job: RefCell::new(std::rc::Weak::new()),
        #[cfg(debug_assertions)]
        start_scripts: RefCell::new(Vec::new()),
    });
    unsafe { view.set_data(DATA, state.clone()) };

    let weak = Rc::downgrade(&state);
    retry.connect_clicked(move |_| {
        let Some(state) = weak.upgrade() else { return };
        let recovery = state.recover.borrow().clone();
        if let (Some(action), Some(view)) = (recovery, state.view.upgrade()) {
            action(&view);
        } else {
            state.failed.set(false);
            state.diagnostic.set_visible(false);
            state.area.set_visible(true);
            state.sync_widget();
        }
    });
    let weak = Rc::downgrade(&state);
    state.area.connect_resize(move |_, _, _| {
        if let Some(state) = weak.upgrade() {
            state.sync_widget();
        }
    });
    view.connect_realize(|view| {
        if let Some(state) = lookup(view) {
            state.sync_widget();
        }
    });
    view.connect_map(|view| {
        if let Some(state) = lookup(view) {
            state.sync_widget();
        }
    });
    view.connect_unmap(|view| {
        if let Some(state) = lookup(view) {
            state.hide();
        }
    });
    view.connect_unrealize(|view| {
        if let Some(state) = lookup(view) {
            state.hide();
            if let Some(host) = state.host.borrow().as_ref() {
                host.park();
            }
            state.geometry.set(None);
        }
    });
    view.connect_visible_notify(|view| {
        if let Some(state) = lookup(view) {
            state.sync_widget();
        }
    });
    view.connect_sensitive_notify(|view| {
        if let Some(state) = lookup(view) {
            state.sync_widget();
        }
    });
    view.connect_has_focus_notify(|view| {
        if let Some(state) = lookup(view) {
            state.focus_changed(view.has_focus());
        }
    });
    let weak = Rc::downgrade(&state);
    view.add_tick_callback(move |_, _| {
        if let Some(state) = weak.upgrade() {
            // GtkPaned kann die Position bei unveränderter Größe verschieben.
            state.sync_widget();
        }
        glib::ControlFlow::Continue
    });
    view
}

impl State {
    fn hide(&self) {
        self.geometry.set(None);
        if let Some(session) = self.session.borrow().clone() {
            let _ = call!(
                session.controller.raw(),
                ICoreWebView2Controller,
                put_visible,
                0
            );
        }
        if let Some(host) = self.host.borrow().as_ref() {
            host.show(false);
        }
    }

    fn sync_widget(self: &Rc<Self>) {
        let Some(view) = self.view.upgrade() else {
            return;
        };
        if !view.is_mapped() || self.failed.get() {
            return;
        }
        let Some(geometry) = native::geometry(&self.area) else {
            if self.area.is_realized() && self.area.width() > 0 {
                self.fail(
                    self.lang
                        .text(
                            "GTK konnte das native Fenster der Webansicht nicht bereitstellen.",
                            "GTK could not provide the native window for the web view.",
                        )
                        .into(),
                    false,
                );
            }
            return;
        };
        let width = geometry.bounds.right - geometry.bounds.left;
        let height = geometry.bounds.bottom - geometry.bounds.top;
        if width <= 0 || height <= 0 {
            self.hide();
            return;
        }
        let host = self.host.borrow().clone();
        let host = if let Some(host) = host {
            host
        } else {
            let Ok(host) = native::Host::new(geometry.hwnd) else {
                self.start_error(FAIL);
                return;
            };
            let host = Rc::new(host);
            *self.host.borrow_mut() = Some(host.clone());
            host
        };
        let current = (
            geometry.hwnd as usize,
            [geometry.bounds.left, geometry.bounds.top, width, height],
            geometry.dpi,
            geometry.screen_origin,
        );
        let session = self.session.borrow().clone();
        if self.geometry.get() != Some(current) {
            if !host.place(geometry.hwnd, geometry.bounds) {
                self.start_error(FAIL);
                return;
            }
            self.geometry.set(Some(current));
            if let Some(session) = session.as_ref().filter(|_| !self.initializing.get()) {
                let controller = session.controller.raw();
                let Some(bounds) = host.client_bounds() else {
                    self.start_error(FAIL);
                    return;
                };
                let result = call!(controller, ICoreWebView2Controller, put_bounds, bounds)
                    .and_then(|_| {
                        call!(controller, ICoreWebView2Controller, notify_parent_position)
                    })
                    .and_then(|_| call!(controller, ICoreWebView2Controller, put_visible, 1));
                if let Err(hr) = result {
                    self.start_error(hr);
                    return;
                }
                host.show(true);
            }
        }
        host.set_sensitive(view.is_sensitive());
        if session.is_none() && !self.initializing.get() {
            self.start(host);
        }
    }

    fn focus_changed(&self, focused: bool) {
        let session = self.session.borrow().clone();
        if let Some(session) = session {
            if focused
                && self
                    .view
                    .upgrade()
                    .is_some_and(|v| v.is_mapped() && v.is_sensitive())
            {
                let _ = call!(
                    session.controller.raw(),
                    ICoreWebView2Controller,
                    move_focus,
                    0
                );
            } else {
                session.host.release_focus();
            }
        }
    }

    fn start(self: &Rc<Self>, host: Rc<native::Host>) {
        if let Err(hr) = self.token.as_ref() {
            self.start_error(*hr);
            return;
        }
        self.initializing.set(true);
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        let mode = self.mode;
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = send.send(native::profile(mode));
        });
        let weak = Rc::downgrade(self);
        glib::timeout_add_local(Duration::from_millis(20), move || {
            let Some(state) = weak
                .upgrade()
                .filter(|state| state.generation.get() == generation)
            else {
                return glib::ControlFlow::Break;
            };
            match receive.try_recv() {
                Ok(Ok(profile)) => {
                    let weak = Rc::downgrade(&state);
                    let host = host.clone();
                    let callback = callback(ENVIRONMENT_COMPLETED, move |hr, raw: Raw| {
                        if let Some(state) = weak
                            .upgrade()
                            .filter(|state| state.generation.get() == generation)
                        {
                            let environment = check(hr).and_then(|_| unsafe { Com::retain(raw) });
                            let result = environment.and_then(|env| {
                                state.create_controller(env, host.clone(), generation)
                            });
                            if let Err(hr) = result {
                                state.start_error(hr);
                            }
                        }
                        Ok(())
                    });
                    if let Err(hr) = native::Loader::initialize(&profile, state.lang.0, callback) {
                        state.start_error(hr);
                    }
                }
                Ok(Err(hr)) => state.start_error(hr),
                Err(std::sync::mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => state.start_error(FAIL),
            }
            glib::ControlFlow::Break
        });
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(INIT_TIMEOUT, move || {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.generation.get() == generation && state.initializing.get())
            {
                state.start_error(0x800705b4_u32 as Hr);
            }
        });
    }

    fn create_controller(
        self: &Rc<Self>,
        environment: Com,
        host: Rc<native::Host>,
        generation: u64,
    ) -> Result<(), Hr> {
        let weak = Rc::downgrade(self);
        let keep_env = environment.clone();
        let hwnd = host.hwnd();
        let completed = callback(CONTROLLER_COMPLETED, move |hr, raw: Raw| {
            let controller = check(hr).and_then(|_| unsafe { Com::retain(raw) });
            let Some(state) = weak
                .upgrade()
                .filter(|state| state.generation.get() == generation)
            else {
                if let Ok(controller) = controller {
                    let _ = call!(controller.raw(), ICoreWebView2Controller, close);
                }
                return Ok(());
            };
            if let Err(hr) = controller.and_then(|controller| {
                state.configure(keep_env.clone(), controller, host.clone(), generation)
            }) {
                state.start_error(hr);
            }
            Ok(())
        });
        call!(
            environment.raw(),
            ICoreWebView2Environment,
            create_controller,
            hwnd,
            completed.raw()
        )
    }

    fn configure(
        self: &Rc<Self>,
        environment: Com,
        controller: Com,
        host: Rc<native::Host>,
        generation: u64,
    ) -> Result<(), Hr> {
        let web = out(|value| call!(controller.raw(), ICoreWebView2Controller, webview, value));
        let web = match web {
            Ok(web) => web,
            Err(hr) => {
                let _ = call!(controller.raw(), ICoreWebView2Controller, close);
                return Err(hr);
            }
        };
        let mut session = Session {
            events: Vec::new(),
            web,
            controller,
            environment,
            host,
        };
        session.harden()?;
        self.events(&mut session)?;
        let session = Rc::new(session);
        let weak = Rc::downgrade(self);
        *self.session.borrow_mut() = Some(session.clone());
        let completed = callback(START_SCRIPT_COMPLETED, move |hr, _: *const u16| {
            let Some(state) = weak
                .upgrade()
                .filter(|state| state.generation.get() == generation)
            else {
                return Ok(());
            };
            if hr < 0 {
                state.start_error(hr);
            } else {
                state.initializing.set(false);
                state.geometry.set(None);
                state.update_background();
                state.update_color_scheme();
                state.sync_widget();
                state.navigate();
                if let Some(view) = state.view.upgrade() {
                    state.focus_changed(view.has_focus());
                }
            }
            Ok(())
        });
        let mut script = self.bridge()?;
        #[cfg(debug_assertions)]
        for extra in self.start_scripts.borrow().iter() {
            script.push_str("\n;\n");
            script.push_str(extra);
        }
        call!(
            session.web.raw(),
            ICoreWebView2,
            add_start_script,
            wide(script).as_ptr(),
            completed.raw()
        )
    }

    fn start_error(&self, hr: Hr) {
        if hr == native::OVERRIDDEN {
            self.fail(self.lang.text(
                "Eine Windows-Richtlinie oder Umgebungsvariable überschreibt die geschützte WebView2-Konfiguration.",
                "A Windows policy or environment variable overrides the protected WebView2 configuration.",
            ).into(), false);
            return;
        }
        let message = match hr as u32 {
            0x8007007e => self.lang.text(
                "WebView2Loader.dll fehlt. Installiere das passende Fastra-Paket erneut.",
                "WebView2Loader.dll is missing. Reinstall the matching Fastra package.",
            ),
            0x80070002 => self.lang.text(
                "Die WebView2-Runtime fehlt. Installiere die offizielle WebView2-Runtime.",
                "The WebView2 Runtime is missing. Install the official WebView2 Runtime.",
            ),
            0x80070005 => self.lang.text(
                "WebView2 fehlt der Zugriff auf das private Fastra-Profil.",
                "WebView2 could not access Fastra's private profile.",
            ),
            _ => self.lang.text(
                "WebView2 konnte nicht gestartet werden. Prüfe, ob die Runtime aktuell ist und zum Fastra-Paket passt.",
                "WebView2 could not start. Check that the Runtime is up to date and matches the Fastra package.",
            ),
        };
        self.fail(
            format!("{message} (0x{:08X})", hr as u32),
            hr as u32 != 0x80070005,
        );
    }

    fn fail(&self, message: String, runtime: bool) {
        if self.failed.replace(true) {
            return;
        }
        self.generation.set(self.generation.get().wrapping_add(1));
        self.initializing.set(false);
        self.loading.set(false);
        self.loaded.set(false);
        self.navigation.set(None);
        self.hide();
        let session = self.session.borrow_mut().take();
        drop(session);
        self.fail_replies(&message);
        if let Some(print) = self.print_job.borrow().upgrade() {
            print.interrupt(message.clone());
        }
        self.runtime_link.set_visible(runtime);
        self.area.set_visible(false);
        self.diagnostic_text.set_text(&message);
        self.diagnostic.set_visible(true);
        if let Some(view) = self.view.upgrade() {
            for callback in self.on_failure.borrow().clone() {
                callback(&view);
            }
        }
    }

    fn fail_replies(&self, message: &str) {
        for (_, pending) in self.pending.take() {
            (pending.callback)(Err(message.into()));
        }
    }

    fn navigate(self: &Rc<Self>) {
        let uri = self.page.borrow().as_ref().map(|page| page.uri.clone());
        let session = self.session.borrow().clone();
        if self.initializing.get() || self.failed.get() {
            return;
        }
        if let (Some(uri), Some(session)) = (uri, session) {
            self.loading.set(true);
            if let Err(hr) = call!(
                session.web.raw(),
                ICoreWebView2,
                navigate,
                wide(&uri).as_ptr()
            ) {
                self.start_error(hr);
                return;
            }
            self.watch_navigation(uri, None);
        }
    }

    fn watch_navigation(self: &Rc<Self>, uri: String, navigation: Option<u64>) {
        let weak = Rc::downgrade(self);
        let generation = self.generation.get();
        glib::timeout_add_local_once(INIT_TIMEOUT, move || {
            if let Some(state) = weak.upgrade().filter(|state| {
                state.loading.get() && state.current_navigation(generation, navigation, &uri)
            }) {
                state.fail(
                    state
                        .lang
                        .text(
                            "Das lokale Markdown-Dokument antwortet nicht.",
                            "The local Markdown document did not respond.",
                        )
                        .into(),
                    false,
                );
            }
        });
    }

    fn current_navigation(&self, generation: u64, navigation: Option<u64>, uri: &str) -> bool {
        self.generation.get() == generation
            && self.navigation.get() == navigation
            && self.same_page(uri)
    }

    fn update_background(&self) {
        if let Some(session) = self.session.borrow().as_ref() {
            if let Ok(controller) = session.controller.query(&CONTROLLER2) {
                let _ = call!(
                    controller.raw(),
                    ICoreWebView2Controller2,
                    put_background,
                    self.background.get()
                );
            }
        }
    }

    fn update_color_scheme(&self) {
        let Some(web) = self
            .session
            .borrow()
            .as_ref()
            .and_then(|session| session.web.query(&WEBVIEW13).ok())
        else {
            // Ältere Laufzeiten behalten die per CSS gesetzte Seitenfarbe.
            return;
        };
        if let Ok(profile) = out(|value| call!(web.raw(), ICoreWebView2_13, profile, value)) {
            let scheme = if self.dark.get() {
                PREFERRED_COLOR_SCHEME_DARK
            } else {
                PREFERRED_COLOR_SCHEME_LIGHT
            };
            let _ = call!(
                profile.raw(),
                ICoreWebView2Profile,
                put_preferred_color_scheme,
                scheme
            );
        }
    }

    fn update_zoom(&self) {
        let _ = self.execute(&format!(
            "const body=document.body;if(body){{body.style.removeProperty('font-size');const size=parseFloat(getComputedStyle(body).fontSize);body.style.fontSize=(size*{})+'px';}}",
            self.zoom.get(),
        ), None);
    }
}

impl Session {
    fn harden(&self) -> Result<(), Hr> {
        let controller = self.controller.query(&CONTROLLER4)?;
        call!(
            controller.raw(),
            ICoreWebView2Controller4,
            put_allow_external_drop,
            0
        )?;
        let settings = out(|value| call!(self.web.raw(), ICoreWebView2, settings, value))?;
        let raw = settings.raw();
        let dev_tools = cfg!(debug_assertions)
            && std::env::var_os("FASTRA_WEBVIEW2_DEVTOOLS").as_deref()
                == Some(std::ffi::OsStr::new("1"));
        call!(raw, ICoreWebView2Settings, put_status_bar, 0)?;
        call!(raw, ICoreWebView2Settings, put_context_menus, 0)?;
        call!(
            raw,
            ICoreWebView2Settings,
            put_dev_tools,
            i32::from(dev_tools)
        )?;
        call!(raw, ICoreWebView2Settings, put_host_objects, 0)?;
        call!(raw, ICoreWebView2Settings, put_error_pages, 0)?;
        call!(raw, ICoreWebView2Settings, put_script_dialogs, 0)?;
        call!(raw, ICoreWebView2Settings, put_zoom_control, 0)?;
        let settings = settings.query(&SETTINGS4)?;
        call!(
            settings.raw(),
            ICoreWebView2Settings4,
            put_browser_accelerators,
            0
        )?;
        call!(
            settings.raw(),
            ICoreWebView2Settings4,
            put_password_autosave,
            0
        )?;
        call!(
            settings.raw(),
            ICoreWebView2Settings4,
            put_general_autofill,
            0
        )
    }
}

macro_rules! event {
    ($state:expr, $session:expr, $field:ident, $interface:ty, $add:ident, $remove:ident, $iid:ident, $run:expr) => {{
        let weak = Rc::downgrade($state);
        let generation = $state.generation.get();
        let handler = callback($iid, move |sender: Raw, args: Raw| {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.generation.get() == generation)
            {
                let run: fn(&Rc<State>, Raw, Raw) -> Result<(), Hr> = $run;
                run(&state, sender, args)?;
            }
            Ok(())
        });
        let target = &$session.$field;
        let vtable = unsafe { abi::vtable::<$interface>(target.raw()) };
        $session
            .events
            .push(Event::new(target, vtable.$add, vtable.$remove, &handler)?);
    }};
}

impl State {
    fn events(self: &Rc<Self>, session: &mut Session) -> Result<(), Hr> {
        let any = wide("*");
        call!(
            session.web.raw(),
            ICoreWebView2,
            add_resource_filter,
            any.as_ptr(),
            0
        )?;
        // Die ältere Überladung erfasst Worker und bestimmte Frames nicht.
        // Eine Laufzeit ohne quellenübergreifenden Filter bleibt geschlossen.
        let modern = session.web.query(&WEBVIEW22)?;
        call!(
            modern.raw(),
            ICoreWebView2_22,
            add_resource_filter,
            any.as_ptr(),
            0,
            7
        )?;

        let environment = session.environment.clone();
        let forbidden = response(&environment, 403, None)?;
        let weak = Rc::downgrade(self);
        let handler = callback(RESOURCE_REQUESTED, move |_: Raw, args: Raw| {
            // Zuerst die Sperrantwort setzen. Jeder Fehler bei einer Freigabe
            // behält die Sperre bei und kann keine echte Anfrage auslösen.
            call!(
                args,
                ICoreWebView2WebResourceRequestedEventArgs,
                put_response,
                forbidden.raw()
            )?;
            if let Some(state) = weak.upgrade() {
                if let Ok(Some(resource)) = state.request(args) {
                    if let Ok(allowed) = response(&environment, 200, Some(resource)) {
                        call!(
                            args,
                            ICoreWebView2WebResourceRequestedEventArgs,
                            put_response,
                            allowed.raw()
                        )?;
                    }
                }
            }
            Ok(())
        });
        let vtable = unsafe { abi::vtable::<ICoreWebView2>(session.web.raw()) };
        session.events.push(Event::new(
            &session.web,
            vtable.add_resource_requested,
            vtable.remove_resource_requested,
            &handler,
        )?);
        event!(
            self,
            session,
            web,
            ICoreWebView2,
            add_navigation_starting,
            remove_navigation_starting,
            NAVIGATION_STARTING,
            State::navigation_starting
        );
        event!(
            self,
            session,
            web,
            ICoreWebView2,
            add_navigation_completed,
            remove_navigation_completed,
            NAVIGATION_COMPLETED,
            State::navigation_completed
        );
        event!(
            self,
            session,
            web,
            ICoreWebView2,
            add_frame_navigation_starting,
            remove_frame_navigation_starting,
            NAVIGATION_STARTING,
            |_, _, args| call!(
                args,
                ICoreWebView2NavigationStartingEventArgs,
                put_cancel,
                1
            )
        );
        event!(
            self,
            session,
            web,
            ICoreWebView2,
            add_new_window_requested,
            remove_new_window_requested,
            NEW_WINDOW_REQUESTED,
            State::new_window
        );
        event!(
            self,
            session,
            web,
            ICoreWebView2,
            add_web_message_received,
            remove_web_message_received,
            WEB_MESSAGE_RECEIVED,
            State::web_message
        );
        event!(
            self,
            session,
            web,
            ICoreWebView2,
            add_permission_requested,
            remove_permission_requested,
            PERMISSION_REQUESTED,
            |_, _, args| call!(
                args,
                ICoreWebView2PermissionRequestedEventArgs,
                put_state,
                2
            )
        );
        event!(
            self,
            session,
            web,
            ICoreWebView2,
            add_process_failed,
            remove_process_failed,
            PROCESS_FAILED,
            State::process_failed
        );
        event!(
            self,
            session,
            controller,
            ICoreWebView2Controller,
            add_move_focus_requested,
            remove_move_focus_requested,
            MOVE_FOCUS_REQUESTED,
            State::move_focus
        );
        event!(
            self,
            session,
            controller,
            ICoreWebView2Controller,
            add_got_focus,
            remove_got_focus,
            FOCUS_CHANGED,
            State::got_focus
        );
        event!(
            self,
            session,
            controller,
            ICoreWebView2Controller,
            add_accelerator,
            remove_accelerator,
            ACCELERATOR_PRESSED,
            State::accelerator
        );
        Ok(())
    }

    fn request(&self, args: Raw) -> Result<Option<Resource>, Hr> {
        let request = out(|value| {
            call!(
                args,
                ICoreWebView2WebResourceRequestedEventArgs,
                request,
                value
            )
        })?;
        let method = take_wide(16, |out| {
            call!(request.raw(), ICoreWebView2WebResourceRequest, method, out)
        })?;
        if method != "GET" || self.failed.get() {
            return Ok(None);
        }
        let uri = take_wide(8192, |out| {
            call!(request.raw(), ICoreWebView2WebResourceRequest, uri, out)
        })?;
        let Some(path) = uri
            .strip_prefix(self.mode.origin())
            .and_then(|path| path.strip_prefix('/'))
        else {
            return Ok(None);
        };
        if let Some(page) = self.page.borrow().as_ref().filter(|page| page.uri == uri) {
            return Ok(Some(Resource(
                page.html.clone(),
                "text/html; charset=utf-8",
            )));
        }
        if let Some(asset) = path.strip_prefix("font/") {
            return Ok(crate::fonts::web_font_asset(asset)
                .map(|(bytes, mime)| Resource(glib::Bytes::from_static(bytes), mime)));
        }
        Ok(
            if uri.starts_with(self.mode.vendor()) || uri.starts_with(self.mode.images()) {
                (self.resource)(&uri)
            } else {
                None
            },
        )
    }

    fn navigation_starting(self: &Rc<Self>, _: Raw, args: Raw) -> Result<(), Hr> {
        let uri = take_wide(8192, |out| {
            call!(args, ICoreWebView2NavigationStartingEventArgs, uri, out)
        });
        let mut redirected = 0;
        let redirect = call!(
            args,
            ICoreWebView2NavigationStartingEventArgs,
            is_redirected,
            &mut redirected
        );
        if let Ok(uri) = uri.as_ref() {
            if redirect.is_ok() && redirected == 0 && !self.failed.get() {
                let page = self.page.borrow();
                if let Some(page) = page.as_ref() {
                    if page.uri == *uri && self.loading.get() && self.navigation.get().is_none() {
                        let mut id = 0;
                        if call!(
                            args,
                            ICoreWebView2NavigationStartingEventArgs,
                            navigation_id,
                            &mut id
                        )
                        .is_ok()
                        {
                            self.navigation.set(Some(id));
                            self.watch_navigation(uri.clone(), Some(id));
                            return Ok(());
                        }
                    }
                    if self.loaded.get()
                        && self.mode == Mode::Preview
                        && uri != &page.uri
                        && page.matches(uri)
                    {
                        return Ok(());
                    }
                }
            }
        }
        call!(
            args,
            ICoreWebView2NavigationStartingEventArgs,
            put_cancel,
            1
        )?;
        let mut user = 0;
        call!(
            args,
            ICoreWebView2NavigationStartingEventArgs,
            user_initiated,
            &mut user
        )?;
        if let Ok(uri) = uri {
            if user != 0 && redirected == 0 {
                self.external(uri);
            }
        }
        Ok(())
    }

    fn navigation_completed(self: &Rc<Self>, sender: Raw, args: Raw) -> Result<(), Hr> {
        let mut id = 0;
        call!(
            args,
            ICoreWebView2NavigationCompletedEventArgs,
            navigation_id,
            &mut id
        )?;
        if self.navigation.get() != Some(id) {
            return Ok(());
        }
        let mut success = 0;
        call!(
            args,
            ICoreWebView2NavigationCompletedEventArgs,
            success,
            &mut success
        )?;
        let source = take_wide(8192, |out| call!(sender, ICoreWebView2, source, out));
        let expected = self.page.borrow().as_ref().map(|page| page.uri.clone());
        let generation = self.generation.get();
        let weak = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            let Some(state) = weak.upgrade().filter(|state| {
                state.loading.get()
                    && expected
                        .as_ref()
                        .is_some_and(|uri| state.current_navigation(generation, Some(id), uri))
            }) else {
                return;
            };
            state.loading.set(false);
            if success == 0 || !source.is_ok_and(|uri| state.same_page(&uri)) {
                state.fail(
                    state
                        .lang
                        .text(
                            "Das lokale Markdown-Dokument konnte nicht geladen werden.",
                            "The local Markdown document could not be loaded.",
                        )
                        .into(),
                    false,
                );
                return;
            }
            state.loaded.set(true);
            state.update_zoom();
            if let Some(view) = state.view.upgrade() {
                for loaded in state.on_load.borrow().clone() {
                    loaded(&view);
                }
            }
        });
        Ok(())
    }

    fn new_window(self: &Rc<Self>, _: Raw, args: Raw) -> Result<(), Hr> {
        call!(
            args,
            ICoreWebView2NewWindowRequestedEventArgs,
            put_handled,
            1
        )?;
        let mut user = 0;
        call!(
            args,
            ICoreWebView2NewWindowRequestedEventArgs,
            user_initiated,
            &mut user
        )?;
        if user != 0 {
            self.external(take_wide(8192, |out| {
                call!(args, ICoreWebView2NewWindowRequestedEventArgs, uri, out)
            })?);
        }
        Ok(())
    }

    fn external(self: &Rc<Self>, uri: String) {
        if self.mode != Mode::Preview || !self.loaded.get() || self.same_page(&uri) {
            return;
        }
        let weak = Rc::downgrade(self);
        let page = self.page.borrow().as_ref().map(|page| page.uri.clone());
        let generation = self.generation.get();
        let navigation = self.navigation.get();
        glib::idle_add_local_once(move || {
            let Some(state) = weak.upgrade().filter(|state| {
                state.loaded.get()
                    && page
                        .as_ref()
                        .is_some_and(|uri| state.current_navigation(generation, navigation, uri))
            }) else {
                return;
            };
            let callback = state.link.borrow().clone();
            if let Some(callback) = callback {
                callback(&uri);
            }
        });
    }

    fn process_failed(self: &Rc<Self>, _: Raw, args: Raw) -> Result<(), Hr> {
        // COREWEBVIEW2_PROCESS_FAILED_KIND aus der WebView2-ABI.
        const BROWSER_PROCESS_EXITED: i32 = 0;
        const RENDER_PROCESS_EXITED: i32 = 1;
        const RENDER_PROCESS_UNRESPONSIVE: i32 = 2;
        const FRAME_RENDER_PROCESS_EXITED: i32 = 3;

        let mut kind = -1;
        call!(args, ICoreWebView2ProcessFailedEventArgs, kind, &mut kind)?;
        let message = match kind {
            BROWSER_PROCESS_EXITED => self.lang.text(
                "Der WebView2-Browserprozess wurde beendet.",
                "The WebView2 browser process exited.",
            ),
            RENDER_PROCESS_EXITED => self.lang.text(
                "Der WebView2-Prozess für das Dokument wurde beendet.",
                "The WebView2 document renderer exited.",
            ),
            // Ein hängender Renderer kann sich erholen. Frames und Nebenprozesse
            // besitzen den Eingabepuffer des Hauptdokuments nicht.
            RENDER_PROCESS_UNRESPONSIVE | FRAME_RENDER_PROCESS_EXITED => return Ok(()),
            _ => return Ok(()),
        };
        let weak = Rc::downgrade(self);
        let generation = self.generation.get();
        glib::idle_add_local_once(move || {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.generation.get() == generation)
            {
                state.fail(message.into(), false);
            }
        });
        Ok(())
    }

    fn got_focus(self: &Rc<Self>, _: Raw, _: Raw) -> Result<(), Hr> {
        let weak = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            if let Some(state) = weak.upgrade() {
                let focused = state
                    .host
                    .borrow()
                    .as_ref()
                    .is_some_and(|host| host.has_focus());
                if focused {
                    if let Some(view) = state
                        .view
                        .upgrade()
                        .filter(|view| view.is_mapped() && !view.has_focus())
                    {
                        view.grab_focus();
                    }
                }
            }
        });
        Ok(())
    }

    fn move_focus(self: &Rc<Self>, _: Raw, args: Raw) -> Result<(), Hr> {
        let mut reason = 0;
        call!(
            args,
            ICoreWebView2MoveFocusRequestedEventArgs,
            reason,
            &mut reason
        )?;
        call!(
            args,
            ICoreWebView2MoveFocusRequestedEventArgs,
            put_handled,
            1
        )?;
        let view = self.view.clone();
        glib::idle_add_local_once(move || {
            if let Some(view) = view.upgrade() {
                if let Some(window) = view.root().and_downcast::<gtk::Window>() {
                    window.child_focus(if reason == 2 {
                        gtk::DirectionType::TabBackward
                    } else {
                        gtk::DirectionType::TabForward
                    });
                }
            }
        });
        Ok(())
    }

    fn accelerator(self: &Rc<Self>, _: Raw, args: Raw) -> Result<(), Hr> {
        let mut kind = 0;
        call!(
            args,
            ICoreWebView2AcceleratorKeyPressedEventArgs,
            kind,
            &mut kind
        )?;
        if kind != 0 && kind != 2 {
            return Ok(());
        }
        let mut key = 0;
        call!(
            args,
            ICoreWebView2AcceleratorKeyPressedEventArgs,
            virtual_key,
            &mut key
        )?;
        let Some(accel) = native::accelerator(key) else {
            return Ok(());
        };
        let Some(view) = self.view.upgrade() else {
            return Ok(());
        };
        let Some(window) = view.root().and_downcast::<gtk::Window>() else {
            return Ok(());
        };
        let Some(app) = window.application() else {
            return Ok(());
        };
        let Some((keyval, modifiers)) = gtk::accelerator_parse(&accel) else {
            return Ok(());
        };
        let ctrl = modifiers.contains(gdk::ModifierType::CONTROL_MASK);
        let primary = ctrl
            && !modifiers.contains(gdk::ModifierType::ALT_MASK)
            && (crate::editor_shortcuts::command(keyval).is_some()
                || matches!(keyval, gdk::Key::g | gdk::Key::h)
                || (keyval == gdk::Key::m && modifiers.contains(gdk::ModifierType::SHIFT_MASK)));
        let action = app
            .actions_for_accel(&accel)
            .first()
            .cloned()
            .and_then(|action| gtk::gio::Action::parse_detailed_name(&action).ok());
        if !primary && action.is_none() {
            return Ok(());
        }
        call!(
            args,
            ICoreWebView2AcceleratorKeyPressedEventArgs,
            put_handled,
            1
        )?;
        let view = view.downgrade();
        let window = window.downgrade();
        glib::idle_add_local_once(move || {
            let (Some(view), Some(window)) = (
                view.upgrade().filter(|v| v.is_mapped() && v.is_sensitive()),
                window.upgrade(),
            ) else {
                return;
            };
            // Das Child-HWND bekommt Tastaturereignisse vor GDK. Bekannte
            // Fastra-Kürzel laufen trotzdem durch die GTK-Tastaturcontroller.
            let controllers = window.observe_controllers();
            for index in 0..controllers.n_items() {
                if let Some(keys) = controllers
                    .item(index)
                    .and_downcast::<gtk::EventControllerKey>()
                {
                    if keys.propagation_phase() == gtk::PropagationPhase::Capture
                        && keys.emit_by_name::<bool>("key-pressed", &[&keyval, &key, &modifiers])
                    {
                        return;
                    }
                }
            }
            if let Some((name, target)) = action {
                let _ = view.activate_action(&name, target.as_ref());
            }
        });
        Ok(())
    }

    fn same_page(&self, uri: &str) -> bool {
        !self.failed.get()
            && self
                .page
                .borrow()
                .as_ref()
                .is_some_and(|page| page.matches(uri))
    }
}

fn response(environment: &Com, status: i32, resource: Option<Resource>) -> Result<Com, Hr> {
    let (stream, mime, reason) = if let Some(Resource(bytes, mime)) = resource {
        let len = u32::try_from(bytes.len()).map_err(|_| FAIL)?;
        let raw = unsafe { native::SHCreateMemStream(bytes.as_ref().as_ptr(), len) };
        (Some(unsafe { Com::from_owned(raw)? }), mime, "OK")
    } else {
        (None, "text/plain", "Forbidden")
    };
    let headers = wide(format!(
        "Content-Type: {mime}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n"
    ));
    let reason = wide(reason);
    let stream_raw = stream.as_ref().map_or(ptr::null_mut(), Com::raw);
    out(|out| {
        call!(
            environment.raw(),
            ICoreWebView2Environment,
            create_response,
            stream_raw,
            status,
            reason.as_ptr(),
            headers.as_ptr(),
            out
        )
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    token: String,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    payload: Option<Value>,
    #[serde(default)]
    reply: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScriptResult {
    ok: bool,
    text: String,
    truthy: bool,
    boolean: bool,
}

impl State {
    fn channels(&self) -> &'static [Channel] {
        match self.mode {
            Mode::Preview => &[Channel::Position, Channel::CodeCopy],
            Mode::Rich => &[Channel::Visual, Channel::Copy],
        }
    }

    fn bridge(&self) -> Result<String, Hr> {
        let limits = self
            .channels()
            .iter()
            .map(|channel| (channel.name(), channel.limit()))
            .collect::<std::collections::BTreeMap<_, _>>();
        Ok(include_str!("webview2/bridge.js")
            .replace("__ORIGIN__", &json!(self.mode.origin()).to_string())
            .replace(
                "__TOKEN__",
                &json!(self.token.as_ref().map_err(|hr| *hr)?).to_string(),
            )
            .replace("__LIMITS__", &json!(limits).to_string())
            .replace("__MAX_MESSAGE__", &MAX_MESSAGE.to_string()))
    }

    fn web_message(self: &Rc<Self>, _: Raw, args: Raw) -> Result<(), Hr> {
        let source = take_wide(8192, |out| {
            call!(args, ICoreWebView2WebMessageReceivedEventArgs, source, out)
        })?;
        if !self.loaded.get() || !self.same_page(&source) {
            return Ok(());
        }
        let Ok(raw) = take_wide(MAX_MESSAGE, |out| {
            call!(args, ICoreWebView2WebMessageReceivedEventArgs, message, out)
        }) else {
            return Ok(());
        };
        if raw.len() > MAX_MESSAGE {
            return Ok(());
        }
        let Ok(message) = serde_json::from_str::<Envelope>(&raw) else {
            return Ok(());
        };
        if self.token.as_ref().ok() != Some(&message.token) {
            return Ok(());
        }
        let weak = Rc::downgrade(self);
        let generation = self.generation.get();
        let navigation = self.navigation.get();
        glib::idle_add_local_once(move || {
            let Some(state) = weak.upgrade().filter(|state| {
                state.loaded.get() && state.current_navigation(generation, navigation, &source)
            }) else {
                return;
            };
            match (message.channel, message.reply, message.payload) {
                (Some(channel), None, Some(payload)) => {
                    if !state
                        .channels()
                        .iter()
                        .any(|allowed| allowed.name() == channel)
                    {
                        return;
                    }
                    let handler = state.messages.borrow().get(channel.as_str()).cloned();
                    if let Some((channel, handle)) = handler {
                        let valid = valid_payload(channel, &payload);
                        let raw = valid.then(|| payload.to_string());
                        if let Some(raw) = raw.as_deref().filter(|raw| raw.len() <= channel.limit())
                        {
                            handle(Some(raw));
                        }
                    }
                }
                (None, Some(id), Some(payload)) => {
                    let pending = state.pending.borrow_mut().remove(&id);
                    if let Some(pending) = pending.filter(|pending| {
                        source == pending.uri
                            || source
                                .strip_prefix(&pending.uri)
                                .is_some_and(|tail| tail.starts_with('#'))
                    }) {
                        let value = serde_json::from_value::<ScriptResult>(payload)
                            .map_err(|_| state.script_error())
                            .and_then(|result| {
                                if result.ok {
                                    Ok(JsValue {
                                        text: result.text,
                                        truthy: result.truthy,
                                        boolean: result.boolean,
                                    })
                                } else {
                                    Err(state.script_error())
                                }
                            });
                        (pending.callback)(value);
                    }
                }
                _ => {}
            }
        });
        Ok(())
    }

    fn script_error(&self) -> String {
        self.lang
            .text(
                "JavaScript in WebView2 konnte nicht ausgeführt werden.",
                "JavaScript in WebView2 could not run.",
            )
            .into()
    }

    fn execute(&self, script: &str, completion: Option<Com>) -> Result<(), Hr> {
        if !self.loaded.get() {
            return Err(FAIL);
        }
        let web = self
            .session
            .borrow()
            .as_ref()
            .map(|session| session.web.clone())
            .ok_or(FAIL)?;
        let handler =
            completion.unwrap_or_else(|| callback(SCRIPT_COMPLETED, |_: Hr, _: *const u16| Ok(())));
        call!(
            web.raw(),
            ICoreWebView2,
            execute_script,
            wide(script).as_ptr(),
            handler.raw()
        )
    }

    fn finish_reply(&self, id: u64) {
        let pending = self.pending.borrow_mut().remove(&id);
        if let Some(pending) = pending {
            (pending.callback)(Err(self.script_error()));
        }
    }

    fn run_async(self: &Rc<Self>, body: &str, done: Reply) {
        let uri = self.page.borrow().as_ref().map(|page| page.uri.clone());
        let Some((uri, token)) = uri
            .zip(self.token.as_ref().ok())
            .filter(|_| self.loaded.get() && self.pending.borrow().len() < MAX_PENDING)
        else {
            done(Err(self.script_error()));
            return;
        };
        let id = self.next_reply.get().wrapping_add(1);
        self.next_reply.set(id);
        self.pending.borrow_mut().insert(
            id,
            Pending {
                callback: done,
                uri,
            },
        );
        // ExecuteScript gibt Promises nicht als Ergebnis zurück. Der private
        // Rückkanal antwortet erst nach await und ist an dieselbe Seite gebunden.
        let token = json!(token);
        let script = format!(
            r#"
            (() => {{
                const reply = window.__fastraReply;
                (async () => {{
                    let ok = true, text = '', truthy = false, boolean = false;
                    try {{
                        const value = await (async () => {{ {body}
                        }})();
                        text = String(value);
                        truthy = Boolean(value);
                        boolean = typeof value === 'boolean';
                        if (text.length > {MAX_MESSAGE}) throw new Error();
                    }} catch (_) {{ ok = false; text = ''; }}
                    reply({token}, {id}, ok, text, truthy, boolean);
                }})();
            }})()
        "#
        );
        let weak = Rc::downgrade(self);
        let completion = callback(SCRIPT_COMPLETED, move |hr: Hr, _: *const u16| {
            if hr < 0 {
                let weak = weak.clone();
                glib::idle_add_local_once(move || {
                    if let Some(state) = weak.upgrade() {
                        state.finish_reply(id);
                    }
                });
            }
            Ok(())
        });
        if self.execute(&script, Some(completion)).is_err() {
            self.finish_reply(id);
            return;
        }
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(JS_TIMEOUT, move || {
            if let Some(state) = weak.upgrade() {
                state.finish_reply(id);
            }
        });
    }
}

fn valid_payload(channel: Channel, value: &Value) -> bool {
    if !value.is_object() {
        return false;
    }
    let string = |key| value[key].is_string();
    match channel {
        Channel::Position => {
            string("token") && string("epoch") && value["line"].is_u64() && value["column"].is_u64()
        }
        Channel::CodeCopy => {
            string("token") && value["block"].is_u64() && value["request"].is_u64()
        }
        Channel::Copy => {
            string("session")
                && string("bookmark")
                && string("plain")
                && string("html")
                && string("markdown")
        }
        Channel::Visual => {
            string("session")
                && match value["kind"].as_str() {
                    Some("change") => {
                        string("base") && string("markdown") && value["revision"].is_u64()
                    }
                    Some("linuxPaste") => string("bookmark"),
                    Some(
                        "linkMenu" | "clipboardError" | "outlinePosition" | "viewport"
                        | "tableContext" | "protectedFormat" | "tableError",
                    ) => true,
                    _ => false,
                }
        }
    }
}

impl ViewExt for View {
    fn load_document(&self, html: &str) {
        let Some(state) = lookup(self) else { return };
        let nonce = match native::nonce() {
            Ok(nonce) => nonce,
            Err(hr) => {
                state.start_error(hr);
                return;
            }
        };
        state.loaded.set(false);
        state.loading.set(true);
        state.navigation.set(None);
        state.fail_replies(&state.script_error());
        *state.page.borrow_mut() = Some(Page {
            uri: format!("{}/document/{nonce}.html", state.mode.origin()),
            html: glib::Bytes::from_owned(html.as_bytes().to_vec()),
        });
        state.navigate();
    }

    fn stop_document(&self) {
        if let Some(state) = lookup(self) {
            state.navigation.set(None);
            state.loading.set(false);
            state.loaded.set(false);
            state.page.borrow_mut().take();
            if let Some(session) = state.session.borrow().clone() {
                let _ = call!(session.web.raw(), ICoreWebView2, stop);
            }
            state.fail_replies(&state.script_error());
        }
    }

    fn is_document_loading(&self) -> bool {
        lookup(self).is_some_and(|state| !state.failed.get() && state.loading.get())
    }

    #[cfg(debug_assertions)]
    fn is_current_document(&self) -> bool {
        lookup(self).is_some_and(|state| {
            if !state.loaded.get() {
                return false;
            }
            let session = state.session.borrow().clone();
            session.is_some_and(|session| {
                take_wide(8192, |out| {
                    call!(session.web.raw(), ICoreWebView2, source, out)
                })
                .is_ok_and(|uri| state.same_page(&uri))
            })
        })
    }

    fn connect_document_loaded(&self, callback: impl Fn(&View) + 'static) {
        if let Some(state) = lookup(self) {
            state.on_load.borrow_mut().push(Rc::new(callback));
        }
    }

    fn connect_failure(&self, callback: impl Fn(&View) + 'static) {
        if let Some(state) = lookup(self) {
            state.on_failure.borrow_mut().push(Rc::new(callback));
        }
    }

    fn connect_external_link(&self, callback: impl Fn(&str) + 'static) {
        if let Some(state) = lookup(self) {
            *state.link.borrow_mut() = Some(Rc::new(callback));
        }
    }

    fn connect_message(&self, channel: Channel, callback: impl Fn(Option<&str>) + 'static) {
        if let Some(state) = lookup(self) {
            state
                .messages
                .borrow_mut()
                .insert(channel.name(), (channel, Rc::new(callback)));
        }
    }

    #[cfg(debug_assertions)]
    fn add_start_script(&self, script: &str) {
        if let Some(state) = lookup(self) {
            state.start_scripts.borrow_mut().push(script.to_owned());
            if let Some(session) = state.session.borrow().clone() {
                let handler = callback(START_SCRIPT_COMPLETED, |hr, _: *const u16| check(hr));
                let _ = call!(
                    session.web.raw(),
                    ICoreWebView2,
                    add_start_script,
                    wide(script).as_ptr(),
                    handler.raw()
                );
            }
        }
    }

    fn evaluate(&self, script: &str) {
        if let Some(state) = lookup(self) {
            let _ = state.execute(script, None);
        }
    }

    fn evaluate_async(&self, body: &str, callback: impl FnOnce(Result<JsValue, String>) + 'static) {
        if let Some(state) = lookup(self) {
            state.run_async(body, Box::new(callback));
        } else {
            callback(Err("WebView2".into()));
        }
    }

    fn set_color_scheme(&self, dark: bool) {
        if let Some(state) = lookup(self) {
            if state.dark.replace(dark) != dark {
                state.update_color_scheme();
            }
        }
    }

    fn set_web_background(&self, color: &gdk::RGBA) {
        if let Some(state) = lookup(self) {
            let component = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
            state.background.set(Color {
                a: 255,
                r: component(color.red()),
                g: component(color.green()),
                b: component(color.blue()),
            });
            state.update_background();
        }
    }

    fn set_text_zoom(&self, factor: f64) {
        if let Some(state) = lookup(self) {
            state.zoom.set(factor);
            state.update_zoom();
        }
    }

    fn clear_find(&self) {
        self.evaluate("CSS.highlights.delete('fastra-find');CSS.highlights.delete('fastra-find-current');delete window.fastraFindIndex;");
    }

    fn find(
        &self,
        text: &str,
        insensitive: bool,
        backwards: bool,
        repeat: bool,
        callback: impl FnOnce(u32) + 'static,
    ) {
        let text = json!(text);
        self.evaluate_async(
            &format!(
                include_str!("webview2/find.js"),
                text = text,
                insensitive = insensitive,
                backwards = backwards,
                repeat = repeat
            ),
            move |result| {
                callback(
                    result
                        .ok()
                        .and_then(|result| result.to_str().parse().ok())
                        .unwrap_or(0),
                )
            },
        );
    }

    fn print(
        &self,
        parent: &gtk::ApplicationWindow,
        target: PrintTarget,
        options: PrintOptions,
        callback: impl FnOnce(Result<(), String>) + 'static,
    ) {
        if let Some(state) = lookup(self) {
            printing::run(&state, parent, target, options, Box::new(callback));
        } else {
            callback(Err("WebView2".into()));
        }
    }
}
