use super::*;
use std::sync::Arc;

const MAXIMUM_HTML: usize = 32 * 1024 * 1024;
const STYLESHEET: &str =
    include_str!("../../../../app/Sources/Fastra/Resources/MarkdownVendor/export.css");

pub(super) fn relative_link(value: &str) -> bool {
    let candidate = value.trim();
    if candidate.is_empty()
        || candidate.starts_with("//")
        || candidate.contains('\\')
        || candidate.bytes().any(|b| b.is_ascii_control())
    {
        return false;
    }
    candidate
        .split(['/', '?', '#'])
        .next()
        .is_some_and(|first| !first.contains(':'))
}

struct Export {
    html: Arc<str>,
    protected: Vec<(PathBuf, fastra_io::FileIdentity)>,
}

fn prepare(
    source: &str,
    name: &str,
    path: Option<&Path>,
    lang: Language,
    cancel: &Cancellation,
) -> Result<Export, String> {
    let too_large = || {
        lang.text(
            "HTML-Export begrenzt auf 4 MiB Markdown und 32 MiB fertiges HTML.",
            "HTML export is limited to 4 MiB of Markdown and 32 MiB of generated HTML.",
        )
        .to_owned()
    };
    let unresolved = || {
        lang.text(
            "Ein enthaltenes Bild oder HTML-Element ist in der Vorschau nicht verfügbar.",
            "An image or HTML element is unavailable in the preview.",
        )
        .to_owned()
    };
    let Fragment {
        html,
        images,
        warnings,
        ..
    } = render_fragment(source, path, lang.0, true, cancel).map_err(|error| match error {
        RenderError::Limit => too_large(),
        RenderError::Cancelled => lang.text("Abgebrochen.", "Cancelled.").into(),
        RenderError::RuntimePath(_) => unresolved(),
    })?;
    if warnings > 0 {
        return Err(unresolved());
    }

    let mut output = format!(
        "<!doctype html>\n<html>\n<head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\">\n\
         <title>{}</title><style>{STYLESHEET}</style>\n</head><body>\n",
        escape(name),
    );
    let mut remaining = html.as_str();
    let marker = format!("src=\"{}", super::IMAGES);
    while let Some((before, after)) = remaining.split_once("<img ") {
        cancel
            .check()
            .map_err(|_| lang.text("Abgebrochen.", "Cancelled.").to_owned())?;
        let (tag, tail) = after.split_once('>').ok_or_else(unresolved)?;
        let (prefix, rest) = tag.split_once(marker.as_str()).ok_or_else(unresolved)?;
        let (token, suffix) = rest.split_once('"').ok_or_else(unresolved)?;
        let resource = images.get(token).ok_or_else(unresolved)?;
        let encoded_size = resource.bytes.len().div_ceil(3) * 4;
        if output.len() + before.len() + tag.len() + encoded_size + 30 > MAXIMUM_HTML {
            return Err(too_large());
        }
        let encoded = glib::base64_encode(resource.bytes.as_ref());
        use std::fmt::Write as _;
        write!(
            output,
            "{before}<img {prefix}src=\"data:{};base64,{encoded}\"{suffix}>",
            resource.mime
        )
        .expect("format into String");
        remaining = tail;
    }
    let footer = "\n</body></html>\n";
    if output.len() + remaining.len() + footer.len() > MAXIMUM_HTML {
        return Err(too_large());
    }
    output.push_str(remaining);
    output.push_str(footer);
    Ok(Export {
        html: output.into(),
        protected: images
            .into_values()
            .map(|image| (image.path, image.identity))
            .collect(),
    })
}

#[cfg(windows)]
pub(crate) struct PdfExport {
    pub destination: PathBuf,
    sources: Vec<(PathBuf, Option<fastra_io::FileIdentity>)>,
    lang: Language,
    target: Option<fastra_io::save_target::Target>,
}

#[cfg(windows)]
impl PdfExport {
    pub(crate) fn new(
        destination: PathBuf,
        sources: Vec<(PathBuf, Option<fastra_io::FileIdentity>)>,
        lang: Language,
    ) -> Self {
        Self {
            destination,
            sources,
            lang,
            target: None,
        }
    }

    pub(crate) fn bind(mut self) -> std::io::Result<Self> {
        let cancel = fastra_core::Cancellation::default();
        self.target = Some(
            fastra_io::save_target::Target::capture(&self.destination, &cancel)
                .map_err(|error| self.publish_error(error))?,
        );
        for (path, identity) in &mut self.sources {
            if identity.is_none() {
                *identity = Self::identity(path)?;
            }
        }
        self.check()?;
        Ok(self)
    }

