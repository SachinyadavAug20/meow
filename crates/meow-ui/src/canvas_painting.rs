use gpui::px;
use gpui::{
    App, Background, BorderStyle, Bounds, Corners, Edges, Hsla, Pixels, Window, point, size,
};

use meow_core::{HighlightSpan, Mode, Position, utf8::clamp_char_boundary};
use meow_engine::syntax::Highlighter;
use meow_engine::workspace_search::{find_from, smart_case};

use crate::canvas_text::{make_run, sanitize_for_shape};
use crate::theme::Theme;

pub const LINE_NUMBER_WIDTH: f32 = 56.0;
pub const FONT_SIZE: f32 = 14.0;
/// Top padding so the first line isn't jammed against the tab bar.
pub const TOP_PAD: f32 = 8.0;
/// Left padding before column 0 so text never touches the gutter edge.
pub const LEFT_PAD: f32 = 10.0;

/// Paint a filled quad.
pub fn paint_quad(window: &mut Window, bounds: Bounds<Pixels>, color: u32) {
    let quad = gpui::PaintQuad {
        bounds,
        corner_radii: Corners::default(),
        background: Background::from(gpui::rgb(color)),
        border_widths: Edges::default(),
        border_color: Hsla::default(),
        border_style: BorderStyle::default(),
    };
    window.paint_quad(quad);
}

/// Measure the cell width/height for the given font at `FONT_SIZE`.
pub fn measure_cell_metrics(window: &Window, width: f32, height: f32) -> (f32, f32) {
    if width <= 0.0 || height <= 0.0 {
        return (6.0, 12.0);
    }

    let text_system = window.text_system();
    let font = gpui::font("FiraCode Nerd Font");
    let font_id = text_system.resolve_font(&font);
    let font_size = gpui::px(FONT_SIZE);

    let cell_w = text_system
        .advance(font_id, font_size, 'M')
        .map(|s| s.width.to_f64() as f32)
        .unwrap_or(6.0)
        .max(6.0);

    let cell_h = text_system.ascent(font_id, font_size).to_f64() as f32
        + text_system.descent(font_id, font_size).to_f64().abs() as f32;
    let cell_h = cell_h.max(12.0);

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
    let font = gpui::font("FiraCode Nerd Font");
    let runs = vec![make_run(&text, &font, color, false, false)];
    // Monospace digits: right-align with a 4px margin inside the gutter.
    let x = origin_x + LINE_NUMBER_WIDTH - 4.0 - (text.chars().count() as f32) * cell_w;
    if let Some((shaped_text, runs)) = sanitize_for_shape(&text, &runs) {
        let shaped = window
            .text_system()
            .shape_line(shaped_text, gpui::px(FONT_SIZE), &runs, None);
        let _ = shaped.paint(gpui::point(px(x), px(y)), gpui::px(FONT_SIZE), window, cx);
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
    _cell_w: f32,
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

    if let Some((text, runs)) = sanitize_for_shape(&row_text, &runs) {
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
}

/// Paint search-match highlights for every visible occurrence of `pattern` on
/// each visible line. The occurrence under the cursor is painted with the
/// accent color; all others use `theme.search_match`.
#[allow(clippy::too_many_arguments)]
pub fn paint_search_highlights(
    window: &mut Window,
    visible_lines: &[(usize, String, Vec<HighlightSpan>)],
    cursor_pos: Position,
    search_pattern: &str,
    code_x: f32,
    cell_w: f32,
    cell_h: f32,
    origin_y: f32,
    scroll_top: usize,
    h: f32,
    theme: &Theme,
) {
    const TOP_PAD: f32 = 8.0;
    let case_sensitive = smart_case(search_pattern);
    let pat_len = search_pattern.chars().count();
    for (row, line_text, _) in visible_lines.iter() {
        let row_y = origin_y + TOP_PAD + (*row as f32 - scroll_top as f32) * cell_h;
        if row_y < origin_y || row_y >= origin_y + h {
            continue;
        }
        let mut start = 0;
        while let Some(col) = find_from(line_text, search_pattern, start, case_sensitive) {
            let end = col + pat_len;
            let is_current =
                *row == cursor_pos.line && cursor_pos.col >= col && cursor_pos.col < end;
            let color = if is_current {
                theme.search_current
            } else {
                theme.search_match
            };
            paint_quad(
                window,
                Bounds::new(
                    point(px(code_x + col as f32 * cell_w), px(row_y)),
                    size(px((end - col) as f32 * cell_w), px(cell_h)),
                ),
                color,
            );
            start = end;
        }
    }
}

/// Paint the text cursor for the given Vim mode.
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
    visible_lines: &[(usize, String, Vec<HighlightSpan>)],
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
                && let Some((_, line_text, _)) =
                    visible_lines.iter().find(|(r, _, _)| *r == cursor_pos.line)
                && let Some(ch) = line_text.chars().nth(cursor_pos.col)
                && ch != ' '
            {
                let runs = vec![make_run(
                    &ch.to_string(),
                    font,
                    theme.background,
                    false,
                    false,
                )];
                if let Some((text, runs)) = sanitize_for_shape(&ch.to_string(), &runs) {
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
