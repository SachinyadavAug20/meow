#[derive(Clone)]
pub struct Theme {
    pub background: u32,
    pub foreground: u32,
    pub cursor: u32,
    pub selection: u32,
    pub sidebar_bg: u32,
    pub sidebar_fg: u32,
    pub border: u32,
    pub active_line: u32,
    pub gutter_bg: u32,
    pub gutter_fg: u32,
    pub gutter_active: u32,
    pub search_match: u32,
    pub search_current: u32,
    pub tab_active: u32,
    pub tab_inactive: u32,
    pub status_bg: u32,
    pub status_fg: u32,
    pub mode_normal: u32,
    pub mode_insert: u32,
    pub mode_visual: u32,
    pub mode_command: u32,
    pub mode_replace: u32,
    pub match_bracket: u32,
    pub indent_guide: u32,
    pub scrollbar_thumb: u32,
    // Sidebar (file explorer) tokens.
    pub sidebar_header: u32,
    pub sidebar_border: u32,
    pub row_folder: u32,
    pub row_file: u32,
    pub row_active: u32,
    pub row_selected_bg: u32,
    pub row_selected_accent: u32,
    pub row_empty: u32,
    pub prompt_label: u32,
    pub prompt_input: u32,
    // Tab bar tokens.
    pub tab_active_text: u32,
    pub tab_inactive_text: u32,
    pub tab_dirty: u32,
    // Floating panel surface palette (Tokyo Night deep).
    pub bg_canvas_frame: u32, // deepest outer frame behind floating panels
    pub bg_rail: u32,         // left 44px activity icon rail
    pub bg_panel: u32,        // explorer sidebar surface
    pub bg_editor: u32,       // main editor & home surface
    pub bg_elevated: u32,     // active tab pill, hover row, command card
    pub bg_selected: u32,     // selected sidebar row / active pill
    pub border_subtle: u32,   // crisp 1px panel hairline border
    pub border_focus: u32,    // subtle border on focused panel/modal
    pub accent: u32,          // Tokyo Night blue
    // Typography tokens.
    pub code_font: String,
    pub ui_font: String,
}

impl Theme {
    /// Tokyo Night dark palette.
    pub fn dark() -> Self {
        Self {
            background: 0x1a1b26,
            foreground: 0xc0caf5,
            cursor: 0x7aa2f7,
            selection: 0x2e3c64,
            sidebar_bg: 0x16161e,
            sidebar_fg: 0x9aa5b1,
            border: 0x1f2335,
            active_line: 0x202334,
            gutter_bg: 0x16161e,
            gutter_fg: 0x565f89,
            gutter_active: 0xc0caf5,
            search_match: 0x2e3c64,
            search_current: 0xe0af68,
            tab_active: 0x1a1b26,
            tab_inactive: 0x16161e,
            status_bg: 0x16161e,
            status_fg: 0xc0caf5,
            mode_normal: 0x7aa2f7,
            mode_insert: 0x9ece6a,
            mode_visual: 0xbb9af7,
            mode_command: 0xe0af68,
            mode_replace: 0xf7768e,
            match_bracket: 0x7aa2f7,
            indent_guide: 0x23273a,
            scrollbar_thumb: 0x292e42,
            sidebar_header: 0x7aa2f7,
            sidebar_border: 0x1f2335,
            row_folder: 0x7aa2f7,
            row_file: 0xa9b1d6,
            row_active: 0xc0caf5,
            row_selected_bg: 0x24283b,
            row_selected_accent: 0x7aa2f7,
            row_empty: 0x565f89,
            prompt_label: 0xc0caf5,
            prompt_input: 0x7aa2f7,
            tab_active_text: 0xc0caf5,
            tab_inactive_text: 0x565f89,
            tab_dirty: 0xe0af68,
            // Floating panel surface palette.
            bg_canvas_frame: 0x0f111a,
            bg_rail: 0x131520,
            bg_panel: 0x161824,
            bg_editor: 0x1a1c28,
            bg_elevated: 0x202334,
            bg_selected: 0x262b42,
            border_subtle: 0x1f2336,
            border_focus: 0x2e3554,
            accent: 0x7aa2f7,
            code_font: "FiraCode Nerd Font".to_string(),
            ui_font: "system-ui".to_string(),
        }
    }

    /// Auto-detect the best installed coding font from the system font list.
    ///
    /// Queries GPUI's text system once at startup and picks the first match
    /// from a priority-ordered list of coding fonts, falling back to
    /// `"monospace"` if none are installed.
    pub fn detect_code_font(available_fonts: &[String]) -> String {
        let priorities = [
            "JetBrainsMono Nerd Font",
            "JetBrains Mono",
            "CaskaydiaCove Nerd Font",
            "Cascadia Code",
            "Cascadia Mono",
            "FiraCode Nerd Font",
            "Fira Code",
            "Hack Nerd Font",
            "Hack",
            "Iosevka Nerd Font",
            "Iosevka",
            "monospace",
        ];
        for wanted in &priorities {
            if available_fonts.iter().any(|f| f == *wanted) {
                return wanted.to_string();
            }
        }
        "monospace".to_string()
    }

    pub fn mode_color(&self, mode: meow_core::Mode) -> u32 {
        match mode {
            meow_core::Mode::Normal => self.mode_normal,
            meow_core::Mode::Insert => self.mode_insert,
            meow_core::Mode::Visual | meow_core::Mode::VisualLine => self.mode_visual,
            meow_core::Mode::Command | meow_core::Mode::Search { .. } => self.mode_command,
            meow_core::Mode::Replace => self.mode_replace,
            meow_core::Mode::FilePicker
            | meow_core::Mode::FileExplorer
            | meow_core::Mode::LiveGrep => self.mode_command,
        }
    }

    pub fn as_rgba(&self, color: u32) -> gpui::Rgba {
        gpui::rgb(color)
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
    pub fn file_dot_color(path: &std::path::Path) -> u32 {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        match ext {
            "rs" => 0xf7768e,                                        // Rust
            "toml" | "json" | "yaml" | "yml" => 0xe0af68,            // TOML/JSON/YAML
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => 0x7aa2f7, // TS/JS
            "py" => 0x9ece6a,                                        // Python
            "go" => 0x7dcfff,                                        // Go
            "md" | "markdown" => 0xbb9af7,                           // Markdown
            "sh" | "bash" | "zsh" | "fish" => 0x73daca,              // Shell
            _ => 0x565f89,                                           // Default
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}
