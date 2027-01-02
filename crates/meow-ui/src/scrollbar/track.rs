//! Scrollbar track with overview-ruler tick marks.
//!
//! Renders a narrow vertical track to the right of the editor canvas with thin
//! `2px` ticks for LSP errors/warnings, find matches, and the cursor line, plus
//! a draggable thumb that reflects the current scroll position.

use crate::scrollbar::build_overview_ticks;
use crate::scrollbar::overview_ruler::{OverviewTick, line_to_ratio};
use crate::theme::Theme;
use crate::view::EditorView;
use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Stateful, Styled,
    div, px,
};
use meow_engine::lsp_diagnostics::EngineDiagnostic;

/// Width of the scrollbar track.
pub const TRACK_W: f32 = 8.0;
/// Height of each overview-ruler tick mark.
const TICK_H: f32 = 2.0;

/// Render the vertical scrollbar track with overview-ruler ticks.
///
/// `scroll_top` is the first visible document line. `line_count` is the total
/// number of document lines. `screen_rows` is the number of lines visible in
/// the viewport. `track_h` is the total height of the track in pixels.
/// `ticks` are the overview-ruler ticks to paint.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_scrollbar_track(
    theme: &Theme,
    scroll_top: usize,
    line_count: usize,
    screen_rows: usize,
    track_h: f32,
    ticks: &[OverviewTick],
    cx: &mut Context<EditorView>,
) -> Stateful<Div> {
    let max_scroll = line_count.saturating_sub(screen_rows).max(1);
    let scroll_ratio = if line_count <= screen_rows {
        0.0
    } else {
        (scroll_top as f32) / (max_scroll as f32)
    };
    let thumb_top = scroll_ratio.clamp(0.0, 1.0) * track_h;
    let thumb_h = ((screen_rows as f32) / (line_count.max(1) as f32) * track_h).max(24.0);

    let mut track = div()
        .id("overview-ruler-scrollbar")
        .w(px(TRACK_W))
        .flex_shrink_0()
        .h_full()
        .min_h_0()
        .bg(Background::from(gpui::rgb(theme.bg_editor)))
        .border_l_1()
        .border_color(gpui::rgb(theme.border_subtle))
        .rounded_none()
        .flex()
        .flex_col()
        .cursor_pointer(); // track is clickable to scroll to that position

    // Thumb: reflects the current scroll position within the document.
    track = track.child(
        div()
            .w_full()
            .h(px(thumb_h))
            .mt(px(thumb_top))
            .flex_shrink_0()
            .bg(Background::from(gpui::rgb(theme.border_subtle)))
            .rounded_none()
            .hover(|s| s.bg(Background::from(gpui::rgb(theme.fg_muted)))),
    );

    // Overview-ruler ticks: thin 2px marks positioned at their document line.
    for tick in ticks {
        let top = line_to_ratio(tick.line, line_count) * track_h;
        track = track.child(
            div()
                .w_full()
                .h(px(TICK_H))
                .mt(px(top))
                .flex_shrink_0()
                .bg(Background::from(gpui::rgb(tick.kind.color(theme))))
                .rounded_none(),
        );
    }

    track.on_mouse_down(
        MouseButton::Left,
        cx.listener(move |_, _, _, mut_cx| {
            mut_cx.stop_propagation();
        }),
    )
}

/// Combine tick assembly and track rendering into a single scrollbar element.
///
/// `cell_h` is the editor line height; `track_h` is derived from
/// `screen_rows * cell_h`. `diagnostics` are the LSP diagnostics for the
/// active buffer, `visible_texts` holds `(line, text)` for viewport lines, and
/// `find_pattern`/`case_sensitive` describe the active find query.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_overview_scrollbar(
    theme: &Theme,
    scroll_top: usize,
    line_count: usize,
    screen_rows: usize,
    cell_h: f32,
    cursor_line: usize,
    diagnostics: &[EngineDiagnostic],
    visible_texts: &[(usize, String)],
    search_pattern: Option<&str>,
    cx: &mut Context<EditorView>,
) -> Stateful<Div> {
    let find_pattern = search_pattern.filter(|p| !p.is_empty());
    let case_sensitive = find_pattern
        .map(meow_engine::workspace_search::smart_case)
        .unwrap_or(false);
    let ticks = build_overview_ticks(
        cursor_line,
        diagnostics,
        visible_texts,
        find_pattern,
        case_sensitive,
    );
    let track_h = screen_rows as f32 * cell_h;
    render_scrollbar_track(
        theme,
        scroll_top,
        line_count,
        screen_rows,
        track_h,
        &ticks,
        cx,
    )
}
