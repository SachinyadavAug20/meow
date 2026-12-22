//! VS Code `.json` color theme importer.
//!
//! Reads standard VS Code color theme `.json` files, strips `//` line comments
//! and trailing commas, parses with `serde_json`, and maps VS Code `colors` and
//! `tokenColors` into [`crate::theme::ThemeDef`]. Auto-detects `ThemeKind::Dark`
//! vs `ThemeKind::Light` from the `type` field or background luminance.
use crate::theme::{ThemeDef, ThemeKind};
use serde::Deserialize;
/// A minimal VS Code color theme document (only the fields we care about).
#[derive(Deserialize, Debug)]
struct VscodeTheme {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default, rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    colors: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(default)]
    token_colors: Option<Vec<VscodeTokenColor>>,
}
/// A single `tokenColors` entry from a VS Code theme.
#[derive(Deserialize, Debug)]
struct VscodeTokenColor {
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    settings: Option<serde_json::Map<String, serde_json::Value>>,
}

/// Extract a color string from a `serde_json::Value`, accepting `"#RRGGBB"`,
/// `"RRGGBB"`, or a numeric value.
fn color_value(val: &serde_json::Value) -> Option<u32> {
    match val {
        serde_json::Value::String(s) => parse_hex(s),
        serde_json::Value::Number(n) => n.as_u64().map(|v| v as u32),
        _ => None,
    }
}

/// Parse a hex color string like `"#RRGGBB"` or `"RRGGBB"` into `0xRRGGBB`.
fn parse_hex(s: &str) -> Option<u32> {
    let s = s.trim_start_matches('#');
    if s.len() == 6 {
        u32::from_str_radix(s, 16).ok()
    } else if s.len() == 3 {
        let r = u32::from_str_radix(&s[0..1], 16).ok()? * 17;
        let g = u32::from_str_radix(&s[1..2], 16).ok()? * 17;
        let b = u32::from_str_radix(&s[2..3], 16).ok()? * 17;
        Some((r << 16) | (g << 8) | b)
    } else {
        None
    }
}

