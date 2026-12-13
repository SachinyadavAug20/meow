use gpui::px;
use gpui::{Bounds, Pixels, Window};

use meow_core::{Mode, Position, Selection};

use crate::canvas_painting::{FONT_SIZE, LINE_NUMBER_WIDTH, paint_quad, paint_row_owned};
use crate::theme::Theme;

/// `EditorCanvas` paints the text area: gutter, active line, selection,
/// syntax runs, and cursor.
#[derive(Clone)]
pub struct EditorCanvas {
    pub theme: Theme,
}

impl EditorCanvas {
    pub fn new(theme: Theme) -> Self {
        Self { theme }
    }

    /// Paint the text area for one frame.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut gpui::App,
        cell_w: f32,
        cell_h: f32,
        font: &gpui::Font,
        visible_lines: &[(usize, String, Vec<meow_core::HighlightSpan>)],
        cursor_pos: Position,
        selection: Selection,
        scroll_top: usize,
        vim_mode: Mode,
        cursor_visible: bool,
        line_count: usize,
        scroll_left: usize,
    ) {
        let origin_x = bounds.origin.x.to_f64() as f32;
        let origin_y = bounds.origin.y.to_f64() as f32;
        let w = bounds.size.width.to_f64() as f32;
        let h = bounds.size.height.to_f64() as f32;
        let theme = &self.theme;

        paint_quad(window, bounds, theme.background);

        paint_quad(
            window,
            Bounds::new(
                gpui::point(px(origin_x), px(origin_y)),
                gpui::size(px(LINE_NUMBER_WIDTH), px(h)),
            ),
            theme.gutter_bg,
        );

        let active_y = origin_y + (cursor_pos.line as f32 - scroll_top as f32) * cell_h;
        if active_y >= origin_y && active_y < origin_y + h {
            paint_quad(
                window,
                Bounds::new(
                    gpui::point(px(origin_x + LINE_NUMBER_WIDTH), px(active_y)),
                    gpui::size(px(w - LINE_NUMBER_WIDTH), px(cell_h)),
                ),
                theme.active_line,
            );
        }

        if !selection.is_empty() {
            let sel = selection;
            let start = sel.start();
            let end = sel.end();
            for row in start.line..=end.line {
                let row_y = origin_y + (row as f32 - scroll_top as f32) * cell_h;
                if row_y < origin_y || row_y >= origin_y + h {
                    continue;
                }
                let x_start = if row == start.line {
                    origin_x + LINE_NUMBER_WIDTH + start.col as f32 * cell_w
                } else {
                    origin_x + LINE_NUMBER_WIDTH
                };
                let x_end = if row == end.line {
                    origin_x + LINE_NUMBER_WIDTH + end.col as f32 * cell_w
                } else {
                    origin_x + LINE_NUMBER_WIDTH + 2000.0
                };
                paint_quad(
                    window,
                    Bounds::new(
                        gpui::point(px(x_start), px(row_y)),
                        gpui::size(px(x_end - x_start), px(cell_h)),
                    ),
                    theme.selection,
                );
            }
        }

        let visible_rows = ((h / cell_h).max(1.0)) as usize;
        for i in 0..visible_rows {
            if i >= visible_lines.len() {
                break;
            }
            let (_row, line_text, spans) = &visible_lines[i];
            let row_y = origin_y + (i as f32) * cell_h;
            paint_row_owned(
                window,
                cx,
                line_text,
                spans,
                origin_x,
                row_y,
                cell_w,
                cell_h,
                font,
                scroll_left,
                theme,
            );
        }

        let cursor_x = origin_x + LINE_NUMBER_WIDTH + cursor_pos.col as f32 * cell_w;
        let cursor_y = origin_y + (cursor_pos.line as f32 - scroll_top as f32) * cell_h;

        if cursor_visible {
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
                        let runs = vec![crate::canvas_painting::make_run(
                            &ch.to_string(),
                            font,
                            theme.background,
                            false,
                            false,
                        )];
                        if let Some((text, runs)) =
                            crate::canvas_painting::sanitize_for_shape(&ch.to_string(), &runs)
                        {
                            let shaped = window.text_system().shape_line(
                                text,
                                gpui::px(FONT_SIZE),
                                &runs,
                                None,
                            );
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
    }
}
