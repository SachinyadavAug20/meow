use gpui::{Styled, Svg, px};

/// Official Cat-Terminal cat logo — preserved verbatim (mint #A6F0C6 outline,
/// off-white #F1F4F8 `>`, mint `/`, viewBox="0 0 140 130"). Hardcoded strokes
/// so `text_color` does not recolor it; it renders its brand colors as-is.
pub const CAT_LOGO_SVG: &str = concat!(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 140 130\">",
    "<path d=\"M20 47 L20 13 L49 34 Q70 23 91 34 L120 13 L120 47 Q136 65 126 88 Q116 112 70 112 Q24 112 14 88 Q4 65 20 47Z\" stroke=\"#A6F0C6\" stroke-width=\"6\" stroke-linejoin=\"round\" fill=\"none\"/>",
    "<path d=\"M55 58 L72 73 L55 88\" stroke=\"#F1F4F8\" stroke-width=\"6\" stroke-linecap=\"round\" stroke-linejoin=\"round\" fill=\"none\"/>",
    "<path d=\"M82 88 L101 58\" stroke=\"#A6F0C6\" stroke-width=\"6\" stroke-linecap=\"round\" fill=\"none\"/>",
    "</svg>",
);

/// Render the cat logo at `size_px`. Brand colors are baked into the SVG.
/// `text_color` is applied (as in the original implementation), so the mark
/// renders in the brand mint.
pub fn cat_logo(size_px: f32) -> Svg {
    gpui::svg()
        .path("icons/cat_logo.svg")
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .text_color(gpui::rgb(0xA6F0C6))
}

/// Light-theme cat logo — the same geometry as [`CAT_LOGO_SVG`] re-inked for
/// white/cream surfaces: deep emerald-teal `#0D9488` outline and `/` slash,
/// slate `#0F172A` `>` chevron. Registered at `icons/cat_logo_light.svg`.
pub const CAT_LOGO_LIGHT_SVG: &str = concat!(
    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 140 130\">",
    "<path d=\"M20 47 L20 13 L49 34 Q70 23 91 34 L120 13 L120 47 Q136 65 126 88 Q116 112 70 112 Q24 112 14 88 Q4 65 20 47Z\" stroke=\"#0D9488\" stroke-width=\"6\" stroke-linejoin=\"round\" fill=\"none\"/>",
    "<path d=\"M55 58 L72 73 L55 88\" stroke=\"#0F172A\" stroke-width=\"6\" stroke-linecap=\"round\" stroke-linejoin=\"round\" fill=\"none\"/>",
    "<path d=\"M82 88 L101 58\" stroke=\"#0D9488\" stroke-width=\"6\" stroke-linecap=\"round\" fill=\"none\"/>",
    "</svg>",
);

/// Render the light-theme cat logo at `size_px`.
pub fn cat_logo_light(size_px: f32) -> Svg {
    gpui::svg()
        .path("icons/cat_logo_light.svg")
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .text_color(gpui::rgb(0x0D9488))
}

/// Render the brand cat logo tinted for `theme`: the verbatim mint mark on
/// dark themes, the emerald-teal mark on light themes. Using the dark mark on
/// a white rail made the logo nearly invisible, so every call site goes
/// through here.
pub fn cat_logo_for_theme(size_px: f32, theme: &crate::theme::Theme) -> Svg {
    if theme.is_light() {
        cat_logo_light(size_px)
    } else {
        cat_logo(size_px)
    }
}

/// Render a hollow stroke-only SVG via `svg().path()` so GPUI's
/// `text_color` tints the whole icon. The path is resolved by `MeowAssets`.
/// Stroke uses explicit `#000000` (not `currentColor`) so `usvg` always
/// produces an opaque alpha mask that `text_color` can tint.
fn chrome_svg(path: &'static str, size_px: f32, color: u32) -> Svg {
    gpui::svg()
        .path(path)
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .text_color(gpui::rgb(color))
}

// -----------------------------------------------------------------------------
// Lucide 24x24 UI chrome icons — hollow stroke-only, viewBox="0 0 24 24",
// stroke="#000000", stroke-width="2", round caps/joins.
// -----------------------------------------------------------------------------

