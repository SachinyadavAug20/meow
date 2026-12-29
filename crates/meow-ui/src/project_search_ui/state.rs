//! Project Search & Replace UI state.
//!
//! Pure presentation state for the Search sidebar panel (`Ctrl+Shift+F` /
//! `Ctrl+Shift+H`). The heavy scanning is done by `meow_engine::project_search`
//! off the UI thread; this struct only owns the user's inputs, the last plan,
//! and any error to display.

use meow_engine::project_search::{CaseSensitivity, MatchMode, ReplacePlan};
use std::path::PathBuf;

/// Presentation state for the Project Search & Replace panel.
#[derive(Debug, Clone, Default)]
pub struct ProjectSearchState {
    /// Whether the search panel is currently open.
    pub open: bool,
    /// Whether the replace row is expanded (`Ctrl+Shift+H`).
    pub replace_open: bool,
    /// Search query.
    pub query: String,
    /// Replace text (only meaningful when `replace_open`).
    pub replace: String,
    /// Match case.
    pub case_sensitive: bool,
    /// Whole-word matching.
    pub whole_word: bool,
    /// Regex matching.
    pub regex: bool,
    /// Include glob patterns (newline or comma separated).
    pub include: String,
    /// Exclude glob patterns.
    pub exclude: String,
    /// Last search plan (empty until a search runs).
    pub results: ReplacePlan,
    /// Error message for an invalid regex/glob, shown inline.
    pub error: Option<String>,
    /// Whether the Replace input has focus.
    pub replace_focused: bool,
    /// Whether the include/exclude globs sections are expanded.
    pub expand_globs: bool,
    /// Debounce generation for in-flight async searches.
    pub search_generation: u64,
    /// Whether a search task is currently in flight.
    pub is_searching: bool,
    /// Index of the currently highlighted file result (for keyboard nav).
    pub selected_file: usize,
    /// Root path being searched (for display / jump base).
    pub root: PathBuf,
}

impl ProjectSearchState {
    /// The effective `MatchMode` for the current toggle configuration.
    pub fn mode(&self) -> MatchMode {
        if self.regex {
            MatchMode::Regex
        } else if self.whole_word {
            MatchMode::WholeWord
        } else {
            MatchMode::Literal
        }
    }

    /// The effective `CaseSensitivity`.
    pub fn case(&self) -> CaseSensitivity {
        if self.case_sensitive {
            CaseSensitivity::Sensitive
        } else {
            CaseSensitivity::Insensitive
        }
    }

    /// Total matches across all result files.
    pub fn total_matches(&self) -> usize {
        self.results.total_replacements
    }

    /// Number of files with at least one match.
    pub fn total_files(&self) -> usize {
        self.results.total_files
    }
}
