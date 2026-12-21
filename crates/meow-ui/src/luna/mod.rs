//! `meow-luna` GPUI UI: right-side dock panel, message stream, and composer.
//!
//! Depends on `meow-core` (data model) + `meow-engine` (LunaEngine) + `gpui`.
//! Mirrors meow's exact design language: Midnight surfaces, Mint `#A6F0C6`
//! accent, Off-white `#F1F4F8` foreground, 1px `border_subtle`, 10px panels.

pub mod composer;
pub mod composer_input;
pub mod dock;
pub mod dock_header;
pub mod dock_settings;
pub mod message;

pub(crate) use dock::{render_luna_dock, toggle_luna};
