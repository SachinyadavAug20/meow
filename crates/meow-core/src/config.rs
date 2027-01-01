//! Application configuration data model.
//!
//! Pure, serializable configuration with `Option` fields so partial TOML files
//! merge cleanly across the layered resolution (built-in defaults < global
//! `~/.config/meow/config.toml` < workspace `<root>/.meow/config.toml`).
//! Runtime session changes (`:set`, `:theme`) sit on top of all layers and are
//! held by the UI layer, not here.

use serde::{Deserialize, Serialize};

/// Top-level configuration file (`config.toml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub editor: Option<EditorConfig>,
    pub font: Option<FontConfig>,
    pub theme: Option<ThemeConfig>,
    pub search: Option<SearchConfig>,
}

/// Editor behavior options (`[editor]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct EditorConfig {
    pub wrap: Option<bool>,
    pub minimap: Option<bool>,
    pub tab_size: Option<usize>,
    pub expand_tab: Option<bool>,
    pub line_numbers: Option<bool>,
    pub relative_line_numbers: Option<bool>,
    pub scrolloff: Option<usize>,
    pub ignore_case: Option<bool>,
    pub smart_case: Option<bool>,
    pub autopairs: Option<bool>,
    pub trim_trailing_whitespace: Option<bool>,
    /// Pin enclosing scope headers at the top of the editor canvas while
    /// scrolling (Sticky Scroll). Default `true`.
    pub sticky_scroll: Option<bool>,
    /// Opt-in inline AI ghost-text completions (Fill-in-the-Middle). Default
    /// `false` (enterprise guardrail: off until the user enables it).
    pub fim_enabled: Option<bool>,
    /// Debounce ms between FIM requests while idle in Insert mode. Default
    /// `300`.
    pub fim_debounce_ms: Option<u64>,
    /// Show a subtle inline blame annotation at the end of the cursor line.
    /// Default `false`.
    pub git_blame_inline: Option<bool>,
    /// Vertical column-ruler guide stops (1-based character columns), e.g.
    /// `[80, 100, 120]`. Rendered as crisp 1px vertical lines on the canvas.
    /// Empty means no rulers.
    pub rulers: Option<Vec<usize>>,
}

/// Font options (`[font]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct FontConfig {
    pub font_family: Option<String>,
    pub ui_font_family: Option<String>,
    pub font_size: Option<f32>,
    pub line_height: Option<f32>,
}

/// Theme options (`[theme]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ThemeConfig {
    pub theme: Option<String>,
    pub dark_theme: Option<String>,
    pub light_theme: Option<String>,
    pub overrides: Option<ThemeOverrides>,
}

/// Per-channel color overrides (`[theme.overrides]`).
///
/// Values are hex strings like `"#89b4fa"` or `"89b4fa"`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ThemeOverrides {
    pub accent: Option<String>,
    pub cursor: Option<String>,
    pub selection: Option<String>,
}

/// Search options (`[search]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SearchConfig {
    pub exclude: Option<Vec<String>>,
}

/// Built-in opinionated defaults (the layer below global and workspace config).
impl AppConfig {
    /// The built-in defaults. Every `Option` here resolves to a concrete value
    /// when applied; missing TOML fields fall back to these.
    pub fn defaults() -> Self {
        Self {
            editor: Some(EditorConfig {
                wrap: Some(true),
                minimap: Some(false),
                tab_size: Some(4),
                expand_tab: Some(true),
                line_numbers: Some(true),
                relative_line_numbers: Some(true),
                scrolloff: Some(5),
                ignore_case: Some(false),
                smart_case: Some(true),
                autopairs: Some(true),
                trim_trailing_whitespace: Some(true),
                sticky_scroll: Some(true),
                fim_enabled: Some(false),
                fim_debounce_ms: Some(300),
                git_blame_inline: Some(false),
                rulers: Some(vec![100]),
            }),
            font: Some(FontConfig {
                font_family: Some("JetBrainsMono Nerd Font".to_string()),
                ui_font_family: Some("Inter".to_string()),
                font_size: Some(14.0),
                line_height: Some(1.55),
            }),
            theme: Some(ThemeConfig {
                theme: Some("meow-corporate-dark".to_string()),
                dark_theme: Some("meow-corporate-dark".to_string()),
                light_theme: Some("meow-corporate-light".to_string()),
                overrides: None,
            }),
            search: Some(SearchConfig {
                exclude: Some(vec![".git".into(), "target".into(), "node_modules".into()]),
            }),
        }
    }
}

/// Merge `overlay` onto `base`, field by field (non-`None` wins). Used to
/// layer workspace config over global config over defaults.
pub fn merge(base: &AppConfig, overlay: &AppConfig) -> AppConfig {
    AppConfig {
        editor: merge_editor(base.editor.as_ref(), overlay.editor.as_ref()),
        font: merge_font(base.font.as_ref(), overlay.font.as_ref()),
        theme: merge_theme(base.theme.as_ref(), overlay.theme.as_ref()),
        search: merge_search(base.search.as_ref(), overlay.search.as_ref()),
    }
}

