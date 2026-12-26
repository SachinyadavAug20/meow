use meow_core::{Mode, TokenKind};

use super::Theme;

impl Theme {
    /// Apply optional accent / cursor / selection hex overrides on top of the
    /// current theme (from `[theme.overrides]` in config).
    pub fn apply_overrides(
        &mut self,
        accent: Option<u32>,
        cursor: Option<u32>,
        selection: Option<u32>,
    ) {
        if let Some(a) = accent {
            self.accent = a;
            self.border_active = a;
            self.border_focus = a;
            self.match_bracket = a;
            self.row_selected_accent = a;
            self.prompt_input = a;
            self.tab_dirty = a;
        }
        if let Some(c) = cursor {
            self.cursor = c;
        }
        if let Some(s) = selection {
            self.bg_selection = s;
            self.row_selected_bg = s;
        }
    }

    pub fn mode_color(&self, mode: Mode) -> u32 {
        match mode {
            Mode::Normal => self.mode_normal,
            Mode::Insert => self.mode_insert,
            Mode::Visual | Mode::VisualLine => self.mode_visual,
            Mode::Command | Mode::Search { .. } => self.mode_command,
            Mode::Replace => self.mode_replace,
            Mode::FilePicker | Mode::FileExplorer | Mode::LiveGrep => self.mode_command,
        }
    }

    pub fn as_rgba(&self, color: u32) -> gpui::Rgba {
        gpui::rgb(color)
    }

    /// WCAG relative luminance of the canvas surface (`bg_editor`).
    ///
    /// Above [`LIGHT_LUMINANCE_THRESHOLD`] the theme is a light theme (GitHub
    /// Light, Solarized Light, …); below it the theme is dark (Meow Midnight,
    /// Catppuccin Mocha, …). Drives every theme-aware brand/chrome decision
    /// (cat logo variant, accent ink, …).
    pub fn is_light(&self) -> bool {
        relative_luminance(self.bg_editor) > LIGHT_LUMINANCE_THRESHOLD
    }

    /// Ink to paint on a solid `theme.accent` fill.
    ///
    /// Picks whichever of near-black `#10131B` / pure white `#FFFFFF` has the
    /// higher WCAG contrast ratio against the accent, so bright accents (Meow
    /// Mint `#A6F0C6`, Dracula purple, Nord frost) get dark ink while deep
    /// accents (GitHub Light blue `#0969DA`, Solarized blue) get white ink.
    pub fn accent_fg(&self) -> u32 {
        const DARK_INK: u32 = 0x10131B;
        const LIGHT_INK: u32 = 0xFFFF_FFFF;
        if contrast_ratio(self.accent, DARK_INK) >= contrast_ratio(self.accent, LIGHT_INK) {
            DARK_INK
        } else {
            LIGHT_INK
        }
    }

    /// Muted ink to paint secondary metadata on a solid `theme.accent` fill.
    pub fn accent_fg_muted(&self) -> gpui::Rgba {
        let c = self.accent_fg();
        gpui::Rgba {
            r: ((c >> 16) & 0xff) as f32 / 255.0,
            g: ((c >> 8) & 0xff) as f32 / 255.0,
            b: (c & 0xff) as f32 / 255.0,
            a: 0.78,
        }
    }

    /// Accent color at ~15% alpha for soft fills (hover states, glow, pill
    /// accents). Same hue as `accent`, only lightness/alpha differs.
    pub fn accent_soft(&self) -> gpui::Rgba {
        let c = self.accent;
        gpui::Rgba {
            r: ((c >> 16) & 0xff) as f32 / 255.0,
            g: ((c >> 8) & 0xff) as f32 / 255.0,
            b: (c & 0xff) as f32 / 255.0,
            a: 0.15,
        }
    }

    /// Mode pill background: low-alpha tint of the mode color so the pill reads
    /// as a soft chip rather than a harsh solid neon block.
    pub fn mode_pill_bg(&self, mode_color: u32) -> gpui::Rgba {
        gpui::Rgba {
            r: ((mode_color >> 16) & 0xff) as f32 / 255.0,
            g: ((mode_color >> 8) & 0xff) as f32 / 255.0,
            b: (mode_color & 0xff) as f32 / 255.0,
            a: 0.18,
        }
    }

    /// Returns the subtle color dot for a file based on its extension/language.
    pub fn file_dot_color(&self, path: &std::path::Path) -> u32 {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        match ext {
            "rs" => self.error,
            "toml" | "json" | "yaml" | "yml" => self.warning,
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => self.accent,
            "py" => self.success,
            "go" => 0x7dcfff,
            "md" | "markdown" => self.mode_visual,
            "sh" | "bash" | "zsh" | "fish" => 0x73daca,
            _ => self.fg_muted,
        }
    }

