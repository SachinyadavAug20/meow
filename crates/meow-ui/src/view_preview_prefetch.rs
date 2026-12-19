use crate::preview::image_helpers::natural_dimensions;
use crate::preview::markdown_images::resolve_image_path;
use crate::view::EditorView;
use gpui::Context;
use meow_core::{MarkdownBlock, MarkdownDoc};
use std::path::Path;

impl EditorView {
    /// Asynchronously compute and cache natural dimensions for every image in
    /// the given Markdown document so subsequent renders use the correct size
    /// without blocking the UI thread on synchronous decode.
    ///
    /// Called from `render_text_preview` after the initial render so the first
    /// frame paints immediately with placeholder dimensions.
    ///
    /// In-flight prefetches are deduplicated via [`image_dimensions_pending`]
    /// so `render_text_preview` never spawns duplicate decode tasks on every
    /// frame.
    pub(crate) fn prefetch_image_dimensions(
        &mut self,
        doc: &MarkdownDoc,
        base_dir: Option<&Path>,
        cx: &mut Context<Self>,
    ) {
        let mut paths: Vec<std::path::PathBuf> = Vec::new();
        for block in &doc.blocks {
            if let MarkdownBlock::Image { src, .. } = block {
                let resolved = resolve_image_path(src, base_dir);
                if resolved.exists()
                    && !self.image_dimensions_cache.contains_key(&resolved)
                    && !self.image_dimensions_pending.contains(&resolved)
                {
                    self.image_dimensions_pending.insert(resolved.clone());
                    paths.push(resolved);
                }
            }
        }
        if paths.is_empty() {
            return;
        }
        let paths_for_bg = paths.clone();
        cx.spawn(async move |this, cx| {
            // Decode image dimensions on the background executor, never on the
            // UI thread. This keeps `natural_dimensions` (PNG/SVG header
            // parsing) off the main render loop.
            let computed = cx
                .background_executor()
                .spawn(async move {
                    let mut out: Vec<(std::path::PathBuf, (f32, f32))> = Vec::new();
                    for path in paths_for_bg.iter() {
                        if let Some(dims) = natural_dimensions(path) {
                            out.push((path.clone(), dims));
                        }
                    }
                    out
                })
                .await;
            if let Some(view) = this.upgrade() {
                view.update(cx, |view, cx| {
                    for (path, dims) in computed {
                        view.image_dimensions_pending.remove(&path);
                        view.image_dimensions_cache.insert(path, dims);
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }
}
