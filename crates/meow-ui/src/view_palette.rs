use crate::theme::ThemeOverrides;
use crate::to_key_input;
use crate::view::EditorView;
use gpui::{Context, KeyDownEvent};
use meow_core::{Buffer, KeyInput, Mode, Position};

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
    let key = to_key_input(event).map(|k| k.to_core_key());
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
                view.palette_execute(&id, cx);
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
    true
}

/// Command Palette actions on `EditorView`.
///
/// Kept in a separate file so `view_actions.rs` stays under the LOC cap.
impl EditorView {
    pub(crate) fn palette_open(&mut self, cx: &mut Context<Self>) {
        self.session.workspace.home_screen = false;
        self.palette_open = true;
        self.palette_selected = 0;
        self.palette_filter.clear();
        cx.notify();
    }

    pub(crate) fn palette_close(&mut self, cx: &mut Context<Self>) {
        self.palette_open = false;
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
        self.palette_filter = filter;
        self.palette_selected = 0;
        self.palette_scroll_handle.scroll_to_item(0);
        cx.notify();
    }

    /// Execute the palette command with the given `id`.
    pub(crate) fn palette_execute(&mut self, id: &str, cx: &mut Context<Self>) {
        self.palette_close(cx);

        let ws = &mut self.session.workspace;
        match id {
            "theme.select" => {
                self.theme_picker_open(cx);
            }
            "file.open-file" => {
                self.open_file_picker(cx);
            }
            "markdown.toggle-preview" => {
                self.cycle_preview_mode(cx);
            }
            "luna.toggle-dock" => {
                crate::luna::toggle_luna(self);
            }
            "luna.inline-edit" => {
                self.luna_ui.inline_edit_open = true;
                self.luna_ui.inline_edit_input.clear();
                cx.notify();
            }
            id if id.starts_with("theme.accent.") => {
                let accent_name = id.strip_prefix("theme.accent.").unwrap();
                let accent = match accent_name {
                    "default" => None,
                    "blue" => Some(0x0969da),
                    "lavender" => Some(0x8250df),
                    "mauve" => Some(0xc4a7e7),
                    "green" => Some(0x1a7f37),
                    "peach" => Some(0xe0af68),
                    "pink" => Some(0xf7768e),
                    "teal" => Some(0x2a9d8f),
                    _ => None,
                };
                if let Some(a) = accent {
                    self.theme_engine.apply_overrides(ThemeOverrides {
                        accent: Some(a),
                        cursor: None,
                        selection: None,
                    });
                } else {
                    // Default: clear override (revert to theme's built-in accent).
                    self.theme_engine.apply_overrides(ThemeOverrides {
                        accent: None,
                        cursor: None,
                        selection: None,
                    });
                }
                self.theme = self.theme_engine.current_theme().clone();
                cx.notify();
            }
            id if id.starts_with("theme.") => {
                let theme_id = id.strip_prefix("theme.").unwrap();
                if theme_id == "auto" {
                    // Follow the system preference.
                    let kind = if self.theme_engine.system_is_light {
                        meow_core::theme::ThemeKind::Light
                    } else {
                        meow_core::theme::ThemeKind::Dark
                    };
                    self.theme_engine.switch_to_kind(kind);
                } else {
                    self.theme_engine.switch(theme_id);
                }
                self.theme = self.theme_engine.current_theme().clone();
                cx.notify();
            }
            "setting.soft-wrap" => {
                ws.wrap = !ws.wrap;
                cx.notify();
            }
            "setting.line-numbers" => {
                ws.number = !ws.number;
                cx.notify();
            }
            "setting.relative-line-numbers" => {
                ws.toggle_relative_numbers();
                cx.notify();
            }
            "setting.minimap" => {
                ws.minimap = !ws.minimap;
                cx.notify();
            }
            "setting.ignore-case" => {
                ws.ignorecase = !ws.ignorecase;
                cx.notify();
            }
            "setting.font-increase" => {
                self.set_font_size(self.font_size + 1.0, cx);
            }
            "setting.font-decrease" => {
                self.set_font_size(self.font_size - 1.0, cx);
            }
            "setting.font-reset" => {
                self.set_font_size(14.0, cx);
            }
            "config.open-global" => {
                self.open_config_file(meow_engine::config::global_config_path(), cx);
            }
            "config.init-workspace" => {
                self.init_workspace_config(cx);
            }
            "config.reload" => {
                self.reload_config(cx);
            }
            "file.find-files" => {
                self.open_file_picker(cx);
            }
            "file.reopen-closed-tab" => {
                self.reopen_closed_tab(cx);
            }
            "search.live-grep" => {
                self.open_live_grep(cx);
            }
            "explorer.toggle" => {
                self.toggle_sidebar(cx);
            }
            "explorer.collapse-all" => {
                self.explorer_collapse_all(cx);
            }
            "buffer.new-file" => {
                self.new_scratch(cx);
            }
            "buffer.close-tab" => {
                self.close_buffer(cx);
            }
            "help.tutor" => {
                self.open_tutor_buffer(cx);
            }
            "help.quick-reference" => {
                ws.home_screen = false;
                if let Some(idx) = ws.buffers.iter().position(|b| b.title() == "Help") {
                    ws.active_buffer = idx;
                } else {
                    let mut buf = Buffer::empty();
                    buf.display_title = Some("Help".to_string());
                    buf.insert_str(
                        Position::origin(),
                        include_str!("../../../crates/meow-engine/help.txt"),
                    );
                    buf.dirty = false;
                    ws.buffers.push(buf);
                    ws.active_buffer = ws.buffers.len() - 1;
                }
                self.session.vim.mode = Mode::Normal;
                cx.notify();
            }
            _ => {}
        }
    }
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
