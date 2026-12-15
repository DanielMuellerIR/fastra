use super::super::four_d_macro_runtime as engine;
use super::*;
use engine::{CaptureCause, Cause, LaunchCause, ResultFileKind};
pub(super) fn sanitize_gtk_text(text: String) -> String {
    text.replace('\0', "\\0")
}
fn failure(lang: Language, error: &engine::Failure) -> String {
    let text = match error {
        engine::Failure::External(detail) => format!(
            "{}\n{detail}",
            lang.text(
                "Das Makro meldete einen Fehler:",
                "The macro reported an error:",
            )
        ),
        engine::Failure::TimedOut(seconds) => format!(
            "{} {seconds} {}",
            lang.text("Der Makrolauf wurde nach", "The macro run was stopped after"),
            lang.text("Sekunden beendet.", "seconds."),
        ),
        engine::Failure::Signaled { signal, stderr } => {
            let header = format!(
                "{} {signal} {}",
                lang.text("Tool4D wurde durch Signal", "Tool4D was terminated by signal"),
                lang.text(
                    "beendet; kein übernehmbares Ergebnis.",
                    "before completion; no adoptable result.",
                ),
            );
            if stderr.trim().is_empty() {
                header
            } else {
                format!("{header}\n{stderr}")
            }
        }
        engine::Failure::MissingStatus {
            exit_code,
            stderr,
        } => {
            let header = lang.text(
                "Tool4D hat keine Statusdatei geschrieben; das Makro hat kein vollständiges, gültiges Ergebnis bestätigt.",
                "Tool4D did not write a status file; the macro did not confirm a complete, valid result.",
            );
            let exit_text = exit_code
                .map(|code| format!("{} {code}", lang.text("Tool4D-Exitcode", "Tool4D exit code")))
                .unwrap_or_default();
            let has_stderr = !stderr.trim().is_empty();
            match (exit_text.is_empty(), has_stderr) {
                (true, false) => header.into(),
                (false, false) => format!("{header}\n{exit_text}"),
                (true, true) => format!("{header}\n{stderr}"),
                (false, true) => format!("{header}\n{exit_text}\n{stderr}"),
            }
        }
        engine::Failure::UnrecognizedStatus(status) => format!(
            "{}\n{}: {status}",
            lang.text(
                "Das Makro hat kein vollständiges, gültiges Ergebnis bestätigt.",
                "The macro did not confirm a complete, valid result.",
            ),
            lang.text("Unbekannter MacroRun-Status", "Unrecognized MacroRun status")
        ),
        engine::Failure::SandboxExit { exit_code, signal, stderr } => {
            let mut header = lang.text(
                "Der isolierte Makroprozess wurde abgebrochen.",
                "The isolated macro process stopped unexpectedly.",
            ).to_owned();
            if let Some(code) = exit_code {
                header.push_str(&format!(" {} {code}", lang.text("Exitcode", "Exit code")));
            }
            if let Some(sig) = signal {
                header.push_str(&format!(" Signal {sig}"));
            }
            if !stderr.trim().is_empty() {
                header.push('\n');
                header.push_str(stderr);
            }
            header
        }
        engine::Failure::ProcessLaunch { cause, message } => match cause {
            LaunchCause::PrivateChannel => lang
                .text(
                    "Der private Host-Kanal für die Isolation ist ungültig oder nicht nutzbar.",
                    "The private host channel for isolation is invalid or unavailable.",
                )
                .into(),
            LaunchCause::Discovery => lang
                .text(
                    "Die Programmsuche über den privaten Host-Kanal ist fehlgeschlagen.",
                    "Program discovery through the private host channel failed.",
                )
                .into(),
            LaunchCause::Other => {
                let header = lang.text(
                    "Tool4D oder seine Isolation konnten nicht sicher gestartet werden.",
                    "Tool4D or its isolation could not be started safely.",
                );
                if message.trim().is_empty() {
                    header.into()
                } else {
                    format!("{header}\n{message}")
                }
            }
        },
        engine::Failure::RuntimeAccess(detail) => {
            let header = lang.text(
                "Auf die gewählte Tool4D-Runtime oder ihr Resources-Verzeichnis konnte nicht zugegriffen werden.",
                "Could not access the selected Tool4D runtime or its Resources directory.",
            );
            if detail.trim().is_empty() {
                header.into()
            } else {
                format!("{header}\n{detail}")
            }
        }
        engine::Failure::RuntimeBindingChanged(name) => {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                lang.text(
                    "Die geprüfte Tool4D-Runtime-Bindung wurde geändert; der Lauf wurde abgewiesen.",
                    "The verified Tool4D runtime binding changed; the run was rejected.",
                )
                .into()
            } else {
                format!(
                    "{} ({trimmed}); {}",
                    lang.text(
                        "Die geprüfte Tool4D-Runtime-Bindung wurde geändert",
                        "The verified Tool4D runtime binding changed",
                    ),
                    lang.text("der Lauf wurde abgewiesen.", "the run was rejected."),
                )
            }
        }
        engine::Failure::CoreEngine(code) => format!(
            "{} ({} {code}).",
            lang.text(
                "Interner Fehler im 4D-Text-/Tokenscanner",
                "Internal 4D text/token scanner error",
            ),
            lang.text("Code", "code"),
        ),
        engine::Failure::CoreRegex { code, offset } => format!(
            "{} ({} {code}, {} {offset}).",
            lang.text(
                "Fehler im regulären Ausdruck des 4D-Scanners",
                "Regular-expression error in the 4D scanner",
            ),
            lang.text("Code", "code"),
            lang.text("Position", "offset"),
        ),
        engine::Failure::ProcessCapture { cause, message, stderr } => {
            let header = capture_message(lang, cause, message);
            if stderr.trim().is_empty() {
                header
            } else {
                format!("{header}\n{stderr}")
            }
        }
        engine::Failure::Internal(cause) => internal_message(lang, cause).into(),
        engine::Failure::ResultFileLimit { kind, .. } => match kind {
            ResultFileKind::Status => lang.text(
                "Die Statusdatei muss eine reguläre UTF-8-Datei mit höchstens 16 KiB (16.384 Bytes) sein.",
                "The status file must be a regular UTF-8 file of at most 16 KiB (16,384 bytes).",
            ).into(),
            ResultFileKind::Output => lang.text(
                "Die Ergebnisdatei muss eine reguläre UTF-8-Datei mit höchstens 8 MiB (8.388.608 Bytes) sein.",
                "The result file must be a regular UTF-8 file of at most 8 MiB (8,388,608 bytes).",
            ).into(),
        },
        engine::Failure::RuntimeSetup(detail) => format!("{}\n{detail}", lang.text(
            "Tool4D oder seine Isolation konnten nicht sicher gestartet werden.",
            "Tool4D or its isolation could not be started safely.",
        )),
        engine::Failure::System(detail) => format!("{}\n{detail}", lang.text(
            "Der Makrolauf konnte keine Änderung vorbereiten.",
            "The macro run could not prepare a change.",
        )),
    };
    sanitize_gtk_text(text)
}