macro_rules! chrome {
    ($svg:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"#000000\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">",
            $svg,
            "</svg>"
        )
    }};
}

/// Chevron pointing right (folder twistie, tree collapse).
pub const CHEVRON_RIGHT_SVG: &str = chrome!("<path d=\"M9 18l6-6-6-6\"/>");

/// Chevron pointing down (folder twistie, tree expand).
pub const CHEVRON_DOWN_SVG: &str = chrome!("<path d=\"M18 9l-6 6-6-6\"/>");

/// Close / X (tab close, dialog dismiss).
pub const CLOSE_SVG: &str = chrome!("<path d=\"M6 6l12 12\"/><path d=\"M18 6l-12 12\"/>");

/// Plus / add (new file, new tab).
pub const PLUS_SVG: &str = chrome!("<path d=\"M12 5v14M5 12h14\"/>");

/// Cat paw (rail icon). Hollow stroke-only paw print.
pub const CAT_PAW_SVG: &str = chrome!(
    "<circle cx=\"12\" cy=\"12\" r=\"7\"/><circle cx=\"7\" cy=\"6\" r=\"1.5\"/><circle cx=\"17\" cy=\"6\" r=\"1.5\"/><circle cx=\"12\" cy=\"18\" r=\"1.5\"/>"
);

/// Magnifying-glass search (global search, find).
pub const SEARCH_SVG: &str =
    chrome!("<circle cx=\"11\" cy=\"11\" r=\"8\"/><path d=\"m21 21-4.3-4.3\"/>");

/// File + magnifying glass (file finder).
pub const FILE_SEARCH_SVG: &str = chrome!(
    "<rect x=\"3\" y=\"3\" width=\"14\" height=\"14\" rx=\"2\" ry=\"2\"/><circle cx=\"11\" cy=\"11\" r=\"4\"/><path d=\"m18 18-3-3\"/>"
);

/// Gear / settings (theme picker, preferences).
pub const SETTINGS_SVG: &str = chrome!(
    "<circle cx=\"12\" cy=\"12\" r=\"3\"/><path d=\"M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06-.06a1.65 1.65 0 0 0-.33 1.82 1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z\"/>"
);

/// Code / source (code action, editor).
pub const CODE_SVG: &str = chrome!(
    "<path d=\"M18 10l-5-5-5 5\"/><polyline points=\"6 12 18 12\"/><path d=\"M6 15l5 5 5-5\"/>"
);

/// Open book (tutor, docs).
pub const BOOK_OPEN_SVG: &str = chrome!(
    "<path d=\"M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z\"/><path d=\"M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z\"/>"
);

/// Power / logout.
pub const POWER_SVG: &str = chrome!(
    "<path d=\"M3 12a9 9 0 0 1 9-9c.964 0 1.869.177 2.707.505L18 10.707A9 9 0 0 1 12 19a9 9 0 0 1-9-7\"/><path d=\"M12 18h.01\"/>"
);

/// Split view.
pub const SPLIT_SVG: &str = chrome!("<path d=\"M18 5v14M6 5v14\"/>");

/// Preview / eye.
pub const PREVIEW_SVG: &str = chrome!(
    "<path d=\"M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z\"/><circle cx=\"12\" cy=\"12\" r=\"3\"/>"
);

/// Git branch (status bar pill).
pub const GIT_BRANCH_SVG: &str = chrome!(
    "<circle cx=\"12\" cy=\"12\" r=\"4\"/><circle cx=\"6\" cy=\"6\" r=\"4\"/><path d=\"M6 6c5 5 10 10 0 20\"/>"
);

/// Sun (light theme).
pub const SUN_SVG: &str =
    chrome!("<circle cx=\"12\" cy=\"12\" r=\"4\"/><path d=\"M12 2v20M2 12h20\"/>");

/// Moon (dark theme).
pub const MOON_SVG: &str = chrome!("<path d=\"M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z\"/>");

/// Up chevron (find prev).
pub const CHEVRON_UP_SVG: &str = chrome!("<path d=\"M6 18l6-6 6 6\"/>");

// -----------------------------------------------------------------------------
// Public render helpers (return `Svg`, which is `IntoElement`).
// -----------------------------------------------------------------------------

