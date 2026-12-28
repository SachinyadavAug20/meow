use crate::theme::Theme;
use meow_core::theme::{ThemeDef, ThemeKind, all_presets};

/// Optional per-channel color overrides that layer on top of any built-in or
/// custom theme (`[theme.overrides]` in config.toml).
#[derive(Clone, Debug, Default)]
pub struct ThemeOverrides {
    pub accent: Option<u32>,
    pub cursor: Option<u32>,
    pub selection: Option<u32>,
}

/// The theme engine: owns the available themes (built-in + custom), the active
/// theme, an optional live-preview theme, and per-channel overrides.
///
/// `meow-ui` holds one `ThemeEngine` per `EditorView`. The rendered
/// [`Theme`] is always `current_theme()`, which reflects the live preview while
/// the picker is open and the committed active theme otherwise.
#[derive(Clone)]
pub struct ThemeEngine {
    /// Every theme the user can pick from (10 built-in + loaded custom themes).
    pub available: Vec<ThemeDef>,
    /// The committed active theme.
    pub active: ThemeDef,
    /// Live preview override: when `Some`, `current_theme()` is built from this
    /// instead of `active`. Cleared on commit or cancel.
    pub preview: Option<ThemeDef>,
    /// Per-channel overrides layered on top of the resolved theme.
    pub overrides: ThemeOverrides,
    /// The runtime [`Theme`] for `current()` (active or preview + overrides).
    pub current: Theme,
    /// Whether the system prefers a light theme (auto-detected on startup).
    pub system_is_light: bool,
}

impl ThemeEngine {
    /// Create a new engine with the built-in themes, defaulting to Meow
    /// Corporate Dark (the signature default theme).
    pub fn new() -> Self {
        let available = all_presets();
        let default_id = "meow-corporate-dark";
        let active = ThemeDef::find_by_id(&available, default_id)
            .cloned()
            .unwrap_or_else(|| available[0].clone());
        let mut engine = Self {
            available,
            active: active.clone(),
            preview: None,
            overrides: ThemeOverrides::default(),
            current: Theme::from_def(&active),
            system_is_light: false,
        };
        engine.rebuild_current();
        engine
    }

    /// All selectable theme ids, in order (built-ins first, then custom).
    pub fn ids(&self) -> Vec<String> {
        self.available.iter().map(|t| t.id.clone()).collect()
    }

    /// The id of the committed active theme.
    pub fn active_id(&self) -> &str {
        &self.active.id
    }

    /// Whether the committed active theme is light.
    pub fn active_is_light(&self) -> bool {
        self.active.kind == ThemeKind::Light
    }

    /// The [`ThemeDef`] used for rendering (preview when open, else active).
    pub fn current_def(&self) -> &ThemeDef {
        self.preview.as_ref().unwrap_or(&self.active)
    }

    /// The runtime [`Theme`] used for rendering (preview when open, else
    /// active), with overrides applied.
    pub fn current_theme(&self) -> &Theme {
        &self.current
    }

    /// Rebuild `current` from `current_def()` + `overrides`.
    pub fn rebuild_current(&mut self) {
        let mut theme = Theme::from_def(self.current_def());
        theme.apply_overrides(
            self.overrides.accent,
            self.overrides.cursor,
            self.overrides.selection,
        );
        self.current = theme;
    }

    /// Switch the committed active theme by id. Returns `false` if unknown.
    pub fn switch(&mut self, id: &str) -> bool {
        let Some(def) = ThemeDef::find_by_id(&self.available, id).cloned() else {
            return false;
        };
        self.active = def;
        self.preview = None;
        self.rebuild_current();
        true
    }

    /// Switch to the theme matching the given `ThemeKind`'s default
    /// (dark → meow-corporate-dark, light → meow-corporate-light).
    pub fn switch_to_kind(&mut self, kind: ThemeKind) {
        let id = match kind {
            ThemeKind::Dark => "meow-corporate-dark",
            ThemeKind::Light => "meow-corporate-light",
        };
        self.switch(id);
    }

    /// Begin a live preview of `def`: `current_theme()` updates immediately.
    pub fn preview(&mut self, def: ThemeDef) {
        self.preview = Some(def);
        self.rebuild_current();
    }

    /// Commit the live preview as the active theme and clear the preview.
    pub fn commit_preview(&mut self) {
        if let Some(def) = self.preview.take() {
            self.active = def;
            self.rebuild_current();
        }
    }

    /// Cancel the live preview, restoring the committed active theme.
    pub fn cancel_preview(&mut self) {
        self.preview = None;
        self.rebuild_current();
    }

    /// Apply per-channel overrides and rebuild the current theme.
    pub fn apply_overrides(&mut self, overrides: ThemeOverrides) {
        self.overrides = overrides;
        self.rebuild_current();
    }

    /// Set the code font on the active theme and rebuild the current theme.
    pub fn set_code_font(&mut self, font: String) {
        self.active.code_font = font.clone();
        self.rebuild_current();
    }

    /// Load a custom theme from a `.toml` file's contents. Returns `false` if
    /// the file is malformed (caller should show a status-bar notice, never
    /// panic).
    pub fn load_custom_toml(&mut self, contents: &str) -> bool {
        match toml::from_str::<ThemeDef>(contents) {
            Ok(def) => {
                // Avoid duplicate ids.
                if self.available.iter().any(|t| t.id == def.id) {
                    return false;
                }
                self.available.push(def);
                true
            }
            Err(_) => false,
        }
    }

    /// Load all VS Code `.json` themes from a directory, registering them in
    /// `available` so they appear in the Theme Picker and Command Palette.
    /// Returns the number of themes loaded.
    pub fn load_vscode_themes_from_dir(&mut self, dir: &std::path::Path) -> usize {
        let themes = meow_core::theme_vscode::load_vscode_themes_from_dir(dir);
        let mut loaded = 0;
        for def in themes {
            if !self.available.iter().any(|t| t.id == def.id) {
                self.available.push(def);
                loaded += 1;
            }
        }
        loaded
    }

    /// Detect the system dark/light preference on Linux.
    ///
    /// Checks `gsettings get org.gnome.desktop.interface color-scheme` and the
    /// `GTK_THEME` env var, defaulting to dark when unknown or unavailable.
    /// Kept non-fatal: any error falls back to dark.
    pub fn detect_system_theme() -> ThemeKind {
        // GTK_THEME env hint: themes containing "light" (case-insensitive).
        if let Ok(gtk) = std::env::var("GTK_THEME") {
            let l = gtk.to_lowercase();
            if l.contains("light") {
                return ThemeKind::Light;
            }
            if l.contains("dark") {
                return ThemeKind::Dark;
            }
        }
        if let Ok(out) = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            if text.contains("prefer-dark") || text.contains("'dark'") {
                return ThemeKind::Dark;
            }
            if text.contains("prefer-light") || text.contains("'light'") {
                return ThemeKind::Light;
            }
        }
        ThemeKind::Dark
    }
}

impl Default for ThemeEngine {
    fn default() -> Self {
        Self::new()
    }
}
