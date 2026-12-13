use gpui::px;
use gpui::{App, Background, BorderStyle, Bounds, Corners, Edges, Hsla, Pixels, Window};

use meow_core::HighlightSpan;
use meow_engine::syntax::Highlighter;

use crate::theme::Theme;

pub const LINE_NUMBER_WIDTH: f32 = 56.0;
pub const FONT_SIZE: f32 = 14.0;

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

/// Build a styled `TextRun` for a segment of line text.
pub fn make_run(
    text: &str,
    font: &gpui::Font,
    color: u32,
    italic: bool,
    bold: bool,
) -> gpui::TextRun {
    let mut f = font.clone();
    if bold {
        f = f.bold();
    }
    if italic {
        f = f.italic();
    }
    gpui::TextRun {
        len: text.len(),
        font: f,
        color: gpui::rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

/// Strip line-ending characters that GPUI's text system rejects, and return a
/// sanitized string together with runs whose byte lengths sum to its exact
/// length. Returns `None` when the input is empty after sanitization (caller
/// should skip `shape_line`).
pub fn sanitize_for_shape<'a>(
    text: &'a str,
    runs: &'a [gpui::TextRun],
) -> Option<(gpui::SharedString, Vec<gpui::TextRun>)> {
    let sanitized = text.trim_end_matches(['\r', '\n']);
    if sanitized.is_empty() {
        return None;
    }
    let mut fixed_runs: Vec<gpui::TextRun> = Vec::with_capacity(runs.len());
    let mut consumed = 0usize;
    for run in runs {
        if consumed >= sanitized.len() {
            break;
        }
        let take = run.len.min(sanitized.len() - consumed);
        fixed_runs.push(gpui::TextRun {
            len: take,
            ..run.clone()
        });
        consumed += take;
    }
    if consumed < sanitized.len() {
        fixed_runs.push(gpui::TextRun {
            len: sanitized.len() - consumed,
            font: gpui::font("FiraCode Nerd Font"),
            color: gpui::rgb(0xc0caf5).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        });
    }
    Some((gpui::SharedString::new(sanitized), fixed_runs))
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
    let mut runs: Vec<gpui::TextRun> = Vec::new();
    let mut last_end = 0;
    for span in spans {
        if span.start_byte > last_end {
            let segment = &line_text[last_end..span.start_byte];
            runs.push(make_run(segment, font, theme.foreground, false, false));
        }
        let segment = &line_text[span.start_byte..span.end_byte];
        runs.push(make_run(
            segment,
            font,
            Highlighter::color_for(span.kind),
            span.kind == meow_core::TokenKind::Comment,
            false,
        ));
        last_end = span.end_byte;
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
            gpui::point(px(origin_x + LINE_NUMBER_WIDTH), px(y)),
            gpui::px(cell_h),
            window,
            cx,
        );
    }
}
