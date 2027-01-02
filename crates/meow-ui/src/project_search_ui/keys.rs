//! Project Search key handling and async search execution.

use gpui::{Context, Window};
use meow_engine::project_search::{ReplacePlan, SearchError, SearchPlan, search};
use std::time::Duration;

use crate::focus_stack::UiLayer;
use crate::luna::input_editing::{delete_word_backward, paste_into, read_clipboard_string};
use crate::view::EditorView;
/// Open the Project Search panel (replace row expanded when `replace_open`).
pub(crate) fn open_search(view: &mut EditorView, cx: &mut Context<EditorView>, replace_open: bool) {
    view.session.workspace.search_panel_open = true;
    view.session.workspace.sidebar_open = false;
    view.session.workspace.outline_open = false;
    view.session.vim.mode = meow_core::Mode::Normal;
    view.focus_stack.focus_pane(UiLayer::Editor);
    let state = &mut view.project_search;
    state.open = true;
    state.replace_open = replace_open;
    state.replace_focused = replace_open;
    cx.notify();
}

/// Close the Project Search panel.
pub(crate) fn close_search(view: &mut EditorView, cx: &mut Context<EditorView>) {
    view.session.workspace.search_panel_open = false;
    view.project_search.open = false;
    cx.notify();
}

/// Handle a key press while the search panel is focused. Returns `true` when
/// the keystroke was consumed.
pub(crate) fn handle_search_key(
    view: &mut EditorView,
    keystroke: &gpui::Keystroke,
    _window: &mut Window,
    cx: &mut Context<EditorView>,
) -> bool {
    let key = keystroke.key.as_str();
    let ctrl = keystroke.modifiers.control;
    let state = &mut view.project_search;

    match key {
        "escape" => {
            close_search(view, cx);
            return true;
        }
        "enter" => {
            jump_to_selected(view, cx);
            return true;
        }
        "backspace" => {
            if state.query.is_empty() {
                return true;
            }
            state.query.pop();
            state.search_generation += 1;
            cx.notify();
            run_search(view, cx);
            return true;
        }
        // Ctrl+Backspace / Alt+Backspace -> delete previous word (UTF-8 safe).
        key if (ctrl || keystroke.modifiers.alt) && key == "backspace" => {
            if delete_word_backward(&mut state.query) {
                state.search_generation += 1;
                cx.notify();
                run_search(view, cx);
            }
            return true;
        }
        // Ctrl+V -> paste from clipboard, stripping embedded newlines.
        key if (ctrl || keystroke.modifiers.platform)
            && !keystroke.modifiers.alt
            && key.eq_ignore_ascii_case("v") =>
        {
            let clipboard = read_clipboard_string(cx);
            if paste_into(&mut state.query, clipboard, false) {
                state.search_generation += 1;
                cx.notify();
                run_search(view, cx);
            }
            return true;
        }
        _ if ctrl && matches!(key, "j" | "n") => {
            state.selected_file = state.selected_file.saturating_add(1);
            cx.notify();
            return true;
        }
        _ if ctrl && matches!(key, "k" | "p") => {
            state.selected_file = state.selected_file.saturating_sub(1);
            cx.notify();
            return true;
        }
        _ if ctrl || keystroke.modifiers.alt => return false,
        _ => {}
    }

    // Printable input into the query.
    if let Some(text) = keystroke.key_char.as_deref().filter(|t| !t.is_empty()) {
        for c in text.chars().filter(|c| !c.is_control()) {
            state.query.push(c);
        }
        state.search_generation += 1;
        cx.notify();
        run_search(view, cx);
        return true;
    }
    false
}

/// Jump to the selected file result's first match.
fn jump_to_selected(view: &mut EditorView, cx: &mut Context<EditorView>) {
    let Some(first) = view.project_search.results.files.first() else {
        return;
    };
    let Some(first_match) = first.line_matches.first() else {
        return;
    };
    let line = first_match.line_num;
    let col = first_match.spans.first().map(|s| s.start).unwrap_or(0);
    view.open_file_at(first.path.clone(), line, col, cx);
}

/// Global Project Search / multi-cursor chords handled in the editor layer:
/// `Ctrl+Shift+F` (open search), `Ctrl+Shift+H` (open search with replace),
/// `Ctrl+Shift+L` (select all occurrences).
pub(crate) fn handle_global_search_chords(
    view: &mut EditorView,
    keystroke: &gpui::Keystroke,
    cx: &mut Context<EditorView>,
) -> bool {
    let ctrl = keystroke.modifiers.control;
    let shift = keystroke.modifiers.shift;
    if !ctrl || !shift {
        return false;
    }
    match keystroke.key.as_str() {
        "f" => {
            open_search(view, cx, false);
            true
        }
        "h" => {
            open_search(view, cx, true);
            true
        }
        "l" => {
            view.session.multi_cursor_select_all();
            cx.notify();
            true
        }
        _ => false,
    }
}

/// Run a debounced async search for the current query.
pub(crate) fn run_search(view: &mut EditorView, cx: &mut Context<EditorView>) {
    let root = view.session.workspace.root_dir.clone().unwrap_or_default();
    let query = view.project_search.query.clone();
    let mode = view.project_search.mode();
    let case = view.project_search.case();
    let include = parse_list(&view.project_search.include);
    let exclude = parse_list(&view.project_search.exclude);
    let generation = view.project_search.search_generation;
    view.project_search.is_searching = true;
    cx.notify();
    let weak = cx.entity().downgrade();

    cx.spawn(async move |_this, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(150))
            .await;
        let plan = SearchPlan {
            root: root.clone(),
            query: query.clone(),
            mode,
            case,
            replacement: String::new(),
            include,
            exclude,
            respect_gitignore: true,
            skip_binary: true,
        };
        let result = search(&plan);
        let view = match weak.upgrade() {
            Some(v) => v,
            None => return,
        };
        view.update(cx, |view, cx| {
            if view.project_search.search_generation == generation {
                match result {
                    Ok(plan) => {
                        view.project_search.results = plan;
                        view.project_search.error = None;
                    }
                    Err(SearchError::InvalidPattern(msg)) => {
                        view.project_search.error = Some(msg);
                        view.project_search.results = ReplacePlan::default();
                    }
                    Err(SearchError::Io(msg)) => {
                        view.project_search.error = Some(msg);
                        view.project_search.results = ReplacePlan::default();
                    }
                }
                view.project_search.is_searching = false;
                cx.notify();
            }
        })
        .ok();
    })
    .detach();
}

/// Split a globs string on newlines/commas, trimming whitespace.
fn parse_list(input: &str) -> Vec<String> {
    input
        .split(['\n', ','])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