fn capture_message(lang: Language, cause: &CaptureCause, message: &str) -> String {
    match cause {

        CaptureCause::IncompleteInput => lang.text(
            "Der Makroprozess endete, bevor die Eingabe vollständig übertragen war.",
            "The macro process exited before all input was sent.",
        ).into(),

        CaptureCause::InputStalled => lang.text(
            "Die Eingabeübertragung an den Makroprozess machte keinen Fortschritt.",
            "Input transfer to the macro process made no progress.",
        ).into(),

        CaptureCause::PipesOpen => lang.text(
            "Ein Kindprozess hielt die Ausgabekanäle nach dem Ende des Makroprozesses offen.",
            "A child process kept output pipes open after the macro process exited.",
        ).into(),

        CaptureCause::HostStalled => lang.text(
            "Der private Host-Ausgabekanal ist stecken geblieben.",
            "The private host output transport stalled.",
        ).into(),

        CaptureCause::HostInterrupted => lang.text(
            "Der private Host-Kanal hat seine Transportfrist überschritten oder wurde unterbrochen.",
            "The private host channel exceeded its transport deadline or was interrupted.",
        ).into(),

        CaptureCause::HostHandoff => lang.text(
            "Die Übergabe über den privaten Host-Kanal hat die Frist überschritten.",
            "Descriptor handoff over the private host channel timed out.",
        ).into(),

        CaptureCause::HostTimeout => lang.text(
            "Die Antwort über den privaten Host-Kanal hat die Frist überschritten.",
            "Response over the private host channel timed out.",
        ).into(),

        CaptureCause::HostClosed => lang.text(
            "Der private Host-Kanal wurde vorzeitig geschlossen.",
            "The private host channel closed unexpectedly.",
        ).into(),

        CaptureCause::HostTruncated => lang.text(
            "Die Antwort über den privaten Host-Kanal war unvollständig.",
            "The response over the private host channel was truncated.",
        ).into(),

        CaptureCause::HostLimit => lang.text(
            "Eine Nachricht über den privaten Host-Kanal überschreitet die erlaubte Grenze.",
            "A message over the private host channel exceeded its size limit.",
        ).into(),

        CaptureCause::HostProtocol => lang.text(
            "Ungültige Protokollantwort über den privaten Host-Kanal.",
            "Invalid protocol response over the private host channel.",
        ).into(),
        CaptureCause::Stdin => format!("{}: {message}", lang.text(
            "Fehler beim Senden der Eingabe an den Makroprozess",
            "Failed to send input to the macro process",
        )),
        CaptureCause::Host => format!("{}: {message}", lang.text(
            "Fehler im privaten Host-Kanal", "Private host channel error",
        )),
        CaptureCause::Other => {
            let base = lang.text(
                "Die Ausgabe des Makroprozesses konnte nicht vollständig erfasst werden.",
                "Macro process output could not be captured completely.",
            );
            if message.trim().is_empty() {
                base.to_string()
            } else {
                format!("{base}\n{message}")
            }
        }
    }
}

