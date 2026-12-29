//! Project-wide search & replace planner — pure engine logic, zero GUI.
//!
//! Plans a multi-file search/replace without touching the filesystem for
//! writes until `execute()` is called. Supports literal, whole-word, and
//! regex matching with optional match-case, plus include/exclude glob filters
//! and `.gitignore` awareness.
//!
//! All file I/O is side-effecting and isolated in this module; callers own
//! scheduling and error presentation.

pub mod glob;
pub mod matcher;
pub mod planner;

pub use glob::GlobFilter;
pub use matcher::{CaseSensitivity, MatchMode, MatchSpan, Matcher};
pub use planner::{FileMatch, ReplacePlan, SearchError, SearchPlan, replace_file, search};
