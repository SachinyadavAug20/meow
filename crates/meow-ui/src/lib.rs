pub mod keymap;

#[cfg(feature = "gpui")]
pub mod canvas;
#[cfg(feature = "gpui")]
pub mod canvas_painting;
#[cfg(feature = "gpui")]
pub mod overlays;
#[cfg(feature = "gpui")]
pub mod sidebar;
#[cfg(feature = "gpui")]
pub mod status_bar;
#[cfg(feature = "gpui")]
pub mod tab_bar;
#[cfg(feature = "gpui")]
pub mod theme;
#[cfg(feature = "gpui")]
pub mod view;

pub use keymap::to_key_input;
#[cfg(feature = "gpui")]
pub use view::EditorView;
pub type KeyInputView = keymap::KeyInputView;
