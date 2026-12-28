//! Pure data model for editor themes.
//!
//! Every color is an RGB `u32` hex token plus metadata. No `gpui` (or any GUI)
//! dependency lives here — this crate stays pure. `meow-ui` converts these
//! tokens to `gpui::Rgba`/`gpui::Hsla` at paint time.

use serde::{Deserialize, Serialize};

mod presets_corporate;
mod presets_dark;
mod presets_dark_extended;
mod presets_light;

/// Dark versus light. Used to pick the default theme and to render the
/// "Dark / Light" category pill in the Theme Picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeKind {
    #[default]
    Dark,
    Light,
}

/// One complete theme: semantic tokens, metadata, and font preferences.
///
/// All color fields are `u32` RGB hex values (e.g. `0x1e1e2e`). `meow-ui`
/// owns the `gpui` conversion, so this struct can be serialized to/from
/// `~/.config/meow/themes/*.toml` and workspace `.meow/themes/*.toml` without
/// touching the UI crate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeDef {
    /// Machine-friendly kebab-case id, e.g. `"catppuccin-mocha"`. Must be
    /// unique among registered themes.
    pub id: String,
    /// Human-readable display title, e.g. `"Catppuccin Mocha"`.
    pub name: String,
    /// `Dark` or `Light` — drives the category pill and auto-detection.
    pub kind: ThemeKind,
    /// Short description shown in the Theme Picker.
    pub description: String,
    /// ---------- Surfaces ----------
    /// Outermost window / root surface.
    pub bg_app: u32,
    /// Explorer sidebar surface.
    pub bg_panel: u32,
    /// Left 44px activity icon rail.
    pub bg_rail: u32,
    /// Secondary sidebar surface (when distinct from panel).
    pub bg_sidebar: u32,
    /// Elevated surface (modals, command card, active tab pill).
    pub bg_elevated: u32,
    /// Hover state surface.
    pub bg_hover: u32,
    /// Active/pressed state surface.
    pub bg_active: u32,
    /// Selected text / row background.
    pub bg_selection: u32,
    /// Cursor-line highlight.
    pub bg_cursor_line: u32,
    /// Search match highlight background.
    #[serde(default)]
    pub bg_search_match: u32,
    /// Diff added-line background tint.
    #[serde(default)]
    pub diff_add_bg: u32,
    /// Diff removed-line background tint.
    #[serde(default)]
    pub diff_del_bg: u32,
    /// ---------- Borders ----------
    pub border_subtle: u32, // crisp 1px panel hairline
    pub border_active: u32, // focused panel / modal border
    pub indent_guide: u32,  // subtle indent-guide hairline
    /// ---------- Text ----------
    pub fg_primary: u32, // body text
    pub fg_secondary: u32,  // supporting / secondary text
    pub fg_muted: u32,      // metadata / disabled text
    pub fg_line_number: u32, // inactive line numbers
    pub fg_line_number_active: u32, // active line number
    /// ---------- Accents & UI ----------
    pub accent: u32, // brand accent (one hue)
    pub cursor: u32,        // text cursor
    pub cursor_text: u32,   // text inside the cursor block
    pub mode_normal: u32,
    pub mode_insert: u32,
    pub mode_visual: u32,
    pub mode_command: u32,
    pub status_git: u32,
    pub error: u32,
    pub warning: u32,
    pub success: u32,
    /// ---------- Syntax palette ----------
    pub syn_keyword: u32,
    pub syn_string: u32,
    pub syn_comment: u32,
    pub syn_function: u32,
    pub syn_type: u32,
    pub syn_number: u32,
    pub syn_operator: u32,
    pub syn_variable: u32,
    pub syn_constant: u32,
    pub syn_punctuation: u32,
    pub syn_attribute: u32,
    /// ---------- Fonts ----------
    pub code_font: String,
    pub ui_font: String,
}

impl ThemeDef {
    /// Resolve a theme by id from a list, returning `None` if unknown.
    pub fn find_by_id<'a>(themes: &'a [ThemeDef], id: &str) -> Option<&'a ThemeDef> {
        themes.iter().find(|t| t.id == id)
    }
}

/// Built-in theme registry. Returns all curated themes.
///
/// `main.rs` selects `meow-corporate-dark` as the signature default theme,
/// falling back to the first preset if it is missing.
pub fn all_presets() -> Vec<ThemeDef> {
    let mut themes = Vec::new();
    // Meow Midnight first (signature default).
    themes.extend(
        presets_dark::all()
            .into_iter()
            .filter(|t| t.id == "meow-midnight"),
    );
    // Then the rest of the dark themes (excluding Meow Midnight, already added).
    themes.extend(
        presets_dark::all()
            .into_iter()
            .filter(|t| t.id != "meow-midnight"),
    );
    themes.extend(presets_dark_extended::all());
    themes.extend(presets_light::all());
    themes.extend(presets_corporate::all());
    themes
}

pub use presets_corporate::all as presets_corporate_all;
pub use presets_dark::all as presets_dark_all;
pub use presets_dark_extended::all as presets_dark_extended_all;
pub use presets_light::all as presets_light_all;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corporate_themes_are_registered() {
        let themes = all_presets();
        assert!(themes.iter().any(|t| t.id == "meow-corporate-dark"));
        assert!(themes.iter().any(|t| t.id == "meow-corporate-light"));
        let dark = themes
            .iter()
            .find(|t| t.id == "meow-corporate-dark")
            .expect("meow-corporate-dark registered");
        assert_eq!(dark.kind, ThemeKind::Dark);
        let light = themes
            .iter()
            .find(|t| t.id == "meow-corporate-light")
            .expect("meow-corporate-light registered");
        assert_eq!(light.kind, ThemeKind::Light);
    }

    #[test]
    fn theme_ids_are_unique() {
        let themes = all_presets();
        let mut ids: Vec<&str> = themes.iter().map(|t| t.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), themes.len(), "duplicate theme id detected");
    }
}
