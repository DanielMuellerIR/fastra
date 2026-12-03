use super::{
    check, lexical, spacing, tokens, transform_tokens, Error, Mask, Result, TokenTransform,
};
use crate::{Cancellation, Limits};

fn lines(text: &str) -> impl Iterator<Item = (usize, &str, &str)> {
    let mut start = 0;
    text.match_indices(['\r', '\n'])
        .chain(std::iter::once((text.len(), "")))
        .filter_map(move |(separator, ending)| {
            if separator < start {
                return None;
            }
            let mut end = separator + ending.len();
            if ending == "\r" && text.as_bytes().get(end) == Some(&b'\n') {
                end += 1;
            }
            let line = (start, &text[start..separator], &text[separator..end]);
            start = end;
            Some(line)
        })
}

fn horizontal_space(byte: u8) -> bool {
    byte == b' ' || byte == b'\t'
}

/// Restauriert die originalen Tokennummern, Literale, Kommentare und Zeilenenden.
/// Die Vorschau übernimmt nur Einrückung und Abstände an eindeutigen Codegrenzen.
pub fn checked_formatting(
    source: &str,
    proposal: &str,
    limit: usize,
    cancel: &Cancellation,
) -> Result<Option<String>> {
    if source.len() > limit || proposal.len() > limit {
        return Err(Error::Limit("formatting source bytes"));
    }
    if source == proposal {
        return Ok(Some(source.into()));
    }
    let detokenize = |text| {
        transform_tokens(text, TokenTransform::Detokenize, Limits::default(), cancel).map_err(
            |error| match error {
                crate::Error::Cancelled => Error::Cancelled,
                _ => Error::Limit("formatting token transform"),
            },
        )
    };
    let (plain, suffixes) = tokens::detokenize_with_suffixes(source, Limits::default(), cancel)
        .map_err(|error| match error {
            crate::Error::Cancelled => Error::Cancelled,
            _ => Error::Limit("formatting token transform"),
        })?;
    let mut suffixes = suffixes.as_slice();
    let proposal = detokenize(proposal)?;
    let protected = lexical::mask(source, lexical::StringPolicy::UntilLf, cancel)?;
    let mut plain = lines(&plain);
    let mut proposed = lines(&proposal);
    let mut result = String::with_capacity(source.len());
    let mut in_sql = false;
    for (offset, line, eol) in lines(source) {
        check(cancel)?;
        let (Some((_, stripped, _)), Some((_, candidate, _))) = (plain.next(), proposed.next())
        else {
            return Ok(None);
        };
        let meaningful = |byte: &u8| !horizontal_space(*byte);
        if !stripped
            .bytes()
            .filter(meaningful)
            .eq(candidate.bytes().filter(meaningful))
        {
            return Ok(None);
        }
        let indent = line
            .bytes()
            .take_while(|byte| horizontal_space(*byte))
            .count();
        let continuing = offset > 0
            && protected
                .get(offset)
                .is_some_and(|kind| *kind != Mask::Code && protected[offset - 1] == *kind);
        let count = suffixes.partition_point(|suffix| suffix.start < offset + line.len());
        let (local, rest) = suffixes.split_at(count);
        suffixes = rest;
        let code = stripped.trim_ascii();
        let entering_sql = !continuing && sql_boundary(code, "begin");
        let leaving_sql = !continuing && sql_boundary(code, "end");
        if entering_sql {
            in_sql = true;
        }
        if in_sql || continuing || indent == line.len() || code.starts_with('#') {
            result.push_str(line);
        } else if !spacing::append_checked_line(
            &mut result,
            line,
            candidate,
            local,
            offset,
            &protected,
            cancel,
        )? {
            return Ok(None);
        }
        if leaving_sql {
            in_sql = false;
        }
        result.push_str(eol);
        if result.len() > limit {
            return Err(Error::Limit("formatted source bytes"));
        }
    }
    if plain.next().is_some() || proposed.next().is_some() {
        return Ok(None);
    }
    Ok(Some(result))
}

fn sql_boundary(line: &str, command: &str) -> bool {
    let Some(head) = line.get(..command.len()) else {
        return false;
    };
    let tail = &line[command.len()..];
    if !head.eq_ignore_ascii_case(command) || !tail.starts_with([' ', '\t']) {
        return false;
    }
    let tail = tail.trim_start_matches([' ', '\t']);
    tail.get(..3)
        .is_some_and(|word| word.eq_ignore_ascii_case("sql"))
        && tail.get(3..).is_some_and(|tail| {
            tail.is_empty() || tail.starts_with([' ', '\t']) || tail.starts_with("//")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_string_after_an_unclosed_line_can_be_indented() {
        let source = "\"unfinished\n\"next\"\n";
        let proposal = "\t\"unfinished\n\t\"next\"\n";
        assert_eq!(
            checked_formatting(source, proposal, 4096, &Cancellation::default())
                .unwrap()
                .as_deref(),
            Some(proposal)
        );
    }

    #[test]
    fn keeps_tokens_comment_body_unicode_and_original_line_endings() {
        let before = "If (True:C214)\r\n  /* note C10\r\n   original 🚀 */\n $line := String:C10(\"  text  \")\rEnd if\n";
        let server =
            "If (True)\r\t/* note C10\r\toriginal 🚀 */\r\t$line:=String(\" text \")\rEnd if \r";
        let expected = "If (True:C214)\r\n\t/* note C10\r\n   original 🚀 */\n\t$line:=String:C10(\"  text  \")\rEnd if\n";
        let cancel = Cancellation::default();
        assert_eq!(
            checked_formatting(before, server, 4096, &cancel)
                .unwrap()
                .as_deref(),
            Some(expected)
        );
        assert!(
            checked_formatting(before, &server.replace("True", "False"), 4096, &cancel)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn aligns_clear_code_gaps_and_keeps_ambiguous_pairs_unchanged() {
        let before = concat!(
            "  $höhe    :=    ( 1 +  2 )  \r\n",
            "  $n   +=   String:C10( 7 )\n",
            "  $plain := String( 7 )\n",
            "  [Name  With Space]field := <> value\n",
            "  $n : = 1E + 3\n",
            "  Begin SQL // query\n",
            "    select 'a  +  b'\n",
            "  End SQL\n",
        );
        let server = concat!(
            "\t$höhe:=(1+2)\r",
            "\t$n+=String(7)\r",
            "\t$plain:=String(7)\r",
            "\t[Name With Space]field:=<>value\r",
            "\t$n:=1E+3\r",
            "Begin SQL // query\r",
            "select 'a+b'\r",
            "End SQL\r",
        );
        let expected = concat!(
            "\t$höhe:=(1+2)  \r\n",
            "\t$n+=String:C10(7)\n",
            "\t$plain:=String(7)\n",
            "\t[Name  With Space]field:= <> value\n",
            "\t$n : = 1E + 3\n",
            "  Begin SQL // query\n",
            "    select 'a  +  b'\n",
            "  End SQL\n",
        );
        assert_eq!(
            checked_formatting(before, server, 4096, &Cancellation::default())
                .unwrap()
                .as_deref(),
            Some(expected)
        );
    }
}
