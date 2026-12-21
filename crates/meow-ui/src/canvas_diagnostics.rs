//! Diagnostic underline + gutter-indicator painting for the editor canvas.
//!
//! Pure rendering helpers (zero `gpui` application logic): paint a crisp
//! underline beneath any visible row that intersects a diagnostic, plus a 2px
//! gutter bar for Error/Warning lines.

use gpui::{Bounds, Window, px};

use meow_engine::lsp_state::{DiagnosticSeverity, EngineDiagnostic};

use crate::canvas_cursor::row_x_for_col;
use crate::canvas_painting::{TOP_PAD, paint_quad};
use crate::canvas_row::CanvasRow;
use crate::theme::Theme;

/// Paint a crisp underline beneath any visible row that intersects a diagnostic
/// for the active buffer. The underline color is the highest severity present
/// on that line.
#[allow(clippy::too_many_arguments, reason = "geometric paint helper")]
pub fn paint_diagnostic_underlines(
    window: &mut Window,
    visible_lines: &[CanvasRow],
    shaped_lines: &[gpui::ShapedLine],
    code_x: f32,
    cell_w: f32,
    cell_h: f32,
    origin_y: f32,
    h: f32,
    theme: &Theme,
    diagnostics: &[EngineDiagnostic],
) {
    let underline_thickness = 1.5;
    for (i, row) in visible_lines.iter().enumerate() {
        let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
        if row_y < origin_y || row_y >= origin_y + h {
            continue;
        }
        let line_diags: Vec<&EngineDiagnostic> = diagnostics
            .iter()
            .filter(|d| d.line == row.logical_line)
            .collect();
        if line_diags.is_empty() {
            continue;
        }
        // Highest severity on this line determines the underline color.
        let severity = line_diags
            .iter()
            .map(|d| d.severity)
            .max()
            .unwrap_or(DiagnosticSeverity::Hint);
        let color = match severity {
            DiagnosticSeverity::Error => theme.error,
            DiagnosticSeverity::Warning => theme.warning,
            DiagnosticSeverity::Info => theme.accent,
            DiagnosticSeverity::Hint => theme.fg_muted,
        };
        // Underline spans the full text segment of the row.
        let (x_start, _) = row_x_for_col(code_x, row, shaped_lines.get(i), row.start_char, cell_w);
        let (_, x_end) = row_x_for_col(
            code_x,
            row,
            shaped_lines.get(i),
            row.end_char.max(1),
            cell_w,
        );
        let width = (x_end - x_start).max(cell_w);
        let baseline_y = row_y + cell_h - 2.0;
        paint_quad(
            window,
            Bounds::new(
                gpui::point(px(x_start), px(baseline_y)),
                gpui::size(px(width), px(underline_thickness)),
            ),
            color,
        );
    }
}

/// Paint a 2px vertical gutter bar on the gutter's left edge for any visible
/// first-segment row carrying an Error or Warning.
#[allow(clippy::too_many_arguments, reason = "geometric paint helper")]
pub fn paint_gutter_diagnostics(
    window: &mut Window,
    visible_lines: &[CanvasRow],
    gutter_x: f32,
    origin_y: f32,
    cell_h: f32,
    h: f32,
    theme: &Theme,
    diagnostics: &[EngineDiagnostic],
) {
    for (i, row) in visible_lines.iter().enumerate() {
        if !row.is_first_segment {
            continue;
        }
        let row_y = origin_y + TOP_PAD + (i as f32) * cell_h;
        if row_y < origin_y || row_y >= origin_y + h {
            continue;
        }
        let has_error = diagnostics
            .iter()
            .any(|d| d.line == row.logical_line && d.severity == DiagnosticSeverity::Error);
        let has_warning = !has_error
            && diagnostics
                .iter()
                .any(|d| d.line == row.logical_line && d.severity == DiagnosticSeverity::Warning);
        if !has_error && !has_warning {
            continue;
        }
        let bar_color = if has_error {
            theme.error
        } else {
            theme.warning
        };
        paint_quad(
            window,
            Bounds::new(
                gpui::point(px(gutter_x), px(row_y)),
                gpui::size(px(2.0), px(cell_h)),
            ),
            bar_color,
        );
    }
}
