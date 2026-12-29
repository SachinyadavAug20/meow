//! Project Search & Replace UI module.
//!
//! Wires `meow_engine::project_search` into the Search sidebar panel
//! (`Ctrl+Shift+F` / `Ctrl+Shift+H`).

#[cfg(feature = "gpui")]
pub mod keys;
#[cfg(feature = "gpui")]
pub mod results;
#[cfg(feature = "gpui")]
pub mod state;
#[cfg(feature = "gpui")]
pub mod view;