fn internal_message(lang: Language, cause: &Cause) -> &'static str {
    match cause {
        Cause::Cancelled => lang.text(
            "Der Makrolauf wurde abgebrochen.",
            "The macro run was cancelled.",
        ),
        Cause::ChangedBeforeStart => lang.text(
            "Dokument, Auswahl, Pfad, Fenster oder Projekt wurden vor dem Makrostart geändert.",
            "Document, selection, path, window, or project changed before the macro started.",
        ),
        Cause::UnsupportedVariant => lang.text(
            "Nicht unterstützte MacroRun-Variante.",
            "Unsupported MacroRun variant.",
        ),
        Cause::InvalidMethod => lang.text(
            "Der Methodenname für MacroRun darf kein |, kein Nullzeichen und keinen Zeilenumbruch enthalten.",
            "The MacroRun method name must not contain |, NUL, or a line break.",
        ),
        Cause::ExcludedMethod => lang.text(
            "00_DM_Info und Compiler_*-Methoden sind von Komplettieren-Makros ausgenommen.",
            "00_DM_Info and Compiler_* methods are excluded from completion macros.",
        ),
        Cause::PathEncoding | Cause::PathDelimiter | Cause::ResultEncoding | Cause::ProjectEncoding => lang.text(
            "Name, Pfad oder Ergebnis verletzen das MacroRun-Textformat.",
            "A name, path, or result violates the MacroRun text format.",
        ),
        Cause::UserIdentity | Cause::UserEncoding | Cause::UserAccount => lang.text(
            "Die Benutzeridentität des Betriebssystems konnte für die Makro-Sandbox nicht zuverlässig als UTF-8 übernommen werden.",
            "The operating-system user identity could not be reliably mapped as UTF-8 for the macro sandbox.",
        ),
        Cause::MissingResult => lang.text(
            "Status OK, aber die Ergebnisdatei fehlt oder ist leer.",
            "Status OK, but the result file is missing or empty.",
        ),
        Cause::MissingErrorDetail => lang.text(
            "MacroRun meldete einen Fehler ohne weitere Angaben.",
            "MacroRun reported an error without further details.",
        ),
        Cause::ResultChanged => lang.text(
            "Die Status- oder Ergebnisdatei wurde während des Lesens geändert.",
            "The status or result file changed while being read.",
        ),
        Cause::SourceLimit => lang.text(
            "MacroRun-Quellgrenze: 4 MiB. Es gibt kein Teilergebnis.",
            "MacroRun source limit: 4 MiB. No partial result is available.",
        ),
        Cause::RetokenizeLimit => lang.text(
            "Das Makroergebnis überschreitet die 4-MiB-Quellgrenze des 4D-Tokenscanners; es gibt kein Teilergebnis.",
            "The macro result exceeds the 4 MiB source limit of the 4D token scanner; no partial result is available.",
        ),
        Cause::InvalidRange => lang.text(
            "Der 4D-Tokenscanner lehnte ungültige Zeichen- oder Kombinationsgrenzen ab.",
            "The 4D token scanner rejected invalid character or combining boundaries.",
        ),
        Cause::CoreStale => lang.text(
            "Die Textgrundlage des 4D-Scanners ist veraltet.",
            "The 4D scanner text basis is stale.",
        ),
        Cause::InvalidApproval => lang.text(
            "Die interne Prüfungsfreigabe ist ungültig.",
            "The internal review approval is invalid.",
        ),
        Cause::DiscoveryTimeout => lang.text(
            "Die Suche nach dem isolierten 4D-Worker hat das Zeitlimit von 2 Sekunden überschritten.",
            "Discovery of the isolated 4D worker exceeded its 2-second timeout.",
        ),
        Cause::WorkerInputLimit => lang.text(
            "Makro-Worker-Eingabegrenze: 8 MiB (JSON-Anfrage zu groß); es gibt kein Teilergebnis.",
            "Macro worker input limit: 8 MiB (JSON request too large); no partial result is available.",
        ),
        Cause::ProcessOutputLimit | Cause::WorkerResultLimit | Cause::RequestLimit | Cause::Limit => lang.text(
            "Eine sichere Größen- oder Ausgabegrenze wurde erreicht; es gibt kein Teilergebnis.",
            "A safe size or output limit was reached; no partial result is available.",
        ),
        Cause::CopyDepth => lang.text(
            "Das Engine-Projekt überschreitet die maximale Verzeichnistiefe von 32.",
            "The engine project exceeds the maximum directory depth of 32.",
        ),
        Cause::CopyEntries => lang.text(
            "Das Engine-Projekt überschreitet das Limit von 16.384 Einträgen; kein Teillauf.",
            "The engine project exceeds the 16,384-entry limit; no partial run.",
        ),
        Cause::CopyBudget => lang.text(
            "Das Engine-Projekt überschreitet das Kopierbudget (32 MiB je Datei, 256 MiB insgesamt); kein Teillauf.",
            "The engine project exceeds the copy budget (32 MiB per file, 256 MiB total); no partial run.",
        ),
        Cause::UnsupportedFile => lang.text(
            "Die Engine-Kopie akzeptiert nur reguläre Dateien und echte Verzeichnisse; Symlinks und Spezialdateien werden nicht unterstützt.",
            "The engine copy accepts only regular files and real directories; symlinks and special files are unsupported.",
        ),
        Cause::DirectoryChanged => lang.text(
            "Ein Verzeichnis des Engine-Projekts hat sich während des Kopierens geändert.",
            "An engine project directory changed during copy.",
        ),
        Cause::FileGrew => lang.text(
            "Eine Datei des Engine-Projekts wuchs während des Kopierens; kein Teillauf.",
            "An engine project file grew during copy; no partial run.",
        ),
        Cause::FileChanged => lang.text(
            "Eine Datei des Engine-Projekts hat sich während des Kopierens geändert.",
            "An engine project file changed during copy.",
        ),
        Cause::InvalidProjectPath | Cause::EngineReplaced | Cause::ProjectNotFile => lang.text(
            "Das Engine-Projekt konnte nicht vollständig und sicher kopiert werden.",
            "The engine project could not be copied completely and safely.",
        ),
        Cause::MissingIcu => lang.text(
            "Im Paket fehlt das benachbarte Verzeichnis lib/ mit ICU 78.3.",
            "The packaged application is missing its sibling lib/ directory with ICU 78.3.",
        ),
        Cause::MissingWorker => lang.text(
            "Der gepackte GTK-freie 4D-Worker fehlt.",
            "The packaged GTK-free 4D worker is missing.",
        ),
        Cause::ApplicationLayout => lang.text(
            "Das Installationslayout der Anwendung ist unvollständig.",
            "The application installation layout is incomplete.",
        ),
        Cause::ShellNotExecutable => lang.text(
            "Die System-Shell /bin/sh ist nicht ausführbar.",
            "The system shell /bin/sh is not executable.",
        ),
        Cause::InvalidRequest => lang.text(
            "Ungültige Anfrage an den 4D-Makro-Worker.",
            "Invalid request sent to the 4D macro worker.",
        ),
        Cause::WorkerFailed => lang.text(
            "Der isolierte 4D-Makro-Worker wurde unerwartet beendet.",
            "The isolated 4D macro worker exited unexpectedly.",
        ),
        Cause::InvalidResponse => lang.text(
            "Ungültige Antwort vom 4D-Makro-Worker.",
            "Invalid response from the 4D macro worker.",
        ),
        Cause::ForeignResponse => lang.text(
            "Fremde oder nicht zugehörige Antwort vom 4D-Makro-Worker abgewiesen.",
            "Rejected a foreign or mismatched response from the 4D macro worker.",
        ),
        Cause::NetworkNamespace | Cause::Loopback => lang.text(
            "Der Netzwerk-Namespace des 4D-Makro-Workers ist nicht vollständig isoliert.",
            "The 4D macro worker network namespace is not fully isolated.",
        ),
        Cause::Unavailable => lang.text(
            "Ein erforderliches Programm für die Makro-Sandbox ist nicht verfügbar.",
            "A required program for the macro sandbox is unavailable.",
        ),
        Cause::InvalidPolicy => lang.text(
            "Ungültige Prozess-Richtlinie für die Makro-Sandbox.",
            "Invalid process policy for the macro sandbox.",
        ),
        Cause::RuntimeParent | Cause::RuntimeExecutable => lang.text(
            "Der Pfad zur gewählten Tool4D-Runtime ist unvollständig.",
            "The path to the selected Tool4D runtime is incomplete.",
        ),
        Cause::RuntimeType => lang.text(
            "Ein Eintrag der gewählten Tool4D-Runtime hat einen unerwarteten Dateityp.",
            "An entry in the selected Tool4D runtime has an unexpected file type.",
        ),
        Cause::ProjectCount | Cause::MissingMethod => lang.text(
            "Das gewählte Engine-Projekt braucht eine eindeutige .4DProject-Datei und die Methode MacroRun.",
            "The selected engine project needs one .4DProject file and the MacroRun method.",
        ),
    }
}

