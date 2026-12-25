//! Smart Nerd Font auto-detection and UI font resolution.
//!
//! Detects the best installed coding/UI font from the system font list at
//! startup (caller passes `window.text_system().all_font_names()`).
//!
//! Resolution order for code fonts:
//! 1. Explicit user config font, matched case-insensitively.
//! 2. First entry in [`NERD_FONT_PRIORITY`] installed on the system.
//! 3. Any installed font whose name contains "nerd font" / ends with
//!    `" nf"` / `" nfm"`, excluding proportional ("Propo") variants so code
//!    keeps a crisp monospace grid.
//! 4. Fallback to `"monospace"`.
//!
//! Resolution order for UI fonts:
//! 1. Explicit user config UI font, matched case-insensitively.
//! 2. First entry in [`UI_FONT_PRIORITY`] installed on the system.
//! 3. Any installed proportional Nerd Font ("… Propo").
//! 4. Fallback to `"sans-serif"`.

use crate::theme::Theme;

/// Priority-ordered list of coding (monospace) Nerd Fonts to auto-detect.
///
/// Includes both full font names and the short fontconfig aliases used on
/// Arch Linux (`JetBrainsMono NF`, `FiraCode NF`, …), so the detector
/// matches regardless of how the package names the installed font.
///
/// Proportional ("Propo") Nerd Fonts are deliberately excluded: code needs
/// a monospace grid so cell alignment stays 100% crisp.
const NERD_FONT_PRIORITY: &[&str] = &[
    "JetBrainsMono Nerd Font",
    "JetBrainsMono Nerd Font Mono",
    "JetBrainsMonoNL Nerd Font",
    "JetBrainsMono NF",
    "JetBrainsMono NFM",
    "GeistMono Nerd Font",
    "GeistMono NF",
    "Maple Mono NF",
    "Maple Mono NF CN",
    "FiraCode Nerd Font",
    "FiraCode NF",
    "FiraCode Nerd Font Mono",
    "FiraCode NFM",
    "CaskaydiaCove Nerd Font",
    "CaskaydiaCove NF",
    "CaskaydiaMono Nerd Font",
    "CommitMono Nerd Font",
    "CommitMono NF",
    "MesloLGS Nerd Font",
    "MesloLGS NF",
    "Hack Nerd Font",
    "Hack NF",
    "Iosevka Nerd Font",
    "IosevkaTerm Nerd Font",
    "JetBrains Mono",
    "Fira Code",
    "Cascadia Code",
    "Geist Mono",
    "monospace",
];

/// Priority-ordered list of readable UI (sans-serif) fonts.
///
/// Monospace is great for code but tiring for paragraphs, chat answers,
/// and UI labels. Falls back to a proportional Nerd Font, then
/// `"sans-serif"`.
const UI_FONT_PRIORITY: &[&str] = &[
    "Inter",
    "Geist",
    "IBM Plex Sans",
    "Plus Jakarta Sans",
    "Cantarell",
    "Noto Sans",
    "SF Pro Text",
    "Segoe UI",
    "Ubuntu",
    "Liberation Sans",
];

/// Lowercase a string for case-insensitive font-name comparison.
fn lower(s: &str) -> String {
    s.to_lowercase()
}

/// Returns `true` when `name` looks like a proportional Nerd Font
/// (contains "propo"). These are excluded from code-font detection because
/// code needs a monospace grid.
fn is_propo(name: &str) -> bool {
    name.contains("propo")
}

/// Scan an installed-font list for any Nerd Font, optionally excluding
/// proportional ("Propo") variants. Returns the first match or `None`.
fn scan_installed_nerd_font(available_fonts: &[String], exclude_propo: bool) -> Option<String> {
    available_fonts.iter().find_map(|f| {
        let l = lower(f);
        let is_nerd = l.contains("nerd font")
            || l.ends_with(" nf")
            || l.ends_with(" nfm")
            || (l.contains("propo") && l.contains("mono"));
        if is_nerd && !(exclude_propo && is_propo(&l)) {
            Some(f.clone())
        } else {
            None
        }
    })
}

/// Case-insensitive match of `wanted` against `available_fonts`.
fn matches_any(available_fonts: &[String], wanted: &str) -> bool {
    let lw = lower(wanted);
    available_fonts.iter().any(|f| lower(f) == lw)
}

