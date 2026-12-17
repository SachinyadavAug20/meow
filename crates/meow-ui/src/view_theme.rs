use crate::view::EditorView;
use gpui::Context;

impl EditorView {
    /// Open the live-preview Theme Picker modal.
    pub(crate) fn theme_picker_open(&mut self, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.theme_picker_open = true;
        self.theme_picker_selected = 0;
        self.theme_picker_filter.clear();
        self.theme_picker_scroll_handle.scroll_to_item(0);
        cx.notify();
    }

    /// Cancel the live preview and close the picker.
    pub(crate) fn theme_picker_cancel(&mut self, cx: &mut Context<Self>) {
        self.theme_engine.cancel_preview();
        self.theme = self.theme_engine.current_theme().clone();
        self.theme_picker_open = false;
        cx.notify();
    }

    /// Commit the live preview as the active theme and close the picker.
    pub(crate) fn theme_picker_commit(&mut self, cx: &mut Context<Self>) {
        self.theme_engine.commit_preview();
        self.theme = self.theme_engine.current_theme().clone();
        self.theme_picker_open = false;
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
        let n = self.theme_engine.available.len();
        if n == 0 {
            return;
        }
        let cur = self.theme_picker_selected as isize;
        let next = (cur + delta).rem_euclid(n as isize) as usize;
        self.theme_picker_select(next, cx);
    }

    /// Set the picker filter text and re-center selection on the first match.
    pub(crate) fn theme_picker_set_filter(&mut self, filter: String, cx: &mut Context<Self>) {
        self.theme_picker_filter = filter;
        self.theme_picker_selected = 0;
        cx.notify();
    }
}
