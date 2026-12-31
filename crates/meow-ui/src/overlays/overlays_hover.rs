//! Sharp `0px` hover card for `K` / LSP hover documentation and line
//! diagnostics.
//!
//! Anchored below (or above, when near the bottom edge) the cursor's screen
//! position, clamped inside the canvas bounds.

use gpui::{Background, Div, ParentElement, Styled, div, px};

use crate::canvas::canvas_painting::LEFT_PAD;
use crate::theme::Theme;
use crate::tokens::{RAIL_W, SPACE_MD, SPACE_SM, STATUS_BAR_H, TEXT_CHROME, TEXT_UI};
use crate::view::EditorView;

/// Max width / height of the hover card.
pub const HOVER_CARD_MAX_W: f32 = 580.0;
pub const HOVER_CARD_MAX_H: f32 = 260.0;

/// Render a floating hover card if `LspState::hover` is open. Returns `None`
/// when there is nothing to show.
///
/// `anchor_x`/`anchor_y` are the cursor's screen position (computed by the
/// caller in `view_render.rs`). The card is placed below the anchor, or above
/// it when there is insufficient room below.
#[allow(clippy::too_many_arguments)]
pub fn render_hover_card(
    view: &EditorView,
    theme: &Theme,
    anchor_x: f32,
    anchor_y: f32,
    win_w: f32,
    win_h: f32,
    _cell_w: f32,
    cell_h: f32,
) -> Option<Div> {
    let hover = view.session.lsp_state.hover.as_ref()?;
    if !hover.is_open() {
        return None;
    }

    let left_offset = editor_left_offset(view);
    let card_w = HOVER_CARD_MAX_W.min((win_w - left_offset - 2.0 * SPACE_MD).max(200.0));
    let card_h = HOVER_CARD_MAX_H;
    let max_bottom = (win_h - STATUS_BAR_H - SPACE_SM).max(card_h + SPACE_MD);

    // Place cleanly below the cursor line (`anchor_y + cell_h + SPACE_SM`);
    // flip above only when insufficient room below, clamped inside viewport.
    let mut y = anchor_y + cell_h + SPACE_SM;
    if y + card_h > max_bottom {
        if anchor_y > card_h + SPACE_SM {
            y = anchor_y - card_h - SPACE_SM;
        } else {
            y = (max_bottom - card_h).max(SPACE_MD);
        }
    }
    y = y.clamp(SPACE_MD, (max_bottom - card_h).max(SPACE_MD));
    let mut x = anchor_x;
    if x + card_w > win_w - SPACE_MD {
        x = (win_w - card_w - SPACE_MD).max(left_offset + SPACE_MD);
    }
    x = x.max(left_offset + SPACE_MD);

    let mut card = div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(card_w))
        .max_w(px(card_w))
        .max_h(px(card_h))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border))
        .rounded_none()
        .overflow_hidden()
        .flex()
        .flex_col()
        .p(px(SPACE_MD))
        .gap(px(SPACE_SM));

    // Line diagnostics at the top, color-coded by severity keyword prefix.
    let has_diagnostics = !hover.diagnostics.is_empty();
    for message in &hover.diagnostics {
        let message = message.clone();
        let is_error = message.starts_with("error:");
        card = card.child(
            div()
                .text_size(px(TEXT_CHROME))
                .text_color(gpui::rgb(if is_error {
                    theme.error
                } else {
                    theme.warning
                }))
                .child(message),
        );
    }

    // 1px divider between diagnostics and the symbol signature/docs block.
    let has_docs = !hover.markdown.is_empty();
    if has_diagnostics && has_docs {
        card = card.child(
            div()
                .h(px(1.0))
                .w_full()
                .bg(gpui::Background::from(gpui::rgb(theme.border_subtle))),
        );
    }

    // Markdown / documentation body — monospace for the signature block.
    if has_docs {
        for line in hover.markdown.lines() {
            if line.is_empty() {
                card = card.child(div().h(px(SPACE_SM)));
            } else {
                // Trim trailing whitespace/newlines so no orphan `` ` `` wraps alone.
                let line = line.trim_end().to_string();
                if line.is_empty() {
                    continue;
                }
                card = card.child(
                    div()
                        .w_full()
                        .text_size(px(TEXT_UI))
                        .text_color(gpui::rgb(theme.fg_primary))
                        .font_family(theme.code_font.clone())
                        .child(line),
                );
            }
        }
    }

    Some(card)
}

