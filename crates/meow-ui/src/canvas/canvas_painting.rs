use gpui::px;
use gpui::{
    App, Background, BorderStyle, Bounds, Corners, Edges, Hsla, Pixels, Window, point, size,
};

use meow_core::{HighlightSpan, utf8::clamp_char_boundary};

use crate::canvas::canvas_text::{make_run, sanitize_for_shape};
use crate::theme::Theme;

pub const LINE_NUMBER_WIDTH: f32 = 56.0;
pub const FONT_SIZE: f32 = 14.0;
/// Gutter line-number font size: smaller than code text so line numbers recede
/// and never compete with the code (12.5px monospace, regular weight).
pub const GUTTER_FONT_SIZE: f32 = 12.5;
/// Top padding so the first line isn't jammed against the tab bar.
pub const TOP_PAD: f32 = 8.0;
/// Left padding before column 0 (i.e. right padding of the gutter) so text
/// never touches the gutter edge — 8px of air between gutter and code.
pub const LEFT_PAD: f32 = 8.0;

/// Paint a filled quad.
pub fn paint_quad(window: &mut Window, bounds: Bounds<Pixels>, color: u32) {
    paint_quad_rgba(
        window,
        bounds,
        gpui::Rgba {
            r: ((color >> 16) & 0xff) as f32 / 255.0,
            g: ((color >> 8) & 0xff) as f32 / 255.0,
            b: (color & 0xff) as f32 / 255.0,
            a: 1.0,
        },
    );
}

/// Paint a filled quad with an explicit alpha channel (e.g. a subtle active-line
/// overlay `rgba(255,255,255,0.035)`).
pub fn paint_quad_rgba(window: &mut Window, bounds: Bounds<Pixels>, color: gpui::Rgba) {
    let quad = gpui::PaintQuad {
        bounds,
        corner_radii: Corners::default(),
        background: Background::from(color),
        border_widths: Edges::default(),
        border_color: Hsla::default(),
        border_style: BorderStyle::default(),
    };
    window.paint_quad(quad);
}

/// Paint a 1px vertical column-ruler guide at `column` (1-based character
/// column), measured from `code_x` (start of code text). Spans the visible
/// viewport height. Hidden when `column` is 0 (ruler off).
pub fn paint_column_ruler(
    window: &mut Window,
    column: usize,
    code_x: f32,
    cell_w: f32,
    origin_y: f32,
    height: f32,
    theme: &Theme,
) {
    if column == 0 {
        return;
    }
    let x = code_x + (column as f32) * cell_w;
    let y = origin_y + TOP_PAD;
    paint_quad(
        window,
        Bounds::new(point(px(x), px(y)), size(px(1.0), px(height))),
        theme.border_subtle,
    );
}

/// Measure the cell width/height for the active font size and line height.
///
/// `font_family` is the active theme's `code_font` (e.g. "JetBrainsMono Nerd
/// Font"), never a hardcoded fallback — measuring with the wrong font makes
/// `col * cell_w` drift from the shaped glyph positions by ~8px by column 49,
/// producing ghost double characters and misaligned cursors.
///
/// This is the single source of truth for `(cell_w, cell_h)`. Both
/// `view_render.rs` and `canvas.rs` / `canvas_editor.rs` must call it with the
/// same `font_size` and `line_height` so the row count the canvas paints
/// matches the row count the viewport expects (no blank strip below the last
/// line).
///
/// `cell_h` is `(ascent + |descent|) * line_height`, floored at 12.0px.
pub fn measure_cell_metrics(
    window: &Window,
    font_family: &str,
    font_size: f32,
    line_height: f32,
) -> (f32, f32) {
    let text_system = window.text_system();
    let font = gpui::font(font_family.to_string());
    let font_id = text_system.resolve_font(&font);
    let font_size_px = gpui::px(font_size);

    let cell_w = {
        let shaped = text_system.shape_line(
            gpui::SharedString::new("MMMMMMMMMM"),
            font_size_px,
            &[],
            None,
        );
        // Measure from shaping "MMMMMMMMMM" (10 chars) and divide by 10
        // to get the per-character advance width for monospace fonts.
        shaped.x_for_index("MMMMMMMMMM".len()).to_f64() as f32 / 10.0
    }
    .max(6.0);

    let cell_h = text_system.ascent(font_id, font_size_px).to_f64() as f32
        + text_system.descent(font_id, font_size_px).to_f64().abs() as f32;
    let cell_h = (cell_h * line_height).max(12.0);

    (cell_w, cell_h)
}