pub(super) fn can_prepare(state: &State, m: &Macro) -> bool {
    match core::capability(m) {
        Capability::NativeText => true,
        Capability::Runtime(_) => {
            let c = state.hub.config.borrow();
            c.runtime.is_some() && c.engine.is_some()
        }
        _ => false,
    }
}
pub(super) fn render_settings(s: &State) {
    let c = s.hub.config.borrow();
    let lang = s.lang();
    for (label, path, empty) in [
        (
            &s.runtime_label,
            &c.runtime,
            lang.text("Tool4D nicht gewählt", "Tool4D not selected"),
        ),
        (
            &s.engine_label,
            &c.engine,
            lang.text(
                "MacroRun-Engine-Projekt nicht gewählt",
                "MacroRun engine project not selected",
            ),
        ),
    ] {
        let text = path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| empty.into());
        label.set_text(&text);
        label.set_tooltip_text(Some(&text));
    }
}
pub(super) fn settings_controls(
    root: &gtk::Box,
    lang: Language,
) -> (gtk::Label, gtk::Label, gtk::Button, gtk::Button) {
    let mut labels = Vec::new();
    let mut buttons = Vec::new();
    for title in [
        lang.text("Tool4D wählen …", "Choose Tool4D …"),
        lang.text("Engine-Projekt wählen …", "Choose engine project …"),
    ] {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let button = gtk::Button::with_label(title);
        button.set_width_request(190);
        let label = gtk::Label::new(None);
        label.set_xalign(0.);
        label.set_hexpand(true);
        label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        label.set_max_width_chars(50);
        row.append(&button);
        row.append(&label);
        root.append(&row);
        labels.push(label);
        buttons.push(button);
    }
    (
        labels.remove(0),
        labels.remove(0),
        buttons.remove(0),
        buttons.remove(0),
    )
}
pub(super) fn save_setting(state: &Rc<State>, change: discovery::Change) {
    let hub = state.hub.clone();
    state.invalidate();
    let settings_generation = hub.settings_generation.get() + 1;
    hub.settings_generation.set(settings_generation);
    hub.settings_pending
        .set(hub.settings_pending.get().saturating_add(1));
    // Das Einreihen geschieht hier auf dem UI-Thread; Hintergrundtasks dürfen die Schreibfolge nicht vertauschen.
    let pending = discovery::update_config(change);
    let lang = state.lang();
    state.update_prepare_sensitivity();
    state.status.set_text(lang.text(
        "Makro-Auswahl wird gespeichert …",
        "Saving macro selection …",
    ));
    let weak_hub = Rc::downgrade(&hub);
    git_view::background(
        move || {
            pending.recv().map_err(|_| {
                lang.text(
                    "Der Hintergrunddienst für die Einstellungen ist nicht verfügbar.",
                    "The settings worker is unavailable.",
                )
                .to_owned()
            })?
        },
        move |result| {
            let Some(h) = weak_hub.upgrade() else { return };
            let remaining = h.settings_pending.get().saturating_sub(1);
            h.settings_pending.set(remaining);
            let is_latest = h.settings_generation.get() == settings_generation;
            let all_settled = remaining == 0;
            match result {
                Ok(config) => {
                    // Auch bei schneller Folge zweier Saves bleibt die neueste erfolgreiche Konfiguration erhalten.
                    if settings_generation > h.last_applied_settings_generation.get() {
                        h.last_applied_settings_generation.set(settings_generation);
                        h.settings_loaded.set(true);
                        *h.config.borrow_mut() = config;
                        let has_dialog = h.dialog.borrow().upgrade().is_some();
                        if has_dialog {
                            h.refresh(true, false);
                        } else {
                            // Fenster wurde inzwischen geschlossen: laufenden Refresh abbrechen und Cache invalidieren.
                            h.cancel.borrow().cancel();
                            h.generation.set(h.generation.get() + 1);
                            h.busy.set(false);
                            h.key.borrow_mut().take();
                            h.catalog.borrow_mut().take();
                            h.problem.borrow_mut().take();
                        }
                    }
                    let dialog = h.dialog.borrow().upgrade();
                    if let Some(s) = dialog {
                        render_settings(&s);
                        s.update_prepare_sensitivity();
                        if is_latest && all_settled {
                            s.status.set_text(s.lang().text("Auswahl gespeichert. Erst Vorschau vorbereiten startet Tool4D; Originalprojekt und Dateien bleiben unverändert.", "Selection saved. Only Prepare preview starts Tool4D; original project and files remain unchanged."));
                        }
                    }
                }
                Err(e) => {
                    let dialog = h.dialog.borrow().upgrade();
                    if let Some(s) = dialog {
                        s.update_prepare_sensitivity();
                        if is_latest {
                            s.render();
                            s.status.set_text(&sanitize_gtk_text(format!(
                                "{}: {e}",
                                s.lang().text(
                                    "Die Auswahl wurde nicht gespeichert; die bisherige Wahl bleibt erhalten",
                                    "Selection was not saved; the previous choice is retained",
                                )
                            )));
                        }
                    }
                }
            }
        },
    );
}
pub(super) fn choose_setting(state: &Rc<State>, field: discovery::Field, folder: bool) {
    let choose_generation = state.choose_generation.get() + 1;
    state.choose_generation.set(choose_generation);
    let weak = Rc::downgrade(state);
    let completion = move |result: Result<gio::File, glib::Error>| {
        let Some(s) = weak.upgrade() else { return };
        if s.choose_generation.get() != choose_generation || !s.window.is_visible() {
            return;
        }
        if let Ok(file) = result {
            if let Some(path) = file.path() {
                save_setting(&s, discovery::Change::Set(field, Some(path)));
            }
        }
    };
    if folder {
        gtk::FileDialog::new().select_folder(
            Some(&state.window),
            None::<&gio::Cancellable>,
            completion,
        );
    } else {
        gtk::FileDialog::new().open(Some(&state.window), None::<&gio::Cancellable>, completion);
    }
}
pub(super) fn connect_settings(state: &Rc<State>, tool: gtk::Button, project: gtk::Button) {
    for (button, field, folder) in [
        (tool, discovery::Field::Runtime, false),
        (project, discovery::Field::Engine, true),
    ] {
        let weak = Rc::downgrade(state);
        button.connect_clicked(move |_| {
            if let Some(s) = weak.upgrade() {
                choose_setting(&s, field, folder);
            }
        });
    }
}
impl State {
    pub(super) fn prepare_runtime(
        self: &Rc<Self>,
        owner: Owner,
        text: String,
        variant: &'static str,
    ) {
        let config = self.hub.config.borrow().clone();
        let lang = self.lang();
        let (Some(tool), Some(project)) = (config.runtime, config.engine) else {
            self.status.set_text(lang.text(
                "Tool4D und ein Engine-Projekt mit MacroRun wählen.",
                "Choose Tool4D and an engine project with MacroRun.",
            ));
            return;
        };
        let Some(name) = owner.path.file_name().and_then(|n| n.to_str()) else {
            self.status.set_text(lang.text(
                "Der Methodenname muss UTF-8 sein.",
                "The method name must be UTF-8.",
            ));
            return;
        };
        let method = core::normalized_method_name(name);
        if method == "00_DM_Info" || method.starts_with("Compiler_") {
            self.status.set_text(lang.text("00_DM_Info und Compiler_*-Methoden sind vom Komplettieren ausgenommen und bleiben unverändert.","00_DM_Info and Compiler_* methods are excluded from completion and remain unchanged."));
            return;
        }
        let cancel = Cancellation::default();
        *self.cancel.borrow_mut() = cancel.clone();
        let process_cancel = fastra_process::Cancellation::default();
        *self.process_cancel.borrow_mut() = process_cancel.clone();
        let diff_cancel = fastra_diff::Cancellation::default();
        *self.diff_cancel.borrow_mut() = diff_cancel.clone();
        let generation = self.generation.get();
        self.running.set(true);
        self.prepare.set_sensitive(false);
        self.status.set_text(lang.text("Makrolauf wartet oder läuft isoliert (Tool4D höchstens 60 Sekunden, Worker höchstens 65 Sekunden, zuzüglich Wartezeit). Änderungen erst nach vollständiger Diff-Vorschau übernehmen.","Macro run is queued or running in isolation (Tool4D up to 60 seconds, worker up to 65 seconds, plus queue wait). Apply changes only after the complete diff preview."));
        // Die Queue fordert auf dem GTK-Thread eine frische Lease-Prüfung unmittelbar vor dem Start an.
        let (tx, rx) = std::sync::mpsc::channel::<std::sync::mpsc::Sender<bool>>();
        let watch_owner = owner.clone();
        let weak = Rc::downgrade(self);
        glib::timeout_add_local(Duration::from_millis(20), move || {
            let Some(s) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            if s.generation.get() != generation || !s.running.get() {
                return glib::ControlFlow::Break;
            }
            let valid = s.window.is_visible()
                && s.hub
                    .ui
                    .upgrade()
                    .is_some_and(|ui| current(&ui, &watch_owner));
            while let Ok(reply) = rx.try_recv() {
                let _ = reply.send(valid);
            }
            if !valid {
                s.invalidate();
                s.update_prepare_sensitivity();
                s.status.set_text(lang.text(
                    "Dokument, Auswahl, Fenster oder Projekt geändert. Makrolauf abgebrochen.",
                    "Document, selection, window or project changed. Macro run cancelled.",
                ));
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
        let finish_owner = owner.clone();
        let weak = Rc::downgrade(self);
        git_view::background(
            move || {
                let should_start = || {
                    let (reply, answer) = std::sync::mpsc::channel();
                    if tx.send(reply).is_err() {
                        return false;
                    }
                    loop {
                        if cancel.check().is_err() {
                            return false;
                        }
                        match answer.recv_timeout(Duration::from_millis(20)) {
                            Ok(valid) => return valid,
                            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return false,
                            Err(_) => {}
                        }
                    }
                };
                let outcome = engine::execute_detailed(engine::Query {
                    runtime: &tool,
                    engine: &project,
                    original: &text,
                    variant,
                    method: &method,
                    cancel: &cancel,
                    process_cancel: &process_cancel,
                    should_start: &should_start,
                })
                .map_err(|e| failure(lang, &e))?;
                match outcome {
                    engine::Outcome::Unchanged => Ok(None),
                    engine::Outcome::Changed(result) => {
                        let caret = owner.selection.0.min(result.chars().count() as i32);
                        build_preview(
                            owner,
                            text,
                            result,
                            caret,
                            generation,
                            &cancel,
                            &diff_cancel,
                            lang,
                        )
                        .map(Some)
                    }
                }
            },
            move |result| {
                let Some(s) = weak.upgrade() else { return };
                if s.generation.get() != generation {
                    return;
                }
                s.running.set(false);
                s.update_prepare_sensitivity();
                let is_valid_owner = |expected: &Owner| {
                    s.window.is_visible()
                        && s.hub.ui.upgrade().is_some_and(|ui| current(&ui, expected))
                };
                match result {
                    Ok(Some(preview)) => {
                        if !is_valid_owner(&preview.owner) {
                            s.status.set_text(lang.text(
                                "Vorschau veraltet. Erneut vorbereiten.",
                                "Preview is stale. Prepare again.",
                            ));
                            return;
                        }
                        s.before.buffer().set_text(&preview.before);
                        s.after.buffer().set_text(&preview.after);
                        *s.preview.borrow_mut() = Some(preview);
                        s.apply.set_sensitive(true);
                        s.notebook.set_current_page(Some(1));
                        s.status.set_text(lang.text("Vollständigen Diff prüfen. Erst Übernehmen ändert den gebundenen Editor.","Review the complete diff. Only Apply changes the bound editor."));
                    }
                    Ok(None) => {
                        if !is_valid_owner(&finish_owner) {
                            s.status.set_text(lang.text(
                                "Vorschau veraltet. Erneut vorbereiten.",
                                "Preview is stale. Prepare again.",
                            ));
                            return;
                        }
                        s.status.set_text(lang.text(
                            "Keine Änderungen – die Methode ist bereits vollständig.",
                            "No changes – the method is already complete.",
                        ));
                    }
                    Err(e) => s.status.set_text(&sanitize_gtk_text(e)),
                }
            },
        );
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn build_preview(
    owner: Owner,
    text: String,
    result: String,
    caret: i32,
    generation: u64,
    cancel: &Cancellation,
    diff_cancel: &fastra_diff::Cancellation,
    lang: Language,
) -> Result<Preview, String> {
    text_limits::validate(&text, lang)?;
    text_limits::validate(&result, lang)?;
    if result.len() > core::Limits::default().output_bytes {
        return Err(lang
            .text("Makro-Ergebnisgrenze: 8 MiB", "Macro result limit: 8 MiB")
            .into());
    }
    let comparison = fastra_diff::Comparison::compare(
        fastra_diff::TextSnapshot {
            document_id: "before".into(),
            revision: owner.revision,
            text: text.clone(),
        },
        fastra_diff::TextSnapshot {
            document_id: "after".into(),
            revision: owner.revision,
            text: result.clone(),
        },
        generation,
        Default::default(),
        Default::default(),
        diff_cancel,
    )
    .map_err(|e| crate::diff_view::diff_error(lang, e))?;
    let (mut before, mut after) = (String::new(), String::new());
    for row in comparison.rows() {
        cancel
            .check()
            .map_err(|_| lang.text("Abgebrochen.", "Cancelled.").to_string())?;
        let marker = match row.kind {
            fastra_diff::RowKind::Unchanged => " ",
            fastra_diff::RowKind::Added => "+",
            fastra_diff::RowKind::Removed => "−",
            fastra_diff::RowKind::Changed => "~",
        };
        for (side, line, out) in [
            (true, row.left_line, &mut before),
            (false, row.right_line, &mut after),
        ] {
            if let Some(line) = line {
                out.push_str(&format!(
                    "{line:>5} {marker} {}{}\n",
                    comparison.content(side, line).unwrap_or_default(),
                    if row.terminators_differ {
                        " ↵≠"
                    } else {
                        ""
                    }
                ));
            } else {
                out.push('\n');
            }
        }
        if before.len() + after.len() > 4 * 1024 * 1024 {
            return Err(lang
                .text(
                    "Grenze der vollständigen Diff-Anzeige: 4 MiB; Vorschau wird nicht gekürzt",
                    "Complete diff display limit: 4 MiB; preview not truncated",
                )
                .into());
        }
    }
    Ok(Preview {
        owner,
        original: text,
        result,
        caret,
        before,
        after,
    })
}

#[cfg(test)]
mod validation_tests {
    use super::*;
    fn owner() -> Owner {
        Owner {
            document: 1,
            path: "/fixture/Method.4dm".into(),
            revision: 1,
            generation: 1,
            project: None,
            selection: (0, 0),
            pane: (0, 0, 0, 0),
        }
    }
    #[test]
    fn changed_outputs_and_inputs_are_checked_by_editor_limits_before_diff() {
        let original = "// unchanged original\nFutureCommand:C9999()\n";
        for result in [
            "visible\0hidden".into(),
            "x".repeat(fastra_document::TEXT_SECTION_BYTES + 1),
        ] {
            let checked = build_preview(
                owner(),
                original.into(),
                result,
                0,
                1,
                &Cancellation::default(),
                &fastra_diff::Cancellation::default(),
                Language(false),
            );
            assert!(checked.is_err());
        }
        assert!(build_preview(
            owner(),
            "input\0hidden".into(),
            "valid result\n".into(),
            0,
            1,
            &Cancellation::default(),
            &fastra_diff::Cancellation::default(),
            Language(true)
        )
        .is_err());
        assert!(build_preview(
            owner(),
            "valid input\n".into(),
            format!("{}\n", "é".repeat(fastra_document::TEXT_SECTION_BYTES / 2)),
            0,
            1,
            &Cancellation::default(),
            &fastra_diff::Cancellation::default(),
            Language(false)
        )
        .is_ok());
    }

    #[test]
    fn runtime_failure_sanitizes_nul_preserves_stderr_and_distinguishes_causes() {
        let nul_msg = failure(
            Language(true),
            &engine::Failure::External("Anfang\0Ende".into()),
        );
        assert!(!nul_msg.contains('\0'));
        assert!(nul_msg.contains("Anfang\\0Ende"));

        let detail = "runtime project has limit in its filename";
        assert!(failure(Language(true), &engine::Failure::System(detail.into())).ends_with(detail));

        let multiline_stderr = "  erste Zeile\n    eingerückt  ";
        let sandbox_msg = failure(
            Language(true),
            &engine::Failure::SandboxExit {
                exit_code: Some(128),
                signal: None,
                stderr: multiline_stderr.into(),
            },
        );
        assert!(sandbox_msg.ends_with(multiline_stderr));
        assert!(sandbox_msg.contains("Exitcode 128"));
        let killed = failure(
            Language(false),
            &engine::Failure::SandboxExit {
                exit_code: None,
                signal: Some(9),
                stderr: String::new(),
            },
        );
        assert!(killed.contains("Signal 9"));
        assert!(!killed.contains("started"));

        let capture_msg = failure(
            Language(true),
            &engine::Failure::ProcessCapture {
                cause: CaptureCause::IncompleteInput,
                message: "child exited before complete stdin".into(),
                stderr: multiline_stderr.into(),
            },
        );
        assert!(capture_msg.contains("bevor die Eingabe vollständig übertragen war"));
        assert!(capture_msg.ends_with(multiline_stderr));

        assert!(failure(Language(true), &engine::Failure::TimedOut(60)).contains("60 Sekunden"));
        assert!(failure(Language(false), &engine::Failure::TimedOut(65)).contains("65 seconds"));

        assert!(
            failure(Language(true), &engine::Failure::Internal(Cause::CopyDepth)).contains("32")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::ResultFileLimit {
                    kind: ResultFileKind::Status,
                    bytes: 16384,
                }
            )
            .contains("16 KiB")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::ResultFileLimit {
                    kind: ResultFileKind::Output,
                    bytes: 8388608,
                }
            )
            .contains("8 MiB")
        );
        assert!(failure(
            Language(true),
            &engine::Failure::Internal(Cause::MissingResult)
        )
        .contains("Ergebnisdatei fehlt"));
        let stdin_msg = failure(
            Language(true),
            &engine::Failure::ProcessCapture {
                cause: CaptureCause::Stdin,
                message: "broken pipe".into(),
                stderr: String::new(),
            },
        );
        assert!(stdin_msg.contains("broken pipe"));
        assert!(!stdin_msg.contains("child stdin: child stdin:"));
        assert!(failure(
            Language(true),
            &engine::Failure::ProcessCapture {
                cause: CaptureCause::HostStalled,
                message: "private host output transport stalled".into(),
                stderr: String::new(),
            }
        )
        .contains("Host-Ausgabekanal"));
        assert!(failure(
            Language(true),
            &engine::Failure::Signaled {
                signal: 9,
                stderr: multiline_stderr.into(),
            }
        )
        .ends_with(multiline_stderr));
        assert!(failure(
            Language(true),
            &engine::Failure::Internal(Cause::InvalidRange)
        )
        .contains("Zeichen- oder Kombinationsgrenzen"));
        assert!(failure(
            Language(true),
            &engine::Failure::Internal(Cause::RetokenizeLimit)
        )
        .contains("4-MiB-Quellgrenze"));
        assert!(failure(
            Language(true),
            &engine::Failure::Internal(Cause::DiscoveryTimeout)
        )
        .contains("2 Sekunden"));
        assert!(failure(
            Language(true),
            &engine::Failure::ProcessLaunch {
                cause: LaunchCause::PrivateChannel,
                message: "invalid private host descriptor".into()
            }
        )
        .contains("Host-Kanal"));
        assert!(failure(Language(true), &engine::Failure::CoreEngine(7)).contains("Code 7"));
        assert!(failure(
            Language(true),
            &engine::Failure::RuntimeAccess("No such file or directory".into())
        )
        .contains("Resources-Verzeichnis"));
        assert!(failure(
            Language(true),
            &engine::Failure::RuntimeBindingChanged("tool4d".into())
        )
        .contains("Runtime-Bindung wurde geändert (tool4d)"));
        assert!(failure(
            Language(true),
            &engine::Failure::ProcessCapture {
                cause: CaptureCause::HostInterrupted,
                message: "private host channel: host read stopped".into(),
                stderr: String::new(),
            }
        )
        .contains("Transportfrist"));
        assert!(failure(
            Language(true),
            &engine::Failure::ProcessCapture {
                cause: CaptureCause::HostProtocol,
                message: "private host channel: invalid host discovery response".into(),
                stderr: String::new(),
            }
        )
        .contains("Ungültige Protokollantwort"));
        assert!(failure(
            Language(true),
            &engine::Failure::ProcessCapture {
                cause: CaptureCause::HostTruncated,
                message: "private host channel: truncated host message".into(),
                stderr: String::new(),
            }
        )
        .contains("unvollständig"));
        assert!(failure(
            Language(true),
            &engine::Failure::ProcessCapture {
                cause: CaptureCause::HostClosed,
                message: "private host channel: host channel closed during read".into(),
                stderr: String::new(),
            }
        )
        .contains("vorzeitig geschlossen"));
        assert!(failure(
            Language(true),
            &engine::Failure::Internal(Cause::MissingWorker)
        )
        .contains("4D-Worker fehlt"));
        assert!(failure(
            Language(true),
            &engine::Failure::Internal(Cause::MissingIcu)
        )
        .contains("ICU 78.3"));
        assert!(failure(
            Language(true),
            &engine::Failure::Internal(Cause::InvalidResponse)
        )
        .contains("Ungültige Antwort"));
        assert!(failure(
            Language(true),
            &engine::Failure::Internal(Cause::RuntimeParent)
        )
        .contains("unvollständig"));
        assert!(failure(
            Language(false),
            &engine::Failure::Internal(Cause::RuntimeExecutable)
        )
        .contains("incomplete"));
        assert!(failure(
            Language(true),
            &engine::Failure::Internal(Cause::RuntimeType)
        )
        .contains("unerwarteten Dateityp"));
        assert!(failure(
            Language(false),
            &engine::Failure::Internal(Cause::InvalidRequest)
        )
        .contains("Invalid request"));
    }
}
