//! Theme-related Command Palette command handlers.
//!
//! Extracted from `view_palette_actions.rs` to stay under the 300 LOC cap.

use crate::view::EditorView;
use gpui::Context;

impl EditorView {
    /// Handle theme-related palette commands.
    pub(crate) fn palette_execute_theme(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        match id {
            id if id.starts_with("theme.accent.") => {
                let accent_name = id.strip_prefix("theme.accent.").unwrap();
                let accent = match accent_name {
                    "default" => None,
                    "blue" => Some(0x0969da),
                    "lavender" => Some(0x8250df),
                    "mauve" => Some(0xc4a7e7),
                    "green" => Some(0x1a7f37),
                    "peach" => Some(0xe0af68),
                    "pink" => Some(0xf7768e),
                    "teal" => Some(0x2a9d8f),
                    _ => None,
                };
                if let Some(a) = accent {
                    self.theme_engine
                        .apply_overrides(crate::theme::ThemeOverrides {
                            accent: Some(a),
                            cursor: None,
                            selection: None,
                        });
                } else {
                    self.theme_engine
                        .apply_overrides(crate::theme::ThemeOverrides {
                            accent: None,
                            cursor: None,
                            selection: None,
                        });
                }
                self.theme = self.theme_engine.current_theme().clone();
                cx.notify();
                true
            }
            id if id.starts_with("theme.") => {
                let theme_id = id.strip_prefix("theme.").unwrap();
                if theme_id == "auto" {
                    let kind = if self.theme_engine.system_is_light {
                        meow_core::theme::ThemeKind::Light
                    } else {
                        meow_core::theme::ThemeKind::Dark
                    };
                    self.theme_engine.switch_to_kind(kind);
                } else {
                    self.theme_engine.switch(theme_id);
                }
                self.theme = self.theme_engine.current_theme().clone();
                cx.notify();
                true
            }
            _ => false,
        }
    }
}
