use gpui::{Background, ParentElement, Styled, div, px};
use std::time::Instant;

use crate::home_cat_paint::paint_cat;

/// Persistent animation state for the GPU-painted home-screen cat.
///
/// Stored on `EditorView` so it survives across renders. The animation is
/// advanced in `render` based on wall-clock elapsed time, so it only consumes
/// CPU while the Home Screen is visible (0% idle cost while editing).
#[derive(Clone, Default)]
pub struct HomeCatAnimation {
    /// Instant when the cat animation started.
    pub start: Option<Instant>,
    /// Blink phase: 0 = open, rises to 1 (closed) then back to 0.
    pub blink: f32,
    /// Tail sway angle in radians.
    pub tail: f32,
    /// Breathing pulse 0..1.
    pub breath: f32,
}

/// A single frame of animation, derived from `HomeCatAnimation`.
#[derive(Clone, Copy, Default)]
pub struct HomeCatFrame {
    pub blink: f32,
    pub tail: f32,
    pub breath: f32,
}

/// Build the animated cat element: a `canvas` GPU-painted vector cat plus a
/// soft glow pulse behind it. Returns the element and the frame data.
pub fn cat_element(animation: &mut HomeCatAnimation) -> (impl gpui::IntoElement, HomeCatFrame) {
    let now = Instant::now();
    let dt = animation
        .start
        .map(|s| now.duration_since(s).as_secs_f32())
        .unwrap_or(0.0);
    if animation.start.is_none() {
        animation.start = Some(now);
    }
    advance(animation, dt);

    let frame = HomeCatFrame {
        blink: animation.blink,
        tail: animation.tail,
        breath: animation.breath,
    };
    let frame_clone = frame;
    let glow = div()
        .w(px(120.0))
        .h(px(100.0))
        .bg(Background::from(gpui::rgba(0x7aa2f7)))
        .rounded(gpui::px(60.0));
    let cat = gpui::canvas(
        move |_bounds, _window, _cx| frame_clone,
        move |bounds, frame, window, _cx| {
            paint_cat(window, &bounds, frame.blink, frame.tail, frame.breath);
        },
    )
    .w(px(88.0))
    .h(px(72.0));
    (glow.child(cat), frame)
}

/// Advance the animation frame based on elapsed seconds.
pub fn advance(anim: &mut HomeCatAnimation, dt: f32) {
    // Blink: every ~3.5s, a quick close/open (duty cycle ~5%).
    let blink_cycle = (dt / 3.5).sin();
    anim.blink = if blink_cycle > 0.92 {
        ((blink_cycle - 0.92) / 0.08).min(1.0)
    } else {
        0.0
    };
    // Tail sway: smooth sine wave.
    anim.tail = (dt * 2.0).sin() * 0.5;
    // Breath: slow pulse.
    anim.breath = (dt * 1.5).sin() * 0.5 + 0.5;
}
