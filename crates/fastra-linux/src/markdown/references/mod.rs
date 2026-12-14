mod local_path;
mod parser;
mod check;
mod text;
pub(crate) mod view;
mod jump;
#[cfg(debug_assertions)] pub(crate) use view::selftest;
pub(crate) use view::show;

pub(crate) fn markdown_target(raw: &str, document: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
    if raw.starts_with('#') || raw.to_ascii_lowercase().starts_with("file:") || raw.chars().any(char::is_control) {
        return None;
    }
    match parser::destination(raw, document) {
        parser::Destination::Local(Some(path), _) if check::markdown(&path) => Some(path),
        _ => None,
    }
}