impl Theme {
    /// Auto-detect the best installed coding font from the system font list.
    ///
    /// Resolution order:
    /// 1. Explicit user config font (`user_font`), matched case-insensitively.
    /// 2. First entry in [`NERD_FONT_PRIORITY`] installed on the system,
    ///    matched case-insensitively.
    /// 3. Any installed font whose name contains "nerd font" / ends with
    ///    `" nf"` / `" nfm"`, excluding proportional ("Propo") variants so code
    ///    keeps a crisp monospace grid.
    /// 4. Fallback to `"monospace"`.
    ///
    /// Queries GPUI's text system once at startup (caller passes
    /// `window.text_system().all_font_names()`).
    pub fn detect_code_font(available_fonts: &[String], user_font: Option<&str>) -> String {
        if let Some(user) = user_font
            && !user.is_empty()
            && matches_any(available_fonts, user)
        {
            return user.to_string();
        }
        for wanted in NERD_FONT_PRIORITY {
            if *wanted == "monospace" {
                continue;
            }
            if matches_any(available_fonts, wanted) {
                return wanted.to_string();
            }
        }
        if let Some(f) = scan_installed_nerd_font(available_fonts, true) {
            return f;
        }
        "monospace".to_string()
    }

    /// Auto-detect the best installed UI font from the system font list.
    ///
    /// Resolution order:
    /// 1. Explicit user config UI font (`user_font`), matched
    ///    case-insensitively.
    /// 2. First entry in [`UI_FONT_PRIORITY`] installed on the system.
    /// 3. Any installed proportional Nerd Font ("… Propo"), since UI prose can
    ///    use proportional spacing.
    /// 4. Fallback to `"sans-serif"`.
    pub fn detect_ui_font(available_fonts: &[String], user_font: Option<&str>) -> String {
        if let Some(user) = user_font
            && !user.is_empty()
            && matches_any(available_fonts, user)
        {
            return user.to_string();
        }
        for wanted in UI_FONT_PRIORITY {
            if matches_any(available_fonts, wanted) {
                return wanted.to_string();
            }
        }
        if let Some(f) = scan_installed_nerd_font(available_fonts, false) {
            return f;
        }
        "sans-serif".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn detect_code_font_picks_user_font_case_insensitive() {
        let available = fonts(&["jetbrainsmono nerd font", "inter"]);
        assert_eq!(
            Theme::detect_code_font(&available, Some("JETBRAINSMONO NERD FONT")),
            "JETBRAINSMONO NERD FONT"
        );
    }

    #[test]
    fn detect_code_font_picks_priority_list() {
        let available = fonts(&["inter", "FiraCode NF", "monospace"]);
        assert_eq!(Theme::detect_code_font(&available, None), "FiraCode NF");
    }

    #[test]
    fn detect_code_font_excludes_propo_for_code() {
        // "FooBar Nerd Font Propo" must NOT be chosen for code (monospace grid).
        let available = fonts(&["FooBar Nerd Font Propo"]);
        assert_eq!(Theme::detect_code_font(&available, None), "monospace");
    }

    #[test]
    fn detect_code_font_generic_nerd_font_fallback() {
        let available = fonts(&["Some Random Nerd Font"]);
        assert_eq!(
            Theme::detect_code_font(&available, None),
            "Some Random Nerd Font"
        );
    }

    #[test]
    fn detect_code_font_falls_back_to_monospace() {
        let available = fonts(&["inter", "sans-serif"]);
        assert_eq!(Theme::detect_code_font(&available, None), "monospace");
    }

    #[test]
    fn detect_ui_font_picks_ui_sans() {
        let available = fonts(&["jetbrainsmono nf", "Inter", "monospace"]);
        assert_eq!(Theme::detect_ui_font(&available, None), "Inter");
    }

    #[test]
    fn detect_ui_font_uses_propo_when_no_sans() {
        let available = fonts(&["Maple Mono NF Propo"]);
        assert_eq!(
            Theme::detect_ui_font(&available, None),
            "Maple Mono NF Propo"
        );
    }

    #[test]
    fn detect_ui_font_falls_back_to_sans_serif() {
        let available = fonts(&["comic sans ms", "arial"]);
        assert_eq!(Theme::detect_ui_font(&available, None), "sans-serif");
    }

    #[test]
    fn detect_ui_font_picks_user_font_case_insensitive() {
        let available = fonts(&["ubuntu", "inter"]);
        assert_eq!(Theme::detect_ui_font(&available, Some("UBUNTU")), "UBUNTU");
    }
}
