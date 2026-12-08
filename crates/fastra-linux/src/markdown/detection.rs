use pulldown_cmark::{CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd};

/// Prüft nur eine begrenzte Probe und lässt den Quelltext unverändert.
pub(crate) fn detects_markdown(text: &str) -> bool {
    const LIMIT: usize = 64 * 1024;
    let sample = if text.len() <= LIMIT {
        text
    } else {
        let end = text.floor_char_boundary(LIMIT);
        text[..end].rfind(['\n', '\r']).map_or("", |last| &text[..=last])
    };
    let start = sample.trim_start();
    if start.starts_with(['<', '{'])
        || ["#!", "/*", "//"].iter().any(|prefix| start.starts_with(prefix))
        || start.split(['\r', '\n']).next().is_some_and(starts_with_program_declaration)
    {
        return false;
    }
    let normalized;
    let sample = if sample.contains('\r') {
        normalized = sample.replace("\r\n", "\n").replace('\r', "\n");
        normalized.as_str()
    } else {
        sample
    };
    let mut markers = 0u8;
    let mut list_items = 0;
    for (event, range) in Parser::new_ext(sample, Options::ENABLE_TABLES).into_offset_iter() {
        match event {
            Event::Start(Tag::Table(columns)) if columns.len() >= 2 => {
                if sample[range].lines().nth(1).is_some_and(|line| {
                    line.trim().trim_end_matches('|').trim_start_matches('|').split('|')
                        .all(|cell| cell.trim().trim_matches(':').len() >= 3)
                }) {
                    return true;
                }
            }
            Event::Start(Tag::Heading { .. }) => markers |= 1,
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(_))) => markers |= 2,
            Event::Start(Tag::Link { link_type: LinkType::Inline, .. }) => markers |= 4,
            Event::Start(Tag::BlockQuote(_)) => markers |= 8,
            Event::End(TagEnd::Item) => {
                list_items += 1;
                if list_items >= 2 { markers |= 16 }
            }
            _ => {}
        }
        if markers.count_ones() >= 2 {
            return true;
        }
    }
    false
}

/// Entspricht der Prüfung auf eindeutige Programmanfänge unter macOS.
fn starts_with_program_declaration(first_line: &str) -> bool {
    if let Some(rest) = first_line.strip_prefix("import ") {
        let rest = rest.trim_start();
        if rest.starts_with(['\"', '\'']) || (rest.contains(" from ") && rest.contains(['\"', '\''])) {
            return true;
        }
    }
    let line = first_line.strip_prefix("export default ")
        .or_else(|| first_line.strip_prefix("export "))
        .unwrap_or(first_line);
    if ["const ", "let ", "var "].iter().any(|prefix| line.starts_with(prefix))
        && line.contains('=')
    {
        return true;
    }
    let Some((head, body)) = line.split_once('{') else { return false };
    let head = head.trim();
    let body = body.trim();
    ["class ", "function ", "async function ", "@media ", "@supports "]
        .iter()
        .any(|prefix| head.starts_with(prefix))
        || (!head.is_empty()
            && !head.contains(char::is_whitespace)
            && body.contains(':')
            && body.contains(';'))
}

#[cfg(test)]
mod tests {
    use super::detects_markdown;

    #[test]
    fn distinguishes_documented_code_from_programs_that_embed_markdown() {
        let table = "| A | B |\n| --- | --- |\n| 1 | 2 |";
        assert!(detects_markdown(&format!(
            "Beispiel:\n\n```js\nimport {{ x }} from './a';\nconst y = x;\n```\n\n{table}"
        )));
        assert!(detects_markdown(&format!(
            "Vergleiche `const x` und `console.log(x)`:\n\n{table}"
        )));
        assert!(detects_markdown("```x``` | Wert\n--- | ---\n1 | 2"));
        assert!(detects_markdown(&format!("Übersicht:\n{table}")));
        assert!(detects_markdown(&table.replace('\n', "\r")));
        assert!(detects_markdown("Overview\n========\n\nRead the document.\n\n- First item\n- Second item"));
        assert!(detects_markdown(&format!("Auf dem tablet => Übersicht:\n\n{table}")));
        assert!(!detects_markdown(&format!(
            "const t = `\n\n{table}\n\n`; console.log(t); const msg = `ok`;"
        )));
        assert!(!detects_markdown(&format!(
            "class Report {{\n    render() {{ return `\n\n{table}\n\n`; }}\n}}"
        )));
        assert!(!detects_markdown(&format!(
            "body {{ color: #000; }}\n.card {{ margin: 0; }}\n/*\n{table}\n*/"
        )));
        assert!(!detects_markdown(&format!("const t = `\n\n{table}\n\n`;\nconsole.log(t);")));
        assert!(!detects_markdown("export const t = `\n\n# Titel\n[Doku](https://example.org)\n\n`;"));
        assert!(!detects_markdown(&format!(
            "/*\n{table}\n*/\nbody {{ color: #000; }}\n.card {{ margin: 0; }}"
        )));
    }

    #[test]
    fn recognizes_structured_markdown_and_leaves_ambiguous_pastes_plain() {
        assert!(detects_markdown("| Taste | Funktion |\r\n| :--- | ---: |\r\n| ⌘ | Befehl |"));
        assert!(detects_markdown("# Notizen\n\n[Quelle](https://example.org)"));
        assert!(detects_markdown("| A\\|B | C |\n| --- | --- |"));
        assert!(detects_markdown("  # Titel\n\n[Link](https://example.org)"));
        assert!(detects_markdown("| API | Aufruf |\n| --- | --- |\n| `const x` | `console.log(x)` |"));
        for plain in [
            "# Maintainer: Max <max@example.org>",
            "> Siehe <https://example.org>",
            "import { format } from './fmt';\nconst t = `\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n`;",
            "export function render() { return `\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n`; }",
            "export const t = `\n\n| A | B |\n| --- | --- |\n| a | b |\n\n`;",
            "Taste\tFunktion\n⌘\tBefehl",
            "Taste | Funktion\n- | frei",
            "Taste | Funktion\n--- | --- | ---",
            "Taste | Funktion\n- | -",
            "<html>\n\nA | B\n--- | ---\n\n</html>",
            "# Kommentar\n# Zweiter Kommentar",
            "- einkaufen\n- lesen",
            "```text\nTaste | Funktion\n--- | ---\n```",
            "#!/bin/sh\n# Hinweise\n# [Kennung](Wert)",
        ] {
            assert!(!detects_markdown(plain), "{plain}");
        }
    }
}
