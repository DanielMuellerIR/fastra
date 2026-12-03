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
    while let Some((before, after)) = remaining.split_once("<img ") {
        cancel
            .check()
            .map_err(|_| lang.text("Abgebrochen.", "Cancelled.").to_owned())?;
        let (tag, tail) = after.split_once('>').ok_or_else(unresolved)?;
        let (prefix, rest) = tag
            .split_once("src=\"fastra-preview://image/")
            .ok_or_else(unresolved)?;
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
