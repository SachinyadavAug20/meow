//! QA-only live-motion demo choreographer (`MEOW_QA_DEMO_SCENE`).
//!
//! Completely inert unless `MEOW_QA_DEMO_SCENE=<scene_id>` is set. Drives real
//! `EditorView` actions and keystrokes on GPUI's native timer loop inside the
//! isolated headless `meow-qa` Wayland output — zero global input injection
//! (`wtype`/`ydotool`), zero interference with the user's desktop.

mod scenes_core;
mod scenes_luna;

use crate::view::EditorView;
use gpui::{AsyncApp, Context, WeakEntity};
use std::time::Duration;

impl EditorView {
    /// Launch a live-motion demo scene when `MEOW_QA_DEMO_SCENE` is set.
    pub(crate) fn maybe_start_qa_demo(&mut self, cx: &mut Context<Self>) {
        let Ok(scene) = std::env::var("MEOW_QA_DEMO_SCENE") else {
            return;
        };
        let scene = scene.trim().to_string();
        if scene.is_empty() {
            return;
        }
        // Keep the blink timer visible and steady from frame 1.
        self.luna_ui.composer_blink_on = true;
        cx.spawn(async move |this, cx| {
            // Short settle wait so the headless Wayland output commits frame 1.
            sleep_ms(cx, 700).await;
            match scene.as_str() {
                "scene1_coding" => scenes_core::run_scene1_coding(&this, cx).await,
                "scene2_search_theme" => scenes_core::run_scene2_search_theme(&this, cx).await,
                "scene3_split_lsp" => scenes_core::run_scene3_split_lsp(&this, cx).await,
                "scene4_luna" => scenes_luna::run_scene4_luna(&this, cx).await,
                _ => {}
            }
        })
        .detach();
    }
}

pub(super) async fn sleep_ms(cx: &AsyncApp, ms: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(ms))
        .await;
}

pub(super) fn with_view(
    this: &WeakEntity<EditorView>,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut EditorView, &mut Context<EditorView>),
) -> bool {
    let Some(entity) = this.upgrade() else {
        return false;
    };
    entity
        .update(cx, |view, inner_cx| {
            f(view, inner_cx);
            view.reconcile_focus_stack();
            inner_cx.notify();
        })
        .is_ok()
}
