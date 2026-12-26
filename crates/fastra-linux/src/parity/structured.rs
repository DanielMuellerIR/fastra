//! Syntax prüfen und nur Layout-Whitespace umschreiben.
use crate::Language;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Operation {
    Format,
    Lint,
    Minify,
}

pub(super) enum Kind {
    Json,
    Xml,
}

type Problem = (usize, usize, String);
const MAX_INPUT: usize = 4 * 1024 * 1024;
const MAX_OUTPUT: usize = 32 * 1024 * 1024;

pub(super) fn apply(
    kind: Kind,
    operation: Operation,
    input: &str,
    lang: Language,
) -> Result<Option<String>, Problem> {
    let limit = || {
        (
            1,
            1,
            lang.text(
                "Grenze für strukturierte Texte erreicht (4 MiB Eingabe oder 32 MiB Ergebnis).",
                "Structured text limit reached (4 MiB input or 32 MiB output).",
            )
            .into(),
        )
    };
    if input.len() > MAX_INPUT {
        return Err(limit());
    }
    let output = match kind {
        Kind::Json => {
            // Der Parser validiert, während die Formatierung die Originaltokens
            // erhält, einschließlich doppelter Schlüssel und exakter Zahlen.
            serde_json::from_str::<serde::de::IgnoredAny>(input)
                .map_err(|error| (error.line(), error.column(), error.to_string()))?;
            if operation == Operation::Lint {
                return Ok(None);
            }
            json_layout(input, operation == Operation::Format).ok_or_else(limit)?
        }
        Kind::Xml => {
            if xml_too_deep(input) {
                return Err((
                    1,
                    1,
                    lang.text(
                        "XML ist tiefer als 128 Ebenen.",
                        "XML exceeds a depth of 128 levels.",
                    )
                    .into(),
                ));
            }
            // roxmltree parst rekursiv. Bei Debug-Builds reicht der
            // Standardstack des Hintergrund-Threads am Tiefenlimit nicht.
            return std::thread::scope(|scope| {
                std::thread::Builder::new()
                    .stack_size(8 * 1024 * 1024)
                    .spawn_scoped(scope, || {
                        let parsed = roxmltree::Document::parse(input).map_err(|error| {
                            let pos = error.pos();
                            (pos.row as usize, pos.col as usize, error.to_string())
                        })?;
                        if operation == Operation::Lint {
                            return Ok(None);
                        }
                        xml_layout(&parsed, input, operation == Operation::Format)
                            .map(Some)
                            .ok_or_else(limit)
                    })
                    .map_err(|error| (1, 1, error.to_string()))?
                    .join()
                    .map_err(|_| {
                        (
                            1,
                            1,
                            lang.text("XML-Prüfung abgebrochen.", "XML check stopped.")
                                .into(),
                        )
                    })?
            });
        }
    };
    Ok(Some(output))
}

fn eol(input: &str) -> &'static str {
    if input.contains("\r\n") {
        "\r\n"
    } else if input.contains('\r') {
        "\r"
    } else {
        "\n"
    }
}

fn line(out: &mut String, ending: &str, depth: usize) {
    out.push_str(ending);
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn json_layout(input: &str, pretty: bool) -> Option<String> {
    let mut out = Vec::with_capacity(input.len());
    let mut depth = 0usize;
    let mut quoted = false;
    let mut escaped = false;
    let mut previous = 0;
    let ending = eol(input);
    let indent = |out: &mut Vec<u8>, depth| {
        out.extend_from_slice(ending.as_bytes());
        out.resize(out.len() + depth * 2, b' ');
    };
    for byte in input.bytes() {
        if out.len() > MAX_OUTPUT {
            return None;
        }
        if quoted {
            out.push(byte);
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                quoted = false;
                previous = byte;
            }
            continue;
        }
        if byte.is_ascii_whitespace() {
            continue;
        }
        if matches!(byte, b'}' | b']') {
            depth = depth.saturating_sub(1);
        }
        if pretty
            && (matches!(previous, b'[' | b'{') && !matches!(byte, b']' | b'}')
                || previous == b','
                || matches!(byte, b']' | b'}') && !matches!(previous, b'[' | b'{'))
        {
            indent(&mut out, depth);
        }
        out.push(byte);
        if matches!(byte, b'[' | b'{') {
            depth += 1;
        }
        if byte == b':' && pretty {
            out.push(b' ');
        }
        quoted = byte == b'"';
        previous = byte;
    }
    if input.ends_with(['\r', '\n']) {
        out.extend_from_slice(ending.as_bytes());
    }
    String::from_utf8(out).ok()
}

