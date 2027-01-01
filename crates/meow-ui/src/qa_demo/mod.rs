//! QA-only live-motion demo choreographer (`MEOW_QA_DEMO_SCENE`).
//!
//! Completely inert unless `MEOW_QA_DEMO_SCENE=<scene_id>` is set. Drives real
//! `EditorView` actions and keystrokes on GPUI's native timer loop inside the
//! isolated headless `meow-qa` Wayland output — zero global input injection
//! (`wtype`/`ydotool`), zero interference with the user's desktop.

mod feat_git_lsp;
mod feat_luna;
mod feat_previews;
mod feat_responsive_pro_tools;
mod feat_vim_nav;
mod scenes_core;
mod scenes_luna;
mod v12_coding_lsp;
mod v12_nvidia_power;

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
        // Keep the editor focused and blink timer visible from frame 1 so
        // headless `no_initial_focus` surfaces paint the active 2px caret
        // when `FocusStack::top() == UiLayer::Editor` (and hollow outline when
        // a secondary pane owns focus).
        self.focused = true;
        self.luna_ui.composer_blink_on = true;
        let settle_ms = if scene == "scene1_coding" { 250 } else { 60 };
        cx.spawn(async move |this, cx| {
            sleep_ms(cx, settle_ms).await;
            match scene.as_str() {
                "scene1_coding" => scenes_core::run_scene1_coding(&this, cx).await,
                "scene2_search_theme" => scenes_core::run_scene2_search_theme(&this, cx).await,
                "scene3_split_lsp" => scenes_core::run_scene3_split_lsp(&this, cx).await,
                "scene4_luna" => scenes_luna::run_scene4_luna(&this, cx).await,
                "feat_01_vim" => feat_vim_nav::run_feat_01_vim(&this, cx).await,
                "feat_02_nav" => feat_vim_nav::run_feat_02_nav(&this, cx).await,
                "feat_03_git_runner" => feat_git_lsp::run_feat_03_git_runner(&this, cx).await,
                "feat_04_lsp" => feat_git_lsp::run_feat_04_lsp(&this, cx).await,
                "feat_05_luna" => feat_luna::run_feat_05_luna(&this, cx).await,
                "feat_06_previews_themes" => {
                    feat_previews::run_feat_06_previews_themes(&this, cx).await
                }
                "v12_01_coding_lsp" => v12_coding_lsp::run_v12_01_coding_lsp(&this, cx).await,
                "v12_02_luna_nvidia" => v12_nvidia_power::run_v12_02_luna_nvidia(&this, cx).await,
                "v12_03_power_workflow" => {
                    v12_nvidia_power::run_v12_03_power_workflow(&this, cx).await
                }
                "feat_07_responsive_pro_tools" => {
                    feat_responsive_pro_tools::run_feat_07_responsive_pro_tools(&this, cx).await
                }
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
            view.focused = true;
            f(view, inner_cx);
            view.reconcile_focus_stack();
            inner_cx.notify();
        })
        .is_ok()
}
