//! Fügt eine bestätigte, verankerte Regel für eine unversionierte Datei hinzu.
use crate::{git_view, project_view, Language, Ui};
use gtk::prelude::*;
use std::{
    io,
    path::{Path, PathBuf},
    rc::Rc,
};

struct Preview {
    root: PathBuf,
    path: PathBuf,
    relative: Vec<u8>,
    rule: String,
    original: Option<fastra_io::Snapshot>,
    replacement: Vec<u8>,
}

fn untracked(
    repository: &fastra_git::Repository,
    relative: &[u8],
    lang: Language,
) -> Result<(), String> {
    let result = repository
        .status(Default::default(), &Default::default())
        .map_err(|error| git_view::error(error, lang))?;
    if result.value.changes.iter().any(|change| {
        change.path.bytes() == relative && matches!(change.kind, fastra_git::ChangeKind::Untracked)
    }) {
        return Ok(());
    }
    Err(lang
        .text(
            "Die Datei ist nicht mehr unversioniert.",
            "The file is no longer untracked.",
        )
        .into())
}

fn escaped(relative: &[u8]) -> Result<String, String> {
    let relative = std::str::from_utf8(relative).map_err(|error| error.to_string())?;
    if relative.is_empty() || relative.chars().any(|character| character.is_control()) {
        return Err("Invalid Git ignore path".into());
    }
    let mut rule = String::from("/");
    for character in relative.chars() {
        if "\\*?[]#! ".contains(character) {
            rule.push('\\');
        }
        rule.push(character);
    }
    Ok(rule)
}

fn prepare(path: &Path, lang: Language) -> Result<Preview, String> {
    let file =
        crate::windows_native::files::open(path, false).map_err(|error| error.to_string())?;
    let path = crate::windows_native::files::path(&file).map_err(|error| error.to_string())?;
    let program = fastra_git::Git::from_system().map_err(|error| git_view::error(error, lang))?;
    let repository = program
        .discover(
            path.parent().ok_or("Missing Git directory")?,
            Default::default(),
            &Default::default(),
        )
        .map_err(|error| git_view::error(error, lang))?;
    let root = repository
        .root()
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let relative = crate::platform::git_path(
        path.strip_prefix(&root)
            .map_err(|error| error.to_string())?,
    );
    if relative == b".gitignore" || fastra_git::is_git_metadata_path(&relative) {
        return Err("Invalid Git ignore target".into());
    }
    untracked(&repository, &relative, lang)?;
    let rule = escaped(&relative)?;
    let path = root.join(".gitignore");
    let original = match fastra_io::Snapshot::read_bounded(&path, 1024 * 1024, &Default::default())
    {
        Ok(snapshot) => Some(snapshot),
        Err(fastra_io::Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.to_string()),
    };
    let mut replacement = original
        .as_ref()
        .map_or_else(Vec::new, |snapshot| snapshot.bytes().to_vec());
    let text = std::str::from_utf8(&replacement).map_err(|error| error.to_string())?;
    if text.contains('\0') || text.lines().any(|line| line == rule) {
        return Err(lang
            .text(
                "Die .gitignore enthält bereits die Regel oder hat ein ungeeignetes Format.",
                "The .gitignore already contains the rule or uses an unsupported format.",
            )
            .into());
    }
    let eol = if text.contains("\r\n") {
        b"\r\n".as_slice()
    } else {
        b"\n"
    };
    if !replacement.is_empty() && !replacement.ends_with(b"\n") {
        replacement.extend_from_slice(eol);
    }
    replacement.extend_from_slice(rule.as_bytes());
    replacement.extend_from_slice(eol);
    Ok(Preview {
        root,
        path,
        relative,
        rule,
        original,
        replacement,
    })
}

fn apply(preview: Preview, lang: Language) -> Result<(), fastra_io::Error> {
    let review = (|| {
        let git = fastra_git::Git::from_system().map_err(|error| git_view::error(error, lang))?;
        let repo = git
            .discover(&preview.root, Default::default(), &Default::default())
            .map_err(|error| git_view::error(error, lang))?;
        if repo
            .root()
            .canonicalize()
            .map_err(|error| error.to_string())?
            != preview.root
        {
            return Err("Git repository changed".into());
        }
        untracked(&repo, &preview.relative, lang)
    })();
    review.map_err(|error| fastra_io::Error::Io(io::Error::other(error)))?;
    let cancel = Default::default();
    match preview.original {
        Some(snapshot) => {
            if let Some(transaction) =
                fastra_io::Transaction::save_document(snapshot, &preview.replacement, &cancel)?
            {
                crate::loader::finish_saved_document(transaction, &cancel, |_| Ok(()))?;
            }
        }
        None => {
            fastra_io::Transaction::save_new_document(
                &preview.path,
                &preview.replacement,
                &cancel,
            )?;
        }
    }
    Ok(())
}

pub(crate) fn request(ui: &Rc<Ui>, path: PathBuf) {
    let lang = ui.lang;
    let weak = Rc::downgrade(ui);
    git_view::background(
        move || prepare(&path, lang),
        move |result| {
            let Some(ui) = weak.upgrade().filter(|ui| ui.window.is_visible()) else {
                return;
            };
            let preview = match result {
                Ok(preview) => preview,
                Err(error) => {
                    ui.status.set_text(&error);
                    return;
                }
            };
            let detail = format!("{}\n{}", project_view::display(&preview.path), preview.rule);
            let dialog = gtk::AlertDialog::builder()
                .message(lang.text("Regel in .gitignore aufnehmen?", "Add rule to .gitignore?"))
                .detail(detail)
                .buttons([
                    lang.text("Abbrechen", "Cancel"),
                    lang.text("Regel hinzufügen", "Add rule"),
                ])
                .cancel_button(0)
                .default_button(0)
                .build();
            let weak = Rc::downgrade(&ui);
            dialog.choose(
                Some(&ui.window),
                None::<&gtk::gio::Cancellable>,
                move |response| {
                    if response != Ok(1) {
                        return;
                    }
                    let root = preview.root.clone();
                    git_view::background(
                        move || Ok(apply(preview, lang)),
                        move |result: Result<Result<(), fastra_io::Error>, String>| {
                            let Some(ui) = weak.upgrade() else { return };
                            match result {
                                Ok(Ok(())) => {
                                    ui.status.set_text(lang.text(
                                        "Regel in .gitignore gespeichert.",
                                        "Rule saved in .gitignore.",
                                    ));
                                    crate::watch::recheck_after_git(&ui, &root);
                                }
                                Ok(Err(error)) => {
                                    if let fastra_io::Error::RecoveryRequired(path) = &error {
                                        let _ = crate::session::remember_journal(&ui, path.clone());
                                    }
                                    ui.status.set_text(&crate::io_error_text(lang, &error));
                                }
                                Err(error) => ui.status.set_text(&error),
                            }
                        },
                    );
                },
            );
        },
    );
}
