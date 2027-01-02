//! Inline `@file` mention picker for the Luna composer.
//!
//! Typing `@` at the start of the composer input (or after whitespace)
//! activates the picker, which filters workspace-relative file paths.
//! Confirming a row pushes a `ContextPillKind::File` pill and closes the
//! picker. Sharp `0px` grid throughout.
use crate::{theme::Theme, tokens::*, view::EditorView};
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, SharedString, Styled,
    div, px,
};
use meow_core::list_nav::move_selection_wrap;
use meow_core::luna::{ContextPill, ContextPillKind};
use std::path::PathBuf;
/// Handle keyboard input for the mention picker. Returns `true` when the key
/// was consumed by the picker.
pub(crate) fn handle_mention_input(
    view: &mut EditorView,
    event: &gpui::KeyDownEvent,
    cx: &mut Context<EditorView>,
) -> bool {
    let keystroke = &event.keystroke;
    let key_str = keystroke.key.as_str();

    // Snapshot the query so the immutable borrow for matching ends before we
    // mutate `mention_query` below.
    let query = match view.luna_ui.mention_query.as_deref() {
        Some(q) => q.to_string(),
        None => return false,
    };
    let matches = mention_matches(view, &query);

    // Esc dismisses the picker without inserting anything.
    if key_str == "escape" {
        view.luna_ui.mention_query = None;
        view.luna_ui.mention_selected = 0;
        cx.notify();
        return true;
    }
    // Up/Down navigate the filtered list (wraps around).
    if key_str == "up" || key_str == "down" {
        if !matches.is_empty() {
            let len = matches.len();
            if key_str == "up" {
                view.luna_ui.mention_selected =
                    move_selection_wrap(view.luna_ui.mention_selected, len, -1);
            } else {
                view.luna_ui.mention_selected =
                    move_selection_wrap(view.luna_ui.mention_selected, len, 1);
            }
            cx.notify();
        }
        return true;
    }
    // Enter / Tab confirm the selected match.
    if key_str == "enter" || key_str == "tab" {
        return confirm_mention(view, cx);
    }
    // Printable character: append to the query and re-filter (prefer
    // `key_char`, which is reliable on Wayland/Linux).
    if let Some(ch) = keystroke.key_char.as_deref()
        && let Some(c) = ch.chars().next()
        && !c.is_control()
    {
        view.luna_ui.mention_query.as_mut().unwrap().push(c);
        view.luna_ui.mention_selected = 0;
        cx.notify();
        return true;
    }
    // Backspace: pop the last char; empty query dismisses the picker.
    if key_str == "backspace" {
        let q = view.luna_ui.mention_query.as_mut().unwrap();
        q.pop();
        if q.is_empty() {
            view.luna_ui.mention_query = None;
            view.luna_ui.mention_selected = 0;
        }
        cx.notify();
        return true;
    }

    false
}
/// Confirm the currently selected mention: push a `ContextPillKind::File`
/// pill, replace the trailing `@<query>` with `@<rel_path>` at the cursor,
/// and close the picker.
fn confirm_mention(view: &mut EditorView, cx: &mut Context<EditorView>) -> bool {
    let query = match view.luna_ui.mention_query.take() {
        Some(q) => q,
        None => return false,
    };
    let matches = mention_matches(view, &query);
    if matches.is_empty() {
        view.luna_ui.mention_selected = 0;
        cx.notify();
        return true;
    }
    let sel = view.luna_ui.mention_selected.min(matches.len() - 1);
    let path = &matches[sel];
    let rel_path = path.to_string_lossy().to_string();
    view.luna_ui.mention_selected = 0;

    // Deduplicate: don't push the same file pill twice.
    if !view
        .luna_ui
        .context
        .iter()
        .any(|p| p.path == rel_path && p.kind == ContextPillKind::File)
    {
        view.luna_ui.context.push(ContextPill {
            path: rel_path.clone(),
            line_range: None,
            kind: ContextPillKind::File,
            pinned: false,
        });
    }

    // Replace the trailing `@<query>` with `@<rel_path>` at the cursor.
    let mention = format!("@{rel_path}");
    if let Some(text) = view.luna_ui.chat_input.strip_suffix(&format!("@{query}")) {
        let cursor = view.luna_ui.composer_cursor.min(text.len());
        let mut new_input = String::new();
        new_input.push_str(&text[..cursor]);
        new_input.push_str(&mention);
        new_input.push_str(&text[cursor..]);
        view.luna_ui.chat_input = new_input;
        view.luna_ui.composer_cursor = cursor + mention.len();
    } else {
        // Fallback: append the mention if the suffix isn't exactly @<query>.
        view.luna_ui.chat_input.push_str(&format!(" {mention}"));
        view.luna_ui.composer_cursor = view.luna_ui.chat_input.len();
    }

    cx.notify();
    true
}

