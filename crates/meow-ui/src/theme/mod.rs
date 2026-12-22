use meow_core::theme::ThemeDef;

mod colors;
mod engine;
mod picker;
pub use engine::{ThemeEngine, ThemeOverrides};
pub use picker::render_theme_picker;

/// Runtime theme instance used throughout `meow-ui`.
///
/// Holds every semantic color token as an RGB `u32` plus the fonts. The
/// canonical palette data lives in `meow_core::theme::ThemeDef`; this struct is
/// the `gpui`-friendly runtime instance built from a `ThemeDef` (see
/// [`Theme::from_def`]). Existing field names are kept so every call site
/// (`theme.bg_editor`, `theme.foreground`, …) keeps working; new spec tokens
/// (`bg_hover`, `syn_keyword`, `error`, …) are added below.
#[derive(Clone)]
pub struct Theme {
    // ---------- Surfaces ----------
    pub background: u32,      // canvas / editor surface
    pub bg_app: u32,          // outermost window / root surface
    pub bg_panel: u32,        // explorer sidebar surface
    pub bg_rail: u32,         // left 44px activity icon rail
    pub bg_sidebar: u32,      // secondary sidebar surface
    pub bg_editor: u32,       // main editor & home surface
    pub bg_elevated: u32,     // active tab pill, hover row, command card
    pub bg_hover: u32,        // hover state surface
    pub bg_active: u32,       // active / pressed state surface
    pub bg_selection: u32,    // selected sidebar row / active pill
    pub bg_cursor_line: u32,  // cursor-line highlight
    pub bg_search_match: u32, // search match highlight background
    pub diff_add_bg: u32,     // diff added-line background tint
    pub diff_del_bg: u32,     // diff removed-line background tint
    // ---------- Borders ----------
    pub border: u32,
    pub border_subtle: u32, // crisp 1px panel hairline
    pub border_strong: u32, // clearly visible 1px border (keycaps, focused edges)
    pub border_active: u32, // focused panel / modal border
    pub border_focus: u32,  // subtle border on focused panel/modal
    pub indent_guide: u32,  // subtle indent-guide hairline
    // ---------- Text ----------
    pub foreground: u32,            // body text
    pub fg_primary: u32,            // body text
    pub fg_secondary: u32,          // supporting / secondary text
    pub fg_muted: u32,              // metadata / disabled text
    pub fg_line_number: u32,        // inactive line numbers
    pub fg_line_number_active: u32, // active line number
    // ---------- Accents & UI ----------
    pub accent: u32,      // brand accent (one hue)
    pub cursor: u32,      // text cursor
    pub cursor_text: u32, // text inside the cursor block
    pub mode_normal: u32,
    pub mode_insert: u32,
    pub mode_visual: u32,
    pub mode_command: u32,
    pub mode_replace: u32,
    pub status_git: u32,
    pub error: u32,
    pub warning: u32,
    pub success: u32,
    // ---------- Legacy / component tokens ----------
    pub sidebar_bg: u32,
    pub sidebar_fg: u32,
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
    pub match_bracket: u32,
    pub scrollbar_thumb: u32,
    pub bg_canvas_frame: u32, // deepest outer frame behind floating panels
    pub bg_selected: u32,     // selected sidebar row / active pill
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
    pub tab_active_text: u32,
    pub tab_inactive_text: u32,
    pub tab_dirty: u32,
    // ---------- Syntax palette ----------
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
    // ---------- Fonts ----------
    pub code_font: String,
    pub ui_font: String,
}

