use super::*;
use std::ops::Range;

pub(super) struct View {
    pub root: gtk::Box,
    panes: gtk::Paned,
    left: gtk::TextView,
    right: gtk::TextView,
    count: gtk::Label,
    position: Cell<usize>,
    blocks: RefCell<Vec<i32>>,
    tags: [gtk::TextTag; 2],
    fallback: Cell<bool>,
    fallback_texts: RefCell<Option<Texts>>,
}
pub(super) type Texts = Arc<[String; 2]>;

pub(super) struct Prepared {
    annotated: bool,
    fallback: bool,
    text: Texts,
    offsets: [usize; 2],
    marks: std::vec::IntoIter<[(i32, i32); 2]>,
    blocks: Vec<i32>,
    reuse: Option<Reuse>,
}

struct Reuse {
    previous: Texts,
    changes: [TextChange; 2],
    character_counts: [i32; 2],
    changed: bool,
}

struct TextChange {
    old: Range<i32>,
    new: Range<usize>,
}
impl View {
    pub fn new(lang: Language) -> Rc<Self> {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.set_vexpand(true);
        root.add_css_class("review-diff");
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let count = gtk::Label::new(None);
        count.set_xalign(0.);
        count.set_wrap(true);
        count.set_hexpand(true);
        header.append(&count);
        let previous = chrome::icon(
            "go-up-symbolic",
            lang.text("Voriger Unterschied", "Previous difference"),
        );
        let next = chrome::icon(
            "go-down-symbolic",
            lang.text("Nächster Unterschied", "Next difference"),
        );
        header.append(&previous);
        header.append(&next);
        root.append(&header);
        let left = git_view::output();
        let right = git_view::output();
        for (view, title) in [
            (&left, lang.text("Vorher", "Before")),
            (&right, lang.text("Nachher", "After")),
        ] {
            view.set_wrap_mode(gtk::WrapMode::None);
            view.buffer().set_enable_undo(false);
            view.update_property(&[gtk::accessible::Property::Label(title)]);
        }
        let left_scroll = git_view::scroll(&left);
        let right_scroll = git_view::scroll(&right);
        let syncing = Rc::new(Cell::new(false));
        for (source, target) in [(&left_scroll, &right_scroll), (&right_scroll, &left_scroll)] {
            let target = target.vadjustment();
            let syncing = syncing.clone();
            source.vadjustment().connect_value_changed(move |source| {
                if !syncing.replace(true) {
                    target.set_value(source.value());
                    syncing.set(false);
                }
            });
        }
        let panes = gtk::Paned::new(gtk::Orientation::Horizontal);
        for (scroll, title, start) in [
            (&left_scroll, lang.text("Vorher", "Before"), true),
            (&right_scroll, lang.text("Nachher", "After"), false),
        ] {
            let column = gtk::Box::new(gtk::Orientation::Vertical, 0);
            let label = gtk::Label::new(Some(title));
            label.add_css_class("diff-column-title");
            column.append(&label);
            column.append(scroll);
            if start {
                panes.set_start_child(Some(&column));
            } else {
                panes.set_end_child(Some(&column));
            }
        }
        git_view::balance_panes(&panes);
        panes.set_vexpand(true);
        root.append(&panes);
        let dark = gtk::Settings::default()
            .is_some_and(|s| crate::editor_options::appearance::prefers_dark(&s))
            || std::env::var("GTK_THEME").is_ok_and(|v| v.contains("dark"));
        let tags = [
            left.buffer()
                .create_tag(
                    Some("removed"),
                    &[(
                        "paragraph-background",
                        &if dark { "#46241F" } else { "#F7E4E0" },
                    )],
                )
                .unwrap(),
            right
                .buffer()
                .create_tag(
                    Some("added"),
                    &[(
                        "paragraph-background",
                        &if dark { "#1F3A26" } else { "#E2EFE3" },
                    )],
                )
                .unwrap(),
        ];
        let view = Rc::new(Self {
            root,
            panes,
            left,
            right,
            count,
            position: Cell::new(0),
            blocks: RefCell::new(vec![]),
            tags,
            fallback: Cell::new(false),
            fallback_texts: RefCell::new(None),
        });
        for (button, direction) in [(previous, -1), (next, 1)] {
            let weak = Rc::downgrade(&view);
            button.connect_clicked(move |_| {
                if let Some(view) = weak.upgrade() {
                    view.navigate(direction);
                }
            });
        }
        view
    }
    #[cfg(debug_assertions)]
    pub fn test_visible(&self) -> bool {
        self.left.is_mapped()
            && self.right.is_mapped()
            && self.left.width() >= 180
            && self.left.height() >= 80
    }
    #[cfg(debug_assertions)]
    pub(super) fn test_texts(&self) -> [String; 2] {
        [
            buffer_text(&self.left.buffer()),
            buffer_text(&self.right.buffer()),
        ]
    }
    #[cfg(debug_assertions)]
    pub(super) fn test_content(&self, side: usize) -> String {
        let text = buffer_text(&if side == 0 {
            self.left.buffer()
        } else {
            self.right.buffer()
        });
        if self.fallback.get() {
            return text;
        }
        text.split_terminator('\n')
            .filter_map(|line| {
                let (prefix, content) = line.trim_start_matches(' ').split_once("  ")?;
                prefix.trim().parse::<usize>().ok()?;
                Some(content)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn begin(&self) -> Option<Texts> {
        let previous = self.fallback_texts.borrow().clone();
        if previous.is_some() {
            self.panes.set_visible(false);
        } else {
            self.clear_texts();
        }
        self.clear_navigation();
        previous
    }
    pub fn clear(&self) {
        self.clear_texts();
        self.clear_navigation();
    }
    fn clear_navigation(&self) {
        self.blocks.borrow_mut().clear();
        self.count.set_text("");
        self.position.set(0);
    }
    fn clear_texts(&self) {
        self.fallback_texts.borrow_mut().take();
        for view in [&self.left, &self.right] {
            let buffer = view.buffer();
            if buffer.char_count() != 0 {
                buffer.set_text("");
            }
        }
        self.panes.set_visible(true);
    }
    fn reuse_texts(&self, reuse: &Reuse, text: &Texts) -> bool {
        let current = self
            .fallback_texts
            .borrow()
            .as_ref()
            .is_some_and(|shown| Arc::ptr_eq(shown, &reuse.previous));
        let views = [&self.left, &self.right];
        let buffers = views.map(gtk::TextView::buffer);
        if !current || buffers.each_ref().map(gtk::TextBuffer::char_count) != reuse.character_counts
        {
            return false;
        }
        for (index, (view, buffer)) in views.into_iter().zip(buffers).enumerate() {
            let change = &reuse.changes[index];
            let mut start = buffer.iter_at_offset(change.old.start);
            if !change.old.is_empty() {
                buffer.delete(&mut start, &mut buffer.iter_at_offset(change.old.end));
            }
            if !change.new.is_empty() {
                let inserted = &text[index][change.new.clone()];
                if reuse.changed {
                    buffer.insert_with_tags(&mut start, inserted, &[&self.tags[index]]);
                } else {
                    buffer.insert(&mut start, inserted);
                }
            }
            buffer.place_cursor(&buffer.start_iter());
            for adjustment in view.hadjustment().into_iter().chain(view.vadjustment()) {
                adjustment.set_value(adjustment.lower());
            }
        }
        true
    }
    fn navigate(&self, direction: i32) {
        let blocks = self.blocks.borrow();
        if blocks.is_empty() {
            return;
        }
        let index =
            (self.position.get() as i32 + direction).rem_euclid(blocks.len() as i32) as usize;
        self.position.set(index);
        for view in [&self.left, &self.right] {
            view.scroll_to_iter(
                &mut view.buffer().iter_at_line(blocks[index]).unwrap(),
                0.,
                true,
                0.,
                0.1,
            );
        }
    }
}
pub(super) fn prepare(
    before: &str,
    after: &str,
    cancel: &Cancellation,
    previous: Option<Texts>,
) -> Result<Prepared, String> {
    prepare_display(before, after, cancel, false, previous)
}
fn prepare_display(
    before: &str,
    after: &str,
    cancel: &Cancellation,
    annotated: bool,
    previous: Option<Texts>,
) -> Result<Prepared, String> {
    let snapshot = |name: &str, text: &str| fastra_diff::TextSnapshot {
        document_id: name.into(),
        revision: 0,
        text: text.into(),
    };
    let comparison = match fastra_diff::Comparison::compare(
        snapshot("before", before),
        snapshot("after", after),
        0,
        fastra_diff::Options::default(),
        fastra_diff::Limits::default(),
        &fastra_diff::Cancellation::from_shared_flag(cancel.shared_flag()),
    ) {
        Ok(comparison) => comparison,
        // Die Vergleichsgrenze darf eine bisher vollständig darstellbare
        // Freigabe nicht abschaffen. Beide Originalseiten bleiben vollständig;
        // die Oberfläche benennt ausdrücklich die fehlende Zeilenzuordnung.
        Err(fastra_diff::Error::Limit(_)) => {
            if before.len().saturating_add(after.len()) > 32 * 1024 * 1024 {
                return Err("Complete text display exceeds 32 MiB".into());
            }
            let changed = before != after;
            let reuse = previous
                .filter(|previous| (previous[0] != previous[1]) == changed)
                .and_then(|previous| {
                    let changes = [
                        TextChange::between(&previous[0], before)?,
                        TextChange::between(&previous[1], after)?,
                    ];
                    let character_counts =
                        previous.each_ref().map(|text| text.chars().count() as i32);
                    Some(Reuse {
                        previous,
                        changes,
                        character_counts,
                        changed,
                    })
                });
            cancel.check().map_err(|e| e.to_string())?;
            return Ok(Prepared {
                annotated,
                fallback: true,
                text: Arc::new([before.into(), after.into()]),
                offsets: [0, 0],
                marks: if changed {
                    vec![[
                        (0, before.chars().count() as i32),
                        (0, after.chars().count() as i32),
                    ]]
                } else {
                    vec![]
                }
                .into_iter(),
                blocks: if changed { vec![0] } else { vec![] },
                reuse,
            });
        }
        Err(error) => return Err(error.to_string()),
    };
    // Normalisierte Vergleichsschlüssel dürfen unsichtbare Byteänderungen nicht
    // verdecken. Diese Fälle erhalten automatisch die vollständige Escape-Ansicht.
    if !annotated
        && comparison.rows().iter().any(|row| {
            row.terminators_differ
                || (row.kind == fastra_diff::RowKind::Unchanged
                    && row.left_line.zip(row.right_line).is_some_and(|(a, b)| {
                        comparison.content(true, a) != comparison.content(false, b)
                    }))
        })
    {
        let escaped = |input| {
            fastra_core::display::escaped_text(input, cancel, 16 * 1024 * 1024)
                .map_err(|error| error.to_string())
        };
        let mut result =
            prepare_display(&escaped(before)?, &escaped(after)?, cancel, true, previous)?;
        result.annotated = true;
        return Ok(result);
    }
    let mut text = [String::new(), String::new()];
    let mut offsets = [0i32; 2];
    let mut marks = Vec::new();
    for row in comparison.rows() {
        cancel.check().map_err(|e| e.to_string())?;
        let mut ranges = [(0, 0); 2];
        for (index, number) in [row.left_line, row.right_line].into_iter().enumerate() {
            let content = number.map_or_else(String::new, |n| {
                format!(
                    "{n:>5}  {}",
                    comparison.content(index == 0, n).unwrap_or_default()
                )
            });
            ranges[index].0 = offsets[index];
            offsets[index] += content.chars().count() as i32 + 1;
            text[index].push_str(&content);
            text[index].push('\n');
            ranges[index].1 = offsets[index];
        }
        if row.kind != fastra_diff::RowKind::Unchanged {
            marks.push(ranges);
        }
        if text.iter().map(String::len).sum::<usize>() > 32 * 1024 * 1024 {
            return Err("Complete diff display exceeds 32 MiB".into());
        }
    }
    let blocks = comparison
        .blocks()
        .iter()
        .map(|block| block.rows.start as i32)
        .collect();
    Ok(Prepared {
        annotated,
        fallback: false,
        text: Arc::new(text),
        offsets: [0, 0],
        marks: marks.into_iter(),
        blocks,
        reuse: None,
    })
}
impl TextChange {
    fn between(old: &str, new: &str) -> Option<Self> {
        // Größere Unterschiede bleiben im getakteten vollständigen Aufbau.
        const MAX_EDIT_BYTES: usize = 64 * 1024;
        if old.len().abs_diff(new.len()) > MAX_EDIT_BYTES {
            return None;
        }
        let (prefix, suffix) = crate::text_change::unchanged_edges(old, new);
        let old_end = old.len() - suffix;
        let new_end = new.len() - suffix;
        if (old_end - prefix).max(new_end - prefix) > MAX_EDIT_BYTES {
            return None;
        }
        let start = old[..prefix].chars().count() as i32;
        Some(Self {
            old: start..start + old[prefix..old_end].chars().count() as i32,
            new: prefix..new_end,
        })
    }
}
impl Prepared {
    pub fn step(&mut self, view: &View, lang: Language) -> bool {
        let reuse = self.reuse.take();
        // Der lokale sichtbare Zustand gehört zur Vorschauseite, auch solange
        // das ganze Freigabefenster noch verborgen ist.
        if !view.panes.get_visible() {
            if reuse.is_some_and(|reuse| view.reuse_texts(&reuse, &self.text)) {
                self.offsets = self.text.each_ref().map(String::len);
                self.marks = Vec::new().into_iter();
            } else {
                view.clear_texts();
            }
        }
        view.fallback.set(self.fallback);
        for (index, buffer) in [view.left.buffer(), view.right.buffer()].iter().enumerate() {
            if self.offsets[index] < self.text[index].len() {
                append_chunk(buffer, &self.text[index], &mut self.offsets[index]);
                return false;
            }
        }
        for _ in 0..96 {
            let Some(ranges) = self.marks.next() else {
                if self.fallback {
                    *view.fallback_texts.borrow_mut() = Some(self.text.clone());
                }
                *view.blocks.borrow_mut() = std::mem::take(&mut self.blocks);
                view.count.set_text(&format!(
                    "{} {}",
                    view.blocks.borrow().len(),
                    lang.text(
                        if view.blocks.borrow().len() == 1 {
                            "Unterschied"
                        } else {
                            "Unterschiede"
                        },
                        if view.blocks.borrow().len() == 1 {
                            "difference"
                        } else {
                            "differences"
                        }
                    )
                ));
                if self.fallback {
                    view.count.set_text(lang.text(
                        "Vollständige Texte · Zeilenzuordnung überschreitet die Vergleichsgrenze",
                        "Complete texts · line alignment exceeds the comparison budget",
                    ));
                }
                if self.annotated {
                    view.count.set_text(&format!(
                        "{} · {}",
                        lang.text(
                            "Exakte Unicode-/Zeilenendansicht; Marker werden nicht eingefügt",
                            "Exact Unicode/line-ending display; markers are not inserted"
                        ),
                        view.count.text()
                    ));
                }
                view.panes.set_visible(true);
                return true;
            };
            for (index, buffer) in [view.left.buffer(), view.right.buffer()].iter().enumerate() {
                let (start, end) = ranges[index];
                buffer.apply_tag(
                    &view.tags[index],
                    &buffer.iter_at_offset(start),
                    &buffer.iter_at_offset(end),
                );
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comparison_limit_retains_complete_review_pages() {
        let before = "cat\n".repeat(30_001);
        let after = "dog\n".repeat(30_001);
        let result = prepare(&before, &after, &Cancellation::default(), None).unwrap();
        assert!(result.fallback);
        assert_eq!(*result.text, [before, after]);
        assert_eq!(result.blocks, vec![0]);
        let many_lines = "x\n".repeat(fastra_diff::Limits::default().max_lines + 1);
        let unchanged = prepare(
            &many_lines,
            &many_lines,
            &Cancellation::default(),
            Some(result.text.clone()),
        )
        .unwrap();
        assert!(unchanged.fallback);
        assert!(unchanged.blocks.is_empty());
        assert_eq!(unchanged.marks.len(), 0);
        assert!(unchanged.reuse.is_none());
    }
    #[test]
    fn unchanged_fallback_reuses_edits_without_marks() {
        let cancel = Cancellation::default();
        let before = "x\n".repeat(fastra_diff::Limits::default().max_lines + 1);
        let after = before.replacen('x', "ä", 1);
        let unchanged = prepare(&before, &before, &cancel, None).unwrap();
        let updated = prepare(&after, &after, &cancel, Some(unchanged.text)).unwrap();
        assert!(updated.fallback);
        assert!(updated.marks.as_slice().is_empty());
        assert!(!updated.reuse.expect("reuse unchanged fallback").changed);
    }

    #[test]
    fn fallback_edit_uses_character_offsets_and_keeps_the_unchanged_text() {
        let before = "ä😀\r\n雪a\nEnd";
        let after = "ä😀\r\n霜\nEnd";
        let change = TextChange::between(before, after).unwrap();
        let mut reconstructed: Vec<_> = before.chars().collect();
        reconstructed.splice(
            change.old.start as usize..change.old.end as usize,
            after[change.new].chars(),
        );
        assert_eq!(reconstructed.into_iter().collect::<String>(), after);
        assert!(TextChange::between(&"x".repeat(65_537), &"y".repeat(65_537)).is_none());
    }
    #[test]
    fn aligned_insertions_unicode_and_no_source_mutation() {
        let cancel = Cancellation::default();
        let result = prepare("雪\nold\nend", "雪\nnew\nextra\nend", &cancel, None).unwrap();
        assert_eq!(result.text[0], "    1  雪\n    2  old\n\n    3  end\n");
        assert_eq!(
            result.text[1],
            "    1  雪\n    2  new\n    3  extra\n    4  end\n"
        );
        assert_eq!(result.blocks, vec![1]);
        for (before, after) in [
            ("é\nold", "e\u{301}\nnew"),
            ("x\r\ny", "x\ny"),
            ("foo\n", "foo"),
        ] {
            let exact = prepare(before, after, &cancel, None).unwrap();
            assert!(exact.annotated);
            assert!(!exact.blocks.is_empty());
            assert!(exact.text[0].contains('\\'));
        }
        cancel.cancel();
        assert!(prepare("a", "b", &cancel, None).is_err());
    }
}
