use fastra_core::external_git_hunk::{proposed_index, Failure, Hunk, Version, MAX_LINES};

#[test]
fn line_limit_distinguishes_reviewed_current_and_proposed_texts() {
    let before = (0..MAX_LINES - 2).map(|i| format!("line {i}\n")).collect::<String>();
    let after = before.replace("line 15\n", "new row\nline 15\n");
    let index = format!("staged earlier\n{before}");
    let hunk = Hunk { before_lines: 15..15, after_lines: 15..16 };
    let propose = |after: &str, index: &str| proposed_index(
        std::slice::from_ref(&hunk), before.as_bytes(), after.as_bytes(), index.as_bytes(),
    );
    assert_eq!(propose(&after, &before).unwrap(), after.as_bytes());
    for (after, index, version) in [
        (format!("{after}\n"), before.clone(), Version::Reviewed),
        (after.clone(), format!("{index}\n"), Version::Index),
        (after, index, Version::ProposedIndex),
    ] {
        assert_eq!(propose(&after, &index), Err(Failure::LineLimit {
            version, actual_lines: MAX_LINES + 1,
        }));
    }
}

#[test]
fn one_external_hunk_preserves_other_index_and_working_edits() {
    let original = (0..40).map(|i| format!("line {i}\n")).collect::<String>();
    let staged = original.replace("line 1\n", "staged earlier\n");
    let before = staged.replace("line 4\n", "working tree only\n");
    let after = before
        .replace("line 15\n", "tool picked\n")
        .replace("line 32\n", "tool skipped\n");
    let hunk = Hunk {
        before_lines: 15..16,
        after_lines: 15..16,
    };
    assert_eq!(
        proposed_index(
            std::slice::from_ref(&hunk),
            before.as_bytes(),
            after.as_bytes(),
            staged.as_bytes()
        )
        .unwrap(),
        staged.replace("line 15\n", "tool picked\n").into_bytes()
    );
    let conflict = staged.replace("line 15\n", "overlap\n");
    assert_eq!(
        proposed_index(
            std::slice::from_ref(&hunk),
            before.as_bytes(),
            after.as_bytes(),
            conflict.as_bytes()
        ),
        Err(Failure::AmbiguousContext)
    );
}

#[test]
fn ambiguous_context_and_changed_newline_are_refused() {
    let repeated = "a\nb\nc\nd\ne\nf\ng\n";
    let before = format!("{repeated}{repeated}");
    let after = before.replacen("d\n", "other\n", 1);
    let index = format!("header\n{before}");
    let hunk = Hunk {
        before_lines: 3..4,
        after_lines: 3..4,
    };
    assert_eq!(
        proposed_index(
            std::slice::from_ref(&hunk),
            before.as_bytes(),
            after.as_bytes(),
            index.as_bytes()
        ),
        Err(Failure::AmbiguousContext)
    );
    assert_eq!(
        proposed_index(
            std::slice::from_ref(&hunk),
            before.as_bytes(),
            after.trim_end().as_bytes(),
            before.as_bytes()
        ),
        Err(Failure::UnsupportedText)
    );
}

#[test]
fn insertion_and_deletion_use_the_same_original_index() {
    let source = (0..20).map(|i| format!("Zeile {i}\n")).collect::<String>();
    let before = source.replace("Zeile 0\n", "Nur Arbeitsbaum\n");
    let index = format!("Vorher bereitgestellt\n{source}");
    let first = Hunk {
        before_lines: 5..5,
        after_lines: 5..6,
    };
    let second = Hunk {
        before_lines: 8..10,
        after_lines: 9..9,
    };
    let change = |text: &str| {
        text.replace("Zeile 5\n", "Einfügung\nZeile 5\n")
            .replace("Zeile 8\nZeile 9\n", "")
    };
    let after = change(&before);
    let select = |hunks: &[Hunk], index: &str| {
        proposed_index(hunks, before.as_bytes(), after.as_bytes(), index.as_bytes())
    };
    assert_eq!(
        select(&[second.clone(), first.clone()], &index).unwrap(),
        change(&index).as_bytes()
    );
    assert_eq!(
        select(&[first.clone(), first.clone()], &index),
        Err(Failure::InvalidSelection)
    );
    let conflict = index.replace("Zeile 10\n", "Anker geändert\n");
    assert_eq!(
        select(&[first, second], &conflict),
        Err(Failure::AmbiguousContext)
    );
}

#[test]
fn eof_insertion_and_deletion_refuse_an_implicit_missing_separator() {
    let short = b"first\nlast";
    let long = b"first\nlast\nadded";
    let insert = Hunk {
        before_lines: 2..2,
        after_lines: 2..3,
    };
    let delete = Hunk {
        before_lines: 2..3,
        after_lines: 2..2,
    };
    assert_eq!(
        proposed_index(&[insert], short, long, short),
        Err(Failure::UnsupportedText)
    );
    assert_eq!(
        proposed_index(&[delete], long, short, long),
        Err(Failure::UnsupportedText)
    );
    let middle = Hunk {
        before_lines: 0..1,
        after_lines: 0..1,
    };
    assert_eq!(
        proposed_index(&[middle], short, b"changed\nlast", short).unwrap(),
        b"changed\nlast"
    );
}
