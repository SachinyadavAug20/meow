use gpui::px;
use gpui::{
    App, Background, BorderStyle, Bounds, Corners, Edges, FontWeight, Hsla, Pixels, Window,
};

use meow_core::{HighlightSpan, Mode, Position, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;

use crate::canvas_row::CanvasRow;
use crate::canvas_text::{make_run, sanitize_for_shape};
use crate::theme::Theme;

pub const LINE_NUMBER_WIDTH: f32 = 56.0;
pub const FONT_SIZE: f32 = 14.0;
/// Gutter line-number font size: smaller than code text so line numbers recede
/// and never compete with the code (12.5px monospace, regular weight).
pub const GUTTER_FONT_SIZE: f32 = 12.5;
/// Top padding so the first line isn't jammed against the tab bar.
pub const TOP_PAD: f32 = 8.0;
/// Left padding before column 0 (i.e. right padding of the gutter) so text
/// never touches the gutter edge — 14px of air between gutter and code.
pub const LEFT_PAD: f32 = 14.0;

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

/// Measure the cell width/height for the active font size and line height.
///
/// This is the single source of truth for `(cell_w, cell_h)`. Both
/// `view_render.rs` and `canvas.rs` / `canvas_editor.rs` must call it with the
/// same `font_size` and `line_height` so the row count the canvas paints
/// matches the row count the viewport expects (no blank strip below the last
/// line).
///
/// `cell_h` is `(ascent + |descent|) * line_height`, floored at 12.0px.
pub fn measure_cell_metrics(window: &Window, font_size: f32, line_height: f32) -> (f32, f32) {
    let text_system = window.text_system();
    let font = gpui::font("FiraCode Nerd Font");
    let font_id = text_system.resolve_font(&font);
    let font_size_px = gpui::px(font_size);

    let cell_w = text_system
        .advance(font_id, font_size_px, 'M')
        .map(|s| s.width.to_f64() as f32)
        .unwrap_or(6.0)
        .max(6.0);

    let cell_h = text_system.ascent(font_id, font_size_px).to_f64() as f32
        + text_system.descent(font_id, font_size_px).to_f64().abs() as f32;
    let cell_h = (cell_h * line_height).max(12.0);

    (cell_w, cell_h)
}

/// Paint one line number in the gutter, right-aligned.
///
/// When `relative` is true and this is not the cursor line, shows the distance
/// to the cursor line; otherwise shows the absolute 1-based line number.
#[allow(clippy::too_many_arguments)]
pub fn paint_line_number(
    window: &mut Window,
    cx: &mut App,
    number: usize,
    relative: bool,
    cursor_line: usize,
    active: bool,
    origin_x: f32,
    y: f32,
    cell_w: f32,
    theme: &Theme,
) {
    let display = if relative && number != cursor_line {
        number.abs_diff(cursor_line)
    } else {
        number
    };
    let text = format!("{}", display);
    let color = if active {
        theme.gutter_active
    } else {
        theme.gutter_fg
    };
    // Line numbers always render in regular weight (never bold) so they recede
    // behind the code; active vs inactive is distinguished by color alone.
    let weight = FontWeight::NORMAL;
    // Strictly right-aligned inside the gutter with a 4px inner margin so the
    // digits never touch the gutter's right edge.
    let x = origin_x + LINE_NUMBER_WIDTH - 4.0 - (text.chars().count() as f32) * cell_w;
    let font = gpui::font(theme.code_font.clone());
    let runs = vec![make_run(
        &text,
        &font,
        color,
        false,
        weight == FontWeight::BOLD,
    )];
    if let Some((shaped_text, runs)) = sanitize_for_shape(&text, &runs, color) {
        let shaped =
            window
                .text_system()
                .shape_line(shaped_text, gpui::px(GUTTER_FONT_SIZE), &runs, None);
        let _ = shaped.paint(
            gpui::point(px(x), px(y)),
            gpui::px(GUTTER_FONT_SIZE),
            window,
            cx,
        );
    }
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
                Highlighter::color_for(span.kind),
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

    let row_text: String = line_text.chars().skip(scroll_left).collect();

    if let Some((text, runs)) = sanitize_for_shape(&row_text, &runs, theme.foreground) {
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
    // leading whitespace (skipped on column 0).
    crate::canvas_indent::paint_indent_guides(
        window,
        line_text,
        origin_x,
        y,
        cell_h,
        cell_w,
        scroll_left,
        theme,
    );
}

/// Paint the text cursor for the given Vim mode.
///
/// `cursor_row` is the `CanvasRow` (visual segment) containing the cursor, so
/// the cursor can paint the character under it even when the line is wrapped.
#[allow(clippy::too_many_arguments)]
pub fn paint_cursor(
    window: &mut Window,
    cx: &mut App,
    cursor_x: f32,
    cursor_y: f32,
    cell_w: f32,
    cell_h: f32,
    vim_mode: Mode,
    cursor_visible: bool,
    line_count: usize,
    cursor_row: Option<&CanvasRow>,
    cursor_pos: Position,
    theme: &Theme,
    font: &gpui::Font,
) {
    if !cursor_visible {
        return;
    }
    let cursor_color = theme.cursor;
    match vim_mode {
        Mode::Normal | Mode::Visual | Mode::VisualLine => {
            paint_quad(
                window,
                Bounds::new(
                    gpui::point(px(cursor_x), px(cursor_y)),
                    gpui::size(px(cell_w), px(cell_h)),
                ),
                cursor_color,
            );
            if cursor_pos.line < line_count
                && let Some(row) = cursor_row
                && let Some(ch) = row.text.chars().nth(cursor_pos.col - row.start_char)
                && ch != ' '
            {
                let runs = vec![make_run(
                    &ch.to_string(),
                    font,
                    theme.background,
                    false,
                    false,
                )];
                if let Some((text, runs)) =
                    sanitize_for_shape(&ch.to_string(), &runs, theme.background)
                {
                    let shaped =
                        window
                            .text_system()
                            .shape_line(text, gpui::px(FONT_SIZE), &runs, None);
                    let _ = shaped.paint(
                        gpui::point(px(cursor_x), px(cursor_y)),
                        gpui::px(cell_h),
                        window,
                        cx,
                    );
                }
            }
        }
        Mode::Insert | Mode::Replace => {
            let width = if matches!(vim_mode, Mode::Replace) {
                cell_w
            } else {
                2.0
            };
            let height = if matches!(vim_mode, Mode::Replace) {
                2.0
            } else {
                cell_h
            };
            let y_offset = if matches!(vim_mode, Mode::Replace) {
                cursor_y + cell_h - 2.0
            } else {
                cursor_y
            };
            paint_quad(
                window,
                Bounds::new(
                    gpui::point(px(cursor_x), px(y_offset)),
                    gpui::size(px(width), px(height)),
                ),
                cursor_color,
            );
        }
        _ => {}
    }
}
