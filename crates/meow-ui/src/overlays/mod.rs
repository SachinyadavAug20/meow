//! Core overlays: command bar (`:`), search bar (`/` / `?`), and the modal
//! backdrop primitive. File picker and find widget live in
//! [`crate::overlays::overlays_find`].

pub mod backdrop;
pub use backdrop::*;

pub mod goto_line_parser;
pub mod keybindings_match;
pub mod overlays_branches;
pub mod overlays_confirm;
pub mod overlays_confirm_dialogs;
pub mod overlays_ex_suggest;
pub mod overlays_find;
pub mod overlays_fuzzy;
pub mod overlays_git_hunk;
pub mod overlays_goto_line;
pub mod overlays_grep;
pub mod overlays_grep_preview;
pub mod overlays_grep_replace;
pub mod overlays_grep_rows;
pub mod overlays_grep_snippet;
pub mod overlays_hover;
pub mod overlays_inline_edit;
pub mod overlays_keybindings;
pub mod overlays_palette;
pub mod overlays_recent;
pub mod overlays_recent_projects;
pub mod overlays_replace;
pub mod overlays_save_as;
pub mod overlays_snippets;
pub mod overlays_symbols;
pub mod overlays_which_key;
pub mod overlays_ws_symbols;
pub mod ws_symbols_keys;
