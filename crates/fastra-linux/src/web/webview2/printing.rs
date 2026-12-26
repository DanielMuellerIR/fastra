use super::*;
use crate::markdown::export::PdfExport;
use std::io;

type Completion = Box<dyn FnOnce(Result<(), String>)>;
const TIMEOUT: Duration = Duration::from_secs(120);

pub(super) struct Job {
    lang: Language,
    done: RefCell<Option<Completion>>,
    publishing: Cell<bool>,
}

impl Job {
    pub(super) fn finish(&self, result: Result<(), String>) {
        let callback = self.done.borrow_mut().take();
        if let Some(callback) = callback {
            callback(result);
        }
    }

    pub(super) fn interrupt(&self, message: String) {
        if !self.publishing.get() {
            self.finish(Err(message));
        }
    }

    fn active(&self) -> bool {
        self.done.borrow().is_some()
    }

    fn error(&self, hr: Hr) -> String {
        let text = self.lang.text(
            "WebView2-Druckauftrag fehlgeschlagen",
            "WebView2 print job failed",
        );
        format!("{text} (0x{:08X})", hr as u32)
    }

    fn watch(job: &Rc<Self>) {
        let job = job.clone();
        glib::timeout_add_local_once(TIMEOUT, move || {
            job.interrupt(
                job.lang
                    .text(
                        "Der Windows-Druckauftrag antwortet nicht.",
                        "The Windows print job did not respond.",
                    )
                    .into(),
            );
        });
    }
}

pub(super) fn run(
    state: &Rc<State>,
    parent: &gtk::ApplicationWindow,
    target: PrintTarget,
    options: PrintOptions,
    done: Completion,
) {
    let lang = state.lang;
    if state
        .print_job
        .borrow()
        .upgrade()
        .is_some_and(|job| job.active())
    {
        done(Err(lang
            .text(
                "Ein Druckauftrag läuft bereits.",
                "A print job is already running.",
            )
            .into()));
        return;
    }
    let job = Rc::new(Job {
        lang,
        done: RefCell::new(Some(done)),
        publishing: Cell::new(false),
    });
    *state.print_job.borrow_mut() = Rc::downgrade(&job);
    let Some(session) = state
        .session
        .borrow()
        .clone()
        .filter(|_| state.loaded.get())
    else {
        job.finish(Err(job.error(FAIL)));
        return;
    };
    let settings = match make_settings(&session, options) {
        Ok(settings) => settings,
        Err(hr) => {
            job.finish(Err(job.error(hr)));
            return;
        }
    };
    match target {
        PrintTarget::Dialog => {
            let dialog = gtk::AlertDialog::builder()
                .modal(true)
                .message(lang.text(
                    "Auf dem Windows-Standarddrucker drucken?",
                    "Print to the Windows default printer?",
                ))
                .buttons([
                    lang.text("Abbrechen", "Cancel"),
                    lang.text("Drucken", "Print"),
                ])
                .cancel_button(0)
                .default_button(0)
                .build();
            let weak = Rc::downgrade(state);
            let session = Rc::downgrade(&session);
            let uri = state.page.borrow().as_ref().map(|page| page.uri.clone());
            dialog.choose(Some(parent), gtk::gio::Cancellable::NONE, move |result| {
                if !job.active() {
                    return;
                }
                let session = session.upgrade().filter(|_| {
                    weak.upgrade().is_some_and(|state| {
                        state.loaded.get() && uri.as_ref().is_some_and(|uri| state.same_page(uri))
                    })
                });
                if matches!(result, Ok(1)) {
                    if let Some(session) = session {
                        direct(&session, &settings, &job);
                        return;
                    }
                }
                job.finish(Err(lang
                    .text("Drucken abgebrochen.", "Printing cancelled.")
                    .into()));
            });
        }
        PrintTarget::Pdf(destination) => pdf(state, settings, destination, job),
    }
}

fn make_settings(session: &Session, options: PrintOptions) -> Result<Com, Hr> {
    let environment = session.environment.query(&ENVIRONMENT6)?;
    let settings = out(|value| {
        call!(
            environment.raw(),
            ICoreWebView2Environment6,
            create_print_settings,
            value
        )
    })?;
    let raw = settings.raw();
    let page = options.page;
    let inch = gtk::Unit::Inch;
    let paper = page.paper_size();
    let landscape = matches!(
        page.orientation(),
        gtk::PageOrientation::Landscape | gtk::PageOrientation::ReverseLandscape
    );
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_orientation,
        i32::from(landscape)
    )?;
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_page_width,
        paper.width(inch)
    )?;
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_page_height,
        paper.height(inch)
    )?;
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_margin_top,
        page.top_margin(inch)
    )?;
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_margin_bottom,
        page.bottom_margin(inch)
    )?;
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_margin_left,
        page.left_margin(inch)
    )?;
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_margin_right,
        page.right_margin(inch)
    )?;
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_backgrounds,
        i32::from(options.background)
    )?;
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_header_footer,
        i32::from(options.header_footer)
    )?;
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_header_title,
        wide(options.title).as_ptr()
    )?;
    // Die virtuelle Dokumentadresse und Nonce gehören nicht in die Ausgabe.
    call!(
        raw,
        ICoreWebView2PrintSettings,
        put_footer_uri,
        wide("").as_ptr()
    )?;
    Ok(settings)
}

