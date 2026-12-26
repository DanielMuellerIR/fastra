use super::*;
use gtk::{gio, prelude::*};
use std::{cell::RefCell, rc::Rc};
use webkit6::prelude::*;

pub(crate) type View = webkit6::WebView;
type Found = Box<dyn FnOnce(u32)>;

struct State {
    mode: Mode,
    found: RefCell<Option<Found>>,
}

fn state(view: &View) -> &State {
    // Die Daten werden genau einmal gesetzt und bleiben an das Widget gebunden.
    unsafe { view.data::<State>("fastra-webkit").unwrap().as_ref() }
}

pub(crate) fn is_view(widget: &gtk::Widget) -> bool {
    widget.is::<View>()
}

#[cfg(debug_assertions)]
pub(crate) fn surface_handle(surface: &gdk::Surface) -> Option<u64> {
    let symbol = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"gdk_x11_surface_get_xid".as_ptr()) };
    if symbol.is_null() || !surface.type_().name().starts_with("GdkX11") {
        return None;
    }
    let get: unsafe extern "C" fn(*mut std::ffi::c_void) -> libc::c_ulong =
        unsafe { std::mem::transmute(symbol) };
    Some(unsafe { get(surface.as_ptr().cast()) } as u64)
}

pub(crate) fn new(mode: Mode, resource: impl Fn(&str) -> Option<Resource> + 'static) -> View {
    let context = webkit6::WebContext::new();
    let scheme = mode.scheme();
    context.register_uri_scheme(scheme, move |request| {
        if crate::fonts::serve(request, scheme) {
            return;
        }
        let uri = request.uri().unwrap_or_default();
        if let Some(Resource(bytes, mime)) = resource(uri.as_str()) {
            let stream = gio::MemoryInputStream::from_bytes(&bytes);
            request.finish(&stream, bytes.len() as i64, Some(mime));
        } else {
            let (code, message) = match mode {
                Mode::Preview => (
                    gio::IOErrorEnum::PermissionDenied,
                    "Unlisted preview resource",
                ),
                Mode::Rich if uri.starts_with(mode.images()) => (
                    gio::IOErrorEnum::NotFound,
                    "Image unavailable or outside verified budget",
                ),
                Mode::Rich => (
                    gio::IOErrorEnum::PermissionDenied,
                    "Unlisted rich editor resource",
                ),
            };
            request.finish_error(&mut glib::Error::new(code, message));
        }
    });
    if let Some(security) = context.security_manager() {
        security.register_uri_scheme_as_local(scheme);
        security.register_uri_scheme_as_secure(scheme);
        security.register_uri_scheme_as_display_isolated(scheme);
    }
    let view = View::builder()
        .web_context(&context)
        .network_session(&webkit6::NetworkSession::new_ephemeral())
        .user_content_manager(&webkit6::UserContentManager::new())
        .hexpand(true)
        .vexpand(true)
        .build();
    let settings = webkit6::Settings::new();
    settings.set_enable_html5_database(false);
    settings.set_enable_html5_local_storage(false);
    settings.set_javascript_can_open_windows_automatically(false);
    if mode == Mode::Preview {
        settings.set_enable_write_console_messages_to_stdout(false);
        settings.set_enable_dns_prefetching(false);
    }
    settings.set_zoom_text_only(true);
    view.set_settings(&settings);
    view.connect_permission_request(|_, request| {
        request.deny();
        true
    });
    view.connect_context_menu(|_, _, _| true);

    unsafe {
        view.set_data(
            "fastra-webkit",
            State {
                mode,
                found: RefCell::new(None),
            },
        );
    }
    if let Some(controller) = view.find_controller() {
        let weak = view.downgrade();
        let reply = move |count| {
            if let Some(view) = weak.upgrade() {
                let found = state(&view).found.borrow_mut().take();
                if let Some(found) = found {
                    found(count);
                }
            }
        };
        let success = reply.clone();
        controller.connect_found_text(move |_, count| success(count));
        controller.connect_failed_to_find_text(move |_| reply(0));
    }
    view
}

impl ViewExt for View {
    fn load_document(&self, html: &str) {
        self.load_html(html, Some(state(self).mode.base()));
    }

    fn stop_document(&self) {
        self.stop_loading();
    }

    fn is_document_loading(&self) -> bool {
        self.is_loading()
    }

    #[cfg(debug_assertions)]
    fn is_current_document(&self) -> bool {
        self.uri().as_deref() == Some(state(self).mode.base())
    }

    fn connect_document_loaded(&self, callback: impl Fn(&View) + 'static) {
        self.connect_load_changed(move |view, event| {
            if event == webkit6::LoadEvent::Finished {
                callback(view);
            }
        });
    }

    fn connect_failure(&self, callback: impl Fn(&View) + 'static) {
        self.connect_web_process_terminated(move |view, _| callback(view));
    }

