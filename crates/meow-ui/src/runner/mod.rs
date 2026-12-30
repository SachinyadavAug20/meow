//! Runner submodules.
//!
//! Holds runner-related UI logic that does not fit in the top-level
//! `runner_state.rs` / `runner_panel.rs` files (kept under the 300 LOC cap).

pub mod ansi;
pub mod link_parser;
pub mod tasks_panel;
