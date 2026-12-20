use crate::theme::Theme;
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
pub fn cat_logo(size_px: f32) -> Svg {
    gpui::svg()
        .path("icons/cat_logo.svg")
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
}

/// Light-theme cat logo — visible on light surfaces: deep emerald-teal
/// `#0D9488` outline and `/` slash, slate `#0F172A` `>` chevron. Registered at
/// `icons/cat_logo_light.svg`. Using near-white `#F1F4F8` on a light rail made
/// the logo nearly invisible, so the light variant is re-inked for contrast.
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
}

/// Render the brand cat logo tinted for `theme`: the verbatim mint mark on
/// dark themes, the emerald-teal mark on light themes. Using the dark mark on
/// a white rail made the logo nearly invisible, so every call site goes
/// through here.
pub fn cat_logo_for_theme(size_px: f32, theme: &Theme) -> Svg {
    if theme.is_light() {
        cat_logo_light(size_px)
    } else {
        cat_logo(size_px)
    }
}

/// Wrap a hollow-stroke path fragment in a full `<svg>` document so GPUI's
/// `svg().path()` receives a valid rasterizable image. Every chrome icon uses
/// explicit `fill="none" stroke="#000000" stroke-width="2"` (never
/// `currentColor`, which usvg cannot resolve and would render invisible).
macro_rules! chrome_wrap {
    ($inner:expr) => {{
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"#000000\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">",
            $inner,
            "</svg>"
        )
    }};
}

/// Chrome / UI icon SVG sources (plain strings, resolved by `MeowAssets`).
/// Every one is a full `<svg>` document with explicit `stroke="#000000"` so
/// `text_color` tints the opaque alpha mask without collapsing to a solid
/// square or disappearing entirely.
pub const CHEVRON_RIGHT_SVG: &str = chrome_wrap!("<path d=\"M9 18l6-6-6-6\"/>");
pub const CHEVRON_DOWN_SVG: &str = chrome_wrap!("<path d=\"M18 9l-6 6-6-6\"/>");
pub const CHEVRON_UP_SVG: &str = chrome_wrap!("<path d=\"M6 18l6-6 6 6\"/>");
pub const CLOSE_SVG: &str = chrome_wrap!("<path d=\"M6 6l12 12\"/><path d=\"M18 6l-12 12\"/>");
pub const PLUS_SVG: &str = chrome_wrap!("<path d=\"M12 5v14M5 12h14\"/>");
pub const SEARCH_SVG: &str =
    chrome_wrap!("<circle cx=\"11\" cy=\"11\" r=\"8\"/><path d=\"m21 21-4.3-4.3\"/>");
pub const FILE_SEARCH_SVG: &str = chrome_wrap!(
    "<rect x=\"3\" y=\"3\" width=\"14\" height=\"14\" rx=\"2\" ry=\"2\"/><circle cx=\"11\" cy=\"11\" r=\"4\"/><path d=\"m18 18-3-3\"/>"
);
pub const SETTINGS_SVG: &str = chrome_wrap!(
    "<circle cx=\"12\" cy=\"12\" r=\"3\"/><path d=\"M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06-.06a1.65 1.65 0 0 0-.33 1.82 1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z\"/>"
);
pub const CODE_SVG: &str = chrome_wrap!(
    "<path d=\"M18 10l-5-5-5 5\"/><polyline points=\"6 12 18 12\"/><path d=\"M6 15l5 5 5-5\"/>"
);
pub const BOOK_OPEN_SVG: &str = chrome_wrap!(
    "<path d=\"M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z\"/><path d=\"M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z\"/>"
);
pub const CAT_PAW_SVG: &str = chrome_wrap!(
    "<circle cx=\"12\" cy=\"12\" r=\"7\"/><circle cx=\"7\" cy=\"6\" r=\"1.5\"/><circle cx=\"17\" cy=\"6\" r=\"1.5\"/><circle cx=\"12\" cy=\"18\" r=\"1.5\"/>"
);
pub const POWER_SVG: &str = chrome_wrap!(
    "<path d=\"M3 12a9 9 0 0 1 9-9c.964 0 1.869.177 2.707.505L18 10.707A9 9 0 0 1 12 19a9 9 0 0 1-9-7\"/><path d=\"M12 18h.01\"/>"
);
pub const REFRESH_SVG: &str = chrome_wrap!(
    "<path d=\"M21 12a9 9 0 0 0-9-9 9.5 9.5 0 0 0-5.5 1.8M4 2v2h2M21 12v2h-2M21 7l-5 5 5 5\"/>"
);
pub const COLLAPSE_ALL_SVG: &str = chrome_wrap!("<path d=\"M9 18l6-6-6-6M9 6l6 6-6 6\"/>");
pub const SPLIT_SVG: &str = chrome_wrap!("<path d=\"M18 5v14M6 5v14\"/>");
pub const PREVIEW_SVG: &str = chrome_wrap!(
    "<path d=\"M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z\"/><circle cx=\"12\" cy=\"12\" r=\"3\"/>"
);
pub const GIT_BRANCH_SVG: &str = chrome_wrap!(
    "<circle cx=\"12\" cy=\"12\" r=\"4\"/><circle cx=\"6\" cy=\"6\" r=\"4\"/><path d=\"M6 6c5 5 10 10 0 20\"/>"
);
pub const SUN_SVG: &str =
    chrome_wrap!("<circle cx=\"12\" cy=\"12\" r=\"4\"/><path d=\"M12 2v20M2 12h20\"/>");
pub const MOON_SVG: &str =
    chrome_wrap!("<path d=\"M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z\"/>");
