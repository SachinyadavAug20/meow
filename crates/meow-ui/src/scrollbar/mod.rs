//! Editor scrollbar with an overview ruler.
//!
//! The vertical scrollbar track renders thin `2px` overview-ruler tick marks
//! (LSP errors/warnings, find matches, cursor line) alongside a draggable
//! thumb, matching VS Code / Zed. All geometry is pure and unit-tested.

#[cfg(feature = "gpui")]
pub mod overview_ruler;
#[cfg(feature = "gpui")]
pub mod ticks;
#[cfg(feature = "gpui")]
pub mod track;

pub use overview_ruler::*;
pub(crate) use ticks::build_overview_ticks;
pub(crate) use track::render_overview_scrollbar;
