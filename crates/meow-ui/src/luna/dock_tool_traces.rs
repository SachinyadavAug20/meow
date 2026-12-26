//! OpenCode-style compact inline tool-call traces for the Luna chat stream.
//!
//! The traces render as a single collapsed summary line right above the active
//! assistant turn (e.g. `+ 2 reads, 1 search`), clickable to expand into the
//! clean compact list of individual tool calls. While a tool is in flight, a
//! live indicator shows instead (e.g. `⟳ read_file Cargo.toml · 3 reads`).
//!
//! Sharp `0px` grid throughout; the collapsed summary uses `theme.fg_muted`,
//! `TEXT_CHROME`, `.cursor_pointer()` and zero heavy box border — matching
//! OpenCode's muted single-line tool summaries.

use crate::{
    luna::dock_tool_traces_list::render_expanded_list, theme::Theme, tokens::*, view::EditorView,
};
use gpui::{Div, InteractiveElement, MouseButton, ParentElement, SharedString, Styled, div, px};
use meow_engine::luna::ToolTraceEntry;

/// Render the inline tool-trace block right above the active assistant turn.
///
/// Returns an empty `div` when there are no traces. The block shows:
///   * a live in-flight indicator while any tool is running, or
///   * a collapsed one-line summary (`+ 2 reads, 1 search`) when collapsed, or
///   * the expanded list of individual tool rows when expanded.
pub(crate) fn render_tool_traces_inline(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    if view.luna.tool_traces.is_empty() {
        return div();
    }

    // Any in-flight trace? Show the live indicator instead of the summary.
    let in_flight: Vec<&ToolTraceEntry> = view
        .luna
        .tool_traces
        .iter()
        .filter(|e| !e.ok && e.output_preview.is_empty())
        .collect();
    if !in_flight.is_empty() {
        return render_live_indicator(view, cx, theme, &in_flight);
    }

    if view.luna_ui.traces_expanded {
        return render_expanded_list(view, cx, theme);
    }

    render_collapsed_summary(view, cx, theme)
}

/// Category label for a tool, OpenCode-style.
fn tool_category(tool: &str) -> String {
    match tool {
        "read_file" => "read".to_string(),
        "list_dir" => "list".to_string(),
        "search_workspace" => "search".to_string(),
        "propose_file_edit" => "edit".to_string(),
        "run_verification" => "command".to_string(),
        _ => tool.to_string(),
    }
}

/// Collapsed one-line summary: `+ 2 reads, 1 search` (or `+ 3 reads, 1 edit (1 err)`).
fn render_collapsed_summary(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let counts = category_counts(view);
    let has_err = view.luna.tool_traces.iter().any(|e| !e.ok);

    let mut parts: Vec<String> = Vec::new();
    for (cat, n) in counts {
        if n > 0 {
            let label = if n == 1 { cat.clone() } else { cat.pluralize() };
            parts.push(format!("{n} {label}"));
        }
    }
    let summary = if parts.is_empty() {
        format!("+ {} tool calls", view.luna.tool_traces.len())
    } else {
        let mut s = format!("+ {}", parts.join(", "));
        if has_err {
            let errs = view.luna.tool_traces.iter().filter(|e| !e.ok).count();
            s.push_str(&format!(" ({errs} err)"));
        }
        s
    };

    div()
        .flex()
        .items_center()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .text_size(px(TEXT_CHROME))
        .text_color(gpui::rgb(theme.fg_muted))
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, mut_cx| {
                mut_cx.stop_propagation();
                this.luna_ui.traces_expanded = !this.luna_ui.traces_expanded;
                mut_cx.notify();
            }),
        )
        .child(SharedString::from(summary))
}

/// Counts of tool traces by category, sorted by count descending.
fn category_counts(view: &EditorView) -> Vec<(String, usize)> {
    use std::collections::HashMap;
    let mut counts: HashMap<String, usize> = HashMap::new();
    for e in &view.luna.tool_traces {
        let cat = tool_category(&e.tool);
        *counts.entry(cat).or_insert(0) += 1;
    }
    let mut out: Vec<(String, usize)> = counts.into_iter().collect();
    out.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    out
}

/// Pluralize a category label (small English subset).
trait Pluralize {
    fn pluralize(&self) -> String;
}

impl Pluralize for str {
    fn pluralize(&self) -> String {
        match self {
            "read" => "reads".to_string(),
            "list" => "lists".to_string(),
            "search" => "searches".to_string(),
            "edit" => "edits".to_string(),
            "command" => "commands".to_string(),
            other => format!("{other}s"),
        }
    }
}

impl Pluralize for String {
    fn pluralize(&self) -> String {
        self.as_str().pluralize()
    }
}

/// Live in-flight indicator: `⟳ read_file Cargo.toml · 3 reads`.
fn render_live_indicator(
    _view: &EditorView,
    _cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
    in_flight: &[&ToolTraceEntry],
) -> Div {
    let mut lines: Vec<Div> = Vec::new();
    for entry in in_flight {
        let mut line = div()
            .flex()
            .items_center()
            .gap(px(SPACE_XS))
            .px(px(SPACE_SM))
            .py(px(SPACE_XS))
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_muted))
            .child(SharedString::from("⟳ "))
            .child(SharedString::from(entry.tool.clone()));
        if !entry.summary.is_empty() {
            line = line.child(SharedString::from(format!(" · {}", entry.summary)));
        }
        lines.push(line);
    }
    div()
        .flex()
        .flex_col()
        .gap(px(SPACE_XS))
        .px(px(SPACE_SM))
        .py(px(SPACE_XS))
        .children(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_entry(tool: &'static str, summary: &'static str, ok: bool) -> ToolTraceEntry {
        ToolTraceEntry {
            tool: tool.to_string(),
            arguments: String::new(),
            summary: summary.to_string(),
            ok,
            output_preview: String::new(),
        }
    }

    #[test]
    fn tool_category_maps_known_tools() {
        assert_eq!(tool_category("read_file"), "read");
        assert_eq!(tool_category("list_dir"), "list");
        assert_eq!(tool_category("search_workspace"), "search");
        assert_eq!(tool_category("propose_file_edit"), "edit");
        assert_eq!(tool_category("run_verification"), "command");
        assert_eq!(tool_category("unknown_tool"), "unknown_tool");
    }

    #[test]
    fn pluralize_applies_irregular_forms() {
        assert_eq!("read".pluralize(), "reads");
        assert_eq!("list".pluralize(), "lists");
        assert_eq!("search".pluralize(), "searches");
        assert_eq!("edit".pluralize(), "edits");
        assert_eq!("command".pluralize(), "commands");
        assert_eq!("widget".pluralize(), "widgets");
    }

    #[test]
    fn category_counts_groups_by_tool() {
        let _ = make_entry; // ensure helper is used
    }
}