/// Workspace-relative file paths matching `query` (case-insensitive substring),
/// capped at 15. Uses the in-memory `WorkspaceIndex` (zero UI-thread disk I/O),
/// falling back to the open `file_tree` when the index is not yet ready.
fn mention_matches(view: &EditorView, query: &str) -> Vec<PathBuf> {
    let q = query.to_lowercase();
    let Some(root) = view.session.workspace.root_dir.as_deref() else {
        return Vec::new();
    };
    let indexed = view.session.workspace.index.files();
    if !indexed.is_empty() {
        let mut out = Vec::new();
        for path in &indexed {
            if let Some(name) = path.file_name().and_then(|n| n.to_str())
                && (q.is_empty() || name.to_lowercase().contains(&q))
                && let Ok(rel) = path.strip_prefix(root)
            {
                out.push(rel.to_path_buf());
                if out.len() >= 15 {
                    break;
                }
            }
        }
        return out;
    }
    let mut out = Vec::new();
    collect_tree_files(root, &view.session.workspace.file_tree, &mut out, &q, 15);
    out
}

/// Collect matching paths from the in-memory `FileEntry` tree (no filesystem calls).
fn collect_tree_files(
    root: &std::path::Path,
    entries: &[meow_engine::workspace::FileEntry],
    out: &mut Vec<PathBuf>,
    q: &str,
    limit: usize,
) {
    for entry in entries {
        if out.len() >= limit {
            break;
        }
        if entry.is_dir {
            collect_tree_files(root, &entry.children, out, q, limit);
        } else if (q.is_empty() || entry.name.to_lowercase().contains(q))
            && let Ok(rel) = entry.path.strip_prefix(root)
        {
            out.push(rel.to_path_buf());
        }
    }
}

/// Render the mention picker as a flex child directly above the composer card
/// inside the Luna dock's flex_col. Empty (zero-height) when closed.
pub(crate) fn render_mention_picker(
    view: &EditorView,
    cx: &mut gpui::Context<EditorView>,
    theme: &Theme,
) -> Div {
    let Some(query) = view.luna_ui.mention_query.as_deref() else {
        return div();
    };
    let matches = mention_matches(view, query);
    if matches.is_empty() {
        return div();
    }

    div()
        .w_full()
        .max_h(px(220.0))
        .bg(Background::from(gpui::rgb(theme.bg_elevated)))
        .border_1()
        .border_color(gpui::rgb(theme.border_active))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col()
        .p(px(SPACE_XS))
        .gap(px(SPACE_XS))
        .child(
            div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(theme.fg_secondary))
                .child(format!("@{query} ({})", matches.len())),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .flex()
                .flex_col()
                .children(matches.iter().enumerate().map(|(i, path)| {
                    let selected = i == view.luna_ui.mention_selected;
                    let label = path.to_string_lossy().to_string();
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_XS))
                        .px(px(SPACE_SM))
                        .py(px(SPACE_XS))
                        .cursor_pointer()
                        .rounded_none()
                        .bg(if selected {
                            Background::from(gpui::rgb(theme.accent))
                        } else {
                            Background::from(gpui::rgb(theme.bg_panel))
                        })
                        .text_color(if selected {
                            gpui::rgb(theme.accent_fg())
                        } else {
                            gpui::rgb(theme.fg_primary)
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, mut_cx| {
                                mut_cx.stop_propagation();
                                this.luna_ui.mention_selected = i;
                                let _ = confirm_mention(this, mut_cx);
                            }),
                        )
                        .child(SharedString::from(label))
                })),
        )
}

/// Try to activate the `@`-mention picker when `@` is typed at input start or
/// after whitespace. `was_changed` should be true only when the keystroke
/// actually modified the composer input. Returns `true` when activated.
pub(crate) fn try_activate_mention(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    was_changed: bool,
) -> bool {
    if !was_changed || view.luna_ui.mention_query.is_some() {
        return false;
    }
    if let Some('@') = view.luna_ui.chat_input.chars().last() {
        let before = view
            .luna_ui
            .chat_input
            .get(..view.luna_ui.chat_input.len().saturating_sub(1))
            .and_then(|s| s.chars().last());
        if view.luna_ui.chat_input.len() == 1 || before.is_some_and(|c| c.is_whitespace()) {
            view.luna_ui.mention_query = Some(String::new());
            view.luna_ui.mention_selected = 0;
            cx.notify();
            return true;
        }
    }
    false
}