/// Compute relative luminance of an RGB color (0..=1) for dark/light detection.
fn luminance(rgb: u32) -> f32 {
    let r = ((rgb >> 16) & 0xff) as f32 / 255.0;
    let g = ((rgb >> 8) & 0xff) as f32 / 255.0;
    let b = (rgb & 0xff) as f32 / 255.0;
    // sRGB relative luminance formula.
    let lin = |c: f32| {
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// Strip `//` line comments and trailing commas from a VS Code `.json` string
/// so it can be parsed by `serde_json`.
pub(crate) fn strip_json_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut escaped = false;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if escaped {
            out.push(c);
            escaped = false;
            i += 1;
            continue;
        }
        if in_string {
            if c == '\\' {
                escaped = true;
                out.push(c);
            } else if c == '"' {
                in_string = false;
                out.push(c);
            } else {
                out.push(c);
            }
            i += 1;
            continue;
        }
        // Not in a string.
        if c == '"' {
            in_string = true;
            out.push(c);
        } else if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            // Skip to end of line.
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == ',' {
            // Check if trailing comma (followed by whitespace then } or ]).
            let mut j = i + 1;
            while j < chars.len()
                && (chars[j] == ' ' || chars[j] == '\t' || chars[j] == '\n' || chars[j] == '\r')
            {
                j += 1;
            }
            if j < chars.len() && (chars[j] == '}' || chars[j] == ']') {
                // Skip trailing comma.
                i += 1;
                continue;
            }
            out.push(c);
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// Parse a VS Code `.json` theme string into a [`ThemeDef`]. Returns `None` if
/// the document is malformed.
pub fn parse_vscode_theme(text: &str) -> Option<ThemeDef> {
    let cleaned = strip_json_comments(text);
    let doc: VscodeTheme = serde_json::from_str(&cleaned).ok()?;

    let name = doc
        .name
        .clone()
        .unwrap_or_else(|| "VS Code Theme".to_string());
    // Derive a kebab-case id from the name when no explicit id is present.
    let id = doc.id.clone().unwrap_or_else(|| {
        name.to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    });

    // Determine dark vs light from `type` field or background luminance.
    let kind = match doc.kind.as_deref() {
        Some("light") => ThemeKind::Light,
        Some("dark") => ThemeKind::Dark,
        _ => {
            let bg = doc
                .colors
                .as_ref()
                .and_then(|m| m.get("editor.background"))
                .and_then(color_value)
                .unwrap_or(0x1a1a1a);
            if luminance(bg) > 0.5 {
                ThemeKind::Light
            } else {
                ThemeKind::Dark
            }
        }
    };
    let colors = doc.colors.unwrap_or_default();

    // Helper to get a color with a default.
    let get = |key: &str, default: u32| -> u32 {
        colors.get(key).and_then(color_value).unwrap_or(default)
    };

    // Map VS Code colors → meow ThemeDef.
    let bg_app = get("editor.background", 0x1a1a1a);
    let fg_primary = get("editor.foreground", 0xffffff);
    let bg_panel = get("sideBar.background", 0x16161e);
    let bg_rail = get("activityBar.background", bg_panel);
    let border_active = get("focusBorder", 0x007acc);
    let cursor = get("editorCursor.foreground", 0x007acc);
    let bg_selection = get("editor.selectionBackground", 0x3e3e42);
    let fg_muted = get("editor.descriptionForeground", 0x858585);
    let fg_secondary = get("editor.secondaryForeground", fg_primary);

    // Token colors from tokenColors scopes.
    let mut syn_comment: u32 = 0x6a9955;
    let mut syn_keyword: u32 = 0x569cd6;
    let mut syn_string: u32 = 0xce9178;
    let mut syn_function: u32 = 0xdcdcaa;
    let mut syn_type: u32 = 0x4ec9b0;
    let mut syn_number: u32 = 0xb5cea8;
    let mut syn_variable: u32 = 0x9cdcfe;

    if let Some(tokens) = doc.token_colors {
        for tc in tokens {
            let scope = tc.scope.as_deref().unwrap_or("");
            let settings = tc.settings.unwrap_or_default();
            let fg = settings.get("foreground").and_then(color_value);
            let is_match = |needle: &str| scope.split_whitespace().any(|s| s == needle);
            if let Some(c) = fg {
                if is_match("comment") || is_match("comment.block") || is_match("comment.line") {
                    syn_comment = c;
                } else if is_match("keyword") || is_match("keyword.control") {
                    syn_keyword = c;
                } else if is_match("string") || is_match("string.quoted") {
                    syn_string = c;
                } else if is_match("entity.name.function") || is_match("function") {
                    syn_function = c;
                } else if is_match("entity.name.type")
                    || is_match("type")
                    || is_match("support.type")
                {
                    syn_type = c;
                } else if is_match("constant.numeric") || is_match("number") {
                    syn_number = c;
                } else if is_match("variable") || is_match("variable.other") {
                    syn_variable = c;
                }
            }
        }
    }
    Some(ThemeDef {
        id,
        name,
        kind,
        description: format!("VS Code theme imported from .json ({kind:?})"),
        bg_app,
        bg_panel,
        bg_rail,
        bg_sidebar: bg_panel,
        bg_elevated: get("sideBar.background", 0x252526),
        bg_hover: get("sideBar.sectionHeader.background", 0x2d2d2d),
        bg_active: get("selection.background", 0x3e3e42),
        bg_selection,
        bg_cursor_line: get("editor.lineHighlightBackground", 0x2a2a2a),
        bg_search_match: get("editor.findMatchBackground", 0x515c6a),
        diff_add_bg: get("editor.findMatchBackground", 0x1e4620),
        diff_del_bg: get("editor.findMatchBackground", 0x4f1e21),
        border_subtle: get("editorGroup.border", 0x3c3c3c),
        border_active,
        indent_guide: get("editorIndentGuide.background", 0x3c3c3c),
        fg_primary,
        fg_secondary,
        fg_muted,
        fg_line_number: fg_muted,
        fg_line_number_active: fg_primary,
        accent: cursor,
        cursor,
        cursor_text: fg_primary,
        mode_normal: cursor,
        mode_insert: get("editor.foreground", 0xffffff),
        mode_visual: get("editor.selectionForeground", 0xffffff),
        mode_command: get("editor.foreground", 0xffffff),
        status_git: cursor,
        error: get("editorError.foreground", 0xf48771),
        warning: get("editorWarning.foreground", 0xcc9900),
        success: get("editor.foreground", 0xffffff),
        syn_keyword,
        syn_string,
        syn_comment,
        syn_function,
        syn_type,
        syn_number,
        syn_operator: syn_keyword,
        syn_variable,
        syn_constant: syn_number,
        syn_punctuation: fg_primary,
        syn_attribute: syn_function,
        code_font: "JetBrainsMono Nerd Font".into(),
        ui_font: "Inter".into(),
    })
}

/// Load all VS Code `.json` themes from a directory, returning a vector of
/// [`ThemeDef`]s. Files that fail to parse are silently skipped.
pub fn load_vscode_themes_from_dir(dir: &std::path::Path) -> Vec<ThemeDef> {
    let mut themes = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return themes;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Some(def) = parse_vscode_theme(&text) {
            themes.push(def);
        }
    }
    themes
}