fn direct(session: &Session, settings: &Com, job: &Rc<Job>) {
    let print = (|| {
        let interface = session.web.query(&WEBVIEW16)?;
        let finished = job.clone();
        let handler = callback(PRINT_COMPLETED, move |hr: Hr, status: i32| {
            let job = finished.clone();
            glib::idle_add_local_once(move || {
                let result = if hr < 0 {
                    Err(job.error(hr))
                } else {
                    match status {
                        0 => Ok(()),
                        1 => Err(job
                            .lang
                            .text(
                                "Der Windows-Standarddrucker ist nicht verfügbar.",
                                "The Windows default printer is unavailable.",
                            )
                            .into()),
                        _ => Err(job.error(FAIL)),
                    }
                };
                job.finish(result);
            });
            Ok(())
        });
        call!(
            interface.raw(),
            ICoreWebView2_16,
            print,
            settings.raw(),
            handler.raw()
        )
    })();
    match print {
        Ok(()) => Job::watch(job),
        Err(hr) => job.finish(Err(job.error(hr))),
    }
}

fn pdf(state: &Rc<State>, settings: Com, export: PdfExport, job: Rc<Job>) {
    let weak = Rc::downgrade(state);
    let uri = state.page.borrow().as_ref().map(|page| page.uri.clone());
    glib::MainContext::default().spawn_local(async move {
        let result = background(move || {
            let export = export.bind()?;
            let root = native::local_root()?.join("Temp");
            std::fs::create_dir_all(&root)?;
            let temp = tempfile::Builder::new()
                .prefix("web-print-")
                .tempdir_in(root)?;
            Ok((temp, export))
        })
        .await;
        if !job.active() {
            return;
        }
        let (temp, export) = match result {
            Ok(files) => files,
            Err(error) => {
                job.finish(Err(pdf_error(job.lang, error)));
                return;
            }
        };
        let session = weak.upgrade().and_then(|state| {
            if state.loaded.get() && uri.as_ref().is_some_and(|uri| state.same_page(uri)) {
                state.session.borrow().clone()
            } else {
                None
            }
        });
        let Some(session) = session else {
            job.finish(Err(job.error(FAIL)));
            return;
        };
        let path = temp.path().join("document.pdf");
        let usage = Rc::new(RefCell::new(Some((temp, path.clone(), export))));
        let print = (|| {
            let interface = session.web.query(&WEBVIEW7)?;
            let finished = job.clone();
            let handler = callback(PRINT_PDF_COMPLETED, move |hr: Hr, success: i32| {
                let job = finished.clone();
                let files = usage.borrow_mut().take();
                glib::MainContext::default().spawn_local(async move {
                    if !job.active() {
                        return;
                    }
                    if hr < 0 || success == 0 {
                        job.finish(Err(job.error(if hr < 0 { hr } else { FAIL })));
                        return;
                    }
                    if let Some((temp, path, export)) = files {
                        job.publishing.set(true);
                        let result = background(move || {
                            let _temp = temp;
                            save_pdf(&path, &export)
                        })
                        .await;
                        job.finish(result.map_err(|error| pdf_error(job.lang, error)));
                    }
                });
                Ok(())
            });
            call!(
                interface.raw(),
                ICoreWebView2_7,
                print_to_pdf,
                wide(path).as_ptr(),
                settings.raw(),
                handler.raw()
            )
        })();
        match print {
            Ok(()) => Job::watch(&job),
            Err(hr) => job.finish(Err(job.error(hr))),
        }
    });
}

