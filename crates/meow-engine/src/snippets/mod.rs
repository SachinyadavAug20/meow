//! Tab-stop snippet engine for `meow-engine`.
//!
//! Pure-Rust parsing of snippet tab stops (`$1`, `${1:placeholder}`, `$0`,
//! escaped `\$`) into expanded text + ordered stop byte/char ranges. Zero GUI
//! dependencies — callers (meow-ui) own rendering and insertion.

pub mod tab_stops;

pub use tab_stops::{SnippetTemplate, TabStop, parse_tab_stops};