impl Theme {
    /// Build a runtime `Theme` from a canonical [`ThemeDef`], applying any
    /// accent / cursor / selection overrides that layer on top.
    pub fn from_def(def: &ThemeDef) -> Self {
        Self {
            background: def.bg_app,
            bg_app: def.bg_app,
            bg_panel: def.bg_panel,
            bg_rail: def.bg_rail,
            bg_sidebar: def.bg_sidebar,
            bg_editor: def.bg_app,
            bg_elevated: def.bg_elevated,
            bg_hover: def.bg_hover,
            bg_active: def.bg_active,
            bg_selection: def.bg_selection,
            bg_cursor_line: def.bg_cursor_line,
            bg_search_match: def.bg_search_match,
            diff_add_bg: def.diff_add_bg,
            diff_del_bg: def.diff_del_bg,
            border: def.border_subtle,
            border_subtle: def.border_subtle,
            border_strong: def.border_active,
            border_active: def.border_active,
            border_focus: def.border_active,
            indent_guide: def.indent_guide,
            foreground: def.fg_primary,
            fg_primary: def.fg_primary,
            fg_secondary: def.fg_secondary,
            fg_muted: def.fg_muted,
            fg_line_number: def.fg_line_number,
            fg_line_number_active: def.fg_line_number_active,
            accent: def.accent,
            cursor: def.cursor,
            cursor_text: def.cursor_text,
            mode_normal: def.mode_normal,
            mode_insert: def.mode_insert,
            mode_visual: def.mode_visual,
            mode_command: def.mode_command,
            mode_replace: def.mode_command,
            status_git: def.status_git,
            error: def.error,
            warning: def.warning,
            success: def.success,
            sidebar_bg: def.bg_panel,
            sidebar_fg: def.fg_primary,
            active_line: def.bg_cursor_line,
            gutter_bg: def.bg_panel,
            gutter_fg: def.fg_line_number,
            gutter_active: def.fg_line_number_active,
            search_match: def.bg_search_match,
            search_current: def.accent,
            tab_active: def.bg_app,
            tab_inactive: def.bg_panel,
            status_bg: def.bg_panel,
            status_fg: def.fg_primary,
            match_bracket: def.accent,
            scrollbar_thumb: def.fg_muted,
            bg_canvas_frame: def.bg_app,
            bg_selected: def.bg_selection,
            sidebar_header: def.fg_primary,
            sidebar_border: def.border_subtle,
            row_folder: def.accent,
            row_file: def.fg_secondary,
            row_active: def.fg_primary,
            row_selected_bg: def.bg_selection,
            row_selected_accent: def.accent,
            row_empty: def.fg_muted,
            prompt_label: def.fg_primary,
            prompt_input: def.accent,
            tab_active_text: def.fg_primary,
            tab_inactive_text: def.fg_secondary,
            tab_dirty: def.warning,
            syn_keyword: def.syn_keyword,
            syn_string: def.syn_string,
            syn_comment: def.syn_comment,
            syn_function: def.syn_function,
            syn_type: def.syn_type,
            syn_number: def.syn_number,
            syn_operator: def.syn_operator,
            syn_variable: def.syn_variable,
            syn_constant: def.syn_constant,
            syn_punctuation: def.syn_punctuation,
            syn_attribute: def.syn_attribute,
            code_font: def.code_font.clone(),
            ui_font: def.ui_font.clone(),
        }
    }

    /// Auto-detect the best installed coding font from the system font list.
    ///
    /// Queries GPUI's text system once at startup and picks the first match
    /// from a priority-ordered list of Nerd Fonts, falling back to `"monospace"`
    /// if none are installed. A user-configured font (`user_font`) is checked
    /// first, so an explicit `config.font_family` always wins when installed.
    ///
    /// Both code and UI chrome use the same Nerd Font priority list so the
    /// entire editor renders with a cohesive, razor-sharp developer-grade look.
    const NERD_FONT_PRIORITY: &[&str] = &[
        "JetBrainsMono Nerd Font",
        "JetBrainsMono Nerd Font Mono",
        "JetBrainsMonoNL Nerd Font",
        "FiraCode Nerd Font",
        "FiraCode Nerd Font Mono",
        "CaskaydiaCove Nerd Font",
        "CaskaydiaMono Nerd Font",
        "Iosevka Nerd Font",
        "IosevkaTerm Nerd Font",
        "Hack Nerd Font",
        "MesloLGS Nerd Font",
        "JetBrains Mono",
        "Fira Code",
        "Cascadia Code",
        "monospace",
    ];

    pub fn detect_code_font(available_fonts: &[String], user_font: Option<&str>) -> String {
        if let Some(user) = user_font
            && !user.is_empty()
            && available_fonts.iter().any(|f| f == user)
        {
            return user.to_string();
        }
        for wanted in Self::NERD_FONT_PRIORITY {
            if available_fonts.iter().any(|f| f == *wanted) {
                return wanted.to_string();
            }
        }
        "monospace".to_string()
    }

    /// Auto-detect the best installed UI font from the system font list.
    ///
    /// Priority: user-configured `ui_font_family` first (if installed), then
    /// the same `NERD_FONT_PRIORITY` list as code fonts (so the entire editor
    /// — tabs, explorer, breadcrumb, status bar, modals, keycaps, home screen
    /// — shares one cohesive Nerd Font look), falling back to `"sans-serif"`
    /// only if zero Nerd/Mono fonts exist.
    pub fn detect_ui_font(available_fonts: &[String], user_font: Option<&str>) -> String {
        if let Some(user) = user_font
            && !user.is_empty()
            && available_fonts.iter().any(|f| f == user)
        {
            return user.to_string();
        }
        for wanted in Self::NERD_FONT_PRIORITY {
            if available_fonts.iter().any(|f| f == *wanted) {
                return wanted.to_string();
            }
        }
        "sans-serif".to_string()
    }
}

impl Default for Theme {
    // Catppuccin Mocha is the first built-in preset (the initial default).
    fn default() -> Self {
        Self::from_def(&meow_core::theme::all_presets()[0])
    }
}
