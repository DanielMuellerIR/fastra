use crate::{ChangeKind, Status};
use std::collections::{HashMap, HashSet};

/// Reduzierter Git-Zustand einer Datei oder eines Ordners im Projekt-Dateibaum
/// (gleiche Semantik und Priorität wie `GitFileState` auf macOS).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TreeGitState {
    Modified,
    Added,
    Deleted,
    Untracked,
    Renamed,
    Conflicted,
}

impl TreeGitState {
    /// Vorrang bei Ordner-Rollups: schwerwiegendere Zustände (Konflikt,
    /// gelöscht, geändert) überdecken unkritischere (hinzugefügt, unversioniert).
    pub fn folder_priority(self) -> u8 {
        match self {
            Self::Conflicted => 5,
            Self::Deleted => 4,
            Self::Modified | Self::Renamed => 3,
            Self::Added => 2,
            Self::Untracked => 1,
        }
    }

    /// Einbuchstabiges Kürzel rechts an Datei-Zeilen im Dateibaum.
    pub fn badge(self) -> &'static str {
        match self {
            Self::Modified => "M",
            Self::Added => "A",
            Self::Deleted => "D",
            Self::Untracked => "U",
            Self::Renamed => "R",
            Self::Conflicted => "!",
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Self::Modified => "git-modified",
            Self::Added => "git-added",
            Self::Deleted => "git-deleted",
            Self::Untracked => "git-untracked",
            Self::Renamed => "git-renamed",
            Self::Conflicted => "git-conflicted",
        }
    }
}

/// Visuelle Darstellungsrolle einer Zeile im Projekt-Dateibaum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeGitRowStyle {
    /// Getrackte bzw. reguläre Datei/Ordner (oder kein Git-Repository) → Primärtext.
    Normal,
    /// Von `.gitignore` (oder `.git`-Metadaten) erfasst → gedämpftes Grau.
    Ignored,
    /// Geänderter/unversionierter Eintrag bzw. Ordner mit solchen Kindern → Git-Farbe.
    State(TreeGitState),
}

impl TreeGitRowStyle {
    pub fn git_state(self) -> Option<TreeGitState> {
        match self {
            Self::State(state) => Some(state),
            Self::Normal | Self::Ignored => None,
        }
    }

    pub fn is_ignored(self) -> bool {
        matches!(self, Self::Ignored)
    }
}

/// `.git` und sein Inhalt werden von `check-ignore` nicht gemeldet, sollen bei
/// eingeblendeten versteckten Dateien aber wie ignorierte Metadaten wirken.
pub fn is_git_metadata_path(relative: &[u8]) -> bool {
    relative == b".git" || relative.starts_with(b".git/")
}

/// Kodiert repo-relative Pfade NUL-getrennt mit `./`-Präfix (schützt führende `:`).
pub(crate) fn encode_check_ignore_input(relative_paths: &[Vec<u8>]) -> Vec<u8> {
    let mut input = Vec::new();
    for path in relative_paths {
        if path.is_empty() || path.contains(&0) || is_git_metadata_path(path) {
            continue;
        }
        input.extend_from_slice(b"./");
        input.extend_from_slice(path);
        input.push(0);
    }
    input
}

/// Parst die NUL-getrennte Ausgabe von `git check-ignore --stdin -z`.
pub(crate) fn parse_check_ignore_output(output: &[u8]) -> HashSet<Vec<u8>> {
    let mut ignored = HashSet::new();
    for record in output.split(|b| *b == 0) {
        if record.is_empty() {
            continue;
        }
        let path = record.strip_prefix(b"./").unwrap_or(record);
        let path = path.strip_suffix(b"/").unwrap_or(path);
        if !path.is_empty() {
            ignored.insert(path.to_vec());
        }
    }
    ignored
}

fn state_from_xy(xy: [u8; 2]) -> TreeGitState {
    let [x, y] = xy;
    if x == b'?' && y == b'?' {
        return TreeGitState::Untracked;
    }
    if x == b'U' || y == b'U' || (x == b'D' && y == b'D') || (x == b'A' && y == b'A') {
        return TreeGitState::Conflicted;
    }
    if x == b'R' || y == b'R' {
        return TreeGitState::Renamed;
    }
    if x == b'A' {
        return TreeGitState::Added;
    }
    if x == b'D' || y == b'D' {
        return TreeGitState::Deleted;
    }
    TreeGitState::Modified
}