    /// Return the syntax color for a `TokenKind` from this theme's `syn_*`
    /// tokens, so every theme renders authentic syntax highlighting.
    pub fn syntax_color(&self, kind: TokenKind) -> u32 {
        match kind {
            TokenKind::Plain => self.foreground,
            TokenKind::Keyword => self.syn_keyword,
            TokenKind::Type => self.syn_type,
            TokenKind::Function => self.syn_function,
            TokenKind::String => self.syn_string,
            TokenKind::Number => self.syn_number,
            TokenKind::Comment => self.syn_comment,
            TokenKind::Operator => self.syn_operator,
            TokenKind::Punctuation => self.syn_punctuation,
            TokenKind::Property => self.syn_variable,
            TokenKind::Macro => self.syn_attribute,
            TokenKind::Constant => self.syn_constant,
            TokenKind::Heading => self.syn_function,
            TokenKind::Section => self.syn_keyword,
        }
    }
}

/// Relative luminance above which a surface counts as "light" (WCAG).
/// Pure white is `1.0`, Meow Midnight `#10131B` is ~`0.007`.
const LIGHT_LUMINANCE_THRESHOLD: f64 = 0.40;

/// WCAG relative luminance of an sRGB hex color (`0xRRGGBB`).
///
/// Channels are linearized per the WCAG 2.1 definition, then combined with the
/// standard luminance coefficients.
pub(crate) fn relative_luminance(color: u32) -> f64 {
    let linear = |shift: u32| -> f64 {
        let c = ((color >> shift) & 0xff) as f64 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
}

/// WCAG contrast ratio (1.0 … 21.0) between two sRGB hex colors.
pub(crate) fn contrast_ratio(a: u32, b: u32) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use meow_core::TokenKind;

    fn test_theme() -> Theme {
        Theme {
            foreground: 0xC0CAF5,
            syn_keyword: 0xFF0000,
            syn_string: 0x00FF00,
            syn_comment: 0x0000FF,
            syn_function: 0xFFFF00,
            syn_type: 0xFF00FF,
            syn_number: 0x00FFFF,
            syn_operator: 0xFFA500,
            syn_punctuation: 0x808080,
            syn_variable: 0xFFB6C1,
            syn_constant: 0x98FB98,
            syn_attribute: 0xDDA0DD,
            ..Theme::default()
        }
    }

    #[test]
    fn syntax_color_maps_each_token_kind_to_a_syn_token() {
        let theme = test_theme();
        assert_eq!(theme.syntax_color(TokenKind::Plain), theme.foreground);
        assert_eq!(theme.syntax_color(TokenKind::Keyword), theme.syn_keyword);
        assert_eq!(theme.syntax_color(TokenKind::String), theme.syn_string);
        assert_eq!(theme.syntax_color(TokenKind::Comment), theme.syn_comment);
        assert_eq!(theme.syntax_color(TokenKind::Function), theme.syn_function);
        assert_ne!(
            theme.syntax_color(TokenKind::Keyword),
            theme.syntax_color(TokenKind::String)
        );
    }

    /// Regression: `accent_fg` must pick dark ink on bright accents and white
    /// ink on deep accents, so every solid-accent fill stays legible in both
    /// dark and light themes.
    #[test]
    fn accent_fg_picks_dark_ink_for_bright_accents_and_white_for_deep_accents() {
        // Meow Mint — bright accent, dark ink wins.
        let theme = Theme {
            accent: 0xA6F0C6,
            ..Default::default()
        };
        assert_eq!(theme.accent_fg(), 0x10131B);

        // GitHub Light blue — deep accent, white ink wins.
        let theme = Theme {
            accent: 0x0969DA,
            ..Default::default()
        };
        assert_eq!(theme.accent_fg(), 0xFFFF_FFFF);

        // Solarized blue #268BD2 has luminance ~0.235 (above the ~0.179
        // crossover point), so dark ink actually has higher contrast —
        // verifying the helper follows WCAG math, not assumptions.
        let theme = Theme {
            accent: 0x268BD2,
            ..Default::default()
        };
        assert_eq!(theme.accent_fg(), 0x10131B);
    }

    /// Regression: `is_light` must classify the built-in light presets as
    /// light and the default dark preset as dark.
    #[test]
    fn is_light_classifies_light_and_dark_presets() {
        let presets = meow_core::theme::all_presets();
        let github_light = presets
            .iter()
            .find(|p| p.id == "github-light")
            .expect("github-light preset exists");
        let solarized_light = presets
            .iter()
            .find(|p| p.id == "solarized-light")
            .expect("solarized-light preset exists");

        assert!(Theme::from_def(github_light).is_light());
        assert!(Theme::from_def(solarized_light).is_light());
        assert!(!Theme::default().is_light(), "default preset is dark");
    }
}
