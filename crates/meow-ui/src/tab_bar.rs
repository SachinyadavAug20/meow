use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::icons::{book_open_icon, close_icon, plus_icon, render_file_icon};
use crate::theme::Theme;
use crate::tokens::HEADER_ROW_H;
use crate::view::EditorView;

use meow_core::{Buffer, KeyInput, Mode};
use meow_engine::git_status::{GitFileState, GitStatus};

pub const TAB_BAR_HEIGHT: f32 = crate::tokens::TAB_BAR_H;
pub const TAB_CLOSE_SIZE: f32 = 18.0;

/// Style a single buffer tab.
///
/// Layout: `[14px file_icon] [gap 6px] [filename] [gap 8px] [12px close ×]`,
/// left-aligned with `px(12.0)` horizontal padding and `h_full()` height.
/// The active tab gets a crisp 2px `theme.accent` bar painted *absolutely* on
/// its top edge (so it never shifts the tab's content the way `border_t_2`
/// would) plus a subtle 1px right `theme.border_subtle` hairline separating
/// it from its neighbor.
///
/// The ✕ button carries its own id and click handler so it closes *this* tab
/// (`idx`) instead of falling through to the tab-switch handler.
#[allow(clippy::too_many_arguments)]
pub fn render_tab(
    label: &str,
    path: Option<&std::path::Path>,
    active: bool,
    dirty: bool,
    theme: &Theme,
    git_state: Option<GitFileState>,
    idx: usize,
    cx: &mut Context<EditorView>,
) -> Div {
    let mut tab = div()
        .px(px(10.0))
        .h_full()
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_sm()
        .cursor_pointer()
        .min_w_0()
        // Every tab gets a crisp 1px right hairline so adjacent tabs are
        // always separated by a uniform border, active or not.
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle));

    if active {
        tab = tab
            .relative()
            .bg(Background::from(gpui::rgb(theme.bg_editor)))
            .text_color(gpui::rgb(theme.fg_primary))
            // Crisp 2px mint indicator painted over the top edge — absolute, so the
            // filename/icon row stays vertically aligned with inactive tabs.
            .child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .w_full()
                    .h(px(2.0))
                    .bg(Background::from(gpui::rgb(theme.accent))),
            );
    } else {
        tab = tab
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .text_color(gpui::rgb(theme.fg_secondary))
            .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    }

    // 14px SVG file icon (never the "selected" variant: that ink is meant for
    // accent-filled contexts and disappears against the editor background).
    // The Tutor tab gets the book_open icon so it matches the Activity Rail
    // and reads as intentional rather than a missing icon.
    if label == "Tutor" {
        tab = tab.child(book_open_icon(14.0, theme.accent).flex_shrink_0());
    } else if let Some(p) = path {
        let name = p.to_str().unwrap_or("file");
        tab = tab.child(render_file_icon(name, 14.0, false, theme).flex_shrink_0());
    }

    // Filename label: wraps with ellipsis so long filenames don't push the
    // close button off the tab on narrow windows.
    tab = tab.child(
        div()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(label.to_string()),
    );

    // Git status badge: M / U / D.
    if let Some(state) = git_state {
        let (badge_text, badge_color) = match state {
            GitFileState::Modified => ("M", theme.warning),
            GitFileState::Untracked => ("U", theme.success),
            GitFileState::Added => ("A", theme.accent),
            GitFileState::Deleted => ("D", theme.error),
        };
        tab = tab.child(
            div()
                .text_size(px(9.0))
                .text_color(gpui::rgb(badge_color))
                .font_weight(FontWeight::BOLD)
                .ml(px(4.0))
                .child(badge_text.to_string()),
        );
    }

    if dirty {
        tab = tab.child(
            div()
                .w(px(6.0))
                .h(px(6.0))
                .rounded_none()
                .flex_shrink_0()
                .bg(Background::from(gpui::rgb(theme.tab_dirty))),
        );
    }

    // Close button: fixed 18×18 square with its own id + handler so clicking
    // it closes THIS tab and stops propagation to the tab switch. Never clips
    // or shifts because it's `flex_shrink_0()` with fixed dimensions.
    let close_btn = div()
        .id(("tab-close", idx))
        .w(px(TAB_CLOSE_SIZE))
        .h(px(TAB_CLOSE_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .flex_shrink_0()
        .child(close_icon(10.0).text_color(gpui::rgb(theme.tab_inactive_text)))
        .text_color(gpui::rgb(theme.tab_inactive_text))
        .hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                .text_color(gpui::rgb(theme.accent))
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            this.close_buffer_at(idx, cx);
            cx.stop_propagation();
        }));

    tab.child(close_btn)
}

/// Top buffer tab bar container.
///
/// Tabs shrink with `.min_w_0()` and filenames ellipsis so the active tab's
/// `×` close button stays visible on narrow windows.
pub fn render_tab_bar_container(theme: &Theme) -> Div {
    div()
        .h(px(TAB_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .min_w_0()
        .flex()
        .flex_row()
        .items_center()
        .px(px(10.0))
}

/// Build the full tab bar with clickable buffer tabs.
///
/// Each tab:
/// - left-click switches to that buffer (and leaves Explorer mode)
/// - middle-click closes the tab (respecting dirty-buffer guard)
/// - has a clickable close button (with stop_propagation)
/// - shows a git status badge (M/U/D) for tracked files
pub fn render_tab_bar(
    buffers: &[Buffer],
    active_idx: usize,
    git_status: &GitStatus,
    theme: &Theme,
    cx: &mut Context<EditorView>,
) -> Div {
    let mut container = render_tab_bar_container(theme);
    for (i, b) in buffers.iter().enumerate() {
        let active = i == active_idx;
        let label = b.title().to_string();
        let path = b.path.as_deref();
        let dirty = b.dirty;
        let git_state = path.and_then(|p| git_status.state_for(p));
        let mut tab =
            render_tab(&label, path, active, dirty, theme, git_state, i, cx).id(("tab", i));

        // Left-click: switch to this buffer.
        tab.interactivity()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.switch_buffer(i, cx);
                // Leave Explorer mode when clicking a tab.
                if matches!(this.session.vim.mode, Mode::FileExplorer) {
                    let _ = this.session.handle_key(KeyInput::Esc);
                }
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

        container = container.child(tab);
    }
    // Trailing `+` new-tab button following the tab sequence — exact
    // `w(px(HEADER_ROW_H)).h(px(HEADER_ROW_H))` = 34×34 square cell.
    container = container.child(
        div()
            .id("tab-new")
            .w(px(HEADER_ROW_H))
            .h(px(HEADER_ROW_H))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .rounded_none()
            .flex_shrink_0()
            .border_r_1()
            .border_color(gpui::rgb(theme.border_subtle))
            .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
            .child(plus_icon(14.0).text_color(gpui::rgb(theme.tab_inactive_text)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.new_scratch(cx);
                cx.stop_propagation();
            })),
    );
    container
}
