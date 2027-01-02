//! Search match info computation for the editor's render overlays.

use crate::view::EditorView;
use crate::view::view_search_match;
use meow_core::Mode;

/// Compute the `[current/total]` match info for the floating find widget, and
/// whether the search is case-sensitive.
///
/// Returns `(None, _)` when not in Search mode or the pattern is empty.
pub(crate) fn render_find_match_info(view: &mut EditorView) -> (Option<String>, bool) {
    let find_case_sensitive = view
        .session
        .vim
        .search_force_ic
        .unwrap_or(view.session.workspace.ignorecase);

    let find_match_info: Option<String> = match view.session.vim.mode {
        Mode::Search { .. } => {
            let pattern = if !view.session.vim.search_buf.is_empty() {
                view.session.vim.search_buf.as_str()
            } else {
                view.session
                    .vim
                    .last_search
                    .as_ref()
                    .map(|(p, _)| p.as_str())
                    .unwrap_or("")
            };
            if pattern.is_empty() {
                None
            } else if let Some(buf) = view.get_buffer() {
                view_search_match::search_match_info(
                    buf,
                    buf.line_count(),
                    pattern,
                    buf.cursor_position(),
                )
            } else {
                None
            }
        }
        _ => None,
    };

    (find_match_info, find_case_sensitive)
}