/// Default muted tint used by the single-arg chrome helpers (kept for the
/// `luna` module, which cannot be modified).
const CHROME_DEFAULT_COLOR: u32 = 0x8993A5;

pub fn chevron_right(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/chevron_right.svg", size_px, color)
}

pub fn chevron_down(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/chevron_down.svg", size_px, color)
}

/// Up chevron (find prev).
pub fn chevron_up(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/chevron_up.svg", size_px, color)
}

/// Close / X (tab close, dialog dismiss). Single-arg default-tint variant kept
/// for `luna` compatibility; new code chains `.text_color(...)` for a custom tint.
pub fn close_icon(size_px: f32) -> Svg {
    chrome_svg("icons/close.svg", size_px, CHROME_DEFAULT_COLOR)
}

/// Plus / add (new file, new tab). Single-arg default-tint variant kept for
/// `luna` compatibility; new code chains `.text_color(...)` for a custom tint.
pub fn plus_icon(size_px: f32) -> Svg {
    chrome_svg("icons/plus.svg", size_px, CHROME_DEFAULT_COLOR)
}

/// Cat paw (rail icon). Single-arg default-tint variant kept for `luna`
/// compatibility.
pub fn cat_paw_icon(size_px: f32) -> Svg {
    chrome_svg("icons/cat_paw.svg", size_px, CHROME_DEFAULT_COLOR)
}

pub fn search_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/search.svg", size_px, color)
}

pub fn file_search_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/file_search.svg", size_px, color)
}

pub fn settings_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/settings.svg", size_px, color)
}

pub fn code_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/code.svg", size_px, color)
}

pub fn book_open_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/book_open.svg", size_px, color)
}

pub fn power_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/power.svg", size_px, color)
}

pub fn split_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/split.svg", size_px, color)
}

pub fn preview_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/preview.svg", size_px, color)
}

pub fn git_branch_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/git_branch.svg", size_px, color)
}

pub fn sun_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/sun.svg", size_px, color)
}

pub fn moon_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/moon.svg", size_px, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chrome_icons_are_hollow_stroke_only() {
        for svg in [
            CHEVRON_RIGHT_SVG,
            CHEVRON_DOWN_SVG,
            CLOSE_SVG,
            PLUS_SVG,
            SEARCH_SVG,
            FILE_SEARCH_SVG,
            SETTINGS_SVG,
            CODE_SVG,
            BOOK_OPEN_SVG,
            POWER_SVG,
            SPLIT_SVG,
            PREVIEW_SVG,
            GIT_BRANCH_SVG,
            SUN_SVG,
            MOON_SVG,
        ] {
            assert!(
                svg.contains("fill=\"none\""),
                "{svg} must use fill=\"none\""
            );
            assert!(
                svg.contains("stroke=\"#000000\""),
                "{svg} must use stroke=\"#000000\""
            );
            assert!(!svg.contains("<text"), "{svg} must not use <text");
            assert!(svg.contains("viewBox=\"0 0 24 24\""), "{svg} viewBox");
        }
    }

    #[test]
    fn cat_logo_is_verbatim() {
        assert!(CAT_LOGO_SVG.contains("viewBox=\"0 0 140 130\""));
        assert!(CAT_LOGO_SVG.contains("#A6F0C6"));
        assert!(CAT_LOGO_SVG.contains("#F1F4F8"));
    }

    /// Regression: the light-theme mark must keep identical geometry but use
    /// light-theme ink (emerald-teal outline, slate chevron) so it stays
    /// crisp on white/cream surfaces.
    #[test]
    fn cat_logo_light_reinks_same_geometry_for_light_surfaces() {
        assert!(CAT_LOGO_LIGHT_SVG.contains("viewBox=\"0 0 140 130\""));
        assert!(CAT_LOGO_LIGHT_SVG.contains("#0D9488"));
        assert!(CAT_LOGO_LIGHT_SVG.contains("#0F172A"));
        assert!(!CAT_LOGO_LIGHT_SVG.contains("#A6F0C6"));
        assert!(!CAT_LOGO_LIGHT_SVG.contains("#F1F4F8"));
    }
}
