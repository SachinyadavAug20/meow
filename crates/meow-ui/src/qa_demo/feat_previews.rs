//! V11.0 Feature Video 06: Split Editor, Markdown Preview, Image Preview,
//! and multi-theme live switching (Dark → Light → Tokyo Night → Nord → Dark).

use super::{sleep_ms, with_view};
use crate::view::EditorView;
use gpui::{AsyncApp, WeakEntity};
use meow_core::buffer_kind::PreviewMode;
use std::path::PathBuf;

/// `06_previews_splits_and_themes.mp4` (~15s).
pub(super) async fn run_feat_06_previews_themes(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    // 1. Split Editor (SPLIT pill, switching focus left <-> right).
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.open_file(PathBuf::from("crates/meow-ui/src/focus_stack.rs"), c);
        v.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), c);
        let idx = v.session.workspace.active_buffer;
        let count = v.session.workspace.buffers.len();
        v.split.toggle(idx, count);
        if v.split.enabled {
            v.focus_secondary_pane();
        }
    }) {
        return;
    }
    sleep_ms(cx, 500).await;

    for _ in 0..10 {
        with_view(this, cx, |v, _| {
            v.split.secondary_scroll_row = v.split.secondary_scroll_row.saturating_add(2);
        });
        sleep_ms(cx, 170).await;
    }
    with_view(this, cx, |v, _| {
        v.focus_editor_pane();
    });
    sleep_ms(cx, 450).await;

    // 2. Full-viewport Markdown Preview of README.md + smooth scroll.
    with_view(this, cx, |v, c| {
        v.split.enabled = false;
        v.focus_editor_pane();
        v.open_file(PathBuf::from("README.md"), c);
        v.set_preview_mode(PreviewMode::Preview, c);
        v.sync_preview_state(c);
    });
    sleep_ms(cx, 850).await;
    for _ in 0..12 {
        with_view(this, cx, |v, c| {
            v.scroll_preview_by(95.0, c);
        });
        sleep_ms(cx, 200).await;
    }

    // 3. Image Preview of docs/screenshots/logo.svg.
    with_view(this, cx, |v, c| {
        v.open_file(PathBuf::from("docs/screenshots/logo.svg"), c);
        if let Some(buf) = v.session.workspace.active_buffer_mut() {
            buf.preview_mode = PreviewMode::Preview;
        }
        v.sync_preview_state(c);
    });
    sleep_ms(cx, 1100).await;

    // 4. Live Multi-Theme cycling across Dark & Light presets.
    with_view(this, cx, |v, c| {
        v.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), c);
    });
    for theme_id in [
        "meow-midnight",
        "github-light",
        "tokyo-night-storm",
        "nord",
        "meow-midnight",
    ] {
        with_view(this, cx, |v, _| {
            v.theme_engine.switch(theme_id);
            v.theme = v.theme_engine.current_theme().clone();
        });
        sleep_ms(cx, 650).await;
    }
}