fn merge_editor(
    base: Option<&EditorConfig>,
    overlay: Option<&EditorConfig>,
) -> Option<EditorConfig> {
    match (base, overlay) {
        (Some(b), Some(o)) => Some(EditorConfig {
            wrap: o.wrap.or(b.wrap),
            minimap: o.minimap.or(b.minimap),
            tab_size: o.tab_size.or(b.tab_size),
            expand_tab: o.expand_tab.or(b.expand_tab),
            line_numbers: o.line_numbers.or(b.line_numbers),
            relative_line_numbers: o.relative_line_numbers.or(b.relative_line_numbers),
            scrolloff: o.scrolloff.or(b.scrolloff),
            ignore_case: o.ignore_case.or(b.ignore_case),
            smart_case: o.smart_case.or(b.smart_case),
            autopairs: o.autopairs.or(b.autopairs),
            trim_trailing_whitespace: o.trim_trailing_whitespace.or(b.trim_trailing_whitespace),
            sticky_scroll: o.sticky_scroll.or(b.sticky_scroll),
            fim_enabled: o.fim_enabled.or(b.fim_enabled),
            fim_debounce_ms: o.fim_debounce_ms.or(b.fim_debounce_ms),
            git_blame_inline: o.git_blame_inline.or(b.git_blame_inline),
            rulers: o.rulers.clone().or(b.rulers.clone()),
        }),
        (None, Some(o)) => Some(o.clone()),
        (Some(b), None) => Some(b.clone()),
        (None, None) => None,
    }
}

fn merge_font(base: Option<&FontConfig>, overlay: Option<&FontConfig>) -> Option<FontConfig> {
    match (base, overlay) {
        (Some(b), Some(o)) => Some(FontConfig {
            font_family: o.font_family.clone().or(b.font_family.clone()),
            ui_font_family: o.ui_font_family.clone().or(b.ui_font_family.clone()),
            font_size: o.font_size.or(b.font_size),
            line_height: o.line_height.or(b.line_height),
        }),
        (None, Some(o)) => Some(o.clone()),
        (Some(b), None) => Some(b.clone()),
        (None, None) => None,
    }
}

fn merge_theme(base: Option<&ThemeConfig>, overlay: Option<&ThemeConfig>) -> Option<ThemeConfig> {
    match (base, overlay) {
        (Some(b), Some(o)) => Some(ThemeConfig {
            theme: o.theme.clone().or(b.theme.clone()),
            dark_theme: o.dark_theme.clone().or(b.dark_theme.clone()),
            light_theme: o.light_theme.clone().or(b.light_theme.clone()),
            overrides: merge_overrides(b.overrides.as_ref(), o.overrides.as_ref()),
        }),
        (None, Some(o)) => Some(o.clone()),
        (Some(b), None) => Some(b.clone()),
        (None, None) => None,
    }
}

fn merge_overrides(
    base: Option<&ThemeOverrides>,
    overlay: Option<&ThemeOverrides>,
) -> Option<ThemeOverrides> {
    match (base, overlay) {
        (Some(b), Some(o)) => Some(ThemeOverrides {
            accent: o.accent.clone().or(b.accent.clone()),
            cursor: o.cursor.clone().or(b.cursor.clone()),
            selection: o.selection.clone().or(b.selection.clone()),
        }),
        (None, Some(o)) => Some(o.clone()),
        (Some(b), None) => Some(b.clone()),
        (None, None) => None,
    }
}

fn merge_search(
    base: Option<&SearchConfig>,
    overlay: Option<&SearchConfig>,
) -> Option<SearchConfig> {
    match (base, overlay) {
        (Some(b), Some(o)) => Some(SearchConfig {
            exclude: o.exclude.clone().or(b.exclude.clone()),
        }),
        (None, Some(o)) => Some(o.clone()),
        (Some(b), None) => Some(b.clone()),
        (None, None) => None,
    }
}

/// Resolve a single `Option<T>` field: overlay wins, else base, else `default`.
pub fn resolve<T: Clone>(overlay: Option<&T>, base: Option<&T>, default: T) -> T {
    overlay
        .cloned()
        .or_else(|| base.cloned())
        .unwrap_or(default)
}

/// A single task defined in a `tasks.toml` file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub description: String,
}

/// Collection of tasks loaded from `tasks.toml` files.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskConfig {
    #[serde(default, rename = "task")]
    pub tasks: Vec<Task>,
}

impl TaskConfig {
    /// Merge `overlay` onto `base` (tasks are appended, not replaced).
    pub fn merge(base: &TaskConfig, overlay: &TaskConfig) -> TaskConfig {
        let mut tasks = base.tasks.clone();
        tasks.extend(overlay.tasks.clone());
        TaskConfig { tasks }
    }
}

/// A single custom keymap entry from `keymaps.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Keymap {
    pub mode: String,
    pub keys: String,
    pub command: String,
}

/// Collection of custom keymaps loaded from `keymaps.toml` files.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeymapConfig {
    #[serde(default, rename = "keymap")]
    pub keymaps: Vec<Keymap>,
}

impl KeymapConfig {
    /// Merge `overlay` onto `base` (keymaps are appended, not replaced).
    pub fn merge(base: &KeymapConfig, overlay: &KeymapConfig) -> KeymapConfig {
        let mut keymaps = base.keymaps.clone();
        keymaps.extend(overlay.keymaps.clone());
        KeymapConfig { keymaps }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_is_meow_corporate_dark() {
        let d = AppConfig::defaults();
        assert_eq!(
            d.theme.as_ref().unwrap().theme.as_deref(),
            Some("meow-corporate-dark")
        );
        assert_eq!(
            d.theme.as_ref().unwrap().dark_theme.as_deref(),
            Some("meow-corporate-dark")
        );
    }
}
