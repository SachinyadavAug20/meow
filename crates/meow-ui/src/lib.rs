#[cfg(feature = "gpui")]
pub mod home_cat;
#[cfg(feature = "gpui")]
pub mod home_cat_paint;
#[cfg(feature = "gpui")]
pub mod home_screen;
#[cfg(feature = "gpui")]
pub mod home_screen_rows;
pub mod icons;
pub mod keymap;

#[cfg(feature = "gpui")]
pub mod view;
#[cfg(feature = "gpui")]
pub mod view_actions;
#[cfg(feature = "gpui")]
pub mod view_input;

#[cfg(feature = "gpui")]
pub mod breadcrumb;
#[cfg(feature = "gpui")]
pub mod canvas;
#[cfg(feature = "gpui")]
pub mod canvas_painting;
#[cfg(feature = "gpui")]
pub mod canvas_text;
#[cfg(feature = "gpui")]
pub mod overlays;
#[cfg(feature = "gpui")]
pub mod overlays_grep;
#[cfg(feature = "gpui")]
pub mod sidebar;
#[cfg(feature = "gpui")]
pub mod status_bar;
#[cfg(feature = "gpui")]
pub mod tab_bar;
#[cfg(feature = "gpui")]
pub mod theme;
#[cfg(feature = "gpui")]
pub mod view_render;

pub use keymap::to_key_input;
#[cfg(feature = "gpui")]
pub use view::EditorView;
pub type KeyInputView = keymap::KeyInputView;