/// Pure left-edge X coordinate of the main editor panel relative to window `x = 0`.
pub(crate) fn compute_editor_left_offset(
    zen: bool,
    explorer_or_outline_open: bool,
    git_open: bool,
) -> f32 {
    if zen {
        return 0.0;
    }
    RAIL_W
        + if explorer_or_outline_open {
            crate::tokens::SIDEBAR_W
        } else {
            0.0
        }
        + if git_open {
            crate::tokens::SIDEBAR_W
        } else {
            0.0
        }
}

/// Left-edge X coordinate of the main editor panel for the current `EditorView`.
pub(crate) fn editor_left_offset(view: &EditorView) -> f32 {
    compute_editor_left_offset(
        crate::view::view_zen::zen_active(view),
        view.session.workspace.sidebar_open || view.session.workspace.outline_open,
        view.git_sidebar.open,
    )
}

/// Screen X anchor for a buffer column inside the main editor panel.
pub(crate) fn anchor_x_for_offset(left_offset: f32, gutter_w: f32, col: usize, cell_w: f32) -> f32 {
    left_offset + gutter_w + LEFT_PAD + col as f32 * cell_w
}

/// Hover card activation helper: builds anchor screen position from the buffer
/// cursor.
pub fn hover_anchor(
    view: &EditorView,
    cell_w: f32,
    cell_h: f32,
    gutter_w: f32,
    canvas_top: f32,
) -> Option<(f32, f32)> {
    let hover = view.session.lsp_state.hover.as_ref()?;
    if !hover.is_open() {
        return None;
    }
    let buf = view.get_buffer()?;
    let pos = buf.cursor_position();
    let line = hover.anchor_line.min(pos.line);
    let col = hover.anchor_col.min(pos.col);
    let scroll_top = view.session.workspace.scroll_top;
    let rel_line = line.saturating_sub(scroll_top);
    let x = anchor_x_for_offset(editor_left_offset(view), gutter_w, col, cell_w);
    let y = canvas_top + crate::canvas::canvas_painting::TOP_PAD + rel_line as f32 * cell_h;
    Some((x, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::SIDEBAR_W;

    #[test]
    fn editor_left_offset_tracks_sidebars_and_zen() {
        assert_eq!(compute_editor_left_offset(true, true, true), 0.0);
        assert_eq!(compute_editor_left_offset(false, false, false), RAIL_W);
        assert_eq!(
            compute_editor_left_offset(false, true, false),
            RAIL_W + SIDEBAR_W
        );
        assert_eq!(
            compute_editor_left_offset(false, false, true),
            RAIL_W + SIDEBAR_W
        );
        assert_eq!(
            compute_editor_left_offset(false, true, true),
            RAIL_W + 2.0 * SIDEBAR_W
        );
    }

    #[test]
    fn anchor_x_shifts_by_explorer_and_git_sidebars() {
        let base = anchor_x_for_offset(
            compute_editor_left_offset(false, false, false),
            56.0,
            8,
            8.0,
        );
        let with_explorer =
            anchor_x_for_offset(compute_editor_left_offset(false, true, false), 56.0, 8, 8.0);
        let with_both =
            anchor_x_for_offset(compute_editor_left_offset(false, true, true), 56.0, 8, 8.0);
        assert_eq!(with_explorer - base, SIDEBAR_W);
        assert_eq!(with_both - base, 2.0 * SIDEBAR_W);
    }
}
