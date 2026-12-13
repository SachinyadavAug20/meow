use gpui::{
    Background, Bounds, Hsla, PaintQuad, ParentElement, SharedString, Styled, TextRun, point, px,
    size,
};
use meow_core::{Cell, CursorShape, CursorState, DefaultColors, GridBuffer};

pub fn grid_element(grid: &GridBuffer) -> impl gpui::IntoElement {
    let grid_data = grid.cells().to_vec();
    let cursor = grid.cursor();
    let cursor_shape = grid.cursor_shape();
    let default_colors = grid.default_colors();
    let rows = grid.rows();
    let cols = grid.cols();

    let debug = std::env::var("MEOW_DEBUG").is_ok();

    gpui::div().size_full().child(gpui::canvas(
        move |bounds, _window, _cx| {
            let width = bounds.size.width.to_f64() as f32;
            let height = bounds.size.height.to_f64() as f32;
            // Only compute cell dimensions when bounds are valid
            let (cell_width, line_height) = if width > 0.0 && height > 0.0 {
                (width / cols as f32, height / rows as f32)
            } else {
                (0.0, 0.0)
            };

            if debug {
                eprintln!(
                    "MEOW_DEBUG: prepaint bounds={:?}x{:?} cell_w={} cell_h={} cols={} rows={}",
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
                    "MEOW_DEBUG: paint bounds=({},{}) size={}x{} cols={} rows={}",
                    bounds.origin.x,
                    bounds.origin.y,
                    bounds.size.width,
                    bounds.size.height,
                    data.cols,
                    data.rows
                );
            }

            // Only paint when we have valid dimensions
            if data.cell_width <= 0.0 || data.line_height <= 0.0 {
                return;
            }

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

            for row in 0..data.rows as usize {
                let y = origin_y + row as f32 * cell_h;
                let start = row * cols;
                let end = start + cols;
                let cells = &data.grid_data[start..end];

                // Build row text and runs
                let mut row_text = String::with_capacity(cols);
                let mut runs: Vec<TextRun> = Vec::with_capacity(cols);
                let mut byte_offset = 0;

                for cell in cells {
                    let ch = cell.char;
                    let char_len = ch.len_utf8();
                    if ch != ' ' {
                        non_space_count += 1;
                    }
                    row_text.push(ch);

                    // Paint background quad for non-default cells
                    if !cell.attr.is_default()
                        && let Some(bg_val) = cell.attr.bg
                    {
                        let bg_color = gpui::rgb(bg_val);
                        let fill = Background::from(bg_color);
                        let cell_rect = Bounds::new(
                            point(px(origin_x + byte_offset as f32 * cell_w), px(y)),
                            size(px(char_len as f32 * cell_w), px(cell_h)),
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

                    let fg = cell.attr.fg.unwrap_or(data.default_colors.fg);
                    let color = gpui::rgb(fg);
                    let font = gpui::font("FiraCode Nerd Font");
                    runs.push(TextRun {
                        len: char_len,
                        font,
                        color: color.into(),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    });

                    byte_offset += char_len;
                }

                // Shape and paint the row
                if !row_text.is_empty() {
                    let text = SharedString::new(row_text);
                    let shaped = window
                        .text_system()
                        .shape_line(text, gpui::px(14.0), &runs, None);
                    let _ = shaped.paint(point(px(origin_x), px(y)), gpui::px(cell_h), window, cx);
                }
            }

            // Paint cursor
            if data.cursor.visible {
                let cx_ = origin_x + data.cursor.col as f32 * cell_w;
                let cy = origin_y + data.cursor.row as f32 * cell_h;
                let cursor_color = gpui::rgb(0xffffff);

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
    ))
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
