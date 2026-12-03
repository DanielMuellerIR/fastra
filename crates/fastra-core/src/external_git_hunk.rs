use std::ops::Range;

pub const MAX_BYTES: usize = 256 * 1024;
pub const MAX_LINES: usize = 8192;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub before_lines: Range<usize>,
    pub after_lines: Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    UnsupportedText,
    LineLimit { version: Version, actual_lines: usize },
    InvalidSelection,
    AmbiguousContext,
    NoChange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    Reviewed,
    Index,
    ProposedIndex,
}

struct Text<'a> {
    bytes: &'a [u8],
    boundaries: Vec<usize>,
}

impl<'a> Text<'a> {
    fn new(bytes: &'a [u8], version: Version) -> Result<Self, Failure> {
        if bytes.len() > MAX_BYTES || bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            return Err(Failure::UnsupportedText);
        }
        let decoded = std::str::from_utf8(bytes).map_err(|_| Failure::UnsupportedText)?;
        if decoded
            .chars()
            .any(|ch| matches!(ch, '\0' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'))
        {
            return Err(Failure::UnsupportedText);
        }
        // Der abschließende LF-Umbruch erzeugt im Diff eine sichtbare Leerzeile.
        let actual_lines = bytes.iter().filter(|byte| **byte == b'\n').count() + 1;
        if actual_lines > MAX_LINES {
            return Err(Failure::LineLimit { version, actual_lines });
        }
        let mut boundaries = Vec::with_capacity(actual_lines + 1);
        boundaries.push(0);
        for (index, _) in bytes.iter().enumerate().filter(|(_, byte)| **byte == b'\n') {
            boundaries.push(index + 1);
        }
        boundaries.push(bytes.len());
        Ok(Self { bytes, boundaries })
    }

    fn range(&self, lines: &Range<usize>) -> Result<Range<usize>, Failure> {
        if lines.start > lines.end {
            return Err(Failure::InvalidSelection);
        }
        self.boundaries
            .get(lines.start)
            .zip(self.boundaries.get(lines.end))
            .filter(|(start, end)| start <= end)
            .map(|(start, end)| *start..*end)
            .ok_or(Failure::InvalidSelection)
    }

    fn unique_location(&self, context: &[u8]) -> Option<usize> {
        if context.is_empty() {
            return None;
        }
        let mut found = None;
        let mut last = None;
        for &position in &self.boundaries {
            if Some(position) == last {
                continue;
            }
            last = Some(position);
            let end = position + context.len();
            if self.bytes.get(position..end) != Some(context)
                || (end != self.bytes.len() && context.last() != Some(&b'\n'))
            {
                continue;
            }
            if found.replace(position).is_some() {
                return None;
            }
        }
        found
    }
}

/// Überträgt sichtbare, getrennte Blöcke in dieselbe geprüfte Indexfassung.
pub fn proposed_index(
    hunks: &[Hunk],
    before: &[u8],
    after: &[u8],
    index: &[u8],
) -> Result<Vec<u8>, Failure> {
    if hunks.is_empty() {
        return Err(Failure::InvalidSelection);
    }
    if before.ends_with(b"\n") != after.ends_with(b"\n") {
        return Err(Failure::UnsupportedText);
    }
    let old = Text::new(before, Version::Reviewed)?;
    let new = Text::new(after, Version::Reviewed)?;
    let staged = Text::new(index, Version::Index)?;
    let matching_index = before == index;
    let mut ordered: Vec<_> = hunks.iter().collect();
    ordered.sort_by_key(|hunk| hunk.before_lines.start);
    let mut changes: Vec<(Range<usize>, &[u8])> = Vec::with_capacity(ordered.len());
    let mut previous: Option<&Hunk> = None;
    for hunk in ordered {
        if previous.is_some_and(|prev| {
            prev.before_lines.start >= hunk.before_lines.start
                || prev.before_lines.end > hunk.before_lines.start
                || prev.after_lines.start >= hunk.after_lines.start
                || prev.after_lines.end > hunk.after_lines.start
        }) {
            return Err(Failure::InvalidSelection);
        }
        let old_range = old.range(&hunk.before_lines)?;
        let new_range = new.range(&hunk.after_lines)?;
        // Logische Zeilen enthalten den fehlenden Trenner am Dateiende nicht.
        // Einen leeren Bereich an dieser Grenze können wir deshalb nicht sicher stückeln.
        if (old_range.is_empty()
            && old_range.start == before.len()
            && !before.is_empty()
            && !before.ends_with(b"\n"))
            || (new_range.is_empty()
                && new_range.start == after.len()
                && !after.is_empty()
                && !after.ends_with(b"\n"))
        {
            return Err(Failure::UnsupportedText);
        }
        let replacement = &after[new_range];
        if &before[old_range.clone()] == replacement {
            return Err(Failure::NoChange);
        }
        let target = if matching_index {
            old_range
        } else {
            hunk.locate(old_range, &old, &staged)?
        };
        // Auch getrennte Quellblöcke können im unveränderten Index
        // kollidieren oder vertauscht sein.
        if changes
            .last()
            .is_some_and(|(last, _)| last.start >= target.start || last.end > target.start)
        {
            return Err(Failure::AmbiguousContext);
        }
        changes.push((target, replacement));
        previous = Some(hunk);
    }
    let count = changes
        .iter()
        .fold(index.len(), |count, (range, replacement)| {
            count - range.len() + replacement.len()
        });
    if count > MAX_BYTES {
        return Err(Failure::UnsupportedText);
    }
    let mut proposed = Vec::with_capacity(count);
    let mut cursor = 0;
    for (range, replacement) in changes {
        proposed.extend_from_slice(&index[cursor..range.start]);
        proposed.extend_from_slice(replacement);
        cursor = range.end;
    }
    proposed.extend_from_slice(&index[cursor..]);
    Text::new(&proposed, Version::ProposedIndex)?;
    Ok(proposed)
}

impl Hunk {
    fn locate(
        &self,
        range: Range<usize>,
        old: &Text<'_>,
        staged: &Text<'_>,
    ) -> Result<Range<usize>, Failure> {
        let context_lines = self.before_lines.start.saturating_sub(3)
            ..(self.before_lines.end + 3).min(old.boundaries.len() - 1);
        let anchor = old.range(&context_lines)?;
        let context = &old.bytes[anchor.clone()];
        if old.unique_location(context) != Some(anchor.start) {
            return Err(Failure::AmbiguousContext);
        }
        let position = staged
            .unique_location(context)
            .ok_or(Failure::AmbiguousContext)?;
        let start = position + range.start - anchor.start;
        Ok(start..start + range.len())
    }
}
