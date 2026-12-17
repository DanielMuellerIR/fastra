mod local_path;
mod parser;
mod check;
mod text;
pub(crate) mod view;
mod jump;
#[cfg(debug_assertions)] pub(crate) use view::selftest;
pub(crate) use view::show;

pub(crate) fn markdown_target(raw: &str, document: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
    if raw.chars().any(char::is_control) {
        return None;
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
        return None;
    }
    if parser::uri_scheme(trimmed).is_some() {
        return None;
    }
    match parser::destination(trimmed, document) {
        parser::Destination::Local(Some(path), _) if check::markdown(&path) => Some(path),
        _ => None,
    }
}
