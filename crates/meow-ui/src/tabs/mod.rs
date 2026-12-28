//! Tab-bar modules: tab strip rendering, per-tab layout, close slots, and
//! duplicate-basename disambiguation.

#[cfg(feature = "gpui")]
pub mod tab_bar;
#[cfg(feature = "gpui")]
pub mod tab_bar_right_slot;
#[cfg(feature = "gpui")]
pub mod tab_context_menu;
pub mod tab_disambiguation;
#[cfg(feature = "gpui")]
pub mod tab_label;
