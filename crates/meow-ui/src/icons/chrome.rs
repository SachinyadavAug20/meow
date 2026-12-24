use gpui::{Styled, Svg, px};

/// Inline SVG renderer: resolves the path via `MeowAssets` (see
/// `icons::assets::inline_icon`) and applies `text_color` tint.
fn chrome_svg(path: &'static str, size_px: f32, color: u32) -> Svg {
    gpui::svg()
        .path(path)
        .w(px(size_px))
        .h(px(size_px))
        .flex_shrink_0()
        .text_color(gpui::rgb(color))
}

/// Default muted tint used by the single-arg chrome helpers (kept for the
/// `luna` module, which cannot be modified).
const CHROME_DEFAULT_COLOR: u32 = 0x8993A5;

pub fn chevron_right(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/chevron_right.svg", size_px, color)
}

pub fn chevron_down(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/chevron_down.svg", size_px, color)
}

pub fn chevron_up(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/chevron_up.svg", size_px, color)
}

pub fn close_icon(size_px: f32) -> Svg {
    chrome_svg("icons/close.svg", size_px, CHROME_DEFAULT_COLOR)
}

pub fn outline_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/outline.svg", size_px, color)
}

pub fn plus_icon(size_px: f32) -> Svg {
    chrome_svg("icons/plus.svg", size_px, CHROME_DEFAULT_COLOR)
}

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

pub fn refresh_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/refresh.svg", size_px, color)
}

pub fn collapse_all_icon(size_px: f32, color: u32) -> Svg {
    chrome_svg("icons/collapse_all.svg", size_px, color)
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
