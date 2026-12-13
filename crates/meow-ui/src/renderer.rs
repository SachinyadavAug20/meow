use gpui::{
    Background, Bounds, Hsla, PaintQuad, SharedString, Styled, TextRun, UnderlineStyle, point, px,
    size,
};
use meow_core::{Cell, CursorShape, CursorState, DefaultColors, GridBuffer, HighlightAttr};

const FONT_SIZE: f32 = 14.0;
const MIN_CELL_W: f32 = 6.0;
const MIN_CELL_H: f32 = 12.0;

/// Build the grid element that renders a `GridBuffer` onto a low-level canvas.
///
/// The canvas is given a definite, full size (`size_full` + `flex_1`) so it never
/// collapses to `0.0px` height inside a flex parent. Cell metrics are measured from a
/// real resolved monospace font and `(cols, rows)` are derived from the actual paint
/// bounds, clamped to a sane minimum.
pub fn grid_element(grid: &GridBuffer) -> impl gpui::IntoElement {
    let grid_data = grid.cells().to_vec();
    let cursor = grid.cursor();
    let cursor_shape = grid.cursor_shape();
    let default_colors = grid.default_colors();
    let rows = grid.rows();
    let cols = grid.cols();

    let debug = std::env::var("MEOW_DEBUG").is_ok();

    gpui::canvas(
        move |bounds, window, _cx| {
            let width = bounds.size.width.to_f64() as f32;
            let height = bounds.size.height.to_f64() as f32;

            // Measure real cell metrics from a resolved monospace font so that
            // cell_w / cell_h are never 0.0.
            let (cell_width, line_height) = measure_cell_metrics(window, width, height);

            if debug {
                eprintln!(
                    "MEOW_DEBUG: prepaint bounds={:.1}x{:.1} cell_w={:.1} cell_h={:.1} cols={} rows={}",
                    width, height, cell_width, line_height, cols, rows
                );
            }

            GridPrepaintData {
                cell_width,
                line_height,
                cols: cols as u32,
                rows: rows as u32,
                default_colors,
                cursor,
                cursor_shape,
                grid_data,
            }
        },
        move |bounds, data, window, cx| {
            if debug {
                eprintln!(
                    "MEOW_DEBUG: paint bounds=({},{}) size={:.1}x{:.1} cols={} rows={}",
                    bounds.origin.x,
                    bounds.origin.y,
                    bounds.size.width,
                    bounds.size.height,
                    data.cols,
                    data.rows
                );
            }

            // Only paint when we have valid, non-zero dimensions.
            if data.cell_width <= 0.0 || data.line_height <= 0.0 {
                return;
            }

            // Paint the full bounds background with the theme/default background.
            let bg = gpui::rgb(data.default_colors.bg);
            let fill = Background::from(bg);
            let quad = PaintQuad {
                bounds,
                corner_radii: gpui::Corners::default(),
                background: fill,
                border_widths: gpui::Edges::default(),
                border_color: Hsla::default(),
                border_style: gpui::BorderStyle::default(),
            };
            window.paint_quad(quad);

            let cell_w = data.cell_width;
            let cell_h = data.line_height;
            let cols = data.cols as usize;
            let origin_x = bounds.origin.x.to_f64() as f32;
            let origin_y = bounds.origin.y.to_f64() as f32;

            let mut non_space_count = 0;

            // Resolve a monospace font once for the whole grid.
            let font = gpui::font("FiraCode Nerd Font");

            for row in 0..data.rows as usize {
                let y = origin_y + row as f32 * cell_h;
                let start = row * cols;
                let end = start + cols;
                let cells = &data.grid_data[start..end];

                // --- Paint per-cell background quads (non-default backgrounds) ---
                let mut byte_offset: f32 = 0.0;
                for cell in cells {
                    let ch = cell.char;
                    let char_len = ch.len_utf8() as f32;
                    if ch != ' ' {
                        non_space_count += 1;
                    }

                    if !cell.attr.is_default()
                        && let Some(bg_val) = cell.attr.bg
                    {
                        let bg_color = gpui::rgb(bg_val);
                        let fill = Background::from(bg_color);
                        let cell_rect = Bounds::new(
                            point(px(origin_x + byte_offset), px(y)),
                            size(px(char_len * cell_w), px(cell_h)),
                        );
                        let quad = PaintQuad {
                            bounds: cell_rect,
                            corner_radii: gpui::Corners::default(),
                            background: fill,
                            border_widths: gpui::Edges::default(),
                            border_color: Hsla::default(),
                            border_style: gpui::BorderStyle::default(),
                        };
                        window.paint_quad(quad);
                    }

                    byte_offset += char_len;
                }

                // --- Build text runs, grouping consecutive cells with identical
                //     HighlightAttr into a single TextRun for efficient shaping. ---
                let mut runs: Vec<TextRun> = Vec::with_capacity(cols);

                let push_run = |runs: &mut Vec<TextRun>, text: &str, attr: &HighlightAttr| {
                    if text.is_empty() {
                        return;
                    }
                    let fg = attr.fg.unwrap_or(data.default_colors.fg);
                    runs.push(TextRun {
                        len: text.len(),
                        font: font.clone(),
                        color: gpui::rgb(fg).into(),
                        background_color: None,
                        underline: if attr.underline {
                            Some(UnderlineStyle {
                                thickness: px(1.0),
                                ..Default::default()
                            })
                        } else {
                            None
                        },
                        strikethrough: None,
                    });
                };

                let mut run_start = 0;
                let mut current_attr = &cells[0].attr;
                for (i, cell) in cells.iter().enumerate() {
                    if cell.attr != *current_attr {
                        // Flush the run for [run_start, i).
                        let segment: String = cells[run_start..i]
                            .iter()
                            .map(|c| c.char)
                            .collect();
                        push_run(&mut runs, &segment, current_attr);
                        run_start = i;
                        current_attr = &cell.attr;
                    }
                }
                // Flush the final run.
                let segment: String = cells[run_start..]
                    .iter()
                    .map(|c| c.char)
                    .collect();
                push_run(&mut runs, &segment, current_attr);

                let row_text: String = cells.iter().map(|c| c.char).collect();

                // Shape and paint the row.
                if !row_text.is_empty() {
                    let text = SharedString::new(row_text);
                    let shaped = window
                        .text_system()
                        .shape_line(text, gpui::px(FONT_SIZE), &runs, None);
                    let _ = shaped.paint(
                        point(px(origin_x), px(y)),
                        gpui::px(cell_h),
                        window,
                        cx,
                    );
                }
            }

            // Paint cursor.
            if data.cursor.visible {
                let cx_ = origin_x + data.cursor.col as f32 * cell_w;
                let cy = origin_y + data.cursor.row as f32 * cell_h;
                let cursor_color = gpui::rgb(0x7aa2f7);

                let cursor_rect = match data.cursor_shape {
                    CursorShape::Block => {
                        Bounds::new(point(px(cx_), px(cy)), size(px(cell_w), px(cell_h)))
                    }
                    CursorShape::Vertical => {
                        Bounds::new(point(px(cx_), px(cy)), size(px(2.0), px(cell_h)))
                    }
                    CursorShape::Horizontal => Bounds::new(
                        point(px(cx_), px(cy + cell_h - 2.0)),
                        size(px(cell_w), px(2.0)),
                    ),
                };
                let fill = Background::from(cursor_color);
                let quad = PaintQuad {
                    bounds: cursor_rect,
                    corner_radii: gpui::Corners::default(),
                    background: fill,
                    border_widths: gpui::Edges::default(),
                    border_color: Hsla::default(),
                    border_style: gpui::BorderStyle::default(),
                };
                window.paint_quad(quad);
            }

            if debug {
                eprintln!("MEOW_DEBUG: paint done non_space_cells={}", non_space_count);
            }
        },
    )
    .size_full()
    .flex_1()
}

