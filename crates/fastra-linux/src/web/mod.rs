//! Gemeinsame Web-Oberfläche für lokale Markdown-Dokumente.
use gtk::{gdk, glib};
#[cfg(all(unix, debug_assertions))]
use std::path::PathBuf;

#[cfg(unix)]
mod webkit;
#[cfg(unix)]
pub(crate) use webkit::{is_view, new, View};
#[cfg(windows)]
mod webview2;
#[cfg(all(unix, debug_assertions))]
pub(crate) use webkit::surface_handle;
#[cfg(all(windows, debug_assertions))]
pub(crate) use webview2::surface_handle;
#[cfg(windows)]
pub(crate) use webview2::{is_view, new, set_recovery, View};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Preview,
    Rich,
}

impl Mode {
    #[cfg(unix)]
    pub(crate) const fn scheme(self) -> &'static str {
        match self {
            Self::Preview => "fastra-preview",
            Self::Rich => "fastra-rich",
        }
    }

    pub(crate) const fn vendor(self) -> &'static str {
        match self {
            #[cfg(unix)]
            Self::Preview => "fastra-preview://resource/",
            #[cfg(unix)]
            Self::Rich => "fastra-rich://resource/",
            #[cfg(windows)]
            Self::Preview => "https://fastra-preview.invalid/resource/",
            #[cfg(windows)]
            Self::Rich => "https://fastra-rich.invalid/resource/",
        }
    }

    pub(crate) const fn images(self) -> &'static str {
        match self {
            #[cfg(unix)]
            Self::Preview => "fastra-preview://image/",
            #[cfg(unix)]
            Self::Rich => "fastra-rich://image/",
            #[cfg(windows)]
            Self::Preview => "https://fastra-preview.invalid/image/",
            #[cfg(windows)]
            Self::Rich => "https://fastra-rich.invalid/image/",
        }
    }

    #[cfg(unix)]
    pub(crate) const fn base(self) -> &'static str {
        match self {
            Self::Preview => "fastra-preview://document/page",
            Self::Rich => "fastra-rich://document/page",
        }
    }

    #[cfg(windows)]
    const fn origin(self) -> &'static str {
        match self {
            Self::Preview => "https://fastra-preview.invalid",
            Self::Rich => "https://fastra-rich.invalid",
        }
    }

    pub(crate) fn csp_source(self) -> String {
        #[cfg(unix)]
        return format!("{}:", self.scheme());
        #[cfg(windows)]
        return self.origin().to_owned();
    }

    pub(crate) fn font_style(self) -> String {
        #[cfg(unix)]
        return crate::fonts::web_style(self.scheme());
        #[cfg(windows)]
        return crate::fonts::web_style_base(self.origin());
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Channel {
    Position,
    CodeCopy,
    Visual,
    Copy,
}

impl Channel {
    const fn name(self) -> &'static str {
        match self {
            Self::Position => "markdownPosition",
            Self::CodeCopy => "markdownCodeCopy",
            Self::Visual => "visualMarkdown",
            Self::Copy => "markdownCopy",
        }
    }

    const fn limit(self) -> usize {
        match self {
            Self::Position | Self::CodeCopy => 512,
            Self::Visual => 6 * 1024 * 1024,
            Self::Copy => 32 * 1024 * 1024,
        }
    }
}

pub(crate) struct Resource(pub glib::Bytes, pub &'static str);

pub(crate) struct JsValue {
    text: String,
    truthy: bool,
    boolean: bool,
}
impl JsValue {
    pub(crate) fn to_str(&self) -> &str {
        &self.text
    }
    pub(crate) fn is_boolean(&self) -> bool {
        self.boolean
    }
    pub(crate) fn to_boolean(&self) -> bool {
        self.truthy
    }
}

pub(crate) enum PrintTarget {
    Dialog,
    #[cfg(all(unix, debug_assertions))]
    Pdf(PathBuf),
    #[cfg(windows)]
    Pdf(crate::markdown::export::PdfExport),
}

pub(crate) struct PrintOptions {
    pub page: gtk::PageSetup,
    #[cfg(windows)]
    pub header_footer: bool,
    #[cfg(windows)]
    pub background: bool,
    #[cfg(windows)]
    pub title: String,
}

pub(crate) trait ViewExt {
    fn load_document(&self, html: &str);
    fn stop_document(&self);
    fn is_document_loading(&self) -> bool;
    #[cfg(debug_assertions)]
    fn is_current_document(&self) -> bool;
    fn connect_document_loaded(&self, callback: impl Fn(&View) + 'static);
    fn connect_failure(&self, callback: impl Fn(&View) + 'static);
    fn connect_external_link(&self, callback: impl Fn(&str) + 'static);
    fn connect_message(&self, channel: Channel, callback: impl Fn(Option<&str>) + 'static);
    #[cfg(debug_assertions)]
    fn add_start_script(&self, script: &str);
    fn evaluate(&self, script: &str);
    fn evaluate_async(&self, body: &str, callback: impl FnOnce(Result<JsValue, String>) + 'static);
    fn set_color_scheme(&self, dark: bool);
    fn set_web_background(&self, color: &gdk::RGBA);
    fn set_text_zoom(&self, factor: f64);
    fn clear_find(&self);
    fn find(
        &self,
        text: &str,
        insensitive: bool,
        backwards: bool,
        repeat: bool,
        callback: impl FnOnce(u32) + 'static,
    );
    fn print(
        &self,
        parent: &gtk::ApplicationWindow,
        target: PrintTarget,
        options: PrintOptions,
        callback: impl FnOnce(Result<(), String>) + 'static,
    );
}
