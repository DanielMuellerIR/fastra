use super::{check, Mask, Result};
use crate::Cancellation;
use std::ops::Range;

struct SourceSymbol {
    bytes: Range<usize>,
    value: u8,
    protected: bool,
}

fn blank(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t')
}

fn delimiter(byte: u8) -> bool {
    matches!(byte, b'(' | b')' | b';')
}

fn operator(byte: u8) -> bool {
    matches!(byte, b'+' | b'-' | b'*' | b'/' | b'=' | b'<' | b'>' | b':')
}

fn can_change_gap(symbols: &[SourceSymbol], left: usize) -> bool {
    let a = &symbols[left];
    let b = &symbols[left + 1];
    if a.protected || b.protected {
        return !a.protected && b.value == b'"' && a.value == b'=';
    }
    let previous = left.checked_sub(1).map(|i| &symbols[i]);
    let next = symbols.get(left + 2);
    if (operator(a.value)
        && previous.is_some_and(|p| operator(p.value) && p.bytes.end < a.bytes.start))
        || (operator(b.value)
            && next.is_some_and(|n| operator(n.value) && b.bytes.end < n.bytes.start))
    {
        return false;
    }
    let previous = previous.map(|s| s.value);
    let next = next.map(|s| s.value);
    let (a, b) = (a.value, b.value);
    // Ein Zwischenraum in einem zusammengesetzten Operator oder bei einer
    // Interprozessvariablen kann die Bedeutung des Ausdrucks ändern.
    if (operator(a) && operator(b))
        || (a == b'>' && previous == Some(b'<'))
        || (b == b'<' && next == Some(b'>'))
        || (matches!(a, b'e' | b'E') && matches!(b, b'+' | b'-'))
        || (matches!(a, b'+' | b'-') && matches!(previous, Some(b'e' | b'E')))
        || a == b':'
        || (b == b':' && next != Some(b'='))
    {
        return false;
    }
    delimiter(a) || delimiter(b) || operator(a) || operator(b)
}

pub(super) fn append_checked_line(
    output: &mut String,
    line: &str,
    candidate: &str,
    suffixes: &[Range<usize>],
    line_offset: usize,
    mask: &[Mask],
    cancel: &Cancellation,
) -> Result<bool> {
    let mut symbols: Vec<SourceSymbol> = Vec::new();
    let mut ranges = suffixes.iter().peekable();
    let mut square_depth = 0usize;
    let mut cursor = 0;
    while let Some(&byte) = line.as_bytes().get(cursor) {
        if cursor & 1023 == 0 {
            check(cancel)?;
        }
        let offset = line_offset + cursor;
        if let Some(suffix) = ranges.next_if(|suffix| suffix.start == offset) {
            cursor = suffix.end - line_offset;
            if let Some(previous) = symbols.last_mut() {
                previous.bytes.end = cursor;
            }
            continue;
        }
        let kind = mask[offset];
        if kind == Mask::Code && byte == b'[' {
            square_depth += 1;
        }
        if !blank(byte) {
            symbols.push(SourceSymbol {
                bytes: cursor..cursor + 1,
                value: byte,
                protected: kind != Mask::Code || square_depth > 0,
            });
        }
        if kind == Mask::Code && byte == b']' {
            square_depth = square_depth.saturating_sub(1);
        }
        cursor += 1;
    }
    let mut proposed = candidate
        .as_bytes()
        .iter()
        .enumerate()
        .filter(|(_, c)| !blank(**c));
    let (Some((first, value)), Some(initial)) = (proposed.next(), symbols.first()) else {
        return Ok(false);
    };
    if initial.value != *value {
        return Ok(false);
    }
    output.push_str(&candidate[..first]);
    let mut proposed_left = first;
    let mut copied = initial.bytes.start;
    for (i, pair) in symbols.windows(2).enumerate() {
        if i & 1023 == 0 {
            check(cancel)?;
        }
        let (left, right) = (&pair[0], &pair[1]);
        let Some((next, value)) = proposed.next() else {
            return Ok(false);
        };
        if right.value != *value {
            return Ok(false);
        }
        // Auch bei Unicode sind nur Grenzen eines echten Leerraums oder
        // unmittelbar nach/vor dem ASCII-Operator als UTF-8-Stellen nutzbar.
        if can_change_gap(&symbols, i)
            && (left.bytes.end != right.bytes.start || proposed_left + 1 != next)
        {
            output.push_str(&line[copied..left.bytes.end]);
            output.push_str(&candidate[proposed_left + 1..next]);
            copied = right.bytes.start;
        }
        proposed_left = next;
    }
    output.push_str(&line[copied..]);
    Ok(proposed.next().is_none())
}
