use gpui::{
    Background, Context, Div, FontWeight, InteractiveElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::icons::{book_open_icon, close_icon, plus_icon, render_file_icon};
use crate::theme::Theme;
use crate::tokens::{CELL_PAD_X, ICON_MD, ICON_XS, TEXT_MICRO, TEXT_UI};
use crate::view::EditorView;

use meow_core::{Buffer, KeyInput, Mode};
use meow_engine::git_status::{GitFileState, GitStatus};

pub const TAB_BAR_HEIGHT: f32 = crate::tokens::TAB_BAR_H;
pub const TAB_CLOSE_SIZE: f32 = 18.0;

/// Style a single buffer tab.
///
/// Layout: `[14px file_icon] [gap 6px] [filename] [gap 8px] [18×18 right slot: dirty dot or close ×]`,
/// left-aligned with `px(CELL_PAD_X)` horizontal padding and `h_full()` height.
///
/// The active tab gets a crisp 2px `theme.accent` bar painted *absolutely* on
/// its top edge (so it never shifts the tab's content) plus its bottom border
/// is suppressed so it connects seamlessly to the editor below.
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
        .h_full()
        // Asymmetric horizontal padding: the close × has 4px of internal
        // whitespace inside its 18×18 slot, so use 6px right padding (not 10px)
        // so visual left air == visual right air. Dirty dot is centered so it
        // keeps the full 10px.
        .pl(px(CELL_PAD_X))
        .pr(if dirty { px(CELL_PAD_X) } else { px(6.0) })
        .gap(px(6.0))
        .flex()
        .items_center()
        .flex_shrink_0()
        // Every tab gets a crisp 1px right hairline so adjacent tabs are
        // always separated by a uniform border, active or not.
        .border_r_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .text_size(px(TEXT_UI));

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
                    .right(px(0.0))
                    .h(px(2.0))
                    .bg(Background::from(gpui::rgb(theme.accent))),
            )
            // Suppress the bottom border on the active tab so it connects
            // seamlessly to the editor below (bottom border handled by tab bar
            // container's border_b_1).
            .border_b_1()
            .border_color(gpui::rgb(theme.bg_editor));
    } else {
        tab = tab
            .bg(Background::from(gpui::rgb(theme.bg_panel)))
            .text_color(gpui::rgb(theme.fg_secondary))
            .hover(|s| {
                s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                    .text_color(gpui::rgb(theme.fg_primary))
            });
    }

    // 14px SVG file icon (never the "selected" variant: that ink is meant for
    // accent-filled contexts and disappears against the editor background).
    // Wrapped in a fixed 14×14 box so all tab icons share identical centers.
    if label == "Tutor" {
        tab = tab.child(
            div()
                .w(px(ICON_MD))
                .h(px(ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(book_open_icon(ICON_MD, theme.accent)),
        );
    } else if let Some(p) = path {
        let name = p.to_str().unwrap_or("file");
        tab = tab.child(
            div()
                .w(px(ICON_MD))
                .h(px(ICON_MD))
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(render_file_icon(name, ICON_MD, false, theme)),
        );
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

    // Git status badge: M / U / D at TEXT_MICRO size.
    if let Some(state) = git_state {
        let (badge_text, badge_color) = match state {
            GitFileState::Modified => ("M", theme.warning),
            GitFileState::Untracked => ("U", theme.success),
            GitFileState::Added => ("A", theme.accent),
            GitFileState::Deleted => ("D", theme.error),
        };
        tab = tab.child(
            div()
                .text_size(px(TEXT_MICRO))
                .text_color(gpui::rgb(badge_color))
                .font_weight(FontWeight::BOLD)
                .ml(px(4.0))
                .child(badge_text.to_string()),
        );
    }

    // Right slot: dirty dot (6×6) or close button (18×18) share a single
    // fixed 18×18 slot so opening/saving a dirty file NEVER shifts tab widths
    // or causes neighboring tabs to jump horizontally.
    let right_slot = if dirty {
        // Dirty tabs: show a sharp 6×6 dirty dot at rest. The whole 18×18 slot
        // is a clickable close button that triggers ConfirmDialog
        // UnsavedSingle (Save / Don't Save / Cancel). On hover the slot lights
        // up so the × affordance is discoverable without layout shift.
        div()
            .id(("tab-close", idx))
            .w(px(TAB_CLOSE_SIZE))
            .h(px(TAB_CLOSE_SIZE))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .rounded_none()
            .flex_shrink_0()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.close_buffer_at(idx, cx);
                cx.stop_propagation();
            }))
            .hover(|s| s.bg(Background::from(gpui::rgb(theme.bg_hover))))
            .child(
                div()
                    .w(px(6.0))
                    .h(px(6.0))
                    .rounded_none()
                    .bg(Background::from(gpui::rgb(theme.tab_dirty))),
            )
    } else {
        div()
            .id(("tab-close", idx))
            .w(px(TAB_CLOSE_SIZE))
            .h(px(TAB_CLOSE_SIZE))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .rounded_none()
            .flex_shrink_0()
            .child(close_icon(ICON_XS).text_color(gpui::rgb(theme.tab_inactive_text)))
            .text_color(gpui::rgb(theme.tab_inactive_text))
            .hover(|s| {
                s.bg(Background::from(gpui::rgb(theme.bg_hover)))
                    .text_color(gpui::rgb(theme.accent))
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.close_buffer_at(idx, cx);
                cx.stop_propagation();
            }))
    };
    tab = tab.child(right_slot);
    tab
}

/// Top buffer tab bar container.
///
/// Locked to `h(px(TAB_BAR_H))` (34px) with `bg(theme.bg_panel)` and
/// `border_b_1().border_color(theme.border)`. No leading `.px(10.0)` dead
/// notch between the Sidebar/Rail right hairline and the first tab.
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
    // Scrollable tab strip: tabs flex and scroll horizontally on narrow
    // windows; the `+` new-tab button stays pinned outside (flex_shrink_0).
    let mut tab_strip = div()
        .id("tab-strip")
        .flex_1()
        .min_w_0()
        .overflow_x_scroll()
        .flex()
        .flex_row();
    for (i, b) in buffers.iter().enumerate() {
        let active = i == active_idx;
        let label = b.title().to_string();
        let path = b.path.as_deref();
        let dirty = b.dirty;
        let git_state = path.and_then(|p| git_status.state_for(p));
        let mut tab = render_tab(&label, path, active, dirty, theme, git_state, i, cx);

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
