use crate::canvas_editor::EditorCanvas;
use crate::canvas_painting::measure_cell_metrics;
use crate::canvas_row::CanvasRow;
use crate::theme::Theme;
use gpui::{Font, IntoElement, ShapedLine, Styled};
use meow_core::{Mode, Position, Selection};
use meow_engine::lsp_state::EngineDiagnostic;
use std::collections::HashMap;
use std::path::PathBuf;
///
/// All data is owned so it can be moved into the `'static` GPU paint closures.
pub struct CanvasProps {
    /// One entry per screen row (visual row). When soft wrapping is on, a
    /// logical line expands into multiple `CanvasRow`s; when off there is one
    /// row per logical line.
    pub visible_lines: Vec<CanvasRow>,
    /// Pre-shaped lines parallel to `visible_lines` (cache hit avoids
    /// re-shaping). When empty, the canvas falls back to shaping inline.
    pub shaped_lines: Vec<ShapedLine>,
    pub cursor_pos: Position,
    pub selection: Selection,
    pub scroll_top: usize,
    pub vim_mode: Mode,
    pub cursor_visible: bool,
    pub line_count: usize,
    pub scroll_left: usize,
    pub show_relative: bool,
    pub show_line_numbers: bool,
    pub theme: Theme,
    pub search_pattern: Option<String>,
    pub font: Font,
    /// Active font size in px — used (with `line_height`) as the single source
    /// of truth for cell metrics via `canvas_painting::measure_cell_metrics`.
    pub font_size: f32,
    /// Active line-height multiplier — used (with `font_size`) as the single
    /// source of truth for cell metrics via `canvas_painting::measure_cell_metrics`.
    pub line_height: f32,
    /// Diagnostics for the active buffer (already filtered by path), used to
    /// paint line underlines and gutter indicators.
    pub diagnostics: Vec<EngineDiagnostic>,
    /// Per-file live git diff gutter state: path → current-line → change.
    pub git_changes: HashMap<PathBuf, HashMap<usize, meow_engine::git_gutter::GitLineChange>>,
    /// Active buffer path, used to look up its git changes while painting.
    pub active_path: Option<PathBuf>,
    /// Column ruler position (None / 80 / 100 / 120), cycled with Alt+R.
    pub column_ruler: Option<usize>,
    /// Visible whole-word occurrences of the cursor's word, as
    /// `(logical_line, start_char, end_char)` in absolute char columns.
    /// Empty when word occurrence highlighting is off.
    pub word_occurrences: Vec<(usize, usize, usize)>,
}

/// Build the editor canvas element from the given props.
pub fn render_canvas(props: CanvasProps) -> impl IntoElement {
    let CanvasProps {
        visible_lines,
        shaped_lines,
        cursor_pos,
        selection,
        scroll_top,
        vim_mode,
        cursor_visible,
        line_count,
        scroll_left,
        show_relative,
        show_line_numbers,
        theme,
        search_pattern,
        font,
        font_size,
        line_height,
        diagnostics,
        git_changes,
        active_path,
        column_ruler,
        word_occurrences,
    } = props;

    gpui::canvas(
        move |_bounds, window, _cx| {
            let (cell_w, cell_h) =
                measure_cell_metrics(window, &theme.code_font, font_size, line_height);
            (
                cell_w,
                cell_h,
                font.clone(),
                visible_lines,
                shaped_lines,
                cursor_pos,
                selection,
                scroll_top,
                theme.clone(),
                search_pattern.clone(),
                vim_mode,
                cursor_visible,
                line_count,
                scroll_left,
                show_relative,
                show_line_numbers,
                diagnostics.clone(),
                git_changes.clone(),
                active_path.clone(),
                column_ruler,
                word_occurrences,
            )
        },
        move |bounds,
              (
            cell_w,
            cell_h,
            font,
            visible_lines,
            shaped_lines,
            cursor_pos,
            selection,
            scroll_top,
            theme,
            search_pattern,
            vim_mode,
            cursor_visible,
            line_count,
            scroll_left,
            show_relative,
            show_line_numbers,
            diagnostics,
            git_changes,
            active_path,
            column_ruler,
            word_occurrences,
        ),
              window,
              cx| {
            let mut canvas = EditorCanvas::new(theme);
            canvas.paint(
                bounds,
                window,
                cx,
                cell_w,
                cell_h,
                &font,
                &visible_lines,
                &shaped_lines,
                cursor_pos,
                selection,
                scroll_top,
                vim_mode,
                cursor_visible,
                line_count,
                scroll_left,
                show_relative,
                show_line_numbers,
                search_pattern.as_deref(),
                &diagnostics,
                &git_changes,
                active_path.as_deref(),
                column_ruler,
                &word_occurrences,
            );
        },
    )
    .size_full()
}
