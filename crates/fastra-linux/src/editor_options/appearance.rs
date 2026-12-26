//! Appweite Auswahl wie NSApp.appearance; verändert keine Desktop-Einstellungen.
use super::*;
use gtk::gio;
mod choice;
mod controls;
mod store;
mod web;
use store::Mode;
pub(crate) use web::install as install_web;
type Watcher = Rc<dyn Fn() -> bool>;
struct State {
    mode: Cell<Mode>,
    loaded: Cell<bool>,
    busy: Cell<bool>,
    queued: Cell<bool>,
    applying: Cell<bool>,
    pending: Cell<Option<Mode>>,
    error: RefCell<Option<String>>,
    watchers: RefCell<Vec<Watcher>>,
    app: RefCell<glib::WeakRef<gtk::Application>>,
    settings: RefCell<glib::WeakRef<gtk::Settings>>,
    hold: RefCell<Option<gio::ApplicationHoldGuard>>,
    controls: RefCell<Vec<controls::Controls>>,
}
thread_local! {static STATE:Rc<State>=Rc::new(State{mode:Cell::new(Mode::System),loaded:Cell::new(false),busy:Cell::new(false),queued:Cell::new(false),applying:Cell::new(false),pending:Cell::new(None),error:RefCell::new(None),watchers:RefCell::new(Vec::new()),app:RefCell::new(glib::WeakRef::new()),settings:RefCell::new(glib::WeakRef::new()),hold:RefCell::new(None),controls:RefCell::new(Vec::new())});}
fn state() -> Rc<State> {
    STATE.with(Clone::clone)
}
impl State {
    fn refresh(&self) {
        controls::refresh(self);
    }
    fn notify(&self) {
        let watchers = self.watchers.borrow().clone();
        let expired: Vec<_> = watchers.iter().filter(|watch| !watch()).cloned().collect();
        self.watchers
            .borrow_mut()
            .retain(|watch| !expired.iter().any(|old| Rc::ptr_eq(old, watch)));
    }
    fn apply(&self) {
        if !self.applying.replace(true) {
            if let Some(settings) = self.settings.borrow().upgrade() {
                #[cfg(unix)]
                match self.mode.get().explicit() {
                    Some(dark) => set_preferred_dark(&settings, dark),
                    None => settings.reset_property("gtk-application-prefer-dark-theme"),
                }
                #[cfg(windows)]
                set_preferred_dark(
                    &settings,
                    self.mode
                        .get()
                        .explicit()
                        .or_else(crate::windows_native::system_dark)
                        .unwrap_or(false),
                );
                #[cfg(windows)]
                if let Some(app) = self.app.borrow().upgrade() {
                    let dark = dark(&settings);
                    for window in app.windows() {
                        crate::windows_native::title_theme(&window, dark);
                    }
                }
            }
            self.applying.set(false);
        }
        self.notify();
        self.refresh();
    }
    fn load(self: &Rc<Self>) {
        if self.busy.replace(true) {
            return;
        }
        self.refresh();
        let root = config_root();
        let weak = Rc::downgrade(self);
        crate::git_view::background(
            move || root.and_then(|root| store::load(&root)),
            move |result| {
                let Some(state) = weak.upgrade() else { return };
                state.busy.set(false);
                match result {
                    Ok(mode) => {
                        state.mode.set(mode);
                        state.loaded.set(true);
                        state.error.borrow_mut().take();
                    }
                    Err(error) => {
                        *state.error.borrow_mut() = Some(error);
                    }
                }
                state.apply();
            },
        );
    }
    fn retain_app(&self) {
        if self.hold.borrow().is_none() {
            if let Some(app) = self.app.borrow().upgrade() {
                *self.hold.borrow_mut() = Some(app.hold());
            }
        }
    }
    fn choose(self: &Rc<Self>, mode: Mode) {
        if !self.loaded.get() || self.applying.get() {
            return;
        }
        self.mode.set(mode);
        self.pending.set(Some(mode));
        self.error.borrow_mut().take();
        self.retain_app();
        self.apply();
        if self.queued.replace(true) {
            return;
        }
        let state = self.clone();
        glib::idle_add_local_once(move || {
            state.queued.set(false);
            state.save();
        });
    }
    fn save(self: &Rc<Self>) {
        if self.busy.get() {
            return;
        }
        let Some(mode) = self.pending.take() else {
            self.hold.borrow_mut().take();
            return;
        };
        self.busy.set(true);
        self.retain_app();
        self.refresh();
        let root = config_root();
        let weak = Rc::downgrade(self);
        crate::git_view::background(
            move || root.and_then(|root| store::save(&root, mode)),
            move |result| {
                let Some(state) = weak.upgrade() else { return };
                state.busy.set(false);
                match result {
                    Ok(()) => {
                        state.error.borrow_mut().take();
                        state.save();
                    }
                    Err(error) => {
                        if state.pending.get().is_none() {
                            state.pending.set(Some(mode));
                        }
                        *state.error.borrow_mut() = Some(error);
                        state.hold.borrow_mut().take();
                    }
                }
                state.refresh();
            },
        );
    }
}
pub(crate) fn explicit() -> Option<bool> {
    state().mode.get().explicit()
}
fn dark_theme_override(theme: &str) -> bool {
    let theme = theme.to_ascii_lowercase();
    theme.ends_with(":dark") || theme.ends_with("-dark")
}
#[cfg(windows)]
pub(crate) const COLOR_PROPERTY: &str = "gtk-interface-color-scheme";
#[cfg(unix)]
pub(crate) const COLOR_PROPERTY: &str = "gtk-application-prefer-dark-theme";