fn save_pdf(path: &std::path::Path, export: &PdfExport) -> io::Result<()> {
    use fastra_core::Cancellation;
    use fastra_io::save_target::Target;
    use std::io::Read;

    export.check()?;
    let target = export.target()?;
    let mut source = std::fs::File::open(path)?;
    if target.existing().is_some() {
        let limit = Target::MAX_BYTES;
        if source.metadata()?.len() > limit as u64 {
            return Err(export.publish_error(fastra_io::Error::Limit));
        }
        let mut bytes = Vec::new();
        (&mut source).take(limit as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > limit {
            return Err(export.publish_error(fastra_io::Error::Limit));
        }
        return target
            .clone()
            .publish_checked(&bytes, &Cancellation::default())
            .map(drop)
            .map_err(|failure| export.publish_error(failure.error));
    }
    let parent = export
        .destination
        .parent()
        .ok_or_else(|| io::Error::other("PDF path"))?;
    let mut output = tempfile::NamedTempFile::new_in(parent)?;
    io::copy(&mut source, &mut output)?;
    output.as_file().sync_all()?;
    export.check()?;
    output
        .persist_noclobber(&export.destination)
        .map(drop)
        .map_err(|error| error.error)
}

fn pdf_error(lang: Language, error: io::Error) -> String {
    if let Some(error @ fastra_io::Error::RecoveryRequired(_)) = error
        .get_ref()
        .and_then(|error| error.downcast_ref::<fastra_io::Error>())
    {
        return crate::io_error_text(lang, error);
    }
    let text = lang.text("PDF konnte nicht gesichert werden", "Could not save PDF");
    format!("{text} ({error})")
}

async fn background<T: Send + 'static>(
    task: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    use std::sync::mpsc::TryRecvError;
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(task());
    });
    loop {
        match receive.try_recv() {
            Ok(result) => return result,
            Err(TryRecvError::Disconnected) => return Err(io::Error::other("PDF")),
            Err(TryRecvError::Empty) => glib::timeout_future(Duration::from_millis(20)).await,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    #[test]
    fn large_pdf_requires_a_vacant_target() {
        let directory = tempfile::tempdir_in(".").unwrap();
        let root = fs::canonicalize(directory.path()).unwrap();
        let incoming = root.join("incoming.pdf");
        let destination = root.join("target.pdf");
        let length = fastra_io::save_target::Target::MAX_BYTES as u64 + 1;
        fs::File::create(&incoming).unwrap().set_len(length).unwrap();
        fs::write(&destination, b"existing").unwrap();
        let bind = || PdfExport::new(destination.clone(), vec![], Language(false)).bind();

        let error = save_pdf(&incoming, &bind().unwrap()).unwrap_err();
        assert!(error.to_string().contains("32 MiB"));
        assert_eq!(fs::read(&destination).unwrap(), b"existing");

        fs::remove_file(&destination).unwrap();
        save_pdf(&incoming, &bind().unwrap()).unwrap();
        assert_eq!(fs::metadata(&destination).unwrap().len(), length);

        let error = bind().err().expect("large existing PDF must be rejected");
        assert!(error.to_string().contains("32 MiB"));
        assert_eq!(fs::metadata(&destination).unwrap().len(), length);
    }

    #[test]
    fn pdf_publish_preserves_a_competing_file_at_a_vacant_target() {
        let directory = tempfile::tempdir_in(".").unwrap();
        let root = fs::canonicalize(directory.path()).unwrap();
        let incoming = root.join("incoming.pdf");
        let destination = root.join("target.pdf");
        fs::write(&incoming, b"%PDF-1.7").unwrap();
        let export = PdfExport::new(destination.clone(), vec![], Language(false))
            .bind()
            .unwrap();
        fs::write(&destination, b"competing").unwrap();
        assert_eq!(
            save_pdf(&incoming, &export).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(destination).unwrap(), b"competing");
    }

    #[test]
    fn pdf_publish_rejects_an_existing_target_swap_or_deletion() {
        let directory = tempfile::tempdir_in(".").unwrap();
        let root = fs::canonicalize(directory.path()).unwrap();
        let incoming = root.join("incoming.pdf");
        let destination = root.join("target.pdf");
        fs::write(&incoming, b"%PDF-1.7").unwrap();
        fs::write(&destination, b"old").unwrap();
        let export = PdfExport::new(destination.clone(), vec![], Language(false))
            .bind()
            .unwrap();
        fs::rename(&destination, root.join("original.pdf")).unwrap();
        assert!(save_pdf(&incoming, &export).is_err());
        assert!(!destination.exists());
        fs::write(&destination, b"old").unwrap();
        assert!(save_pdf(&incoming, &export).is_err());
        assert_eq!(fs::read(destination).unwrap(), b"old");
    }

    #[test]
    fn pdf_publish_rejects_source_and_image_aliases_added_after_validation() {
        let directory = tempfile::tempdir_in(".").unwrap();
        let root = fs::canonicalize(directory.path()).unwrap();
        let document = root.join("source.md");
        let image = root.join("pixel.png");
        let incoming = root.join("incoming.pdf");
        let destination = root.join("target.pdf");
        fs::write(&document, b"# Source").unwrap();
        fs::write(
            &image,
            include_bytes!("../../../tests/fixtures/pixel-1.png"),
        )
        .unwrap();
        fs::write(&incoming, b"%PDF-1.7").unwrap();
        let export = |path: &Path| {
            PdfExport::new(
                path.into(),
                vec![(document.clone(), None), (image.clone(), None)],
                Language(false),
            )
        };
        assert!(export(&document).bind().is_err());
        let approved = export(&destination).bind().unwrap();
        let moved = root.join("renamed.png");
        fs::rename(&image, &moved).unwrap();
        fs::hard_link(&moved, &destination).unwrap();
        assert!(save_pdf(&incoming, &approved).is_err());
        assert_eq!(fs::read(&destination).unwrap(), fs::read(&moved).unwrap());
        fs::remove_file(&destination).unwrap();
        save_pdf(&incoming, &approved).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"%PDF-1.7");
    }
}