    fn identity(path: &Path) -> std::io::Result<Option<fastra_io::FileIdentity>> {
        use crate::windows_native::files;
        use std::io;

        match files::open(path, false) {
            Ok(file) => Ok(Some(fastra_io::file_identity(&file)?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn target(&self) -> std::io::Result<&fastra_io::save_target::Target> {
        self.target
            .as_ref()
            .ok_or_else(|| std::io::Error::other("PDF target was not bound"))
    }

    pub(crate) fn publish_error(&self, error: fastra_io::Error) -> std::io::Error {
        use std::io;
        match error {
            fastra_io::Error::Stale
                if self
                    .target
                    .as_ref()
                    .is_some_and(|target| target.existing().is_none())
                    && std::fs::symlink_metadata(&self.destination).is_ok() =>
            {
                io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    self.lang.text(
                        "Das gewählte PDF-Ziel ist inzwischen belegt.",
                        "The selected PDF destination is now occupied.",
                    ),
                )
            }
            fastra_io::Error::Stale => io::Error::other(self.lang.text(
                "Das gewählte PDF-Ziel hat sich geändert. Bitte wähle es erneut.",
                "The selected PDF destination changed. Select it again.",
            )),
            fastra_io::Error::Limit => io::Error::other(self.lang.text(
                "Eine vorhandene PDF-Datei kann nur ersetzt werden, wenn beide Dateien höchstens 32 MiB groß sind. Wähle einen neuen Dateinamen.",
                "An existing PDF can only be replaced if both files are at most 32 MiB. Choose a new filename.",
            )),
            fastra_io::Error::Io(error) => error,
            error => io::Error::other(error),
        }
    }

    pub(crate) fn check(&self) -> std::io::Result<()> {
        use crate::windows_native::files;
        use std::{ffi::OsStr, io, os::windows::ffi::OsStrExt};
        use windows_sys::Win32::Globalization::{CompareStringOrdinal, CSTR_EQUAL};

        let resolve_parent = |path: &Path| {
            let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
            let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
            Ok::<_, io::Error>(files::path(&files::open(parent, true)?)?.join(name))
        };
        let equal = |a: &OsStr, b: &OsStr| {
            let a: Vec<_> = a.encode_wide().collect();
            let b: Vec<_> = b.encode_wide().collect();
            unsafe {
                CompareStringOrdinal(a.as_ptr(), a.len() as i32, b.as_ptr(), b.len() as i32, 1)
                    == CSTR_EQUAL
            }
        };

        // Die sichere Öffnung prüft den vollständigen Pfad vor der Auflösung.
        let target_id = Self::identity(&self.destination)?;
        let target = resolve_parent(&self.destination)?;
        for (source, saved_id) in &self.sources {
            let current_id = Self::identity(source)?;
            let same_path = equal(source.as_os_str(), self.destination.as_os_str())
                || match resolve_parent(source) {
                    Ok(path) => equal(path.as_os_str(), target.as_os_str()),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => false,
                    Err(error) => return Err(error),
                };
            if same_path
                || target_id.is_some_and(|id| Some(id) == *saved_id || Some(id) == current_id)
            {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, self.lang.text(
                    "Der PDF-Export darf weder Markdown-Quelle noch verwendete Bilder überschreiben.",
                    "The PDF export must not overwrite the Markdown source or any of its images.",
                )));
            }
        }
        self.target()?
            .verify(&fastra_core::Cancellation::default())
            .map_err(|error| self.publish_error(error))
    }
}

pub(crate) fn present(ui: &Rc<Ui>) {
    let Some(doc) = ui.active().filter(|doc| references::view::supported(doc)) else {
        return;
    };
    let weak = Rc::downgrade(ui);
    let owner = Rc::downgrade(&doc);
    crate::rich_editor::flush_documents_owned(
        &[doc],
        Box::new(move |flushed| {
            let (Some(ui), Some(doc)) = (weak.upgrade(), owner.upgrade()) else {
                return;
            };
            if !flushed
                || !ui
                    .active()
                    .is_some_and(|selected| Rc::ptr_eq(&selected, &doc))
            {
                return;
            }
            let source = buffer_text(&doc.buffer);
            let revision = doc.revision.get();
            let title = Path::new(&doc.name)
                .file_stem()
                .and_then(std::ffi::OsStr::to_str)
                .unwrap_or("Markdown")
                .to_owned();
            let path = doc.disk_path();
            let saved = doc
                .snapshot
                .borrow()
                .as_ref()
                .map(|s| (s.path(), s.file_identity()));
            let weak = Rc::downgrade(&ui);
            let owner = Rc::downgrade(&doc);
            let lang = ui.lang;
            let name = format!("{title}.html");
            let parent = path
                .as_deref()
                .and_then(Path::parent)
                .map(Path::to_path_buf);
            git_view::background(
                move || {
                    prepare(
                        &source,
                        &title,
                        path.as_deref(),
                        lang,
                        &Cancellation::default(),
                    )
                },
                move |result| {
                    let (Some(ui), Some(doc)) = (weak.upgrade(), owner.upgrade()) else {
                        return;
                    };
                    if !ui
                        .active()
                        .is_some_and(|selected| Rc::ptr_eq(&selected, &doc))
                        || doc.revision.get() != revision
                    {
                        return;
                    }
                    match result {
                        Err(message) => ui.status.set_text(&message),
                        Ok(export) => {
                            let (paths, identities) =
                                export.protected.into_iter().chain(saved).unzip();
                            let weak = Rc::downgrade(&ui);
                            diff_view::prompt_document_export(
                                &ui.window,
                                export.html,
                                paths,
                                identities,
                                lang,
                                diff_view::DocumentExport {
                                    title: lang.text(
                                        "Markdown als HTML exportieren",
                                        "Export Markdown as HTML",
                                    ),
                                    file_name: name,
                                    initial_folder: parent,
                                    success: lang.text(
                                        "Markdown als HTML exportiert.",
                                        "Markdown exported as HTML.",
                                    ),
                                    protection_error: Some(lang.text(
                                        "Der HTML-Export darf weder Markdown-Quelle noch verwendete Bilder überschreiben.",
                                        "The HTML export must not overwrite the Markdown source or any of its images.",
                                    )),
                                },
                                move |message| {
                                    if let Some(ui) = weak.upgrade() {
                                        ui.status.set_text(&message);
                                    }
                                },
                            );
                        }
                    }
                },
            );
        }),
    );
}
