//! Live Grep Replace mode row for `overlays_grep.rs`.
//!
//! Adds a crisp Replace input beneath the Find query and a primary
//! "Replace All (N in M files)" CTA. Sharp `0px` grid throughout.

use crate::{
    theme::Theme,
    tokens::{SPACE_MD, TEXT_CHROME, TEXT_MICRO},
    view::EditorView,
};
use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px,
};
use meow_engine::workspace_replace::ReplacePreview;

/// Render the Replace input row shown beneath the Find query when
/// `grep_replace_open` is true. Returns `None` when replace mode is off.
pub(crate) fn render_replace_row(
    replace_open: bool,
    replace_focused: bool,
    replace_query: &str,
    theme: &Theme,
    cx: &mut gpui::Context<EditorView>,
    preview: &ReplacePreview,
) -> Option<Div> {
    if !replace_open {
        return None;
    }
    let focused = replace_focused;

    let cta_label = if preview.total_matches > 0 {
        format!(
            "Replace All ({} in {} file{})",
            preview.total_matches,
            preview.files_matched,
            if preview.files_matched == 1 { "" } else { "s" }
        )
    } else {
        "Replace All (0 matches)".to_string()
    };
    let cta_enabled = preview.total_matches > 0 && !replace_query.trim().is_empty();

    Some(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(SPACE_MD))
            .px(px(SPACE_MD))
            .py(px(4.0))
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .border_b_1()
            .border_color(gpui::rgb(theme.border_strong))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(TEXT_MICRO))
                    .text_color(gpui::rgb(theme.fg_secondary))
                    .child("Replace"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_primary))
                    .bg(if focused {
                        Background::from(gpui::rgb(theme.bg_elevated))
                    } else {
                        Background::from(gpui::rgb(theme.bg_panel))
                    })
                    .border_1()
                    .border_color(if focused {
                        gpui::rgb(theme.border_active)
                    } else {
                        gpui::rgb(theme.border_strong)
                    })
                    .rounded_none()
                    .child(if replace_query.is_empty() {
                        "Replace with…".to_string()
                    } else {
                        replace_query.to_string()
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this: &mut EditorView, _, _, mut_cx| {
                            this.grep_replace_focused = true;
                            mut_cx.stop_propagation();
                            mut_cx.notify();
                        }),
                    ),
            )
            .child(
                // Primary Replace All CTA: theme.accent fill + accent_fg text.
                div()
                    .h(px(22.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .px(px(SPACE_MD))
                    .text_size(px(TEXT_CHROME))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::rgb(theme.accent_fg()))
                    .bg(if cta_enabled {
                        gpui::rgb(theme.accent)
                    } else {
                        gpui::rgb(theme.bg_elevated)
                    })
                    .border_1()
                    .border_color(gpui::rgb(theme.border_strong))
                    .rounded_none()
                    .cursor_pointer()
                    .child(cta_label)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this: &mut EditorView, _, _, mut_cx| {
                            if cta_enabled {
                                this.apply_workspace_replace(mut_cx);
                            }
                            mut_cx.stop_propagation();
                        }),
                    ),
            ),
    )
}

/// Handle keyboard input in the Replace input while Live Grep replace mode is
/// open. Returns `true` if the key was consumed.
pub(crate) fn handle_replace_input(
    view: &mut EditorView,
    keystroke: &gpui::Keystroke,
    cx: &mut Context<EditorView>,
) -> bool {
    let key = keystroke.key.as_str();
    match key {
        "enter" => {
            if !keystroke.modifiers.shift {
                // Commit replace if there are matches.
                if view.grep_replace_query.trim().is_empty() {
                    return true;
                }
                // Need a preview to know match count; trigger via apply which
                // recomputes. We delegate to the CTA path.
                return true;
            }
            false
        }
        "escape" => {
            view.grep_replace_query.clear();
            view.grep_replace_open = false;
            cx.notify();
            true
        }
        "backspace" => {
            view.grep_replace_query.pop();
            cx.notify();
            true
        }
        _ => {
            if let Some(t) = crate::keymap_input::keystroke_printable_text(keystroke) {
                let prev = view.grep_replace_query.len();
                for ch in t.chars().filter(|c| !c.is_control()) {
                    view.grep_replace_query.push(ch);
                }
                if view.grep_replace_query.len() != prev {
                    cx.notify();
                    return true;
                }
            }
            false
        }
    }
}

impl EditorView {
    /// Apply the workspace replace: run `apply_workspace_replace`, reload every
    /// open matching buffer, re-run the grep search, and set a status message.
    pub(crate) fn apply_workspace_replace(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.session.workspace.root_dir.clone() else {
            return;
        };
        let grep = self.session.grep.as_ref();
        let needle = grep.map(|g| g.query.trim().to_string()).unwrap_or_default();
        if needle.is_empty() {
            return;
        }
        let replacement = self.grep_replace_query.trim().to_string();
        let case_sensitive = true; // literal replace is case-sensitive by default

        match meow_engine::workspace_replace_apply::apply_workspace_replace(
            &root,
            &needle,
            &replacement,
            case_sensitive,
        ) {
            Ok((count, paths)) => {
                // Reload every open buffer that was modified by replacing
                // its rope content with the new file contents.
                for path in &paths {
                    if let Some(idx) = self
                        .session
                        .workspace
                        .buffers
                        .iter()
                        .position(|b| b.path.as_deref() == Some(path.as_path()))
                    {
                        if let Some(buf) = self.session.workspace.buffers.get_mut(idx)
                            && let Ok(text) = std::fs::read_to_string(path)
                        {
                            let total = text.len();
                            buf.replace_range(0, total, &text);
                            buf.dirty = false;
                            buf.saved_revision = buf.revision;
                        }
                        let _ = idx;
                    }
                }
                // Re-run grep to refresh results.
                if let Some(grep) = self.session.grep.as_mut() {
                    grep.search();
                }
                self.session.workspace.set_status(format!(
                    "Replaced {count} occurrence{plural} in {nfiles} file{fplural}",
                    count = count,
                    plural = if count == 1 { "" } else { "s" },
                    nfiles = paths.len(),
                    fplural = if paths.len() == 1 { "" } else { "s" }
                ));
            }
            Err(e) => {
                self.session
                    .workspace
                    .set_status(format!("Replace failed: {e}"));
            }
        }
        cx.notify();
    }
}
