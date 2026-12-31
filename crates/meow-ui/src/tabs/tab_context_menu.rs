//! Tab right-click context menu.
//!
//! A crisp `0px`-corner, `1px`-bordered floating menu anchored at the cursor
//! position when a tab is right-clicked. It is rendered at the root level (see
//! [`crate::view::view_render`]) so it can float above the tab bar. Opening it pushes
//! [`crate::focus_stack::UiLayer::TabContextMenu`] onto the focus stack;
//! selecting an item (or clicking away / `Esc`) pops it.

use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Pixels, Point,
    Styled, div, px,
};

use crate::theme::Theme;
use crate::view::EditorView;

/// Open tab context menu state: the target tab index and the anchor position
/// (screen space) where the menu should appear.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TabContextMenuState {
    pub(crate) tab_idx: usize,
    pub(crate) anchor: Point<Pixels>,
}

/// A single context-menu action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TabMenuAction {
    Close,
    CloseOthers,
    CloseToRight,
    CloseSaved,
    Pin,
    Unpin,
    SplitRight,
    CopyRelativePath,
    RevealInExplorer,
}

impl TabMenuAction {
    /// Menu item label.
    pub(crate) fn label(self) -> &'static str {
        match self {
            TabMenuAction::Close => "Close",
            TabMenuAction::CloseOthers => "Close Others",
            TabMenuAction::CloseToRight => "Close to the Right",
            TabMenuAction::CloseSaved => "Close Saved",
            TabMenuAction::Pin => "Pin Tab",
            TabMenuAction::Unpin => "Unpin Tab",
            TabMenuAction::SplitRight => "Split Right",
            TabMenuAction::CopyRelativePath => "Copy Relative Path",
            TabMenuAction::RevealInExplorer => "Reveal in Explorer",
        }
    }
}

/// Build the tab context menu `Div` from the view's open menu state. Returns
/// an empty `Div` when no menu is open, so callers can unconditionally
/// `.child()` it into the render chain.
pub(crate) fn tab_menu_div(
    view: &mut EditorView,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let Some(state) = view.tab_context_menu else {
        return div();
    };
    render_tab_context_menu(view, theme, cx, true, Some(state)).unwrap_or_else(|| div())
}

/// Render the open tab context menu.
///
/// `open` is whether the menu is currently open; `state` holds the target tab
/// and anchor. Returns `None` when closed.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_tab_context_menu(
    view: &mut EditorView,
    theme: &Theme,
    cx: &mut Context<EditorView>,
    open: bool,
    state: Option<TabContextMenuState>,
) -> Option<Div> {
    let state = state?;
    if !open {
        return None;
    }

    let buffers = &view.session.workspace.buffers;
    let tab_idx = state.tab_idx.min(buffers.len().saturating_sub(1));
    let buf = buffers.get(tab_idx)?;
    let pinned = buf.pinned;

    let has_others = buffers.len() > 1;
    let has_right = tab_idx + 1 < buffers.len();
    let has_saved_non_pinned = buffers
        .iter()
        .enumerate()
        .any(|(i, b)| i != tab_idx && !b.dirty && !b.pinned);

    let items: Vec<(TabMenuAction, bool)> = vec![
        (TabMenuAction::Close, true),
        (TabMenuAction::CloseOthers, has_others),
        (TabMenuAction::CloseToRight, has_right),
        (TabMenuAction::CloseSaved, has_saved_non_pinned),
        (
            if pinned {
                TabMenuAction::Unpin
            } else {
                TabMenuAction::Pin
            },
            true,
        ),
        (TabMenuAction::SplitRight, true),
        (TabMenuAction::CopyRelativePath, buf.path.is_some()),
        (TabMenuAction::RevealInExplorer, buf.path.is_some()),
    ];

    let anchor_x = state.anchor.x.to_f64() as f32;
    let anchor_y = state.anchor.y.to_f64() as f32;

    let mut menu: Div = div()
        .absolute()
        .left(px(anchor_x))
        .top(px(anchor_y))
        .w(px(200.0))
        .min_w_0()
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .text_size(px(13.0));

    for (action, enabled) in items {
        let label = action.label();
        let disabled = !enabled;
        let mut item = div()
            .h(px(26.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .cursor_pointer()
            .rounded_none()
            .text_color(if disabled {
                gpui::rgb(theme.fg_muted)
            } else {
                gpui::rgb(theme.fg_primary)
            })
            .bg(if disabled {
                Background::from(gpui::rgb(theme.bg_panel))
            } else {
                Background::from(gpui::transparent_black())
            })
            .child(label.to_string());

        if enabled {
            item = item
                .hover(|s| {
                    s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                        .text_color(gpui::rgb(theme.accent))
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this: &mut EditorView, _, _, mut_cx| {
                        mut_cx.stop_propagation();
                        this.apply_tab_menu_action(action, tab_idx, mut_cx);
                        mut_cx.notify();
                    }),
                );
        }

        menu = menu.child(item);
    }

    Some(menu)
}