const MAX_XML_DEPTH: usize = 128;

fn xml_too_deep(mut input: &str) -> bool {
    // Vor dem rekursiven Parser nur verschachtelte Tags zählen. Syntaxfehler
    // und DTDs meldet weiterhin roxmltree.
    let mut depth = 0usize;
    while let Some((_, rest)) = input.split_once('<') {
        let special = [("!--", "-->"), ("![CDATA[", "]]>"), ("?", "?>")]
            .into_iter()
            .find_map(|(start, end)| rest.strip_prefix(start).map(|body| (body, end)));
        if let Some((body, end)) = special {
            let Some((_, tail)) = body.split_once(end) else {
                return false;
            };
            input = tail;
            continue;
        }
        if rest.starts_with('!') {
            return false;
        }
        let mut quote = None;
        let end = rest.bytes().position(|byte| match (quote, byte) {
            (Some(mark), byte) if mark == byte => {
                quote = None;
                false
            }
            (None, b'\'' | b'"') => {
                quote = Some(byte);
                false
            }
            (None, b'>') => true,
            _ => false,
        });
        let Some(end) = end else {
            return false;
        };
        let tag = &rest[..end];
        input = &rest[end + 1..];
        if tag.starts_with('/') {
            depth = depth.saturating_sub(1);
        } else {
            if depth > MAX_XML_DEPTH {
                return true;
            }
            depth += usize::from(!tag.ends_with('/'));
        }
    }
    false
}

fn xml_layout(document: &roxmltree::Document<'_>, input: &str, pretty: bool) -> Option<String> {
    let mut replacements = Vec::new();
    let ending = eol(input);
    for node in document.descendants().filter(|node| node.is_element()) {
        let depth = node.ancestors().count().saturating_sub(2);
        if depth > MAX_XML_DEPTH {
            return None;
        }
        // Gemischter Inhalt und xml:space schützen sämtliche direkten Textknoten.
        if node.ancestors().any(|parent| {
            parent.attribute(("http://www.w3.org/XML/1998/namespace", "space")) == Some("preserve")
        }) || !node.children().any(|child| child.is_element())
            || node
                .children()
                .filter(|child| child.is_text())
                .any(|child| {
                    let raw = &input[child.range()];
                    raw.is_empty()
                        || !raw
                            .bytes()
                            .all(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
                })
        {
            continue;
        }
        if pretty {
            for child in node.children().filter(|child| !child.is_text()) {
                let start = child.range().start;
                let start = child
                    .prev_sibling()
                    .filter(|prev| prev.is_text())
                    .map_or(start, |prev| prev.range().start);
                let mut whitespace = String::new();
                line(&mut whitespace, ending, depth + 1);
                replacements.push((start..child.range().start, whitespace));
            }
            let closing = node.range().start + input[node.range()].rfind("</")?;
            let start = node
                .last_child()
                .filter(|child| child.is_text())
                .map_or(closing, |child| child.range().start);
            let mut whitespace = String::new();
            line(&mut whitespace, ending, depth);
            replacements.push((start..closing, whitespace));
        } else {
            for child in node.children().filter(|child| child.is_text()) {
                if input[child.range()].contains(['\n', '\r']) {
                    replacements.push((child.range(), String::new()));
                }
            }
        }
        if replacements.len() > 262_144 {
            return None;
        }
    }
    replacements.sort_by_key(|(range, _)| range.start);
    let mut out = String::with_capacity(input.len());
    let mut at = 0;
    for (range, value) in replacements {
        out.push_str(input.get(at..range.start)?);
        out.push_str(&value);
        at = range.end;
        if out.len() > MAX_OUTPUT {
            return None;
        }
    }
    out.push_str(&input[at..]);
    (out.len() <= MAX_OUTPUT).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_depth_limit_includes_leaf_nodes() {
        for (depth, accepted) in [(128, true), (129, false)] {
            let input = format!("{}<leaf/>{}", "<n>".repeat(depth), "</n>".repeat(depth));
            for operation in [Operation::Format, Operation::Minify, Operation::Lint] {
                assert_eq!(
                    apply(Kind::Xml, operation, &input, Language(false)).is_ok(),
                    accepted
                );
            }
        }
        let markup = r#"<root quoted=">">
            <!-- <fake><fake> -->
            <![CDATA[<fake><fake>]]>
            <?instruction <fake>?>
            <child/>
        </root>"#;
        assert!(apply(Kind::Xml, Operation::Format, markup, Language(false)).is_ok());
    }
}