pub(crate) fn set_preferred_dark(settings: &gtk::Settings, dark: bool) {
    #[cfg(unix)]
    settings.set_gtk_application_prefer_dark_theme(dark);
    #[cfg(windows)]
    settings.set_gtk_interface_color_scheme(if dark {
        gtk::InterfaceColorScheme::Dark
    } else {
        gtk::InterfaceColorScheme::Light
    });
}

pub(crate) fn prefers_dark(settings: &gtk::Settings) -> bool {
    #[cfg(windows)]
    {
        settings.gtk_interface_color_scheme() == gtk::InterfaceColorScheme::Dark
    }
    #[cfg(unix)]
    {
        settings.is_gtk_application_prefer_dark_theme()
    }
}

pub(crate) fn dark(settings: &gtk::Settings) -> bool {
    explicit().unwrap_or_else(|| {
        prefers_dark(settings)
            || std::env::var("GTK_THEME").is_ok_and(|theme| dark_theme_override(&theme))
            || settings
                .gtk_theme_name()
                .is_some_and(|name| name.to_lowercase().contains("dark"))
    })
}
pub(crate) fn watch(callback: impl Fn() -> bool + 'static) {
    state().watchers.borrow_mut().push(Rc::new(callback));
}
pub(crate) fn install(app: &gtk::Application) {
    #[cfg(windows)]
    app.connect_window_added(|_, window| {
        window.connect_realize(|window| {
            let settings = window.settings();
            crate::windows_native::title_theme(window, dark(&settings));
        });
    });
    let state = state();
    *state.app.borrow_mut() = app.downgrade();
    let owner = state.clone();
    app.connect_startup(move |_| {
        let Some(settings) = gtk::Settings::default() else {
            return;
        };
        *owner.settings.borrow_mut() = settings.downgrade();
        for property in ["gtk-theme-name", COLOR_PROPERTY] {
            let weak = Rc::downgrade(&owner);
            settings.connect_notify_local(Some(property), move |_, _| {
                if let Some(state) = weak.upgrade().filter(|state| !state.applying.get()) {
                    state.notify();
                }
            });
        }
        owner.apply();
        #[cfg(windows)]
        {
            let mut last = crate::windows_native::system_dark();
            let weak = Rc::downgrade(&owner);
            glib::timeout_add_local(std::time::Duration::from_secs(2), move || {
                let Some(state) = weak.upgrade() else {
                    return glib::ControlFlow::Break;
                };
                let current = crate::windows_native::system_dark();
                if current != last {
                    last = current;
                    if state.mode.get().explicit().is_none() {
                        state.apply();
                    }
                }
                glib::ControlFlow::Continue
            });
        }
    });
    state.load();
}
pub(super) fn controls(lang: crate::Language, root: &gtk::Box) {
    controls::install(lang, root);
}
pub(crate) fn pending() -> bool {
    let state = state();
    state.queued.get()
        || state.loaded.get() && state.busy.get()
        || state.pending.get().is_some() && state.error.borrow().is_none()
}
pub(super) fn can_close(ui: &Ui) -> bool {
    if !pending() {
        return true;
    }
    ui.status.set_text(ui.lang.text(
        "Erscheinungsbild wird noch gespeichert. Schließen danach erneut wählen.",
        "Appearance preference is still being saved. Request close again after completion.",
    ));
    false
}

#[cfg(debug_assertions)]
mod selftest;
#[cfg(debug_assertions)]
pub(crate) fn run_selftest(ui: Rc<Ui>) {
    selftest::run(ui);
}

pub(super) fn resize_controls(window: &gtk::Window) {
    controls::resize(window);
}

#[cfg(test)]
mod tests {
    use super::dark_theme_override;

    #[test]
    fn gtk_theme_dark_variants_are_case_insensitive() {
        for theme in [
            "Adwaita:dark",
            "Adwaita:DARK",
            "Adwaita-dark",
            "Adwaita-DaRk",
        ] {
            assert!(dark_theme_override(theme), "{theme}");
        }
        for theme in [
            "",
            "Adwaita",
            "Adwaita:light",
            "DarkAdwaita",
            "Adwaita-dark:light",
        ] {
            assert!(!dark_theme_override(theme), "{theme}");
        }
    }
}
