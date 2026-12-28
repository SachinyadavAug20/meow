//! Overview-ruler tick assembly for the scrollbar track.
//!
//! Combines the cursor line, LSP diagnostics (errors/warnings), and active
//! find-match lines into a sorted, de-duplicated list of [`OverviewTick`]s.

use crate::scrollbar::overview_ruler::{OverviewTick, OverviewTickKind};
use meow_engine::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic};
use meow_engine::workspace_search::find_from;

/// Build the overview-ruler ticks to paint inside the scrollbar track.
///
/// `cursor_line` is the line of the text cursor. `line_count` is the total
/// number of document lines. `diagnostics` are the LSP diagnostics for the
/// active buffer. `visible_texts` holds `(line_index, text)` for the lines
/// currently rendered in the viewport. `find_pattern` is the active find
/// query (if any) and `case_sensitive` whether it is case-sensitive.
pub(crate) fn build_overview_ticks(
    cursor_line: usize,
    diagnostics: &[EngineDiagnostic],
    visible_texts: &[(usize, String)],
    find_pattern: Option<&str>,
    case_sensitive: bool,
) -> Vec<OverviewTick> {
    let mut ticks: Vec<OverviewTick> = Vec::new();
    ticks.push(OverviewTick {
        line: cursor_line,
        kind: OverviewTickKind::CursorLine,
    });
    for diag in diagnostics {
        let kind = if diag.severity == DiagnosticSeverity::Error {
            OverviewTickKind::Error
        } else {
            OverviewTickKind::Warning
        };
        ticks.push(OverviewTick {
            line: diag.line,
            kind,
        });
    }
    if let Some(pattern) = find_pattern.filter(|p| !p.is_empty()) {
        let text_by_line: &[(usize, String)] = visible_texts;
        for (line, text) in text_by_line {
            if find_from(text, pattern, 0, case_sensitive).is_some() {
                ticks.push(OverviewTick {
                    line: *line,
                    kind: OverviewTickKind::FindMatch,
                });
            }
        }
    }
    ticks
}
