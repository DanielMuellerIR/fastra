use super::super::four_d_macro_runtime as engine;
use super::*;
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
            signal,
            stderr,
        } => {
            let header = lang.text(
                "Tool4D hat keine Statusdatei geschrieben; das Makro hat kein vollständiges, gültiges Ergebnis bestätigt.",
                "Tool4D did not write a status file; the macro did not confirm a complete, valid result.",
            );
            let exit_text = match (exit_code, signal) {
                (Some(code), Some(sig)) => format!(
                    "{} {code}, {} {sig}",
                    lang.text("Tool4D-Exitcode", "Tool4D exit code"),
                    lang.text("Signal", "signal")
                ),
                (Some(code), None) => {
                    format!("{} {code}", lang.text("Tool4D-Exitcode", "Tool4D exit code"))
                }
                (None, Some(sig)) => {
                    format!("{} {sig}", lang.text("Tool4D-Signal", "Tool4D signal"))
                }
                (None, None) => String::new(),
            };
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
        engine::Failure::SandboxStderr(stderr) => {
            let header = lang.text(
                "Tool4D oder seine Isolation konnten nicht sicher gestartet werden.",
                "Tool4D or its isolation could not be started safely.",
            );
            if stderr.trim().is_empty() {
                header.into()
            } else {
                format!("{header}\n{stderr}")
            }
        }
        engine::Failure::ProcessLaunch(message) => match message.as_str() {
            "invalid private host descriptor"
            | "private host descriptor is not a stream socket"
            | "private host descriptor is not a Unix socket"
            | "cannot protect private host descriptor"
            | "cannot bound private host sender" => lang
                .text(
                    "Der private Host-Kanal für die Isolation ist ungültig oder nicht nutzbar.",
                    "The private host channel for isolation is invalid or unavailable.",
                )
                .into(),
            "private host discovery failed" => lang
                .text(
                    "Die Programmsuche über den privaten Host-Kanal ist fehlgeschlagen.",
                    "Program discovery through the private host channel failed.",
                )
                .into(),
            _ => {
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
        engine::Failure::ProcessCapture { message, stderr } => {
            let header = match message.as_str() {
                "child exited before complete stdin" => lang
                    .text(
                        "Der Makroprozess endete, bevor die Eingabe vollständig übertragen war.",
                        "The macro process exited before all input was sent.",
                    )
                    .to_string(),
                "child stdin made no progress" => lang
                    .text(
                        "Die Eingabeübertragung an den Makroprozess machte keinen Fortschritt.",
                        "Input transfer to the macro process made no progress.",
                    )
                    .to_string(),
                "child kept output pipes open after Git exited" => lang
                    .text(
                        "Ein Kindprozess hielt die Ausgabekanäle nach dem Ende des Makroprozesses offen.",
                        "A child process kept output pipes open after the macro process exited.",
                    )
                    .to_string(),
                "private host output transport stalled" => lang
                    .text(
                        "Der private Host-Ausgabekanal ist stecken geblieben.",
                        "The private host output transport stalled.",
                    )
                    .to_string(),
                _ => {
                    if let Some(detail) = message.strip_prefix("child stdin: ") {
                        format!(
                            "{}: {detail}",
                            lang.text(
                                "Fehler beim Senden der Eingabe an den Makroprozess",
                                "Failed to send input to the macro process",
                            )
                        )
                    } else if let Some(detail) = message.strip_prefix("private host channel: ") {
                        match detail {
                            "host read stopped" | "host write stopped" => lang
                                .text(
                                    "Der private Host-Kanal hat seine Transportfrist überschritten oder wurde unterbrochen.",
                                    "The private host channel exceeded its transport deadline or was interrupted.",
                                )
                                .to_string(),
                            "host descriptor handoff timed out" => lang
                                .text(
                                    "Die Übergabe über den privaten Host-Kanal hat die Frist überschritten.",
                                    "Descriptor handoff over the private host channel timed out.",
                                )
                                .to_string(),
                            "host client response timed out" => lang
                                .text(
                                    "Die Antwort über den privaten Host-Kanal hat die Frist überschritten.",
                                    "Response over the private host channel timed out.",
                                )
                                .to_string(),
                            "host channel closed during write"
                            | "host channel closed during read" => lang
                                .text(
                                    "Der private Host-Kanal wurde vorzeitig geschlossen.",
                                    "The private host channel closed unexpectedly.",
                                )
                                .to_string(),
                            "truncated host message" => lang
                                .text(
                                    "Die Antwort über den privaten Host-Kanal war unvollständig.",
                                    "The response over the private host channel was truncated.",
                                )
                                .to_string(),
                            "host frame exceeds limit"
                            | "host response exceeds limit"
                            | "host policy exceeds limit" => lang
                                .text(
                                    "Eine Nachricht über den privaten Host-Kanal überschreitet die erlaubte Grenze.",
                                    "A message over the private host channel exceeded its size limit.",
                                )
                                .to_string(),
                            "invalid host discovery response"
                            | "invalid host response"
                            | "invalid host error"
                            | "invalid host result"
                            | "invalid host field length"
                            | "trailing host fields"
                            | "host protocol version"
                            | "invalid request frame"
                            | "invalid private descriptor message"
                            | "length overflow"
                            | "NUL in host argument"
                            | "host cwd must be absolute"
                            | "host argument count"
                            | "host environment count"
                            | "invalid host environment delta"
                            | "missing private runtime command" => lang
                                .text(
                                    "Ungültige Protokollantwort über den privaten Host-Kanal.",
                                    "Invalid protocol response over the private host channel.",
                                )
                                .to_string(),
                            _ => format!(
                                "{}: {detail}",
                                lang.text(
                                    "Fehler im privaten Host-Kanal",
                                    "Private host channel error",
                                )
                            ),
                        }
                    } else {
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
            };
            if stderr.trim().is_empty() {
                header
            } else {
                format!("{header}\n{stderr}")
            }
        }
        engine::Failure::Internal(detail) => match detail.as_str() {
            "MacroRun timed out after 60 seconds and was stopped" => lang
                .text(
                    "Der Makrolauf wurde nach 60 Sekunden beendet.",
                    "The macro run was stopped after 60 seconds.",
                )
                .into(),
            "MacroRun was cancelled" | "Cancelled" => lang
                .text(
                    "Der Makrolauf wurde abgebrochen.",
                    "The macro run was cancelled.",
                )
                .into(),
            "Document, selection, path, window or project changed before MacroRun start" => lang
                .text(
                    "Dokument, Auswahl, Pfad, Fenster oder Projekt wurden vor dem Makrostart geändert.",
                    "Document, selection, path, window, or project changed before the macro started.",
                )
                .into(),
            "Unsupported MacroRun variant" => lang
                .text(
                    "Nicht unterstützte MacroRun-Variante.",
                    "Unsupported MacroRun variant.",
                )
                .into(),
            "MacroRun method name must not contain |, NUL or a line break" => lang
                .text(
                    "Der Methodenname für MacroRun darf kein |, kein Nullzeichen und keinen Zeilenumbruch enthalten.",
                    "The MacroRun method name must not contain |, NUL, or a line break.",
                )
                .into(),
            "00_DM_Info and Compiler_* methods are excluded from completion macros" => lang
                .text(
                    "00_DM_Info und Compiler_*-Methoden sind von Komplettieren-Makros ausgenommen.",
                    "00_DM_Info and Compiler_* methods are excluded from completion macros.",
                )
                .into(),
            "MacroRun paths must be UTF-8"
            | "MacroRun input/output paths must not contain | or NUL"
            | "MacroRun result is not valid UTF-8"
            | "UTF-8 engine project path required"
            | "Absolute source path required" => lang
                .text(
                    "Name, Pfad oder Ergebnis verletzen das MacroRun-Textformat.",
                    "A name, path, or result violates the MacroRun text format.",
                )
                .into(),
            "Reliable operating-system user identity unavailable"
            | "Operating-system username is not UTF-8"
            | "Operating-system username cannot be represented in the private account file" => lang
                .text(
                    "Die Benutzeridentität des Betriebssystems konnte für die Makro-Sandbox nicht zuverlässig als UTF-8 übernommen werden.",
                    "The operating-system user identity could not be reliably mapped as UTF-8 for the macro sandbox.",
                )
                .into(),
            "Tool4D did not write a status file. The selected engine project requires MacroRun." => lang
                .text(
                    "Tool4D hat keine Statusdatei geschrieben. Das gewählte Engine-Projekt benötigt MacroRun.",
                    "Tool4D did not write a status file. The selected engine project requires MacroRun.",
                )
                .into(),
            "Status OK, but result file is missing or empty" => lang
                .text(
                    "Status OK, aber die Ergebnisdatei fehlt oder ist leer.",
                    "Status OK, but the result file is missing or empty.",
                )
                .into(),
            "MacroRun reported an error without details" => lang
                .text(
                    "MacroRun meldete einen Fehler ohne weitere Angaben.",
                    "MacroRun reported an error without further details.",
                )
                .into(),
            "Result changed during bounded read" => lang
                .text(
                    "Die Status- oder Ergebnisdatei wurde während des Lesens geändert.",
                    "The status or result file changed while being read.",
                )
                .into(),
            "MacroRun source limit: 4 MiB" => lang
                .text(
                    "MacroRun-Quellgrenze: 4 MiB. Es gibt kein Teilergebnis.",
                    "MacroRun source limit: 4 MiB. No partial result is available.",
                )
                .into(),
            "MacroRun retokenize source limit: 4 MiB" => lang
                .text(
                    "Das Makroergebnis überschreitet die 4-MiB-Quellgrenze des 4D-Tokenscanners; es gibt kein Teilergebnis.",
                    "The macro result exceeds the 4 MiB source limit of the 4D token scanner; no partial result is available.",
                )
                .into(),
            "InvalidRange" => lang
                .text(
                    "Der 4D-Tokenscanner lehnte ungültige Zeichen- oder Kombinationsgrenzen ab.",
                    "The 4D token scanner rejected invalid character or combining boundaries.",
                )
                .into(),
            "CoreStale" => lang
                .text(
                    "Die Textgrundlage des 4D-Scanners ist veraltet.",
                    "The 4D scanner text basis is stale.",
                )
                .into(),
            "CoreInvalidApproval" => lang
                .text(
                    "Die interne Prüfungsfreigabe ist ungültig.",
                    "The internal review approval is invalid.",
                )
                .into(),
            "Worker discovery timed out" => lang
                .text(
                    "Die Suche nach dem isolierten 4D-Worker hat das Zeitlimit von 2 Sekunden überschritten.",
                    "Discovery of the isolated 4D worker exceeded its 2-second timeout.",
                )
                .into(),
            "Macro worker input limit: 8 MiB" | "Macro worker input limit" => lang
                .text(
                    "Makro-Worker-Eingabegrenze: 8 MiB (JSON-Anfrage zu groß); es gibt kein Teilergebnis.",
                    "Macro worker input limit: 8 MiB (JSON request too large); no partial result is available.",
                )
                .into(),
            "MacroRun exceeded its process output limit and was stopped"
            | "Macro worker result limit"
            | "Macro request limits"
            | "Limit" => lang
                .text(
                    "Eine sichere Größen- oder Ausgabegrenze wurde erreicht; es gibt kein Teilergebnis.",
                    "A safe size or output limit was reached; no partial result is available.",
                )
                .into(),
            "Engine copy depth limit: 32" => lang
                .text(
                    "Das Engine-Projekt überschreitet die maximale Verzeichnistiefe von 32.",
                    "The engine project exceeds the maximum directory depth of 32.",
                )
                .into(),
            "Engine copy entry limit: 16384; no partial run" => lang
                .text(
                    "Das Engine-Projekt überschreitet das Limit von 16.384 Einträgen; kein Teillauf.",
                    "The engine project exceeds the 16,384-entry limit; no partial run.",
                )
                .into(),
            "Engine copy budget: 32 MiB per file, 256 MiB total; no partial run" => lang
                .text(
                    "Das Engine-Projekt überschreitet das Kopierbudget (32 MiB je Datei, 256 MiB insgesamt); kein Teillauf.",
                    "The engine project exceeds the copy budget (32 MiB per file, 256 MiB total); no partial run.",
                )
                .into(),
            "Engine copy accepts only regular files and real directories; symlinks and special files are unsupported" => lang
                .text(
                    "Die Engine-Kopie akzeptiert nur reguläre Dateien und echte Verzeichnisse; Symlinks und Spezialdateien werden nicht unterstützt.",
                    "The engine copy accepts only regular files and real directories; symlinks and special files are unsupported.",
                )
                .into(),
            "Engine directory replaced during copy" => lang
                .text(
                    "Ein Verzeichnis des Engine-Projekts wurde während des Kopierens ausgetauscht.",
                    "An engine project directory was replaced during copy.",
                )
                .into(),
            "Engine directory changed during copy" => lang
                .text(
                    "Ein Verzeichnis des Engine-Projekts hat sich während des Kopierens geändert.",
                    "An engine project directory changed during copy.",
                )
                .into(),
            "Engine file grew during copy; no partial run" => lang
                .text(
                    "Eine Datei des Engine-Projekts wuchs während des Kopierens; kein Teillauf.",
                    "An engine project file grew during copy; no partial run.",
                )
                .into(),
            "Engine file changed during copy" => lang
                .text(
                    "Eine Datei des Engine-Projekts hat sich während des Kopierens geändert.",
                    "An engine project file changed during copy.",
                )
                .into(),
            "Invalid engine project path"
            | "Mounted engine identity changed"
            | "Regular engine project file required" => lang
                .text(
                    "Das Engine-Projekt konnte nicht vollständig und sicher kopiert werden.",
                    "The engine project could not be copied completely and safely.",
                )
                .into(),
            "Packaged application sibling lib/ with ICU 78.3 required" => lang
                .text(
                    "Im Paket fehlt das benachbarte Verzeichnis lib/ mit ICU 78.3.",
                    "The packaged application is missing its sibling lib/ directory with ICU 78.3.",
                )
                .into(),
            "Packaged GTK-free 4D worker missing" => lang
                .text(
                    "Der gepackte GTK-freie 4D-Worker fehlt.",
                    "The packaged GTK-free 4D worker is missing.",
                )
                .into(),
            "Application layout" => lang
                .text(
                    "Das Installationslayout der Anwendung ist unvollständig.",
                    "The application installation layout is incomplete.",
                )
                .into(),
            "System shell is not executable" => lang
                .text(
                    "Die System-Shell /bin/sh ist nicht ausführbar.",
                    "The system shell /bin/sh is not executable.",
                )
                .into(),
            "Invalid macro worker request" => lang
                .text(
                    "Ungültige Anfrage an den 4D-Makro-Worker.",
                    "Invalid request sent to the 4D macro worker.",
                )
                .into(),
            "Macro worker failed" => lang
                .text(
                    "Der isolierte 4D-Makro-Worker wurde unerwartet beendet.",
                    "The isolated 4D macro worker exited unexpectedly.",
                )
                .into(),
            "Invalid MacroRun worker response" => lang
                .text(
                    "Ungültige Antwort vom 4D-Makro-Worker.",
                    "Invalid response from the 4D macro worker.",
                )
                .into(),
            "Foreign MacroRun worker response" => lang
                .text(
                    "Fremde oder nicht zugehörige Antwort vom 4D-Makro-Worker abgewiesen.",
                    "Rejected a foreign or mismatched response from the 4D macro worker.",
                )
                .into(),
            "Macro worker network namespace is not isolated"
            | "Only isolated loopback is allowed" => lang
                .text(
                    "Der Netzwerk-Namespace des 4D-Makro-Workers ist nicht vollständig isoliert.",
                    "The 4D macro worker network namespace is not fully isolated.",
                )
                .into(),
            "Macro sandbox process unavailable" => lang
                .text(
                    "Ein erforderliches Programm für die Makro-Sandbox ist nicht verfügbar.",
                    "A required program for the macro sandbox is unavailable.",
                )
                .into(),
            "Macro sandbox invalid process policy" => lang
                .text(
                    "Ungültige Prozess-Richtlinie für die Makro-Sandbox.",
                    "Invalid process policy for the macro sandbox.",
                )
                .into(),
            "Layout: Runtime parent missing"
            | "Layout: Runtime executable name"
            | "Runtime parent missing"
            | "Runtime executable name" => lang
                .text(
                    "Der Pfad zur gewählten Tool4D-Runtime ist unvollständig.",
                    "The path to the selected Tool4D runtime is incomplete.",
                )
                .into(),
            "Layout: Runtime binding has wrong file type"
            | "Runtime binding has wrong file type" => lang
                .text(
                    "Ein Eintrag der gewählten Tool4D-Runtime hat einen unerwarteten Dateityp.",
                    "An entry in the selected Tool4D runtime has an unexpected file type.",
                )
                .into(),
            _ if detail.contains("MacroRun.4dm") || detail.contains(".4DProject file") => lang
                .text(
                    "Das gewählte Engine-Projekt braucht eine eindeutige .4DProject-Datei und die Methode MacroRun.",
                    "The selected engine project needs one .4DProject file and the MacroRun method.",
                )
                .into(),
            _ if detail.starts_with("Regular UTF-8 result up to ") => {
                if let Some(bytes) = detail
                    .strip_prefix("Regular UTF-8 result up to ")
                    .and_then(|s| s.strip_suffix(" bytes required"))
                {
                    match bytes {
                        "16384" => lang
                            .text(
                                "Die Statusdatei muss eine reguläre UTF-8-Datei mit höchstens 16 KiB (16.384 Bytes) sein.",
                                "The status file must be a regular UTF-8 file of at most 16 KiB (16,384 bytes).",
                            )
                            .into(),
                        "8388608" => lang
                            .text(
                                "Die Ergebnisdatei muss eine reguläre UTF-8-Datei mit höchstens 8 MiB (8.388.608 Bytes) sein.",
                                "The result file must be a regular UTF-8 file of at most 8 MiB (8,388,608 bytes).",
                            )
                            .into(),
                        _ => format!(
                            "{} {bytes} {}",
                            lang.text(
                                "Eine reguläre UTF-8-Datei mit höchstens",
                                "A regular UTF-8 file of at most",
                            ),
                            lang.text("Bytes ist erforderlich.", "bytes is required."),
                        ),
                    }
                } else {
                    lang.text(
                        "Das Makro hat kein vollständiges, gültiges Ergebnis bestätigt.",
                        "The macro did not confirm a complete, valid result.",
                    )
                    .into()
                }
            }
            _ if detail.starts_with("Layout:")
                || detail.starts_with("Isolation:")
                || detail.starts_with("Unavailable:")
                || detail.contains("binding changed")
                || detail.contains("Runtime")
                || detail.contains("runtime")
                || detail.contains("sandbox") =>
            {
                lang.text(
                    "Tool4D oder seine Isolation konnten nicht sicher gestartet werden.",
                    "Tool4D or its isolation could not be started safely.",
                )
                .into()
            }
            _ if detail.contains("limit") => lang
                .text(
                    "Eine sichere Größen- oder Ausgabegrenze wurde erreicht; es gibt kein Teilergebnis.",
                    "A safe size or output limit was reached; no partial result is available.",
                )
                .into(),
            _ => format!(
                "{}\n{detail}",
                lang.text(
                    "Der Makrolauf konnte keine Änderung vorbereiten.",
                    "The macro run could not prepare a change.",
                )
            ),
        },
    };
    sanitize_gtk_text(text)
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
fn settings_owner(state: &State) -> Option<Owner> {
    state
        .hub
        .ui
        .upgrade()
        .and_then(|ui| source(&ui).map(|(_, owner, _)| owner))
}
fn owns_settings(state: &State, generation: u64, owner: &Owner) -> bool {
    state.generation.get() == generation
        && state.window.is_visible()
        && state.hub.ui.upgrade().is_some_and(|ui| current(&ui, owner))
}
pub(super) fn save_setting(state: &Rc<State>, change: discovery::Change) {
    let Some(owner) = settings_owner(state) else {
        return;
    };
    state.invalidate();
    let generation = state.generation.get();
    // Das Einreihen geschieht hier auf dem UI-Thread; Hintergrundtasks dürfen die Schreibfolge nicht vertauschen.
    let pending = discovery::update_config(change);
    state.prepare.set_sensitive(false);
    state.status.set_text(state.lang().text(
        "Makro-Auswahl wird gespeichert …",
        "Saving macro selection …",
    ));
    let weak = Rc::downgrade(state);
    git_view::background(
        move || {
            pending
                .recv()
                .map_err(|_| "Settings worker unavailable".to_owned())?
        },
        move |result| {
            let Some(s) = weak.upgrade() else { return };
            if !owns_settings(&s, generation, &owner) {
                return;
            }
            match result {
                Ok(config) => {
                    *s.hub.config.borrow_mut() = config;
                    s.hub.refresh(true, true);
                    s.status.set_text(s.lang().text("Auswahl gespeichert. Erst Vorschau vorbereiten startet Tool4D; Originalprojekt und Dateien bleiben unverändert.", "Selection saved. Only Prepare preview starts Tool4D; original project and files remain unchanged."));
                }
                Err(e) => {
                    s.render();
                    s.status.set_text(&format!("{}: {e}", s.lang().text("Die Auswahl wurde nicht gespeichert; die bisherige Wahl bleibt erhalten", "Selection was not saved; the previous choice is retained")));
                }
            }
        },
    );
}
pub(super) fn choose_setting(state: &Rc<State>, field: discovery::Field, folder: bool) {
    let Some(owner) = settings_owner(state) else {
        return;
    };
    let generation = state.generation.get();
    let weak = Rc::downgrade(state);
    let completion = move |result: Result<gio::File, glib::Error>| {
        let Some(s) = weak.upgrade() else { return };
        if !owns_settings(&s, generation, &owner) {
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
                s.prepare.set_sensitive(true);
                s.status.set_text(lang.text(
                    "Dokument, Auswahl, Fenster oder Projekt geändert. Makrolauf abgebrochen.",
                    "Document, selection, window or project changed. Macro run cancelled.",
                ));
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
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
                s.prepare.set_sensitive(true);
                match result {
                    Ok(Some(preview)) => {
                        if !s.window.is_visible()
                            || !s
                                .hub
                                .ui
                                .upgrade()
                                .is_some_and(|ui| current(&ui, &preview.owner))
                        {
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
                    Ok(None) => s.status.set_text(lang.text(
                        "Keine Änderungen – die Methode ist bereits vollständig.",
                        "No changes – the method is already complete.",
                    )),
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
            pane:(0,0,0,0),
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

        let multiline_stderr = "  erste Zeile\n    eingerückt  ";
        let sandbox_msg = failure(
            Language(true),
            &engine::Failure::SandboxStderr(multiline_stderr.into()),
        );
        assert!(sandbox_msg.ends_with(multiline_stderr));

        let capture_msg = failure(
            Language(true),
            &engine::Failure::ProcessCapture {
                message: "child exited before complete stdin".into(),
                stderr: multiline_stderr.into(),
            },
        );
        assert!(capture_msg.contains("bevor die Eingabe vollständig übertragen war"));
        assert!(capture_msg.ends_with(multiline_stderr));

        assert!(failure(Language(true), &engine::Failure::TimedOut(60)).contains("60 Sekunden"));
        assert!(failure(Language(false), &engine::Failure::TimedOut(65)).contains("65 seconds"));

        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("Engine copy depth limit: 32".into())
            )
            .contains("32")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("Regular UTF-8 result up to 16384 bytes required".into())
            )
            .contains("16 KiB")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("Status OK, but result file is missing or empty".into())
            )
            .contains("Ergebnisdatei fehlt")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::ProcessCapture {
                    message: "child stdin: broken pipe".into(),
                    stderr: String::new(),
                }
            )
            .contains("broken pipe")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::ProcessCapture {
                    message: "private host output transport stalled".into(),
                    stderr: String::new(),
                }
            )
            .contains("Host-Ausgabekanal")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Signaled {
                    signal: 9,
                    stderr: multiline_stderr.into(),
                }
            )
            .ends_with(multiline_stderr)
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("InvalidRange".into())
            )
            .contains("Zeichen- oder Kombinationsgrenzen")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("MacroRun retokenize source limit: 4 MiB".into())
            )
            .contains("4-MiB-Quellgrenze")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("Worker discovery timed out".into())
            )
            .contains("2 Sekunden")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::ProcessLaunch("invalid private host descriptor".into())
            )
            .contains("Host-Kanal")
        );
        assert!(
            failure(Language(true), &engine::Failure::CoreEngine(7)).contains("Code 7")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::RuntimeAccess("No such file or directory".into())
            )
            .contains("Resources-Verzeichnis")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::RuntimeBindingChanged("tool4d".into())
            )
            .contains("Runtime-Bindung wurde geändert (tool4d)")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::ProcessCapture {
                    message: "private host channel: host read stopped".into(),
                    stderr: String::new(),
                }
            )
            .contains("Transportfrist")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::ProcessCapture {
                    message: "private host channel: invalid host discovery response".into(),
                    stderr: String::new(),
                }
            )
            .contains("Ungültige Protokollantwort")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::ProcessCapture {
                    message: "private host channel: truncated host message".into(),
                    stderr: String::new(),
                }
            )
            .contains("unvollständig")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::ProcessCapture {
                    message: "private host channel: host channel closed during read".into(),
                    stderr: String::new(),
                }
            )
            .contains("vorzeitig geschlossen")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("Packaged GTK-free 4D worker missing".into())
            )
            .contains("4D-Worker fehlt")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal(
                    "Packaged application sibling lib/ with ICU 78.3 required".into()
                )
            )
            .contains("ICU 78.3")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("Invalid MacroRun worker response".into())
            )
            .contains("Ungültige Antwort")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("Layout: Runtime parent missing".into())
            )
            .contains("unvollständig")
        );
        assert!(
            failure(
                Language(false),
                &engine::Failure::Internal("Layout: Runtime executable name".into())
            )
            .contains("incomplete")
        );
        assert!(
            failure(
                Language(true),
                &engine::Failure::Internal("Layout: Runtime binding has wrong file type".into())
            )
            .contains("unerwarteten Dateityp")
        );
        assert!(
            failure(
                Language(false),
                &engine::Failure::Internal("Invalid macro worker request".into())
            )
            .contains("Invalid request")
        );
    }
}
