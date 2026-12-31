//! Line bookmarks: a per-file set of bookmarked lines persisted on the
//! workspace. Pure `meow-engine` logic (zero `gpui`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// A single bookmarked location: a file plus a 0-based line.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bookmark {
    pub path: PathBuf,
    pub line: usize,
}

/// A set of bookmarks, ordered by (path, line).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bookmarks {
    marks: BTreeSet<Bookmark>,
}

impl Bookmarks {
    /// Toggle a bookmark at `(path, line)`. Returns `true` if the bookmark is
    /// now set.
    pub fn toggle(&mut self, path: PathBuf, line: usize) -> bool {
        let mark = Bookmark { path, line };
        if self.marks.remove(&mark) {
            false
        } else {
            self.marks.insert(mark);
            true
        }
    }

    /// Remove all bookmarks for `path`.
    pub fn clear_for_file(&mut self, path: &Path) {
        self.marks.retain(|m| m.path != *path);
    }

    /// Clear every bookmark.
    pub fn clear_all(&mut self) {
        self.marks.clear();
    }

    /// Returns `true` if `(path, line)` is bookmarked.
    pub fn contains(&self, path: &Path, line: usize) -> bool {
        self.marks.contains(&Bookmark {
            path: path.to_path_buf(),
            line,
        })
    }

    /// All bookmarked lines for `path`, in ascending line order.
    pub fn lines_for_file(&self, path: &Path) -> Vec<usize> {
        self.marks
            .iter()
            .filter(|m| m.path == *path)
            .map(|m| m.line)
            .collect()
    }

    /// The next bookmarked line on `path` strictly after `line`, wrapping
    /// around to the first when none remain.
    pub fn next_on_file(&self, path: &Path, line: usize) -> Option<usize> {
        let lines = self.lines_for_file(path);
        if lines.is_empty() {
            return None;
        }
        lines
            .iter()
            .copied()
            .find(|&l| l > line)
            .or(lines.first().copied())
    }

    /// The previous bookmarked line on `path` strictly before `line`, wrapping
    /// around to the last when none remain.
    pub fn prev_on_file(&self, path: &Path, line: usize) -> Option<usize> {
        let lines = self.lines_for_file(path);
        if lines.is_empty() {
            return None;
        }
        lines
            .iter()
            .copied()
            .rev()
            .find(|&l| l < line)
            .or(lines.last().copied())
    }

    pub fn count(&self) -> usize {
        self.marks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(dead_code)]
    fn bm(path: &str, line: usize) -> Bookmark {
        Bookmark {
            path: PathBuf::from(path),
            line,
        }
    }
    #[test]
    fn toggle_adds_and_removes() {
        let mut marks = Bookmarks::default();
        assert!(marks.toggle(PathBuf::from("a.rs"), 5));
        assert!(!marks.toggle(PathBuf::from("a.rs"), 5));
        assert_eq!(marks.count(), 0);
    }

    #[test]
    fn next_and_prev_wrap_around() {
        let mut marks = Bookmarks::default();
        let path = PathBuf::from("a.rs");
        for l in [1, 5, 9] {
            marks.toggle(path.clone(), l);
        }
        assert_eq!(marks.next_on_file(&path, 5), Some(9));
        assert_eq!(marks.next_on_file(&path, 9), Some(1)); // wrap
        assert_eq!(marks.prev_on_file(&path, 5), Some(1));
        assert_eq!(marks.prev_on_file(&path, 1), Some(9)); // wrap
    }

    #[test]
    fn clear_for_file_removes_only_that_file() {
        let mut marks = Bookmarks::default();
        marks.toggle(PathBuf::from("a.rs"), 1);
        marks.toggle(PathBuf::from("b.rs"), 2);
        marks.clear_for_file(&PathBuf::from("a.rs"));
        assert!(!marks.contains(&PathBuf::from("a.rs"), 1));
        assert!(marks.contains(&PathBuf::from("b.rs"), 2));
    }
}
