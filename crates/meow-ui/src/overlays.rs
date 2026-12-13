use gpui::{IntoElement, Styled, div, px};

/// Command/search bar (`:` / `/`) and fuzzy file picker (`<Space>ff`) overlays.
///
/// These are rendered on top of the editor when the vim mode is `Command`,
/// `Search`, or `FilePicker`. The actual input text lives in the vim engine
/// (`command_buf` / `search_buf`) and is surfaced here.
pub fn render_overlays() -> impl IntoElement {
    // Placeholder: overlays are not yet painted as a separate layer.
    // The command/search input is reflected in the status bar instead.
    div().px(px(12.0))
}
