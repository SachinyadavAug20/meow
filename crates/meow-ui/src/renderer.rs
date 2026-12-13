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
///
/// All painting is guarded against empty grids, zero dimensions, and out-of-range
/// slices so `paint` can **never** panic mid-resize.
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

            // Guard against empty grid.
            if data.cols == 0 || data.rows == 0 || data.grid_data.is_empty() {
                return;
            }

            let cell_w = data.cell_width;
            let cell_h = data.line_height;
            let cols = data.cols as usize;
            let rows = data.rows as usize;
            let origin_x = bounds.origin.x.to_f64() as f32;
            let origin_y = bounds.origin.y.to_f64() as f32;

            // Clamp rows/cols to the actual grid data size to avoid out-of-range panics.
            let paint_rows = rows.min(data.grid_data.len() / cols.max(1));

            let mut non_space_count = 0;

            // Resolve a monospace font once for the whole grid.
            let font = gpui::font("FiraCode Nerd Font");

            // --- Paint the full bounds background with the default background. ---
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

            for row in 0..paint_rows {
                let y = origin_y + row as f32 * cell_h;
                let start = row * cols;
                let end = (start + cols).min(data.grid_data.len());
                let cells = &data.grid_data[start..end];

                if cells.is_empty() {
                    continue;
                }

                // --- Paint per-cell background runs (non-default backgrounds).
                //     Merge horizontally adjacent cells with the same non-default
                //     background color into a single paint_quad call.
                //     Position uses COLUMN INDEX, not UTF-8 byte offset. ---
                let mut col_idx: usize = 0;
                while col_idx < cells.len() {
                    let cell = &cells[col_idx];
                    if cell.attr.is_default() {
                        col_idx += 1;
                        continue;
                    }
                    let Some(bg_val) = cell.attr.bg else {
                        col_idx += 1;
                        continue;
                    };
                    let run_start = col_idx;
                        // Extend the run while the next cell has the same background.
                        let mut run_end = col_idx + 1;
                        while run_end < cells.len() {
                            let next = &cells[run_end];
                            if !next.attr.is_default()
                                && next.attr.bg == Some(bg_val)
                            {
                                run_end += 1;
                            } else {
                                break;
                            }
                        }
                        let run_width = (run_end - run_start) as f32 * cell_w;
                        let cell_rect = Bounds::new(
                            point(
                                px(origin_x + run_start as f32 * cell_w),
                                px(y),
                            ),
                            size(px(run_width), px(cell_h)),
                        );
                        let quad = PaintQuad {
                            bounds: cell_rect,
                            corner_radii: gpui::Corners::default(),
                            background: Background::from(gpui::rgb(bg_val)),
                            border_widths: gpui::Edges::default(),
                            border_color: Hsla::default(),
                            border_style: gpui::BorderStyle::default(),
                        };
                        window.paint_quad(quad);
                        col_idx = run_end;
                }

                // --- Build text runs, grouping consecutive cells with identical
                //     HighlightAttr into a single TextRun for efficient shaping. ---
                let mut runs: Vec<TextRun> = Vec::with_capacity(cells.len());

                let push_run = |runs: &mut Vec<TextRun>, text: &str, attr: &HighlightAttr, default_colors: &DefaultColors, base_font: &gpui::Font| {
                    if text.is_empty() {
                        return;
                    }
                    // Support `reverse`: swap fg and bg.
                    let (fg, bg) = if attr.reverse {
                        (
                            attr.bg.unwrap_or(default_colors.bg),
                            attr.fg.unwrap_or(default_colors.fg),
                        )
                    } else {
                        (
                            attr.fg.unwrap_or(default_colors.fg),
                            attr.bg.unwrap_or(default_colors.bg),
                        )
                    };
                    let mut font = base_font.clone();
                    if attr.bold {
                        font = font.bold();
                    }
                    if attr.italic {
                        font = font.italic();
                    }
                    runs.push(TextRun {
                        len: text.len(),
                        font,
                        color: gpui::rgb(fg).into(),
                        background_color: Some(gpui::rgb(bg).into()),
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
                        push_run(
                            &mut runs,
                            &segment,
                            current_attr,
                            &data.default_colors,
                            &font,
                        );
                        run_start = i;
                        current_attr = &cell.attr;
                    }
                }
                // Flush the final run.
                let segment: String = cells[run_start..]
                    .iter()
                    .map(|c| c.char)
                    .collect();
                push_run(
                    &mut runs,
                    &segment,
                    current_attr,
                    &data.default_colors,
                    &font,
                );

                // Count non-space cells.
                for cell in cells {
                    if cell.char != ' ' {
                        non_space_count += 1;
                    }
                }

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

            // --- Paint cursor.
            //     Block cursor is painted UNDER the character by first filling the
            //     cell with the cursor color, then re-painting the character with the
            //     background color so it stays readable. ---
            if data.cursor.visible && data.cursor.row < rows && data.cursor.col < cols {
                let cursor_row = data.cursor.row;
                let cursor_col = data.cursor.col;
                let start = cursor_row * cols;
                let end = (start + cols).min(data.grid_data.len());
                let cells = &data.grid_data[start..end];

                if cursor_col < cells.len() {
                    let cursor_cell = &cells[cursor_col];
                    let cx_ = origin_x + cursor_col as f32 * cell_w;
                    let cy = origin_y + cursor_row as f32 * cell_h;

                    let cursor_color = gpui::rgb(0x7aa2f7);
                    match data.cursor_shape {
                        CursorShape::Block => {
                            // Paint the cursor quad under the character.
                            let quad = PaintQuad {
                                bounds: Bounds::new(
                                    point(px(cx_), px(cy)),
                                    size(px(cell_w), px(cell_h)),
                                ),
                                corner_radii: gpui::Corners::default(),
                                background: Background::from(cursor_color),
                                border_widths: gpui::Edges::default(),
                                border_color: Hsla::default(),
                                border_style: gpui::BorderStyle::default(),
                            };
                            window.paint_quad(quad);

                            // Re-paint the character under the cursor with the
                            // background color so it remains readable.
                            let ch = cursor_cell.char;
                            if ch != ' ' {
                                let mut runs = Vec::new();
                                let fg = gpui::rgb(data.default_colors.bg);
                                runs.push(TextRun {
                                    len: ch.len_utf8(),
                                    font: font.clone(),
                                    color: fg.into(),
                                    background_color: None,
                                    underline: None,
                                    strikethrough: None,
                                });
                                let text = SharedString::new(ch.to_string());
                                let shaped = window
                                    .text_system()
                                    .shape_line(text, gpui::px(FONT_SIZE), &runs, None);
                                let _ = shaped.paint(
                                    point(px(cx_), px(cy)),
                                    gpui::px(cell_h),
                                    window,
                                    cx,
                                );
                            }
                        }
                        CursorShape::Vertical => {
                            let quad = PaintQuad {
                                bounds: Bounds::new(
                                    point(px(cx_), px(cy)),
                                    size(px(2.0), px(cell_h)),
                                ),
                                corner_radii: gpui::Corners::default(),
                                background: Background::from(cursor_color),
                                border_widths: gpui::Edges::default(),
                                border_color: Hsla::default(),
                                border_style: gpui::BorderStyle::default(),
                            };
                            window.paint_quad(quad);
                        }
                        CursorShape::Horizontal => {
                            let quad = PaintQuad {
                                bounds: Bounds::new(
                                    point(px(cx_), px(cy + cell_h - 2.0)),
                                    size(px(cell_w), px(2.0)),
                                ),
                                corner_radii: gpui::Corners::default(),
                                background: Background::from(cursor_color),
                                border_widths: gpui::Edges::default(),
                                border_color: Hsla::default(),
                                border_style: gpui::BorderStyle::default(),
                            };
                            window.paint_quad(quad);
                        }
                    };
                }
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
