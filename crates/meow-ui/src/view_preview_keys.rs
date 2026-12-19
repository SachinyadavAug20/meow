//! Preview-viewport keyboard handling, split out of `view_input.rs` to keep
//! that file well under the 300 LOC cap.

use gpui::{Context, Keystroke};
use meow_core::Mode;

use crate::view::EditorView;

impl EditorView {
    /// Handle preview viewport keys (only when no modal/prompt/search/command
    /// bar is open). Returns `true` when the key was consumed; `false` lets it
    /// fall through to the Vim engine — so `:` (command bar) and `/` (search)
    /// keep working from Preview mode.
    pub(crate) fn handle_preview_keys(
        &mut self,
        keystroke: &Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = keystroke.key.as_str();
        let shift = keystroke.modifiers.shift;
        let ctrl = keystroke.modifiers.control;
        // Image / SVG zoom keys (only for image and SVG previews).
        if self.is_image_or_svg_preview() {
            let zoomed = match key {
                "=" | "+" => {
                    self.zoom_preview_in(cx);
                    true
                }
                "-" => {
                    self.zoom_preview_out(cx);
                    true
                }
                "0" => {
                    self.zoom_preview_reset(cx);
                    true
                }
                "f" if !shift => {
                    self.toggle_preview_fit(cx);
                    true
                }
                "c" if !shift => {
                    self.cycle_preview_bg(cx);
                    true
                }
                _ => false,
            };
            if zoomed {
                return true;
            }
        }

        // Ctrl+D / Ctrl+U page-scroll the preview viewport.
        if ctrl {
            match key {
                "d" => {
                    let viewport_h = self.screen_rows as f32 * self.cell_h;
                    self.scroll_preview_by(viewport_h * 0.5, cx);
                    return true;
                }
                "u" => {
                    let viewport_h = self.screen_rows as f32 * self.cell_h;
                    self.scroll_preview_by(-viewport_h * 0.5, cx);
                    return true;
                }
                _ => {}
            }
        }
        match key {
            "pagedown" => {
                let viewport_h = self.screen_rows as f32 * self.cell_h;
                self.scroll_preview_by(viewport_h * 0.5, cx);
                true
            }
            "pageup" => {
                let viewport_h = self.screen_rows as f32 * self.cell_h;
                self.scroll_preview_by(-viewport_h * 0.5, cx);
                true
            }
            // Shift+g jumps to the bottom; bare g to the top.
            "G" | "end" => {
                self.scroll_preview_to_bottom(cx);
                true
            }
            "g" if shift => {
                self.scroll_preview_to_bottom(cx);
                true
            }
            "g" | "home" => {
                self.scroll_preview_to_top(cx);
                true
            }
            "j" | "down" => {
                self.scroll_preview_by(56.0, cx);
                true
            }
            "k" | "up" => {
                self.scroll_preview_by(-56.0, cx);
                true
            }
            "escape" | "q" => {
                if self.session.workspace.sidebar_open {
                    self.session.vim.mode = Mode::FileExplorer;
                    if let Some(explorer) = &mut self.session.explorer
                        && let Some(buf) = self.session.workspace.active_buffer()
                        && let Some(path) = buf.path.as_deref()
                    {
                        explorer.reveal_path(path);
                        if let Some(e) = &self.session.explorer {
                            self.scroll_explorer_to(e.selected, gpui::ScrollStrategy::Center);
                        }
                    }
                } else {
                    self.close_buffer(cx);
                }
                true
            }
            // Unhandled keys (`:`, `/`, `?`, vim commands…) go to the engine.
            _ => false,
        }
    }
}
