use crate::{keymap::to_key_input, view::EditorView};
use gpui::{Context, KeyDownEvent, Keystroke, Window};
use meow_core::KeyInput;
use meow_core::list_nav::move_selection_wrap;

impl EditorView {
    /// Open the live-preview Theme Picker modal.
    pub(crate) fn theme_picker_open(&mut self, cx: &mut Context<Self>) {
        self.close_all_modals();
        self.session.workspace.home_screen = false;
        self.theme_picker_open = true;
        self.theme_picker_selected = 0;
        self.theme_picker_filter.clear();
        self.theme_picker_scroll_handle.scroll_to_item(0);
        self.focus_stack.push(crate::focus_stack::UiLayer::Modal(
            crate::focus_stack::ModalKind::ThemePicker,
        ));
        cx.notify();
    }

    /// Cancel the live preview and close the picker.
    pub(crate) fn theme_picker_cancel(&mut self, cx: &mut Context<Self>) {
        self.theme_engine.cancel_preview();
        self.theme = self.theme_engine.current_theme().clone();
        self.theme_picker_open = false;
        self.focus_stack.remove(crate::focus_stack::UiLayer::Modal(
            crate::focus_stack::ModalKind::ThemePicker,
        ));
        cx.notify();
    }

    /// Commit the live preview as the active theme and close the picker.
    pub(crate) fn theme_picker_commit(&mut self, cx: &mut Context<Self>) {
        self.theme_engine.commit_preview();
        self.theme = self.theme_engine.current_theme().clone();
        self.theme_picker_open = false;
        self.focus_stack.remove(crate::focus_stack::UiLayer::Modal(
            crate::focus_stack::ModalKind::ThemePicker,
        ));
        cx.notify();
    }

    /// Preview the theme at `index` (live) and move the picker selection.
    pub(crate) fn theme_picker_select(&mut self, index: usize, cx: &mut Context<Self>) {
        let themes = self.theme_engine.available.clone();
        if let Some(def) = themes.get(index).cloned() {
            self.theme_engine.preview(def);
            self.theme = self.theme_engine.current_theme().clone();
            self.theme_picker_selected = index;
            self.theme_picker_scroll_handle.scroll_to_item(index);
        }
        cx.notify();
    }

    /// Move the picker selection by `delta` (clamped) and preview.
    pub(crate) fn theme_picker_move(&mut self, delta: isize, cx: &mut Context<Self>) {
        // Compute the filtered theme count so movement stays within the
        // visible (filtered) rows, not the full unfiltered list.
        let q = self.theme_picker_filter.to_lowercase();
        let n = self
            .theme_engine
            .available
            .iter()
            .filter(|t| {
                q.is_empty()
                    || t.name.to_lowercase().contains(&q)
                    || t.id.to_lowercase().contains(&q)
            })
            .count();
        if n == 0 {
            return;
        }
        let next = move_selection_wrap(self.theme_picker_selected, n, delta);
        self.theme_picker_select(next, cx);
    }

    /// Set the picker filter text and re-center selection on the first match.
    pub(crate) fn theme_picker_set_filter(&mut self, filter: String, cx: &mut Context<Self>) {
        self.theme_picker_filter = filter;
        self.theme_picker_selected = 0;
        cx.notify();
    }

    /// Theme Picker modal input (takes priority when open). Returns `true` if
    /// the key was consumed.
    pub(crate) fn handle_theme_picker_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.theme_picker_open {
            return false;
        }
        let key = to_key_input(event).and_then(|k| k.to_core_key());
        let Some(key) = key else {
            return false;
        };
        match key {
            KeyInput::Esc | KeyInput::Ctrl('[') => {
                self.theme_picker_cancel(cx);
                window.focus(&self.focus_handle);
                true
            }
            KeyInput::Enter => {
                self.theme_picker_commit(cx);
                window.focus(&self.focus_handle);
                true
            }
            KeyInput::Down => {
                self.theme_picker_move(1, cx);
                true
            }
            KeyInput::Up => {
                self.theme_picker_move(-1, cx);
                true
            }
            KeyInput::Char(c) if !c.is_control() => {
                // Every printable character types into the filter buffer —
                // j, k, g, G, q, f, c, +, -, 0, ., /, :, > etc. all type.
                self.theme_picker_filter.push(c);
                let filter = self.theme_picker_filter.clone();
                self.theme_picker_set_filter(filter, cx);
                true
            }
            KeyInput::Backspace => {
                self.theme_picker_filter.pop();
                let filter = self.theme_picker_filter.clone();
                self.theme_picker_set_filter(filter, cx);
                true
            }
            _ => false,
        }
    }

    /// Handle font zoom (Ctrl++/-/0). Returns `true` if the key was consumed.
    pub(crate) fn handle_font_zoom(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        match keystroke.key.as_str() {
            "=" | "plus" => {
                self.set_font_size(self.font_size + 1.0, cx);
                true
            }
            "minus" | "-" => {
                self.set_font_size(self.font_size - 1.0, cx);
                true
            }
            "0" => {
                self.set_font_size(14.0, cx);
                true
            }
            _ => false,
        }
    }
}
