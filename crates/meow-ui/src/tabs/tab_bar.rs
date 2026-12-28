use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::icons::plus_icon;
use crate::tabs::tab_label::render_tab;
use crate::theme::Theme;
use crate::tokens::ICON_MD;
use crate::view::EditorView;

use meow_core::{Buffer, KeyInput, Mode};
use meow_engine::git_status::GitStatus;

pub const TAB_BAR_HEIGHT: f32 = crate::tokens::TAB_BAR_H;

/// Top buffer tab bar container.
pub fn render_tab_bar_container(theme: &Theme) -> Div {
    div()
        .h(px(TAB_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.bg_panel)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .min_w_0()
        .flex()
        .flex_row()
        .items_center()
}

/// Build the full tab bar with clickable buffer tabs.
///
/// Pinned tabs are sorted to the left of unpinned tabs. Each tab:
/// - left-click switches to that buffer (and leaves Explorer mode)
/// - middle-click closes the tab (respecting the dirty-buffer guard)
/// - has a clickable close button (dirty dot → close × on hover)
/// - shows a git status badge (M/U/D) for tracked files
/// - shows a dimmed disambiguation parent path when its basename is duplicated
pub fn render_tab_bar(
    buffers: &[Buffer],
    active_idx: usize,
    git_status: &GitStatus,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let mut container = render_tab_bar_container(theme);

    // Order: pinned tabs first (stable relative order), then unpinned tabs.
    let mut ordered: Vec<usize> = (0..buffers.len()).collect();
    ordered.sort_by(|&a, &b| {
        let pa = buffers[a].pinned;
        let pb = buffers[b].pinned;
        match pb.cmp(&pa) {
            std::cmp::Ordering::Equal => a.cmp(&b),
            other => other,
        }
    });

    // Disambiguation: compute the shortest unique parent path for each tab
    // that shares its basename with another open tab.
    let paths: Vec<&std::path::Path> = buffers
        .iter()
        .map(|b| b.path.as_deref().unwrap_or(std::path::Path::new("")))
        .collect();
    let disambiguation = crate::tabs::tab_disambiguation::disambiguate(&paths);

    // Scrollable tab strip: tabs flex and scroll horizontally on narrow
    // windows; the `+` new-tab button stays pinned outside (flex_shrink_0).
    let mut tab_strip = div()
        .id("tab-strip")
        .flex_1()
        .min_w_0()
        .overflow_x_scroll()
        .flex()
        .flex_row();
    for &i in &ordered {
        let active = i == active_idx;
        let label = buffers[i].title().to_string();
        let path = buffers[i].path.as_deref();
        let dirty = buffers[i].dirty;
        let pinned = buffers[i].pinned;
        let git_state = path.and_then(|p| git_status.state_for(p));
        let disambig = disambiguation[i].as_deref();
        let mut tab = render_tab(
            &label, disambig, path, active, dirty, pinned, theme, git_state, i, cx,
        );

        // Left-click: switch to this buffer.
        tab.interactivity()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.switch_buffer(i, cx);
                // Leave Explorer mode when clicking a tab.
                if matches!(this.session.vim.mode, Mode::FileExplorer) {
                    let _ = this.session.handle_key(KeyInput::Esc);
                }
                // Dismiss any open explorer prompt so Ctrl+W / Ctrl+T can't
                // leak into it after a tab click.
                this.dismiss_explorer_prompt(cx);
            }));

        // Middle-click on the tab: close THAT tab (not the active one),
        // respecting the dirty-buffer guard.
        tab.interactivity().on_mouse_down(
            MouseButton::Middle,
            cx.listener(move |this, _, _, cx| {
                this.close_buffer_at(i, cx);
                cx.stop_propagation();
            }),
        );
        // Right-click on the tab: open the tab context menu anchored at the
        // cursor position, clamped/positioned by the caller (view_render).
        tab.interactivity().on_mouse_down(
            MouseButton::Right,
            cx.listener(
                move |this: &mut EditorView,
                      event: &gpui::MouseDownEvent,
                      _,
                      mut_cx: &mut Context<EditorView>| {
                    mut_cx.stop_propagation();
                    this.tab_context_menu =
                        Some(crate::tabs::tab_context_menu::TabContextMenuState {
                            tab_idx: i,
                            anchor: event.position,
                        });
                    this.focus_stack
                        .push(crate::focus_stack::UiLayer::TabContextMenu);
                    mut_cx.notify();
                },
            ),
        );

        tab_strip = tab_strip.child(tab);
    }
    container = container.child(tab_strip);
    // Trailing `+` new-tab button following the tab sequence — exact
    // `w(px(TAB_BAR_H)).h(px(TAB_BAR_H))` = 34×34 square cell. No right
    // hairline when no content follows it.
    container = container.child(
        div()
            .id("tab-new")
            .w(px(TAB_BAR_HEIGHT))
            .h(px(TAB_BAR_HEIGHT))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .rounded_none()
            .flex_shrink_0()
            .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
            .child(plus_icon(ICON_MD).text_color(gpui::rgb(theme.tab_inactive_text)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.new_scratch(cx);
                cx.stop_propagation();
            })),
    );
    container
}
