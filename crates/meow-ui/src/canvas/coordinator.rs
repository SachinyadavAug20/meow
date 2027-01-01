use crate::canvas::canvas_editor::EditorCanvas;
use crate::canvas::canvas_painting::measure_cell_metrics;
use crate::canvas::canvas_row::CanvasRow;
use crate::theme::Theme;
use crate::view::CanvasHitBox;
use gpui::{Font, IntoElement, ShapedLine, Styled};
use meow_core::{Mode, Position, Selection};
use meow_engine::lsp_state::EngineDiagnostic;
use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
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
    /// `true` when the code editor owns keyboard focus (not Luna composer).
    /// When `false`, the cursor is painted as a dimmed hollow outline so the
    /// user knows keystrokes won't go to the editor.
    pub editor_active: bool,
    /// Exact painted canvas hit box, written by the canvas paint pass every
    /// frame so mouse hit-testing maps to buffer coordinates.
    pub(crate) canvas_hitbox: Rc<Cell<CanvasHitBox>>,
    /// Diagnostics for the active buffer (already filtered by path), used to
    /// paint line underlines and gutter indicators.
    pub diagnostics: Vec<EngineDiagnostic>,
    /// Per-file live git diff gutter state: path → current-line → change.
    pub git_changes: HashMap<PathBuf, HashMap<usize, meow_engine::git_gutter::GitLineChange>>,
    /// Active buffer path, used to look up its git changes while painting.
    pub active_path: Option<PathBuf>,
    /// Vertical column-ruler guide stops (1-based character columns).
    pub rulers: Vec<usize>,
    /// LSP inlay hints for the active buffer (already path-filtered), used to
    /// paint muted inline chips.
    pub inlay_hints: Vec<meow_lsp::types::LspInlayHint>,
    /// Whether inlay hints are enabled (auto-disabled on large-file buffers).
    pub settings_inlay_hints: bool,
    /// Visible whole-word occurrences of the cursor's word, as
    /// `(logical_line, start_char, end_char)` in absolute char columns.
    /// Empty when word occurrence highlighting is off.
    pub word_occurrences: Vec<(usize, usize, usize)>,
    /// Height of the sticky-scroll header strip pinned at the canvas top,
    /// subtracted from hit-test Y so clicks map to the correct buffer line.
    pub sticky_header_h: f32,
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
        editor_active,
        canvas_hitbox,
        diagnostics,
        git_changes,
        active_path,
        rulers,
        word_occurrences,
        inlay_hints,
        settings_inlay_hints,
        sticky_header_h,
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
                editor_active,
                diagnostics.clone(),
                git_changes.clone(),
                active_path.clone(),
                rulers,
                word_occurrences,
                sticky_header_h,
                canvas_hitbox.clone(),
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
            editor_active,
            diagnostics,
            git_changes,
            active_path,
            rulers,
            word_occurrences,
            sticky_header_h,
            canvas_hitbox,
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
                &rulers,
                &word_occurrences,
                editor_active,
                &inlay_hints,
                settings_inlay_hints,
            );
            // Publish the exact painted canvas bounds so mouse hit-testing maps
            // to buffer coordinates regardless of rail/sidebar/tab-bar/breadcrumbs
            // offset.
            let digits = line_count.to_string().len().max(4);
            let gutter_w = (digits as f32 + 1.0) * cell_w + 8.0;
            canvas_hitbox.set(CanvasHitBox {
                origin_x: bounds.origin.x.to_f64() as f32,
                origin_y: bounds.origin.y.to_f64() as f32,
                width: bounds.size.width.to_f64() as f32,
                height: bounds.size.height.to_f64() as f32,
                gutter_w,
                sticky_header_h,
            });
        },
    )
    .size_full()
}
