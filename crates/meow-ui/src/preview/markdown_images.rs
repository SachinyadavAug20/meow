use std::path::Path;

use crate::{theme::Theme, tokens::TEXT_CHROME, view::EditorView};
use gpui::prelude::FluentBuilder;
use gpui::{Background, Context, Div, ObjectFit, ParentElement, Styled, StyledImage, div, px};

/// Maximum image display width inside the 820px reading column (64px padding).
const IMAGE_MAX_WIDTH: f32 = 756.0;

/// Render an image block. Remote (`http://`/`https://`) sources and missing or
/// unreadable local files are never handed to `gpui::img()` (which would hang
/// or OOM on a remote URL); instead a clean inline `[Image: alt]` chip is
/// shown. Local files that exist are rendered natively at their intrinsic
/// aspect ratio.
pub(crate) fn render_image_block(
    view: &mut EditorView,
    _cx: &mut Context<EditorView>,
    theme: &Theme,
    alt: &str,
    src: &str,
    base_dir: Option<&Path>,
) -> Div {
    let resolved = resolve_image_path(src, base_dir);
    let is_remote = src.starts_with("http://") || src.starts_with("https://");
    let usable = !is_remote && resolved.exists();

    // Use cached dimensions if available; never block on synchronous image
    // decode during render. Uncached images render with default placeholder
    // dimensions and load asynchronously via gpui::img(). Dimensions are
    // prefetched asynchronously by [`EditorView::prefetch_image_dimensions`]
    // so subsequent renders use the correct size.
    let nat = view
        .image_dimensions_cache
        .get(&resolved)
        .copied()
        .unwrap_or((IMAGE_MAX_WIDTH, IMAGE_MAX_WIDTH));

    let is_svg = resolved
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("svg"))
        .unwrap_or(false);

    let image_content: Div = if usable {
        // Preserve the natural aspect ratio: cap width at the column max and
        // derive height from the aspect ratio (no fixed short height that
        // clips or squashes the image).
        let display_w = nat.0.min(IMAGE_MAX_WIDTH);
        let display_h = display_w * (nat.1 / nat.0.max(1.0));
        div().child(
            gpui::img(resolved.clone())
                .w(px(display_w))
                .h(px(display_h))
                .object_fit(ObjectFit::Contain),
        )
    } else if is_remote && src.contains("shields.io") {
        // Remote shields.io badges are skipped entirely: never render a
        // placeholder rounded box for them.
        div()
    } else {
        image_fallback_chip(theme, alt, src)
    };

    // SVG images embedded in Markdown sit cleanly on `theme.bg_editor` — omit
    // the heavy `bg_panel` + `border_1` card frame so transparent SVG
    // logos/banners aren't boxed. Raster screenshots (.png/.jpg/.webp) keep
    // the crisp 1px frame.
    let image_surface = if is_svg {
        div().child(image_content)
    } else {
        div()
            .border_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .rounded_none()
            .overflow_hidden()
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .child(image_content)
    };

    // Only render a caption when the alt text is genuinely descriptive
    // (contains a space or is longer than 12 chars) — suppress single-word
    // alt labels like `"meow"` or `"logo"` that duplicate the image itself.
    let has_descriptive_alt =
        !alt.is_empty() && (alt.contains(' ') || alt.chars().count() > 12) && usable;

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .mt(px(6.0))
        .child(image_surface)
        .when(has_descriptive_alt, |this| {
            this.child(
                div()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child(alt.to_string()),
            )
        })
}

/// Fallback chip rendered in place of a remote or missing image.
fn image_fallback_chip(theme: &Theme, alt: &str, src: &str) -> Div {
    let label = if !alt.is_empty() {
        alt.to_string()
    } else {
        format!("[Image: {src}]")
    };
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(320.0))
        .h(px(240.0))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .text_xs()
        .text_color(gpui::rgb(theme.fg_muted))
        .child(label)
}

/// Resolve a (possibly relative) image `src` against `base_dir`.
///
/// Returns the joined path when it exists on disk, otherwise the `src`
/// unchanged (callers treat a non-existent `resolved` as "not usable").
pub(crate) fn resolve_image_path(src: &str, base_dir: Option<&Path>) -> std::path::PathBuf {
    if std::path::Path::new(src).is_absolute() {
        return std::path::PathBuf::from(src);
    }
    if let Some(base) = base_dir {
        let joined = base.join(src);
        if joined.exists() {
            return joined;
        }
    }
    std::path::PathBuf::from(src)
}
