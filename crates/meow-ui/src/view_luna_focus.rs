//! Focus helpers for EditorView: mutual-exclusion between code editor and
//! Luna composer, plus the composer caret blink timer.

use crate::view::EditorView;

impl EditorView {
    /// Returns `true` when the code editor pane is the active input target:
    /// the view has focus, the Luna composer is NOT focused, and no text
    /// input modal (settings, inline edit, etc.) is capturing keystrokes.
    pub(crate) fn editor_has_focus(&self) -> bool {
        self.focused
            && !self.luna_ui.composer_focused
            && !crate::view_inline_edit::is_text_input_modal_open(self)
    }

    /// Returns `true` when Luna owns keyboard focus: the view has focus, Luna
    /// is open, and the composer is focused (so keystrokes go into Luna, not
    /// the code editor).
    pub(crate) fn luna_has_focus(&self) -> bool {
        self.focused && self.luna_ui.luna_open && self.luna_ui.composer_focused
    }

    /// Restart the composer caret blink timer (530ms). The timer self-terminates
    /// when the composer loses focus, Luna closes, or the generation counter
    /// changes — so timers never leak.
    pub(crate) fn reset_composer_blink(&mut self, cx: &mut gpui::Context<EditorView>) {
        self.luna_ui.composer_blink_on = true;
        self.luna_ui.composer_blink_gen = self.luna_ui.composer_blink_gen.wrapping_add(1);
        let blink_gen = self.luna_ui.composer_blink_gen;
        let weak = cx.entity().downgrade();
        cx.spawn(async move |_this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(530))
                    .await;
                let should_stop = match weak.upgrade() {
                    Some(view) => view
                        .update(cx, |view, _cx| {
                            !view.luna_ui.composer_focused
                                || !view.luna_ui.luna_open
                                || view.luna_ui.composer_blink_gen != blink_gen
                        })
                        .unwrap_or(true),
                    None => return,
                };
                // Self-terminate if focus moved away or a newer blink was requested.
                if should_stop {
                    return;
                }
                match weak.upgrade() {
                    Some(view) => {
                        view.update(cx, |view, inner_cx| {
                            view.luna_ui.composer_blink_on = !view.luna_ui.composer_blink_on;
                            inner_cx.notify();
                        })
                        .ok();
                    }
                    None => return,
                }
            }
        })
        .detach();
    }
}
