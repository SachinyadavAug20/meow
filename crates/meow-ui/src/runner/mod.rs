//! Runner submodules.
//!
//! Holds runner-related UI logic that does not fit in the top-level
//! `runner_state.rs` / `runner_panel.rs` files (kept under the 300 LOC cap).

pub mod ansi;
pub mod link_parser;
#[cfg(test)]
mod link_parser_tests;
pub mod runner_tab;
pub mod tab_strip;
pub mod tasks_panel;