    fn connect_external_link(&self, callback: impl Fn(&str) + 'static) {
        let mode = state(self).mode;
        let base = mode.base();
        let fragment = format!("{base}#");
        self.connect_decide_policy(move |_, decision, kind| {
            if !matches!(
                kind,
                webkit6::PolicyDecisionType::NavigationAction
                    | webkit6::PolicyDecisionType::NewWindowAction
            ) {
                return false;
            }
            let action = decision
                .downcast_ref::<webkit6::NavigationPolicyDecision>()
                .and_then(|value| value.navigation_action());
            let uri = action
                .as_ref()
                .and_then(|action| action.request())
                .and_then(|request| request.uri())
                .unwrap_or_default();
            if uri == base || (mode == Mode::Preview && uri.starts_with(&fragment)) {
                return false;
            }
            decision.ignore();
            if mode == Mode::Preview
                && action.is_some_and(|action| {
                    action.navigation_type() == webkit6::NavigationType::LinkClicked
                        && action.is_user_gesture()
                })
            {
                callback(&uri);
            }
            true
        });
    }

    fn connect_message(&self, channel: Channel, callback: impl Fn(Option<&str>) + 'static) {
        let manager = self.user_content_manager().unwrap();
        manager.register_script_message_handler(channel.name(), None);
        manager.connect_script_message_received(Some(channel.name()), move |_, value| {
            let raw = value.to_json(0).filter(|raw| raw.len() <= channel.limit());
            callback(raw.as_deref());
        });
    }

    #[cfg(debug_assertions)]
    fn add_start_script(&self, script: &str) {
        self.user_content_manager()
            .unwrap()
            .add_script(&webkit6::UserScript::new(
                script,
                webkit6::UserContentInjectedFrames::TopFrame,
                webkit6::UserScriptInjectionTime::Start,
                &[],
                &[],
            ));
    }

    fn evaluate(&self, script: &str) {
        self.evaluate_javascript(script, None, None, gio::Cancellable::NONE, |_| {});
    }

    fn evaluate_async(&self, body: &str, callback: impl FnOnce(Result<JsValue, String>) + 'static) {
        self.call_async_javascript_function(
            body,
            None,
            None,
            (state(self).mode == Mode::Rich).then_some(Mode::Rich.base()),
            gio::Cancellable::NONE,
            move |result| {
                callback(
                    result
                        .map(|value| JsValue {
                            text: value.to_str().into(),
                            truthy: value.to_boolean(),
                            boolean: value.is_boolean(),
                        })
                        .map_err(|error| error.to_string()),
                );
            },
        );
    }

    fn set_color_scheme(&self, _dark: bool) {}
    fn set_web_background(&self, color: &gdk::RGBA) {
        self.set_background_color(color);
    }

    fn set_text_zoom(&self, factor: f64) {
        self.set_zoom_level(factor);
    }

    fn clear_find(&self) {
        state(self).found.borrow_mut().take();
        if let Some(controller) = self.find_controller() {
            controller.search_finish();
        }
    }

    fn find(
        &self,
        text: &str,
        insensitive: bool,
        backwards: bool,
        repeat: bool,
        callback: impl FnOnce(u32) + 'static,
    ) {
        let Some(controller) = self.find_controller() else {
            callback(0);
            return;
        };
        let repeat = repeat && controller.search_text().as_deref() == Some(text);
        if !repeat {
            self.clear_find();
        }
        *state(self).found.borrow_mut() = Some(Box::new(callback));
        if repeat {
            if backwards {
                controller.search_previous();
            } else {
                controller.search_next();
            }
            return;
        }
        let mut options = webkit6::FindOptions::WRAP_AROUND;
        options.set(webkit6::FindOptions::CASE_INSENSITIVE, insensitive);
        options.set(webkit6::FindOptions::BACKWARDS, backwards);
        controller.search(text, options.bits(), 10_000);
    }

    fn print(
        &self,
        parent: &gtk::ApplicationWindow,
        target: PrintTarget,
        options: PrintOptions,
        callback: impl FnOnce(Result<(), String>) + 'static,
    ) {
        let operation = webkit6::PrintOperation::new(self);
        operation.set_page_setup(&options.page);
        let error = Rc::new(RefCell::new(None::<String>));
        let failed = error.clone();
        operation.connect_failed(move |_, detail| {
            *failed.borrow_mut() = Some(detail.to_string());
        });
        let done = Rc::new(RefCell::new(Some((callback, operation.clone()))));
        let finished = done.clone();
        operation.connect_finished(move |_| {
            let completion = finished.borrow_mut().take();
            if let Some((callback, _operation)) = completion {
                callback(error.borrow_mut().take().map_or(Ok(()), Err));
            }
        });
        match target {
            PrintTarget::Dialog => {
                if operation.run_dialog(Some(parent)) == webkit6::PrintOperationResponse::Cancel {
                    if let Some((callback, _operation)) = done.borrow_mut().take() {
                        callback(Err(crate::Language::from_environment()
                            .text("Drucken abgebrochen.", "Printing cancelled.")
                            .into()));
                    }
                }
            }
            #[cfg(debug_assertions)]
            PrintTarget::Pdf(path) => {
                let settings = gtk::PrintSettings::new();
                settings.set_printer("Print to File");
                settings.set("output-uri", Some(&gio::File::for_path(path).uri()));
                settings.set("output-file-format", Some("pdf"));
                operation.set_print_settings(&settings);
                operation.print();
            }
        }
    }
}
