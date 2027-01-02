use crate::keymap::to_key_input;
use crate::view::EditorView;
use crate::view::view_palette_actions::palette_execute;
use gpui::{Context, KeyDownEvent};
use meow_core::KeyInput;

/// Command Palette state and navigation on `EditorView`.
impl EditorView {
    pub(crate) fn palette_open(&mut self, cx: &mut Context<Self>) {
        self.close_all_modals();
        self.session.workspace.home_screen = false;
        self.palette_open = true;
        self.palette_selected = 0;
        self.palette_filter.clear();
        self.focus_stack.push(crate::focus_stack::UiLayer::Modal(
            crate::focus_stack::ModalKind::Palette,
        ));
        cx.notify();
    }

    pub(crate) fn palette_close(&mut self, cx: &mut Context<Self>) {
        self.palette_open = false;
        self.focus_stack.remove(crate::focus_stack::UiLayer::Modal(
            crate::focus_stack::ModalKind::Palette,
        ));
        cx.notify();
    }

    pub(crate) fn palette_move(&mut self, delta: isize, cx: &mut Context<Self>) {
        // Wrap against the FILTERED list so the selection always lands on a
        // row that is actually rendered.
        let n = self.palette.filter(&self.palette_filter).len();
        self.palette_selected = wrapped_index(self.palette_selected, delta, n);
        if n > 0 {
            self.palette_scroll_handle
                .scroll_to_item(self.palette_selected);
        }
        cx.notify();
    }

    pub(crate) fn palette_set_filter(&mut self, filter: String, cx: &mut Context<Self>) {
        // `#` prefix routes to Workspace-Wide Symbol Search (Ctrl+T).
        if filter.starts_with('#') {
            self.palette_close(cx);
            let query = filter.strip_prefix('#').unwrap_or(&filter).to_string();
            self.open_ws_symbol_picker_with_query(cx, query);
            return;
        }
        self.palette_filter = filter;
        self.palette_selected = 0;
        self.palette_scroll_handle.scroll_to_item(0);
        cx.notify();
    }
}

/// Handle a key press while the Command Palette is open.
///
/// Returns `true` if the key was consumed by the palette (caller should not
/// forward it to the vim engine).
pub(crate) fn handle_palette_key(
    view: &mut EditorView,
    event: &KeyDownEvent,
    cx: &mut Context<EditorView>,
) -> bool {
    if !view.palette_open {
        return false;
    }
    let key = to_key_input(event).and_then(|k| k.to_core_key());
    if let Some(key) = key {
        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                view.palette_close(cx);
                return true;
            }
            KeyInput::Enter => {
                // Execute against the FILTERED list so the highlighted row is
                // the command that runs (not an unfiltered index).
                let id = view
                    .palette
                    .filter(&view.palette_filter)
                    .get(view.palette_selected)
                    .map(|c| c.id.clone())
                    .unwrap_or_default();
                palette_execute(view, &id, cx);
                return true;
            }
            KeyInput::Char(c) if !c.is_control() => {
                // Every printable character types into the filter buffer —
                // j, k, g, G, q, f, c, +, -, 0, ., /, :, > etc. all type.
                view.palette_filter.push(c);
                let filter = view.palette_filter.clone();
                view.palette_set_filter(filter, cx);
                return true;
            }
            KeyInput::Down | KeyInput::Ctrl('j') | KeyInput::Ctrl('n') => {
                view.palette_move(1, cx);
                return true;
            }
            KeyInput::Up | KeyInput::Ctrl('k') | KeyInput::Ctrl('p') => {
                view.palette_move(-1, cx);
                return true;
            }
            KeyInput::Backspace => {
                view.palette_filter.pop();
                let filter = view.palette_filter.clone();
                view.palette_set_filter(filter, cx);
                return true;
            }
            _ => {}
        }
    }

    let ks = &event.keystroke;
    // Ctrl+Backspace / Alt+Backspace -> delete previous word (UTF-8 safe).
    if (ks.modifiers.control || ks.modifiers.alt) && ks.key.as_str() == "backspace" {
        if crate::luna::input_editing::delete_word_backward(&mut view.palette_filter) {
            let filter = view.palette_filter.clone();
            view.palette_set_filter(filter, cx);
        }
        return true;
    }

    // Ctrl+V -> paste from clipboard, stripping embedded newlines.
    if (ks.modifiers.control || ks.modifiers.platform)
        && !ks.modifiers.alt
        && ks.key.as_str().eq_ignore_ascii_case("v")
    {
        let clipboard = crate::luna::input_editing::read_clipboard_string(cx);
        if crate::luna::input_editing::paste_into(&mut view.palette_filter, clipboard, false) {
            let filter = view.palette_filter.clone();
            view.palette_set_filter(filter, cx);
        }
        return true;
    }

    true
}

/// Wrap `cur + delta` into `0..n` (clamping `cur` first). Returns `0` when the
/// list is empty. Pure so the wrap rule is unit-testable.
pub(crate) fn wrapped_index(cur: usize, delta: isize, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let cur = cur.min(n - 1) as isize;
    (cur + delta).rem_euclid(n as isize) as usize
}

#[cfg(test)]
mod tests {
    use super::wrapped_index;

    #[test]
    fn wrap_forward_past_the_end_lands_on_zero() {
        assert_eq!(wrapped_index(4, 1, 5), 0);
    }

    #[test]
    fn wrap_backward_past_the_start_lands_on_the_last() {
        assert_eq!(wrapped_index(0, -1, 5), 4);
    }

    #[test]
    fn selection_out_of_range_snaps_into_the_list() {
        // e.g. the selection was 7 before the filter narrowed the list to 3:
        // clamp to the last row (2), then +1 wraps to the top (0).
        assert_eq!(wrapped_index(7, 1, 3), 0);
        assert_eq!(wrapped_index(7, -1, 3), 1);
    }

    #[test]
    fn empty_list_returns_zero() {
        assert_eq!(wrapped_index(2, 1, 0), 0);
    }
}
