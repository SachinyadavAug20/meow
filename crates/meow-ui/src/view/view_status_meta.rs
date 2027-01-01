//! Status bar metadata computation — extracted from `view_render.rs` to stay
//! under the 300 LOC cap.

use crate::preview::image_helpers::{cached_file_size, format_size, natural_dimensions};
use crate::theme::Theme;
use crate::view::EditorView;
use gpui::Window;
use meow_core::Language;
use meow_core::buffer_kind::{BufferKind, PreviewMode};
use meow_core::large_file::LargeFileMode;
use std::path::Path;

/// Number of selected characters (or selected lines for a multi-line
/// selection) for the status bar `(N selected)` indicator. Returns `0` when
/// the selection is empty.
/// LSP/status-bar diagnostics info for the active buffer.
///
/// Returns `(errors, warnings, lang_id, has_lsp_spec, line_ending)`.
pub(crate) fn status_bar_lsp_info(view: &EditorView) -> (usize, usize, String, bool, &'static str) {
    let (errors, warnings) = view
        .get_buffer()
        .and_then(|buf| buf.path.as_ref())
        .map(|path| view.session.lsp_state.counts_for(path))
        .unwrap_or((0, 0));
    let lang_id = view
        .get_buffer()
        .map(|buf| crate::view::view_lsp::language_id_string(buf.language))
        .unwrap_or_default();
    let has_lsp_spec =
        !lang_id.is_empty() && meow_lsp::registry::spec_for_language(&lang_id).is_some();
    let line_ending = crate::view::view_indent_detection::compute_line_ending(view);
    (errors, warnings, lang_id, has_lsp_spec, line_ending)
}

/// Whether the active buffer is classified as a large file (heavy per-frame
/// extras should be gated to protect 120 FPS).
pub(crate) fn active_buffer_large(view: &EditorView) -> bool {
    view.get_buffer()
        .is_some_and(|b| b.large_file_mode != LargeFileMode::Normal)
}

pub(crate) fn selection_char_count(view: &EditorView) -> usize {
    let sel = view.session.selection;
    if sel.is_empty() {
        return 0;
    }
    let start = sel.start();
    let end = sel.end();
    if start.line == end.line {
        view.get_buffer()
            .and_then(|buf| buf.line_str(start.line))
            .map(|t| {
                let n = t.chars().count();
                let a = start.col.min(n);
                let c = end.col.min(n);
                t.char_indices()
                    .nth(a)
                    .map_or(0, |(i, _)| i)
                    .abs_diff(t.char_indices().nth(c).map_or(t.len(), |(i, _)| i))
            })
            .unwrap_or(0)
    } else {
        end.line.saturating_sub(start.line) + 1
    }
}

/// Compute status-bar metadata from the active buffer snapshot.
///
/// Returns `(filename, dirty, line, col, line_count, language, preview_meta)`.
/// When no buffer is active (Home Screen), returns empty/zero values.
pub fn status_bar_metadata(
    view: &EditorView,
    window: &mut Window,
    _theme: &Theme,
) -> (String, bool, usize, usize, usize, Language, Option<String>) {
    // On the Home Screen there is no real buffer — hide all phantom scratch
    // buffer metadata (Ln 1, Col 1 | UTF-8 | LF | ...) so the status bar is
    // clean instead of showing bogus values.
    if view.session.workspace.home_screen {
        return (String::new(), false, 0, 0, 0, Language::PlainText, None);
    }
    if let Some(s) = view.snapshot(window) {
        let path = view
            .session
            .workspace
            .active_buffer()
            .and_then(|b| b.path.as_deref())
            .unwrap_or(Path::new(""));
        let preview_meta = match s.kind {
            BufferKind::Image | BufferKind::Pdf | BufferKind::Binary => {
                let size = cached_file_size(path)
                    .map(format_size)
                    .unwrap_or_else(|| "--".to_string());
                let label = match s.kind {
                    BufferKind::Pdf => "PDF".to_string(),
                    BufferKind::Binary => "Binary".to_string(),
                    BufferKind::Image => path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.to_uppercase())
                        .unwrap_or("IMAGE".to_string()),
                    _ => String::new(),
                };
                if s.kind == BufferKind::Image {
                    let dims = natural_dimensions(path)
                        .map(|(w, h)| format!("{w:.0}×{h:.0}"))
                        .unwrap_or_else(|| "--×--".to_string());
                    let fit = view.preview_state.as_ref().map(|st| st.fit).unwrap_or(true);
                    let zoom_label = if fit {
                        "Fit".to_string()
                    } else {
                        let zoom = view
                            .preview_state
                            .as_ref()
                            .map(|st| st.zoom_percent())
                            .unwrap_or(100);
                        format!("{zoom}%")
                    };
                    Some(format!("{label} · {dims} · {size} · {zoom_label}"))
                } else {
                    let zoom = view
                        .preview_state
                        .as_ref()
                        .map(|st| st.zoom_percent())
                        .unwrap_or(100);
                    Some(format!("{label} · {size} · {zoom}%"))
                }
            }
            BufferKind::Svg if s.preview_mode != PreviewMode::Code => {
                let zoom = view
                    .preview_state
                    .as_ref()
                    .map(|st| st.zoom_percent())
                    .unwrap_or(100);
                let fit = view.preview_state.as_ref().map(|st| st.fit).unwrap_or(true);
                let dims = natural_dimensions(path)
                    .map(|(w, h)| format!("{w:.0}×{h:.0}"))
                    .unwrap_or_else(|| "--×--".to_string());
                let zoom_label = if fit {
                    "Fit".to_string()
                } else {
                    format!("{zoom}%")
                };
                Some(format!("SVG · {dims} · {zoom_label}"))
            }
            BufferKind::Markdown if s.preview_mode == PreviewMode::Preview => {
                Some("Markdown · Preview".to_string())
            }
            _ => None,
        };
        (
            s.title.clone(),
            s.dirty,
            s.cursor_pos.line + 1,
            s.cursor_pos.col + 1,
            s.line_count,
            s.language,
            preview_meta,
        )
    } else {
        (String::new(), false, 0, 0, 0, Language::PlainText, None)
    }
}
