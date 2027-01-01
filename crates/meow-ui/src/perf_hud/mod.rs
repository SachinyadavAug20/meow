//! Opt-in Performance HUD — a crisp floating telemetry strip (top-right of the
//! canvas) showing rolling FPS, frame time, open buffer count, and active LSP
//! count. Defaults to `false` so the corporate UI stays clean. Toggled via the
//! `View: Toggle Performance HUD` command palette action.

use gpui::{
    Background, Context, Div, InteractiveElement, MouseButton, ParentElement, Styled, div, px,
};

use crate::theme::Theme;
use crate::tokens::{SPACE_MD, TEXT_CHROME};
use crate::view::EditorView;
use std::time::Instant;

/// Rolling telemetry for the performance HUD.
#[derive(Debug, Clone)]
pub struct PerfHud {
    /// Whether the HUD is currently visible.
    pub enabled: bool,
    /// Frame times (ms) for the last second, newest last.
    frame_times: Vec<f32>,
    /// When the current one-second rolling window began.
    window_start: Instant,
    /// Frame time of the most recent frame (ms).
    last_frame_ms: f32,
    /// Timestamp of the previous frame, used to compute per-frame dt.
    last_instant: Option<Instant>,
}

impl PerfHud {
    /// Create a new, disabled HUD.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record one rendered frame. Computes dt since the previous frame
    /// internally and keeps a rolling one-second window for the FPS calc.
    pub(crate) fn tick(&mut self) {
        if !self.enabled {
            return;
        }
        let now = Instant::now();
        let dt = self
            .last_instant
            .map(|last| now.duration_since(last).as_secs_f32())
            .unwrap_or(0.0);
        self.last_instant = Some(now);
        self.last_frame_ms = dt * 1000.0;
        if now.duration_since(self.window_start).as_secs_f32() >= 1.0 {
            self.frame_times.clear();
            self.window_start = now;
        }
        self.frame_times.push(self.last_frame_ms);
        if self.frame_times.len() > 600 {
            self.frame_times.remove(0);
        }
    }

    /// Rolling average FPS over the current window.
    pub(crate) fn fps(&self) -> f32 {
        if self.frame_times.is_empty() {
            return 0.0;
        }
        let avg_ms = self.frame_times.iter().sum::<f32>() / self.frame_times.len() as f32;
        if avg_ms > 0.0 { 1000.0 / avg_ms } else { 0.0 }
    }

    /// Render the floating telemetry strip. Empty div when disabled.
    pub(crate) fn render(
        &self,
        view: &EditorView,
        theme: &Theme,
        cx: &mut Context<EditorView>,
    ) -> Div {
        if !self.enabled {
            return div();
        }
        let buffer_count = view.session.workspace.buffers.len();
        let lsp_count = active_lsp_count(view);
        let dismiss = cx.listener(move |this, _, _, mut_cx| {
            this.perf_hud.enabled = false;
            mut_cx.notify();
        });
        div()
            .absolute()
            .top(px(0.0))
            .right(px(0.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(SPACE_MD))
            .px(px(SPACE_MD))
            .py(px(SPACE_MD / 2.0))
            .bg(Background::from(gpui::rgb(theme.bg_elevated)))
            .border_1()
            .border_color(gpui::rgb(theme.border_strong))
            .rounded_none()
            .text_size(px(TEXT_CHROME))
            .text_color(gpui::rgb(theme.fg_primary))
            .child(format!("FPS {:.0}", self.fps()))
            .child(format!("{} ms", self.last_frame_ms as i32))
            .child(format!("bufs {buffer_count}"))
            .child(format!("lsp {lsp_count}"))
            .child(
                div()
                    .w(px(20.0))
                    .h(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .rounded_none()
                    .text_size(px(TEXT_CHROME))
                    .text_color(gpui::rgb(theme.fg_muted))
                    .child("✕")
                    .on_mouse_down(MouseButton::Left, dismiss),
            )
    }
}

impl Default for PerfHud {
    fn default() -> Self {
        Self {
            enabled: false,
            frame_times: Vec::new(),
            window_start: Instant::now(),
            last_frame_ms: 0.0,
            last_instant: None,
        }
    }
}

/// Number of active LSP servers (1 if the active buffer has a language server,
/// else 0).
fn active_lsp_count(view: &EditorView) -> usize {
    view.get_buffer()
        .and_then(|buf| buf.path.as_ref())
        .map(|_| {
            let lang_id = crate::view::view_lsp::language_id_string(
                view.get_buffer().map(|b| b.language).unwrap_or_default(),
            );
            let has_spec =
                !lang_id.is_empty() && meow_lsp::registry::spec_for_language(&lang_id).is_some();
            if has_spec { 1 } else { 0 }
        })
        .unwrap_or(0)
}
