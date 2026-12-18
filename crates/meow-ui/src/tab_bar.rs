use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement, Styled,
    div, px, transparent_black,
};

use crate::icons::{close_icon, plus_icon, render_file_icon};
use crate::theme::Theme;
use crate::view::EditorView;

use meow_core::{Buffer, KeyInput, Mode};
use meow_engine::git_status::{GitFileState, GitStatus};

pub const TAB_BAR_HEIGHT: f32 = crate::tokens::TAB_BAR_H;
pub const TAB_CLOSE_SIZE: f32 = 12.0;

/// Style a single buffer tab (no click handling).
///
/// Layout: `[14px file_icon] [gap 6px] [filename] [gap 8px] [12px close ×]`,
/// left-aligned with `px(12.0)` horizontal padding and `h_full()` height.
/// The active tab gets a crisp 2px `theme.accent` top bar and a subtle 1px
/// right `theme.border_subtle` hairline separating it from its neighbor.
pub fn render_tab(
    label: &str,
    path: Option<&std::path::Path>,
    active: bool,
    dirty: bool,
    theme: &Theme,
    git_state: Option<GitFileState>,
) -> Div {
    let mut tab = div()
        .px(px(12.0))
        .h_full()
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_sm()
        .cursor_pointer();

    if active {
        tab = tab
            .bg(Background::from(gpui::rgb(theme.bg_editor)))
            .text_color(gpui::rgb(theme.tab_active_text))
            .border_t_2()
            .border_color(gpui::rgb(theme.accent))
            // Crisp 1px right divider separating the active tab from its
            // neighbor.
            .border_r_1()
            .border_color(gpui::rgb(theme.border_subtle));
    } else {
        tab = tab
            .text_color(gpui::rgb(theme.tab_inactive_text))
            .border_t_2()
            .border_color(transparent_black())
            .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))));
    }

    // 14px SVG file icon (dark ink on the active tab for contrast).
    if let Some(p) = path {
        let name = p.to_str().unwrap_or("file");
        tab = tab.child(render_file_icon(name, 14.0, active, theme));
    }

    tab = tab.child(label.to_string());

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
                .rounded_full()
                .bg(Background::from(gpui::rgb(theme.tab_dirty)))
                .ml(px(4.0)),
        );
    }

    // Close button: 12px × inside the tab flow, with stop_propagation so it
    // doesn't trigger the tab switch on click.
    let close_btn = div()
        .w(px(TAB_CLOSE_SIZE))
        .h(px(TAB_CLOSE_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded(gpui::px(4.0))
        .ml(px(8.0))
        .child(close_icon(10.0).text_color(gpui::rgb(theme.tab_inactive_text)))
        .text_color(gpui::rgb(theme.tab_inactive_text))
        .hover(|s| {
            s.bg(Background::from(gpui::rgb(theme.bg_elevated)))
                .text_color(gpui::rgb(theme.accent))
        });

    tab.child(close_btn)
}

/// Top buffer tab bar container.
pub fn render_tab_bar_container(theme: &Theme) -> Div {
    div()
        .h(px(TAB_BAR_HEIGHT))
        .bg(Background::from(gpui::rgb(theme.bg_sidebar)))
        .border_b_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .overflow_x_hidden()
        .flex()
        .flex_row()
        .items_center()
        .pl(px(12.0))
        .pr(px(6.0))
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
        let mut tab = render_tab(&label, path, active, dirty, theme, git_state).id(("tab", i));

        // Left-click: switch to this buffer.
        tab.interactivity()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.switch_buffer(i, cx);
                // Leave Explorer mode when clicking a tab.
                if matches!(this.session.vim.mode, Mode::FileExplorer) {
                    let _ = this.session.handle_key(KeyInput::Esc);
                }
            }));

        // Middle-click on the tab: close it (respecting dirty-buffer guard).
        tab.interactivity().on_mouse_down(
            MouseButton::Middle,
            cx.listener(move |this, _, _, cx| {
                this.close_buffer(cx);
                cx.stop_propagation();
            }),
        );

        container = container.child(tab);
    }
    // Trailing `+` new-tab button following the tab sequence.
    container = container.child(
        div()
            .size(px(26.0))
            .ml(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .rounded(gpui::px(6.0))
            .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_panel))))
            .child(plus_icon(14.0).text_color(gpui::rgb(theme.tab_inactive_text))),
    );
    container
}