struct GridPrepaintData {
    cell_width: f32,
    line_height: f32,
    cols: u32,
    rows: u32,
    default_colors: DefaultColors,
    cursor: CursorState,
    cursor_shape: CursorShape,
    grid_data: Vec<Cell>,
}

/// Measure real cell dimensions from a resolved monospace font.
///
/// Falls back to safe minimums when the font cannot be resolved or bounds are invalid,
/// guaranteeing `cell_w >= MIN_CELL_W` and `cell_h >= MIN_CELL_H`.
fn measure_cell_metrics(window: &gpui::Window, width: f32, height: f32) -> (f32, f32) {
    if width <= 0.0 || height <= 0.0 {
        return (MIN_CELL_W, MIN_CELL_H);
    }

    let text_system = window.text_system();
    let font = gpui::font("FiraCode Nerd Font");
    let font_id = text_system.resolve_font(&font);
    let font_size = gpui::px(FONT_SIZE);

    // Cell width: advance of a capital "M" (monospace -> every cell is this wide).
    let cell_w = text_system
        .advance(font_id, font_size, 'M')
        .map(|s| s.width.to_f64() as f32)
        .unwrap_or(MIN_CELL_W)
        .max(MIN_CELL_W);

    // Cell height: ascent + |descent| (real line height).
    let cell_h = text_system.ascent(font_id, font_size).to_f64() as f32
        + text_system.descent(font_id, font_size).to_f64().abs() as f32;
    let cell_h = cell_h.max(MIN_CELL_H);

    (cell_w, cell_h)
}