/// Vorberechneter Datei- und Ordner-Index aus `git status --porcelain=v2`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TreeGitIndex {
    file_states: HashMap<Vec<u8>, TreeGitState>,
    folder_states: HashMap<Vec<u8>, TreeGitState>,
    untracked_dirs: HashSet<Vec<u8>>,
}

impl TreeGitIndex {
    pub fn from_status(status: &Status) -> Self {
        let mut index = Self::default();
        for change in &status.changes {
            let path = change.path.bytes();
            match change.kind {
                ChangeKind::Ignored => continue,
                ChangeKind::UntrackedDirectory => {
                    index.untracked_dirs.insert(path.to_vec());
                    index.record_folder(path, TreeGitState::Untracked);
                    index.record_ancestors(path, TreeGitState::Untracked);
                }
                ChangeKind::Untracked => {
                    index.file_states.insert(path.to_vec(), TreeGitState::Untracked);
                    index.record_ancestors(path, TreeGitState::Untracked);
                }
                ChangeKind::Unmerged => {
                    index.file_states.insert(path.to_vec(), TreeGitState::Conflicted);
                    index.record_ancestors(path, TreeGitState::Conflicted);
                }
                ChangeKind::Ordinary | ChangeKind::RenameOrCopy { .. } => {
                    let state = state_from_xy(change.xy);
                    index.file_states.insert(path.to_vec(), state);
                    index.record_ancestors(path, state);
                }
            }
        }
        index
    }

    fn record_folder(&mut self, folder: &[u8], state: TreeGitState) {
        if folder.is_empty() {
            return;
        }
        if let Some(existing) = self.folder_states.get(folder) {
            if existing.folder_priority() >= state.folder_priority() {
                return;
            }
        }
        self.folder_states.insert(folder.to_vec(), state);
    }

    fn record_ancestors(&mut self, path: &[u8], state: TreeGitState) {
        let mut current = path;
        while let Some(slash) = current.iter().rposition(|b| *b == b'/') {
            current = &current[..slash];
            if current.is_empty() {
                break;
            }
            self.record_folder(current, state);
        }
    }

    fn has_untracked_ancestor(&self, relative: &[u8]) -> bool {
        if self.untracked_dirs.is_empty() {
            return false;
        }
        let mut current = relative;
        while let Some(slash) = current.iter().rposition(|b| *b == b'/') {
            current = &current[..slash];
            if current.is_empty() {
                break;
            }
            if self.untracked_dirs.contains(current) {
                return true;
            }
        }
        false
    }

    pub fn file_state(&self, relative: &[u8], is_ignored: bool) -> Option<TreeGitState> {
        let normalized = relative.strip_suffix(b"/").unwrap_or(relative);
        if normalized.is_empty() {
            return None;
        }
        if let Some(state) = self.file_states.get(normalized) {
            return Some(*state);
        }
        if !is_ignored && self.has_untracked_ancestor(normalized) {
            return Some(TreeGitState::Untracked);
        }
        None
    }

    pub fn folder_state(&self, relative: &[u8], is_ignored: bool) -> Option<TreeGitState> {
        let normalized = relative.strip_suffix(b"/").unwrap_or(relative);
        if normalized.is_empty() {
            return None;
        }
        // Direkter Treffer in `file_states` erfasst auch geänderte Submodule (Gitlinks).
        let best = match (
            self.folder_states.get(normalized).copied(),
            self.file_states.get(normalized).copied(),
        ) {
            (Some(a), Some(b)) => Some(if a.folder_priority() >= b.folder_priority() { a } else { b }),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        if best.is_some() {
            return best;
        }
        if !is_ignored && self.has_untracked_ancestor(normalized) {
            return Some(TreeGitState::Untracked);
        }
        None
    }

    pub fn row_style(
        &self,
        relative: &[u8],
        is_directory: bool,
        is_ignored: bool,
    ) -> TreeGitRowStyle {
        let effectively_ignored = is_ignored || is_git_metadata_path(relative);
        if is_directory {
            if let Some(state) = self.folder_state(relative, effectively_ignored) {
                return TreeGitRowStyle::State(state);
            }
            return if effectively_ignored {
                TreeGitRowStyle::Ignored
            } else {
                TreeGitRowStyle::Normal
            };
        }
        if let Some(state) = self.file_state(relative, effectively_ignored) {
            return TreeGitRowStyle::State(state);
        }
        if effectively_ignored {
            TreeGitRowStyle::Ignored
        } else {
            TreeGitRowStyle::Normal
        }
    }
}