/// Paint one highlighted line row.
#[allow(clippy::too_many_arguments)]
pub fn paint_row_owned(
    window: &mut gpui::Window,
    cx: &mut App,
    line_text: &str,
    spans: &[HighlightSpan],
    origin_x: f32,
    y: f32,
    cell_w: f32,
    cell_h: f32,
    font: &gpui::Font,
    scroll_left: usize,
    theme: &Theme,
    cursor_line_idx: Option<usize>,
    current_line_idx: usize,
) {
    // `origin_x` already accounts for gutter + left padding.
    // All span byte offsets are char boundaries (guaranteed by the syntax
    // highlighters), but we clamp defensively so slicing can never panic.
    let mut runs: Vec<gpui::TextRun> = Vec::new();
    let mut last_end = 0;
    for span in spans {
        let start = clamp_char_boundary(line_text, span.start_byte);
        let end = clamp_char_boundary(line_text, span.end_byte);
        if start > last_end {
            let segment = &line_text[last_end..start];
            runs.push(make_run(segment, font, theme.foreground, false, false));
        }
        if end > start {
            let segment = &line_text[start..end];
            runs.push(make_run(
                segment,
                font,
                theme.syntax_color(span.kind),
                span.kind == meow_core::TokenKind::Comment,
                false,
            ));
        }
        last_end = end;
    }
    if last_end < line_text.len() {
        let segment = &line_text[last_end..];
        runs.push(make_run(segment, font, theme.foreground, false, false));
    }

    // `scroll_left` is always 0 at the only call site (`paint_text_rows`),
    // so `line_text` is already the exact segment to paint. Avoid a
    // per-frame String allocation by painting it directly instead of
    // cloning via `chars().skip(scroll_left).collect()`.
    let row_text = line_text;

    if let Some((text, runs)) = sanitize_for_shape(row_text, &runs, theme.foreground, font) {
        let shaped = window
            .text_system()
            .shape_line(text, gpui::px(FONT_SIZE), &runs, None);
        let _ = shaped.paint(
            gpui::point(px(origin_x), px(y)),
            gpui::px(cell_h),
            window,
            cx,
        );
    }

    // Indent guides: subtle 1px vertical lines at every 4-column stop inside
    // leading whitespace (skipped on column 0). The cursor line's enclosing
    // indent guide is highlighted in `theme.border_active`.
    crate::canvas::canvas_indent::paint_indent_guides(
        window,
        line_text,
        origin_x,
        y,
        cell_h,
        cell_w,
        scroll_left,
        theme,
        cursor_line_idx,
        current_line_idx,
    );
}

/// Paint the syntax-highlighted text rows for the editor canvas.
///
/// Paints each visible row using the shaped-line cache when available, falling
/// back to `paint_row_owned`. `top_pad` is the vertical offset of the first row.
#[allow(clippy::too_many_arguments)]
pub fn paint_text_rows(
    window: &mut Window,
    cx: &mut gpui::App,
    visible_lines: &[crate::canvas::canvas_row::CanvasRow],
    shaped_lines: &[gpui::ShapedLine],
    code_x: f32,
    cell_w: f32,
    cell_h: f32,
    origin_y: f32,
    top_pad: f32,
    viewport_h: f32,
    font: &gpui::Font,
    cursor_row_idx: Option<usize>,
    theme: &crate::theme::Theme,
) {
    let visible_rows = ((viewport_h / cell_h).max(1.0)) as usize;
    for i in 0..visible_rows {
        if i >= visible_lines.len() {
            break;
        }
        let row = &visible_lines[i];
        let row_y = origin_y + top_pad + (i as f32) * cell_h;
        if let Some(shaped) = shaped_lines.get(i)
            && !shaped.text.is_empty()
        {
            let _ = shaped.paint(
                gpui::point(px(code_x), px(row_y)),
                gpui::px(cell_h),
                window,
                cx,
            );
            continue;
        }
        paint_row_owned(
            window,
            cx,
            &row.text,
            &row.spans,
            code_x,
            row_y,
            cell_w,
            cell_h,
            font,
            0, // scroll_left: text is already sliced to the segment
            theme,
            cursor_row_idx,
            i,
        );
    }
}

/// Paint a muted inline inlay-hint chip at `(x, y)` (baseline), spanning roughly
/// `label.len() * cell_w` wide and `cell_h` tall. Drawn with `theme.text_muted`
/// text on a subtle `theme.bg_elevated` chip so it reads as annotation, not
/// buffer text, and never interferes with the cursor or hit-testing.
/// (The label text itself is rendered by the caller's text layer; this draws
/// the chip background.)
pub(crate) fn paint_inlay_hint(
    window: &mut Window,
    x: f32,
    y: f32,
    cell_h: f32,
    _label: &str,
    theme: &Theme,
) {
    let pad = 2.0;
    let w = (_label.len() as f32 + 2.0 * pad) * cell_h * 0.55;
    paint_quad(
        window,
        Bounds::new(
            point(px(x - pad * cell_h * 0.5), px(y - cell_h * 0.25)),
            size(px(w), px(cell_h)),
        ),
        theme.bg_elevated,
    );
}
